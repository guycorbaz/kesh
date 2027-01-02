//! Repository `vat_form` — la lecture du formulaire de décompte de la TVA
//! (Story 83-1b, TVA-3 de la conception).
//!
//! Ce module **lit** ; le calcul est celui, pur, de
//! `kesh_core::accounting::vat_form::calculer_formulaire` (Story 83-1a), et
//! personne ne le refait ici. Il rend :
//!
//! - [`lignes_codees_suisses`] : les lignes codées d'une période calendaire,
//!   **juridiction suisse seulement**, filtrée dans la requête par une clause
//!   liée à [`Juridiction::CH`] ; rôles `base` et `tax` seulement (les rôles
//!   différés ne sont pas lus) ; aucun filtre `vat_codes.active` (un code
//!   désactivé après coup garde ses lignes passées) ; **aucune jointure d'une
//!   ligne à une autre ligne** ni aucun `SUM` : un groupe peut porter plusieurs
//!   lignes de TVA et plusieurs bases, que le calcul somme chacune de son côté ;
//! - [`codes_des_lignes`] : les codes de ces lignes, construits par
//!   [`code_du_formulaire`](super::vat_lines::code_du_formulaire) ;
//! - [`taux_des_lignes`] : le taux de chaque (catégorie, date d'écriture) des
//!   lignes dont le code porte une catégorie, **de tout genre**, lu tel qu'il
//!   était à la date, taux désactivé compris
//!   ([`vat_rates::find_for_category_at_date_historique`]), mémoïsé ;
//! - [`historique_des_taux`] : tous les taux suisses, pour la diminution d'une
//!   vente ancienne (décision Q-1-8) ;
//! - [`pieces_sans_code`] : les pièces écrites sans code TVA avant la 0.32.0, que
//!   le formulaire ne compte pas — un avis à côté du calcul, jamais une entrée du
//!   calcul.
//!
//! **Une seule connexion** : le service (`kesh-api`, `services/formulaire_tva`)
//! passe la même connexion à chaque lecture, si bien que le réglage, les lignes,
//! les codes et les taux se lisent sur elle.
//!
//! **Aucun index neuf, aucune migration** : la période se lit sur
//! `idx_journal_entries_company_date`.

use std::collections::{BTreeSet, HashMap};

use chrono::NaiveDate;
use kesh_core::accounting::balance::Journal;
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_form::{
    ActiviteLue, CodeDuFormulaire, LigneCodeeLue, TauxHistorique, TauxNetDuFormulaire, TauxParDate,
};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::chart_of_accounts::{AccountRole, AccountType};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::{MySql, MySqlConnection};

use super::{vat_activities, vat_codes, vat_lines, vat_net_rates, vat_rates};
use crate::errors::{DbError, map_db_error};

/// La juridiction du formulaire de l'AFC : liée à la clause
/// `vat_codes.jurisdiction = ?` de [`lignes_codees_suisses`], jamais écrite
/// dans le SQL.
pub const JURIDICTION_DU_FORMULAIRE: Juridiction = Juridiction::CH;

/// Les lignes codées **suisses** d'une société dont l'écriture est datée de
/// `du` à `au` (bornes incluses), rôles `base` et `tax`, triées par date,
/// numéro d'écriture, écriture et rang (deux exercices peuvent partager une
/// période : le numéro d'écriture est propre à l'exercice).
///
/// Une valeur illisible (rôle de ligne, rôle de compte, journal, groupe absent
/// d'une ligne codée) est un [`DbError::Invariant`], jamais une ligne ignorée.
pub async fn lignes_codees_suisses<'e, E>(
    executor: E,
    company_id: i64,
    du: NaiveDate,
    au: NaiveDate,
) -> Result<Vec<LigneCodeeLue>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    // Le formulaire ne lit jamais un rôle différé (Story 87-4, C-4-14).
    lignes_codees_des_roles(
        executor,
        company_id,
        du,
        au,
        [VatLineRole::Base, VatLineRole::Tax],
    )
    .await
}

