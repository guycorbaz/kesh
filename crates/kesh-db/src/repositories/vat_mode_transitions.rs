//! Story 87-3a — la **transition convenu ↔ reçu** (art. 106 OTVA), côté dépôt
//! (pendant `kesh-db` du module pur `kesh_core::accounting::vat_mode_transition`).
//!
//! - les **pièces ouvertes** ([`pieces_ouvertes_in`]) : factures de `N − 1` ou
//!   d'avant qui ont un reste dû à la fin de la première période de `N`, leurs
//!   lignes codées d'origine, leur reste différé (87-2a, lu par
//!   [`super::vat_transfert::restes_de_la_piece_in_tx`]) et leur état après chaque
//!   règlement, solde ou avoir postérieur ;
//! - les **comptes cibles** (TVA due, impôt préalable désignés ; comptes différés,
//!   C-0-3) résolus pour l'aperçu ([`comptes_cibles_conseil`], sans verrou) ou pour
//!   l'écriture ([`comptes_cibles_in_tx`], refus des codes existants) ;
//! - les **lignes** d'une correction ([`lignes_de_la_correction`]) : celles de
//!   [`super::vat_transfert::lignes_de_transfert`], **inversées** pour convenu →
//!   reçu ([`inverser_lignes`], un seul site) ;
//! - l'**écriture** ([`ecrire_in_tx`]) : une écriture par pièce et une par
//!   règlement régularisé, puis l'audit `vat_transition.posted` qui les retrouve
//!   (C-3a-4, sans colonne neuve) et porte le **lien** d'une régularisation à
//!   l'écriture du règlement (`regularizes`) ;
//! - l'**annulation** d'un règlement régularisé
//!   ([`contre_passer_les_regularisations_in_tx`]) : sa seule régularisation est
//!   contre-passée avec lui ;
//! - la **relecture par l'audit** : [`sources_de_transition`] (le point d'entrée
//!   de 87-2a, rempli ici), [`transition_active_in`], la lecture d'une facture
//!   sous transition vivante pour son solde et son avoir (Story 87-7b2,
//!   [`facture_sous_transition_in`]) et le refus des gestes qui contre-passent
//!   l'origine (AC-11, [`refuser_si_transition_in`]).
//!
//! Toutes les lectures sont bornées par `company_id`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_form;
use kesh_core::accounting::vat_lines::{CodeRefusTva, VatLineRole};
use kesh_core::accounting::vat_mode_transition::{
    COMPTE_NON_RESOLU, ComptesCibles, ComptesRequis, CorrectionDePiece, EtatApres, GenrePiece,
    LigneDeLaPiece, LotDeParts, Passages, PieceOuverte, PieceTransition, Regularisation,
    SensTransition,
};
use kesh_core::accounting::vat_received::choisir_compte_differe;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_core::accounting::vat_transfert::Cote;
use kesh_core::chart_of_accounts::AccountRole;
use rust_decimal::Decimal;
use sqlx::{MySql, MySqlConnection, Transaction};

use super::company_invoice_settings::{DesignatedRole, vat_account_for_transfer};
use super::vat_transfert::{self, PieceRef, dans_le_sens, lignes_de_transfert};
use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::{Journal, NewJournalEntry, NewJournalEntryLine};
use crate::errors::{DbError, map_db_error};

/// L'action d'audit d'une transition confirmée.
pub const ACTION_TRANSITION: &str = "vat_transition.posted";
/// Le type d'entité de son audit (`entity_id` = l'année `N`).
pub const ENTITE_TRANSITION: &str = "vat_year";

/// La forme d'une correction du 1er janvier, écriture `je` : journal OD, contre-passation
/// d'aucune autre, au moins une ligne au différé. Les transitions confirmées sous des
/// versions de développement, jamais publiées, n'ont écrit ni numéro ni date à
/// l'audit : c'est elle qui les reconnaît, ici et dans l'union des justificatifs (`kesh-report`).
pub const FORME_D_UNE_CORRECTION: &str = "je.journal = 'OD' AND je.reverses_entry_id IS NULL \
     AND EXISTS (SELECT 1 FROM journal_entry_lines l WHERE l.entry_id = je.id \
                 AND l.vat_role IN ('base_deferred', 'tax_deferred'))";

/// Le 1er janvier de `annee`, date de la transition de cette année.
fn premier_janvier(annee: i32) -> Result<NaiveDate, DbError> {
    NaiveDate::from_ymd_opt(annee, 1, 1)
        .ok_or_else(|| DbError::Invariant(format!("année {annee} hors calendrier")))
}

/// La taille des lots de lecture `IN (…)` (patron de `document_owners`).
const LOT: usize = 500;

/// Les gestes qui contre-passent l'écriture d'origine d'une pièce, refusés sur
/// une pièce transitionnée (AC-11) ; le geste choisit le message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GesteSurPiece {
    /// Story 87-7b2 (AC-4) — un avoir daté d'avant la transition, avec sa borne de
    /// date.
    Avoir(AvantTransition),
    /// Story 87-7b2 (AC-5) — un avoir que Kesh écrirait sans code TVA.
    AvoirSansCode,
    /// La dévalidation d'une facture client.
    DevalidationFacture,
    /// L'annulation d'une facture fournisseur ouverte.
    AnnulationFournisseur,
    /// Le repassage en brouillon d'une facture fournisseur.
    BrouillonFournisseur,
    /// Story 87-7c — un règlement ou un solde daté d'avant la transition, avec sa
    /// borne de date.
    Reglement(AvantTransition),
}

impl GesteSurPiece {
    /// La pièce nommée et la borne d'un refus de date ; `None` pour un geste
    /// refusé à toute date.
    pub fn avant(&self) -> Option<&AvantTransition> {
        match self {
            Self::Reglement(a) | Self::Avoir(a) => Some(a),
            Self::AvoirSansCode
            | Self::DevalidationFacture
            | Self::AnnulationFournisseur
            | Self::BrouillonFournisseur => None,
        }
    }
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
    /// L'écriture du règlement, du solde ou de l'avoir qu'elle régularise ; `None`
    /// pour la correction du 1er janvier.
    pub regularise: Option<i64>,
    /// Les numéro et date écrits à l'audit avec elle.
    preuve: Preuve,
}

/// Ce que l'audit dit d'une écriture nommée, au-delà de son identifiant. Une
/// sauvegarde restaurée remplace les écritures sans remplacer le journal d'audit :
/// l'identifiant peut alors désigner une autre écriture. Une entrée nommée ne compte
/// que si l'écriture trouvée concorde ([`Preuve::concorde`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Preuve {
    /// `entryNumber`, `entryDate`.
    Ecrite(i64, NaiveDate),
    /// Une transition confirmée par une version de développement d'avant la 0.32.0,
    /// qui n'écrivait ni l'un ni l'autre : toutes ses écritures sont datées du
    /// 1er janvier de l'année. Une autre écriture peut l'être aussi (une
    /// contre-passation au début de l'exercice suivant) : la forme d'une correction est
    /// exigée en plus ([`EcritureTrouvee::correction`]).
    PremierJanvier(NaiveDate),
}

/// L'écriture qu'un identifiant de l'audit désigne aujourd'hui.
#[derive(Debug, Clone, Copy)]
struct EcritureTrouvee {
    numero: i64,
    date: NaiveDate,
    /// La forme d'une correction : journal OD, contre-passation d'aucune autre, et au
    /// moins une ligne au différé (toute correction en porte, code sans impôt compris).
    correction: bool,
}

impl Preuve {
    fn concorde(self, e: &EcritureTrouvee) -> bool {
        match self {
            Self::Ecrite(n, d) => (n, d) == (e.numero, e.date),
            Self::PremierJanvier(d) => d == e.date && e.correction,
        }
    }
}

/// Une entrée d'audit `vat_transition.posted` lue.
#[derive(Debug, Clone)]
struct TransitionLue {
    year: i64,
    /// Story 87-7a — `details.direction`.
    direction: String,
    created_at: NaiveDateTime,
    actor_label: String,
    ecritures: Vec<EcritureDeTransition>,
}

