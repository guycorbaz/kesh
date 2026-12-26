//! Story 87-3a — la **transition convenu ↔ reçu** (art. 106 OTVA), côté dépôt
//! (pendant `kesh-db` du module pur `kesh_core::accounting::vat_mode_transition`).
//!
//! - les **pièces ouvertes** au 31.12.`N − 1` ([`pieces_ouvertes_in`]) : factures
//!   client `validated` à reste dû positif, factures fournisseur `open`, leurs
//!   lignes codées d'origine et leur reste différé (87-2a, lu par
//!   [`super::vat_transfert::restes_de_la_piece_in_tx`]) ;
//! - les **comptes cibles** (TVA due, impôt préalable désignés ; comptes différés,
//!   C-0-3) résolus pour l'aperçu ([`comptes_cibles_conseil`], sans verrou) ou pour
//!   l'écriture ([`comptes_cibles_in_tx`], refus des codes existants) ;
//! - les **lignes** d'une correction ([`lignes_de_la_correction`]) : celles de
//!   [`super::vat_transfert::lignes_de_transfert`], **inversées** pour convenu →
//!   reçu ([`inverser_lignes`], un seul site) ;
//! - l'**écriture** ([`ecrire_in_tx`]) : une écriture par pièce, puis l'audit
//!   `vat_transition.posted` qui les retrouve (C-3a-4, sans colonne neuve) ;
//! - la **relecture par l'audit** : [`sources_de_transition`] (le point d'entrée
//!   de 87-2a, rempli ici), [`transition_active_in`], la TVA d'une pièce
//!   transitionnée pour son solde (AC-10, [`tva_de_la_transition_in`]) et le refus
//!   des gestes qui contre-passent l'origine (AC-11, [`refuser_si_transition_in`]).
//!
//! Toutes les lectures sont bornées par `company_id`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_mode_transition::{
    COMPTE_NON_RESOLU, ComptesCibles, ComptesRequis, CorrectionDePiece, GenrePiece, LigneDeLaPiece,
    PieceOuverte, PieceTransition, SensTransition, SortieDuDiffere,
};
use kesh_core::accounting::vat_received::choisir_compte_differe;
use kesh_core::accounting::vat_transfert::Cote;
use kesh_core::chart_of_accounts::AccountRole;
use rust_decimal::Decimal;
use sqlx::{MySql, MySqlConnection, Transaction};

use super::company_invoice_settings::{DesignatedRole, vat_account_for_transfer};
use super::vat_transfert::{self, PieceRef, lignes_de_transfert};
use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::{Journal, NewJournalEntry, NewJournalEntryLine};
use crate::errors::{DbError, map_db_error};

/// L'action d'audit d'une transition confirmée.
pub const ACTION_TRANSITION: &str = "vat_transition.posted";
/// Le type d'entité de son audit (`entity_id` = l'année `N`).
pub const ENTITE_TRANSITION: &str = "vat_year";

/// La taille des lots de lecture `IN (…)` (patron de `document_owners`).
const LOT: usize = 500;

/// Les gestes qui contre-passent l'écriture d'origine d'une pièce, refusés sur
/// une pièce transitionnée (AC-11) ; le geste choisit le message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GesteSurPiece {
    /// L'avoir d'une facture client.
    Avoir,
    /// La dévalidation d'une facture client.
    DevalidationFacture,
    /// L'annulation d'une facture fournisseur ouverte.
    AnnulationFournisseur,
    /// Le repassage en brouillon d'une facture fournisseur.
    BrouillonFournisseur,
}

/// La pièce du dépôt d'une pièce du cœur.
pub fn piece_ref(p: PieceTransition) -> PieceRef {
    match p.genre {
        GenrePiece::Facture => PieceRef::Invoice(p.id),
        GenrePiece::FactureFournisseur => PieceRef::SupplierInvoice(p.id),
    }
}

/// La pièce du cœur d'une pièce du dépôt.
pub fn piece_transition(p: PieceRef) -> PieceTransition {
    match p {
        PieceRef::Invoice(id) => PieceTransition {
            genre: GenrePiece::Facture,
            id,
        },
        PieceRef::SupplierInvoice(id) => PieceTransition {
            genre: GenrePiece::FactureFournisseur,
            id,
        },
    }
}

/// Le genre d'une pièce lu dans l'audit (`invoice`, `supplierInvoice`).
fn piece_du_genre(kind: &str, id: i64) -> Option<PieceRef> {
    match kind {
        "invoice" => Some(PieceRef::Invoice(id)),
        "supplierInvoice" => Some(PieceRef::SupplierInvoice(id)),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// La relecture par l'audit
// ---------------------------------------------------------------------------

/// Une écriture nommée par une entrée `vat_transition.posted`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EcritureDeTransition {
    pub journal_entry_id: i64,
    pub piece: PieceRef,
}

/// Une entrée d'audit `vat_transition.posted` lue.
#[derive(Debug, Clone)]
struct TransitionLue {
    year: i64,
    created_at: NaiveDateTime,
    actor_label: String,
    ecritures: Vec<EcritureDeTransition>,
    /// Story 87-6a1 (AC-10) — les pièces signalées `redeferral_required`, figées
    /// à la confirmation.
    signalees: Vec<PieceSignalee>,
}

/// Story 87-6a1 (AC-10) — le motif d'une pièce à re-différer (`ignored[].reason`).
pub const MOTIF_A_RE_DIFFERER: &str = "redeferral_required";

/// Story 87-6a1 (AC-10) — une entrée de `toReverse` (contrat de l'API, et forme
/// figée dans l'audit `vat_transition.posted`) : `{ side, vatCodeId,
/// vatAccountId, base, tax }`, montants à deux décimales.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartSignalee {
    /// `sale` ou `purchase`.
    pub side: String,
    pub vat_code_id: i64,
    /// Le compte ordinaire de la transition ; `null` pour un code sans impôt.
    pub vat_account_id: Option<i64>,
    pub base: Decimal,
    pub tax: Decimal,
}

impl PartSignalee {
    /// L'entrée du contrat d'une part calculée par le cœur.
    pub fn de(p: &kesh_core::accounting::vat_mode_transition::PartAReprendre) -> Self {
        Self {
            side: p.cote.as_str().to_string(),
            vat_code_id: p.code_id,
            vat_account_id: p.compte_tva,
            base: p.base,
            tax: p.impot,
        }
    }
}

/// Story 87-6a1 (AC-10) — une pièce signalée `redeferral_required` : la forme
/// d'une entrée d'`ignored[]` (`kind`, `id`, `label`, `reason`, `toReverse`),
/// écrite dans `details.ignored[]` de l'audit à la confirmation et relue telle
/// quelle par la vue d'une transition passée (`posted.redeferrals[]`) : les
/// montants restent ceux du jour de la confirmation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PieceSignalee {
    pub kind: String,
    pub id: i64,
    pub label: String,
    pub reason: String,
    pub to_reverse: Vec<PartSignalee>,
}

