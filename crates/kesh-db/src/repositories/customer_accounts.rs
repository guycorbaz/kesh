//! Le compte d'un client (Story 72-1, #2083) : ses factures ouvertes et la
//! chronologie de ses pièces.
//!
//! Le **solde** du compte n'est pas calculé ici : c'est la ligne du contact dans
//! la balance âgée (`kesh_report::aged_receivables::generate_for_contact`, D1).
//! Ce dépôt lit ce qui l'explique, sans recalculer ni le TTC, ni le reste dû, ni
//! les frais :
//!
//! - [`open_invoices`] : les factures validées du contact dont le reste dû est
//!   non nul **ou** dont des frais de rappel restent dus (D4), dans l'**ordre
//!   d'imputation** ([`imputation_order`], D7) ; le reste dû brut (jamais
//!   arrondi), les frais au centime (`UNPAID_FEES_JOIN_SQL`, D3) ;
//! - [`chronology_rows`] : les pièces du contact — factures, règlements et soldes
//!   d'un reste, avoirs, rappels — en quatre lectures (D9), les rappels **datés
//!   de leur jour suisse** avant tout tri (D8) ;
//! - [`build_chronology`] : le tri et le solde courant, **fonction pure** (D9).
//!
//! Toutes les lectures sont scopées par société **et** par contact, sur la
//! facture (`i.company_id`, `i.contact_id`) : les tables dérivées des frais ne
//! le sont pas, la jointure se fait sur une facture déjà scopée.

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::horloge::jour_suisse;
use kesh_core::listing::SortDirection;
use rust_decimal::Decimal;
use sqlx::MySqlPool;

use crate::errors::{DbError, map_db_error};
use crate::repositories::invoice_reminders::{UNPAID_FEES_JOIN_SQL, at_centime};
use crate::repositories::invoice_settlements::{
    INVOICE_AMOUNT_DUE_DERIVED_SQL, INVOICE_AMOUNT_SETTLED_DERIVED_SQL, amount_due_derived_joins,
    credit_note_ttc_derived_sql, credit_note_ttc_sql,
};
use crate::repositories::invoices::{
    INVOICE_TTC_DERIVED_JOIN_SQL, INVOICE_TTC_DERIVED_SQL, OPEN_RECEIVABLE_INVOICE_SQL,
};
use crate::repositories::reconciliation::{PayableDocument, imputation_order};

// ---------------------------------------------------------------------------
// Les factures ouvertes (D4, D7)
// ---------------------------------------------------------------------------

/// Une facture de la liste du compte client, telle que lue. Les montants sont
/// **bruts** : le statut, le reste dû rendu (nul pour une facture payée) et les
/// jours de retard se dérivent au service, qui connaît la date du jour.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OpenInvoiceRow {
    pub invoice_id: i64,
    pub invoice_number: Option<String>,
    pub date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    /// Toujours `validated` (prédicat de la liste) ; lu pour `is_invoice_overdue`.
    pub status: String,
    /// Posé pour une facture payée qui ne figure à la liste que par ses frais dus.
    pub paid_at: Option<NaiveDateTime>,
    /// TTC, arrondi figé compris (`INVOICE_TTC_DERIVED_SQL`).
    pub total_ttc: Decimal,
    /// Σ des règlements, soldes d'un reste compris.
    pub settled: Decimal,
    /// Reste dû calculé (`INVOICE_AMOUNT_DUE_DERIVED_SQL`), jamais arrondi ; peut
    /// être négatif (trop-perçu hérité).
    pub amount_due: Decimal,
    /// Frais de rappel non encaissés, au centime (`0.00` sans frais).
    pub unpaid_fees: Decimal,
}

impl PayableDocument for OpenInvoiceRow {
    fn document_id(&self) -> i64 {
        self.invoice_id
    }
    fn document_date(&self) -> NaiveDate {
        self.date
    }
    fn due_date(&self) -> Option<NaiveDate> {
        self.due_date
    }
}