/// Les écritures de `details.entries[]` de la transition de `annee`.
fn ecritures_des_details(details: &serde_json::Value, annee: i64) -> Vec<EcritureDeTransition> {
    let premier_janvier = i32::try_from(annee)
        .ok()
        .and_then(|a| NaiveDate::from_ymd_opt(a, 1, 1))
        .unwrap_or_default();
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
                        regularise: e.get("regularizes").and_then(serde_json::Value::as_i64),
                        preuve: e
                            .get("entryNumber")
                            .and_then(serde_json::Value::as_i64)
                            .zip(
                                e.get("entryDate")
                                    .and_then(serde_json::Value::as_str)
                                    .and_then(|d| d.parse().ok()),
                            )
                            .map_or(Preuve::PremierJanvier(premier_janvier), |(n, d)| {
                                Preuve::Ecrite(n, d)
                            }),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Les entrées `vat_transition.posted` de la société (d'une année, ou toutes),
/// par identifiant croissant. Quelques lignes par société (une par année
/// confirmée) : relues en entier, filtrées ici (C-3a-4). Parmi les écritures que
/// `garder` retient, celles qui n'existent plus ou ne concordent pas ([`Preuve`])
/// sont ôtées. **Le** point de lecture de toute transition passée.
async fn transitions_lues(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: Option<i32>,
    garder: impl Fn(&EcritureDeTransition) -> bool,
) -> Result<Vec<TransitionLue>, DbError> {
    let mut transitions = transitions_nommees(conn, company_id, year).await?;
    for t in &mut transitions {
        t.ecritures.retain(&garder);
    }
    let ids: Vec<i64> = transitions
        .iter()
        .flat_map(|t| &t.ecritures)
        .map(|e| e.journal_entry_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut trouvees: HashMap<i64, EcritureTrouvee> = HashMap::new();
    for lot in ids.chunks(LOT) {
        let sql = format!(
            "SELECT je.id, je.entry_number, je.entry_date, \
                    {FORME_D_UNE_CORRECTION} \
             FROM journal_entries je WHERE je.company_id = ? AND je.id IN ({})",
            vec!["?"; lot.len()].join(", ")
        );
        let mut q =
            sqlx::query_as::<_, (i64, i64, NaiveDate, bool)>(sqlx::AssertSqlSafe(sql.as_str()))
                .bind(company_id);
        for id in lot {
            q = q.bind(*id);
        }
        for (id, numero, date, correction) in q.fetch_all(&mut *conn).await.map_err(map_db_error)? {
            trouvees.insert(
                id,
                EcritureTrouvee {
                    numero,
                    date,
                    correction,
                },
            );
        }
    }
    for t in &mut transitions {
        t.ecritures.retain(|e| {
            trouvees
                .get(&e.journal_entry_id)
                .is_some_and(|t| e.preuve.concorde(t))
        });
    }
    Ok(transitions)
}

/// Les entrées d'audit telles qu'écrites, sans contrôle de leurs écritures.
async fn transitions_nommees(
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
    let mut q = sqlx::query_as::<_, (i64, NaiveDateTime, String, Option<serde_json::Value>)>(
        sqlx::AssertSqlSafe(sql.as_str()),
    )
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
            direction: details
                .as_ref()
                .and_then(|d| d.get("direction"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string(),
            ecritures: details
                .as_ref()
                .map(|d| ecritures_des_details(d, year))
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
        let mut q = sqlx::query_as::<_, (i64, Option<i64>, i64)>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(company_id);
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
    Ok(transitions_lues(conn, company_id, None, |_| true)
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
    let origine: Option<Option<i64>> = sqlx::query_scalar(
        "SELECT reverses_entry_id FROM journal_entries WHERE id = ? AND company_id = ?",
    )
    .bind(entry_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let ids = [Some(entry_id), origine.flatten()];
    Ok(transitions_lues(conn, company_id, None, |e| {
        ids.contains(&Some(e.journal_entry_id))
    })
    .await?
    .iter()
    .find(|t| !t.ecritures.is_empty())
    .map(|t| t.year))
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
    let nommees: BTreeSet<i64> = transitions_lues(conn, company_id, None, |e| e.piece == piece)
        .await?
        .iter()
        .flat_map(|t| &t.ecritures)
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

/// Story 87-7b1 — les sources **vivantes** de la pièce, puis les autres (les
/// contre-passées et leurs contre-passations), chacune par identifiant croissant.
pub(crate) async fn sources_vivantes_et_autres_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<(Vec<i64>, Vec<i64>), DbError> {
    let sources = sources_detaillees(conn, company_id, piece).await?;
    let vives = vivantes(&sources);
    let autres = sources
        .iter()
        .map(|(id, _)| *id)
        .filter(|id| !vives.contains(id))
        .collect();
    Ok((vives, autres))
}

/// Une écriture d'une transition passée, pour la vue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcriturePassee {
    pub journal_entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub piece: PieceRef,
}

/// Une transition **active** d'une année (AC-5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionPassee {
    pub posted_at: NaiveDateTime,
    pub posted_by: String,
    pub entries: Vec<EcriturePassee>,
}

/// La date de chaque écriture `ids` de la société.
async fn dates_des_ecritures_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    ids: &[i64],
) -> Result<BTreeMap<i64, NaiveDate>, DbError> {
    let mut sortie = BTreeMap::new();
    for lot in ids.chunks(LOT) {
        let places = vec!["?"; lot.len()].join(", ");
        let sql = format!(
            "SELECT id, entry_date FROM journal_entries WHERE company_id = ? AND id IN ({places})"
        );
        let mut q = sqlx::query_as::<_, (i64, NaiveDate)>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(company_id);
        for id in lot {
            q = q.bind(*id);
        }
        sortie.extend(q.fetch_all(&mut *conn).await.map_err(map_db_error)?);
    }
    Ok(sortie)
}

/// La transition **active** de l'année `n` (AC-5, C-3a-5) : la dernière entrée
/// `vat_transition.posted` de l'année, active si au moins une de ses écritures
/// existe encore et n'est pas contre-passée. `entries` : ses écritures vivantes.
pub async fn transition_active_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    n: i32,
) -> Result<Option<TransitionPassee>, DbError> {
    // Une entrée dont aucune écriture ne concorde (sauvegarde restaurée) ne compte pas.
    let Some(derniere) = transitions_lues(conn, company_id, Some(n), |_| true)
        .await?
        .into_iter()
        .rfind(|t| !t.ecritures.is_empty())
    else {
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
    let mut entries: Vec<EcriturePassee> = derniere
        .ecritures
        .iter()
        .filter(|e| !contre_passees.contains(&e.journal_entry_id))
        .filter_map(|e| {
            numeros.get(&e.journal_entry_id).map(|n| EcriturePassee {
                journal_entry_id: e.journal_entry_id,
                entry_number: *n,
                entry_date: NaiveDate::default(),
                piece: e.piece,
            })
        })
        .collect();
    if entries.is_empty() {
        return Ok(None);
    }
    let ids: Vec<i64> = entries.iter().map(|e| e.journal_entry_id).collect();
    let dates = dates_des_ecritures_in(conn, company_id, &ids).await?;
    for e in &mut entries {
        e.entry_date = dates
            .get(&e.journal_entry_id)
            .copied()
            .unwrap_or(e.entry_date);
    }
    Ok(Some(TransitionPassee {
        posted_at: derniere.created_at,
        posted_by: derniere.actor_label,
        entries,
    }))
}

// ---------------------------------------------------------------------------
// AC-10 et AC-11 — les gestes sur une pièce transitionnée
// ---------------------------------------------------------------------------

/// Story 87-7b2 (AC-1 à 3) — la facture `invoice_id` lue comme par la transition
/// ([`lire_la_piece_in`]) quand une écriture de transition **vivante** porte sur
/// elle, avec les identifiants de ces écritures ; `None` sinon. Un reste différé
/// incohérent rend son refus. À appeler après le verrou de la facture.
pub async fn facture_sous_transition_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    invoice_id: i64,
    sale_entry_id: i64,
) -> Result<Option<(PieceOuverte, Vec<i64>)>, DbError> {
    let piece = PieceRef::Invoice(invoice_id);
    let vives = vivantes(&sources_detaillees(conn, company_id, piece).await?);
    if vives.is_empty() {
        return Ok(None);
    }
    let (ttc, du): (Decimal, Decimal) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {ttc}, {du} FROM invoices i WHERE i.id = ? AND i.company_id = ?",
        ttc = super::invoices::INVOICE_TTC_SUBQUERY_SQL,
        du = super::invoice_settlements::amount_due_scalar_sql(),
    )))
    .bind(invoice_id)
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let lues = lignes_codees_in(conn, company_id, &[sale_entry_id])
        .await?
        .remove(&sale_entry_id)
        .unwrap_or_default();
    let candidate = Candidate {
        piece,
        label: String::new(),
        entry_id: sale_entry_id,
        du,
        ttc,
        annee_en_recu: false,
        gestes: Vec::new(),
    };
    let lue = lire_la_piece_in(conn, company_id, candidate, &lues, true, &BTreeSet::new()).await?;
    if lue.restes_incoherents {
        vat_transfert::restes_de_la_piece_in_tx(conn, company_id, piece).await?;
    }
    Ok(Some((lue, vives)))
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

// ---------------------------------------------------------------------------
// Story 87-7a — contre-passer une écriture de transition
// ---------------------------------------------------------------------------

/// Une écriture **nommée** par l'audit `vat_transition.posted` — jamais sa
/// contre-passation, que reconnaît en plus [`annee_de_l_ecriture_de_transition_in`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcritureNommee {
    pub journal_entry_id: i64,
    pub piece: PieceRef,
    /// L'année `N` de la transition.
    pub year: i32,
    /// `agreed_to_received` ou `received_to_agreed` (`SensTransition::as_str`).
    pub direction: String,
    /// La date de l'écriture : le 1.1.`N`, ou celle du règlement régularisé.
    pub entry_date: NaiveDate,
    /// Les écritures de la même confirmation sur la même pièce, elle comprise, par
    /// identifiant croissant : la correction du 1er janvier et ses
    /// régularisations, contre-passées ensemble.
    pub groupe: Vec<i64>,
}

/// Story 87-7a (AC-2, AC-5) — l'écriture `entry_id` si une transition la nomme ;
/// `None` pour toute autre, contre-passation d'une transition comprise. **Le**
/// prédicat de la datation, de l'avis, de la route « exercice suivant » et de
/// `vatTransitionDate`.
pub async fn ecriture_nommee_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    entry_id: i64,
) -> Result<Option<EcritureNommee>, DbError> {
    let est_elle = |e: &EcritureDeTransition| e.journal_entry_id == entry_id;
    let Some(piece) = transitions_lues(conn, company_id, None, est_elle)
        .await?
        .iter()
        .find_map(|t| t.ecritures.first().map(|e| e.piece))
    else {
        return Ok(None);
    };
    let trouvee = transitions_lues(conn, company_id, None, |e| e.piece == piece)
        .await?
        .into_iter()
        .find_map(|t| {
            t.ecritures.iter().find(|e| est_elle(e))?;
            let groupe: BTreeSet<i64> = t.ecritures.iter().map(|e| e.journal_entry_id).collect();
            Some((t.year, t.direction, groupe.into_iter().collect()))
        });
    let Some((year, direction, groupe)) = trouvee else {
        return Ok(None);
    };
    let date: Option<NaiveDate> = sqlx::query_scalar(
        "SELECT entry_date FROM journal_entries WHERE id = ? AND company_id = ?",
    )
    .bind(entry_id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let Some(entry_date) = date else {
        return Ok(None);
    };
    Ok(Some(EcritureNommee {
        journal_entry_id: entry_id,
        piece,
        year: i32::try_from(year)
            .map_err(|_| DbError::Invariant(format!("transition : année {year}")))?,
        direction,
        entry_date,
        groupe,
    }))
}

/// Les écritures du groupe de `ecriture` encore **vivantes**, par identifiant
/// croissant : une régularisation déjà contre-passée avec son règlement ne l'est
/// pas deux fois.
pub(crate) async fn groupe_vivant_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    ecriture: &EcritureNommee,
) -> Result<Vec<i64>, DbError> {
    let mut vives = vivantes(&sources_detaillees(conn, company_id, ecriture.piece).await?);
    vives.retain(|id| ecriture.groupe.contains(id));
    Ok(vives)
}