/// Les pièces signalées de `details.ignored[]` (motif `redeferral_required`) ;
/// une entrée illisible est sautée.
fn signalees_des_details(details: &serde_json::Value) -> Vec<PieceSignalee> {
    details
        .get("ignored")
        .and_then(serde_json::Value::as_array)
        .map(|v| {
            v.iter()
                .filter(|e| {
                    e.get("reason").and_then(serde_json::Value::as_str) == Some(MOTIF_A_RE_DIFFERER)
                })
                .filter_map(|e| serde_json::from_value(e.clone()).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Les écritures de `details.entries[]`.
fn ecritures_des_details(details: &serde_json::Value) -> Vec<EcritureDeTransition> {
    details
        .get("entries")
        .and_then(serde_json::Value::as_array)
        .map(|v| {
            v.iter()
                .filter_map(|e| {
                    let id = e.get("journalEntryId")?.as_i64()?;
                    let kind = e.get("pieceKind")?.as_str()?;
                    let piece_id = e.get("pieceId")?.as_i64()?;
                    Some(EcritureDeTransition {
                        journal_entry_id: id,
                        piece: piece_du_genre(kind, piece_id)?,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Les entrées `vat_transition.posted` de la société (d'une année, ou toutes),
/// par identifiant croissant. Quelques lignes par société (une par année
/// confirmée) : relues en entier, filtrées ici (C-3a-4).
async fn transitions_lues(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: Option<i32>,
) -> Result<Vec<TransitionLue>, DbError> {
    let mut sql = String::from(
        "SELECT entity_id, created_at, actor_label, details_json FROM audit_log \
         WHERE company_id = ? AND action = ? AND entity_type = ?",
    );
    if year.is_some() {
        sql.push_str(" AND entity_id = ?");
    }
    sql.push_str(" ORDER BY id");
    let mut q = sqlx::query_as::<_, (i64, NaiveDateTime, String, Option<serde_json::Value>)>(&sql)
        .bind(company_id)
        .bind(ACTION_TRANSITION)
        .bind(ENTITE_TRANSITION);
    if let Some(y) = year {
        q = q.bind(i64::from(y));
    }
    let lues = q.fetch_all(&mut *conn).await.map_err(map_db_error)?;
    Ok(lues
        .into_iter()
        .map(|(year, created_at, actor_label, details)| TransitionLue {
            year,
            created_at,
            actor_label,
            ecritures: details
                .as_ref()
                .map(ecritures_des_details)
                .unwrap_or_default(),
            signalees: details
                .as_ref()
                .map(signalees_des_details)
                .unwrap_or_default(),
        })
        .collect())
}

/// `(id, reverses_entry_id, entry_number)` des écritures existantes parmi `ids`,
/// et les contre-passations de celles-ci — bornées par la société.
async fn ecritures_et_contre_passations(
    conn: &mut MySqlConnection,
    company_id: i64,
    ids: &BTreeSet<i64>,
) -> Result<Vec<(i64, Option<i64>, i64)>, DbError> {
    let mut sortie = Vec::new();
    let ids: Vec<i64> = ids.iter().copied().collect();
    for lot in ids.chunks(LOT) {
        let places = vec!["?"; lot.len()].join(", ");
        let sql = format!(
            "SELECT id, reverses_entry_id, entry_number FROM journal_entries \
             WHERE company_id = ? AND (id IN ({places}) OR reverses_entry_id IN ({places})) \
             ORDER BY id"
        );
        let mut q = sqlx::query_as::<_, (i64, Option<i64>, i64)>(&sql).bind(company_id);
        for id in lot {
            q = q.bind(*id);
        }
        for id in lot {
            q = q.bind(*id);
        }
        sortie.extend(q.fetch_all(&mut *conn).await.map_err(map_db_error)?);
    }
    sortie.sort_unstable();
    sortie.dedup();
    Ok(sortie)
}

/// Toutes les écritures nommées par les entrées `vat_transition.posted` de la
/// société, avec leur pièce (la concordance des différés, AC-13).
pub async fn ecritures_de_transition(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<Vec<(i64, PieceRef)>, DbError> {
    Ok(transitions_lues(conn, company_id, None)
        .await?
        .into_iter()
        .flat_map(|t| t.ecritures)
        .map(|e| (e.journal_entry_id, e.piece))
        .collect())
}

/// Story 87-3a (revue P4, M-1, D-18) — l'année de la transition si `entry_id` est
/// une écriture de transition (nommée par une entrée `vat_transition.posted`) ou
/// la contre-passation d'une telle écriture ; `None` sinon. Lu par la garde
/// d'écriture (`journal_entries::modification_guard`) : ces écritures ne se
/// modifient ni ne se suppriment ; et par le recodage de la TVA
/// (`line_attributes::apply_in_tx`, étape 5 bis, revue P5, M-1) : leurs attributs
/// de TVA ne se recodent pas. La branche « contre-passation » ne sert qu'au
/// recodage : pour la garde d'écriture, `IS_A_REVERSAL` répond avant (revue P5,
/// L-2).
pub async fn annee_de_l_ecriture_de_transition_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    entry_id: i64,
) -> Result<Option<i64>, DbError> {
    let transitions = transitions_lues(conn, company_id, None).await?;
    if transitions.is_empty() {
        return Ok(None);
    }
    let annee_de = |id: i64| {
        transitions
            .iter()
            .find(|t| t.ecritures.iter().any(|e| e.journal_entry_id == id))
            .map(|t| t.year)
    };
    if let Some(y) = annee_de(entry_id) {
        return Ok(Some(y));
    }
    let origine: Option<Option<i64>> = sqlx::query_scalar(
        "SELECT reverses_entry_id FROM journal_entries WHERE id = ? AND company_id = ?",
    )
    .bind(entry_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    Ok(origine.flatten().and_then(annee_de))
}

/// Story 87-3a (AC-5, C-3a-4) — les écritures de transition de la pièce : celles
/// que nomment les entrées `vat_transition.posted` de la société (toutes années),
/// **plus leurs contre-passations** ; une écriture supprimée disparaît d'elle-même.
/// Le point d'entrée de 87-2a ([`vat_transfert::sources_de_transition`]) y
/// délègue.
pub async fn sources_de_transition(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<Vec<i64>, DbError> {
    Ok(sources_detaillees(conn, company_id, piece)
        .await?
        .into_iter()
        .map(|(id, _)| id)
        .collect())
}

/// [`sources_de_transition`] avec, pour chacune, l'écriture qu'elle contre-passe.
async fn sources_detaillees(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<Vec<(i64, Option<i64>)>, DbError> {
    let nommees: BTreeSet<i64> = transitions_lues(conn, company_id, None)
        .await?
        .iter()
        .flat_map(|t| &t.ecritures)
        .filter(|e| e.piece == piece)
        .map(|e| e.journal_entry_id)
        .collect();
    if nommees.is_empty() {
        return Ok(Vec::new());
    }
    Ok(ecritures_et_contre_passations(conn, company_id, &nommees)
        .await?
        .into_iter()
        // Une écriture nommée qui contre-passerait elle-même une autre (forme
        // inattendue) reste une source ; une contre-passation d'une nommée aussi.
        .filter(|(id, rev, _)| nommees.contains(id) || rev.is_some_and(|r| nommees.contains(&r)))
        .map(|(id, rev, _)| (id, rev))
        .collect())
}

/// Les sources **vivantes** : ni contre-passation, ni contre-passées par une
/// autre source.
fn vivantes(sources: &[(i64, Option<i64>)]) -> Vec<i64> {
    let contre_passees: BTreeSet<i64> = sources.iter().filter_map(|(_, r)| *r).collect();
    sources
        .iter()
        .filter(|(id, rev)| rev.is_none() && !contre_passees.contains(id))
        .map(|(id, _)| *id)
        .collect()
}

/// Une écriture d'une transition passée, pour la vue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcriturePassee {
    pub journal_entry_id: i64,
    pub entry_number: i64,
    pub piece: PieceRef,
}

/// Une transition **active** d'une année (AC-5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionPassee {
    pub posted_at: NaiveDateTime,
    pub posted_by: String,
    pub entries: Vec<EcriturePassee>,
    /// Story 87-6a1 (AC-10) — les pièces signalées à la confirmation, relues de
    /// l'audit (non recalculées).
    pub redeferrals: Vec<PieceSignalee>,
}

/// La transition **active** de l'année `n` (AC-5, C-3a-5) : la dernière entrée
/// `vat_transition.posted` de l'année, active si au moins une de ses écritures
/// existe encore et n'est pas contre-passée. `entries` : ses écritures vivantes.
pub async fn transition_active_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    n: i32,
) -> Result<Option<TransitionPassee>, DbError> {
    let Some(derniere) = transitions_lues(conn, company_id, Some(n)).await?.pop() else {
        return Ok(None);
    };
    debug_assert_eq!(derniere.year, i64::from(n));
    let ids: BTreeSet<i64> = derniere
        .ecritures
        .iter()
        .map(|e| e.journal_entry_id)
        .collect();
    if ids.is_empty() {
        return Ok(None);
    }
    let lues = ecritures_et_contre_passations(conn, company_id, &ids).await?;
    let contre_passees: BTreeSet<i64> = lues.iter().filter_map(|(_, r, _)| *r).collect();
    let numeros: BTreeMap<i64, i64> = lues
        .iter()
        .filter(|(id, _, _)| ids.contains(id))
        .map(|(id, _, n)| (*id, *n))
        .collect();
    let entries: Vec<EcriturePassee> = derniere
        .ecritures
        .iter()
        .filter(|e| !contre_passees.contains(&e.journal_entry_id))
        .filter_map(|e| {
            numeros.get(&e.journal_entry_id).map(|n| EcriturePassee {
                journal_entry_id: e.journal_entry_id,
                entry_number: *n,
                piece: e.piece,
            })
        })
        .collect();
    if entries.is_empty() {
        return Ok(None);
    }
    Ok(Some(TransitionPassee {
        posted_at: derniere.created_at,
        posted_by: derniere.actor_label,
        entries,
        redeferrals: derniere.signalees,
    }))
}

// ---------------------------------------------------------------------------
// AC-10 et AC-11 — les gestes sur une pièce transitionnée
// ---------------------------------------------------------------------------

/// Story 87-3a (AC-10) — la TVA d'une pièce transitionnée reçu → convenu, pour
/// son solde : les lignes de rôle **exactement** `tax` (`== VatLineRole::Tax`,
/// jamais `is_tax()`, qui rendrait aussi la ligne `tax_deferred` du même code)
/// de **l'écriture de transition vivante** de la pièce, `(code, compte, rôle
/// lu)`.
/// `None` : aucune écriture vivante, ou plus d'une (sélection vide ou ambiguë) —
/// l'appelant rend `SALE_VAT_NOT_FOUND`.
pub async fn tva_de_la_transition_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<Option<Vec<(i64, i64, VatLineRole)>>, DbError> {
    let sources = sources_detaillees(conn, company_id, piece).await?;
    let [vivante] = vivantes(&sources)[..] else {
        return Ok(None);
    };
    let lignes: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT jel.vat_code_id, jel.account_id, jel.vat_role FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id AND je.company_id = ? \
         WHERE jel.entry_id = ? AND jel.vat_role = ? AND jel.vat_code_id IS NOT NULL \
         ORDER BY jel.line_order",
    )
    .bind(company_id)
    .bind(vivante)
    .bind(VatLineRole::Tax.as_str())
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    lignes
        .into_iter()
        .map(|(code, compte, role)| {
            role.parse::<VatLineRole>()
                .map(|r| (code, compte, r))
                .map_err(|e| DbError::Invariant(format!("écriture de transition : {e}")))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

/// Story 87-3a (AC-11 ; revue P6, M-1) — les écritures de transition **vivantes**
/// de la pièce dès qu'il y en a une, quelle que soit leur somme : deux transitions
/// vivantes qui s'annulent (convenu → reçu → convenu) ne rendent pas la TVA à son
/// compte d'origine **période par période** — un geste daté de l'année du milieu
/// la corrigerait dans la mauvaise période. Sans écriture vivante, les sources
/// nommées si leur contribution au reste différé est encore non nulle (transition
/// retouchée ; une lecture incohérente compte comme non nulle : la lecture annonce
/// le blocage, elle ne refuse pas) ; `None` sinon (aucune transition, ou
/// transition contre-passée).
pub async fn transition_de_la_piece_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<Option<Vec<i64>>, DbError> {
    let sources = sources_detaillees(conn, company_id, piece).await?;
    if sources.is_empty() {
        return Ok(None);
    }
    let ids = vivantes(&sources);
    if !ids.is_empty() {
        return Ok(Some(ids));
    }
    let contribue =
        match vat_transfert::restes_des_sources_de_transition(conn, company_id, piece).await {
            Ok(r) => r.a_un_reste(),
            Err(DbError::VatDeferredBalanceInconsistent { .. }) => true,
            Err(e) => return Err(e),
        };
    Ok(contribue.then(|| sources.iter().map(|(id, _)| *id).collect()))
}

/// Le refus AC-11 d'un `geste` sur `piece` : `409 VAT_TRANSITION_POSTED_FOR_PIECE`
/// quand [`transition_de_la_piece_in`] rend des écritures.
pub async fn refuser_si_transition_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    geste: GesteSurPiece,
) -> Result<(), DbError> {
    match transition_de_la_piece_in(conn, company_id, piece).await? {
        Some(journal_entry_ids) => Err(DbError::VatTransitionPostedForPiece {
            geste,
            piece,
            journal_entry_ids,
        }),
        None => Ok(()),
    }
}

/// Story 87-3a (revue P6, M-2, D-19) — la date de la **dernière contre-passation**
/// d'une écriture de transition de la pièce, avec ces contre-passations ; `None`
/// si aucune écriture de transition de la pièce n'a été contre-passée.
pub async fn contre_passation_de_la_piece_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<Option<(NaiveDate, Vec<i64>)>, DbError> {
    let ids: Vec<i64> = sources_detaillees(conn, company_id, piece)
        .await?
        .into_iter()
        .filter(|(_, rev)| rev.is_some())
        .map(|(id, _)| id)
        .collect();
    if ids.is_empty() {
        return Ok(None);
    }
    let places = vec!["?"; ids.len()].join(", ");
    let sql = format!(
        "SELECT MAX(entry_date) FROM journal_entries WHERE company_id = ? AND id IN ({places})"
    );
    let mut q = sqlx::query_scalar::<_, Option<NaiveDate>>(&sql).bind(company_id);
    for id in &ids {
        q = q.bind(*id);
    }
    let date = q.fetch_one(&mut *conn).await.map_err(map_db_error)?;
    Ok(date.map(|d| (d, ids)))
}

/// `true` si l'écriture d'origine de la pièce (vente d'une facture, achat d'une
/// facture fournisseur) porte au moins une ligne de rôle différé : la pièce a été
/// écrite en contre-prestations reçues.
pub async fn origine_differee_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<bool, DbError> {
    let (sql, id) = match piece {
        PieceRef::Invoice(id) => (
            "SELECT COUNT(*) FROM invoices p JOIN journal_entry_lines l \
             ON l.entry_id = p.journal_entry_id \
             WHERE p.id = ? AND p.company_id = ? AND l.vat_role IN ('base_deferred', 'tax_deferred')",
            id,
        ),
        PieceRef::SupplierInvoice(id) => (
            "SELECT COUNT(*) FROM supplier_invoices p JOIN journal_entry_lines l \
             ON l.entry_id = p.purchase_journal_entry_id \
             WHERE p.id = ? AND p.company_id = ? AND l.vat_role IN ('base_deferred', 'tax_deferred')",
            id,
        ),
    };
    let n: i64 = sqlx::query_scalar(sql)
        .bind(id)
        .bind(company_id)
        .fetch_one(&mut *conn)
        .await
        .map_err(map_db_error)?;
    Ok(n > 0)
}

/// D-19 — [`contre_passation_de_la_piece_in`] pour une pièce **écrite en
/// convenu** seulement (remédiation P7) : une pièce écrite en reçu (écriture
/// d'origine à rôles différés) ne voit ses gestes toucher que des lignes
/// différées, que le formulaire ne compte pas, et au besoin une TVA d'importation,
/// jamais différée, que la transition n'a pas touchée (revue P7, L-2) : quelle que
/// soit leur date, ils ne déplacent aucune TVA de période. Une écriture d'origine
/// postérieure aux écritures de transition (pièce revalidée) n'est pas en cause
/// non plus (revue P7, L-1). Lu par le refus et par l'annonce (`cancelBlockedBy`
/// d'une facture fournisseur).
pub async fn contre_passation_qui_deplace_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<Option<(NaiveDate, Vec<i64>)>, DbError> {
    if origine_differee_in(conn, company_id, piece).await? {
        return Ok(None);
    }
    let Some((date, ids)) = contre_passation_de_la_piece_in(conn, company_id, piece).await? else {
        return Ok(None);
    };
    // Revue P7 (L-1) — une écriture d'origine **postérieure** aux écritures de
    // transition (pièce dévalidée puis revalidée, ou repassée en brouillon puis
    // revalidée, après la contre-passation) : la transition portait sur
    // l'écriture d'avant ; le geste sur la nouvelle ne déplace rien.
    let origine = ecriture_d_origine_in(conn, company_id, piece).await?;
    let derniere_source = sources_detaillees(conn, company_id, piece)
        .await?
        .iter()
        .map(|(id, _)| *id)
        .max();
    if origine.zip(derniere_source).is_some_and(|(o, s)| o > s) {
        return Ok(None);
    }
    Ok(Some((date, ids)))
}

/// L'écriture d'origine actuelle de la pièce (vente d'une facture, achat d'une
/// facture fournisseur), ou `None` (brouillon).
async fn ecriture_d_origine_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<Option<i64>, DbError> {
    let (sql, id) = match piece {
        PieceRef::Invoice(id) => (
            "SELECT journal_entry_id FROM invoices WHERE id = ? AND company_id = ?",
            id,
        ),
        PieceRef::SupplierInvoice(id) => (
            "SELECT purchase_journal_entry_id FROM supplier_invoices WHERE id = ? AND company_id = ?",
            id,
        ),
    };
    let e: Option<Option<i64>> = sqlx::query_scalar(sql)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)?;
    Ok(e.flatten())
}

/// Le refus D-19 (revue P6, M-2) : un geste dont l'effet est daté de `date`
/// (l'avoir : sa date ; la dévalidation : `None`, elle supprime la vente à sa
/// date, toujours antérieure à la transition) avant la dernière contre-passation
/// d'une écriture de transition de la pièce — `409
/// VAT_TRANSITION_REVERSED_FOR_PIECE`. La transition (au 1.1.N) et sa
/// contre-passation (au jour) sont dans deux périodes : le geste daté d'avant
/// corrigerait la TVA dans une autre période que celle où la contre-passation l'a
/// rendue.
pub async fn refuser_si_contre_passee_apres_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    geste: GesteSurPiece,
    date: Option<NaiveDate>,
) -> Result<(), DbError> {
    match contre_passation_qui_deplace_in(conn, company_id, piece).await? {
        Some((reversed_on, journal_entry_ids)) if date.is_none_or(|d| d < reversed_on) => {
            Err(DbError::VatTransitionReversedForPiece {
                geste,
                piece,
                reversed_on,
                journal_entry_ids,
            })
        }
        _ => Ok(()),
    }
}

// ---------------------------------------------------------------------------
// AC-5 — les pièces ouvertes
// ---------------------------------------------------------------------------

/// Une ligne codée d'une écriture d'origine : `(écriture, compte, code, rôle,
/// débit, crédit, rôle du compte, base déclarée)`.
type LigneLue = (
    i64,
    i64,
    Option<i64>,
    String,
    Decimal,
    Decimal,
    Option<String>,
    Option<Decimal>,
);

/// Une facture client lue : `(id, numéro, écriture, TTC, reste dû)`.
type FactureLue = (i64, Option<String>, Option<i64>, Decimal, Decimal);
/// Une facture fournisseur lue : `(id, numéro interne, numéro, écriture, TTC)`.
type FournisseurLu = (i64, Option<String>, Option<String>, Option<i64>, Decimal);

/// Le montant d'une ligne, positif dans le sens du côté.
fn dans_le_sens(cote: Cote, debit: Decimal, credit: Decimal) -> Decimal {
    match cote {
        Cote::Vente => credit - debit,
        Cote::Achat => debit - credit,
    }
}

/// Story 87-6a1 (AC-10) — une ligne **différée** de l'écriture d'origine
/// (`base_deferred`, `tax_deferred`), ou `None` pour un autre rôle : le côté d'une
/// ligne `tax_deferred` est celui du rôle de son compte (comme
/// `vat_transfert::cote_de_la_ligne` : `VatPayableDeferred` → vente ; facture
/// client toujours vente ; sinon achat), celui d'une `base_deferred` le côté
/// naturel de la pièce.
fn ligne_differee(
    genre: GenrePiece,
    code_id: i64,
    compte_id: i64,
    role: &str,
    debit: Decimal,
    credit: Decimal,
    role_compte: Option<&str>,
) -> Option<LigneDeLaPiece> {
    let (role, cote) = if role == VatLineRole::BaseDeferred.as_str() {
        (VatLineRole::BaseDeferred, genre.cote())
    } else if role == VatLineRole::TaxDeferred.as_str() {
        let cote = match genre {
            GenrePiece::Facture => Cote::Vente,
            GenrePiece::FactureFournisseur
                if role_compte == Some(AccountRole::VatPayableDeferred.as_str()) =>
            {
                Cote::Vente
            }
            GenrePiece::FactureFournisseur => Cote::Achat,
        };
        (VatLineRole::TaxDeferred, cote)
    } else {
        return None;
    };
    Some(LigneDeLaPiece {
        code_id,
        compte_id,
        role,
        cote,
        montant: dans_le_sens(cote, debit, credit),
    })
}

/// Story 87-6a1 (AC-10) — `Some` si la somme signée des écritures de transition
/// de la pièce (vivantes et contre-passations comprises : deux qui s'annulent ne
/// sortent rien) **sort** du différé de la TVA ou de la base (contribution
/// négative au reste, un reçu → convenu non contre-passé) ; avec les lignes
/// différées d'origine `lignes` et, par (côté, code), le compte ordinaire des
/// lignes `tax` des transitions vivantes, et ce que les transitions ont sorti
/// (revue P1, M-3). Une contribution illisible rend son refus
/// (`VAT_DEFERRED_BALANCE_INCONSISTENT`) : l'appelant ignore la pièce
/// `inconsistent_remaining` (revue P1, L-3 : plus d'`already_deferred` muet).
async fn sortie_du_differe_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    lignes: Vec<LigneDeLaPiece>,
) -> Result<Option<SortieDuDiffere>, DbError> {
    let contribution =
        vat_transfert::restes_des_sources_de_transition(conn, company_id, piece).await?;
    let sorti = |x: Decimal| (-x).max(Decimal::ZERO);
    let mut sorties: BTreeMap<(Cote, i64), (Decimal, Decimal)> = BTreeMap::new();
    for (cote, c) in &contribution.cotes {
        for i in &c.imposes {
            let e = sorties.entry((*cote, i.code_id)).or_default();
            e.0 += sorti(i.base);
            e.1 += sorti(i.impot);
        }
        for s in &c.sans_impot {
            sorties.entry((*cote, s.code_id)).or_default().0 += sorti(s.base);
        }
    }
    sorties.retain(|_, (b, i)| !b.is_zero() || !i.is_zero());
    if sorties.is_empty() {
        return Ok(None);
    }
    let ids = vivantes(&sources_detaillees(conn, company_id, piece).await?);
    let mut comptes_tva: BTreeMap<(Cote, i64), i64> = BTreeMap::new();
    if !ids.is_empty() {
        let places = vec!["?"; ids.len()].join(", ");
        let sql = format!(
            "SELECT jel.vat_code_id, jel.account_id, a.role FROM journal_entry_lines jel \
             JOIN journal_entries je ON je.id = jel.entry_id AND je.company_id = ? \
             JOIN accounts a ON a.id = jel.account_id \
             WHERE jel.entry_id IN ({places}) AND jel.vat_role = ? \
               AND jel.vat_code_id IS NOT NULL \
             ORDER BY jel.entry_id, jel.line_order"
        );
        let mut q = sqlx::query_as::<_, (i64, i64, Option<String>)>(&sql).bind(company_id);
        for id in &ids {
            q = q.bind(*id);
        }
        let lues = q
            .bind(VatLineRole::Tax.as_str())
            .fetch_all(&mut *conn)
            .await
            .map_err(map_db_error)?;
        for (code, compte, role) in lues {
            let cote = match piece {
                PieceRef::Invoice(_) => Cote::Vente,
                PieceRef::SupplierInvoice(_)
                    if role.as_deref() == Some(AccountRole::VatPayable.as_str()) =>
                {
                    Cote::Vente
                }
                PieceRef::SupplierInvoice(_) => Cote::Achat,
            };
            // Le premier compte lu, dans l'ordre des écritures (C-6a1-4).
            comptes_tva.entry((cote, code)).or_insert(compte);
        }
    }
    Ok(Some(SortieDuDiffere {
        lignes,
        comptes_tva,
        sorties,
    }))
}

/// Le verrou des pièces de la confirmation (AC-7 étape 3, C-3a-13) : les
/// factures client `validated` puis les factures fournisseur `open` datées au
/// plus du 31.12.`n_moins_1`, `FOR UPDATE`, par identifiant croissant — une
/// requête **verrouillante seule**, à prendre avant toute lecture non
/// verrouillante de la transaction (leçon de la 25-3-b : la première lecture
/// non verrouillante fige l'instantané). Un règlement concurrent, qui verrouille
/// sa facture, attend ou a commité avant.
pub async fn verrouiller_les_pieces_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    n_moins_1: i32,
) -> Result<(), DbError> {
    let fin = NaiveDate::from_ymd_opt(n_moins_1, 12, 31)
        .ok_or_else(|| DbError::Invariant(format!("année {n_moins_1} hors calendrier")))?;
    let _: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM invoices WHERE company_id = ? AND status = 'validated' AND date <= ? \
         ORDER BY id FOR UPDATE",
    )
    .bind(company_id)
    .bind(fin)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let _: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM supplier_invoices WHERE company_id = ? AND status = 'open' \
         AND invoice_date <= ? ORDER BY id FOR UPDATE",
    )
    .bind(company_id)
    .bind(fin)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    Ok(())
}

/// Les pièces ouvertes au 31.12.`n_moins_1` (AC-5) : factures client
/// `validated` datées au plus de cette date, à reste dû **actuel** positif ;
/// factures fournisseur `open` datées au plus de cette date. `verrouiller` (la
/// confirmation, AC-7 étape 3) prend d'abord [`verrouiller_les_pieces_in`] : à
/// n'appeler ainsi qu'avant toute lecture non verrouillante de la transaction
/// (la confirmation le prend elle-même en tête). Les lignes de l'écriture d'origine
/// se lisent en lot ; le reste différé (87-2a) n'est lu que pour une pièce
/// retenue.
pub async fn pieces_ouvertes_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    n_moins_1: i32,
    verrouiller: bool,
) -> Result<Vec<PieceOuverte>, DbError> {
    let fin = NaiveDate::from_ymd_opt(n_moins_1, 12, 31)
        .ok_or_else(|| DbError::Invariant(format!("année {n_moins_1} hors calendrier")))?;
    if verrouiller {
        verrouiller_les_pieces_in(conn, company_id, n_moins_1).await?;
    }
    let factures: Vec<FactureLue> = sqlx::query_as(&format!(
        "SELECT i.id, i.invoice_number, i.journal_entry_id, {ttc}, {du} FROM invoices i \
             WHERE i.company_id = ? AND i.status = 'validated' AND i.date <= ? \
             ORDER BY i.id",
        ttc = super::invoices::INVOICE_TTC_SUBQUERY_SQL,
        du = super::invoice_settlements::amount_due_scalar_sql(),
    ))
    .bind(company_id)
    .bind(fin)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let fournisseurs: Vec<FournisseurLu> = sqlx::query_as(
        "SELECT id, internal_number, supplier_invoice_number, purchase_journal_entry_id, \
                total_amount FROM supplier_invoices \
         WHERE company_id = ? AND status = 'open' AND invoice_date <= ? ORDER BY id",
    )
    .bind(company_id)
    .bind(fin)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;

    // Les candidates, dans l'ordre d'écriture : (pièce, libellé, écriture, dû, TTC).
    let mut candidates: Vec<(PieceRef, String, i64, Decimal, Decimal)> = Vec::new();
    for (id, numero, entry, ttc, du) in factures {
        if du <= Decimal::ZERO {
            continue;
        }
        let entry = entry.ok_or_else(|| {
            DbError::Invariant(format!("facture validée {id} sans écriture de vente"))
        })?;
        candidates.push((
            PieceRef::Invoice(id),
            numero.unwrap_or_else(|| format!("#{id}")),
            entry,
            du,
            ttc,
        ));
    }
    for (id, interne, externe, entry, ttc) in fournisseurs {
        let entry = entry.ok_or_else(|| {
            DbError::Invariant(format!("facture fournisseur {id} sans écriture d'achat"))
        })?;
        let label = kesh_core::invoice_format::supplier_invoice_short_label(
            interne.as_deref(),
            externe.as_deref(),
        )
        .unwrap_or_else(|| format!("#{id}"));
        candidates.push((PieceRef::SupplierInvoice(id), label, entry, ttc, ttc));
    }

    // Les lignes codées des écritures d'origine, en lot.
    let entrees: Vec<i64> = candidates.iter().map(|c| c.2).collect();
    let mut lignes: BTreeMap<i64, Vec<LigneLue>> = BTreeMap::new();
    for lot in entrees.chunks(LOT) {
        let places = vec!["?"; lot.len()].join(", ");
        let sql = format!(
            "SELECT jel.entry_id, jel.account_id, jel.vat_code_id, jel.vat_role, jel.debit, \
                    jel.credit, a.role, jel.vat_base_amount FROM journal_entry_lines jel \
             JOIN journal_entries je ON je.id = jel.entry_id AND je.company_id = ? \
             JOIN accounts a ON a.id = jel.account_id \
             WHERE jel.entry_id IN ({places}) AND jel.vat_role IS NOT NULL \
             ORDER BY jel.entry_id, jel.line_order"
        );
        let mut q = sqlx::query_as::<_, LigneLue>(&sql).bind(company_id);
        for e in lot {
            q = q.bind(*e);
        }
        for l in q.fetch_all(&mut *conn).await.map_err(map_db_error)? {
            lignes.entry(l.0).or_default().push(l);
        }
    }

    // Revue P2 (L-5) — les pièces qu'une transition a nommées, lues une fois : les
    // autres n'ont aucune contribution de transition à lire.
    let transitionnees: BTreeSet<PieceRef> = transitions_lues(conn, company_id, None)
        .await?
        .iter()
        .flat_map(|t| &t.ecritures)
        .map(|e| e.piece)
        .collect();

    let mut sortie = Vec::with_capacity(candidates.len());
    for (piece, label, entry, du, ttc) in candidates {
        let pt = piece_transition(piece);
        let naturel = pt.genre.cote();
        let lues = lignes.remove(&entry).unwrap_or_default();
        let codee = !lues.is_empty();
        let mut ventes = Vec::new();
        // Story 87-6a1 (AC-10) — les lignes différées de l'écriture d'origine.
        let mut differees = Vec::new();
        for (_, compte, code, role, debit, credit, role_compte, base_declaree) in &lues {
            let Some(code) = code else { continue };
            let role = if role == VatLineRole::Tax.as_str() {
                VatLineRole::Tax
            } else if role == VatLineRole::Base.as_str() {
                VatLineRole::Base
            } else {
                if let Some(l) = ligne_differee(
                    pt.genre,
                    *code,
                    *compte,
                    role,
                    *debit,
                    *credit,
                    role_compte.as_deref(),
                ) {
                    differees.push(l);
                }
                continue;
            };
            // Revue P7 (M-1) — la TVA d'importation (ligne de TVA à base déclarée)
            // n'est jamais différée (C-0-23) : la transition ne la retire pas,
            // même sous le code d'une ligne ordinaire de la même pièce.
            if kesh_core::accounting::vat_received::est_tva_d_importation(role, *base_declaree) {
                continue;
            }
            let cote = match (role, pt.genre) {
                (VatLineRole::Tax, GenrePiece::FactureFournisseur)
                    if role_compte.as_deref() == Some(AccountRole::VatPayable.as_str()) =>
                {
                    Cote::Vente
                }
                _ => naturel,
            };
            ventes.push(LigneDeLaPiece {
                code_id: *code,
                compte_id: *compte,
                role,
                cote,
                montant: dans_le_sens(cote, *debit, *credit),
            });
        }
        let (restes, mut restes_incoherents) =
            match vat_transfert::restes_de_la_piece_in_tx(conn, company_id, piece).await {
                Ok(r) => (r.cotes, false),
                Err(DbError::VatDeferredBalanceInconsistent { .. }) => (BTreeMap::new(), true),
                Err(e) => return Err(e),
            };
        // Story 87-6a1 (AC-10) — lue pour toute pièce écrite en reçu qu'une
        // transition a nommée (revue P1, M-3 : à reste nul ou non, le cœur signale
        // l'écart entre le différé et le reste dû ; revue P2, L-5). Une
        // contribution de transition illisible ignore la pièce
        // `inconsistent_remaining` (revue P1, L-3).
        let sortie_du_differe = if transitionnees.contains(&piece)
            && !restes_incoherents
            && !differees.is_empty()
            && !restes.is_empty()
        {
            match sortie_du_differe_in(conn, company_id, piece, differees).await {
                Ok(s) => s,
                Err(DbError::VatDeferredBalanceInconsistent { reason, .. }) => {
                    tracing::warn!(
                        ?piece,
                        reason,
                        "transition : contribution des écritures de transition illisible"
                    );
                    restes_incoherents = true;
                    None
                }
                Err(e) => return Err(e),
            }
        } else {
            None
        };
        sortie.push(PieceOuverte {
            piece: pt,
            label,
            du,
            ttc,
            codee,
            ventes,
            restes,
            restes_incoherents,
            sortie_du_differe,
        });
    }
    Ok(sortie)
}

// ---------------------------------------------------------------------------
// AC-6, AC-7 — les comptes cibles
// ---------------------------------------------------------------------------

/// Le compte désigné d'un rôle de TVA, **sans verrou** (aperçu) : actif,
/// imputable, de la société, ou `None`.
async fn compte_designe_conseil(
    conn: &mut MySqlConnection,
    company_id: i64,
    role: DesignatedRole,
) -> Result<Option<i64>, DbError> {
    let colonne = match role {
        DesignatedRole::VatPayable => "default_vat_payable_account_id",
        DesignatedRole::VatRecoverable => "default_vat_recoverable_account_id",
        DesignatedRole::Receivable | DesignatedRole::Payable => {
            return Err(DbError::Invariant(format!(
                "transition : {role:?} n'est pas un rôle de compte de TVA"
            )));
        }
    };
    // Un littéral par rôle : la colonne vient du `match`, jamais de l'appelant.
    let sql = format!(
        "SELECT a.id FROM company_invoice_settings s \
         JOIN accounts a ON a.id = s.{colonne} AND a.company_id = s.company_id \
         WHERE s.company_id = ? AND a.active = TRUE AND a.postable = TRUE"
    );
    sqlx::query_scalar(&sql)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)
}

/// Les empêchements de compte de l'aperçu (AC-6), dans l'ordre fixe.
pub const BLOCKER_TVA_DUE: &str = "vat_payable_account_missing";
/// L'impôt préalable désigné manque.
pub const BLOCKER_IMPOT_PREALABLE: &str = "vat_recoverable_account_missing";
/// Aucun compte différé du rôle.
pub const BLOCKER_DIFFERE_MANQUANT: &str = "deferred_account_missing";
/// Plusieurs comptes différés du rôle.
pub const BLOCKER_DIFFERE_AMBIGU: &str = "deferred_account_ambiguous";

/// Les comptes cibles de l'**aperçu** (AC-6, C-3a-16), lus sans verrou, et les
/// empêchements des comptes **exigés** non résolus — un compte non exigé n'est
/// pas lu. Un compte de TVA désigné d'un type contraire n'est vu qu'à la
/// confirmation (`DESIGNATED_ACCOUNT_WRONG_TYPE`).
pub async fn comptes_cibles_conseil(
    conn: &mut MySqlConnection,
    company_id: i64,
    requis: ComptesRequis,
) -> Result<(ComptesCibles, Vec<&'static str>), DbError> {
    let mut c = ComptesCibles::default();
    let mut blockers = Vec::new();
    if requis.tva_due {
        c.tva_due = compte_designe_conseil(conn, company_id, DesignatedRole::VatPayable).await?;
        if c.tva_due.is_none() {
            blockers.push(BLOCKER_TVA_DUE);
        }
    }
    if requis.impot_prealable {
        c.impot_prealable =
            compte_designe_conseil(conn, company_id, DesignatedRole::VatRecoverable).await?;
        if c.impot_prealable.is_none() {
            blockers.push(BLOCKER_IMPOT_PREALABLE);
        }
    }
    let mut differe_refuse: BTreeSet<&'static str> = BTreeSet::new();
    for (exige, role, cible) in [
        (
            requis.differe_vente,
            AccountRole::VatPayableDeferred,
            &mut c.differe_vente,
        ),
        (
            requis.differe_achat,
            AccountRole::VatRecoverableDeferred,
            &mut c.differe_achat,
        ),
    ] {
        if !exige {
            continue;
        }
        let candidats =
            super::vat_received::deferred_account_candidates(conn, company_id, role).await?;
        match choisir_compte_differe(role, &candidats) {
            Ok(id) => *cible = Some(id),
            Err(kesh_core::accounting::vat_received::RefusCompteDiffere::Manquant { .. }) => {
                differe_refuse.insert(BLOCKER_DIFFERE_MANQUANT);
            }
            Err(kesh_core::accounting::vat_received::RefusCompteDiffere::Ambigu { .. }) => {
                differe_refuse.insert(BLOCKER_DIFFERE_AMBIGU);
            }
        }
    }
    // Ordre fixe : manquant avant ambigu.
    blockers.extend(
        [BLOCKER_DIFFERE_MANQUANT, BLOCKER_DIFFERE_AMBIGU]
            .into_iter()
            .filter(|b| differe_refuse.contains(b)),
    );
    Ok((c, blockers))
}

/// Les comptes cibles de la **confirmation** (AC-7 étape 4-bis), lus sous
/// verrou partagé ; un compte exigé non résolu rend le refus de sa résolution —
/// compte différé : `VAT_DEFERRED_ACCOUNT_MISSING` / `…_AMBIGUOUS` (87-1a) ;
/// compte de TVA désigné : `CONFIGURATION_REQUIRED` ou
/// `DESIGNATED_ACCOUNT_WRONG_TYPE` (87-2a). Un compte non exigé n'est pas lu.
pub async fn comptes_cibles_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    requis: ComptesRequis,
) -> Result<ComptesCibles, DbError> {
    let mut c = ComptesCibles::default();
    if requis.tva_due {
        c.tva_due =
            Some(vat_account_for_transfer(tx, company_id, DesignatedRole::VatPayable).await?);
    }
    if requis.impot_prealable {
        c.impot_prealable =
            Some(vat_account_for_transfer(tx, company_id, DesignatedRole::VatRecoverable).await?);
    }
    for (exige, role, cible) in [
        (
            requis.differe_vente,
            AccountRole::VatPayableDeferred,
            &mut c.differe_vente,
        ),
        (
            requis.differe_achat,
            AccountRole::VatRecoverableDeferred,
            &mut c.differe_achat,
        ),
    ] {
        if !exige {
            continue;
        }
        let candidats =
            super::vat_received::deferred_account_candidates_in_tx(tx, company_id, role).await?;
        *cible = Some(
            choisir_compte_differe(role, &candidats).map_err(|r| match r {
                kesh_core::accounting::vat_received::RefusCompteDiffere::Manquant { role } => {
                    DbError::VatDeferredAccountMissing { role }
                }
                kesh_core::accounting::vat_received::RefusCompteDiffere::Ambigu {
                    role,
                    comptes,
                } => DbError::VatDeferredAccountAmbiguous {
                    role,
                    account_ids: comptes,
                },
            })?,
        );
    }
    Ok(c)
}

// ---------------------------------------------------------------------------
// Les lignes et l'écriture
// ---------------------------------------------------------------------------

/// **L'inverse** d'un transfert (C-3a-2) : débit et crédit échangés, comptes,
/// rôles, codes, groupes et bases déclarées inchangés. Un seul site.
pub fn inverser_lignes(lignes: &mut [NewJournalEntryLine]) {
    for l in lignes {
        std::mem::swap(&mut l.debit, &mut l.credit);
    }
}

/// Les lignes de la correction d'une pièce (AC-2, AC-7 étape 5) : un appel de
/// [`lignes_de_transfert`] **par lot** (C-3a-20), les groupes à la suite ;
/// convenu → reçu, la TVA retirée du compte de la ligne d'origine et les lignes
/// inversées ; reçu → convenu, le compte de TVA désigné du côté. Un compte cible
/// non résolu s'écrit [`COMPTE_NON_RESOLU`] (aperçu seulement : la confirmation
/// refuse avant, AC-7 étape 4-bis).
pub fn lignes_de_la_correction(
    sens: SensTransition,
    correction: &CorrectionDePiece,
    comptes: &ComptesCibles,
) -> Result<Vec<NewJournalEntryLine>, DbError> {
    let mut lignes = Vec::new();
    let mut groupe: i16 = 1;
    for lot in &correction.lots {
        let compte_tva = if lot.parts_imposees.is_empty() {
            None
        } else {
            Some(match sens {
                SensTransition::ConvenuVersRecu => lot.compte_tva_origine.ok_or_else(|| {
                    DbError::Invariant("transition : lot sans compte d'origine".into())
                })?,
                SensTransition::RecuVersConvenu => match lot.cote {
                    Cote::Vente => comptes.tva_due,
                    Cote::Achat => comptes.impot_prealable,
                }
                .unwrap_or(COMPTE_NON_RESOLU),
            })
        };
        let (mut l, suivant) = lignes_de_transfert(&lot.transfert(), lot.cote, compte_tva, groupe)?;
        if sens == SensTransition::ConvenuVersRecu {
            inverser_lignes(&mut l);
        }
        lignes.extend(l);
        groupe = suivant;
    }
    Ok(lignes)
}

/// Une écriture de transition écrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcritureEcrite {
    pub journal_entry_id: i64,
    pub entry_number: i64,
    pub piece: PieceRef,
}

/// Écrit la transition confirmée (AC-7 étapes 5 et 6), dans la transaction de
/// l'appelant : **une écriture par pièce** (C-3a-4), datée de `date` (le 1.1.N),
/// journal OD, exercice `fiscal_year_id`, par `journal_entries::create_in_tx`
/// (tous les gels, contrôles de l'Epic 81), libellé `libelle(pièce)` ; puis
/// l'entrée d'audit `vat_transition.posted` (`entity_id = N`, acteur clé
/// comprise), `details` complétés des `entries[]`. La `version` de chaque pièce
/// écrite est incrémentée (revue P1, M-1 : les chemins gardés par la version la
/// voient changer). Le premier refus annule tout (C-3a-8 : l'appelant abandonne
/// la transaction).
#[allow(clippy::too_many_arguments)]
pub async fn ecrire_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    fiscal_year_id: i64,
    n: i32,
    date: NaiveDate,
    sens: SensTransition,
    corrections: &[CorrectionDePiece],
    comptes: &ComptesCibles,
    acteur: Acteur,
    libelle: &(dyn Fn(&str) -> String + Sync),
    mut details: serde_json::Value,
) -> Result<Vec<EcritureEcrite>, DbError> {
    let mut ecrites = Vec::with_capacity(corrections.len());
    for c in corrections {
        let lignes = lignes_de_la_correction(sens, c, comptes)?;
        if lignes.iter().any(|l| l.account_id == COMPTE_NON_RESOLU) {
            return Err(DbError::Invariant(
                "transition : compte cible non résolu à l'écriture".into(),
            ));
        }
        let e = super::journal_entries::create_in_tx(
            tx,
            fiscal_year_id,
            acteur,
            NewJournalEntry {
                company_id,
                entry_date: date,
                journal: Journal::OD,
                description: libelle(&c.label),
                project_id: None,
                lines: lignes,
            },
            true,
        )
        .await?;
        ecrites.push(EcritureEcrite {
            journal_entry_id: e.entry.id,
            entry_number: e.entry.entry_number,
            piece: piece_ref(c.piece),
        });
        // Revue P1 (M-1) — la version de la pièce change : les chemins de
        // règlement qui lisent la pièce sur l'instantané et ne se gardent que par
        // `UPDATE … AND version = <lue>` (règlement groupé et rapprochement d'une
        // facture client, paiement groupé fournisseur) refusent alors un
        // règlement calculé sans la transition, au lieu de l'écrire.
        let sql = match c.piece.genre {
            GenrePiece::Facture => {
                "UPDATE invoices SET version = version + 1, updated_at = NOW(3) \
                 WHERE id = ? AND company_id = ?"
            }
            GenrePiece::FactureFournisseur => {
                "UPDATE supplier_invoices SET version = version + 1, updated_at = NOW(3) \
                 WHERE id = ? AND company_id = ?"
            }
        };
        let touchees = sqlx::query(sql)
            .bind(c.piece.id)
            .bind(company_id)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?
            .rows_affected();
        if touchees != 1 {
            return Err(DbError::Invariant(format!(
                "transition : pièce {:?} introuvable à l'écriture",
                c.piece
            )));
        }
    }
    // Revue P6 (L-4) — les `entries` sont ce que relit `sources_de_transition` :
    // des `details` qui ne seraient pas un objet les perdraient sans bruit.
    let Some(o) = details.as_object_mut() else {
        return Err(DbError::Invariant(
            "transition : details d'audit non objet".into(),
        ));
    };
    {
        o.insert(
            "entries".into(),
            serde_json::Value::Array(
                ecrites
                    .iter()
                    .map(|e| {
                        let pt = piece_transition(e.piece);
                        serde_json::json!({
                            "journalEntryId": e.journal_entry_id,
                            "pieceKind": pt.genre.as_str(),
                            "pieceId": pt.id,
                        })
                    })
                    .collect(),
            ),
        );
    }
    super::audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            // Revue P6 (L-4) : littéraux voulus — la garde `audit_label_registry`
            // lit le code d'action au site d'écriture ; égaux à
            // `ACTION_TRANSITION` et `ENTITE_TRANSITION`, que relit
            // `transitions_lues`.
            "vat_transition.posted",
            "vat_year",
            i64::from(n),
            Some(details),
        ),
    )
    .await?;
    Ok(ecrites)
}

