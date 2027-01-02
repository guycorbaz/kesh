//! Repository des avoirs (notes de crédit) — Story 12.1 (FR36, FR37).
//!
//! Modèle v0.2 : avoir TOTAL en single-step (DC3/DC5). `create_credit_note`
//! crée ET émet l'avoir dans une seule transaction : snapshot des lignes de la
//! facture d'origine, attribution du numéro (séquence dédiée), génération de
//! l'écriture de **contre-passation** (swap débit↔crédit, montants positifs —
//! JAMAIS de montants négatifs, interdits par `chk_jel_*_nonneg`), et bascule
//! de la facture d'origine en `cancelled` (DC6).
//!
//! Refus (erreurs métier) : facture inexistante, non `validated` (AC2),
//! déjà encaissée `paid_at IS NOT NULL` (AC2bis), déjà créditée (AC3),
//! exercice fermé sur la date de l'avoir (AC10), produit de repli non configuré
//! dans les réglages, TVA de la vente introuvable sur son écriture
//! (`SaleVatNotFound`), compte de l'avoir archivé — `CreditNoteAccountsArchived`
//! (créance ou arrondi de la vente, TVA de la vente) et
//! `CreditNoteRevenueAccountsArchived` (comptes de produit). Depuis la Story
//! 15-6a, la créance et le compte d'arrondi se lisent sur l'écriture de vente,
//! non dans les réglages ; depuis la Story 85-1 (#525), la TVA aussi.
//!
//! Story 87-1a, Story 87-3a (AC-11, revue P5) — l'avoir contre-passe la vente
//! sur ses comptes et avec ses rôles, quelle que soit sa date : une vente écrite
//! en reçu se solde sur son compte différé (C-0-21), une vente écrite en convenu
//! sur la TVA due. Sous une transition convenu ↔ reçu vivante (art. 106 OTVA ;
//! Story 87-7b2), le miroir se découpe : la part de TVA en attente se solde au
//! compte différé, la part déjà déclarée sur le compte où la dernière transition
//! l'a portée ([`decouper_le_miroir`]) ; l'avoir ne se date pas d'avant elle, et ne
//! s'écrit pas sans code TVA (`VatTransitionPostedForPiece`).

use rust_decimal::Decimal;
use sqlx::MySqlPool;

use crate::entities::{
    Acteur, CreditNote, CreditNoteLine, CreditNoteListItem, InvoiceLine, JournalEntryWithLines,
    NewAuditLogEntry, NewCreditNote,
};
use crate::errors::{DbError, NumberedDocument, map_db_error};
use crate::repositories::audit_log;
use crate::repositories::invoice_settlements::{
    SaleVatLine, credit_note_ttc_derived_sql, credit_note_ttc_sql,
};

/// La liste des avoirs, TTC compris (Story 90-1, #1874) : même table dérivée
/// `cl_ttc` que l'avoir émis du reste dû (`INVOICE_CREDITED_DERIVED_JOIN_SQL`).
const LIST_CREDIT_NOTES_SQL: &str = concat!(
    "SELECT cn.id, cn.company_id, cn.contact_id, cn.invoice_id, cn.credit_note_number, \
     cn.status, cn.date, cn.total_amount, cn.rounding_amount, cn.journal_entry_id, \
     cn.vat_rounding, cn.version, cn.created_at, cn.updated_at, ",
    credit_note_ttc_sql!(),
    " AS total_ttc FROM credit_notes cn ",
    credit_note_ttc_derived_sql!(),
    " WHERE cn.company_id = ? ORDER BY cn.date DESC, cn.id DESC LIMIT ? OFFSET ?"
);

/// SELECT scopé multi-tenant (anti-IDOR — toujours `AND company_id = ?`).
const FIND_CREDIT_NOTE_SCOPED_SQL: &str = "SELECT id, company_id, contact_id, invoice_id, \
    credit_note_number, status, date, total_amount, rounding_amount, journal_entry_id, vat_rounding, \
    version, created_at, updated_at \
    FROM credit_notes WHERE id = ? AND company_id = ?";

/// Résultat de l'émission d'un avoir (entête + lignes + écriture de contre-passation).
#[derive(Debug, Clone)]
pub struct IssuedCreditNote {
    pub credit_note: CreditNote,
    pub lines: Vec<CreditNoteLine>,
    pub journal_entry: JournalEntryWithLines,
    /// Les avertissements de document de la diminution (Story 85-5, AC-1 :
    /// `VAT_DOCUMENT_NOT_CODED` d'un repli), forme `{code, details}` ; vide si
    /// rien. Les avertissements base × taux de l'écriture ne sont pas repris
    /// (C-5-8).
    pub warnings: Vec<serde_json::Value>,
}

fn credit_note_snapshot_json(cn: &CreditNote, lines: &[CreditNoteLine]) -> serde_json::Value {
    serde_json::json!({
        "id": cn.id,
        "companyId": cn.company_id,
        "contactId": cn.contact_id,
        "invoiceId": cn.invoice_id,
        "creditNoteNumber": cn.credit_note_number,
        "status": cn.status,
        "date": cn.date.to_string(),
        "totalAmount": cn.total_amount.to_string(),
        "journalEntryId": cn.journal_entry_id,
        // Story 85-2 : la règle d'arrondi, recopiée de la facture.
        "vatRounding": cn.vat_rounding.as_str(),
        "lines": lines.iter().map(|l| serde_json::json!({
            "position": l.position,
            "description": l.description,
            "quantity": l.quantity.to_string(),
            "unitPrice": l.unit_price.to_string(),
            "vatRate": l.vat_rate.to_string(),
            "lineTotal": l.line_total.to_string(),
            // Story 16-1a (D5) : compte de produit recopié depuis la ligne de
            // facture — c'est lui que la contre-passation débite.
            "revenueAccountId": l.revenue_account_id,
            // Story 49-1a (AC7) : le type figure au snapshot d'audit.
            "lineType": l.line_type.as_str(),
            // Story 85-2 : code TVA et type du prix, recopiés de la facture.
            "vatCodeId": l.vat_code_id,
            "priceType": l.price_type.as_str(),
        })).collect::<Vec<_>>(),
    })
}

/// Colonnes de `credit_note_lines`, dans l'ordre des champs de
/// [`CreditNoteLine`] — **la seule liste** (Story 49-1a, AC5). Elles étaient
/// énumérées en dur à trois endroits ; un oubli échoue à l'exécution
/// (`FromRow`), jamais à la compilation. Le préfixe sert la forme jointe de
/// l'export (`cnl.`).
macro_rules! credit_note_line_columns {
    ($p:literal) => {
        concat!(
            $p,
            "id, ",
            $p,
            "credit_note_id, ",
            $p,
            "position, ",
            $p,
            "description, ",
            $p,
            "quantity, ",
            $p,
            "unit_price, ",
            $p,
            "vat_rate, ",
            $p,
            "line_total, ",
            $p,
            "revenue_account_id, ",
            $p,
            "line_type, ",
            $p,
            "vat_code_id, ",
            $p,
            "price_type, ",
            $p,
            "created_at"
        )
    };
}

/// Lignes d'un avoir, dans l'ordre de leur position.
const SELECT_CREDIT_NOTE_LINES_SQL: &str = concat!(
    "SELECT ",
    credit_note_line_columns!(""),
    " FROM credit_note_lines WHERE credit_note_id = ? ORDER BY position"
);

async fn fetch_credit_note_lines(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    credit_note_id: i64,
) -> Result<Vec<CreditNoteLine>, DbError> {
    sqlx::query_as::<_, CreditNoteLine>(SELECT_CREDIT_NOTE_LINES_SQL)
        .bind(credit_note_id)
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)
}