/// Story 87-7a (AC-5) — verrouille la pièce (`FOR UPDATE`) : **première
/// instruction** de la transaction qui contre-passe sa transition, avant toute
/// lecture non verrouillante (elle figerait l'instantané) ; un règlement
/// concurrent, qui verrouille la même pièce, attend ou a commité avant.
pub async fn verrouiller_la_piece_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<(), DbError> {
    let sql = match piece {
        PieceRef::Invoice(_) => {
            "SELECT id FROM invoices WHERE id = ? AND company_id = ? FOR UPDATE"
        }
        PieceRef::SupplierInvoice(_) => {
            "SELECT id FROM supplier_invoices WHERE id = ? AND company_id = ? FOR UPDATE"
        }
    };
    let _: Option<i64> = sqlx::query_scalar(sql)
        .bind(piece.id())
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)?;
    Ok(())
}

/// Incrémente la `version` de la pièce dont une écriture de transition est passée
/// ou contre-passée (Story 87-3a, revue P1, M-1 ; Story 87-7a, AC-5) : un
/// règlement calculé avant est alors refusé, au lieu d'être écrit. Facture client :
/// le règlement groupé et le rapprochement, qui lisent la pièce sur l'instantané,
/// la gardent par `UPDATE … AND version = <lue>`. Facture fournisseur : tout
/// paiement la verrouille, puis compare la version verrouillée à celle de
/// l'instantané (`supplier_invoices::instantane_a_jour_in_tx`, Story 87-9).
pub(crate) async fn incrementer_la_version_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<(), DbError> {
    let sql = match piece {
        PieceRef::Invoice(_) => {
            "UPDATE invoices SET version = version + 1, updated_at = NOW(3) \
             WHERE id = ? AND company_id = ?"
        }
        PieceRef::SupplierInvoice(_) => {
            "UPDATE supplier_invoices SET version = version + 1, updated_at = NOW(3) \
             WHERE id = ? AND company_id = ?"
        }
    };
    let touchees = sqlx::query(sql)
        .bind(piece.id())
        .bind(company_id)
        .execute(&mut *conn)
        .await
        .map_err(map_db_error)?
        .rows_affected();
    if touchees != 1 {
        return Err(DbError::Invariant(format!(
            "transition : pièce {piece:?} introuvable à l'écriture"
        )));
    }
    Ok(())
}

/// Un geste fait **depuis** une transition et encore en vigueur (AC-4, AC-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GesteDepuis {
    /// `settlement`, `write_off`, `payment`, `credit_note` ou `transition`.
    pub kind: &'static str,
    pub journal_entry_id: i64,
    pub entry_number: i64,
    pub date: NaiveDate,
}

/// Ce qu'une transition a déplacé sur un compte de TVA (AC-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TvaDeplacee {
    pub account_number: String,
    pub account_name: String,
    pub amount: Decimal,
}

/// Story 87-7a (AC-6) — les faits de l'avis `VAT_TRANSITION_ENTRY_SETTLED`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GestesDepuisTransition {
    pub ecriture: EcritureNommee,
    pub piece_label: String,
    /// La période du 1.1.`N`, `None` sans réglage de l'année.
    pub period: Option<(NaiveDate, NaiveDate)>,
    pub vat: Vec<TvaDeplacee>,
    /// Du plus récent au plus ancien.
    pub since: Vec<GesteDepuis>,
}

impl GestesDepuisTransition {
    /// Les `details` du refus **et** de l'audit d'une contre-passation confirmée
    /// (AC-7) : une seule forme.
    pub fn details(&self) -> serde_json::Value {
        let pt = piece_transition(self.ecriture.piece);
        serde_json::json!({
            "pieceKind": pt.genre.as_str(),
            "pieceId": pt.id,
            "pieceLabel": self.piece_label,
            "direction": self.ecriture.direction,
            "entryDate": self.ecriture.entry_date.to_string(),
            "period": self.period.map(|(du, au)| serde_json::json!({
                "from": du.to_string(),
                "to": au.to_string(),
            })),
            "vat": self.vat.iter().map(|v| serde_json::json!({
                "accountNumber": v.account_number,
                "accountName": v.account_name,
                "amount": format!("{:.2}", v.amount),
            })).collect::<Vec<_>>(),
            "since": self.since.iter().map(|g| serde_json::json!({
                "kind": g.kind,
                "journalEntryId": g.journal_entry_id,
                "entryNumber": g.entry_number,
                "date": g.date.to_string(),
            })).collect::<Vec<_>>(),
        })
    }
}

/// Le libellé d'une pièce, son identifiant à défaut de numéro.
async fn libelle_de_la_piece_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
) -> Result<String, DbError> {
    let pt = piece_transition(piece);
    Ok(libelles_des_pieces_in(conn, company_id, &[pt])
        .await?
        .remove(&pt)
        .unwrap_or_else(|| pt.id.to_string()))
}

/// Story 87-7a (AC-4, AC-6) — les gestes **encore en vigueur** faits sur la pièce
/// **depuis** cette transition : règlement, escompte ou perte d'une facture
/// client, avoir émis, paiement d'un achat, autre écriture de transition vivante.
/// « Depuis » se lit sur l'**identifiant** de l'écriture du geste, jamais sur sa
/// date (une transition se confirme souvent après des paiements de janvier, que ses
/// régularisations comptent déjà). Le groupe entier se contre-passe : ses autres
/// écritures ne sont pas des gestes, et la TVA rendue est celle de leur somme.
/// `None` : aucun. Aucun calcul du différé, du reste dû ni de l'effet (C-7a-2).
pub async fn gestes_depuis_in(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    ecriture: &EcritureNommee,
) -> Result<Option<GestesDepuisTransition>, DbError> {
    let vives = groupe_vivant_in(tx, company_id, ecriture).await?;
    let id = ecriture
        .groupe
        .first()
        .copied()
        .unwrap_or(ecriture.journal_entry_id);
    let mut lus: Vec<(&'static str, i64)> = Vec::new();
    match ecriture.piece {
        PieceRef::Invoice(piece) => {
            let reglements: Vec<(String, i64)> = sqlx::query_as(
                "SELECT settlement_type, journal_entry_id FROM invoice_settlements \
                 WHERE company_id = ? AND invoice_id = ? AND journal_entry_id > ?",
            )
            .bind(company_id)
            .bind(piece)
            .bind(id)
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;
            lus.extend(reglements.into_iter().map(|(genre, e)| {
                let kind = if genre == "write_off" {
                    "write_off"
                } else {
                    "settlement"
                };
                (kind, e)
            }));
            let avoirs: Vec<i64> = sqlx::query_scalar(
                "SELECT journal_entry_id FROM credit_notes \
                 WHERE company_id = ? AND invoice_id = ? AND status = 'issued' \
                   AND journal_entry_id > ?",
            )
            .bind(company_id)
            .bind(piece)
            .bind(id)
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;
            lus.extend(avoirs.into_iter().map(|e| ("credit_note", e)));
        }
        PieceRef::SupplierInvoice(piece) => {
            let paiement: Option<i64> = sqlx::query_scalar(
                "SELECT settlement_journal_entry_id FROM supplier_invoices \
                 WHERE company_id = ? AND id = ? AND status = 'paid' \
                   AND settlement_journal_entry_id > ?",
            )
            .bind(company_id)
            .bind(piece)
            .bind(id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;
            lus.extend(paiement.map(|e| ("payment", e)));
        }
    }
    let sources = sources_detaillees(tx, company_id, ecriture.piece).await?;
    lus.extend(
        vivantes(&sources)
            .into_iter()
            .filter(|e| *e > id && !ecriture.groupe.contains(e))
            .map(|e| ("transition", e)),
    );
    if lus.is_empty() {
        return Ok(None);
    }
    lus.sort_unstable_by_key(|(_, e)| std::cmp::Reverse(*e));
    let mut since = Vec::with_capacity(lus.len());
    for (kind, e) in lus {
        let (entry_number, date): (i64, NaiveDate) = sqlx::query_as(
            "SELECT entry_number, entry_date FROM journal_entries WHERE id = ? AND company_id = ?",
        )
        .bind(e)
        .bind(company_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)?;
        since.push(GesteDepuis {
            kind,
            journal_entry_id: e,
            entry_number,
            date,
        });
    }
    let ids = if vives.is_empty() { vec![id] } else { vives };
    let sql = format!(
        "SELECT a.number, a.name, CAST(ABS(SUM(jel.debit - jel.credit)) AS DECIMAL(19,4)) \
         FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id AND je.company_id = ? \
         JOIN accounts a ON a.id = jel.account_id \
         WHERE jel.vat_role = ? AND jel.entry_id IN ({}) \
         GROUP BY a.id, a.number, a.name ORDER BY a.number",
        vec!["?"; ids.len()].join(", ")
    );
    let mut q = sqlx::query_as::<_, (String, String, Decimal)>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(VatLineRole::Tax.as_str());
    for e in &ids {
        q = q.bind(*e);
    }
    let vat = q
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?
        .into_iter()
        .filter(|(_, _, amount)| !amount.is_zero())
        .map(|(account_number, account_name, amount)| TvaDeplacee {
            account_number,
            account_name,
            amount,
        })
        .collect();
    let period = super::vat_settings::find_year_for_company(tx, company_id, ecriture.year)
        .await?
        .map(|y| {
            y.periodicity
                .parse::<VatPeriodicity>()
                .map_err(|e| DbError::Invariant(format!("périodicité illisible : {e}")))
        })
        .transpose()?
        .and_then(|p| vat_form::periode(ecriture.year, p, 1))
        .map(|p| (p.du, p.au));
    Ok(Some(GestesDepuisTransition {
        piece_label: libelle_de_la_piece_in(tx, company_id, ecriture.piece).await?,
        ecriture: EcritureNommee {
            entry_date: premier_janvier(ecriture.year)?,
            ..ecriture.clone()
        },
        period,
        vat,
        since,
    }))
}

// ---------------------------------------------------------------------------
// Story 87-7c — aucun règlement ni solde daté d'avant la transition
// ---------------------------------------------------------------------------

/// Story 87-7c (AC-2) — la pièce nommée et la borne de date d'un règlement ou
/// d'un solde refusé (`details.pieceLabel`, `details.notBefore`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvantTransition {
    pub piece_label: String,
    /// La date de la dernière transition vivante : admise, la veille refusée.
    pub not_before: NaiveDate,
}

/// Story 87-7c (AC-1) — **la** règle de date : aucun règlement ni solde d'une
/// pièce reprise ne se date d'avant sa **dernière transition vivante** (le jour
/// même est admis ; une transition contre-passée ne compte plus). Refus
/// `VAT_TRANSITION_POSTED_FOR_PIECE`, qui nomme cette seule écriture ; ou
/// [`DbError::FiscalYearInvalid`] si aucun exercice ouvert ne couvre `date` :
/// contre-passer ne servirait à rien. À appeler avant toute lecture des restes.
pub async fn refuser_si_date_avant_transition_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    date: NaiveDate,
) -> Result<(), DbError> {
    refuser_la_date_in(conn, company_id, piece, date, GesteSurPiece::Reglement).await
}