/// Les factures ouvertes du contact, dans l'ordre d'imputation.
///
/// **Prédicat (D4)** : facture ouverte ([`OPEN_RECEIVABLE_INVOICE_SQL`]) à reste
/// dû non nul — exactement les factures que la balance âgée somme —, **ou**
/// facture validée dont des frais de rappel restent dus, payée comprise (Q2 :
/// ses frais entrent au montant à réclamer). Une payée héritée à reste dû non nul
/// et sans frais n'y entre pas, comme à la balance âgée. Non paginée (D10).
///
/// **Ordre (D7)** : [`imputation_order`] — date d'exigibilité `max(date,
/// échéance)`, puis date, puis identifiant —, la fonction même que l'imputation
/// d'un paiement emploie ; jamais un tri recopié.
pub async fn open_invoices(
    pool: &MySqlPool,
    company_id: i64,
    contact_id: i64,
) -> Result<Vec<OpenInvoiceRow>, DbError> {
    let sql = format!(
        "SELECT i.id AS invoice_id, i.invoice_number, i.date, i.due_date, i.status, i.paid_at, \
            {INVOICE_TTC_DERIVED_SQL} AS total_ttc, \
            {INVOICE_AMOUNT_SETTLED_DERIVED_SQL} AS settled, \
            {INVOICE_AMOUNT_DUE_DERIVED_SQL} AS amount_due, \
            COALESCE(uf.unpaid_fees, 0) AS unpaid_fees \
         FROM invoices i {joins} {UNPAID_FEES_JOIN_SQL} \
         WHERE i.company_id = ? AND i.contact_id = ? \
           AND (({OPEN_RECEIVABLE_INVOICE_SQL} AND {INVOICE_AMOUNT_DUE_DERIVED_SQL} <> 0) \
                OR (i.status = 'validated' AND COALESCE(uf.unpaid_fees, 0) > 0))",
        joins = amount_due_derived_joins(),
    );
    let mut rows = sqlx::query_as::<_, OpenInvoiceRow>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(contact_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
    for r in &mut rows {
        r.unpaid_fees = at_centime(r.unpaid_fees);
    }
    rows.sort_by(imputation_order);
    Ok(rows)
}

// ---------------------------------------------------------------------------
// La chronologie (D8, D9)
// ---------------------------------------------------------------------------

/// La nature d'une pièce de la chronologie. **L'ordre des variantes est l'ordre
/// à date égale** (D8) : facture, avoir, règlement, solde d'un reste, rappel — un
/// règlement du jour d'émission passe donc toujours après sa facture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChronologyKind {
    /// Facture validée, ou annulée par un avoir émis : `+TTC`.
    Invoice,
    /// Avoir émis : `−TTC` de l'avoir (arrondi recopié compris).
    CreditNote,
    /// Règlement (virement, compte interne) : `−amount`.
    Settlement,
    /// Solde d'un reste (escompte, frais bancaires, perte, arrondi) : `−amount`.
    WriteOff,
    /// Rappel non annulé : sans montant, **hors des livres**.
    Reminder,
}

/// Une pièce de la chronologie, telle que lue (montant déjà signé).
#[derive(Debug, Clone, PartialEq)]
pub struct ChronologyRow {
    pub kind: ChronologyKind,
    /// Date de la pièce ; pour un rappel, le **jour suisse** de son envoi.
    pub date: NaiveDate,
    /// Identifiant de la pièce dans la table de sa nature.
    pub document_id: i64,
    /// La facture que la pièce touche.
    pub invoice_id: i64,
    /// Numéro de la pièce : celui de l'avoir pour un avoir, de la facture sinon.
    pub number: Option<String>,
    /// Numéro de la facture touchée.
    pub invoice_number: Option<String>,
    /// Montant signé (`+` augmente le solde) ; `None` pour un rappel.
    pub amount: Option<Decimal>,
    /// Rappel : ses frais ; règlement : la part de frais qu'il a encaissée, si
    /// elle est non nulle. Au centime.
    pub fee_amount: Option<Decimal>,
    /// Niveau d'un rappel.
    pub level_number: Option<i16>,
    /// Nature d'un solde d'un reste, telle que stockée (snake_case).
    pub write_off_nature: Option<String>,
}

/// Une ligne de la chronologie : la pièce et le solde courant **après** elle.
#[derive(Debug, Clone, PartialEq)]
pub struct ChronologyLine {
    pub row: ChronologyRow,
    /// Somme signée des pièces jusqu'à celle-ci comprise, dans l'ordre
    /// chronologique, sur **toute** l'histoire (D8, D10).
    pub running_balance: Decimal,
}