/// Les lignes codées **suisses** d'une société datées de `du` à `au` (bornes
/// incluses) et portant l'un des deux rôles `roles` — la requête de
/// [`lignes_codees_suisses`], qui l'appelle avec `[Base, Tax]` (Story 87-4,
/// AC-6) ; l'échéancier l'appelle avec `[Base, BaseDeferred]` pour le chiffre
/// d'affaires du seuil. Mêmes colonnes, même tri, mêmes invariants.
pub async fn lignes_codees_des_roles<'e, E>(
    executor: E,
    company_id: i64,
    du: NaiveDate,
    au: NaiveDate,
    roles: [VatLineRole; 2],
) -> Result<Vec<LigneCodeeLue>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let rows = sqlx::query_as::<_, LigneBrute>(
        "SELECT l.id AS line_id, l.entry_id, e.entry_number, e.entry_date, e.journal, \
                e.description, l.line_order, l.account_id, a.number AS account_number, \
                a.name AS account_name, a.role AS account_role, \
                a.account_type, l.vat_code_id, l.vat_role, \
                l.vat_group, l.debit, l.credit, l.vat_base_amount, e.reverses_entry_id, \
                l.vat_activity_id, \
                CAST(EXISTS (SELECT 1 FROM journal_entry_lines d \
                    WHERE d.entry_id = l.entry_id AND d.vat_group = l.vat_group \
                      AND d.vat_role = 'tax_deferred' AND d.vat_base_amount IS NOT NULL) \
                    AS SIGNED) AS groupe_de_transfert \
         FROM journal_entry_lines l \
         JOIN journal_entries e ON e.id = l.entry_id \
         JOIN vat_codes c ON c.id = l.vat_code_id AND c.company_id = e.company_id \
         JOIN accounts a ON a.id = l.account_id \
         WHERE e.company_id = ? AND e.entry_date BETWEEN ? AND ? \
           AND c.jurisdiction = ? AND l.vat_role IN (?, ?) \
         ORDER BY e.entry_date, e.entry_number, l.entry_id, l.line_order",
    )
    .bind(company_id)
    .bind(du)
    .bind(au)
    .bind(JURIDICTION_DU_FORMULAIRE.as_str())
    .bind(roles[0].as_str())
    .bind(roles[1].as_str())
    .fetch_all(executor)
    .await
    .map_err(map_db_error)?;
    rows.into_iter().map(LigneBrute::lue).collect()
}

/// Une pièce validée **sans code TVA** alors que le décompte de son année compte
/// aujourd'hui ses pareilles (voir [`pieces_sans_code`]).
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PieceSansCode {
    /// `invoice` (facture client) ou `supplierInvoice` (facture fournisseur).
    pub kind: String,
    pub id: i64,
    /// Le numéro de la facture ; le numéro interne d'une facture fournisseur.
    pub number: Option<String>,
    pub contact_name: String,
    pub document_date: NaiveDate,
    /// L'écriture de la pièce, dont aucune ligne ne porte de code TVA.
    pub entry_id: i64,
    /// Le jour où la période aurait compté la pièce : le premier paiement de la
    /// période en contre-prestations reçues, la date de la pièce sinon.
    pub counted_on: NaiveDate,
}