/// Story 87-7b2 (AC-4) — la même borne pour l'avoir d'une facture reprise, avec son
/// propre texte.
pub async fn refuser_avoir_avant_transition_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    invoice_id: i64,
    date: NaiveDate,
) -> Result<(), DbError> {
    let piece = PieceRef::Invoice(invoice_id);
    refuser_la_date_in(conn, company_id, piece, date, GesteSurPiece::Avoir).await
}

/// La règle de [`refuser_si_date_avant_transition_in`], le refus nommé par `geste`.
async fn refuser_la_date_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    date: NaiveDate,
    geste: fn(AvantTransition) -> GesteSurPiece,
) -> Result<(), DbError> {
    let ids = vivantes(&sources_detaillees(conn, company_id, piece).await?);
    if ids.is_empty() {
        return Ok(());
    }
    // La borne est le 1er janvier de la transition, jamais la date d'une
    // régularisation ; l'écriture nommée est la correction de ce jour.
    let mut derniere: Option<(i64, i64)> = None;
    let corrections =
        |e: &EcritureDeTransition| e.regularise.is_none() && ids.contains(&e.journal_entry_id);
    for t in transitions_lues(conn, company_id, None, corrections).await? {
        for e in &t.ecritures {
            derniere = derniere.max(Some((t.year, e.journal_entry_id)));
        }
    }
    let Some((annee, id)) = derniere else {
        return Ok(());
    };
    let not_before = premier_janvier(
        i32::try_from(annee)
            .map_err(|_| DbError::Invariant(format!("transition : année {annee}")))?,
    )?;
    if date >= not_before {
        return Ok(());
    }
    if !exercice_ouvert_conseil(conn, company_id, date).await? {
        return Err(DbError::FiscalYearInvalid);
    }
    Err(DbError::VatTransitionPostedForPiece {
        geste: geste(AvantTransition {
            piece_label: libelle_de_la_piece_in(conn, company_id, piece).await?,
            not_before,
        }),
        piece,
        journal_entry_ids: vec![id],
    })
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

/// Une facture client lue : `(id, numéro, écriture, TTC, reste dû, date)`.
type FactureLue = (
    i64,
    Option<String>,
    Option<i64>,
    Decimal,
    Decimal,
    NaiveDate,
);
/// Une facture fournisseur lue : `(id, numéro interne, numéro, écriture, TTC, date,
/// écriture de paiement, sa date)`.
type FournisseurLu = (
    i64,
    Option<String>,
    Option<String>,
    Option<i64>,
    Decimal,
    NaiveDate,
    Option<i64>,
    Option<NaiveDate>,
);

/// Les lignes codées des écritures `entrees`, par écriture, lues en lot.
async fn lignes_codees_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    entrees: &[i64],
) -> Result<BTreeMap<i64, Vec<LigneLue>>, DbError> {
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
        let mut q =
            sqlx::query_as::<_, LigneLue>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
        for e in lot {
            q = q.bind(*e);
        }
        for l in q.fetch_all(&mut *conn).await.map_err(map_db_error)? {
            lignes.entry(l.0).or_default().push(l);
        }
    }
    Ok(lignes)
}

/// Une pièce ouverte à lire : pièce, libellé, écriture d'origine, reste dû, TTC.
#[derive(Debug, Clone)]
struct Candidate {
    piece: PieceRef,
    label: String,
    entry_id: i64,
    /// Le reste dû dans l'état lu.
    du: Decimal,
    ttc: Decimal,
    /// L'année de la pièce est en contre-prestations reçues.
    annee_en_recu: bool,
    /// Les gestes postérieurs à la première période, par (date, écriture).
    gestes: Vec<GesteApres>,
}

/// Un règlement, un solde, un avoir ou un paiement postérieur à la première période
/// de l'année de la transition, ou passé quand une transition de cette année,
/// contre-passée depuis, portait sur la pièce.
#[derive(Debug, Clone, Copy)]
struct GesteApres {
    entry_id: i64,
    date: NaiveDate,
    /// Ce qu'il a éteint du reste dû.
    montant: Decimal,
    /// [`EtatApres::deja_dans_le_mode`].
    deja: bool,
    /// [`EtatApres::encaisse`].
    encaisse: bool,
}

/// Story 87-7b1 (AC-2) — une pièce ouverte telle que le cœur la lit : les lignes
/// codées de son écriture d'origine (`lues`), son reste différé et, si une
/// transition l'a nommée (`transitionnee`), ce que ses transitions vivantes ont
/// fait. Le côté de chaque compte de TVA vient d'une seule lecture
/// ([`vat_transfert::cotes_des_comptes_in`]). `exclues` : les écritures que l'état
/// lu ne compte pas (celles d'après lui).
async fn lire_la_piece_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    c: Candidate,
    lues: &[LigneLue],
    transitionnee: bool,
    exclues: &BTreeSet<i64>,
) -> Result<PieceOuverte, DbError> {
    let pt = piece_transition(c.piece);
    let naturel = pt.genre.cote();
    let passees: Vec<LigneLue> = if transitionnee {
        let (mut vives, _) = sources_vivantes_et_autres_in(conn, company_id, c.piece).await?;
        vives.retain(|e| !exclues.contains(e));
        lignes_codees_in(conn, company_id, &vives)
            .await?
            .into_values()
            .flatten()
            .collect()
    } else {
        Vec::new()
    };
    let est_tva =
        |role: &str| role == VatLineRole::Tax.as_str() || role == VatLineRole::TaxDeferred.as_str();
    let comptes: Vec<(i64, Option<String>)> = lues
        .iter()
        .chain(&passees)
        .filter(|l| est_tva(&l.3))
        .map(|l| (l.1, l.6.clone()))
        .collect();
    let cotes = vat_transfert::cotes_des_comptes_in(conn, company_id, c.piece, &comptes).await?;
    // Une ligne sans code ne se rattache à aucune part.
    let ligne = |l: &LigneLue| -> Result<Option<LigneDeLaPiece>, DbError> {
        let Some(code_id) = l.2 else { return Ok(None) };
        let role: VatLineRole =
            l.3.parse()
                .map_err(|e| DbError::Invariant(format!("transition, rôle de ligne : {e}")))?;
        let cote = if role.is_tax() {
            cotes.get(&l.1).copied().unwrap_or(naturel)
        } else {
            naturel
        };
        Ok(Some(LigneDeLaPiece {
            code_id,
            compte_id: l.1,
            role,
            cote,
            montant: dans_le_sens(cote, l.4, l.5),
        }))
    };
    let (mut ventes, mut differees) = (Vec::new(), Vec::new());
    for l in lues {
        let Some(x) = ligne(l)? else { continue };
        // Revue P7 (M-1) — la TVA d'importation (ligne de TVA à base déclarée)
        // n'est jamais différée (C-0-23) : la transition ne la retire pas, même
        // sous le code d'une ligne ordinaire de la même pièce. Les lignes `tax`
        // d'une transition portent toujours une base déclarée : elles ne passent
        // pas par ce filtre.
        if kesh_core::accounting::vat_received::est_tva_d_importation(x.role, l.7) {
            continue;
        }
        if x.role.is_deferred() {
            differees.push(x);
        } else {
            ventes.push(x);
        }
    }
    let mut passages = Passages::default();
    for l in &passees {
        let Some(x) = ligne(l)? else { continue };
        match x.role {
            VatLineRole::Tax => passages.tva.push(x),
            VatLineRole::TaxDeferred => {
                let base = l.7.unwrap_or_default();
                let a = passages
                    .apport_impose
                    .entry((x.cote, x.code_id))
                    .or_default();
                a.0 += if x.montant < Decimal::ZERO {
                    -base
                } else {
                    base
                };
                a.1 += x.montant;
            }
            VatLineRole::BaseDeferred => {
                *passages
                    .apport_base
                    .entry((x.code_id, x.compte_id))
                    .or_default() += x.montant;
            }
            VatLineRole::Base => {}
        }
    }
    if let (true, PieceRef::Invoice(id)) = (transitionnee, c.piece) {
        let reglements: Vec<i64> = sqlx::query_scalar(
            "SELECT journal_entry_id FROM invoice_settlements \
             WHERE invoice_id = ? AND company_id = ?",
        )
        .bind(id)
        .bind(company_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_db_error)?;
        let n = reglements.iter().filter(|e| !exclues.contains(e)).count();
        passages.reglements = u32::try_from(n).unwrap_or(u32::MAX);
    }
    let (restes, restes_incoherents) = match vat_transfert::restes_de_la_piece_sans_in_tx(
        conn, company_id, c.piece, exclues,
    )
    .await
    {
        Ok(r) => (r.cotes, false),
        Err(DbError::VatDeferredBalanceInconsistent { .. }) => {
            match restes_avec_un_groupe_in(conn, company_id, &c, exclues).await? {
                Some(cotes) => (cotes, false),
                None => (BTreeMap::new(), true),
            }
        }
        Err(e) => return Err(e),
    };
    Ok(PieceOuverte {
        piece: pt,
        label: c.label,
        du: c.du,
        ttc: c.ttc,
        codee: !lues.is_empty(),
        ventes,
        differees,
        restes,
        restes_incoherents,
        passages,
        annee_en_recu: c.annee_en_recu,
        apres: Vec::new(),
    })
}