/// Les numéros des comptes `ids` de la société (aperçu).
pub async fn numeros_des_comptes(
    conn: &mut MySqlConnection,
    company_id: i64,
    ids: &BTreeSet<i64>,
) -> Result<BTreeMap<i64, String>, DbError> {
    let mut sortie = BTreeMap::new();
    let ids: Vec<i64> = ids.iter().copied().collect();
    for lot in ids.chunks(LOT) {
        let places = vec!["?"; lot.len()].join(", ");
        let sql =
            format!("SELECT id, number FROM accounts WHERE company_id = ? AND id IN ({places})");
        let mut q = sqlx::query_as::<_, (i64, String)>(&sql).bind(company_id);
        for id in lot {
            q = q.bind(*id);
        }
        sortie.extend(q.fetch_all(&mut *conn).await.map_err(map_db_error)?);
    }
    Ok(sortie)
}

/// Un exercice **ouvert** couvre-t-il `date` ? (aperçu, sans verrou : le blocker
/// `fiscal_year_unavailable`).
pub async fn exercice_ouvert_conseil(
    conn: &mut MySqlConnection,
    company_id: i64,
    date: NaiveDate,
) -> Result<bool, DbError> {
    let id: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM fiscal_years WHERE company_id = ? AND start_date <= ? \
         AND end_date >= ? AND status = 'Open' LIMIT 1",
    )
    .bind(company_id)
    .bind(date)
    .bind(date)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    Ok(id.is_some())
}