/// Les pièces dont l'écriture ne porte **aucun code TVA** et qui manquent au
/// décompte de la période de `du` à `au`. Surtout celles d'avant la 0.32.0 : une
/// pièce datée d'une année en contre-prestations reçues, ou en TDFN ou au taux
/// forfaitaire, s'écrivait alors sans code. La requête ne sait pas pourquoi le
/// code manque (l'année ou l'inscription a pu être réglée après coup).
///
/// Le réglage est celui de l'année **de la pièce**, dont le jour doit être
/// couvert par une inscription suisse :
///
/// - méthode effective, contre-prestations reçues : la facture client à son
///   premier règlement de la période (un solde — escompte, perte, arrondi —
///   n'encaisse rien), la facture fournisseur à son paiement ; une TVA
///   d'importation (ligne à base déclarée) à la date de la facture ;
/// - TDFN ou taux forfaitaire, contre-prestations convenues : la facture client à
///   sa date ; la facture fournisseur à sa date, pour ses seules acquisitions
///   (aucun impôt préalable ne se déduit). Le formulaire du taux forfaitaire
///   n'est pas encore servi : sa clause ne sert que le jour où il le sera.
///
/// Ne sont retenues que les pièces qui portent de la TVA suisse, ni en brouillon
/// ni annulées. Une facture créditée par un avoir (complet, il l'annule) est
/// écartée, sauf en TDFN quand l'avoir est **postérieur** à la période : la
/// période de la vente la compte, celle de l'avoir la retire. Une pièce régularisée par une écriture
/// à part y reste : rien ne relie cette écriture à la pièce, et l'avis le dit.
pub async fn pieces_sans_code<'e, E>(
    executor: E,
    company_id: i64,
    du: NaiveDate,
    au: NaiveDate,
) -> Result<Vec<PieceSansCode>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    /// La pièce tombe dans une année assujettie, et son écriture n'a aucun code.
    macro_rules! assujettie_et_sans_code {
        ($jour:literal, $ecriture:literal) => {
            concat!(
                " AND EXISTS (SELECT 1 FROM vat_registrations r \
                   WHERE r.company_id = y.company_id AND r.jurisdiction = 'CH' \
                     AND r.scheme = 'domestic' AND r.registered_from <= ",
                $jour,
                " AND (r.registered_to IS NULL OR r.registered_to >= ",
                $jour,
                ")) \
                 AND NOT EXISTS (SELECT 1 FROM journal_entry_lines j \
                   WHERE j.vat_code_id IS NOT NULL AND j.entry_id = ",
                $ecriture,
                ") "
            )
        };
    }
    /// La facture client porte de la TVA suisse.
    const VENTE_TAXEE: &str = " AND EXISTS (SELECT 1 FROM invoice_lines l \
           LEFT JOIN vat_codes c ON c.id = l.vat_code_id \
           WHERE l.invoice_id = i.id AND l.vat_rate > 0 AND l.line_total <> 0 \
             AND (c.id IS NULL OR c.jurisdiction = 'CH')) ";
    const VENTE: &str = "SELECT 'invoice' AS kind, i.id AS id, i.invoice_number AS number, \
           t.name AS contact_name, i.date AS document_date, i.journal_entry_id AS entry_id, ";
    const ACHAT: &str = "SELECT 'supplierInvoice' AS kind, s.id AS id, \
           s.internal_number AS number, t.name AS contact_name, s.invoice_date AS document_date, \
           s.purchase_journal_entry_id AS entry_id, ";
    const RECU: &str = " AND y.method = 'effective' AND y.consideration = 'received' ";
    const SIMPLE: &str =
        " AND y.method IN ('net_tax_rate', 'flat_rate') AND y.consideration = 'agreed' ";
    let vente = assujettie_et_sans_code!("i.date", "i.journal_entry_id");
    let achat = assujettie_et_sans_code!("s.invoice_date", "s.purchase_journal_entry_id");
    let requete = format!(
        "SELECT p.kind, p.id, p.number, p.contact_name, p.document_date, p.entry_id, \
                MIN(p.jour) AS counted_on \
         FROM ( \
           {VENTE} q.settled_on AS jour \
           FROM invoices i \
           JOIN contacts t ON t.id = i.contact_id \
           JOIN vat_years y ON y.company_id = i.company_id AND y.year = YEAR(i.date) \
           JOIN invoice_settlements q ON q.invoice_id = i.id \
             AND q.settlement_type <> 'write_off' \
           WHERE i.company_id = ? AND q.settled_on BETWEEN ? AND ? {RECU} \
             AND i.status = 'validated' {VENTE_TAXEE} {vente} \
           UNION ALL \
           {VENTE} i.date AS jour \
           FROM invoices i \
           JOIN contacts t ON t.id = i.contact_id \
           JOIN vat_years y ON y.company_id = i.company_id AND y.year = YEAR(i.date) \
           WHERE i.company_id = ? AND i.date BETWEEN ? AND ? {SIMPLE} \
             AND (i.status = 'validated' OR EXISTS (SELECT 1 FROM credit_notes n \
               WHERE n.invoice_id = i.id AND n.status = 'issued' AND n.date > ?)) \
             {VENTE_TAXEE} {vente} \
           UNION ALL \
           {ACHAT} e.entry_date AS jour \
           FROM supplier_invoices s \
           JOIN contacts t ON t.id = s.contact_id \
           JOIN vat_years y ON y.company_id = s.company_id AND y.year = YEAR(s.invoice_date) \
           JOIN journal_entries e ON e.id = s.settlement_journal_entry_id \
           WHERE s.company_id = ? AND e.entry_date BETWEEN ? AND ? {RECU} \
             AND s.status = 'paid' \
             AND EXISTS (SELECT 1 FROM supplier_invoice_lines l \
               LEFT JOIN vat_codes c ON c.id = l.vat_code_id \
               WHERE l.supplier_invoice_id = s.id AND l.declared_base_amount IS NULL \
                 AND (c.id IS NULL OR c.jurisdiction = 'CH') \
                 AND (c.kind = 'acquisition' \
                   OR ((l.vat_rate > 0 OR COALESCE(l.vat_amount, 0) <> 0) \
                     AND COALESCE(c.deductible_pct, 100) > 0))) \
             {achat} \
           UNION ALL \
           {ACHAT} s.invoice_date AS jour \
           FROM supplier_invoices s \
           JOIN contacts t ON t.id = s.contact_id \
           JOIN vat_years y ON y.company_id = s.company_id AND y.year = YEAR(s.invoice_date) \
           WHERE s.company_id = ? AND s.invoice_date BETWEEN ? AND ? \
             AND s.status IN ('open', 'paid') \
             AND EXISTS (SELECT 1 FROM supplier_invoice_lines l \
               JOIN vat_codes c ON c.id = l.vat_code_id AND c.jurisdiction = 'CH' \
               WHERE l.supplier_invoice_id = s.id \
                 AND ((y.method = 'effective' AND y.consideration = 'received' \
                     AND l.declared_base_amount IS NOT NULL AND c.deductible_pct > 0) \
                   OR (y.method IN ('net_tax_rate', 'flat_rate') \
                     AND y.consideration = 'agreed' AND c.kind = 'acquisition'))) \
             {achat} \
         ) p \
         GROUP BY p.kind, p.id, p.number, p.contact_name, p.document_date, p.entry_id \
         ORDER BY counted_on, p.kind, p.id"
    );
    let mut q = sqlx::query_as::<_, PieceSansCode>(sqlx::AssertSqlSafe(requete.as_str()));
    for branche in 0..4 {
        q = q.bind(company_id).bind(du).bind(au);
        // L'avoir postérieur à la période (deuxième branche, TDFN).
        if branche == 1 {
            q = q.bind(au);
        }
    }
    q.fetch_all(executor).await.map_err(map_db_error)
}

