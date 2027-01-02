//! Story 87-2a — le **transfert** de la TVA différée au règlement d'une pièce
//! écrite en contre-prestations reçues (pendant `kesh-db` du module pur
//! `kesh_core::accounting::vat_transfert` ; les appels se qualifient).
//!
//! Le grand livre de la pièce est la **seule source** (C-2a-3) : le reste
//! différé d'une facture se lit sur les écritures **qu'elle possède** — sa vente,
//! son avoir émis, ses règlements en cours, et les sources de transition de 87-3a
//! ([`sources_de_transition`]) —, jamais sur le mode de l'année du règlement
//! (C-0-6 : une pièce sans ligne différée n'a pas de transfert, quelle que soit
//! l'année du règlement).
//!
//! **Une seule fonction publique d'orchestration** ([`transfert_du_reglement_in_tx`],
//! C-2a-13) est appelée par les quatre chemins de règlement client (règlement
//! manuel, solde du reste, rapprochement, règlement groupé) : elle lit les restes,
//! appelle le calcul pur, lit au besoin le compte de TVA (accesseur
//! `company_invoice_settings::vat_account_for_transfer`, verrou partagé), garde
//! que ce compte n'est pas le compte soldé, et rend les lignes à ajouter **à la
//! fin** de l'écriture (AC-9), le groupe suivant et l'entrée d'audit.

use std::collections::{BTreeMap, BTreeSet};

use kesh_core::accounting::vat_lines::{LineVat, VatLineRole};
use kesh_core::accounting::vat_transfert::{
    Cote, EntreeTransfert, IncoherenceDiffere, Issue, MotifIncoherence, ResteImpose,
    ResteSansImpot, Transfert, au_centime, calculer_transfert,
};
use rust_decimal::Decimal;
use sqlx::MySqlConnection;

use super::company_invoice_settings::{DesignatedRole, vat_account_for_transfer};
use super::invoice_settlements::{ClaimSubject, GapAccountRole, refuse_if_claim_account};
use crate::entities::NewJournalEntryLine;
use crate::errors::{DbError, map_db_error};

/// La pièce réglée : une facture client (cette story) ou une facture
/// fournisseur (87-2b).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PieceRef {
    /// `invoices.id`.
    Invoice(i64),
    /// `supplier_invoices.id` — servi par la Story 87-2b.
    SupplierInvoice(i64),
}

impl PieceRef {
    /// L'identifiant de la pièce.
    pub fn id(self) -> i64 {
        match self {
            Self::Invoice(id) | Self::SupplierInvoice(id) => id,
        }
    }

    /// La clé de `details` qui nomme la pièce (`invoiceId`, `supplierInvoiceId`).
    pub fn details_key(self) -> &'static str {
        match self {
            Self::Invoice(_) => "invoiceId",
            Self::SupplierInvoice(_) => "supplierInvoiceId",
        }
    }
}

/// Les restes d'un côté (type du cœur depuis la Story 87-3a, réexporté).
pub use kesh_core::accounting::vat_transfert::RestesDuCote;

/// Les restes différés d'une pièce, par côté (AC-6). **Vide** (aucune ligne
/// différée dans les écritures de la pièce : une pièce en convenu, AC-7) se
/// distingue d'un **reste nul** (lignes présentes, soldées) : les lecteurs de
/// 87-2b et de 87-3a ne confondent pas les deux.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RestesDifferes {
    /// Les restes par côté ; aucune entrée pour une pièce sans ligne différée.
    pub cotes: BTreeMap<Cote, RestesDuCote>,
    /// Le code lisible (`vat_codes.code`) de chaque code lu.
    pub codes: BTreeMap<i64, String>,
}

impl RestesDifferes {
    /// `true` si les écritures de la pièce ne portent **aucune** ligne différée.
    pub fn est_vide(&self) -> bool {
        self.cotes.is_empty()
    }

    /// `true` si la pièce a des lignes différées et que tous ses restes sont nuls.
    pub fn est_nul(&self) -> bool {
        !self.est_vide() && self.cotes.values().all(RestesDuCote::est_nul)
    }

    /// `true` si un reste au moins est non nul : la pièce se règle avec
    /// transfert.
    pub fn a_un_reste(&self) -> bool {
        !self.est_vide() && !self.est_nul()
    }
}