/// La période qui contient `date` est-elle déposée et non rouverte ? (blocker
/// `period_filed` : la version courante de la période 1 de l'année `n` est
/// `filed`).
pub async fn periode_deposee_conseil(
    conn: &mut MySqlConnection,
    company_id: i64,
    n: i32,
) -> Result<bool, DbError> {
    // La version courante de la période (`filed` ou `reopened`, au plus une,
    // `vat_returns::find_current_for_period`) ; lue ici sans l'exécuteur générique.
    let statut: Option<String> = sqlx::query_scalar(
        "SELECT status FROM vat_returns WHERE company_id = ? AND year = ? AND period = 1 \
         AND status IN (?, ?)",
    )
    .bind(company_id)
    .bind(n)
    .bind(kesh_core::accounting::vat_returns::VatReturnStatus::Filed.as_str())
    .bind(kesh_core::accounting::vat_returns::VatReturnStatus::Reopened.as_str())
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    Ok(statut.as_deref()
        == Some(kesh_core::accounting::vat_returns::VatReturnStatus::Filed.as_str()))
}

// ---------------------------------------------------------------------------
// Story 87-3a (AC-13) — le bloc des comptes différés
// ---------------------------------------------------------------------------

/// Un lot de lecture `IN (…)`.
const LOT_DIFFERES: usize = 500;