/// Les restes différés de la pièce sans les écritures `exclues` ; `None` s'ils sont
/// incohérents.
async fn cotes_coherents_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    piece: PieceRef,
    exclues: &BTreeSet<i64>,
) -> Result<Option<BTreeMap<Cote, vat_transfert::RestesDuCote>>, DbError> {
    match vat_transfert::restes_de_la_piece_sans_in_tx(conn, company_id, piece, exclues).await {
        Ok(r) => Ok(Some(r.cotes)),
        Err(DbError::VatDeferredBalanceInconsistent { .. }) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Le reste différé d'une facture dont l'état lu compte un **règlement groupé** et
/// laisse un reste dû : le groupe est daté d'avant un règlement saisi avant lui. Ses
/// lignes ne disent pas la part de la facture, mais il l'a réglée **en entier** : sa
/// part est le reste d'alors, lu sur les seules écritures saisies avant lui. `None` si
/// cela ne se vérifie pas au montant (un règlement antérieur a été annulé depuis), ou
/// si le reste est incohérent pour une autre raison : la pièce est écartée avec son
/// motif.
async fn restes_avec_un_groupe_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    c: &Candidate,
    exclues: &BTreeSet<i64>,
) -> Result<Option<BTreeMap<Cote, vat_transfert::RestesDuCote>>, DbError> {
    let PieceRef::Invoice(id) = c.piece else {
        return Ok(None);
    };
    let reglements: Vec<(i64, Decimal, i64)> = sqlx::query_as(
        "SELECT s.journal_entry_id, s.amount, \
                (SELECT COUNT(*) FROM invoice_settlements s2 \
                 WHERE s2.journal_entry_id = s.journal_entry_id) \
         FROM invoice_settlements s WHERE s.invoice_id = ? AND s.company_id = ? \
         ORDER BY s.journal_entry_id",
    )
    .bind(id)
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let groupes: Vec<i64> = reglements
        .iter()
        .filter(|(_, _, n)| *n > 1)
        .map(|(e, _, _)| *e)
        .collect();
    let [groupe] = groupes[..] else {
        return Ok(None);
    };
    let regle: Decimal = reglements
        .iter()
        .filter(|(e, _, _)| *e <= groupe)
        .map(|(_, montant, _)| *montant)
        .sum();
    if exclues.contains(&groupe) || regle != c.ttc {
        return Ok(None);
    }
    let mut sans: BTreeSet<i64> = exclues.clone();
    sans.insert(groupe);
    let Some(mut cotes) = cotes_coherents_in(conn, company_id, c.piece, &sans).await? else {
        return Ok(None);
    };
    let sources = sources_detaillees(conn, company_id, c.piece).await?;
    let apres: BTreeSet<i64> = reglements
        .iter()
        .map(|(e, _, _)| *e)
        .chain(sources.iter().map(|(e, _)| *e))
        .filter(|e| *e >= groupe)
        .collect();
    let Some(part) = cotes_coherents_in(conn, company_id, c.piece, &apres).await? else {
        return Ok(None);
    };
    for (cote, r) in &part {
        let Some(x) = cotes.remove(cote).and_then(|x| x.moins(r)) else {
            return Ok(None);
        };
        cotes.insert(*cote, x);
    }
    Ok(Some(cotes))
}

/// La pièce **à la fin de la première période**, puis son état après chaque geste
/// postérieur ([`EtatApres`]). L'état d'avant un geste ignore son écriture et les
/// régularisations qu'une transition antérieure lui a attachées
/// (`regularisations` : écriture du geste → régularisations vivantes de la pièce).
/// L'écriture d'un geste déjà dans le mode de l'année n'entre dans aucun état : la
/// TVA qu'elle a transférée est celle de la correction que la confirmation écrit.
/// Une pièce soldée n'a plus rien à corriger : son état ne se lit pas.
async fn lire_les_etats_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    mut c: Candidate,
    lues: &[LigneLue],
    transitionnee: bool,
    regularisations: &BTreeMap<i64, Vec<i64>>,
) -> Result<PieceOuverte, DbError> {
    let gestes = std::mem::take(&mut c.gestes);
    let mut exclues: BTreeSet<i64> = BTreeSet::new();
    for g in &gestes {
        exclues.insert(g.entry_id);
        exclues.extend(regularisations.get(&g.entry_id).into_iter().flatten());
    }
    let mut du = c.du;
    let mut p =
        lire_la_piece_in(conn, company_id, c.clone(), lues, transitionnee, &exclues).await?;
    for g in gestes {
        if !g.deja {
            exclues.remove(&g.entry_id);
        }
        for e in regularisations.get(&g.entry_id).into_iter().flatten() {
            exclues.remove(e);
        }
        du -= g.montant;
        let mut etat = EtatApres {
            ecriture: g.entry_id,
            date: g.date,
            deja_dans_le_mode: g.deja,
            encaisse: g.encaisse,
            du,
            restes: BTreeMap::new(),
            restes_incoherents: false,
            passages: Passages::default(),
        };
        if du > Decimal::ZERO {
            let c = Candidate { du, ..c.clone() };
            let x = lire_la_piece_in(conn, company_id, c, lues, transitionnee, &exclues).await?;
            etat.restes = x.restes;
            etat.restes_incoherents = x.restes_incoherents;
            etat.passages = x.passages;
        }
        p.apres.push(etat);
    }
    Ok(p)
}

/// Le verrou des pièces de la confirmation (AC-7 étape 3, C-3a-13) : les
/// factures client `validated` ou `cancelled` (un avoir de `N`), puis les factures
/// fournisseur `open`, ou payées dès le 1.1.`N`, datées au plus du
/// 31.12.`n_moins_1`, `FOR UPDATE`, par identifiant croissant — une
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
        "SELECT id FROM invoices WHERE company_id = ? \
         AND status IN ('validated', 'cancelled') AND date <= ? \
         ORDER BY id FOR UPDATE",
    )
    .bind(company_id)
    .bind(fin)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let _: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM supplier_invoices WHERE company_id = ? \
         AND (status = 'open' OR (status = 'paid' AND paid_at > ?)) \
         AND invoice_date <= ? ORDER BY id FOR UPDATE",
    )
    .bind(company_id)
    .bind(fin)
    .bind(fin)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    Ok(())
}

/// Les pièces à corriger (AC-5) : factures client et fournisseur datées au plus du
/// 31.12.`n_moins_1` qui ont un reste dû à `fin_periode_1`, dernier jour de la
/// première période de décompte de l'année de la transition — soldées depuis
/// comprises —, avec leur état après chaque geste postérieur (règlement, solde,
/// avoir, paiement). Un geste passé pendant une transition de cette année
/// contre-passée depuis est du nombre, quelle que soit sa date
/// ([`EtatApres::deja_dans_le_mode`]). Le verrou ([`verrouiller_les_pieces_in`]) est à prendre par la
/// confirmation, en tête. Les lignes de l'écriture d'origine se lisent en lot ; le
/// reste différé (87-2a) n'est lu que pour une pièce retenue.
pub async fn pieces_ouvertes_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    n_moins_1: i32,
    fin_periode_1: NaiveDate,
) -> Result<Vec<PieceOuverte>, DbError> {
    use chrono::Datelike;

    let fin = NaiveDate::from_ymd_opt(n_moins_1, 12, 31)
        .ok_or_else(|| DbError::Invariant(format!("année {n_moins_1} hors calendrier")))?;
    let factures: Vec<FactureLue> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT i.id, i.invoice_number, i.journal_entry_id, {ttc}, {du}, i.date FROM invoices i \
             WHERE i.company_id = ? AND i.status IN ('validated', 'cancelled') AND i.date <= ? \
             ORDER BY i.id",
        ttc = super::invoices::INVOICE_TTC_SUBQUERY_SQL,
        du = super::invoice_settlements::amount_due_scalar_sql(),
    )))
    .bind(company_id)
    .bind(fin)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let transitions = transitions_lues(conn, company_id, None, |_| true).await?;
    let intervalles =
        transitions_contre_passees_in(conn, company_id, i64::from(n_moins_1) + 1, &transitions)
            .await?;
    // Un geste écrit entre la transition de l'année et sa contre-passation.
    let deja = |piece: PieceRef, entry_id: i64| {
        intervalles
            .get(&piece)
            .is_some_and(|v| v.iter().any(|(a, b)| (*a..*b).contains(&entry_id)))
    };
    let mut gestes = gestes_des_factures_in(conn, company_id, fin).await?;
    let fournisseurs: Vec<FournisseurLu> = sqlx::query_as(
        "SELECT si.id, si.internal_number, si.supplier_invoice_number, \
                si.purchase_journal_entry_id, si.total_amount, si.invoice_date, je.id, \
                je.entry_date \
         FROM supplier_invoices si \
         LEFT JOIN journal_entries je ON je.id = si.settlement_journal_entry_id \
              AND je.company_id = si.company_id \
         WHERE si.company_id = ? AND si.invoice_date <= ? \
           AND si.status IN ('open', 'paid') \
         ORDER BY si.id",
    )
    .bind(company_id)
    .bind(fin)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let (_, reglees) = super::vat_settings::load_for_company_on(conn, company_id).await?;
    let annees_en_recu: BTreeSet<i32> = reglees
        .iter()
        .filter(|a| {
            a.reglage()
                .is_some_and(|r| r.consideration == VatConsideration::Received)
        })
        .map(|a| i32::from(a.year))
        .collect();

    // Les candidates, dans l'ordre d'écriture.
    let mut candidates: Vec<Candidate> = Vec::new();
    for (id, numero, entry, ttc, du, date) in factures {
        let mut gestes = gestes.remove(&id).unwrap_or_default();
        gestes.retain_mut(|g| {
            g.deja = deja(PieceRef::Invoice(id), g.entry_id);
            g.deja || g.date > fin_periode_1
        });
        gestes.sort_by_key(|g| (g.date, g.entry_id));
        let du = du + gestes.iter().map(|g| g.montant).sum::<Decimal>();
        if du <= Decimal::ZERO {
            continue;
        }
        let entry = entry.ok_or_else(|| {
            DbError::Invariant(format!("facture validée {id} sans écriture de vente"))
        })?;
        candidates.push(Candidate {
            piece: PieceRef::Invoice(id),
            label: numero.unwrap_or_else(|| format!("#{id}")),
            entry_id: entry,
            du,
            ttc,
            annee_en_recu: annees_en_recu.contains(&date.year()),
            gestes,
        });
    }
    for (id, interne, externe, entry, ttc, date, paiement, paye_le) in fournisseurs {
        let paiement = paiement.zip(paye_le).map(|(entry_id, date)| GesteApres {
            entry_id,
            date,
            montant: ttc,
            deja: deja(PieceRef::SupplierInvoice(id), entry_id),
            encaisse: true,
        });
        if paiement.is_some_and(|g| !g.deja && g.date <= fin_periode_1) {
            continue;
        }
        let entry = entry.ok_or_else(|| {
            DbError::Invariant(format!("facture fournisseur {id} sans écriture d'achat"))
        })?;
        let label = kesh_core::invoice_format::supplier_invoice_short_label(
            interne.as_deref(),
            externe.as_deref(),
        )
        .unwrap_or_else(|| format!("#{id}"));
        candidates.push(Candidate {
            piece: PieceRef::SupplierInvoice(id),
            label,
            entry_id: entry,
            du: ttc,
            ttc,
            annee_en_recu: annees_en_recu.contains(&date.year()),
            gestes: paiement.into_iter().collect(),
        });
    }

    // Les lignes codées des écritures d'origine, en lot.
    let entrees: Vec<i64> = candidates.iter().map(|c| c.entry_id).collect();
    let mut lignes = lignes_codees_in(conn, company_id, &entrees).await?;

    // Revue P2 (L-5) — les pièces qu'une transition a nommées, lues une fois : les
    // autres n'ont aucune contribution de transition à lire.
    let transitionnees: BTreeSet<PieceRef> = transitions
        .iter()
        .flat_map(|t| &t.ecritures)
        .map(|e| e.piece)
        .collect();
    let mut regularisations: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for (e, geste) in regularisations_vivantes_in(conn, company_id, &transitions).await? {
        regularisations
            .entry(geste)
            .or_default()
            .push(e.journal_entry_id);
    }

    let mut sortie = Vec::with_capacity(candidates.len());
    for c in candidates {
        let lues = lignes.remove(&c.entry_id).unwrap_or_default();
        let transitionnee = transitionnees.contains(&c.piece);
        sortie.push(
            lire_les_etats_in(conn, company_id, c, &lues, transitionnee, &regularisations).await?,
        );
    }
    Ok(sortie)
}