/// Une ligne telle que la requête la rend, avant la lecture des énumérations.
#[derive(sqlx::FromRow)]
struct LigneBrute {
    line_id: i64,
    entry_id: i64,
    entry_number: i64,
    entry_date: NaiveDate,
    journal: String,
    description: String,
    line_order: i32,
    account_id: i64,
    account_number: String,
    account_name: String,
    account_role: Option<String>,
    /// Story 85-8a1 (AC-6) — le type du compte.
    account_type: String,
    vat_code_id: Option<i64>,
    vat_role: Option<String>,
    vat_group: Option<i16>,
    debit: Decimal,
    credit: Decimal,
    vat_base_amount: Option<Decimal>,
    /// L'écriture contre-passée, s'il y en a une (Story 83-4a, C-4a-14).
    reverses_entry_id: Option<i64>,
    /// Story 87-2a (revue de code P1, M-1) — le groupe porte une ligne
    /// `tax_deferred` à base déclarée (groupe de transfert), `0` ou `1`.
    groupe_de_transfert: i64,
    /// Story 86-3b (AC-7) — l'activité d'une ligne d'exportation.
    vat_activity_id: Option<i64>,
}

impl LigneBrute {
    /// Les énumérations en types de `kesh-core` ; une valeur illisible est un
    /// invariant rompu (la base les contraint).
    fn lue(self) -> Result<LigneCodeeLue, DbError> {
        let invariant = |quoi: &str| {
            DbError::Invariant(format!(
                "journal_entry_lines {} : {quoi} absent d'une ligne codée",
                self.line_id
            ))
        };
        let vat_code_id = self.vat_code_id.ok_or_else(|| invariant("code TVA"))?;
        let vat_group = self.vat_group.ok_or_else(|| invariant("groupe TVA"))?;
        let vat_role = self
            .vat_role
            .as_deref()
            .ok_or_else(|| invariant("rôle TVA"))?
            .parse::<VatLineRole>()
            .map_err(DbError::Invariant)?;
        let journal = self
            .journal
            .parse::<Journal>()
            .map_err(DbError::Invariant)?;
        let account_role = self
            .account_role
            .as_deref()
            .map(str::parse::<AccountRole>)
            .transpose()
            .map_err(DbError::Invariant)?;
        let account_type = self
            .account_type
            .parse::<AccountType>()
            .map_err(DbError::Invariant)?;
        Ok(LigneCodeeLue {
            line_id: self.line_id,
            entry_id: self.entry_id,
            entry_number: self.entry_number,
            entry_date: self.entry_date,
            journal,
            description: self.description,
            line_order: self.line_order,
            account_id: self.account_id,
            account_number: self.account_number,
            account_name: self.account_name,
            account_role,
            account_type,
            vat_code_id,
            vat_role,
            vat_group,
            debit: self.debit,
            credit: self.credit,
            vat_base_amount: self.vat_base_amount,
            est_contre_passation: self.reverses_entry_id.is_some(),
            suite_de_geste: Default::default(),
            est_groupe_de_transfert: self.groupe_de_transfert != 0,
            activity_id: self.vat_activity_id,
        })
    }
}