/// Story 87-3b (revue P1, M-1) — le numéro de chaque pièce (facture client :
/// `invoice_number` ; facture fournisseur : le libellé court, numéro interne à
/// défaut celui du fournisseur), lu en lots, borné par la société. Une pièce
/// sans numéro (ou d'une autre société) est absente de la table rendue.
pub async fn libelles_des_pieces_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    pieces: &[PieceTransition],
) -> Result<HashMap<PieceTransition, String>, DbError> {
    let mut sortie = HashMap::new();
    for (genre, sql) in [
        (
            GenrePiece::Facture,
            "SELECT id, invoice_number, invoice_number FROM invoices \
             WHERE company_id = ? AND id IN ({places})",
        ),
        (
            GenrePiece::FactureFournisseur,
            "SELECT id, internal_number, supplier_invoice_number FROM supplier_invoices \
             WHERE company_id = ? AND id IN ({places})",
        ),
    ] {
        let ids: Vec<i64> = pieces
            .iter()
            .filter(|p| p.genre == genre)
            .map(|p| p.id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        for lot in ids.chunks(LOT_DIFFERES) {
            let sql = sql.replace("{places}", &vec!["?"; lot.len()].join(", "));
            let mut q =
                sqlx::query_as::<_, (i64, Option<String>, Option<String>)>(&sql).bind(company_id);
            for id in lot {
                q = q.bind(*id);
            }
            for (id, a, b) in q.fetch_all(&mut *conn).await.map_err(map_db_error)? {
                let libelle = kesh_core::invoice_format::supplier_invoice_short_label(
                    a.as_deref(),
                    b.as_deref(),
                );
                if let Some(l) = libelle {
                    sortie.insert(PieceTransition { genre, id }, l);
                }
            }
        }
    }
    Ok(sortie)
}

/// Story 87-3b (revue P1, M-1) — le numéro de chaque écriture et le nom de son
/// exercice (le numéro repart à 1 à chaque exercice), lus en lots, bornés par la
/// société.
pub async fn numeros_des_ecritures_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    ids: &[i64],
) -> Result<HashMap<i64, (i64, String)>, DbError> {
    let ids: Vec<i64> = ids
        .iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut sortie = HashMap::new();
    for lot in ids.chunks(LOT_DIFFERES) {
        let sql = format!(
            "SELECT je.id, je.entry_number, fy.name FROM journal_entries je \
             JOIN fiscal_years fy ON fy.id = je.fiscal_year_id AND fy.company_id = je.company_id \
             WHERE je.company_id = ? AND je.id IN ({})",
            vec!["?"; lot.len()].join(", ")
        );
        let mut q = sqlx::query_as::<_, (i64, i64, String)>(&sql).bind(company_id);
        for id in lot {
            q = q.bind(*id);
        }
        for (id, numero, exercice) in q.fetch_all(&mut *conn).await.map_err(map_db_error)? {
            sortie.insert(id, (numero, exercice));
        }
    }
    Ok(sortie)
}