/// Par pièce, les intervalles d'identifiants où une transition de `annee`,
/// contre-passée depuis, a porté sur elle : `[écriture, contre-passation)`.
async fn transitions_contre_passees_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    annee: i64,
    transitions: &[TransitionLue],
) -> Result<BTreeMap<PieceRef, Vec<(i64, i64)>>, DbError> {
    let posees: BTreeMap<i64, PieceRef> = transitions
        .iter()
        .filter(|t| t.year == annee)
        .flat_map(|t| &t.ecritures)
        .filter(|e| e.regularise.is_none())
        .map(|e| (e.journal_entry_id, e.piece))
        .collect();
    let mut sortie: BTreeMap<PieceRef, Vec<(i64, i64)>> = BTreeMap::new();
    if posees.is_empty() {
        return Ok(sortie);
    }
    let ids: BTreeSet<i64> = posees.keys().copied().collect();
    for (id, origine, _) in ecritures_et_contre_passations(conn, company_id, &ids).await? {
        if let Some((origine, piece)) = origine.and_then(|o| Some((o, posees.get(&o)?))) {
            sortie.entry(*piece).or_default().push((origine, id));
        }
    }
    Ok(sortie)
}

/// Les règlements, soldes et avoirs émis des factures client datées au plus de
/// `fin`, écrits après cette date, par facture.
async fn gestes_des_factures_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    fin: NaiveDate,
) -> Result<BTreeMap<i64, Vec<GesteApres>>, DbError> {
    let reglements = "SELECT i.id, je.id, je.entry_date, s.amount, \
                COALESCE(s.write_off_nature, '') NOT IN ('discount', 'bad_debt') \
         FROM invoice_settlements s \
         JOIN invoices i ON i.id = s.invoice_id \
         JOIN journal_entries je ON je.id = s.journal_entry_id AND je.company_id = i.company_id \
         WHERE i.company_id = ? AND i.date <= ? AND je.entry_date > ?"
        .to_string();
    let avoirs = format!(
        "SELECT i.id, je.id, je.entry_date, {}, FALSE FROM credit_notes av \
         JOIN invoices i ON i.id = av.invoice_id \
         JOIN journal_entries je ON je.id = av.journal_entry_id AND je.company_id = i.company_id \
         WHERE i.company_id = ? AND i.date <= ? AND je.entry_date > ? AND av.status = 'issued'",
        super::invoice_settlements::INVOICE_CREDITED_SUBQUERY_SQL
    );
    let mut sortie: BTreeMap<i64, Vec<GesteApres>> = BTreeMap::new();
    for sql in [reglements, avoirs] {
        let lus: Vec<(i64, i64, NaiveDate, Decimal, bool)> =
            sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str()))
                .bind(company_id)
                .bind(fin)
                .bind(fin)
                .fetch_all(&mut *conn)
                .await
                .map_err(map_db_error)?;
        for (facture, entry_id, date, montant, encaisse) in lus {
            sortie.entry(facture).or_default().push(GesteApres {
                entry_id,
                date,
                montant,
                deja: false,
                encaisse,
            });
        }
    }
    Ok(sortie)
}

/// Les familles des gestes régularisés de la société : écriture → geste, pour le geste
/// lui-même, ses régularisations, contre-passées ou non, et toute contre-passation des
/// unes et de l'autre (le formulaire, `vat_form::suivre_les_gestes`).
pub async fn familles_des_gestes_in(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<BTreeMap<i64, i64>, DbError> {
    let regularise = |e: &EcritureDeTransition| e.regularise.is_some();
    let mut familles: BTreeMap<i64, i64> = BTreeMap::new();
    for t in transitions_lues(conn, company_id, None, regularise).await? {
        for e in &t.ecritures {
            if let Some(geste) = e.regularise {
                familles.insert(e.journal_entry_id, geste);
                familles.insert(geste, geste);
            }
        }
    }
    let ids: BTreeSet<i64> = familles.keys().copied().collect();
    for (id, origine, _) in ecritures_et_contre_passations(conn, company_id, &ids).await? {
        if let Some(geste) = origine.and_then(|o| familles.get(&o).copied()) {
            familles.entry(id).or_insert(geste);
        }
    }
    Ok(familles)
}

/// Les régularisations **vivantes** des `transitions` : `(écriture, geste
/// régularisé)`, par identifiant croissant.
async fn regularisations_vivantes_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    transitions: &[TransitionLue],
) -> Result<Vec<(EcritureDeTransition, i64)>, DbError> {
    let mut liees: Vec<(EcritureDeTransition, i64)> = transitions
        .iter()
        .flat_map(|t| &t.ecritures)
        .filter_map(|e| Some((*e, e.regularise?)))
        .collect();
    if liees.is_empty() {
        return Ok(liees);
    }
    let ids: BTreeSet<i64> = liees.iter().map(|(e, _)| e.journal_entry_id).collect();
    let lues = ecritures_et_contre_passations(conn, company_id, &ids).await?;
    let contre_passees: BTreeSet<i64> = lues.iter().filter_map(|(_, r, _)| *r).collect();
    let existantes: BTreeSet<i64> = lues.iter().map(|(id, _, _)| *id).collect();
    liees.retain(|(e, _)| {
        existantes.contains(&e.journal_entry_id) && !contre_passees.contains(&e.journal_entry_id)
    });
    liees.sort_by_key(|(e, _)| e.journal_entry_id);
    // Une transition confirmée de nouveau après une restauration peut nommer les mêmes
    // écritures, numéro et date compris, qu'une trace d'avant.
    liees.dedup_by_key(|(e, _)| e.journal_entry_id);
    Ok(liees)
}

// ---------------------------------------------------------------------------
// L'annulation d'un règlement régularisé
// ---------------------------------------------------------------------------

/// Une régularisation contre-passée avec le règlement qu'elle suivait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegularisationContrePassee {
    /// L'année de la transition.
    pub year: i32,
    /// La régularisation contre-passée.
    pub journal_entry_id: i64,
    pub entry_number: i64,
    /// Sa date, celle du règlement et de la contre-passation.
    pub date: NaiveDate,
    pub reversal_journal_entry_id: i64,
}

/// Contre-passe les régularisations **vivantes** de l'écriture de règlement
/// `settlement_entry_id`, dans la transaction de l'annulation et à leur date, celle
/// du règlement : la correction du 1er janvier reste seule, comme si la transition
/// avait été confirmée à temps et la facture encore ouverte ; un règlement suivant
/// suit le mode de l'année. Le lien est celui de l'audit
/// (`entries[].regularizes`) : les autres règlements de la pièce gardent la leur ;
/// un règlement groupé en a une par facture. Tout refus (période déposée ou
/// verrouillée, exercice clos) annule le geste entier. À appeler après la
/// contre-passation du règlement, avant la revérification du compte bancaire
/// (dernière acquisition de verrou). La `version` des pièces est celle que
/// l'annulation incrémente.
pub(crate) async fn contre_passer_les_regularisations_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    settlement_entry_id: i64,
    acteur: Acteur,
) -> Result<Vec<RegularisationContrePassee>, DbError> {
    let transitions = transitions_lues(tx, company_id, None, |e| {
        e.regularise == Some(settlement_entry_id)
    })
    .await?;
    let vivantes = regularisations_vivantes_in(tx, company_id, &transitions).await?;
    let mut sortie = Vec::with_capacity(vivantes.len());
    for (e, _) in vivantes {
        let nommee = ecriture_nommee_in(tx, company_id, e.journal_entry_id)
            .await?
            .ok_or_else(|| DbError::Invariant("transition : régularisation illisible".into()))?;
        let entry_number: i64 = sqlx::query_scalar(
            "SELECT entry_number FROM journal_entries WHERE id = ? AND company_id = ?",
        )
        .bind(e.journal_entry_id)
        .bind(company_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)?;
        let inverse = super::journal_entries::reverse_regularisation_in_tx(
            tx,
            company_id,
            acteur,
            &nommee,
            settlement_entry_id,
        )
        .await?;
        sortie.push(RegularisationContrePassee {
            year: nommee.year,
            journal_entry_id: e.journal_entry_id,
            entry_number,
            date: nommee.entry_date,
            reversal_journal_entry_id: inverse.entry.id,
        });
    }
    Ok(sortie)
}