/// Les codes des lignes, un par `vat_code_id`, **actifs ou non** (AC-4), lus
/// dans la société et construits par
/// [`code_du_formulaire`](vat_lines::code_du_formulaire).
pub async fn codes_des_lignes<'e, E>(
    executor: E,
    company_id: i64,
    lignes: &[LigneCodeeLue],
) -> Result<HashMap<i64, CodeDuFormulaire>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let ids: Vec<i64> = lignes
        .iter()
        .map(|l| l.vat_code_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    vat_codes::find_by_ids_for_company(executor, company_id, &ids)
        .await?
        .iter()
        .map(|c| Ok((c.id, vat_lines::code_du_formulaire(c)?)))
        .collect()
}

/// Story 86-5a1 (AC-25) — les activités TDFN de la société, **actives ou non**
/// (une activité désactivée garde ses lignes passées), lues **une fois**, et ses
/// taux nets de chaque année de `annees` (aujourd'hui une seule : aucun appelant
/// ne produit une période à cheval sur deux années civiles ; la plage les
/// couvrirait, angle mort assumé de la Story 86-5a1), dans les
/// formes que lit le calcul : par [`vat_activities::list_by_company`] et
/// [`vat_net_rates::list_for_company_year`] (une requête par année), filtrées par
/// `company_id`. Un taux dont la méthode n'est pas lisible est un
/// [`DbError::Invariant`], jamais un taux ignoré.
pub async fn activites_et_taux_nets(
    conn: &mut MySqlConnection,
    company_id: i64,
    annees: std::ops::RangeInclusive<i32>,
) -> Result<(ActivitesDuFormulaire, TauxNetsDuFormulaire), DbError> {
    let activites = vat_activities::list_by_company(&mut *conn, company_id, true)
        .await?
        .into_iter()
        .map(|a| {
            (
                a.id,
                ActiviteLue {
                    activity_number: a.activity_number,
                    label: a.label,
                },
            )
        })
        .collect();
    let mut taux = TauxNetsDuFormulaire::new();
    for year in annees {
        let annee = i16::try_from(year)
            .map_err(|_| DbError::Invariant(format!("année hors bornes : {year}")))?;
        for t in vat_net_rates::list_for_company_year(&mut *conn, company_id, annee).await? {
            let method = t.method().ok_or_else(|| {
                DbError::Invariant(format!(
                    "vat_net_rates {} : méthode illisible {:?}",
                    t.id, t.method
                ))
            })?;
            taux.insert(
                (t.activity_id, i32::from(t.year)),
                TauxNetDuFormulaire {
                    method,
                    rate: t.rate,
                    own_rate: t.own_rate,
                },
            );
        }
    }
    Ok((activites, taux))
}