/// Story 87-3b (revue P1, M-1) — pose sur les écarts du bloc `deferredAccounts`
/// le numéro des pièces et celui des écritures (avec leur exercice), en deux
/// lectures par lots : le calcul (pur) ne les connaît pas.
pub async fn nommer_les_ecarts_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    bloc: &mut kesh_core::accounting::vat_concordance::ConcordanceDifferes,
) -> Result<(), DbError> {
    let pieces: Vec<PieceTransition> = bloc
        .discrepancies
        .iter()
        .flat_map(|d| d.pieces.iter().flatten())
        .filter_map(|p| genre_de(p.kind).map(|genre| PieceTransition { genre, id: p.id }))
        .collect();
    let ecritures: Vec<i64> = bloc
        .discrepancies
        .iter()
        .filter_map(|d| d.entry_id)
        .collect();
    if pieces.is_empty() && ecritures.is_empty() {
        return Ok(());
    }
    let libelles = libelles_des_pieces_in(conn, company_id, &pieces).await?;
    let numeros = numeros_des_ecritures_in(conn, company_id, &ecritures).await?;
    for d in &mut bloc.discrepancies {
        if let Some((numero, exercice)) = d.entry_id.and_then(|e| numeros.get(&e)) {
            d.entry_number = Some(*numero);
            d.fiscal_year_name = Some(exercice.clone());
        }
        for p in d.pieces.iter_mut().flatten() {
            p.label = genre_de(p.kind)
                .and_then(|genre| libelles.get(&PieceTransition { genre, id: p.id }))
                .cloned();
        }
    }
    Ok(())
}

/// Le genre d'une pièce depuis sa valeur de contrat (`invoice`, `supplierInvoice`).
fn genre_de(kind: &str) -> Option<GenrePiece> {
    [GenrePiece::Facture, GenrePiece::FactureFournisseur]
        .into_iter()
        .find(|g| g.as_str() == kind)
}

/// Les couples `(a, b)` d'une requête `SELECT a, b … WHERE … IN ({places})`,
/// `ids` découpés en lots ; `sql` porte `{places}` (une ou plusieurs fois) et
/// commence par `company_id = ?`.
async fn paires_en_lots(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    sql: &str,
    occurrences: usize,
    ids: &[i64],
) -> Result<Vec<(i64, Option<i64>)>, DbError> {
    let mut sortie = Vec::new();
    for lot in ids.chunks(LOT_DIFFERES) {
        let places = vec!["?"; lot.len()].join(", ");
        let sql = sql.replace("{places}", &places);
        let mut q = sqlx::query_as::<_, (i64, Option<i64>)>(&sql).bind(company_id);
        for _ in 0..occurrences {
            for id in lot {
                q = q.bind(*id);
            }
        }
        sortie.extend(q.fetch_all(&mut *conn).await.map_err(map_db_error)?);
    }
    Ok(sortie)
}

/// Story 87-6a1 (revue P1, M-3) — la TVA qu'une annulation de règlement remet au
/// différé après une transition reçu → convenu : son montant et la période où le
/// décompte ne la compte plus (celle de la transition, la période 1 de `year` :
/// l'écriture de transition est datée du 1.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiffereRemis {
    pub tax: Decimal,
    pub year: i32,
    pub period: u32,
    /// Story 87-6c (C-6c-2) — le côté de cette TVA : une facture fournisseur à
    /// impôt sur les acquisitions en remet deux, l'impôt dû (vente) et l'impôt
    /// préalable (achat).
    pub side: Cote,
}

/// Les côtés qu'une facture client peut porter au différé.
pub const COTES_CLIENT: &[Cote] = &[Cote::Vente];

/// Les côtés qu'une facture fournisseur peut porter au différé : l'impôt sur les
/// acquisitions (vente), puis l'impôt préalable (achat).
pub const COTES_FOURNISSEUR: &[Cote] = &[Cote::Vente, Cote::Achat];

/// Le code de l'avertissement d'une opération qui porte de la TVA au différé
/// après une transition reçu → convenu (Story 87-6a1, revues P1 M-3 et P2 M-1).
pub const WARNING_DEFERRED_RESTORED_AFTER_TRANSITION: &str =
    "VAT_DEFERRED_RESTORED_AFTER_TRANSITION";

impl DiffereRemis {
    /// L'entrée de `warnings` : `{ code, details { tax, year, period, side } }`,
    /// `side` = `sale` | `purchase` (Story 87-6c).
    pub fn avertissement(&self) -> serde_json::Value {
        serde_json::json!({
            "code": WARNING_DEFERRED_RESTORED_AFTER_TRANSITION,
            "details": {
                "tax": self.tax.to_string(), "year": self.year, "period": self.period,
                "side": self.side.as_str()
            },
        })
    }
}

/// Story 87-6c — la TVA que `reversal_entry_id`, contre-passation du règlement
/// `settlement_entry_id`, remet au différé après une transition :
/// [`signaler_differe_remis_in`] à la date de l'écriture de règlement, **lue en
/// base** (l'écriture d'un groupe n'a pas d'autre date que la sienne ; l'annulation
/// d'un règlement client, qui tient déjà `settled_on`, appelle l'autre). Sans
/// échec, comme elle : une date illisible laisse une trace et n'avertit de rien.
pub async fn signaler_differe_remis_par_annulation_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    cotes: &[Cote],
    settlement_entry_id: i64,
    reversal_entry_id: i64,
) -> Vec<DiffereRemis> {
    let date: Result<NaiveDate, sqlx::Error> = sqlx::query_scalar(
        "SELECT entry_date FROM journal_entries WHERE id = ? AND company_id = ?",
    )
    .bind(settlement_entry_id)
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await;
    match date {
        Ok(date) => {
            signaler_differe_remis_in(conn, company_id, cotes, reversal_entry_id, date).await
        }
        Err(erreur) => {
            tracing::warn!(
                company_id,
                settlement_entry_id,
                %erreur,
                "TVA portée au différé après une transition : date du règlement illisible, aucun avertissement"
            );
            Vec::new()
        }
    }
}

/// [`differe_remis_apres_transition_in`] **sans échec** (revue P2, L-5) : c'est un
/// signalement, une lecture qui échoue ne refuse ni l'annulation d'un règlement ni
/// la validation d'une pièce ; elle laisse une trace et ne rend aucun
/// avertissement. Les lectures ne posent aucun verrou : elles ne peuvent pas être
/// la victime d'un interblocage qui aurait annulé la transaction, et une connexion
/// perdue fait échouer le `COMMIT` de l'appelant.
pub async fn signaler_differe_remis_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    cotes: &[Cote],
    entry_id: i64,
    date: NaiveDate,
) -> Vec<DiffereRemis> {
    match differe_remis_apres_transition_in(conn, company_id, cotes, entry_id, date).await {
        Ok(remis) => remis,
        Err(erreur) => {
            tracing::warn!(
                company_id,
                entry_id,
                %erreur,
                "TVA portée au différé après une transition : lecture impossible, aucun avertissement"
            );
            Vec::new()
        }
    }
}