/// Ce que l'annulation d'un règlement dit à l'utilisateur de la transition de TVA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvisAnnulation {
    /// Sa régularisation a été contre-passée avec lui.
    Regularisation(RegularisationContrePassee),
    /// Elle remet de la TVA au différé après une transition reçu → convenu.
    Differe(DiffereRemis),
    /// Elle rouvre, à la fin de la première période de `year`, une part que la
    /// transition confirmée depuis n'a pas corrigée : la contre-passer en entier et la
    /// confirmer de nouveau.
    AReprendre { year: i32 },
}

/// Le code de l'avertissement d'une transition à contre-passer et confirmer de nouveau.
pub const WARNING_TRANSITION_TO_RECONFIRM: &str = "VAT_TRANSITION_TO_RECONFIRM";

/// Le code de l'avertissement d'une régularisation contre-passée avec son règlement.
pub const WARNING_REGULARIZATION_REVERSED: &str = "VAT_TRANSITION_REGULARIZATION_REVERSED";

impl AvisAnnulation {
    /// L'entrée de `warnings` : celle de [`DiffereRemis::avertissement`], ou
    /// `{ code, details { year, date, journalEntryId, entryNumber,
    /// reversalJournalEntryId } }`, ou `{ code, details { year } }`.
    pub fn avertissement(&self) -> serde_json::Value {
        match self {
            Self::Differe(d) => d.avertissement(),
            Self::Regularisation(r) => serde_json::json!({
                "code": WARNING_REGULARIZATION_REVERSED,
                "details": {
                    "year": r.year,
                    "date": r.date.to_string(),
                    "journalEntryId": r.journal_entry_id,
                    "entryNumber": r.entry_number,
                    "reversalJournalEntryId": r.reversal_journal_entry_id,
                },
            }),
            Self::AReprendre { year } => serde_json::json!({
                "code": WARNING_TRANSITION_TO_RECONFIRM,
                "details": { "year": year },
            }),
        }
    }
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
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.as_str()))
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
/// rôles, codes, groupes et bases déclarées inchangés. La seule inversion.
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
    lignes_des_lots(sens, &correction.lots, comptes)
}

/// Les lignes d'une régularisation : **l'inverse** de la correction, sur les mêmes
/// comptes, rôles et codes.
pub fn lignes_de_la_regularisation(
    sens: SensTransition,
    regularisation: &Regularisation,
    comptes: &ComptesCibles,
) -> Result<Vec<NewJournalEntryLine>, DbError> {
    let mut lignes = lignes_des_lots(sens, &regularisation.lots, comptes)?;
    inverser_lignes(&mut lignes);
    Ok(lignes)
}

/// Les lignes des `lots` d'une correction ([`lignes_de_la_correction`]).
fn lignes_des_lots(
    sens: SensTransition,
    lots: &[LotDeParts],
    comptes: &ComptesCibles,
) -> Result<Vec<NewJournalEntryLine>, DbError> {
    let mut lignes = Vec::new();
    let mut groupe: i16 = 1;
    for lot in lots {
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
    pub entry_date: NaiveDate,
    pub piece: PieceRef,
    /// L'écriture du geste régularisé.
    pub regularise: Option<i64>,
}

/// Le sens, l'année et les comptes d'une transition à écrire, et le libellé de ses
/// écritures (`libelle(pièce)`).
pub struct TransitionAEcrire<'a> {
    pub company_id: i64,
    /// L'année `N`.
    pub year: i32,
    pub sens: SensTransition,
    pub comptes: &'a ComptesCibles,
    pub acteur: Acteur,
    pub libelle: &'a (dyn Fn(&str) -> String + Sync),
}

/// Écrit la transition confirmée (AC-7 étapes 5 et 6), dans la transaction de
/// l'appelant : pour chaque pièce, **une écriture** au 1.1.N (C-3a-4), puis une par
/// **régularisation**, à la date du règlement qu'elle suit et dans l'exercice de
/// cette date ; journal OD, par `journal_entries::create_in_tx` (tous les gels,
/// contrôles de l'Epic 81) ; puis l'entrée d'audit `vat_transition.posted`
/// (`entity_id = N`, acteur clé comprise), `details` complétés des `entries[]` —
/// une régularisation y nomme l'écriture du règlement (`regularizes`). La `version`
/// de chaque pièce écrite est incrémentée (revue P1, M-1 : les chemins gardés par la
/// version la voient changer). Le premier refus annule tout (C-3a-8 : l'appelant
/// abandonne la transaction).
pub async fn ecrire_in_tx(
    tx: &mut Transaction<'_, MySql>,
    t: &TransitionAEcrire<'_>,
    corrections: &[CorrectionDePiece],
    mut details: serde_json::Value,
) -> Result<Vec<EcritureEcrite>, DbError> {
    let mut ecrites = Vec::with_capacity(corrections.len());
    for c in corrections {
        let lignes = lignes_de_la_correction(t.sens, c, t.comptes)?;
        ecrites.push(ecrire_une_in_tx(tx, t, c, premier_janvier(t.year)?, lignes, None).await?);
        for r in &c.regularisations {
            let lignes = lignes_de_la_regularisation(t.sens, r, t.comptes)?;
            ecrites.push(ecrire_une_in_tx(tx, t, c, r.date, lignes, Some(r.ecriture)).await?);
        }
        incrementer_la_version_in(tx, t.company_id, piece_ref(c.piece)).await?;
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
                        let mut v = serde_json::json!({
                            "journalEntryId": e.journal_entry_id,
                            "entryNumber": e.entry_number,
                            "entryDate": e.entry_date.to_string(),
                            "pieceKind": pt.genre.as_str(),
                            "pieceId": pt.id,
                        });
                        if let Some(geste) = e.regularise {
                            v["regularizes"] = geste.into();
                        }
                        v
                    })
                    .collect(),
            ),
        );
    }
    super::audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            t.acteur,
            // Revue P6 (L-4) : littéraux voulus — la garde `audit_label_registry`
            // lit le code d'action au site d'écriture ; égaux à
            // `ACTION_TRANSITION` et `ENTITE_TRANSITION`, que relit
            // `transitions_lues`.
            "vat_transition.posted",
            "vat_year",
            i64::from(t.year),
            Some(details),
        ),
    )
    .await?;
    Ok(ecrites)
}