/// Le tri et le solde courant de la chronologie — **fonction pure** (D9).
///
/// Ordre chronologique : date, puis nature ([`ChronologyKind`], l'ordre à date
/// égale), puis identifiant de la pièce ; le solde courant se cumule dans cet
/// ordre, un rappel n'y ajoutant rien. En `Desc`, la séquence entière est
/// **retournée** : chaque pièce garde son solde courant, et l'ordre à date
/// égale est le même dans les deux sens (inversé avec le reste). Invariant : le
/// dernier solde courant (chronologiquement) égale le solde du compte, sauf
/// donnée héritée incohérente (une facture marquée payée à reste dû non nul).
pub fn build_chronology(mut rows: Vec<ChronologyRow>, order: SortDirection) -> Vec<ChronologyLine> {
    rows.sort_by(|a, b| {
        a.date
            .cmp(&b.date)
            .then_with(|| a.kind.cmp(&b.kind))
            .then_with(|| a.document_id.cmp(&b.document_id))
    });
    let mut solde = Decimal::ZERO;
    let mut lines: Vec<ChronologyLine> = rows
        .into_iter()
        .map(|row| {
            solde += row.amount.unwrap_or(Decimal::ZERO);
            ChronologyLine {
                row,
                running_balance: solde,
            }
        })
        .collect();
    if order == SortDirection::Desc {
        lines.reverse();
    }
    lines
}

/// Les factures qui entrent dans la chronologie : validées, ou annulées par un
/// avoir émis (D8). Un brouillon, ou une facture annulée sans avoir, n'y entre
/// pas — ni elle, ni ses pièces. **Prérequis : alias `i` sur `invoices`.**
///
/// `pub(crate)` : c'est aussi la définition de « facture émise » du refus de
/// décocher « Client » (Story 72-6a, D1) — une seule définition.
pub(crate) const CHRONOLOGY_INVOICE_SQL: &str = "(i.status = 'validated' OR (i.status = 'cancelled' \
     AND EXISTS (SELECT 1 FROM credit_notes x WHERE x.invoice_id = i.id AND x.status = 'issued')))";

/// Un règlement tel que lu : id, facture, numéro de facture, date, montant,
/// part de frais, type, nature d'un solde d'un reste.
type LigneReglement = (
    i64,
    i64,
    Option<String>,
    NaiveDate,
    Decimal,
    Decimal,
    String,
    Option<String>,
);

/// Un avoir tel que lu : id, facture, numéro de l'avoir, numéro de facture,
/// date, TTC.
type LigneAvoir = (i64, i64, Option<String>, Option<String>, NaiveDate, Decimal);