/// Les activités lues par [`activites_et_taux_nets`], par identifiant.
pub type ActivitesDuFormulaire = HashMap<i64, ActiviteLue>;
/// Les taux nets lus par [`activites_et_taux_nets`], par `(activité, année)`.
pub type TauxNetsDuFormulaire = HashMap<(i64, i32), TauxNetDuFormulaire>;

/// Le taux de chaque (catégorie, date d'écriture) des lignes dont le code porte
/// une catégorie, **de tout genre** (codes d'achat et de correction compris :
/// la concordance et l'impôt préalable partiellement déductible les lisent),
/// tel qu'il était à la date ; une lecture par couple (mémoïsé), au plus
/// (catégories × jours de la période).
pub async fn taux_des_lignes(
    conn: &mut MySqlConnection,
    company_id: i64,
    lignes: &[LigneCodeeLue],
    codes: &HashMap<i64, CodeDuFormulaire>,
) -> Result<TauxParDate, DbError> {
    let mut taux = TauxParDate::new();
    for l in lignes {
        let Some(categorie) = codes
            .get(&l.vat_code_id)
            .and_then(|c| c.lu.rate_category.as_ref())
        else {
            continue;
        };
        let cle = (categorie.clone(), l.entry_date);
        if taux.contains_key(&cle) {
            continue;
        }
        let lu = vat_rates::find_for_category_at_date_historique(
            &mut *conn,
            company_id,
            JURIDICTION_DU_FORMULAIRE,
            categorie,
            l.entry_date,
        )
        .await?
        .map(|r| r.rate);
        taux.insert(cle, lu);
    }
    Ok(taux)
}

/// Tous les taux suisses de la société, actifs ou non, en [`TauxHistorique`]
/// (`au` inclus : la veille de `valid_to`, exclue en base).
pub async fn historique_des_taux<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<TauxHistorique>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    vat_rates::historique_du_decompte(executor, company_id, JURIDICTION_DU_FORMULAIRE)
        .await?
        .into_iter()
        .map(|r| {
            let au = r
                .valid_to
                .map(|fin| {
                    fin.pred_opt().ok_or_else(|| {
                        DbError::Invariant(format!(
                            "vat_rates {} : fin de validité hors bornes",
                            r.id
                        ))
                    })
                })
                .transpose()?;
            Ok(TauxHistorique {
                categorie: r.category,
                du: r.valid_from,
                au,
                taux: r.rate,
            })
        })
        .collect()
}