/// Écrit une écriture de la transition `t` sur la pièce de `c`, à `date`, dans
/// l'exercice ouvert qui la couvre (`FISCAL_YEAR_INVALID` sinon).
async fn ecrire_une_in_tx(
    tx: &mut Transaction<'_, MySql>,
    t: &TransitionAEcrire<'_>,
    c: &CorrectionDePiece,
    date: NaiveDate,
    lignes: Vec<NewJournalEntryLine>,
    regularise: Option<i64>,
) -> Result<EcritureEcrite, DbError> {
    if lignes.iter().any(|l| l.account_id == COMPTE_NON_RESOLU) {
        return Err(DbError::Invariant(
            "transition : compte cible non résolu à l'écriture".into(),
        ));
    }
    let exercice = super::fiscal_years::find_open_covering_date(tx, t.company_id, date)
        .await?
        .ok_or(DbError::FiscalYearInvalid)?;
    let ids: Vec<i64> = lignes.iter().map(|l| l.account_id).collect();
    let ecrite = super::journal_entries::create_in_tx(
        tx,
        exercice.id,
        t.acteur,
        NewJournalEntry {
            company_id: t.company_id,
            entry_date: date,
            journal: Journal::OD,
            description: (t.libelle)(&c.label),
            project_id: None,
            lines: lignes,
        },
        true,
    )
    .await;
    let e = match ecrite {
        // Story 87-7b1 (AC-9) — le compte de TVA où la pièce tient sa part a perdu
        // son rôle : le refus nomme le compte et la pièce.
        Err(DbError::VatLineRefused(r)) if r.code == CodeRefusTva::TaxLineNotOnVatAccount => {
            let Some(id) = r.ligne.checked_sub(1).and_then(|i| ids.get(i).copied()) else {
                return Err(DbError::VatLineRefused(r));
            };
            let numeros = numeros_des_comptes(tx, t.company_id, &BTreeSet::from([id])).await?;
            return Err(DbError::VatTransitionAccountWithoutRole {
                line: r.ligne,
                account_number: numeros.get(&id).cloned().unwrap_or_default(),
                piece_label: c.label.clone(),
            });
        }
        r => r?,
    };
    Ok(EcritureEcrite {
        journal_entry_id: e.entry.id,
        entry_number: e.entry.entry_number,
        entry_date: date,
        piece: piece_ref(c.piece),
        regularise,
    })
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
        let mut q =
            sqlx::query_as::<_, (i64, String)>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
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

/// Les périodes de décompte **déposées** et non rouvertes qui contiennent une des
/// `dates`, `(premier jour, dernier jour)` par ordre croissant (blockers
/// `period_filed` et `regularization_period_filed`).
pub async fn periodes_deposees_conseil(
    conn: &mut MySqlConnection,
    company_id: i64,
    dates: &BTreeSet<NaiveDate>,
) -> Result<BTreeSet<(NaiveDate, NaiveDate)>, DbError> {
    let deposees: Vec<(NaiveDate, NaiveDate)> = sqlx::query_as(
        "SELECT period_start, period_end FROM vat_returns WHERE company_id = ? AND status = ?",
    )
    .bind(company_id)
    .bind(kesh_core::accounting::vat_returns::VatReturnStatus::Filed.as_str())
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    Ok(deposees
        .into_iter()
        .filter(|(du, au)| dates.range(*du..=*au).next().is_some())
        .collect())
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
            let mut q = sqlx::query_as::<_, (i64, Option<String>, Option<String>)>(
                sqlx::AssertSqlSafe(sql.as_str()),
            )
            .bind(company_id);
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
        let mut q = sqlx::query_as::<_, (i64, i64, String)>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(company_id);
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
        let mut q = sqlx::query_as::<_, (i64, Option<i64>)>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(company_id);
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

/// Story 87-6c — ce que l'annulation du règlement `settlement_entry_id` dit de la
/// transition : ses régularisations contre-passées (`regularisations`), puis la TVA
/// que sa contre-passation `reversal_entry_id` — et les leurs — remettent au différé
/// ([`signaler_differe_remis_in`] à la date de l'écriture de règlement, **lue en
/// base**), sinon la transition qui ne corrige pas la part rouverte des `pieces`
/// ([`transition_a_reprendre_in`]). Sans échec, comme elle : une lecture impossible
/// laisse une trace et n'avertit de rien.
pub async fn avis_de_l_annulation_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    cotes: &[Cote],
    settlement_entry_id: i64,
    pieces: &[PieceRef],
    reversal_entry_id: i64,
    regularisations: Vec<RegularisationContrePassee>,
) -> Vec<AvisAnnulation> {
    let entrees: Vec<i64> = std::iter::once(reversal_entry_id)
        .chain(regularisations.iter().map(|r| r.reversal_journal_entry_id))
        .collect();
    let date: Result<NaiveDate, sqlx::Error> = sqlx::query_scalar(
        "SELECT entry_date FROM journal_entries WHERE id = ? AND company_id = ?",
    )
    .bind(settlement_entry_id)
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await;
    let mut a_reprendre = None;
    let remis = match date {
        Ok(date) => {
            let remis = signaler_differe_remis_in(conn, company_id, cotes, &entrees, date).await;
            if remis.is_empty() {
                a_reprendre = match transition_a_reprendre_in(
                    conn,
                    company_id,
                    pieces,
                    settlement_entry_id,
                    date,
                )
                .await
                {
                    Ok(annee) => annee,
                    Err(erreur) => {
                        tracing::warn!(
                            company_id,
                            settlement_entry_id,
                            %erreur,
                            "transition à reprendre : lecture impossible, aucun avertissement"
                        );
                        None
                    }
                };
            }
            remis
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
    };
    regularisations
        .into_iter()
        .map(AvisAnnulation::Regularisation)
        .chain(remis.into_iter().map(AvisAnnulation::Differe))
        .chain(a_reprendre.map(|year| AvisAnnulation::AReprendre { year }))
        .collect()
}

/// Après l'annulation du règlement `settlement_entry_id` daté `date` : la première
/// année dont la transition active a été confirmée **après** lui, qu'il précède la fin
/// de sa première période, et dont elle ne corrige donc pas la part rouverte d'une des
/// `pieces` — codée et antérieure à l'année. Un règlement passé pendant une transition
/// de cette année contre-passée depuis est déjà compté dans la correction. Vaut aussi
/// pour un règlement postérieur daté d'un jour sans TVA par écriture : la transition
/// avait écarté sa pièce, que l'annulation rend corrigible. Pas d'avis pour une facture
/// qu'un autre règlement, solde ou avoir d'un tel jour écarte encore : confirmer de
/// nouveau n'y changerait rien.
async fn transition_a_reprendre_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    pieces: &[PieceRef],
    settlement_entry_id: i64,
    date: NaiveDate,
) -> Result<Option<i32>, DbError> {
    use chrono::Datelike;

    let hors_methode = !super::vat_settings::tva_par_ecriture_on(conn, company_id, date).await?;
    let transitions = transitions_lues(conn, company_id, None, |_| true).await?;
    let annees: BTreeSet<i32> = transitions
        .iter()
        .filter_map(|t| i32::try_from(t.year).ok())
        .filter(|y| hors_methode || *y >= date.year())
        .collect();
    if annees.is_empty() {
        return Ok(None);
    }
    let (_, reglees) = super::vat_settings::load_for_company_on(conn, company_id).await?;
    for annee in annees {
        let fin = reglees
            .iter()
            .find(|a| i32::from(a.year) == annee)
            .and_then(|a| a.reglage())
            .and_then(|r| vat_form::periode(annee, r.periodicity, 1))
            .map(|p| p.au);
        let Some(fin) = fin.filter(|fin| hors_methode || date <= *fin) else {
            continue;
        };
        let premiere = transition_active_in(conn, company_id, annee)
            .await?
            .and_then(|t| t.entries.iter().map(|e| e.journal_entry_id).min());
        if premiere.is_none_or(|e| e < settlement_entry_id) {
            continue;
        }
        let intervalles =
            transitions_contre_passees_in(conn, company_id, i64::from(annee), &transitions).await?;
        for piece in pieces {
            let deja = |ecriture: i64| {
                intervalles
                    .get(piece)
                    .is_some_and(|v| v.iter().any(|(a, b)| (*a..*b).contains(&ecriture)))
            };
            if deja(settlement_entry_id) {
                continue;
            }
            let (table, colonne) = match piece {
                PieceRef::Invoice(_) => ("invoices", "journal_entry_id"),
                PieceRef::SupplierInvoice(_) => ("supplier_invoices", "purchase_journal_entry_id"),
            };
            let codee: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT COUNT(*) FROM {table} p \
                 JOIN journal_entries je ON je.id = p.{colonne} AND je.company_id = p.company_id \
                 JOIN journal_entry_lines jel ON jel.entry_id = je.id AND jel.vat_code_id IS NOT NULL \
                 WHERE p.id = ? AND p.company_id = ? AND je.entry_date < ?"
            )))
            .bind(piece.id())
            .bind(company_id)
            .bind(premier_janvier(annee)?)
            .fetch_one(&mut *conn)
            .await
            .map_err(map_db_error)?;
            if codee == 0 {
                continue;
            }
            let mut ecartee = false;
            if let PieceRef::Invoice(id) = piece {
                let gestes = gestes_des_factures_in(conn, company_id, fin).await?;
                for g in gestes.get(id).into_iter().flatten() {
                    ecartee |= !deja(g.entry_id)
                        && !super::vat_settings::tva_par_ecriture_on(conn, company_id, g.date)
                            .await?;
                }
            }
            if !ecartee {
                return Ok(Some(annee));
            }
        }
    }
    Ok(None)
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
    entrees: &[i64],
    date: NaiveDate,
) -> Vec<DiffereRemis> {
    match differe_remis_apres_transition_in(conn, company_id, cotes, entrees, date).await {
        Ok(remis) => remis,
        Err(erreur) => {
            tracing::warn!(
                company_id,
                ?entrees,
                %erreur,
                "TVA portée au différé après une transition : lecture impossible, aucun avertissement"
            );
            Vec::new()
        }
    }
}

/// Story 87-6a1 (revue P1, M-3) — après l'annulation d'un règlement daté
/// `settled_on`, dont `entrees` sont la contre-passation et celles de ses régularisations (ou, revue P2,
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
    entrees: &[i64],
    settled_on: NaiveDate,
) -> Result<Vec<DiffereRemis>, DbError> {
    use chrono::Datelike;
    use kesh_core::accounting::vat_mode_transition::sens_de_la_transition;

    let annees: BTreeSet<i32> = transitions_nommees(conn, company_id, None)
        .await?
        .iter()
        .filter_map(|t| i32::try_from(t.year).ok())
        .filter(|y| *y > settled_on.year())
        .collect();
    if annees.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT a.role, jel.debit, jel.credit FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         JOIN accounts a ON a.id = jel.account_id AND a.company_id = je.company_id \
         WHERE je.company_id = ? AND jel.vat_role = 'tax_deferred' AND je.id IN ({})",
        vec!["?"; entrees.len()].join(", ")
    );
    let mut q =
        sqlx::query_as::<_, (Option<String>, Decimal, Decimal)>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(company_id);
    for e in entrees {
        q = q.bind(*e);
    }
    let lignes = q.fetch_all(&mut *conn).await.map_err(map_db_error)?;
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
    let mut q =
        sqlx::query_as::<_, (i64, i64, i64, Decimal, Decimal)>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(company_id);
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
        let mut q =
            sqlx::query_as::<_, (i64, NaiveDate, Option<i64>)>(sqlx::AssertSqlSafe(sql.as_str()))
                .bind(company_id);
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
        let mut q = sqlx::query_as::<_, (i64, Decimal, bool)>(sqlx::AssertSqlSafe(sql.as_str()))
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
        let mut q = sqlx::query_as::<_, (i64, bool, bool)>(sqlx::AssertSqlSafe(sql.as_str()))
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
            regularisations: Vec::new(),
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
        let janvier = premier_janvier(2027).unwrap();
        let d = serde_json::json!({ "entries": [
            { "journalEntryId": 7, "pieceKind": "invoice", "pieceId": 3 },
            { "journalEntryId": 8, "pieceKind": "supplierInvoice", "pieceId": 4,
              "regularizes": 7, "entryNumber": 12, "entryDate": "2027-01-01" },
            { "journalEntryId": 9, "pieceKind": "x", "pieceId": 4 },
        ]});
        assert_eq!(
            ecritures_des_details(&d, 2027),
            vec![
                EcritureDeTransition {
                    journal_entry_id: 7,
                    piece: PieceRef::Invoice(3),
                    regularise: None,
                    preuve: Preuve::PremierJanvier(janvier),
                },
                EcritureDeTransition {
                    journal_entry_id: 8,
                    piece: PieceRef::SupplierInvoice(4),
                    regularise: Some(7),
                    preuve: Preuve::Ecrite(12, janvier),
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