/// Les pièces du contact, non triées, en quatre lectures (D9) : factures (TTC
/// par `INVOICE_TTC_DERIVED_SQL`), règlements et soldes d'un reste, avoirs émis
/// (TTC par `credit_note_ttc_sql!`), rappels non annulés. Aucun montant n'est
/// recalculé. Les rappels sont datés ici de leur **jour suisse**
/// (`jour_suisse(sent_at)`, `sent_at` étant un instant UTC naïf), avant que
/// [`build_chronology`] ne les range (D8). Aucune pièce n'est filtrée par date.
pub async fn chronology_rows(
    pool: &MySqlPool,
    company_id: i64,
    contact_id: i64,
) -> Result<Vec<ChronologyRow>, DbError> {
    let mut rows = Vec::new();

    // (1) Les factures.
    let factures: Vec<(i64, Option<String>, NaiveDate, Decimal)> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT i.id, i.invoice_number, i.date, {INVOICE_TTC_DERIVED_SQL} \
         FROM invoices i {INVOICE_TTC_DERIVED_JOIN_SQL} \
         WHERE i.company_id = ? AND i.contact_id = ? AND {CHRONOLOGY_INVOICE_SQL}"
        )))
        .bind(company_id)
        .bind(contact_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
    for (id, numero, date, ttc) in factures {
        rows.push(ChronologyRow {
            kind: ChronologyKind::Invoice,
            date,
            document_id: id,
            invoice_id: id,
            number: numero.clone(),
            invoice_number: numero,
            amount: Some(ttc),
            fee_amount: None,
            level_number: None,
            write_off_nature: None,
        });
    }

    // (2) Les règlements et les soldes d'un reste.
    let reglements: Vec<LigneReglement> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT s.id, s.invoice_id, i.invoice_number, s.settled_on, s.amount, s.fee_amount, \
                s.settlement_type, s.write_off_nature \
         FROM invoice_settlements s INNER JOIN invoices i ON i.id = s.invoice_id \
         WHERE i.company_id = ? AND i.contact_id = ? AND {CHRONOLOGY_INVOICE_SQL}"
    )))
    .bind(company_id)
    .bind(contact_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)?;
    for (id, invoice_id, numero, date, montant, frais, genre, nature) in reglements {
        rows.push(ChronologyRow {
            kind: if genre == "write_off" {
                ChronologyKind::WriteOff
            } else {
                ChronologyKind::Settlement
            },
            date,
            document_id: id,
            invoice_id,
            number: numero.clone(),
            invoice_number: numero,
            amount: Some(-montant),
            fee_amount: (!frais.is_zero()).then(|| at_centime(frais)),
            level_number: None,
            write_off_nature: nature,
        });
    }

    // (3) Les avoirs émis.
    let avoirs: Vec<LigneAvoir> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT cn.id, cn.invoice_id, cn.credit_note_number, i.invoice_number, cn.date, {ttc} \
             FROM credit_notes cn {cl_ttc} \
             INNER JOIN invoices i ON i.id = cn.invoice_id \
             WHERE i.company_id = ? AND i.contact_id = ? AND cn.status = 'issued' \
               AND {CHRONOLOGY_INVOICE_SQL}",
        ttc = credit_note_ttc_sql!(),
        cl_ttc = credit_note_ttc_derived_sql!(),
    )))
    .bind(company_id)
    .bind(contact_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)?;
    for (id, invoice_id, numero_avoir, numero_facture, date, ttc) in avoirs {
        rows.push(ChronologyRow {
            kind: ChronologyKind::CreditNote,
            date,
            document_id: id,
            invoice_id,
            number: numero_avoir,
            invoice_number: numero_facture,
            amount: Some(-ttc),
            fee_amount: None,
            level_number: None,
            write_off_nature: None,
        });
    }

    // (4) Les rappels non annulés, datés de leur jour suisse.
    let rappels: Vec<(i64, i64, Option<String>, i16, Decimal, NaiveDateTime)> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT r.id, r.invoice_id, i.invoice_number, r.level_number, r.fee_amount, r.sent_at \
             FROM invoice_reminders r INNER JOIN invoices i ON i.id = r.invoice_id \
             WHERE i.company_id = ? AND i.contact_id = ? AND r.cancelled_at IS NULL \
               AND {CHRONOLOGY_INVOICE_SQL}"
        )))
        .bind(company_id)
        .bind(contact_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
    for (id, invoice_id, numero, niveau, frais, envoye) in rappels {
        rows.push(ChronologyRow {
            kind: ChronologyKind::Reminder,
            date: jour_suisse(envoye.and_utc()),
            document_id: id,
            invoice_id,
            number: numero.clone(),
            invoice_number: numero,
            amount: None,
            fee_amount: Some(at_centime(frais)),
            level_number: Some(niveau),
            write_off_nature: None,
        });
    }

    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use kesh_core::listing::SortDirection;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    fn jour(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn ligne(
        kind: ChronologyKind,
        date: NaiveDate,
        document_id: i64,
        amount: Option<Decimal>,
    ) -> ChronologyRow {
        ChronologyRow {
            kind,
            date,
            document_id,
            invoice_id: 1,
            number: None,
            invoice_number: None,
            amount,
            fee_amount: None,
            level_number: None,
            write_off_nature: None,
        }
    }

    /// Toutes les permutations de `v` (algorithme de Heap).
    fn permutations<T: Clone>(v: Vec<T>) -> Vec<Vec<T>> {
        fn heap<T: Clone>(k: usize, a: &mut Vec<T>, out: &mut Vec<Vec<T>>) {
            if k <= 1 {
                out.push(a.clone());
                return;
            }
            heap(k - 1, a, out);
            for i in 0..k - 1 {
                if k.is_multiple_of(2) {
                    a.swap(i, k - 1);
                } else {
                    a.swap(0, k - 1);
                }
                heap(k - 1, a, out);
            }
        }
        let mut a = v;
        let mut out = Vec::new();
        let n = a.len();
        heap(n, &mut a, &mut out);
        out
    }

    fn cles(lignes: &[ChronologyLine]) -> Vec<(ChronologyKind, i64, Decimal)> {
        lignes
            .iter()
            .map(|l| (l.row.kind, l.row.document_id, l.running_balance))
            .collect()
    }

    /// Six pièces du même jour, dont deux factures.
    fn meme_jour() -> Vec<ChronologyRow> {
        let x = jour(3, 10);
        vec![
            ligne(ChronologyKind::Settlement, x, 3, Some(dec!(-40))),
            ligne(ChronologyKind::Invoice, x, 10, Some(dec!(100))),
            ligne(ChronologyKind::Reminder, x, 2, None),
            ligne(ChronologyKind::CreditNote, x, 5, Some(dec!(-100))),
            ligne(ChronologyKind::WriteOff, x, 1, Some(dec!(-10))),
            ligne(ChronologyKind::Invoice, x, 4, Some(dec!(100))),
        ]
    }

    /// AC 6 — à date égale : `invoice`, `creditNote`, `settlement`, `writeOff`,
    /// `reminder`, puis identifiant croissant ; **toute** permutation de l'entrée
    /// rend la même sortie. Un règlement du jour d'émission passe après sa
    /// facture : aucun solde courant négatif à cause de l'ordre. *Mutation M13.*
    #[test]
    fn ac6_ordre_a_date_egale_independant_de_l_entree() {
        let attendu = vec![
            (ChronologyKind::Invoice, 4, dec!(100)),
            (ChronologyKind::Invoice, 10, dec!(200)),
            (ChronologyKind::CreditNote, 5, dec!(100)),
            (ChronologyKind::Settlement, 3, dec!(60)),
            (ChronologyKind::WriteOff, 1, dec!(50)),
            (ChronologyKind::Reminder, 2, dec!(50)),
        ];
        let perms = permutations(meme_jour());
        assert_eq!(perms.len(), 720);
        for p in perms {
            let sortie = build_chronology(p, SortDirection::Asc);
            assert_eq!(cles(&sortie), attendu);
            assert!(sortie.iter().all(|l| l.running_balance >= Decimal::ZERO));
        }
    }

    /// AC 6 — un règlement daté de la **veille** de sa facture passe avant elle,
    /// avec un solde courant négatif (cas figé, écrit au manuel, non codé).
    #[test]
    fn ac6_un_reglement_de_la_veille_passe_avant_sa_facture() {
        let sortie = build_chronology(
            vec![
                ligne(ChronologyKind::Invoice, jour(3, 10), 7, Some(dec!(100))),
                ligne(ChronologyKind::Settlement, jour(3, 9), 8, Some(dec!(-100))),
            ],
            SortDirection::Asc,
        );
        assert_eq!(
            cles(&sortie),
            vec![
                (ChronologyKind::Settlement, 8, dec!(-100)),
                (ChronologyKind::Invoice, 7, dec!(0)),
            ]
        );
    }

    /// AC 4 — le solde courant se calcule dans l'ordre chronologique, toutes
    /// pièces comprises ; le sens `desc` rend la séquence **exactement inverse**,
    /// chaque pièce gardant son solde courant ; un rappel ne change pas le solde.
    /// *Mutations M5, M6.*
    #[test]
    fn ac4_le_sens_inverse_garde_le_solde_de_chaque_piece() {
        let mut rows = meme_jour();
        rows.push(ligne(
            ChronologyKind::Invoice,
            jour(1, 5),
            20,
            Some(dec!(30)),
        ));
        rows.push(ligne(
            ChronologyKind::Settlement,
            jour(4, 1),
            21,
            Some(dec!(-25)),
        ));
        let asc = build_chronology(rows.clone(), SortDirection::Asc);
        let desc = build_chronology(rows, SortDirection::Desc);
        assert_eq!(asc.len(), 8);
        assert_eq!(asc[0].row.document_id, 20, "le plus ancien d'abord");
        assert_eq!(asc[0].running_balance, dec!(30));
        assert_eq!(
            asc.last().unwrap().running_balance,
            dec!(55),
            "Σ des montants"
        );
        let mut inverse = cles(&desc);
        inverse.reverse();
        assert_eq!(inverse, cles(&asc), "desc = asc retourné, soldes compris");
        // Le rappel garde le solde de la pièce qui le précède.
        let r = asc
            .iter()
            .position(|l| l.row.kind == ChronologyKind::Reminder)
            .unwrap();
        assert_eq!(asc[r].running_balance, asc[r - 1].running_balance);
    }
}