/// Récupère un avoir + ses lignes (scopé company). `None` si introuvable.
pub async fn get(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<(CreditNote, Vec<CreditNoteLine>)>, DbError> {
    let cn = sqlx::query_as::<_, CreditNote>(FIND_CREDIT_NOTE_SCOPED_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?;

    let Some(cn) = cn else {
        return Ok(None);
    };

    let lines = sqlx::query_as::<_, CreditNoteLine>(SELECT_CREDIT_NOTE_LINES_SQL)
        .bind(cn.id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

    Ok(Some((cn, lines)))
}

/// Liste paginée des avoirs d'une company (les plus récents d'abord), chacun
/// avec son TTC (lignes TTC + arrondi recopié, Story 90-1), égal à la forme
/// Rust du pied de l'avoir (`invoices::pied_d_avoir`, Story 85-3), règle de
/// l'avoir comprise, du détail et du PDF — parité tenue par
/// `tests/invoice_amount_due_parity.rs`. Aucun filtre de statut : un avoir
/// annulé garderait son TTC affiché, comme une facture annulée.
pub async fn list(
    pool: &MySqlPool,
    company_id: i64,
    limit: i64,
    offset: i64,
) -> Result<(Vec<CreditNoteListItem>, i64), DbError> {
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM credit_notes WHERE company_id = ?")
        .bind(company_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

    let items = sqlx::query_as::<_, CreditNoteListItem>(LIST_CREDIT_NOTES_SQL)
        .bind(company_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

    Ok((items, total))
}

/// Génère les lignes de l'écriture de **contre-passation** d'un avoir (DC2).
///
/// Inverse exact de `invoices::generate_invoice_journal_lines` (swap débit↔crédit,
/// montants **positifs**) :
/// - `[0]` Crédit créance (`receivable_account_id`, 1100 d'ordinaire) = HT + TVA
///   (annule la créance TTC). Ce compte est celui que l'écriture de VENTE a
///   débité (Story 15-6a, #473), lu par
///   [`super::invoice_settlements::sale_receivable_account`] — non le réglage
///   débiteurs du moment.
/// - `[1..M]` Débit produit, **une ligne par compte de produit effectif** dont le
///   montant agrégé est `> 0`, triées par `account_id` croissant (annule chaque
///   crédit produit de la facture) — Story 16-1a, décision D5
/// - `[M+1..]` Débit de la TVA : **une ligne par ligne de TVA de la vente**,
///   sur le compte et pour le montant que la vente a crédités (Story 85-1,
///   #525), dans l'ordre reçu. Le générateur écrit le compte que porte chaque
///   [`SaleVatLine`], sans le relire ni le comparer à la vente.
///
/// `lines` = `(line_total, vat_rate, revenue_account_id)` snapshotés depuis la
/// facture ; `vat_lines` = la TVA de la vente, lue par
/// [`super::invoice_settlements::sale_vat_lines`] (leur somme égale la TVA
/// attendue : l'écriture s'équilibre par construction). Elles n'écrivent aucun
/// attribut `vat` (C-1-7) : le codage de l'avoir est à la 85-5.
///
/// # Pourquoi la ventilation doit être ici aussi (D5)
///
/// C'est le point le plus grave de la Story 16-1a. Ventiler côté facture sans
/// toucher l'avoir produirait ceci : une facture créditée sur `3200` serait
/// extournée sur le compte de produit par défaut, mettons `3000`. Les deux
/// écritures ne s'annulent plus → **résidu permanent** au crédit de `3200` et
/// au débit de `3000`. Le bilan reste équilibré, donc rien ne signale l'erreur,
/// mais le compte de résultat est faux. La correction doit vivre dans la même
/// story que sa cause.
///
/// Le troisième membre du triplet est lu sur les **lignes de la facture**
/// (`invoice_lines`), dans la même transaction que la copie vers
/// `credit_note_lines` — les deux valeurs sont donc identiques par construction,
/// mais la source est bien la facture.
///
/// **Nature exacte de la protection** : la transaction verrouille la ligne
/// `invoices` (`SELECT … FOR UPDATE`, cf. étape (1) de [`create_credit_note`]),
/// **pas** les `invoice_lines` elles-mêmes — leur `SELECT` est nu. La cohérence
/// tient donc *indirectement* : le seul écrivain de
/// `invoice_lines.revenue_account_id` après validation est la matérialisation D2
/// de `validate_invoice`, qui détient ce même verrou sur `invoices`. Quiconque
/// ajouterait une **seconde** voie de mutation de cette colonne devrait donc
/// prendre le verrou sur `invoices`, ou poser un verrou dédié : il n'y a rien
/// ici qui l'en empêche.
///
/// *Une exception à cette énumération, relevée en passe 5 et jugée sans effet* :
/// la restauration d'une sauvegarde ([`crate::backup::restore_tables_in_tx`])
/// réécrit `invoice_lines` — colonnes introspectées, `revenue_account_id`
/// comprise — sans prendre ce verrou. Elle ne rompt pas l'invariant pour autant,
/// puisqu'elle remplace `invoice_lines` **et** `credit_note_lines` depuis un même
/// instantané : le miroir facture/avoir reste cohérent, et son `DELETE FROM
/// invoices` se heurterait de toute façon au verrou d'un avoir en vol.
///
/// *(Revue 16-1a : la doc affirmait en passe 1 que le triplet venait du snapshot
/// `credit_note_lines` — faux ; la correction de passe 2 a écrit « verrouillées »
/// — imprécis, aucun `FOR UPDATE` ne porte sur `invoice_lines`. Passe 3.)* `None`
/// (depuis le backfill de 16-1a-bis, une facture dont l'écriture a été
/// retouchée à la main — cf. D-B2) se replie sur
/// `default_revenue_account_id`, exactement comme le faisait tout l'avoir avant
/// la story.
fn generate_credit_note_journal_lines(
    lines: &[(Decimal, Decimal, Option<i64>)],
    receivable_account_id: i64,
    default_revenue_account_id: i64,
    vat_lines: &[SaleVatLine],
) -> Result<Vec<crate::entities::NewJournalEntryLine>, DbError> {
    use crate::entities::NewJournalEntryLine;
    use std::collections::BTreeMap;

    let mut total_ht = Decimal::ZERO;
    // Agrégation HT par compte effectif : miroir strict de la facture (D4/D5).
    let mut ht_by_account: BTreeMap<i64, Decimal> = BTreeMap::new();
    for (line_total, _, revenue_account_id) in lines {
        total_ht += *line_total;
        let effective_account = revenue_account_id.unwrap_or(default_revenue_account_id);
        *ht_by_account
            .entry(effective_account)
            .or_insert(Decimal::ZERO) += *line_total;
    }
    // La TVA est celle de la vente (somme des lignes lues, égale à la TVA
    // attendue : la TVA du pied de la facture selon SA règle — par ligne en
    // `per_line`, par taux en `per_rate`, Story 85-3 —, NE PAS réarrondir).
    let total_vat: Decimal = vat_lines.iter().map(|l| l.amount).sum();

    let mut entry_lines = Vec::with_capacity(1 + ht_by_account.len() + vat_lines.len());
    // (0) Crédit créance TTC = HT + TVA (annule la créance de la facture).
    entry_lines.push(NewJournalEntryLine {
        account_id: receivable_account_id,
        debit: Decimal::ZERO,
        credit: total_ht + total_vat,
        project_id: None,
        // Story 37-3a (AC-5) : les chemins automatiques n'écrivent qu'en CHF.
        foreign: None,
        vat: None,
    });
    // (1..M) Débit produit HT par compte effectif (annule chaque crédit produit).
    // Mêmes clés, mêmes montants, même ordre que la ventilation de la facture :
    // c'est ce qui fait que les deux écritures s'annulent compte par compte.
    for (account_id, amount) in &ht_by_account {
        if *amount > Decimal::ZERO {
            entry_lines.push(NewJournalEntryLine {
                account_id: *account_id,
                debit: *amount,
                credit: Decimal::ZERO,
                project_id: None,
                foreign: None,
                vat: None,
            });
        }
    }

    // (2..N) Débit de la TVA : chaque ligne de la vente, sur son compte, pour son
    // montant (Story 85-1). Aucun attribut `vat` (C-1-7).
    for vat_line in vat_lines {
        entry_lines.push(NewJournalEntryLine {
            account_id: vat_line.account_id,
            debit: vat_line.amount,
            credit: Decimal::ZERO,
            project_id: None,
            foreign: None,
            vat: None,
        });
    }

    Ok(entry_lines)
}

/// Ce que le miroir d'une vente codée recoupe (Story 85-5, AC-3) : les lectures
/// de la vente faites par l'avoir, et les bases attendues par compte effectif.
pub(crate) struct RecoupementVente<'a> {
    /// L'écriture de vente (pour le refus `SALE_VAT_NOT_FOUND`).
    pub sale_entry_id: i64,
    /// La TVA attendue par taux (projection du pied de la facture, sa règle).
    pub expected: &'a std::collections::BTreeMap<Decimal, Decimal>,
    /// Les lignes de TVA de la vente lues par `sale_vat_lines` (85-1).
    pub vat_lines: &'a [SaleVatLine],
    /// La créance lue par `sale_receivable_account`.
    pub receivable_account_id: i64,
    /// Le compte d'arrondi lu par `sale_rounding_account`, si arrondi.
    pub rounding_account_id: Option<i64>,
    /// Les lignes chiffrées de la facture, sommées par compte **effectif**
    /// (le sien, sinon le produit des réglages : résolu comme le générateur de
    /// la vente), montants strictement positifs.
    pub bases_par_compte: &'a std::collections::BTreeMap<i64, Decimal>,
    /// Story 86-4a (AC-12 (ii)) — la forme de la vente : en TDFN, le recoupement
    /// (iii) devient « Σ des bases = créance − arrondi » (des bases TVA comprise
    /// n'égalent jamais les lignes HT de la facture).
    pub ecriture: super::sale_documents_vat::EcritureTva,
}

/// Le **miroir ligne par ligne** de l'écriture de vente codée (Story 85-5,
/// AC-3) : chaque ligne lue, débit et crédit inversés, **même compte, mêmes
/// attributs** (code, rôle lu — jamais nommé ici —, groupe, base déclarée). La
/// créance passe au crédit, les bases et la TVA au débit, l'arrondi s'inverse :
/// une écriture qui ne garde le signe d'aucune ligne ne peut pas se déséquilibrer.
///
/// **Recoupement** avant toute écriture, contre la vente (jamais contre une
/// version modifiée par un mode changé, 87-1a) :
/// (i) les lignes de TVA lues (rôle de [`super::invoice_settlements::SALE_VAT_LINE_ROLES`])
///     sont exactement celles de `sale_vat_lines` (comptes et montants) ;
/// (ii) la créance et l'arrondi lus sont la première ligne au débit et la
///     dernière ligne ;
/// (iii) le reste — les bases — égale, compte par compte, les lignes chiffrées
///     de la facture (D5 de la Story 16-1a) ;
/// (iv) le miroir s'équilibre.
///
/// Sinon `SALE_VAT_NOT_FOUND` (85-1). La liste rendue est **modifiable jusqu'au
/// jugement** de l'étape 4 (interface de 87-1a, AC-3 (b)).
pub(crate) fn miroir_de_la_vente(
    lignes: &[super::invoice_settlements::SaleEntryLine],
    r: &RecoupementVente<'_>,
) -> Result<Vec<crate::entities::NewJournalEntryLine>, DbError> {
    use std::collections::BTreeMap;
    let refus = || DbError::SaleVatNotFound {
        sale_entry_id: r.sale_entry_id,
        expected: r.expected.iter().map(|(t, a)| (*t, *a)).collect(),
    };
    // (ii) La créance : première ligne au débit ; l'arrondi : dernière ligne.
    let i_creance = lignes
        .iter()
        .position(|l| l.debit > Decimal::ZERO)
        .ok_or_else(refus)?;
    if lignes[i_creance].account_id != r.receivable_account_id {
        return Err(refus());
    }
    let i_arrondi = match r.rounding_account_id {
        None => None,
        Some(compte) => {
            let i = lignes.len().checked_sub(1).ok_or_else(refus)?;
            if lignes[i].account_id != compte || i == i_creance {
                return Err(refus());
            }
            Some(i)
        }
    };
    // (i) Les lignes de TVA : rôle lu parmi ceux du lecteur de 85-1.
    let est_tva = |l: &super::invoice_settlements::SaleEntryLine| {
        l.vat
            .as_ref()
            .is_some_and(|v| super::invoice_settlements::SALE_VAT_LINE_ROLES.contains(&v.role))
    };
    let mut lues: Vec<(i64, Decimal)> = lignes
        .iter()
        .enumerate()
        .filter(|(i, l)| *i != i_creance && Some(*i) != i_arrondi && est_tva(l))
        .map(|(_, l)| (l.account_id, l.credit - l.debit))
        .collect();
    let mut attendues: Vec<(i64, Decimal)> = r
        .vat_lines
        .iter()
        .map(|l| (l.account_id, l.amount))
        .collect();
    lues.sort();
    attendues.sort();
    if lues != attendues {
        return Err(refus());
    }
    // (iii) Les bases, par compte.
    let mut bases: BTreeMap<i64, Decimal> = BTreeMap::new();
    for (i, l) in lignes.iter().enumerate() {
        if i == i_creance || Some(i) == i_arrondi || est_tva(l) {
            continue;
        }
        *bases.entry(l.account_id).or_default() += l.credit - l.debit;
    }
    bases.retain(|_, m| !m.is_zero());
    match r.ecriture {
        super::sale_documents_vat::EcritureTva::Effective => {
            if &bases != r.bases_par_compte {
                return Err(refus());
            }
        }
        // Story 86-4a (AC-12 (ii), mutation 16) : Σ des bases TVA comprise =
        // débit de créance − arrondi (`Pied.brut` figé dans l'écriture).
        super::sale_documents_vat::EcritureTva::Tdfn => {
            let somme: Decimal = bases.values().copied().sum();
            let creance = lignes[i_creance].debit - lignes[i_creance].credit;
            let arrondi = i_arrondi
                .map(|i| lignes[i].credit - lignes[i].debit)
                .unwrap_or_default();
            if somme != creance - arrondi {
                return Err(refus());
            }
        }
    }
    // Le miroir.
    let miroir: Vec<crate::entities::NewJournalEntryLine> = lignes
        .iter()
        .map(|l| crate::entities::NewJournalEntryLine {
            account_id: l.account_id,
            debit: l.credit,
            credit: l.debit,
            project_id: None,
            // Story 37-3a (AC-5) : les chemins automatiques n'écrivent qu'en CHF.
            foreign: None,
            vat: l.vat.clone(),
        })
        .collect();
    // (iv) Équilibre.
    let debit: Decimal = miroir.iter().map(|l| l.debit).sum();
    let credit: Decimal = miroir.iter().map(|l| l.credit).sum();
    if debit != credit {
        return Err(refus());
    }
    Ok(miroir)
}

/// Story 87-7b2 (AC-3) — le miroir d'une vente **découpé** selon où se trouve sa
/// TVA : par code, la part du reste différé en `tax_deferred` (sur le compte différé
/// de la facture) et `base_deferred`, le complément en `tax` (sur ses comptes) et
/// `base` ; ordinaire avant différé, groupe de la vente gardé, base jamais déclarée
/// (elle se lit dans le groupe), part nulle non écrite. `None` : les deux parts ne
/// font pas les montants de la vente.
fn decouper_le_miroir(
    miroir: Vec<crate::entities::NewJournalEntryLine>,
    piece: &kesh_core::accounting::vat_mode_transition::PieceOuverte,
) -> Option<Vec<crate::entities::NewJournalEntryLine>> {
    use crate::entities::NewJournalEntryLine;
    use kesh_core::accounting::pied::repartir_au_plus_fort_reste;
    use kesh_core::accounting::vat_lines::VatLineRole;
    use kesh_core::accounting::vat_mode_transition::parts_ordinaires;
    use std::collections::{BTreeMap, BTreeSet};

    let montant = |l: &NewJournalEntryLine| l.debit - l.credit;
    // Une ligne de la part `m` de `l`, au compte et au rôle donnés.
    let part = |l: &NewJournalEntryLine, compte: i64, role: VatLineRole, m: Decimal| {
        let mut x = l.clone();
        x.account_id = compte;
        x.debit = m.max(Decimal::ZERO);
        x.credit = (-m).max(Decimal::ZERO);
        if let Some(v) = x.vat.as_mut() {
            v.role = role;
            v.base_amount = None;
        }
        (!m.is_zero()).then_some(x)
    };
    let ordinaires = parts_ordinaires(piece);
    let restes = piece.restes.get(&piece.piece.genre.cote());
    // Ce que la vente porte par code imposé : (impôt, base).
    let mut totaux: BTreeMap<i64, (Decimal, Decimal)> = BTreeMap::new();
    for l in &miroir {
        if let Some(v) = l.vat.as_ref().filter(|v| v.role.is_tax()) {
            totaux.entry(v.code_id).or_default().0 += montant(l);
        }
    }
    for l in &miroir {
        if let Some(v) = l.vat.as_ref().filter(|v| !v.role.is_tax())
            && let Some(t) = totaux.get_mut(&v.code_id)
        {
            t.1 += montant(l);
        }
    }
    // La base ordinaire de chaque ligne de base (par rang) d'un code imposé.
    let mut base_ordinaire: BTreeMap<usize, Decimal> = BTreeMap::new();
    for (code, (impot, base)) in &totaux {
        let (di, db) = restes
            .and_then(|r| r.imposes.iter().find(|i| i.code_id == *code))
            .map_or((Decimal::ZERO, Decimal::ZERO), |i| (i.impot, i.base));
        let (oi, ob) = ordinaires
            .iter()
            .filter(|p| p.code_id == *code)
            .fold((Decimal::ZERO, Decimal::ZERO), |(i, b), p| {
                (i + p.impot, b + p.base)
            });
        if (di + oi, db + ob) != (*impot, *base) {
            return None;
        }
        let exactes: Vec<(usize, Decimal)> = miroir
            .iter()
            .enumerate()
            .filter(|(_, l)| {
                l.vat
                    .as_ref()
                    .is_some_and(|v| v.code_id == *code && !v.role.is_tax())
            })
            .map(|(i, l)| {
                (
                    i,
                    if base.is_zero() {
                        ob
                    } else {
                        montant(l) * ob / *base
                    },
                )
            })
            .collect();
        base_ordinaire.extend(repartir_au_plus_fort_reste(ob, &exactes).ok()?);
    }
    // Le reste différé d'un code sans impôt, par compte de produit.
    let mut sans_impot: BTreeMap<(i64, i64), Decimal> = restes
        .into_iter()
        .flat_map(|r| &r.sans_impot)
        .map(|x| ((x.code_id, x.compte_id), x.base))
        .collect();
    let mut sortie: Vec<NewJournalEntryLine> = Vec::with_capacity(miroir.len() * 2);
    let mut taxes_faites: BTreeSet<i64> = BTreeSet::new();
    for (i, l) in miroir.iter().enumerate() {
        let Some(v) = &l.vat else {
            sortie.push(l.clone());
            continue;
        };
        if v.role.is_tax() {
            // Une fois par code, à sa première ligne.
            if !taxes_faites.insert(v.code_id) {
                continue;
            }
            sortie.extend(
                ordinaires
                    .iter()
                    .filter(|p| p.code_id == v.code_id)
                    .filter_map(|p| part(l, p.compte_id, VatLineRole::Tax, p.impot)),
            );
            sortie.extend(
                restes
                    .and_then(|r| r.imposes.iter().find(|x| x.code_id == v.code_id))
                    .and_then(|x| part(l, x.compte_differe_id, VatLineRole::TaxDeferred, x.impot)),
            );
            continue;
        }
        let ordinaire = match base_ordinaire.get(&i) {
            Some(b) => *b,
            None => match sans_impot.get_mut(&(v.code_id, l.account_id)) {
                Some(differe) => {
                    let pris = montant(l).min(*differe);
                    *differe -= pris;
                    montant(l) - pris
                }
                None => montant(l),
            },
        };
        sortie.extend(part(l, l.account_id, VatLineRole::Base, ordinaire));
        sortie.extend(part(
            l,
            l.account_id,
            VatLineRole::BaseDeferred,
            montant(l) - ordinaire,
        ));
    }
    sans_impot.values().all(Decimal::is_zero).then_some(sortie)
}

/// Crée et émet un avoir total contre-passant une facture validée (single-step,
/// DC5). Transaction atomique miroir de `invoices::validate_invoice`.
///
/// # L'avoir codé (Story 85-5, refs #391)
///
/// L'écriture de l'avoir, datée de l'avoir, est le **miroir ligne par ligne** de
/// l'écriture de vente codée ([`miroir_de_la_vente`] : codes, rôles, groupes et
/// bases déclarées repris), **décidé** par
/// [`super::diminutions_tva::decider_codage_diminution`] à la position de
/// l'étape 4 (après la séquence (5), juste avant l'écriture (7)) ; sinon le
/// **repli** : l'écriture d'avant, sans code, et l'avertissement de la décision
/// (`IssuedCreditNote::warnings`, `vatWarnings` à l'audit). Les lignes de la
/// vente sont lues **une fois** ([`super::invoice_settlements::sale_entry_lines`]).
/// Les comptes verrouillés en (3 ter) couvrent la version codée et le repli
/// (mêmes comptes, lus sur la vente).
///
/// **Le compte de l'avoir** (Story 87-1a, AC-7 ; Story 87-3a, AC-11, revue P5) :
/// le miroir contre-passe chaque ligne de la vente sur son compte et avec son
/// rôle, quelle que soit la date de l'avoir (vente en reçu : compte différé,
/// C-0-21, C-1a-20 ; vente en convenu : TVA due, y compris par un avoir daté
/// d'une année en reçu — sans transition vivante, la TVA de la vente est encore
/// sur la TVA due). Sous une transition convenu ↔ reçu vivante (Story 87-7b2),
/// le miroir se découpe selon où se trouve la TVA ([`decouper_le_miroir`]), et
/// l'avoir daté d'avant elle, ou sans code TVA, est refusé
/// (`VAT_TRANSITION_POSTED_FOR_PIECE`). Le repli écrit sur les comptes de TVA de
/// la vente tels que lus.
///
/// # Les comptes de l'avoir (Story 15-6a, #473, #523)
///
/// La contre-passation vise les **comptes que la vente a mouvementés** : la
/// **créance** et l'**arrondi** sont relus sur l'écriture de vente
/// ([`super::invoice_settlements::sale_receivable_account`],
/// [`super::invoice_settlements::sale_rounding_account`]), les **comptes de
/// produit** sur les lignes de la facture (D5), la **TVA** sur les lignes de
/// TVA de l'écriture de vente ([`super::invoice_settlements::sale_vat_lines`],
/// Story 85-1, #525). Seul le **produit de repli** des lignes sans compte
/// (D-B2) vient encore des réglages du moment.
///
/// # Ordre des locks
///
/// ```text
/// (1) invoices                       FOR UPDATE
///     invoice_settlements            FOR UPDATE   (garde 25-4-a)
///     credit_notes (avoir existant)  FOR UPDATE
/// (2 bis) vat_rates                  lu SANS verrou (Story tva1-2a)
/// (2 bis) vat_years                  lu SANS verrou (statut de la date de l'avoir,
///                                    Story 87-1a)
/// (3) company_invoice_settings       FOR UPDATE   (get_or_create_default_in_tx)
/// (3 bis) lecture SANS verrou : créance, arrondi et comptes de TVA de la vente
/// (3 ter) accounts — tous les comptes que l'avoir écrit, LOCK IN SHARE MODE, par id
///         (dont les comptes de TVA lus sur la vente)
/// (4) fiscal_years                   FOR UPDATE
/// (5) credit_note_number_sequences   FOR UPDATE
/// (7) journal_entries / journal_entry_lines (S de clé étrangère sur chaque compte)
/// ```
///
/// # Les taux de la facture (Story tva1-2a, #395, choix C-2-2)
///
/// L'avoir reprend les taux des lignes chiffrées de la facture et les juge **à
/// la date de la facture créditée** (`invoice.date`), non à la sienne : il réduit
/// la contre-prestation d'une prestation passée, au taux de cette prestation. Un
/// taux qui n'y était pas en vigueur, ou qui a été désactivé depuis la
/// validation, refuse l'avoir — [`DbError::VatRatesNotValidAtDate`], `basis =
/// InvoiceDate` —, après les contrôles de la facture et avant les réglages et
/// la numérotation : rien n'est écrit. Lecture simple dans la transaction, sans
/// verrou (même dette de la milliseconde que la validation).
///
/// La règle de l'epic est au doc-comment canonique de
/// [`super::invoices::validate_invoice`] : l'ordre est une **convention qui
/// réduit la fréquence** des interblocages, il ne les exclut pas, et la
/// **défense est le rejeu** de la route (`POST /api/v1/credit-notes`, rejouée
/// sur interblocage — Story 15-5e2). Propre à l'avoir : la ligne des réglages,
/// prise avant les comptes, le sérialise avec la validation et la saisie
/// fournisseur, qui la prennent aussi avant l'exercice ; deux avoirs simultanés
/// ne se sérialisent que là (S contre S sur les comptes ne bloque pas).
pub async fn create_credit_note(
    pool: &MySqlPool,
    new: NewCreditNote,
    acteur: Acteur,
) -> Result<IssuedCreditNote, DbError> {
    use crate::entities::{Journal, NewJournalEntry};
    use crate::repositories::{
        company_invoice_settings, credit_note_number_sequences, fiscal_years, journal_entries,
    };
    use kesh_core::invoice_format;

    let NewCreditNote {
        company_id,
        invoice_id,
        date,
    } = new;

    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        // (1) Lock facture d'origine + checks métier.
        let invoice = sqlx::query_as::<_, crate::entities::Invoice>(sqlx::AssertSqlSafe(format!(
            "{} FOR UPDATE",
            super::invoices::FIND_INVOICE_SCOPED_SQL
        )))
        .bind(invoice_id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let invoice = match invoice {
            None => return Err(DbError::NotFound),
            Some(inv) if inv.status != "validated" => {
                return Err(DbError::IllegalStateTransition(format!(
                    "un avoir ne peut viser qu'une facture validée (statut actuel : '{}')",
                    inv.status
                )));
            }
            Some(inv) => inv,
        };

        // AC2bis, refondue par la Story 25-4-a (#456) : pas d'avoir sur une
        // facture ENCAISSÉE, même en partie. L'avoir contre-passe tout le TTC ;
        // sur une facture réglée, la créance deviendrait créditrice du montant
        // encaissé, et Kesh n'a ni remboursement ni imputation pour le dénouer
        // (#471 porte la levée de ce refus).
        //
        // ⛔ **Une ligne de règlement OU `paid_at`** — jamais `paid_at` seul :
        // depuis la 24-2, il n'est posé qu'au solde.
        //
        // ⛔ **Lecture VERROUILLANTE, et après le verrou de la facture** (leçon
        // de la 25-3-b) : sous REPEATABLE READ, une lecture simple fige
        // l'instantané. Un règlement commité pendant que nous attendions le
        // verrou de la facture doit être vu ici.
        let settlement: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM invoice_settlements \
             WHERE invoice_id = ? AND company_id = ? ORDER BY id LIMIT 1 FOR UPDATE",
        )
        .bind(invoice_id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if settlement.is_some() || invoice.paid_at.is_some() {
            return Err(DbError::CreditNoteBlockedBySettlement {
                invoice_id,
                settlement_id: settlement,
                invoice_number: invoice.invoice_number.clone(),
            });
        }

        // AC3 : une seule note de crédit par facture (UNIQUE(invoice_id) en DB ;
        // check explicite pour une erreur métier claire plutôt qu'une FK 1062).
        let existing: Option<i64> =
            sqlx::query_scalar("SELECT id FROM credit_notes WHERE invoice_id = ? FOR UPDATE")
                .bind(invoice_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?;
        if existing.is_some() {
            return Err(DbError::IllegalStateTransition(
                "cette facture a déjà un avoir".into(),
            ));
        }

        // Story 87-7b2 (AC-3, AC-4, C-0-30) — après les verrous de la facture, de ses
        // règlements et de ses avoirs : sous une transition vivante, l'avoir est
        // admis à partir de la date de la dernière.
        super::vat_mode_transitions::refuser_avoir_avant_transition_in(
            &mut tx, company_id, invoice_id, date,
        )
        .await?;

        // (2) Snapshot des lignes de la facture. Liste de colonnes partagée
        // avec `invoices` (Story 16-1a) : dupliquée, elle avait déjà manqué
        // l'ajout d'une colonne sans que la compilation le signale.
        let invoice_lines = sqlx::query_as::<_, InvoiceLine>(sqlx::AssertSqlSafe(format!(
            "SELECT {} FROM invoice_lines WHERE invoice_id = ? ORDER BY position",
            super::invoices::LINE_COLUMNS
        )))
        .bind(invoice_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;

        // (2 bis) Story tva1-2a (#395, AC-7, choix C-2-2) — les taux des lignes
        // chiffrées recopiées, jugés à la date de la FACTURE créditée, avant les
        // réglages et la numérotation. Lecture sans verrou, dans la transaction.
        // Taux suisses seuls (Story 81-1c, C-1c-14 : les documents de Kesh sont
        // suisses).
        super::vat_rates::ensure_rates_valid(
            &mut *tx,
            company_id,
            kesh_core::accounting::juridiction::Juridiction::CH,
            super::vat_rates::PorteeTaux::ALaDate(invoice.date),
            crate::errors::VatRateBasis::InvoiceDate,
            &super::vat_rates::rates_of_priced_lines(&invoice_lines),
        )
        .await?;
        // (2 bis, suite) Story 87-1a (AC-7 (b), C-1a-17) — le statut TVA de la
        // DATE DE L'AVOIR (C-0-6), lu UNE fois, sans verrou, avec les taux : il
        // définit le mode de l'avoir (seulement à une date servie) et la décision
        // de (6 quater) le reçoit sans le relire (C-5-15).
        let statut = super::vat_settings::status_at_on(&mut tx, company_id, date).await?;

        // (3) Config company (lazy create + lock).
        //
        // ⛔ La CRÉANCE ne vient plus des réglages (Story 15-6a, #473) : ils
        // disent quel compte débitera la prochaine facture, pas celui que
        // celle-ci a débité. Elle se lit en (3 bis) sur l'écriture de vente, et
        // un réglage débiteurs vide n'empêche plus d'émettre un avoir. De même la
        // TVA (Story 85-1, #525) : elle se lit sur l'écriture de vente. Vient
        // encore des réglages le produit de REPLI des lignes sans compte (D-B2,
        // exigé ici comme avant).
        let settings =
            company_invoice_settings::get_or_create_default_in_tx(&mut tx, company_id).await?;
        let revenue_account_id = settings
            .default_revenue_account_id
            .ok_or_else(|| DbError::ConfigurationRequired("default_revenue_account_id".into()))?;

        // (3 bis) Les comptes de la VENTE (Story 15-6a, #473, #523 ; 85-1, #525) :
        // la créance (première ligne au débit), si la facture porte un arrondi le
        // compte d'arrondi (dernière ligne, recoupée avec l'arrondi figé), et les
        // lignes de TVA (recoupées avec la TVA attendue des lignes chiffrées). Lectures
        // simples : les lignes d'une écriture de vente sont gelées. L'ÉTAT de ces
        // comptes, lui, ne l'est pas — il se lit sous verrou en (3 ter).
        let sale_entry_id = invoice
            .journal_entry_id
            .ok_or_else(|| DbError::Invariant("facture validée sans écriture de vente".into()))?;
        let receivable_account_id =
            super::invoice_settlements::sale_receivable_account(&mut tx, company_id, sale_entry_id)
                .await?
                .ok_or_else(|| {
                    DbError::Invariant("écriture de vente sans ligne de débit".into())
                })?;
        let rounding_amount = invoice.rounding_amount;
        // ⛔ Un arrondi NUL n'exige aucun compte — factures émises sans arrondi,
        // antérieures comprises (validation P3 de la 25-4-c4-a).
        let rounding_account_id = if rounding_amount.is_zero() {
            None
        } else {
            Some(
                super::invoice_settlements::sale_rounding_account(
                    &mut tx,
                    company_id,
                    sale_entry_id,
                    rounding_amount,
                )
                .await?,
            )
        };

        // Story 85-5 (AC-3) — les lignes de l'écriture de vente, lues UNE fois
        // (la décision de l'étape 4 les reçoit, sans relecture). Story 86-4a
        // (AC-12, AC-13) : lues AVANT la TVA de la vente, pour en tirer la forme
        // — une vente en TDFN n'a aucune ligne de TVA, et la TVA attendue au taux
        // légal rendrait `SALE_VAT_NOT_FOUND` à tout avoir (mutation 12).
        let lignes_vente =
            super::invoice_settlements::sale_entry_lines(&mut tx, company_id, sale_entry_id)
                .await?;
        let forme_vente =
            super::diminutions_tva::forme_de_la_vente(&mut tx, company_id, &lignes_vente).await?;
        let ecriture = if forme_vente.est_tdfn() {
            super::sale_documents_vat::EcritureTva::Tdfn
        } else {
            super::sale_documents_vat::EcritureTva::Effective
        };

        // La TVA attendue : lignes CHIFFRÉES de la facture (même filtre que
        // `triplets` ci-dessous), puis ses lignes lues sur la vente. Une seule
        // liste, d'où se tirent les comptes du verrou, ceux des archivés et les
        // lignes du générateur (C-1-11) ; entre ici et le verrou, rien ne
        // verrouille ni n'écrit. Story 85-3 (AC-11) : la projection du PIED de la
        // facture, selon la règle de la FACTURE (`invoice.vat_rounding`) — celle
        // que l'écriture de vente a écrite ; calculée par ligne sur une facture
        // `per_rate`, elle ne la retrouverait pas (`SALE_VAT_NOT_FOUND`). Story
        // 86-4a (AC-12 (i)) : vide pour une vente en TDFN.
        let expected_vat = match ecriture {
            super::sale_documents_vat::EcritureTva::Tdfn => std::collections::BTreeMap::new(),
            super::sale_documents_vat::EcritureTva::Effective => super::invoices::pied_des_lignes(
                &invoice_lines
                    .iter()
                    .filter(|l| l.line_type.is_priced())
                    .map(super::invoices::ligne_pied_de_facture)
                    .collect::<Vec<_>>(),
                invoice.vat_rounding,
                kesh_core::accounting::pied::ArrondiPied::Fige(Decimal::ZERO),
            )?
            .tva_attendue_par_taux(),
        };
        let vat_lines: Vec<SaleVatLine> = super::invoice_settlements::sale_vat_lines(
            &mut tx,
            company_id,
            sale_entry_id,
            &expected_vat,
            rounding_amount,
        )
        .await?;

        // (3 bis, suite) Si la vente est codée, son miroir recoupé (le refus
        // éventuel ne remonte que si l'étape 4 est atteinte, ou si l'étape 0
        // écrit le miroir sans code d'une vente à TVA comprise — cas (c) ;
        // tout autre repli décidé n'en dépend pas). Les bases attendues : les
        // lignes chiffrées, par compte EFFECTIF résolu comme le générateur de la
        // vente (85-3 P2-L4).
        let miroir: Option<Result<Vec<crate::entities::NewJournalEntryLine>, DbError>> =
            if super::diminutions_tva::ecriture_de_vente_codee(&lignes_vente) {
                let mut bases_par_compte: std::collections::BTreeMap<i64, Decimal> =
                    std::collections::BTreeMap::new();
                for l in invoice_lines.iter().filter(|l| l.line_type.is_priced()) {
                    *bases_par_compte
                        .entry(l.revenue_account_id.unwrap_or(revenue_account_id))
                        .or_default() += l.line_total;
                }
                bases_par_compte.retain(|_, m| !m.is_zero());
                Some(miroir_de_la_vente(
                    &lignes_vente,
                    &RecoupementVente {
                        sale_entry_id,
                        expected: &expected_vat,
                        vat_lines: &vat_lines,
                        receivable_account_id,
                        rounding_account_id,
                        bases_par_compte: &bases_par_compte,
                        ecriture,
                    },
                ))
            } else {
                None
            };

        // (3 bis, fin) Story 87-7b2 (AC-3) — sous une transition vivante, le miroir
        // se découpe : part en attente, part déjà déclarée. Sans transition vivante,
        // une transition retouchée qui contribue encore au différé garde son refus.
        let sous_transition = super::vat_mode_transitions::facture_sous_transition_in(
            &mut tx,
            company_id,
            invoice_id,
            sale_entry_id,
        )
        .await?;
        if sous_transition.is_none() {
            super::vat_mode_transitions::refuser_si_transition_in(
                &mut tx,
                company_id,
                super::vat_transfert::PieceRef::Invoice(invoice_id),
                super::vat_mode_transitions::GesteSurPiece::AvoirSansCode,
            )
            .await?;
        }
        let miroir = match (miroir, &sous_transition) {
            (Some(Ok(lignes)), Some((piece, _))) => Some(
                decouper_le_miroir(lignes, piece).ok_or_else(|| DbError::SaleVatNotFound {
                    sale_entry_id,
                    expected: expected_vat.iter().map(|(t, a)| (*t, *a)).collect(),
                }),
            ),
            (m, _) => m,
        };

        // (3 ter) Tous les comptes que l'avoir écrira, verrouillés EN PARTAGE,
        // en une requête, par identifiant, AVANT l'exercice (Story 15-6a, AC6 ;
        // choix C-15-6-24, C-15-6-29, C-15-6-32).
        //
        // Pourquoi un verrou : fermer une COURSE DE LECTURE. Sous REPEATABLE
        // READ, une lecture simple rend l'instantané de la transaction — ouvert
        // dès le snapshot des lignes (2) — et ne voit pas un archivage validé
        // depuis ; c'est le trou de la garde `active` de `create_in_tx`. Lu ici
        // sous verrou, `active` est frais, et un archivage concurrent
        // (`UPDATE accounts`, verrou exclusif) attend la fin de l'avoir au lieu
        // de le précéder.
        //
        // Pourquoi PARTAGÉ : c'est assez pour faire attendre un `UPDATE`, et S
        // contre S ne bloque pas — l'insertion des lignes reprend de toute façon
        // un S de clé étrangère sur chaque compte écrit. Un exclusif ajouterait
        // un cycle avec les flux qui tiennent la créance en S (rapprochement).
        //
        // Pourquoi TOUS les comptes écrits : la course de lecture vaut pour
        // chacun — créance et arrondi de la vente, comptes de TVA de la vente
        // (les mêmes lignes que le générateur écrit), comptes de produit effectifs. La
        // 6 ter lit `active` dans ce résultat, non dans une lecture simple.
        //
        // Pourquoi avant l'exercice : convention du doc-comment canonique de
        // `validate_invoice` (comptes → exercice), qui réduit la fréquence des
        // interblocages sans les exclure ; la défense est le rejeu de la route.
        // Story 49-1a (AC9 b) : seules les lignes chiffrées postent ; une ligne
        // non chiffrée (compte `NULL`) ne fait ni verrouiller ni exiger le
        // compte par défaut.
        let triplets: Vec<(Decimal, Decimal, Option<i64>)> = invoice_lines
            .iter()
            .filter(|l| l.line_type.is_priced())
            .map(|l| (l.line_total, l.vat_rate, l.revenue_account_id))
            .collect();
        // Sous une transition, les comptes de TVA sont ceux du miroir découpé.
        let vat_account_ids: Vec<i64> = match (&sous_transition, &miroir) {
            (Some(_), Some(Ok(lignes))) => lignes
                .iter()
                .filter(|l| l.vat.as_ref().is_some_and(|v| v.role.is_tax()))
                .map(|l| l.account_id)
                .collect(),
            _ => vat_lines.iter().map(|l| l.account_id).collect(),
        };
        // #571 — les comptes de produit effectifs se dérivent UNE fois : le verrou
        // (ci-dessous) et le contrôle des archivés (6 ter) lisent ce même résultat.
        let sites = revenue_sites(&invoice_lines, revenue_account_id);
        // Story 85-5 : les comptes du miroir (les lignes lues de la vente) ; un
        // miroir recoupé n'en ajoute aucun, ils sont listés par défense.
        let comptes_du_miroir: Vec<i64> = match &miroir {
            Some(Ok(l)) => l.iter().map(|x| x.account_id).collect(),
            Some(Err(_)) | None => Vec::new(),
        };
        let mut ids: Vec<i64> = std::iter::once(receivable_account_id)
            .chain(rounding_account_id)
            .chain(vat_account_ids.iter().copied())
            .chain(sites.iter().map(|(_, a)| *a))
            .chain(comptes_du_miroir)
            .collect();
        ids.sort_unstable();
        ids.dedup();
        let locked =
            company_invoice_settings::lock_designated_accounts_in_tx(&mut tx, company_id, &ids)
                .await?;
        let locked = locked.accounts();
        // Ligne absente : compte d'une autre société sur une écriture ou une
        // ligne corrompue — inatteignable par l'application (aucune clé
        // étrangère ne porte la société, un `UPDATE` direct y parvient).
        if locked.len() != ids.len() {
            return Err(DbError::Invariant(
                "compte de l'avoir introuvable dans la société".into(),
            ));
        }
        // Créance, arrondi, TVA de la vente archivés → refus nommé, avant l'exercice.
        // Les comptes de produit archivés restent à la 6 ter, à sa place.
        let archived: Vec<crate::errors::ArchivedAccount> = locked
            .iter()
            .filter(|a| {
                !a.active
                    && (a.id == receivable_account_id
                        || Some(a.id) == rounding_account_id
                        || vat_account_ids.contains(&a.id))
            })
            .map(|a| crate::errors::ArchivedAccount {
                account_id: a.id,
                account_number: Some(a.number.clone()),
            })
            .collect();
        if !archived.is_empty() {
            return Err(DbError::CreditNoteAccountsArchived(archived));
        }
        let locked_accounts: std::collections::HashMap<i64, (bool, String)> = locked
            .iter()
            .map(|a| (a.id, (a.active, a.number.clone())))
            .collect();

        // (4) Exercice ouvert couvrant la date de l'avoir (DC10).
        let fy = fiscal_years::find_open_covering_date(&mut tx, company_id, date)
            .await?
            .ok_or(DbError::FiscalYearInvalid)?;

        // (5) Numéro d'avoir (séquence dédiée).
        let seq = credit_note_number_sequences::next_number_for(&mut tx, company_id, fy.id).await?;
        let year = fy
            .start_date
            .format("%Y")
            .to_string()
            .parse::<i32>()
            .ok()
            .ok_or_else(|| {
                DbError::Invariant(format!(
                    "fiscal_year start_date inattendu : {}",
                    fy.start_date
                ))
            })?;
        // Story 35-1 (#948, D4) : un numéro impossible à produire est un refus
        // typé (400 `NUMBER_FORMAT_UNRENDERABLE`), non un 500 ; la transaction est
        // annulée et le numéro tiré avec elle.
        let credit_note_number =
            invoice_format::render(&settings.credit_note_number_format, year, &fy.name, seq)
                .map_err(|e| {
                    DbError::number_render_failed(
                        NumberedDocument::CreditNote,
                        &e,
                        &settings.credit_note_number_format,
                        &fy.name,
                    )
                })?;

        // (6) Libellé écriture : « Avoir AV-… (annule F-…) - Contact ».
        let contact_name: String =
            sqlx::query_scalar("SELECT name FROM contacts WHERE id = ? AND company_id = ?")
                .bind(invoice.contact_id)
                .bind(company_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?
                .ok_or(DbError::NotFound)?;
        let invoice_number = invoice.invoice_number.clone().unwrap_or_default();
        let entry_description =
            format!("Avoir {credit_note_number} (annule {invoice_number}) - {contact_name}");

        // (6 bis) Story 16-1a (D4-bis / AC13-bis) — avoir sur une pièce
        // entièrement à zéro : même bug latent que côté facture (ligne
        // d'écriture `debit = 0, credit = 0` → violation de
        // `chk_jel_debit_credit_exclusive` → 500 SQL). Erreur métier avant
        // toute construction d'écriture. `line_total >= 0` (CHECK DB), donc une
        // somme nulle implique des lignes toutes nulles, donc une TVA nulle.
        let total_ht: Decimal = invoice_lines.iter().map(|l| l.line_total).sum();
        if total_ht == Decimal::ZERO {
            return Err(DbError::InvalidInput("creditNoteTotalZero".into()));
        }

        // (6 ter) Story 16-1a (D5-bis / AC11-bis) — un compte ventilé sur la
        // facture a pu être archivé depuis sa validation : `accounts::archive`
        // ne consulte pas `invoice_lines`. La contre-passation ne peut alors
        // pas être postée (la garde `active` de `create_in_tx` est
        // inconditionnelle), et se replier sur le défaut société recréerait
        // exactement le résidu que D5 combat. L'avoir échoue donc — mais en
        // nommant la ligne et le compte à réactiver, au lieu du
        // `400 INACTIVE_OR_INVALID_ACCOUNTS` générique.
        //
        // `active` UNIQUEMENT : ni `postable` ni `account_type` ne sont
        // re-vérifiés. La contre-passation doit viser les **mêmes** comptes que
        // l'écriture d'origine, quelle qu'ait été leur évolution de
        // configuration entre-temps. Seule l'inactivité est bloquante, parce
        // qu'elle l'est en base.
        {
            // Story 49-1a (AC9 b) : les lignes chiffrées seules — `sites` est le
            // résultat de `revenue_sites`, dérivé en (3 ter) et déjà verrouillé.
            // ⚠️ `active` se lit dans le résultat du verrou (3 ter), jamais dans
            // une lecture simple : sous REPEATABLE READ, celle-ci rendrait
            // l'instantané d'avant le verrou (Story 15-6a, AC6). Chaque compte
            // y est présent — la ligne absente a été refusée en (3 ter).
            let inactive = |account_id: &i64| {
                !locked_accounts
                    .get(account_id)
                    .is_some_and(|(active, _)| *active)
            };
            if sites.iter().any(|(_, a)| inactive(a)) {
                let mut rejected: Vec<crate::errors::RejectedRevenueAccount> = sites
                    .iter()
                    .filter(|(_, a)| inactive(a))
                    .map(
                        |(position, account_id)| crate::errors::RejectedRevenueAccount {
                            line_number: if *position == 0 {
                                None
                            } else {
                                Some(*position)
                            },
                            account_id: *account_id,
                            account_number: locked_accounts
                                .get(account_id)
                                .map(|(_, number)| number.clone()),
                            reason: crate::errors::RevenueAccountRejection::Inactive,
                        },
                    )
                    .collect();
                rejected.sort_by_key(|r| (r.line_number.is_some(), r.line_number, r.account_id));
                rejected.dedup_by_key(|r| (r.line_number, r.account_id));
                return Err(DbError::CreditNoteRevenueAccountsArchived(rejected));
            }
            // Story 37-3a (AC-5) — un compte de produit en devise est refusé
            // (400 `ACCOUNT_IN_FOREIGN_CURRENCY`) : l'avoir s'écrit en CHF.
            let ids: Vec<i64> = sites.iter().map(|(_, a)| *a).collect();
            super::accounts::refuse_foreign_currency_accounts_in_tx(&mut tx, company_id, &ids)
                .await?;
        }

        // (6 quater) Story 85-5 (AC-1) — la DÉCISION de codage, à la position de
        // l'étape 4 : après les verrous du flux (comptes (3 ter), exercice (4),
        // séquence (5)), juste avant l'écriture, ordre « exercice, comptes, puis
        // `vat_returns` en partagé » (C-0-13). Le statut TVA de la date de
        // l'avoir, lu une fois en (2 bis) et passé sans relecture (Story 87-1a,
        // C-1a-17), et les lignes de la vente lues en (3 bis).
        let contexte = super::diminutions_tva::ContexteDecision {
            lignes_vente: &lignes_vente,
            document_code: true,
            statut: &statut,
            forme_vente,
            invoice_id,
        };
        // Story 86-4a (revue de code P1, HIGH-1 ; P2, MEDIUM-1) et 86-4c (AC-9) :
        // une vente TDFN **à TVA comprise** (une base porte un code de vente à
        // catégorie de taux, code d'activité ou non) porte de la TVA légale dans
        // ses bases, sans ligne de TVA ; tout repli de son avoir (étape 0 cas (c),
        // ou repli de l'étape 4 : code inutilisable, code d'achat) écrit le miroir
        // recoupé de la vente **sans code** — créance créditée TVA comprise —,
        // jamais l'écriture d'avant, hors taxe. Une vente TDFN **sans** TVA
        // comprise (bases à codes sans catégorie : exportations, prestations
        // exonérées) n'a aucune TVA : l'écriture d'avant y est exacte (HT = TTC) et
        // garde le comportement de l'Epic 85, même si son miroir ne se recoupe pas.
        // Copie gardée avant que l'étape 4 ne prenne le miroir.
        let tdfn_tva_comprise = forme_vente.a_une_tva_comprise();
        let miroir_tdfn: Option<Vec<crate::entities::NewJournalEntryLine>> =
            match (&miroir, tdfn_tva_comprise) {
                (Some(Ok(lignes)), true) => Some(lignes.clone()),
                _ => None,
            };
        let sans_code = |lignes: Option<Vec<crate::entities::NewJournalEntryLine>>| {
            lignes
                .ok_or_else(|| {
                    DbError::Invariant("avoir : miroir sans code d'une vente non codée".into())
                })
                .map(|l| {
                    l.into_iter()
                        .map(|mut x| {
                            x.vat = None;
                            x
                        })
                        .collect::<Vec<_>>()
                })
        };
        let mut miroir = miroir;
        let version_codee = || {
            miroir.take().unwrap_or_else(|| {
                Err(DbError::Invariant(
                    "avoir : version codée demandée pour une vente non codée".into(),
                ))
            })
        };
        let decision = super::diminutions_tva::decider_codage_diminution(
            &mut tx,
            company_id,
            date,
            &contexte,
            &super::diminutions_tva::ETAPES,
            version_codee,
        )
        .await?;

        // Story 87-7b2 (AC-5) — sans code, la TVA en attente ne serait pas soldée,
        // et celle déjà déclarée pas corrigée au formulaire : refusé.
        if let Some((_, journal_entry_ids)) = &sous_transition
            && !matches!(
                decision,
                super::diminutions_tva::DecisionDiminution::Coder(_)
            )
        {
            return Err(DbError::VatTransitionPostedForPiece {
                geste: super::vat_mode_transitions::GesteSurPiece::AvoirSansCode,
                piece: super::vat_transfert::PieceRef::Invoice(invoice_id),
                journal_entry_ids: journal_entry_ids.clone(),
            });
        }

        // (7) L'écriture : le miroir décidé, ou le repli (triplets de (3 ter)).
        let repli = || -> Result<Vec<crate::entities::NewJournalEntryLine>, DbError> {
            let mut entry_lines = generate_credit_note_journal_lines(
                &triplets,
                receivable_account_id,
                revenue_account_id,
                &vat_lines,
            )?;
            // (7 bis) Story 25-4-c4-a (#494) — l'arrondi à 5 centimes de la
            // facture, RECOPIÉ et contre-passé : l'avoir éteint exactement le TTC
            // arrondi. Le crédit de créance (ligne 0, qui reste la première au
            // crédit) en est ajusté ; l'écart passe en ligne finale, au DÉBIT du
            // compte d'arrondi s'il était positif sur la facture, au CRÉDIT s'il
            // était négatif.
            //
            // ⛔ Le compte est celui que la VENTE a mouvementé (Story 15-6a,
            // #523), lu en (3 bis) et contrôlé actif sous verrou en (3 ter) — non
            // celui que les réglages désignent aujourd'hui : sinon l'ancien compte
            // garderait l'écart et le nouveau prendrait l'opposé. (Le miroir
            // codé, lui, inverse la ligne d'arrondi lue sur la vente.)
            if let Some(rounding_account_id) = rounding_account_id {
                entry_lines[0].credit += rounding_amount;
                entry_lines.push(crate::entities::NewJournalEntryLine {
                    account_id: rounding_account_id,
                    debit: if rounding_amount > Decimal::ZERO {
                        rounding_amount
                    } else {
                        Decimal::ZERO
                    },
                    credit: if rounding_amount < Decimal::ZERO {
                        -rounding_amount
                    } else {
                        Decimal::ZERO
                    },
                    project_id: None,
                    foreign: None,
                    vat: None,
                });
            }
            Ok(entry_lines)
        };
        // `match` exhaustif, sans bras par défaut (C-5-15 : la variante de 86-4a
        // fait rougir ce site).
        let (entry_lines, mut warnings) = match decision {
            super::diminutions_tva::DecisionDiminution::Coder(lignes) => (lignes, Vec::new()),
            super::diminutions_tva::DecisionDiminution::ReplierSignale(avertissement)
                if tdfn_tva_comprise =>
            {
                (sans_code(miroir_tdfn)?, vec![avertissement])
            }
            super::diminutions_tva::DecisionDiminution::ReplierSignale(avertissement) => {
                (repli()?, vec![avertissement])
            }
            super::diminutions_tva::DecisionDiminution::ReplierSansAvertissement
                if tdfn_tva_comprise =>
            {
                (sans_code(miroir_tdfn)?, Vec::new())
            }
            super::diminutions_tva::DecisionDiminution::ReplierSansAvertissement => {
                (repli()?, Vec::new())
            }
            // Story 86-4a (AC-13 cas (c)) : le miroir des bases de la vente en
            // TDFN (montants TVA comprise relus, recoupés), codes retirés, aucune
            // ligne de TVA. Le miroir n'a pas été pris (l'étape 0 conclut avant
            // l'étape 4) ; son refus de recoupement remonte tel quel.
            super::diminutions_tva::DecisionDiminution::MiroirSansCode(avertissement) => (
                sans_code(miroir.take().transpose()?)?,
                avertissement.into_iter().collect(),
            ),
        };
        let journal: Journal = settings.default_sales_journal;
        let code_du_groupe = super::sale_documents_vat::code_du_groupe(&entry_lines);
        let je = journal_entries::create_in_tx(
            &mut tx,
            fy.id,
            acteur,
            NewJournalEntry {
                company_id,
                entry_date: date,
                journal,
                description: entry_description,
                // Story 19-4 : l'avoir HÉRITE le projet de sa facture d'origine —
                // la contre-passation reprend le même tag, donc net par projet = 0
                // après annulation. Volontairement SANS re-check archivé (annuler
                // une facture d'un projet archivé doit rester possible — miroir
                // pay/cancel-after-archive 19-3, DC3).
                project_id: invoice.project_id,
                lines: entry_lines,
            },
            // Flux automatique (avoir) : garde de postabilité désactivée
            // (Story 14-3b, D-A0).
            false,
        )
        .await?;
        // Story 86-4a (AC-11, C-4a-5) : les avertissements du taux net de
        // l'écriture (et eux seuls, C-5-8), `line` = position de la ligne d'avoir
        // (les lignes d'avoir reprennent les positions de la facture).
        warnings.extend(super::sale_documents_vat::avertissements_de_taux_net(
            &je.vat_warnings,
            &code_du_groupe,
            &invoice_lines,
        ));

        // (8) total_amount = HT (Σ line_total), miroir invoices.total_amount.
        // Déjà calculé en (6 bis) pour la garde « pièce à zéro ».

        // (9) INSERT credit_notes (status='issued', single-step DC5).
        let cn_id: i64 = sqlx::query(
            "INSERT INTO credit_notes \
             (company_id, contact_id, invoice_id, credit_note_number, status, date, \
              total_amount, rounding_amount, journal_entry_id, vat_rounding) \
             VALUES (?, ?, ?, ?, 'issued', ?, ?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind(invoice.contact_id)
        .bind(invoice_id)
        .bind(&credit_note_number)
        .bind(date)
        .bind(total_ht)
        .bind(rounding_amount)
        .bind(je.entry.id)
        // Story 85-2 (C-0-6) : la règle d'arrondi de la facture, recopiée
        // telle quelle (copie d'identité ; la règle vient avec 85-5).
        .bind(invoice.vat_rounding.as_str())
        .execute(&mut *tx)
        .await
        // Story 35-1 (#948, D5) : un numéro d'avoir déjà attribué dans la société
        // (`uq_credit_notes_number`) est le refus typé de D4, cause `duplicate`,
        // et non le générique `409 RESOURCE_CONFLICT`. Toute autre unicité (un
        // avoir par facture) garde son refus.
        .map_err(|e| {
            map_db_error(e).into_number_duplicate(
                "uq_credit_notes_number",
                NumberedDocument::CreditNote,
                &settings.credit_note_number_format,
                &fy.name,
                &credit_note_number,
            )
        })?
        .last_insert_id() as i64;

        // (10) INSERT credit_note_lines (snapshot).
        for line in &invoice_lines {
            sqlx::query(
                "INSERT INTO credit_note_lines \
                 (credit_note_id, position, description, quantity, unit_price, vat_rate, \
                  line_total, revenue_account_id, line_type, vat_code_id, price_type) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(cn_id)
            .bind(line.position)
            .bind(&line.description)
            .bind(line.quantity)
            .bind(line.unit_price)
            .bind(line.vat_rate)
            .bind(line.line_total)
            // Story 16-1a (D5) : le compte de la ligne de facture est recopié
            // dans le snapshot — c'est ce qui rend le DÉBIT de produit l'inverse
            // exact du crédit de la facture, même si le défaut société change
            // ensuite. La créance et l'arrondi, eux, ne sont pas recopiés : ils
            // sont relus sur l'écriture de vente (Story 15-6a, #473, #523).
            .bind(line.revenue_account_id)
            // Story 49-1a (D7, AC9 a) : TOUTES les lignes, à leur position,
            // avec leur type — l'avoir reprend commentaires et titres.
            .bind(line.line_type)
            // Story 85-2 (copie d'identité) : le code TVA et le type du prix
            // de la ligne de facture.
            .bind(line.vat_code_id)
            .bind(line.price_type.as_str())
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        }

        // (11) Bascule facture d'origine → cancelled (DC6). paid_at conservé
        // (mais ici toujours NULL car AC2bis refuse les factures payées).
        let rows = sqlx::query(
            "UPDATE invoices SET status = 'cancelled', version = version + 1 \
             WHERE id = ? AND company_id = ? AND version = ? AND status = 'validated'",
        )
        .bind(invoice_id)
        .bind(company_id)
        .bind(invoice.version)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
        if rows == 0 {
            return Err(DbError::OptimisticLockConflict);
        }

        // (11 bis) Le lettrage de la pièce (Story 15-1a2-i, P4) : l'avoir total
        // crédite la créance de la vente (15-6a) — facture et avoir sont lettrés
        // `document`. Exercice tenu : celui de l'avoir, verrouillé en (4). ⛔ Un
        // avoir n'est jamais refusé à cause du lettrage (abstention, P3).
        super::letterings::sync_invoice_in_tx(&mut tx, company_id, invoice_id, fy.id, acteur)
            .await?;

        // (12) Relire l'avoir + lignes.
        let cn = sqlx::query_as::<_, CreditNote>(FIND_CREDIT_NOTE_SCOPED_SQL)
            .bind(cn_id)
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(map_db_error)?;
        let cn_lines = fetch_credit_note_lines(&mut tx, cn_id).await?;

        // (13) Audit : credit_note.created + invoice.cancelled (AC11). Story
        // 85-5 : les avertissements de la décision en `vatWarnings` (principe 5)
        // — ceux-là seuls, non les avertissements base × taux de l'écriture
        // (C-5-8).
        let mut details = serde_json::json!({
            "creditNote": credit_note_snapshot_json(&cn, &cn_lines),
            "journalEntryId": je.entry.id,
            // Story 87-1a (AC-10, C-1a-19) : le détail de l'écriture (rôles
            // différés compris), forme de `journal_entry.created`.
            "journalEntry": super::journal_entries::entry_snapshot_json(&je.entry, &je.lines),
        });
        super::sale_documents_vat::avec_avertissements(&mut details, &warnings);
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::par(
                acteur,
                "credit_note.created".to_string(),
                "credit_note".to_string(),
                cn_id,
                Some(details),
            ),
        )
        .await?;
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::par(
                acteur,
                "invoice.cancelled".to_string(),
                "invoice".to_string(),
                invoice_id,
                Some(serde_json::json!({
                    "before": { "status": "validated" },
                    "after": { "status": "cancelled" },
                    "creditNoteId": cn_id,
                })),
            ),
        )
        .await?;

        Ok(IssuedCreditNote {
            credit_note: cn,
            lines: cn_lines,
            journal_entry: je,
            warnings,
        })
    }
    .await;

    match result {
        Ok(v) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(v)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

// ---------------------------------------------------------------------------
// Story 25-5-a (#386) — lecture exhaustive pour l'export de souveraineté
// ---------------------------------------------------------------------------

/// Tous les avoirs d'une société, pour l'export de souveraineté (Story 25-5-a, #386).
///
/// ⛔ **Non bornée, et c'est voulu** : un export de souveraineté qui tronque ment
/// sur ce qu'il contient. Les lectures paginées du même module servent l'écran,
/// pas l'export.
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<CreditNote>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, CreditNote>(
        "SELECT id, company_id, contact_id, invoice_id, credit_note_number, status, date, \
         total_amount, rounding_amount, journal_entry_id, vat_rounding, version, created_at, \
         updated_at \
         FROM credit_notes WHERE company_id = ? ORDER BY id",
    )
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Toutes les lignes d'avoir d'une société (Story 25-5-a, #386).
///
/// ⚠️ `credit_note_lines` **n'a pas de `company_id`** : le scoping passe par une
/// jointure sur le parent. Sans elle, l'export d'une société emporterait les
/// lignes de toutes les autres.
pub async fn list_all_lines_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<CreditNoteLine>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, CreditNoteLine>(concat!(
        "SELECT ",
        credit_note_line_columns!("cnl."),
        " FROM credit_note_lines cnl \
         JOIN credit_notes cn ON cnl.credit_note_id = cn.id \
         WHERE cn.company_id = ? \
         ORDER BY cnl.credit_note_id, cnl.position"
    ))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// #571 — les comptes de produit effectifs d'un avoir, **dérivés une seule fois** :
/// l'ensemble des `(rang de ligne, compte)` des lignes **chiffrées** (Story 49-1a,
/// `is_priced()`). Le rang est la position 1-based de la ligne (`position + 1`) ; une
/// ligne chiffrée sans compte (`None`) prend le compte par défaut de la société sous le
/// rang `0` (présent une seule fois, miroir du `None` côté facture). Une ligne
/// commentaire ou titre n'y figure pas. Le verrou des comptes et le contrôle des comptes
/// archivés lisent ce même résultat.
fn revenue_sites(invoice_lines: &[InvoiceLine], revenue_account_id: i64) -> Vec<(i32, i64)> {
    let priced = || invoice_lines.iter().filter(|l| l.line_type.is_priced());
    let mut sites: Vec<(i32, i64)> = priced()
        .filter_map(|l| l.revenue_account_id.map(|a| (l.position + 1, a)))
        .collect();
    if priced().any(|l| l.revenue_account_id.is_none()) {
        sites.push((0, revenue_account_id));
    }
    sites
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn account_of(
        lines: &[crate::entities::NewJournalEntryLine],
        idx: usize,
    ) -> (i64, Decimal, Decimal) {
        let l = &lines[idx];
        (l.account_id, l.debit, l.credit)
    }

    fn ligne(
        position: i32,
        compte: Option<i64>,
        line_type: crate::entities::LineType,
    ) -> InvoiceLine {
        InvoiceLine {
            id: 0,
            invoice_id: 1,
            position,
            description: String::new(),
            quantity: dec!(1),
            unit_price: dec!(1),
            vat_rate: dec!(0),
            line_total: dec!(1),
            revenue_account_id: compte,
            line_type,
            vat_code_id: None,
            price_type: Default::default(),
            lease_nature: None,
            created_at: chrono::NaiveDateTime::default(),
        }
    }

    /// #571 — `revenue_sites` : attendus littéraux (jamais recalculés par la fonction
    /// testée), quatre cas.
    #[test]
    fn revenue_sites_derive_les_comptes_de_produit_des_lignes_chiffrees() {
        use crate::entities::LineType::{Comment, Heading, Priced};
        // Toutes les lignes ont un compte : rang = position + 1, pas de rang 0.
        let l = [ligne(0, Some(30), Priced), ligne(1, Some(31), Priced)];
        assert_eq!(revenue_sites(&l, 99), vec![(1, 30), (2, 31)]);
        // Une ligne sans compte : le rang 0 porte le défaut, une fois (même avec deux).
        let l = [
            ligne(0, Some(30), Priced),
            ligne(1, None, Priced),
            ligne(2, None, Priced),
        ];
        assert_eq!(revenue_sites(&l, 99), vec![(1, 30), (0, 99)]);
        // Une ligne non chiffrée est ignorée (même avec un compte, même sans).
        let l = [
            ligne(0, None, Heading),
            ligne(1, Some(30), Priced),
            ligne(2, Some(77), Comment),
        ];
        assert_eq!(revenue_sites(&l, 99), vec![(2, 30)]);
        // Aucune ligne chiffrée : rien, ni rang 0.
        let l = [ligne(0, None, Heading), ligne(1, None, Comment)];
        assert_eq!(revenue_sites(&l, 99), Vec::<(i32, i64)>::new());
    }

    /// La TVA de la vente d'un montage : celle que l'écriture de vente écrit
    /// (projection `per_line` du pied, Story 85-3), toute sur `account`.
    fn sale_vat(lines: &[(Decimal, Decimal, Option<i64>)], account: i64) -> Vec<SaleVatLine> {
        use kesh_core::accounting::pied::{ArrondiPied, LignePied, pied};
        let lignes: Vec<LignePied> = lines
            .iter()
            .map(|(t, r, _)| LignePied::net(*t, *r))
            .collect();
        pied(
            &lignes,
            kesh_core::accounting::VatRounding::PerLine,
            ArrondiPied::Fige(Decimal::ZERO),
        )
        .expect("pied")
        .tva_attendue_par_taux()
        .into_iter()
        .map(|(rate, amount)| SaleVatLine {
            account_id: account,
            amount,
            rate_percent: Some(rate),
            vat_code_id: None,
            vat_group: None,
            vat_role: None,
        })
        .collect()
    }

    #[test]
    fn contre_passation_single_rate_swaps_debit_credit() {
        // Facture 1000 HT @8.1% → contre-passation : Crédit 1100=1081, Débit 3000=1000, Débit 2200=81.
        let lines = vec![(dec!(1000), dec!(8.1), None)];
        let je = generate_credit_note_journal_lines(&lines, 1100, 3000, &sale_vat(&lines, 2200))
            .unwrap();
        assert_eq!(je.len(), 3);
        assert_eq!(account_of(&je, 0), (1100, dec!(0), dec!(1081.00)));
        assert_eq!(account_of(&je, 1), (3000, dec!(1000), dec!(0)));
        assert_eq!(account_of(&je, 2), (2200, dec!(81.00), dec!(0)));
        // Équilibre.
        let debit: Decimal = je.iter().map(|l| l.debit).sum();
        let credit: Decimal = je.iter().map(|l| l.credit).sum();
        assert_eq!(debit, credit);
    }

    #[test]
    fn contre_passation_multi_rate_one_vat_line_per_rate_asc() {
        // 1000 @8.1% + 500 @2.6% → 2 lignes TVA, triées ASC (2.6 avant 8.1).
        let lines = vec![(dec!(1000), dec!(8.1), None), (dec!(500), dec!(2.6), None)];
        let je = generate_credit_note_journal_lines(&lines, 1100, 3000, &sale_vat(&lines, 2200))
            .unwrap();
        // [0] crédit 1100 TTC, [1] débit 3000 HT, [2] débit 2200 @2.6%, [3] débit 2200 @8.1%.
        assert_eq!(je.len(), 4);
        assert_eq!(account_of(&je, 0), (1100, dec!(0), dec!(1594.00))); // 1500 + 81 + 13
        assert_eq!(account_of(&je, 1), (3000, dec!(1500), dec!(0)));
        assert_eq!(account_of(&je, 2), (2200, dec!(13.00), dec!(0))); // 2.6% de 500
        assert_eq!(account_of(&je, 3), (2200, dec!(81.00), dec!(0))); // 8.1% de 1000
        let debit: Decimal = je.iter().map(|l| l.debit).sum();
        let credit: Decimal = je.iter().map(|l| l.credit).sum();
        assert_eq!(debit, credit);
    }

    #[test]
    fn contre_passation_zero_vat_omits_vat_line() {
        // Tout exonéré (taux 0) → pas de ligne TVA (évite debit=0 & credit=0).
        let lines = vec![(dec!(1000), dec!(0), None)];
        let je = generate_credit_note_journal_lines(&lines, 1100, 3000, &[]).unwrap();
        assert_eq!(je.len(), 2);
        assert_eq!(account_of(&je, 0), (1100, dec!(0), dec!(1000)));
        assert_eq!(account_of(&je, 1), (3000, dec!(1000), dec!(0)));
    }

    /// Story 85-1 (AC-3, jointure de l'AC-4 iii) — le générateur écrit **le
    /// compte que porte chaque ligne reçue**, dans l'ordre reçu, sans le relire
    /// ni le comparer à la vente ; aucun attribut `vat` n'est écrit (C-1-7).
    #[test]
    fn generateur_avoir_ecrit_le_compte_de_chaque_ligne_recue() {
        let lines = vec![(dec!(1000), dec!(8.1), None), (dec!(500), dec!(2.6), None)];
        let vat = |account_id, amount, rate| SaleVatLine {
            account_id,
            amount,
            rate_percent: Some(rate),
            vat_code_id: None,
            vat_group: None,
            vat_role: None,
        };
        // Des comptes quelconques, dans un ordre qui n'est ni celui des comptes
        // ni celui des taux du montage.
        let received = [
            vat(7777, dec!(13.00), dec!(2.6)),
            vat(4242, dec!(81.00), dec!(8.1)),
        ];
        let je = generate_credit_note_journal_lines(&lines, 1100, 3000, &received).unwrap();
        assert_eq!(je.len(), 4);
        assert_eq!(account_of(&je, 0), (1100, dec!(0), dec!(1594.00)));
        assert_eq!(account_of(&je, 2), (7777, dec!(13.00), dec!(0)));
        assert_eq!(account_of(&je, 3), (4242, dec!(81.00), dec!(0)));
        assert!(je.iter().all(|l| l.vat.is_none()));
        let debit: Decimal = je.iter().map(|l| l.debit).sum();
        let credit: Decimal = je.iter().map(|l| l.credit).sum();
        assert_eq!(debit, credit);
    }

    // -----------------------------------------------------------------------
    // Story 16-1a (AC16) — miroir strict des tests de ventilation de la
    // facture (`invoices::tests`, AC15). Les quatre tests ci-dessus sont la
    // non-régression mono-compte : leurs triplets ont tous `None`, donc un
    // seul compte effectif, donc les mêmes écritures qu'avant la story.
    // -----------------------------------------------------------------------

    /// Somme des débits portés par un compte donné.
    fn debit_on(lines: &[crate::entities::NewJournalEntryLine], account_id: i64) -> Decimal {
        lines
            .iter()
            .filter(|l| l.account_id == account_id)
            .map(|l| l.debit)
            .sum()
    }

    /// (g') Deux comptes explicites → deux **débits** produit distincts.
    #[test]
    fn contre_passation_ventilates_two_explicit_accounts() {
        let lines = vec![
            (dec!(1000), dec!(0), Some(3200)),
            (dec!(400), dec!(0), Some(3400)),
        ];
        let je = generate_credit_note_journal_lines(&lines, 1100, 3000, &sale_vat(&lines, 2200))
            .unwrap();
        assert_eq!(je.len(), 3, "créance + 2 débits produit, pas de TVA");
        assert_eq!(account_of(&je, 0), (1100, dec!(0), dec!(1400)));
        assert_eq!(debit_on(&je, 3200), dec!(1000));
        assert_eq!(debit_on(&je, 3400), dec!(400));
        assert_eq!(
            debit_on(&je, 3000),
            dec!(0),
            "aucun repli sur le défaut société"
        );
        let debit: Decimal = je.iter().map(|l| l.debit).sum();
        let credit: Decimal = je.iter().map(|l| l.credit).sum();
        assert_eq!(debit, credit);
    }

    /// (h') Multi-comptes × multi-taux : ventilations indépendantes.
    #[test]
    fn contre_passation_ventilates_accounts_and_rates_independently() {
        let lines = vec![
            (dec!(1000), dec!(8.1), Some(3200)),
            (dec!(500), dec!(2.6), Some(3200)),
            (dec!(400), dec!(8.1), Some(3400)),
        ];
        let je = generate_credit_note_journal_lines(&lines, 1100, 3000, &sale_vat(&lines, 2200))
            .unwrap();
        assert_eq!(je.len(), 5, "créance + 2 comptes produit + 2 taux");
        assert_eq!(debit_on(&je, 3200), dec!(1500));
        assert_eq!(debit_on(&je, 3400), dec!(400));
        assert_eq!(debit_on(&je, 2200), dec!(126.40));
        assert_eq!(account_of(&je, 0), (1100, dec!(0), dec!(2026.40)));
        let debit: Decimal = je.iter().map(|l| l.debit).sum();
        let credit: Decimal = je.iter().map(|l| l.credit).sum();
        assert_eq!(debit, credit);
    }

    /// (i') Compte à montant agrégé nul → filtré (évite debit=0 & credit=0).
    #[test]
    fn contre_passation_filters_zero_amount_account() {
        let lines = vec![
            (dec!(1000), dec!(0), Some(3200)),
            (dec!(0), dec!(0), Some(3400)),
        ];
        let je = generate_credit_note_journal_lines(&lines, 1100, 3000, &sale_vat(&lines, 2200))
            .unwrap();
        assert_eq!(je.len(), 2);
        assert!(je.iter().all(|l| l.account_id != 3400));
    }

    /// (j') Invariant D3-bis en miroir : `None` et le défaut explicite
    /// fusionnent en un seul débit produit.
    #[test]
    fn contre_passation_merges_null_and_explicit_default_account() {
        let lines = vec![(dec!(600), dec!(0), None), (dec!(400), dec!(0), Some(3000))];
        let je = generate_credit_note_journal_lines(&lines, 1100, 3000, &sale_vat(&lines, 2200))
            .unwrap();
        assert_eq!(je.len(), 2, "un SEUL débit produit");
        assert_eq!(debit_on(&je, 3000), dec!(1000));
    }

    /// (k') Ordre déterministe par `account_id` croissant, en miroir de la
    /// facture — c'est ce qui permet de comparer les deux écritures ligne à
    /// ligne dans le test pivot d'AC17.
    #[test]
    fn contre_passation_revenue_accounts_sorted_ascending() {
        let lines = vec![
            (dec!(100), dec!(0), Some(3400)),
            (dec!(200), dec!(0), Some(3200)),
            (dec!(300), dec!(0), Some(3000)),
        ];
        let je = generate_credit_note_journal_lines(&lines, 1100, 3000, &sale_vat(&lines, 2200))
            .unwrap();
        assert_eq!(je.len(), 4);
        let accounts: Vec<i64> = je[1..].iter().map(|l| l.account_id).collect();
        assert_eq!(accounts, vec![3000, 3200, 3400]);
    }

    /// (l') **Le cœur de D5** : facture ventilée puis avoir total → les deux
    /// écritures s'annulent **compte par compte**. C'est le garde-fou du mode
    /// de défaillance le plus grave de la story — un résidu laisserait le bilan
    /// équilibré et le compte de résultat faux, sans aucun signal.
    ///
    /// Le pendant en base (avec changement du défaut société entre les deux
    /// pièces) est le test d'intégration d'AC17.
    #[test]
    fn contre_passation_cancels_invoice_entry_account_by_account() {
        use std::collections::BTreeMap;

        fn line(line_total: Decimal, vat_rate: Decimal, account: Option<i64>) -> InvoiceLine {
            InvoiceLine {
                id: 1,
                invoice_id: 1,
                position: 1,
                description: "ligne test".into(),
                quantity: dec!(1),
                unit_price: line_total,
                vat_rate,
                line_total,
                revenue_account_id: account,
                line_type: crate::entities::LineType::Priced,
                vat_code_id: None,
                price_type: Default::default(),
                lease_nature: None,
                created_at: chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
                    .unwrap()
                    .and_hms_opt(0, 0, 0)
                    .unwrap(),
            }
        }

        let invoice_lines = [
            line(dec!(1000), dec!(8.1), Some(3200)),
            line(dec!(400), dec!(2.6), Some(3400)),
            // Une ligne au repli, pour couvrir aussi le compte par défaut.
            line(dec!(250), dec!(8.1), None),
        ];
        let invoice_je = crate::repositories::invoices::generate_invoice_journal_lines(
            &invoice_lines,
            kesh_core::accounting::VatRounding::PerLine,
            1100,
            3000,
            Some(2200),
        )
        .unwrap()
        .lines;

        let triplets: Vec<(Decimal, Decimal, Option<i64>)> = invoice_lines
            .iter()
            .map(|l| (l.line_total, l.vat_rate, l.revenue_account_id))
            .collect();
        let credit_je =
            generate_credit_note_journal_lines(&triplets, 1100, 3000, &sale_vat(&triplets, 2200))
                .unwrap();

        // Net par compte = 0 sur CHAQUE compte, pas seulement en total.
        let mut net: BTreeMap<i64, Decimal> = BTreeMap::new();
        for l in invoice_je.iter().chain(credit_je.iter()) {
            *net.entry(l.account_id).or_insert(Decimal::ZERO) += l.debit - l.credit;
        }
        for (account_id, amount) in &net {
            assert_eq!(
                *amount,
                Decimal::ZERO,
                "résidu de {amount} sur le compte {account_id} — les deux écritures ne s'annulent pas"
            );
        }
        assert!(
            net.contains_key(&3200) && net.contains_key(&3400) && net.contains_key(&3000),
            "les 3 comptes de produit doivent être présents (2 explicites + le repli)"
        );
    }

    // --- Story 85-5 : le miroir d'une vente codée (AC-3) ---

    use std::collections::BTreeMap;

    fn lv(
        compte: i64,
        debit: Decimal,
        credit: Decimal,
        vat: Option<(i64, kesh_core::accounting::vat_lines::VatLineRole, i16)>,
    ) -> super::super::invoice_settlements::SaleEntryLine {
        super::super::invoice_settlements::SaleEntryLine {
            account_id: compte,
            debit,
            credit,
            vat: vat.map(
                |(code_id, role, group)| kesh_core::accounting::vat_lines::LineVat {
                    code_id,
                    role,
                    group,
                    base_amount: None,
                    activity_id: None,
                },
            ),
        }
    }

    /// La vente codée de 100 à 8,1 % sur 3000 et 2200, créance 1100.
    fn vente_codee(
        role_base: kesh_core::accounting::vat_lines::VatLineRole,
    ) -> Vec<super::super::invoice_settlements::SaleEntryLine> {
        use kesh_core::accounting::vat_lines::VatLineRole;
        vec![
            lv(1100, dec!(108.10), dec!(0), None),
            lv(3000, dec!(0), dec!(100), Some((9, role_base, 1))),
            lv(2200, dec!(0), dec!(8.10), Some((9, VatLineRole::Tax, 1))),
        ]
    }

    fn recouper<'a>(
        expected: &'a BTreeMap<Decimal, Decimal>,
        vat: &'a [SaleVatLine],
        bases: &'a BTreeMap<i64, Decimal>,
    ) -> RecoupementVente<'a> {
        RecoupementVente {
            sale_entry_id: 1,
            expected,
            vat_lines: vat,
            receivable_account_id: 1100,
            rounding_account_id: None,
            bases_par_compte: bases,
            ecriture: crate::repositories::sale_documents_vat::EcritureTva::Effective,
        }
    }

    /// Interface 87-1a (AC-3 a) : le miroir recopie le rôle LU sur chaque ligne,
    /// même un rôle que 85-5 ne nomme pas (ici, une base différée).
    #[test]
    fn le_miroir_recopie_le_role_lu_meme_inconnu_de_85_5() {
        use kesh_core::accounting::vat_lines::VatLineRole;
        let expected: BTreeMap<Decimal, Decimal> = [(dec!(8.10), dec!(8.10))].into();
        let vat = sale_vat(&[(dec!(100), dec!(8.1), Some(3000))], 2200);
        let bases: BTreeMap<i64, Decimal> = [(3000, dec!(100))].into();
        let vente = vente_codee(VatLineRole::BaseDeferred);
        let m = miroir_de_la_vente(&vente, &recouper(&expected, &vat, &bases)).unwrap();
        assert_eq!(m.len(), 3);
        for (l, v) in m.iter().zip(&vente) {
            assert_eq!(
                (l.account_id, l.debit, l.credit),
                (v.account_id, v.credit, v.debit)
            );
            assert_eq!(l.vat, v.vat, "attributs recopiés tels quels");
        }
    }

    /// Recoupement (iii) : une base qui ne retrouve pas les lignes de la facture
    /// refuse (`SALE_VAT_NOT_FOUND`) ; (ii) une créance qui n'est pas celle lue,
    /// aussi.
    #[test]
    fn le_miroir_recoupe_la_vente() {
        use kesh_core::accounting::vat_lines::VatLineRole;
        let expected: BTreeMap<Decimal, Decimal> = [(dec!(8.10), dec!(8.10))].into();
        let vat = sale_vat(&[(dec!(100), dec!(8.1), Some(3000))], 2200);
        let autres_bases: BTreeMap<i64, Decimal> = [(3000, dec!(90))].into();
        let vente = vente_codee(VatLineRole::Base);
        assert!(matches!(
            miroir_de_la_vente(&vente, &recouper(&expected, &vat, &autres_bases)),
            Err(DbError::SaleVatNotFound { .. })
        ));
        let bases: BTreeMap<i64, Decimal> = [(3000, dec!(100))].into();
        let mut r = recouper(&expected, &vat, &bases);
        r.receivable_account_id = 1101;
        assert!(matches!(
            miroir_de_la_vente(&vente, &r),
            Err(DbError::SaleVatNotFound { .. })
        ));
        // (i) : une TVA lue qui n'est pas celle de `sale_vat_lines`.
        let autre_tva = sale_vat(&[(dec!(100), dec!(8.1), Some(3000))], 2201);
        assert!(matches!(
            miroir_de_la_vente(&vente, &recouper(&expected, &autre_tva, &bases)),
            Err(DbError::SaleVatNotFound { .. })
        ));
    }
}