/// Story 87-6a1 (revue P1, M-3) — après l'annulation d'un règlement daté
/// `settled_on`, dont `reversal_entry_id` est la contre-passation (ou, revue P2,
/// M-1, après la validation d'une pièce datée `settled_on`, dont c'est l'écriture
/// d'origine : la pièce que la transition a ignorée, dévalidée puis revalidée, ou
/// une pièce saisie après elle) : une entrée par côté de `cotes` (dans leur ordre,
/// Story 87-6c) dont celle-ci porte de la TVA au compte différé, **si** une
/// transition reçu → convenu **active** d'une année postérieure au règlement
/// existe — la première d'entre elles. Le règlement d'avant la transition annulé
/// après elle (la pièce transitionnée au reste d'alors, ou soldée et non
/// transitionnée) remet au différé une TVA que le décompte de l'année au convenu ne
/// compte pas.
///
/// `tax` est la TVA que **cette** annulation remet (les lignes `tax_deferred` de sa
/// contre-passation), non le reste différé de la pièce, qu'une annulation
/// antérieure a pu déjà regarnir (revue P2 de 87-6a2, L-3). Lecture seule.
async fn differe_remis_apres_transition_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    cotes: &[Cote],
    reversal_entry_id: i64,
    settled_on: NaiveDate,
) -> Result<Vec<DiffereRemis>, DbError> {
    use chrono::Datelike;
    use kesh_core::accounting::vat_mode_transition::sens_de_la_transition;

    let annees: BTreeSet<i32> = transitions_lues(conn, company_id, None)
        .await?
        .iter()
        .filter_map(|t| i32::try_from(t.year).ok())
        .filter(|y| *y > settled_on.year())
        .collect();
    if annees.is_empty() {
        return Ok(Vec::new());
    }
    let lignes: Vec<(Option<String>, Decimal, Decimal)> = sqlx::query_as(
        "SELECT a.role, jel.debit, jel.credit FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         JOIN accounts a ON a.id = jel.account_id AND a.company_id = je.company_id \
         WHERE je.company_id = ? AND je.id = ? AND jel.vat_role = 'tax_deferred'",
    )
    .bind(company_id)
    .bind(reversal_entry_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let remises: Vec<(Cote, Decimal)> = cotes
        .iter()
        .map(|&cote| {
            let role = match cote {
                Cote::Vente => AccountRole::VatPayableDeferred,
                Cote::Achat => AccountRole::VatRecoverableDeferred,
            };
            let tax: Decimal = lignes
                .iter()
                .filter(|(r, _, _)| r.as_deref() == Some(role.as_str()))
                .map(|(_, debit, credit)| dans_le_sens(cote, *debit, *credit))
                .sum();
            (cote, tax)
        })
        .filter(|(_, tax)| *tax > Decimal::ZERO)
        .collect();
    if remises.is_empty() {
        return Ok(Vec::new());
    }
    let (_, reglees) = super::vat_settings::load_for_company_on(conn, company_id).await?;
    let reglage = |y: i32| {
        reglees
            .iter()
            .find(|a| i32::from(a.year) == y)
            .and_then(|a| a.reglage())
    };
    for year in annees {
        let sens = sens_de_la_transition(year, reglage(year - 1).as_ref(), reglage(year).as_ref());
        if sens == Ok(SensTransition::RecuVersConvenu)
            && transition_active_in(conn, company_id, year)
                .await?
                .is_some()
        {
            return Ok(remises
                .into_iter()
                .map(|(side, mut tax)| {
                    tax.rescale(2);
                    DiffereRemis {
                        tax,
                        year,
                        period: 1,
                        side,
                    }
                })
                .collect());
        }
    }
    Ok(Vec::new())
}

/// Story 87-6a1 (revue P1, M-3) — `true` si l'année de `as_of` est en
/// contre-prestations convenues, en méthode effective, et que sa transition reçu
/// → convenu est passée (active) ou n'est pas due (même mode que l'année
/// précédente, ou année précédente non réglée) : le différé n'y a plus d'objet
/// ([`kesh_core::accounting::vat_concordance::EntreeDifferes::differe_sans_objet`]).
/// `false` pour une année en reçu, non réglée, hors méthode effective, ou dont
/// la transition reste à passer (le signal de l'AC-10 de 87-3b le dit déjà).
async fn differe_sans_objet_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    as_of: NaiveDate,
) -> Result<bool, DbError> {
    use chrono::Datelike;
    use kesh_core::accounting::vat_codes::VatMethod;
    use kesh_core::accounting::vat_mode_transition::{
        NonApplicable, SensTransition, sens_de_la_transition,
    };
    use kesh_core::accounting::vat_settings::VatConsideration;

    let annee = as_of.year();
    let (_, annees) = super::vat_settings::load_for_company_on(conn, company_id).await?;
    let reglage = |y: i32| {
        annees
            .iter()
            .find(|a| i32::from(a.year) == y)
            .and_then(|a| a.reglage())
    };
    let Some(r) = reglage(annee) else {
        return Ok(false);
    };
    if r.consideration != VatConsideration::Agreed || r.method != VatMethod::Effective {
        return Ok(false);
    }
    Ok(
        match sens_de_la_transition(annee, reglage(annee - 1).as_ref(), Some(&r)) {
            Ok(SensTransition::RecuVersConvenu) => transition_active_in(conn, company_id, annee)
                .await?
                .is_some(),
            Ok(SensTransition::ConvenuVersRecu) | Err(NonApplicable::MethodeNonServie) => false,
            Err(NonApplicable::MemeMode | NonApplicable::AnneeNonReglee(_)) => true,
        },
    )
}