/// Story 87-2a (C-2a-4) — le **point d'entrée** des écritures de transition de
/// la pièce (et de leurs contre-passations) que 87-3a fait compter dans ses
/// restes. Créé vide par 87-2a ; **rempli par la Story 87-3a** : les écritures
/// que nomment les entrées d'audit `vat_transition.posted` de la société, plus
/// leurs contre-passations (`vat_mode_transitions::sources_de_transition`).
pub async fn sources_de_transition(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<Vec<i64>, DbError> {
    super::vat_mode_transitions::sources_de_transition(conn, company_id, piece).await
}

/// Story 87-3a (AC-11) — la **contribution** des seules écritures de transition
/// de la pièce (et de leurs contre-passations) à son reste différé : les mêmes
/// règles de somme que [`restes_de_la_piece_in_tx`], sur ces écritures seules.
pub(crate) async fn restes_des_sources_de_transition(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<RestesDifferes, DbError> {
    let rien = BTreeSet::new();
    restes_des_ecritures(conn, company_id, piece, BTreeSet::new(), Vec::new(), &rien).await
}

/// Une ligne différée lue : `(compte, débit, crédit, code, rôle, base déclarée,
/// rôle du compte, code lisible)`.
type LigneDifferee = (
    i64,
    Decimal,
    Decimal,
    i64,
    String,
    Option<Decimal>,
    Option<String>,
    Option<String>,
);

/// Le refus d'un reste incohérent.
fn incoherence(
    piece: PieceRef,
    vat_code_id: i64,
    codes: &BTreeMap<i64, String>,
    tax_remaining: Decimal,
    base_remaining: Decimal,
    motif: MotifIncoherence,
) -> DbError {
    DbError::VatDeferredBalanceInconsistent {
        piece,
        vat_code_id,
        vat_code: codes.get(&vat_code_id).cloned().unwrap_or_default(),
        tax_remaining,
        base_remaining,
        reason: motif.as_str(),
    }
}

/// Le reste différé d'une pièce (AC-6), lu dans la transaction de l'appelant
/// (la facture est déjà verrouillée par lui ; lecture non verrouillante des
/// lignes, comme `sale_receivable_account`).
///
/// Écritures lues, **toutes bornées par `je.company_id`** (AC-21) : l'écriture de
/// vente (`invoices.journal_entry_id`), celle de l'avoir émis
/// (`credit_notes.journal_entry_id`, `status = 'issued'`), celles des règlements
/// **en cours** (`invoice_settlements` : un règlement annulé a perdu sa ligne, lui
/// et sa contre-passation s'annulent), et [`sources_de_transition`].
///
/// Règles de somme, par **(code, côté)** — le côté d'un code imposé est celui du
/// rôle du compte de ses lignes `tax_deferred` (`VatPayableDeferred` → `Vente`,
/// `VatRecoverableDeferred` → `Achat`), signes positifs dans le sens du côté
/// (vente : crédit − débit) :
/// - impôt = Σ des lignes `tax_deferred` ;
/// - base d'un code imposé = Σ des lignes `base_deferred` − Σ des bases
///   déclarées des lignes `tax_deferred`, signées par leur côté (débit `+b`,
///   crédit `−b`) ;
/// - un code **sans** ligne `tax_deferred` est « sans impôt » : base par compte =
///   Σ de ses lignes `base_deferred`.
///
/// Refus `VAT_DEFERRED_BALANCE_INCONSISTENT` : deux comptes différés d'un même
/// côté pour un code, chacun à solde non nul (`several_deferred_accounts`) ; pour une facture client, un
/// reste du côté `Achat` ou sur un compte sans rôle différé (`wrong_side`,
/// C-2a-12). Une facture d'une autre société → `NotFound`.
///
/// Une écriture de règlement qui porte **plusieurs** lignes `invoice_settlements`
/// (règlement groupé) n'entre pas dans les restes. Elle est atteignable sur une
/// facture qui a encore un reste : un règlement antérieur au groupe s'annule seul,
/// le groupe restant (revue de code P1, H-1 ; l'AC-6 la disait inatteignable). Pour
/// une pièce **sans** ligne différée, elle est sans effet (restes vides, le
/// règlement est celui d'avant la story, AC-7) ; pour une pièce **différée**, refus
/// `VAT_DEFERRED_BALANCE_INCONSISTENT`, motif `grouped_settlement` (choix C-2a-14 :
/// les lignes de transfert d'un groupe ne s'attribuent pas à une facture ; remède :
/// défaire le rapprochement du groupe).
///
/// **Facture fournisseur** (Story 87-2b, AC-2) : l'écriture d'achat
/// (`supplier_invoices.purchase_journal_entry_id`) et [`sources_de_transition`],
/// **jamais** le paiement — l'écriture d'un paiement groupé fournisseur est
/// partagée entre ses membres et ses lignes de transfert ne portent pas la
/// facture (C-2b-9) ; une facture payée rend donc le différé d'**avant** le
/// paiement, ce que le paiement a transféré (lu par le refus d'annulation de la
/// facture, AC-9). Les côtés suivent le rôle du compte différé de chaque ligne
/// `tax_deferred` : une acquisition différée a un reste de chaque côté, lus sur
/// la même base (C-2b-7).
pub async fn restes_de_la_piece_in_tx(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<RestesDifferes, DbError> {
    restes_de_la_piece_sans_in_tx(conn, company_id, piece, &BTreeSet::new()).await
}

/// [`restes_de_la_piece_in_tx`] **sans** les écritures `exclues` : le reste de la
/// pièce tel qu'il était avant elles (la transition, qui lit la pièce à la fin de
/// sa première période, puis après chaque règlement).
pub(crate) async fn restes_de_la_piece_sans_in_tx(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    exclues: &BTreeSet<i64>,
) -> Result<RestesDifferes, DbError> {
    let (ecritures, groupes) = match piece {
        PieceRef::Invoice(id) => ecritures_de_la_facture(conn, company_id, id).await?,
        PieceRef::SupplierInvoice(id) => {
            let achat: Option<Option<i64>> = sqlx::query_scalar(
                "SELECT purchase_journal_entry_id FROM supplier_invoices \
                 WHERE id = ? AND company_id = ?",
            )
            .bind(id)
            .bind(company_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_db_error)?;
            let mut ecritures: BTreeSet<i64> = BTreeSet::new();
            ecritures.extend(achat.ok_or(DbError::NotFound)?);
            (ecritures, Vec::new())
        }
    };
    restes_des_ecritures(conn, company_id, piece, ecritures, groupes, exclues).await
}

/// Les écritures d'une facture client que lit [`restes_de_la_piece_in_tx`] — sa
/// vente, ses avoirs émis, ses règlements unitaires en cours — et, à part, les
/// écritures de ses règlements **groupés** (jugées après la lecture).
async fn ecritures_de_la_facture(
    conn: &mut MySqlConnection,
    company_id: i64,
    invoice_id: i64,
) -> Result<(BTreeSet<i64>, Vec<i64>), DbError> {
    let vente: Option<Option<i64>> =
        sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ? AND company_id = ?")
            .bind(invoice_id)
            .bind(company_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_db_error)?;
    let mut ecritures: BTreeSet<i64> = BTreeSet::new();
    ecritures.extend(vente.ok_or(DbError::NotFound)?);
    let avoirs: Vec<i64> = sqlx::query_scalar(
        "SELECT journal_entry_id FROM credit_notes WHERE invoice_id = ? AND company_id = ? \
         AND status = 'issued' AND journal_entry_id IS NOT NULL",
    )
    .bind(invoice_id)
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    ecritures.extend(avoirs);
    let reglements: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT s.journal_entry_id, \
                (SELECT COUNT(*) FROM invoice_settlements s2 \
                 WHERE s2.journal_entry_id = s.journal_entry_id) \
         FROM invoice_settlements s WHERE s.invoice_id = ? AND s.company_id = ?",
    )
    .bind(invoice_id)
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    // Revue de code P1 (H-1) : une écriture de règlement qui règle **plusieurs**
    // factures (règlement groupé) n'entre pas dans les restes — ses lignes de
    // transfert ne s'attribuent pas à une facture. Elle n'est jugée qu'après la
    // lecture : une pièce sans ligne différée (convenu) n'est jamais refusée.
    let mut groupes: Vec<i64> = Vec::new();
    for (entry_id, n) in reglements {
        if n > 1 {
            groupes.push(entry_id);
        } else {
            ecritures.insert(entry_id);
        }
    }
    Ok((ecritures, groupes))
}

/// La lecture et la somme des lignes différées des `ecritures` de la pièce (et
/// de ses sources de transition), puis le refus `grouped_settlement` d'une
/// pièce différée qui porte un règlement groupé (`groupes`, facture client) ;
/// `exclues` : les écritures à ne pas compter.
async fn restes_des_ecritures(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    mut ecritures: BTreeSet<i64>,
    mut groupes: Vec<i64>,
    exclues: &BTreeSet<i64>,
) -> Result<RestesDifferes, DbError> {
    ecritures.extend(sources_de_transition(conn, company_id, piece).await?);
    ecritures.retain(|e| !exclues.contains(e));
    groupes.retain(|e| !exclues.contains(e));
    if ecritures.is_empty() {
        return Ok(RestesDifferes::default());
    }
    let places = vec!["?"; ecritures.len()].join(", ");
    let sql = format!(
        "SELECT jel.account_id, jel.debit, jel.credit, jel.vat_code_id, jel.vat_role, \
                jel.vat_base_amount, a.role, CAST(NULL AS CHAR) \
         FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id AND je.company_id = ? \
         JOIN accounts a ON a.id = jel.account_id \
         WHERE jel.entry_id IN ({places}) \
           AND jel.vat_role IN ('base_deferred', 'tax_deferred') \
           AND jel.vat_code_id IS NOT NULL \
         ORDER BY jel.entry_id, jel.line_order"
    );
    let mut q =
        sqlx::query_as::<_, LigneDifferee>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for e in &ecritures {
        q = q.bind(*e);
    }
    let mut lignes: Vec<LigneDifferee> = q.fetch_all(&mut *conn).await.map_err(map_db_error)?;
    // Le code lisible, lu seulement pour une pièce qui a des lignes différées
    // (une pièce en convenu ne lit rien de plus que ses lignes, AC-7).
    if !lignes.is_empty() {
        let ids: BTreeSet<i64> = lignes.iter().map(|l| l.3).collect();
        let places = vec!["?"; ids.len()].join(", ");
        let sql =
            format!("SELECT id, code FROM vat_codes WHERE company_id = ? AND id IN ({places})");
        let mut q =
            sqlx::query_as::<_, (i64, String)>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
        for id in &ids {
            q = q.bind(*id);
        }
        let codes: BTreeMap<i64, String> = q
            .fetch_all(&mut *conn)
            .await
            .map_err(map_db_error)?
            .into_iter()
            .collect();
        for l in &mut lignes {
            l.7 = codes.get(&l.3).cloned();
        }
    }
    let comptes: Vec<(i64, Option<String>)> = lignes
        .iter()
        .filter(|l| l.4 == VatLineRole::TaxDeferred.as_str())
        .map(|l| (l.0, l.6.clone()))
        .collect();
    let cotes = cotes_des_comptes_in(conn, company_id, piece, &comptes).await?;
    let restes = sommer(piece, &lignes, &cotes)?;
    // Revue de code P1 (H-1) — une pièce **différée** qui porte encore un
    // règlement groupé (un règlement antérieur au groupe a été annulé depuis) :
    // son reste ne se lit pas sans les lignes du groupe, que Kesh n'attribue pas à
    // une facture. Refus de certitude (`grouped_settlement`), jamais une panne ;
    // le remède est de défaire le rapprochement du groupe. Une pièce sans ligne
    // différée n'est pas concernée (son règlement est celui d'avant la story).
    //
    // Revue de code P2 (L-P2-2) — les `details` de ce refus portent le premier code
    // de la pièce et ses restes **hors règlement groupé** (vente, avoir, règlements
    // unitaires en cours) : le reste vrai, groupe compris, n'est justement pas
    // calculable (contrat écrit dans `docs/api-external.md`). Une pièce différée a
    // toujours un code lu (chaque ligne différée en donne un) : l'absence de code
    // est un invariant rompu, rendu comme tel, jamais un `Ok` silencieux.
    //
    // Story 87-6b (AC-3, relevé n° 6) — le « premier code » se lit dans le premier
    // côté qui a une entrée de reste, même nulle (vente avant achat, ordre de `Cote`) : son code imposé
    // de plus petit identifiant (`vat_codes.id`), sinon son code sans impôt de plus
    // petit identifiant (ordre des `BTreeMap` de `sommer`).
    if !restes.est_vide() && !groupes.is_empty() {
        let premier = restes.cotes.values().find_map(|r| {
            r.imposes
                .first()
                .map(|i| (i.code_id, i.impot, i.base))
                .or_else(|| {
                    r.sans_impot
                        .first()
                        .map(|s| (s.code_id, Decimal::ZERO, s.base))
                })
        });
        let (code_id, impot, base) = premier.ok_or_else(|| {
            DbError::Invariant(format!(
                "transfert : pièce {piece:?} différée sans code lu, avec un règlement groupé"
            ))
        })?;
        return Err(incoherence(
            piece,
            code_id,
            &restes.codes,
            impot,
            base,
            MotifIncoherence::GroupedSettlement,
        ));
    }
    Ok(restes)
}

/// Le côté naturel d'une pièce : la vente pour une facture client, l'achat
/// pour une facture fournisseur (sens de ses bases, côté de ses codes sans
/// impôt).
fn cote_de_la_piece(piece: PieceRef) -> Cote {
    match piece {
        PieceRef::Invoice(_) => Cote::Vente,
        PieceRef::SupplierInvoice(_) => Cote::Achat,
    }
}

/// Le montant d'une ligne, positif dans le sens du côté : crédit − débit en
/// vente, débit − crédit en achat.
pub(crate) fn dans_le_sens(cote: Cote, debit: Decimal, credit: Decimal) -> Decimal {
    match cote {
        Cote::Vente => credit - debit,
        Cote::Achat => debit - credit,
    }
}

/// Le côté que dit le rôle de TVA d'un compte ; `None` s'il n'en a pas.
fn cote_du_role(role: Option<&str>) -> Option<Cote> {
    match role {
        Some("VatPayable" | "VatPayableDeferred") => Some(Cote::Vente),
        Some("VatRecoverable" | "VatRecoverableDeferred") => Some(Cote::Achat),
        _ => None,
    }
}

/// Story 87-7b1 (AC-8) — le **côté** de chacun des comptes de TVA d'une pièce,
/// ordinaires ou différés : la **seule** lecture du côté. Toujours la vente pour
/// une facture client. Pour une facture fournisseur, le rôle du compte ; un compte
/// qui n'a plus de rôle de TVA se lit à sa **première ligne** dans les écritures de
/// la pièce (achat, puis transitions, les contre-passées en dernier) — crédit : TVA
/// due ; débit : impôt préalable. Un compte de TVA entre toujours dans une pièce
/// par son sens naturel, à l'achat comme à la transition.
pub(crate) async fn cotes_des_comptes_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    comptes: &[(i64, Option<String>)],
) -> Result<BTreeMap<i64, Cote>, DbError> {
    let id = match piece {
        PieceRef::Invoice(_) => {
            return Ok(comptes.iter().map(|(c, _)| (*c, Cote::Vente)).collect());
        }
        PieceRef::SupplierInvoice(id) => id,
    };
    let mut cotes: BTreeMap<i64, Cote> = comptes
        .iter()
        .filter_map(|(c, role)| cote_du_role(role.as_deref()).map(|cote| (*c, cote)))
        .collect();
    if comptes.iter().all(|(c, _)| cotes.contains_key(c)) {
        return Ok(cotes);
    }
    let achat: Option<i64> = sqlx::query_scalar::<_, Option<i64>>(
        "SELECT purchase_journal_entry_id FROM supplier_invoices WHERE id = ? AND company_id = ?",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?
    .flatten();
    let (vivantes, autres) =
        super::vat_mode_transitions::sources_vivantes_et_autres_in(conn, company_id, piece).await?;
    let ordre: Vec<i64> = achat.into_iter().chain(vivantes).chain(autres).collect();
    for entry_id in ordre {
        let lignes: Vec<(i64, bool)> = sqlx::query_as(
            "SELECT jel.account_id, jel.credit > jel.debit FROM journal_entry_lines jel \
             JOIN journal_entries je ON je.id = jel.entry_id AND je.company_id = ? \
             WHERE jel.entry_id = ? AND jel.vat_role IN ('tax', 'tax_deferred') \
             ORDER BY jel.line_order",
        )
        .bind(company_id)
        .bind(entry_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_db_error)?;
        for (compte, au_credit) in lignes {
            cotes
                .entry(compte)
                .or_insert(if au_credit { Cote::Vente } else { Cote::Achat });
        }
    }
    Ok(cotes)
}

/// Les sommes de [`restes_de_la_piece_in_tx`], pures (testées par elle), par
/// **(code, côté)** (C-2b-7) :
///
/// - impôt d'un (code, côté) = Σ des lignes `tax_deferred` de ce côté, dans le
///   sens du côté ;
/// - base d'un (code, côté) imposé = Σ des lignes `base_deferred` du code, dans
///   le sens de la **pièce** (la même base `B` pour les deux côtés d'une
///   acquisition : une seule ligne de base, la charge) − Σ des bases déclarées
///   des lignes `tax_deferred` de ce côté, `+b` pour une ligne contraire au
///   sens du côté (un transfert), `−b` sinon ;
/// - un code **sans** ligne `tax_deferred` est « sans impôt », au côté naturel
///   de la pièce : base par compte = Σ de ses lignes `base_deferred`.
///
/// Story 87-7b1 (AC-8) — `cotes` : [`cotes_des_comptes_in`]. Un compte différé
/// **soldé** ne compte plus parmi ceux de la pièce : ni `several_deferred_accounts`
/// ni `wrong_side` ne le voient, ses bases déclarées restent comptées ; tous
/// soldés, le compte rendu est le dernier mouvementé. `wrong_side` : pour une
/// facture client, un compte sans le rôle `VatPayableDeferred` (C-2a-12).
fn sommer(
    piece: PieceRef,
    lignes: &[LigneDifferee],
    cotes: &BTreeMap<i64, Cote>,
) -> Result<RestesDifferes, DbError> {
    let mut codes: BTreeMap<i64, String> = BTreeMap::new();
    // Par (code, côté) : impôt, base déclarée signée, comptes différés (compte,
    // solde, hors du côté admis), le dernier mouvementé à la fin ; bases différées
    // par code et par compte.
    #[derive(Default)]
    struct Impot {
        impot: Decimal,
        declaree: Decimal,
        comptes: Vec<(i64, Decimal, bool)>,
    }
    let naturel = cote_de_la_piece(piece);
    let mut impots: BTreeMap<(i64, Cote), Impot> = BTreeMap::new();
    let mut bases: BTreeMap<i64, BTreeMap<i64, Decimal>> = BTreeMap::new();
    if lignes.is_empty() {
        return Ok(RestesDifferes::default());
    }
    for (account_id, debit, credit, code_id, role, base, role_compte, code) in lignes {
        if let Some(c) = code {
            codes.insert(*code_id, c.clone());
        }
        if role == VatLineRole::TaxDeferred.as_str() {
            let cote = cotes.get(account_id).copied().unwrap_or(naturel);
            let hors = matches!(piece, PieceRef::Invoice(_))
                && role_compte.as_deref() != Some("VatPayableDeferred");
            let net = dans_le_sens(cote, *debit, *credit);
            let i = impots.entry((*code_id, cote)).or_default();
            i.impot += net;
            if let Some(b) = base {
                i.declaree += if net < Decimal::ZERO { *b } else { -*b };
            }
            let mut solde = net;
            if let Some(k) = i.comptes.iter().position(|(c, _, _)| c == account_id) {
                solde += i.comptes.remove(k).1;
            }
            i.comptes.push((*account_id, solde, hors));
        } else {
            *bases
                .entry(*code_id)
                .or_default()
                .entry(*account_id)
                .or_insert(Decimal::ZERO) += dans_le_sens(naturel, *debit, *credit);
        }
    }
    let mut par_cote: BTreeMap<Cote, RestesDuCote> = BTreeMap::new();
    for ((code_id, cote), i) in &impots {
        let base = au_centime(
            bases
                .get(code_id)
                .map_or(Decimal::ZERO, |b| b.values().copied().sum())
                - i.declaree,
        );
        let impot = au_centime(i.impot);
        // Pour une facture client, la TVA différée est du côté de la vente
        // (C-2a-12) : un compte d'impôt préalable différé, ou sans rôle différé,
        // est un reste du mauvais côté.
        let ouverts: Vec<&(i64, Decimal, bool)> =
            i.comptes.iter().filter(|(_, m, _)| !m.is_zero()).collect();
        if ouverts.iter().any(|(_, _, hors)| *hors) {
            return Err(incoherence(
                piece,
                *code_id,
                &codes,
                impot,
                base,
                MotifIncoherence::WrongSide,
            ));
        }
        if ouverts.len() > 1 {
            return Err(incoherence(
                piece,
                *code_id,
                &codes,
                impot,
                base,
                MotifIncoherence::SeveralDeferredAccounts,
            ));
        }
        par_cote
            .entry(*cote)
            .or_default()
            .imposes
            .push(ResteImpose {
                code_id: *code_id,
                compte_differe_id: ouverts
                    .first()
                    .copied()
                    .or(i.comptes.last())
                    .expect("au moins une ligne")
                    .0,
                impot,
                base,
            });
    }
    let imposes: BTreeSet<i64> = impots.keys().map(|(code_id, _)| *code_id).collect();
    for (code_id, par_compte) in &bases {
        if imposes.contains(code_id) {
            continue;
        }
        for (compte_id, base) in par_compte {
            par_cote
                .entry(naturel)
                .or_default()
                .sans_impot
                .push(ResteSansImpot {
                    code_id: *code_id,
                    compte_id: *compte_id,
                    base: au_centime(*base),
                });
        }
    }
    // Une facture client garde son unique côté, même vide de reste (le
    // comportement de 87-2a) ; une pièce qui n'a que des lignes différées en a
    // toujours un.
    if par_cote.is_empty() {
        par_cote.insert(naturel, RestesDuCote::default());
    }
    Ok(RestesDifferes {
        cotes: par_cote,
        codes,
    })
}

/// Une ligne de transfert : `montant` au débit si `au_debit`, au crédit sinon.
fn ligne(account_id: i64, montant: Decimal, au_debit: bool, vat: LineVat) -> NewJournalEntryLine {
    NewJournalEntryLine {
        account_id,
        debit: if au_debit { montant } else { Decimal::ZERO },
        credit: if au_debit { Decimal::ZERO } else { montant },
        project_id: None,
        foreign: None,
        vat: Some(vat),
    }
}

/// Le plus grand groupe admis (`chk_jel_vat_group`).
const GROUPE_MAX: i16 = 999;

/// Les lignes d'un transfert (AC-8), groupes numérotés à partir de
/// `premier_groupe`, un par part ; rend les lignes et le groupe suivant. En
/// **vente** (en achat, les sens sont inversés, 87-2b) :
///
/// - part imposée `Encaissee` : `D compte différé` (`tax_deferred`) / `C compte
///   de TVA` (`tax`), même code, même groupe, base déclarée = la base de la part,
///   montants l'impôt de la part ;
/// - part sans impôt : `D compte de base` (`base_deferred`) / `C même compte`
///   (`base`), même code, même groupe, montants la base ;
/// - part imposée `Eteinte` : `D compte différé` (`tax_deferred`, base déclarée)
///   **seule** — sa contrepartie est le compte de la nature du solde, que
///   l'appelant écrit (la Story 87-2a passe les parts éteintes du solde par
///   `write_off_journal_lines` et n'appelle pas cette fonction pour elles ;
///   87-3a l'emploie).
///
/// `compte_tva_id` vaut `None` quand le transfert n'a aucune part imposée
/// `Encaissee` ; une telle part sans compte est un `DbError::Invariant`. Un
/// groupe au-delà de 999 → `DbError::Invariant` (inatteignable : 50 factures
/// par groupe et quelques codes par facture).
pub fn lignes_de_transfert(
    transfert: &Transfert,
    cote: Cote,
    compte_tva_id: Option<i64>,
    premier_groupe: i16,
) -> Result<(Vec<NewJournalEntryLine>, i16), DbError> {
    // En vente, le différé (créditeur) se solde au débit ; en achat, au crédit.
    let differe_au_debit = cote == Cote::Vente;
    let mut lignes = Vec::new();
    let mut groupe = premier_groupe;
    let mut prendre = || -> Result<i16, DbError> {
        if !(1..=GROUPE_MAX).contains(&groupe) {
            return Err(DbError::Invariant(format!(
                "transfert : groupe TVA {groupe} hors de 1..={GROUPE_MAX}"
            )));
        }
        let g = groupe;
        groupe += 1;
        Ok(g)
    };
    for p in &transfert.parts_imposees {
        let g = prendre()?;
        let vat = |role| LineVat {
            code_id: p.code_id,
            role,
            group: g,
            base_amount: Some(p.base),
            activity_id: None,
        };
        lignes.push(ligne(
            p.compte_differe_id,
            p.impot,
            differe_au_debit,
            vat(VatLineRole::TaxDeferred),
        ));
        if transfert.issue == Issue::Encaissee {
            let compte_tva = compte_tva_id.ok_or_else(|| {
                DbError::Invariant("transfert : part imposée sans compte de TVA".into())
            })?;
            lignes.push(ligne(
                compte_tva,
                p.impot,
                !differe_au_debit,
                vat(VatLineRole::Tax),
            ));
        }
    }
    if transfert.issue == Issue::Encaissee {
        for p in &transfert.parts_sans_impot {
            let g = prendre()?;
            let vat = |role| LineVat {
                code_id: p.code_id,
                role,
                group: g,
                base_amount: None,
                activity_id: None,
            };
            lignes.push(ligne(
                p.compte_id,
                p.base,
                differe_au_debit,
                vat(VatLineRole::BaseDeferred),
            ));
            lignes.push(ligne(
                p.compte_id,
                p.base,
                !differe_au_debit,
                vat(VatLineRole::Base),
            ));
        }
    }
    Ok((lignes, groupe))
}

/// Les comptes de TVA lus pour un règlement — **un par rôle**, mémorisés pour
/// qu'un groupe ne lise chaque rôle qu'une fois (`VatPayable` pour une vente ;
/// `VatRecoverable` pour l'impôt préalable de 87-2b, qui lit les deux pour une
/// acquisition différée, C-2b-10).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ComptesTva {
    pub vat_payable: Option<i64>,
    pub vat_recoverable: Option<i64>,
}

/// Ce que rend l'orchestration.
#[derive(Debug, Clone, Default)]
pub struct TransfertEcrit {
    /// Les lignes à ajouter **à la fin** de l'écriture (AC-9) ; vides pour une
    /// extinction (l'appelant passe les parts éteintes à
    /// `write_off_journal_lines`, AC-11 S2) et pour une pièce sans reste.
    pub lignes: Vec<NewJournalEntryLine>,
    /// Le groupe TVA suivant (`premier_groupe` si rien n'est écrit).
    pub groupe_suivant: i16,
    /// L'entrée d'audit `vat_transfer` (AC-13), `None` si rien n'est transféré.
    pub audit: Option<serde_json::Value>,
    /// Les transferts calculés, par côté (vides si rien n'est transféré).
    pub transferts: Vec<(Cote, Transfert)>,
}

/// **La** fonction publique d'orchestration du transfert d'un règlement (AC-11,
/// C-2a-13), appelée par les quatre chemins de règlement client, **dans** leur
/// transaction, sous le verrou de la facture qu'ils prennent déjà, **avant**
/// `journal_entries::create_in_tx` : restes (AC-6) puis [`transfert_des_restes_in_tx`].
///
/// Story 87-7c (AC-1) — `date` est celle du règlement : datée d'avant la dernière
/// transition vivante de la pièce, elle est refusée **avant** toute lecture des
/// restes ([`super::vat_mode_transitions::refuser_si_date_avant_transition_in`]).
#[allow(clippy::too_many_arguments)]
pub async fn transfert_du_reglement_in_tx(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    date: chrono::NaiveDate,
    regle: Decimal,
    du_avant: Decimal,
    issue: Issue,
    compte_solde_id: i64,
    premier_groupe: i16,
    comptes_tva: &mut ComptesTva,
) -> Result<TransfertEcrit, DbError> {
    super::vat_mode_transitions::refuser_si_date_avant_transition_in(conn, company_id, piece, date)
        .await?;
    let restes = restes_de_la_piece_in_tx(conn, company_id, piece).await?;
    transfert_des_restes_in_tx(
        conn,
        company_id,
        piece,
        &restes,
        regle,
        du_avant,
        issue,
        compte_solde_id,
        premier_groupe,
        comptes_tva,
    )
    .await
}

/// Le transfert de restes **déjà lus** (le solde du reste les lit à son étape 5,
/// pour décider de la préséance sur la ventilation de la Story 85-5) :
///
/// - une pièce sans reste utile (restes vides ou nuls, AC-7) → un
///   [`TransfertEcrit`] vide, sans rien lire de plus ;
/// - sinon, par côté : [`calculer_transfert`] (incohérence →
///   `VAT_DEFERRED_BALANCE_INCONSISTENT` ; entrée hors contrat →
///   `DbError::Invariant`), puis, s'il y a une part imposée `Encaissee`, le
///   compte de TVA du rôle (lu une fois, mémorisé dans `comptes_tva`) et la
///   garde du compte soldé, au sujet choisi par `(pièce, côté)` :
///   `(Invoice, Vente)` → `GapAccountRole::VatPayable` ; `(SupplierInvoice,
///   Achat)` → `GapAccountRole::VatRecoverable` ; `(SupplierInvoice, Vente)`
///   (acquisition) → `GapAccountRole::AcquisitionVatPayable` (Story 87-2b) ;
///   `(Invoice, Achat)`, inatteignable → `DbError::Invariant` ; enfin les lignes
///   ([`lignes_de_transfert`], sauf pour une extinction). Les côtés se traitent
///   dans l'ordre de lecture des comptes (fournisseur : achat, puis vente).
#[allow(clippy::too_many_arguments)]
pub async fn transfert_des_restes_in_tx(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    restes: &RestesDifferes,
    regle: Decimal,
    du_avant: Decimal,
    issue: Issue,
    compte_solde_id: i64,
    premier_groupe: i16,
    comptes_tva: &mut ComptesTva,
) -> Result<TransfertEcrit, DbError> {
    let mut sortie = TransfertEcrit {
        groupe_suivant: premier_groupe,
        ..TransfertEcrit::default()
    };
    if !restes.a_un_reste() {
        return Ok(sortie);
    }
    let mut audit = Vec::new();
    // Story 87-2b (C-2b-10) — l'ordre des côtés est celui de la lecture des
    // comptes de TVA : la vente pour une facture client ; pour une facture
    // fournisseur, l'achat (impôt préalable) **puis** la vente (TVA due d'une
    // acquisition) — les deux comptes absents, le refus nomme l'impôt préalable.
    let ordre: [Cote; 2] = match piece {
        PieceRef::Invoice(_) => [Cote::Vente, Cote::Achat],
        PieceRef::SupplierInvoice(_) => [Cote::Achat, Cote::Vente],
    };
    for (cote, r) in ordre.iter().filter_map(|c| restes.cotes.get_key_value(c)) {
        let transfert = calculer_transfert(&EntreeTransfert {
            cote: *cote,
            imposes: r.imposes.clone(),
            sans_impot: r.sans_impot.clone(),
            regle,
            du_avant,
            issue,
        })
        .map_err(|e| match e {
            IncoherenceDiffere::Entree(m) => DbError::Invariant(m),
            IncoherenceDiffere::Reste {
                code_id,
                impot,
                base,
                motif,
            } => incoherence(piece, code_id, &restes.codes, impot, base, motif),
        })?;
        if transfert.est_vide() {
            continue;
        }
        let compte_tva = if issue == Issue::Encaissee && !transfert.parts_imposees.is_empty() {
            let (role, sujet, memo) = match (piece, cote) {
                (PieceRef::Invoice(_), Cote::Vente) => (
                    DesignatedRole::VatPayable,
                    ClaimSubject::Designated(GapAccountRole::VatPayable),
                    &mut comptes_tva.vat_payable,
                ),
                // Story 87-2b (AC-7, AC-8, C-2b-11) — le paiement fournisseur :
                // l'impôt préalable, et la TVA due d'une acquisition, comparés à
                // la dette.
                (PieceRef::SupplierInvoice(_), Cote::Achat) => (
                    DesignatedRole::VatRecoverable,
                    ClaimSubject::Designated(GapAccountRole::VatRecoverable),
                    &mut comptes_tva.vat_recoverable,
                ),
                (PieceRef::SupplierInvoice(_), Cote::Vente) => (
                    DesignatedRole::VatPayable,
                    ClaimSubject::Designated(GapAccountRole::AcquisitionVatPayable),
                    &mut comptes_tva.vat_payable,
                ),
                // Inatteignable : la lecture refuse un reste d'achat d'une facture
                // client (`wrong_side`, C-2a-12).
                (PieceRef::Invoice(_), Cote::Achat) => {
                    return Err(DbError::Invariant(format!(
                        "transfert : côté {} d'une facture client {piece:?}",
                        cote.as_str()
                    )));
                }
            };
            let id = match *memo {
                Some(id) => id,
                None => {
                    let id = vat_account_for_transfer(conn, company_id, role).await?;
                    *memo = Some(id);
                    id
                }
            };
            refuse_if_claim_account(conn, company_id, id, compte_solde_id, sujet).await?;
            Some(id)
        } else {
            None
        };
        if issue == Issue::Encaissee {
            let (lignes, suivant) =
                lignes_de_transfert(&transfert, *cote, compte_tva, sortie.groupe_suivant)?;
            sortie.lignes.extend(lignes);
            sortie.groupe_suivant = suivant;
        }
        for p in &transfert.parts_imposees {
            audit.push(match issue {
                Issue::Encaissee => serde_json::json!({
                    "vat_code_id": p.code_id,
                    "kind": "transfer",
                    "deferred_account_id": p.compte_differe_id,
                    "vat_account_id": compte_tva,
                    "tax": p.impot,
                    "base": p.base,
                }),
                Issue::Eteinte => serde_json::json!({
                    "vat_code_id": p.code_id,
                    "kind": "extinguished",
                    "deferred_account_id": p.compte_differe_id,
                    "tax": p.impot,
                    "base": p.base,
                }),
            });
        }
        for p in &transfert.parts_sans_impot {
            audit.push(serde_json::json!({
                "vat_code_id": p.code_id,
                "kind": "reclass",
                "account_id": p.compte_id,
                "base": p.base,
            }));
        }
        sortie.transferts.push((*cote, transfert));
    }
    if !audit.is_empty() {
        sortie.audit = Some(serde_json::Value::Array(audit));
    }
    Ok(sortie)
}

/// Ajoute la clé d'audit `vat_transfer` à des `details`, seulement quand un
/// transfert est écrit (AC-13 : une pièce en convenu garde un audit identique).
pub fn avec_transfert(details: &mut serde_json::Value, ecrit: &TransfertEcrit) {
    if let (Some(a), Some(o)) = (&ecrit.audit, details.as_object_mut()) {
        o.insert("vat_transfer".into(), a.clone());
    }
}

/// Une entrée d'audit `vat_transfer` en camelCase (`vatCodeId`,
/// `deferredAccountId`, `vatAccountId`, `accountId`), la convention de
/// `supplier_invoice.paid`.
fn en_camel(entree: &serde_json::Value) -> serde_json::Value {
    let Some(o) = entree.as_object() else {
        return entree.clone();
    };
    let cle = |k: &str| -> String {
        let mut sortie = String::with_capacity(k.len());
        let mut majuscule = false;
        for c in k.chars() {
            if c == '_' {
                majuscule = true;
            } else if majuscule {
                sortie.extend(c.to_uppercase());
                majuscule = false;
            } else {
                sortie.push(c);
            }
        }
        sortie
    };
    serde_json::Value::Object(o.iter().map(|(k, v)| (cle(k), v.clone())).collect())
}

/// Story 87-2b (AC-11) — ajoute `vatTransfer` (clés en camelCase, comme les
/// autres `details` de `supplier_invoice.paid`) à des `details`, **seulement**
/// quand un transfert est écrit : une facture en convenu garde un audit
/// identique.
pub fn avec_transfert_fournisseur(details: &mut serde_json::Value, ecrit: &TransfertEcrit) {
    if let (Some(serde_json::Value::Array(a)), Some(o)) = (&ecrit.audit, details.as_object_mut()) {
        o.insert(
            "vatTransfer".into(),
            serde_json::Value::Array(a.iter().map(en_camel).collect()),
        );
    }
}

/// Story 87-2b (AC-11) — le **total** des transferts d'un paiement groupé, par
/// code (et par sorte, compte différé, compte de TVA, compte de base), dans la
/// forme `vat_transfer` de 87-2a (snake_case) ; `None` si aucun membre n'a de
/// transfert. Les montants s'additionnent au centime, dans l'ordre des clés.
pub fn total_des_transferts(ecrits: &[TransfertEcrit]) -> Option<serde_json::Value> {
    type Cle = (i64, String, Option<i64>, Option<i64>, Option<i64>);
    let mut total: BTreeMap<Cle, (Option<Decimal>, Decimal)> = BTreeMap::new();
    let entier = |e: &serde_json::Value, k: &str| e.get(k).and_then(serde_json::Value::as_i64);
    let montant = |e: &serde_json::Value, k: &str| {
        e.get(k)
            .and_then(serde_json::Value::as_str)
            .and_then(|s| s.parse::<Decimal>().ok())
    };
    for e in ecrits
        .iter()
        .filter_map(|t| t.audit.as_ref())
        .filter_map(serde_json::Value::as_array)
        .flatten()
    {
        let cle: Cle = (
            entier(e, "vat_code_id").unwrap_or_default(),
            e.get("kind")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string(),
            entier(e, "deferred_account_id"),
            entier(e, "vat_account_id"),
            entier(e, "account_id"),
        );
        let (impot, base) = total.entry(cle).or_insert((None, Decimal::ZERO));
        if let Some(t) = montant(e, "tax") {
            *impot = Some(impot.unwrap_or_default() + t);
        }
        *base += montant(e, "base").unwrap_or_default();
    }
    if total.is_empty() {
        return None;
    }
    let entrees = total
        .into_iter()
        .map(|((code, kind, differe, tva, compte), (impot, base))| {
            let mut v = serde_json::json!({ "vat_code_id": code, "kind": kind, "base": base });
            let o = v.as_object_mut().expect("objet");
            if let Some(id) = differe {
                o.insert("deferred_account_id".into(), id.into());
            }
            if kind == "transfer" {
                o.insert("vat_account_id".into(), serde_json::json!(tva));
            }
            if let Some(id) = compte {
                o.insert("account_id".into(), id.into());
            }
            if let Some(t) = impot {
                o.insert("tax".into(), serde_json::json!(t));
            }
            v
        })
        .collect();
    Some(serde_json::Value::Array(entrees))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kesh_core::accounting::vat_transfert::{PartImposee, PartSansImpot};
    use rust_decimal_macros::dec;

    fn l(
        compte: i64,
        (debit, credit): (Decimal, Decimal),
        code: i64,
        role: &str,
        base: Option<Decimal>,
        role_compte: Option<&str>,
    ) -> LigneDifferee {
        (
            compte,
            debit,
            credit,
            code,
            role.to_string(),
            base,
            role_compte.map(str::to_string),
            Some(format!("C{code}")),
        )
    }

    const Z: Decimal = Decimal::ZERO;

    /// [`sommer`], le côté de chaque compte lu à son rôle (achat à défaut).
    fn somme_de(piece: PieceRef, lignes: &[LigneDifferee]) -> Result<RestesDifferes, DbError> {
        let cotes = lignes
            .iter()
            .map(|l| {
                let c = match piece {
                    PieceRef::Invoice(_) => Cote::Vente,
                    PieceRef::SupplierInvoice(_) => {
                        cote_du_role(l.6.as_deref()).unwrap_or(Cote::Achat)
                    }
                };
                (l.0, c)
            })
            .collect();
        sommer(piece, lignes, &cotes)
    }

    /// Story 87-7b1 (AC-8) — un compte différé soldé ne compte plus, ni pour
    /// `several_deferred_accounts` ni pour `wrong_side`, ses bases déclarées
    /// restant comptées ; tous soldés, le dernier mouvementé est rendu.
    #[test]
    fn un_compte_differe_solde_ne_compte_plus() {
        let p = PieceRef::Invoice(1);
        let mut lignes = vec![
            l(30, (Z, dec!(1000)), 1, "base_deferred", None, None),
            l(22, (Z, dec!(81)), 1, "tax_deferred", None, None),
            l(22, (dec!(81), Z), 1, "tax_deferred", Some(dec!(1000)), None),
            l(
                24,
                (Z, dec!(81)),
                1,
                "tax_deferred",
                Some(dec!(1000)),
                Some("VatPayableDeferred"),
            ),
        ];
        let r = somme_de(p, &lignes).unwrap();
        let i = &r.cotes[&Cote::Vente].imposes[0];
        assert_eq!(
            (i.compte_differe_id, i.impot, i.base),
            (24, dec!(81), dec!(1000))
        );
        lignes.push(l(
            24,
            (dec!(81), Z),
            1,
            "tax_deferred",
            Some(dec!(1000)),
            Some("VatPayableDeferred"),
        ));
        let r = somme_de(p, &lignes).unwrap();
        assert!(!r.a_un_reste());
        assert_eq!(r.cotes[&Cote::Vente].imposes[0].compte_differe_id, 24);
    }

    /// Vente différée à deux codes (un imposé, un sans impôt), un transfert
    /// partiel : impôt et base du code imposé diminués de la part, base du code
    /// sans impôt reclassée.
    #[test]
    fn les_sommes_par_code_et_par_cote() {
        let p = PieceRef::Invoice(1);
        let lignes = vec![
            // Vente : base 100 et 8.10 différés (code 1), 30 sans impôt (code 2).
            l(30, (Z, dec!(100)), 1, "base_deferred", None, None),
            l(
                22,
                (Z, dec!(8.10)),
                1,
                "tax_deferred",
                None,
                Some("VatPayableDeferred"),
            ),
            l(31, (Z, dec!(30)), 2, "base_deferred", None, None),
            // Règlement : transfert de 4.05 sur base 50, reclassement de 15.
            l(
                22,
                (dec!(4.05), Z),
                1,
                "tax_deferred",
                Some(dec!(50)),
                Some("VatPayableDeferred"),
            ),
            l(31, (dec!(15), Z), 2, "base_deferred", None, None),
        ];
        let r = somme_de(p, &lignes).unwrap();
        assert!(r.a_un_reste());
        let v = &r.cotes[&Cote::Vente];
        assert_eq!(
            v.imposes,
            vec![ResteImpose {
                code_id: 1,
                compte_differe_id: 22,
                impot: dec!(4.05),
                base: dec!(50)
            }]
        );
        assert_eq!(
            v.sans_impot,
            vec![ResteSansImpot {
                code_id: 2,
                compte_id: 31,
                base: dec!(15)
            }]
        );
        assert_eq!(r.codes[&1], "C1");
    }

    /// Vide (aucune ligne) ≠ reste nul (lignes soldées).
    #[test]
    fn vide_et_nul_ne_se_confondent_pas() {
        let p = PieceRef::Invoice(1);
        let vide = somme_de(p, &[]).unwrap();
        assert!(vide.est_vide() && !vide.est_nul() && !vide.a_un_reste());
        let nul = somme_de(
            p,
            &[
                l(30, (Z, dec!(100)), 1, "base_deferred", None, None),
                l(30, (dec!(100), Z), 1, "base_deferred", None, None),
            ],
        )
        .unwrap();
        assert!(!nul.est_vide() && nul.est_nul() && !nul.a_un_reste());
    }

    /// Les deux incohérences jugées à la lecture : le mauvais côté et deux
    /// comptes différés.
    #[test]
    fn mauvais_cote_et_plusieurs_comptes() {
        let p = PieceRef::Invoice(1);
        let e = somme_de(
            p,
            &[
                l(30, (Z, dec!(100)), 1, "base_deferred", None, None),
                l(
                    23,
                    (Z, dec!(8.10)),
                    1,
                    "tax_deferred",
                    None,
                    Some("VatRecoverableDeferred"),
                ),
            ],
        )
        .unwrap_err();
        assert!(
            matches!(e, DbError::VatDeferredBalanceInconsistent { reason: "wrong_side", vat_code_id: 1, ref vat_code, .. } if vat_code == "C1"),
            "{e:?}"
        );
        let e = somme_de(
            p,
            &[
                l(30, (Z, dec!(100)), 1, "base_deferred", None, None),
                l(
                    22,
                    (Z, dec!(4)),
                    1,
                    "tax_deferred",
                    None,
                    Some("VatPayableDeferred"),
                ),
                l(
                    24,
                    (Z, dec!(4.10)),
                    1,
                    "tax_deferred",
                    None,
                    Some("VatPayableDeferred"),
                ),
            ],
        )
        .unwrap_err();
        assert!(
            matches!(
                e,
                DbError::VatDeferredBalanceInconsistent {
                    reason: "several_deferred_accounts",
                    ..
                }
            ),
            "{e:?}"
        );
    }

    /// Story 87-2b (AC-2, C-2b-7) — un achat différé : un code à part non
    /// déductible (la part déductible seule sur le compte différé), un code sans
    /// impôt, et une acquisition (deux comptes différés, un par côté) ; le côté
    /// se lit au rôle du compte différé (mutation M4), les deux côtés de
    /// l'acquisition lisent la même base, jamais `several_deferred_accounts` ni
    /// une base négative.
    #[test]
    fn les_sommes_d_un_achat_par_code_et_par_cote() {
        let p = PieceRef::SupplierInvoice(1);
        let lignes = vec![
            // Code 1 (50 % déductible) : base 100 au débit, 4.05 différés.
            l(40, (dec!(100), Z), 1, "base_deferred", None, None),
            l(
                23,
                (dec!(4.05), Z),
                1,
                "tax_deferred",
                None,
                Some("VatRecoverableDeferred"),
            ),
            // Code 2 sans impôt : base 30.
            l(41, (dec!(30), Z), 2, "base_deferred", None, None),
            // Code 3 acquisition : base 1000 ; dette 81 au crédit de la TVA due
            // différée, déduction 81 au débit de l'impôt préalable différé.
            l(42, (dec!(1000), Z), 3, "base_deferred", None, None),
            l(
                24,
                (Z, dec!(81)),
                3,
                "tax_deferred",
                None,
                Some("VatPayableDeferred"),
            ),
            l(
                23,
                (dec!(81), Z),
                3,
                "tax_deferred",
                None,
                Some("VatRecoverableDeferred"),
            ),
        ];
        let r = somme_de(p, &lignes).unwrap();
        let achat = &r.cotes[&Cote::Achat];
        assert_eq!(
            achat.imposes,
            vec![
                ResteImpose {
                    code_id: 1,
                    compte_differe_id: 23,
                    impot: dec!(4.05),
                    base: dec!(100)
                },
                ResteImpose {
                    code_id: 3,
                    compte_differe_id: 23,
                    impot: dec!(81),
                    base: dec!(1000)
                },
            ]
        );
        assert_eq!(
            achat.sans_impot,
            vec![ResteSansImpot {
                code_id: 2,
                compte_id: 41,
                base: dec!(30)
            }]
        );
        assert_eq!(
            r.cotes[&Cote::Vente].imposes,
            vec![ResteImpose {
                code_id: 3,
                compte_differe_id: 24,
                impot: dec!(81),
                base: dec!(1000)
            }]
        );
        assert!(r.cotes[&Cote::Vente].sans_impot.is_empty());
        // Le transfert du paiement, sommé avec l'achat (une transition le
        // ferait) : restes nuls des deux côtés.
        let mut soldees = lignes.clone();
        soldees.extend([
            l(
                23,
                (Z, dec!(4.05)),
                1,
                "tax_deferred",
                Some(dec!(100)),
                Some("VatRecoverableDeferred"),
            ),
            l(41, (Z, dec!(30)), 2, "base_deferred", None, None),
            l(
                23,
                (Z, dec!(81)),
                3,
                "tax_deferred",
                Some(dec!(1000)),
                Some("VatRecoverableDeferred"),
            ),
            l(
                24,
                (dec!(81), Z),
                3,
                "tax_deferred",
                Some(dec!(1000)),
                Some("VatPayableDeferred"),
            ),
        ]);
        let r = somme_de(p, &soldees).unwrap();
        assert!(r.est_nul(), "{r:?}");
    }

    /// Story 87-2b (C-2b-13) — une facture fournisseur dont une ligne
    /// `tax_deferred` est sur un compte sans rôle différé : comptée au côté de
    /// l'achat, sans `wrong_side` (réservé à la facture client) ; deux comptes
    /// d'impôt préalable différé pour un code → `several_deferred_accounts`.
    #[test]
    fn achat_sans_mauvais_cote_mais_deux_comptes() {
        let p = PieceRef::SupplierInvoice(1);
        let r = somme_de(
            p,
            &[
                l(40, (dec!(100), Z), 1, "base_deferred", None, None),
                l(25, (dec!(8.10), Z), 1, "tax_deferred", None, None),
            ],
        )
        .unwrap();
        assert_eq!(r.cotes[&Cote::Achat].imposes[0].compte_differe_id, 25);
        let e = somme_de(
            p,
            &[
                l(40, (dec!(100), Z), 1, "base_deferred", None, None),
                l(
                    23,
                    (dec!(4), Z),
                    1,
                    "tax_deferred",
                    None,
                    Some("VatRecoverableDeferred"),
                ),
                l(
                    26,
                    (dec!(4.10), Z),
                    1,
                    "tax_deferred",
                    None,
                    Some("VatRecoverableDeferred"),
                ),
            ],
        )
        .unwrap_err();
        assert!(
            matches!(
                e,
                DbError::VatDeferredBalanceInconsistent {
                    reason: "several_deferred_accounts",
                    piece: PieceRef::SupplierInvoice(1),
                    ..
                }
            ),
            "{e:?}"
        );
    }

    /// Story 87-2b (AC-5) — la forme des lignes en achat : `D impôt préalable /
    /// C différé` à base déclarée (la forme du marqueur « groupe de transfert »,
    /// une ligne `tax_deferred` à base déclarée), et le reclassement `D base /
    /// C base_deferred`.
    #[test]
    fn la_forme_des_lignes_en_achat() {
        let (lignes, suivant) =
            lignes_de_transfert(&transfert(Issue::Encaissee), Cote::Achat, Some(17), 1).unwrap();
        assert_eq!(suivant, 3);
        let forme: Vec<_> = lignes
            .iter()
            .map(|l| {
                let v = l.vat.as_ref().unwrap();
                (
                    l.account_id,
                    l.debit,
                    l.credit,
                    v.role,
                    v.group,
                    v.base_amount,
                )
            })
            .collect();
        assert_eq!(
            forme,
            vec![
                (
                    22,
                    Z,
                    dec!(4.05),
                    VatLineRole::TaxDeferred,
                    1,
                    Some(dec!(50))
                ),
                (17, dec!(4.05), Z, VatLineRole::Tax, 1, Some(dec!(50))),
                (31, Z, dec!(15), VatLineRole::BaseDeferred, 2, None),
                (31, dec!(15), Z, VatLineRole::Base, 2, None),
            ]
        );
    }

    /// Story 87-2b (AC-11) — l'audit en camelCase et le total d'un groupe.
    #[test]
    fn l_audit_fournisseur_et_le_total_du_groupe() {
        let ecrit = |tax: &str, base: &str| TransfertEcrit {
            audit: Some(serde_json::json!([
                { "vat_code_id": 1, "kind": "transfer", "deferred_account_id": 23,
                  "vat_account_id": 17, "tax": tax, "base": base },
                { "vat_code_id": 2, "kind": "reclass", "account_id": 41, "base": "30" },
            ])),
            ..TransfertEcrit::default()
        };
        let mut d = serde_json::json!({ "amount": "1" });
        avec_transfert_fournisseur(&mut d, &ecrit("4.05", "100"));
        assert_eq!(d["vatTransfer"][0]["vatCodeId"], 1);
        assert_eq!(d["vatTransfer"][0]["deferredAccountId"], 23);
        assert_eq!(d["vatTransfer"][0]["vatAccountId"], 17);
        assert_eq!(d["vatTransfer"][1]["accountId"], 41);
        let mut vide = serde_json::json!({ "amount": "1" });
        avec_transfert_fournisseur(&mut vide, &TransfertEcrit::default());
        assert!(vide.get("vatTransfer").is_none());
        let total = total_des_transferts(&[
            ecrit("4.05", "100"),
            TransfertEcrit::default(),
            ecrit("1.10", "20"),
        ])
        .unwrap();
        assert_eq!(total[0]["vat_code_id"], 1);
        assert_eq!(total[0]["tax"], "5.15");
        assert_eq!(total[0]["base"], "120");
        assert_eq!(total[0]["vat_account_id"], 17);
        assert_eq!(total[1]["kind"], "reclass");
        assert_eq!(total[1]["base"], "60");
        assert!(total[1].get("tax").is_none());
        assert!(total_des_transferts(&[TransfertEcrit::default()]).is_none());
    }

    fn transfert(issue: Issue) -> Transfert {
        Transfert {
            issue,
            parts_imposees: vec![PartImposee {
                code_id: 1,
                compte_differe_id: 22,
                impot: dec!(4.05),
                base: dec!(50),
            }],
            parts_sans_impot: vec![PartSansImpot {
                code_id: 2,
                compte_id: 31,
                base: dec!(15),
            }],
        }
    }

    /// La forme des lignes en vente (AC-8) : transfert puis reclassement, un
    /// groupe par part, à partir du premier groupe.
    #[test]
    fn la_forme_des_lignes_en_vente() {
        let (lignes, suivant) =
            lignes_de_transfert(&transfert(Issue::Encaissee), Cote::Vente, Some(20), 3).unwrap();
        assert_eq!(suivant, 5);
        let vu: Vec<_> = lignes
            .iter()
            .map(|x| {
                let v = x.vat.as_ref().unwrap();
                (
                    x.account_id,
                    x.debit,
                    x.credit,
                    v.code_id,
                    v.role,
                    v.group,
                    v.base_amount,
                )
            })
            .collect();
        assert_eq!(
            vu,
            vec![
                (
                    22,
                    dec!(4.05),
                    Z,
                    1,
                    VatLineRole::TaxDeferred,
                    3,
                    Some(dec!(50))
                ),
                (20, Z, dec!(4.05), 1, VatLineRole::Tax, 3, Some(dec!(50))),
                (31, dec!(15), Z, 2, VatLineRole::BaseDeferred, 4, None),
                (31, Z, dec!(15), 2, VatLineRole::Base, 4, None),
            ]
        );
        assert!(
            lignes
                .iter()
                .all(|x| x.project_id.is_none() && x.foreign.is_none())
        );
    }

    /// L'extinction : la ligne différée seule, sans compte de TVA ; une part
    /// imposée reçue sans compte est un invariant ; groupe au-delà de 999.
    #[test]
    fn extinction_compte_absent_et_groupe_max() {
        let (lignes, _) =
            lignes_de_transfert(&transfert(Issue::Eteinte), Cote::Vente, None, 1).unwrap();
        assert_eq!(lignes.len(), 1);
        assert_eq!(lignes[0].debit, dec!(4.05));
        assert!(matches!(
            lignes_de_transfert(&transfert(Issue::Encaissee), Cote::Vente, None, 1),
            Err(DbError::Invariant(_))
        ));
        assert!(matches!(
            lignes_de_transfert(&transfert(Issue::Encaissee), Cote::Vente, Some(20), 999),
            Err(DbError::Invariant(_))
        ));
        // 50 factures × 3 codes tiennent sous 999.
        let mut g = 1;
        for _ in 0..50 {
            for _ in 0..3 {
                let t = Transfert {
                    issue: Issue::Encaissee,
                    parts_imposees: vec![transfert(Issue::Encaissee).parts_imposees[0].clone()],
                    parts_sans_impot: vec![],
                };
                g = lignes_de_transfert(&t, Cote::Vente, Some(20), g).unwrap().1;
            }
        }
        assert_eq!(g, 151);
    }

    /// En achat (87-2b), les sens s'inversent.
    #[test]
    fn en_achat_les_sens_s_inversent() {
        let (lignes, _) =
            lignes_de_transfert(&transfert(Issue::Encaissee), Cote::Achat, Some(20), 1).unwrap();
        assert_eq!((lignes[0].debit, lignes[0].credit), (Z, dec!(4.05)));
        assert_eq!((lignes[1].debit, lignes[1].credit), (dec!(4.05), Z));
    }
}