/// Story 87-3a (AC-13) — l'entrée du bloc `deferredAccounts` (ici et non dans
/// `vat_concordance.rs`, que la garde `aucune_jointure_a_un_document` tient sans
/// table de document : la propriété des écritures se lit sur les pièces) à `as_of`, lue
/// dans l'instantané de la concordance, bornée par `company_id` : les comptes
/// de rôle différé, leurs lignes datées au plus `as_of`, leurs écritures (date,
/// contre-passation), la **propriété** de chaque écriture (vente, avoir émis,
/// règlement, achat, paiement fournisseur et sa contre-passation, contre-passation
/// de l'achat d'une facture annulée, écritures de transition et leurs
/// contre-passations — `vat_mode_transitions`), les unités (pièces qui partagent
/// une écriture) et leur état à `as_of`.
pub async fn entree_des_differes(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    as_of: NaiveDate,
) -> Result<kesh_core::accounting::vat_concordance::EntreeDifferes, DbError> {
    use std::collections::{BTreeMap, BTreeSet};

    use kesh_core::accounting::vat_concordance::{
        CompteDiffere, EcritureLue, EntreeDifferes, LigneDiffereeLue, Unite,
    };
    use kesh_core::accounting::vat_transfert::Cote;

    let comptes_lus: Vec<(i64, String, String, String)> = sqlx::query_as(
        "SELECT id, number, name, role FROM accounts WHERE company_id = ? \
         AND role IN (?, ?) ORDER BY number, id",
    )
    .bind(company_id)
    .bind(AccountRole::VatPayableDeferred.as_str())
    .bind(AccountRole::VatRecoverableDeferred.as_str())
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let comptes: Vec<CompteDiffere> = comptes_lus
        .into_iter()
        .map(|(id, number, name, role)| CompteDiffere {
            id,
            number,
            name,
            cote: if role == AccountRole::VatPayableDeferred.as_str() {
                Cote::Vente
            } else {
                Cote::Achat
            },
        })
        .collect();
    let mut entree = EntreeDifferes {
        as_of,
        comptes,
        lignes: Vec::new(),
        ecritures: BTreeMap::new(),
        attribution: BTreeMap::new(),
        unites: Vec::new(),
        differe_sans_objet: false,
    };
    if entree.comptes.is_empty() {
        return Ok(entree);
    }
    entree.differe_sans_objet = differe_sans_objet_in(conn, company_id, as_of).await?;
    let cote: BTreeMap<i64, Cote> = entree.comptes.iter().map(|c| (c.id, c.cote)).collect();
    let ids_comptes: Vec<i64> = cote.keys().copied().collect();
    let places = vec!["?"; ids_comptes.len()].join(", ");
    let sql = format!(
        "SELECT jel.id, jel.entry_id, jel.account_id, jel.debit, jel.credit \
         FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id AND je.company_id = ? \
         WHERE jel.account_id IN ({places}) AND je.entry_date <= ? ORDER BY jel.id"
    );
    let mut q = sqlx::query_as::<_, (i64, i64, i64, Decimal, Decimal)>(&sql).bind(company_id);
    for id in &ids_comptes {
        q = q.bind(*id);
    }
    for (line_id, entry_id, account_id, debit, credit) in q
        .bind(as_of)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_db_error)?
    {
        let montant = match cote[&account_id] {
            Cote::Vente => credit - debit,
            Cote::Achat => debit - credit,
        };
        entree.lignes.push(LigneDiffereeLue {
            line_id,
            entry_id,
            account_id,
            montant,
        });
    }
    let ecritures: Vec<i64> = entree
        .lignes
        .iter()
        .map(|l| l.entry_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if ecritures.is_empty() {
        return Ok(entree);
    }
    // Les écritures et celles qui les contre-passent.
    let mut infos: BTreeMap<i64, (NaiveDate, Option<i64>)> = BTreeMap::new();
    for lot in ecritures.chunks(LOT_DIFFERES) {
        let places = vec!["?"; lot.len()].join(", ");
        let sql = format!(
            "SELECT id, entry_date, reverses_entry_id FROM journal_entries \
             WHERE company_id = ? AND (id IN ({places}) OR reverses_entry_id IN ({places}))"
        );
        let mut q = sqlx::query_as::<_, (i64, NaiveDate, Option<i64>)>(&sql).bind(company_id);
        for id in lot {
            q = q.bind(*id);
        }
        for id in lot {
            q = q.bind(*id);
        }
        for (id, date, rev) in q.fetch_all(&mut *conn).await.map_err(map_db_error)? {
            infos.insert(id, (date, rev));
        }
    }
    for e in &ecritures {
        let Some((date, reverses)) = infos.get(e).copied() else {
            continue;
        };
        let reversed_on = infos
            .values()
            .filter(|(_, r)| *r == Some(*e))
            .map(|(d, _)| *d)
            .min();
        entree.ecritures.insert(
            *e,
            EcritureLue {
                date,
                reverses,
                reversed_on,
            },
        );
    }

    // La propriété des écritures : (écriture, pièce).
    let mut proprietes: Vec<(i64, PieceRef)> = Vec::new();
    let paires = |v: Vec<(i64, Option<i64>)>, f: fn(i64) -> PieceRef| {
        v.into_iter()
            .filter_map(move |(piece, entry)| entry.map(|e| (e, f(piece))))
    };
    proprietes.extend(paires(
        paires_en_lots(
            conn,
            company_id,
            "SELECT id, journal_entry_id FROM invoices WHERE company_id = ? \
             AND journal_entry_id IN ({places})",
            1,
            &ecritures,
        )
        .await?,
        PieceRef::Invoice,
    ));
    proprietes.extend(paires(
        paires_en_lots(
            conn,
            company_id,
            "SELECT invoice_id, journal_entry_id FROM credit_notes WHERE company_id = ? \
             AND status = 'issued' AND journal_entry_id IN ({places})",
            1,
            &ecritures,
        )
        .await?,
        PieceRef::Invoice,
    ));
    proprietes.extend(paires(
        paires_en_lots(
            conn,
            company_id,
            "SELECT invoice_id, journal_entry_id FROM invoice_settlements WHERE company_id = ? \
             AND journal_entry_id IN ({places})",
            1,
            &ecritures,
        )
        .await?,
        PieceRef::Invoice,
    ));
    proprietes.extend(paires(
        paires_en_lots(
            conn,
            company_id,
            "SELECT id, purchase_journal_entry_id FROM supplier_invoices WHERE company_id = ? \
             AND purchase_journal_entry_id IN ({places})",
            1,
            &ecritures,
        )
        .await?,
        PieceRef::SupplierInvoice,
    ));
    proprietes.extend(paires(
        paires_en_lots(
            conn,
            company_id,
            "SELECT id, settlement_journal_entry_id FROM supplier_invoices WHERE company_id = ? \
             AND settlement_journal_entry_id IN ({places})",
            1,
            &ecritures,
        )
        .await?,
        PieceRef::SupplierInvoice,
    ));
    // La contre-passation de l'achat d'une facture annulée appartient à la
    // facture (elle et l'achat s'annulent dans l'unité).
    let originaux: Vec<i64> = entree
        .ecritures
        .values()
        .filter_map(|e| e.reverses)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if !originaux.is_empty() {
        let achats: BTreeMap<i64, i64> = paires_en_lots(
            conn,
            company_id,
            "SELECT id, purchase_journal_entry_id FROM supplier_invoices WHERE company_id = ? \
             AND status = 'cancelled' AND purchase_journal_entry_id IN ({places})",
            1,
            &originaux,
        )
        .await?
        .into_iter()
        .filter_map(|(id, e)| e.map(|e| (e, id)))
        .collect();
        for (id, e) in &entree.ecritures {
            if let Some(piece) = e.reverses.and_then(|o| achats.get(&o)) {
                proprietes.push((*id, PieceRef::SupplierInvoice(*piece)));
            }
        }
    }
    // Les écritures de transition et leurs contre-passations.
    for (entry, piece) in ecritures_de_transition(conn, company_id).await? {
        if entree.ecritures.contains_key(&entry) {
            proprietes.push((entry, piece));
        }
        for (id, e) in &entree.ecritures {
            if e.reverses == Some(entry) {
                proprietes.push((*id, piece));
            }
        }
    }

    // Les unités : composantes connexes des pièces reliées par une écriture.
    let mut pieces: Vec<PieceRef> = proprietes.iter().map(|(_, p)| *p).collect();
    pieces.sort_by_key(|p| match p {
        PieceRef::Invoice(id) => (0, *id),
        PieceRef::SupplierInvoice(id) => (1, *id),
    });
    pieces.dedup();
    let indice: HashMap<PieceRef, usize> =
        pieces.iter().enumerate().map(|(i, p)| (*p, i)).collect();
    let mut parent: Vec<usize> = (0..pieces.len()).collect();
    fn racine(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let mut par_ecriture: BTreeMap<i64, usize> = BTreeMap::new();
    for (e, p) in &proprietes {
        let i = indice[p];
        match par_ecriture.get(e) {
            Some(j) => {
                let (a, b) = (racine(&mut parent, i), racine(&mut parent, *j));
                if a != b {
                    parent[a.max(b)] = a.min(b);
                }
            }
            None => {
                par_ecriture.insert(*e, i);
            }
        }
    }
    let mut unite_de_racine: BTreeMap<usize, usize> = BTreeMap::new();
    let mut membres: Vec<Vec<PieceRef>> = Vec::new();
    for (i, p) in pieces.iter().enumerate() {
        let r = racine(&mut parent, i);
        let u = *unite_de_racine.entry(r).or_insert_with(|| {
            membres.push(Vec::new());
            membres.len() - 1
        });
        membres[u].push(*p);
    }
    for (e, i) in &par_ecriture {
        let r = racine(&mut parent, *i);
        entree.attribution.insert(*e, unite_de_racine[&r]);
    }

    // L'état de chaque pièce à `as_of`.
    let factures: Vec<i64> = pieces
        .iter()
        .filter_map(|p| match p {
            PieceRef::Invoice(id) => Some(*id),
            PieceRef::SupplierInvoice(_) => None,
        })
        .collect();
    let fournisseurs: Vec<i64> = pieces
        .iter()
        .filter_map(|p| match p {
            PieceRef::SupplierInvoice(id) => Some(*id),
            PieceRef::Invoice(_) => None,
        })
        .collect();
    let mut ouverte: BTreeMap<PieceRef, bool> = BTreeMap::new();
    for lot in factures.chunks(LOT_DIFFERES) {
        let places = vec!["?"; lot.len()].join(", ");
        let sql = format!(
            "SELECT i.id, {ttc} - (SELECT COALESCE(SUM(s.amount), 0) FROM invoice_settlements s \
                 JOIN journal_entries je ON je.id = s.journal_entry_id \
                 WHERE s.invoice_id = i.id AND je.entry_date <= ?), \
               EXISTS (SELECT 1 FROM credit_notes cn \
                 JOIN journal_entries je ON je.id = cn.journal_entry_id \
                 WHERE cn.invoice_id = i.id AND cn.status = 'issued' AND je.entry_date <= ?) \
             FROM invoices i WHERE i.company_id = ? AND i.id IN ({places})",
            ttc = super::invoices::INVOICE_TTC_SUBQUERY_SQL,
        );
        let mut q = sqlx::query_as::<_, (i64, Decimal, bool)>(&sql)
            .bind(as_of)
            .bind(as_of)
            .bind(company_id);
        for id in lot {
            q = q.bind(*id);
        }
        for (id, du, creditee) in q.fetch_all(&mut *conn).await.map_err(map_db_error)? {
            ouverte.insert(PieceRef::Invoice(id), !creditee && du > Decimal::ZERO);
        }
    }
    for lot in fournisseurs.chunks(LOT_DIFFERES) {
        let places = vec!["?"; lot.len()].join(", ");
        let sql = format!(
            "SELECT si.id, \
               EXISTS (SELECT 1 FROM journal_entries je WHERE je.id = si.settlement_journal_entry_id \
                 AND je.entry_date <= ?), \
               EXISTS (SELECT 1 FROM journal_entries je WHERE si.status = 'cancelled' \
                 AND je.reverses_entry_id = si.purchase_journal_entry_id AND je.entry_date <= ?) \
             FROM supplier_invoices si WHERE si.company_id = ? AND si.id IN ({places})"
        );
        let mut q = sqlx::query_as::<_, (i64, bool, bool)>(&sql)
            .bind(as_of)
            .bind(as_of)
            .bind(company_id);
        for id in lot {
            q = q.bind(*id);
        }
        for (id, payee, annulee) in q.fetch_all(&mut *conn).await.map_err(map_db_error)? {
            ouverte.insert(PieceRef::SupplierInvoice(id), !payee && !annulee);
        }
    }
    entree.unites = membres
        .into_iter()
        .map(|m| Unite {
            ouverte: m.iter().any(|p| ouverte.get(p).copied().unwrap_or(false)),
            pieces: m.into_iter().map(piece_transition).collect(),
        })
        .collect();
    Ok(entree)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kesh_core::accounting::vat_lines::LineVat;
    use kesh_core::accounting::vat_mode_transition::LotDeParts;
    use kesh_core::accounting::vat_transfert::{PartImposee, PartSansImpot};
    use rust_decimal_macros::dec;

    fn correction(lots: Vec<LotDeParts>) -> CorrectionDePiece {
        CorrectionDePiece {
            piece: PieceTransition {
                genre: GenrePiece::Facture,
                id: 1,
            },
            label: "F".into(),
            du: dec!(100),
            lots,
        }
    }

    fn lot(compte: Option<i64>, code: i64) -> LotDeParts {
        LotDeParts {
            cote: Cote::Vente,
            compte_tva_origine: compte,
            parts_imposees: vec![PartImposee {
                code_id: code,
                compte_differe_id: 2201,
                impot: dec!(8.10),
                base: dec!(100),
            }],
            parts_sans_impot: vec![],
        }
    }

    /// Convenu → reçu : l'inverse d'un transfert — `D TVA due (tax)` / `C différé
    /// (tax_deferred)`, base déclarée sur les deux, même groupe (la forme du
    /// marqueur « groupe de transfert ») ; mutation M2.
    #[test]
    fn convenu_vers_recu_ecrit_l_inverse_d_un_transfert() {
        let l = lignes_de_la_correction(
            SensTransition::ConvenuVersRecu,
            &correction(vec![lot(Some(2200), 10)]),
            &ComptesCibles::default(),
        )
        .unwrap();
        assert_eq!(l.len(), 2);
        let differe = &l[0];
        assert_eq!(differe.account_id, 2201);
        assert_eq!(differe.credit, dec!(8.10));
        assert!(differe.debit.is_zero());
        let v = differe.vat.as_ref().unwrap();
        assert_eq!(v.role, VatLineRole::TaxDeferred);
        assert_eq!(v.base_amount, Some(dec!(100)));
        let tva = &l[1];
        assert_eq!(tva.account_id, 2200);
        assert_eq!(tva.debit, dec!(8.10));
        assert_eq!(tva.vat.as_ref().unwrap().role, VatLineRole::Tax);
        assert_eq!(tva.vat.as_ref().unwrap().group, v.group);
        assert!(kesh_core::accounting::vat_lines::est_groupe_de_transfert(
            l.iter().filter_map(|x| x.vat.as_ref())
        ));
    }

    /// Deux lots : deux comptes d'origine, groupes continus et uniques (C-3a-15,
    /// M11).
    #[test]
    fn deux_lots_groupes_continus() {
        let l = lignes_de_la_correction(
            SensTransition::ConvenuVersRecu,
            &correction(vec![lot(Some(2200), 10), lot(Some(2205), 11)]),
            &ComptesCibles::default(),
        )
        .unwrap();
        let groupes: Vec<i16> = l.iter().map(|x| x.vat.as_ref().unwrap().group).collect();
        assert_eq!(groupes, vec![1, 1, 2, 2]);
        assert_eq!(l[1].account_id, 2200);
        assert_eq!(l[3].account_id, 2205);
    }

    /// Reçu → convenu : un transfert, sur le compte désigné ; non résolu →
    /// `COMPTE_NON_RESOLU` (aperçu).
    #[test]
    fn recu_vers_convenu_sur_le_compte_designe() {
        let l = lignes_de_la_correction(
            SensTransition::RecuVersConvenu,
            &correction(vec![lot(None, 10)]),
            &ComptesCibles {
                tva_due: Some(2200),
                ..ComptesCibles::default()
            },
        )
        .unwrap();
        assert_eq!(l[0].account_id, 2201);
        assert_eq!(l[0].debit, dec!(8.10));
        assert_eq!(l[1].account_id, 2200);
        assert_eq!(l[1].credit, dec!(8.10));
        let l = lignes_de_la_correction(
            SensTransition::RecuVersConvenu,
            &correction(vec![lot(None, 10)]),
            &ComptesCibles::default(),
        )
        .unwrap();
        assert_eq!(l[1].account_id, COMPTE_NON_RESOLU);
    }

    /// Une pièce aux seuls codes sans impôt : aucune lecture de compte de TVA,
    /// lignes `base` / `base_deferred` seules (M12).
    #[test]
    fn seuls_codes_sans_impot() {
        let l = lignes_de_la_correction(
            SensTransition::ConvenuVersRecu,
            &correction(vec![LotDeParts {
                cote: Cote::Vente,
                compte_tva_origine: None,
                parts_imposees: vec![],
                parts_sans_impot: vec![PartSansImpot {
                    code_id: 12,
                    compte_id: 3300,
                    base: dec!(50),
                }],
            }]),
            &ComptesCibles::default(),
        )
        .unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].vat.as_ref().unwrap().role, VatLineRole::BaseDeferred);
        assert_eq!(l[0].credit, dec!(50));
        assert_eq!(l[1].vat.as_ref().unwrap().role, VatLineRole::Base);
        assert_eq!(l[1].debit, dec!(50));
    }

    #[test]
    fn vivantes_sans_contre_passees() {
        assert_eq!(vivantes(&[(1, None), (2, Some(1)), (3, None)]), vec![3]);
        assert!(vivantes(&[(1, None), (2, Some(1))]).is_empty());
    }

    #[test]
    fn details_relus() {
        let d = serde_json::json!({ "entries": [
            { "journalEntryId": 7, "pieceKind": "invoice", "pieceId": 3 },
            { "journalEntryId": 8, "pieceKind": "supplierInvoice", "pieceId": 4 },
            { "journalEntryId": 9, "pieceKind": "x", "pieceId": 4 },
        ]});
        assert_eq!(
            ecritures_des_details(&d),
            vec![
                EcritureDeTransition {
                    journal_entry_id: 7,
                    piece: PieceRef::Invoice(3)
                },
                EcritureDeTransition {
                    journal_entry_id: 8,
                    piece: PieceRef::SupplierInvoice(4)
                },
            ]
        );
    }

    #[test]
    fn lignes_vat_presentes() {
        // Garde de forme : toute ligne d'une correction porte ses attributs TVA.
        let l = lignes_de_la_correction(
            SensTransition::RecuVersConvenu,
            &correction(vec![lot(None, 10)]),
            &ComptesCibles::default(),
        )
        .unwrap();
        assert!(l.iter().all(|x| x.vat.is_some()));
        let _: Option<LineVat> = l[0].vat.clone();
    }
}
