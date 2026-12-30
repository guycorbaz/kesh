//! La dette (ou la créance) envers l'administration fiscale qu'un paiement
//! bancaire peut solder — Story tva4b-4 (Epic TVA-4b, #397) ; l'acompte, Story
//! 87-5a.
//!
//! **Une cible générique** : [`VatLiabilityTarget`] énumère ce qu'un débit (un
//! paiement) ou un crédit (un remboursement) peut solder : un décompte de TVA
//! déposé ([`VatLiabilityTarget::Return`]) ou un acompte du décompte annuel
//! ([`VatLiabilityTarget::Instalment`], table `vat_instalments`, colonne
//! `payment_entry_id`, Story 87-5a) — aucune route neuve.
//!
//! **Exhaustivité tenue par le compilateur** : les trois fonctions qui
//! reçoivent une cible ([`lock_payable_in_tx`], [`mark_paid_in_tx`],
//! [`clear_payment_in_tx`]) font un `match` exhaustif sans bras `_` sur elle ;
//! les deux qui n'en reçoivent pas ([`find_payable`], [`find_by_payment_entry`])
//! parcourent [`VatLiabilityKind::ALL`] et font, par sorte, un `match` exhaustif.
//! Qu'une sorte ajoutée figure aussi dans `ALL`, le compilateur ne le voit pas :
//! un test de lecture des sources le garde (`vat_liabilities_repository.rs`,
//! T-33). Sans cela, un paiement d'acompte accepté dont l'annulation du
//! rapprochement ne retirerait pas `payment_entry_id` — le **paiement orphelin**
//! — deviendrait possible en silence.
//!
//! **Multi-société** : toute lecture et toute écriture portent `company_id` ;
//! une cible d'une autre société est indiscernable d'une cible absente.
//!
//! **Écrivains de `payment_entry_id`** (inventaire clos C-1-18 du doc-comment de
//! [`super::vat_returns`], et inventaire de l'AC-16, `vat_payment_inventory.rs`) :
//! [`mark_paid_in_tx`] et [`clear_payment_in_tx`], et eux seuls.
//!
//! **Audit** : les deux constructeurs de traces ([`VatLiabilityTarget::paid_audit_entry`],
//! [`VatLiabilityTarget::payment_cancelled_audit_entry`]) sont le **seul** site
//! de construction des traces du paiement ; ils vivent ici, à côté des `match`
//! qui écrivent les codes en littéraux (C-4-16 ; inventaire `SITES_INDIRECTS` de
//! `audit_label_registry.rs`).

use chrono::NaiveDate;
use kesh_core::accounting::vat_returns::{VatReturnKind, VatReturnStatus};
use kesh_core::accounting::vat_settings::VatPeriodicity;
use rust_decimal::Decimal;
use sqlx::{MySql, MySqlConnection, Transaction};

use crate::entities::audit_log::NewAuditLogEntry;
use crate::entities::vat_instalment::VatInstalmentRecord;
use crate::entities::vat_return::VatReturnRecord;
use crate::errors::{DbError, map_db_error};
use crate::repositories::bank_accounts::acquire_company_sentinel_lock;
use crate::repositories::journal_entries::Lecture;
use crate::repositories::vat_instalments;
use crate::repositories::vat_returns::{self, COLONNES};

/// Le nombre maximal de cibles payables lues par [`find_payable`] (C-4-9) :
/// les plus récentes (`period_end` décroissant, puis identifiant décroissant).
/// Angle mort : une cible plus ancienne n'est pas proposée (acceptation directe
/// possible par l'API ; complément par une écriture ordinaire).
pub const VAT_PAYABLE_LIMIT: i64 = 200;

/// Ce qu'un paiement à l'administration fiscale (ou un remboursement) peut
/// solder : un décompte déposé, ou un acompte (Story 87-5a, table
/// `vat_instalments`, colonne `payment_entry_id`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VatLiabilityTarget {
    /// Un décompte de TVA déposé.
    Return { vat_return_id: i64 },
    /// Un acompte du décompte annuel (Story 87-5a).
    Instalment { vat_instalment_id: i64 },
}

/// Les **sortes** de cible, que parcourent les fonctions qui ne reçoivent pas
/// de cible (C-4-15). Une variante ajoutée ici doit l'être aussi à
/// [`Self::ALL`] (test de lecture des sources, T-33).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VatLiabilityKind {
    /// Les décomptes de TVA (`vat_returns`).
    Return,
    /// Les acomptes (`vat_instalments`, Story 87-5a).
    Instalment,
}

impl VatLiabilityKind {
    /// Toutes les sortes de cible, sur le patron d'`AccountRole::ALL` — dans
    /// l'ordre des verrous (rang 4 puis 4 bis), que suit
    /// [`find_by_payment_entry`].
    pub const ALL: [VatLiabilityKind; 2] = [VatLiabilityKind::Return, VatLiabilityKind::Instalment];
}

impl VatLiabilityTarget {
    /// L'identifiant de la ligne visée.
    pub fn id(self) -> i64 {
        match self {
            Self::Return { vat_return_id } => vat_return_id,
            Self::Instalment { vat_instalment_id } => vat_instalment_id,
        }
    }

    /// La valeur de `kind` de la forme JSON `{ kind, id }` (AC-2).
    pub fn code(self) -> &'static str {
        match self {
            Self::Return { .. } => "vat_return",
            Self::Instalment { .. } => "vat_instalment",
        }
    }

    /// Le type d'entité des traces d'audit du paiement.
    pub fn entity_type(self) -> &'static str {
        match self {
            Self::Return { .. } => "vat_return",
            Self::Instalment { .. } => "vat_instalment",
        }
    }

    /// L'action d'audit de l'acceptation du paiement.
    pub fn paid_action(self) -> &'static str {
        match self {
            Self::Return { .. } => "vat_return.paid",
            Self::Instalment { .. } => "vat_instalment.paid",
        }
    }

    /// L'action d'audit de l'annulation du rapprochement du paiement.
    pub fn payment_cancelled_action(self) -> &'static str {
        match self {
            Self::Return { .. } => "vat_return.payment_cancelled",
            Self::Instalment { .. } => "vat_instalment.payment_cancelled",
        }
    }

    /// La trace de l'acceptation du paiement (AC-11) — **seul** site de
    /// construction de cette trace.
    pub fn paid_audit_entry(
        self,
        user_id: i64,
        api_key_id: Option<i64>,
        details: serde_json::Value,
    ) -> NewAuditLogEntry {
        NewAuditLogEntry::for_actor(
            user_id,
            api_key_id,
            self.paid_action(),
            self.entity_type(),
            self.id(),
            Some(details),
        )
    }

    /// La trace de l'annulation du rapprochement du paiement (AC-14) — **seul**
    /// site de construction de cette trace.
    pub fn payment_cancelled_audit_entry(
        self,
        user_id: i64,
        api_key_id: Option<i64>,
        details: serde_json::Value,
    ) -> NewAuditLogEntry {
        NewAuditLogEntry::for_actor(
            user_id,
            api_key_id,
            self.payment_cancelled_action(),
            self.entity_type(),
            self.id(),
            Some(details),
        )
    }
}

/// Les faits d'affichage d'une cible payable, propres à sa sorte.
#[derive(Debug, Clone, PartialEq)]
pub enum PayableFacts {
    /// Un décompte de TVA.
    Return {
        year: i16,
        period: i16,
        periodicity: VatPeriodicity,
        kind: VatReturnKind,
        revision: i32,
        period_start: NaiveDate,
        period_end: NaiveDate,
        status: VatReturnStatus,
        /// Story tva4b-6 (revue de code P1 puis P2, Q-0-5, M1) — **cette
        /// version** attend-elle sa comptabilisation, le geste lui étant ouvert
        /// ([`VatReturnRecord::settlement_pending`] : déposée, méthode servie,
        /// sans écriture de décompte) ? Un décompte payable non comptabilisé
        /// reste payable (aucun refus) ; l'écran ne l'avertit que dans ce cas.
        settlement_pending: bool,
    },
    /// Un acompte du décompte annuel (Story 87-5a).
    Instalment {
        year: i16,
        sequence: i8,
        due_date: NaiveDate,
    },
}

/// Une cible payable : ce que la note des propositions lit (AC-4).
#[derive(Debug, Clone, PartialEq)]
pub struct PayableVatLiability {
    pub target: VatLiabilityTarget,
    /// La référence RF confirmée, normalisée ; **facultative** (un
    /// remboursement n'en porte pas, tva4b-3 Q-3-3).
    pub rf_reference: Option<String>,
    /// Le montant confirmé, signé : dû positif, remboursement négatif ; jamais
    /// nul.
    pub amount_due: Decimal,
    pub facts: PayableFacts,
}

impl PayableVatLiability {
    /// La clé de départage de la note (AC-4 (5), C-4-6) : pour un décompte,
    /// `(period_end, revision, vat_return_id)` ; pour un acompte (Story 87-5a),
    /// `(due_date, 0, vat_instalment_id)` — le plus ancien d'abord.
    pub fn cle_de_tri(&self) -> (NaiveDate, i32, i64) {
        match &self.facts {
            PayableFacts::Return {
                period_end,
                revision,
                ..
            } => (*period_end, *revision, self.target.id()),
            PayableFacts::Instalment { due_date, .. } => (*due_date, 0, self.target.id()),
        }
    }
}

/// Pourquoi un décompte verrouillé n'est pas payable (AC-8.3), dans l'ordre où
/// [`lock_payable_in_tx`] les contrôle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VatReturnRefusal {
    /// Introuvable, ou d'une autre société (indiscernables).
    NotFound,
    /// Un brouillon.
    NotFiled,
    /// Le montant à payer n'est pas confirmé.
    AmountNotConfirmed,
    /// Le montant confirmé est nul.
    NothingDue,
    /// Déjà payé (un paiement rapproché).
    Paid { payment_entry_id: i64 },
}

/// Pourquoi un acompte verrouillé n'est pas payable (Story 87-5a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VatInstalmentRefusal {
    /// Introuvable, ou d'une autre société (indiscernables).
    NotFound,
    /// Déjà payé (un paiement rapproché).
    Paid { payment_entry_id: i64 },
}

/// Pourquoi une cible verrouillée n'est pas payable, **par sorte** : un refus
/// porte sa cible, et un refus de décompte n'est pas constructible pour un
/// acompte (C-5a-22). Les codes sont écrits par l'appelant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VatLiabilityRefusal {
    /// Le refus d'un décompte.
    Return {
        vat_return_id: i64,
        refusal: VatReturnRefusal,
    },
    /// Le refus d'un acompte.
    Instalment {
        vat_instalment_id: i64,
        refusal: VatInstalmentRefusal,
    },
}

/// La cible payable d'un décompte, ou le refus — pure, sur la ligne lue.
fn eligibilite(
    v: &VatReturnRecord,
) -> Result<Result<PayableVatLiability, VatReturnRefusal>, DbError> {
    let status = v.status()?;
    if status == VatReturnStatus::Draft {
        return Ok(Err(VatReturnRefusal::NotFiled));
    }
    let Some(amount_due) = v.amount_due else {
        return Ok(Err(VatReturnRefusal::AmountNotConfirmed));
    };
    if amount_due.is_zero() {
        return Ok(Err(VatReturnRefusal::NothingDue));
    }
    if let Some(payment_entry_id) = v.payment_entry_id {
        return Ok(Err(VatReturnRefusal::Paid { payment_entry_id }));
    }
    Ok(Ok(PayableVatLiability {
        target: VatLiabilityTarget::Return {
            vat_return_id: v.id,
        },
        rf_reference: v.rf_reference.clone(),
        amount_due,
        facts: faits_du_decompte(v)?,
    }))
}

/// Les faits d'affichage d'un décompte ; une énumération inconnue est un
/// [`DbError::Invariant`].
fn faits_du_decompte(v: &VatReturnRecord) -> Result<PayableFacts, DbError> {
    Ok(PayableFacts::Return {
        year: v.year,
        period: v.period,
        periodicity: v.periodicity()?,
        kind: v.kind()?,
        revision: v.revision,
        period_start: v.period_start,
        period_end: v.period_end,
        status: v.status()?,
        settlement_pending: v.settlement_pending()?,
    })
}

/// Les faits d'affichage d'un acompte (Story 87-5a).
fn faits_de_l_acompte(a: &VatInstalmentRecord) -> PayableFacts {
    PayableFacts::Instalment {
        year: a.year,
        sequence: a.sequence,
        due_date: a.due_date,
    }
}

/// La cible payable d'un acompte, ou le refus — pure, sur la ligne lue. Le
/// montant d'un acompte est toujours positif : un paiement à l'AFC.
fn eligibilite_de_l_acompte(
    a: &VatInstalmentRecord,
) -> Result<PayableVatLiability, VatInstalmentRefusal> {
    if let Some(payment_entry_id) = a.payment_entry_id {
        return Err(VatInstalmentRefusal::Paid { payment_entry_id });
    }
    Ok(PayableVatLiability {
        target: VatLiabilityTarget::Instalment {
            vat_instalment_id: a.id,
        },
        rf_reference: a.rf_reference.clone(),
        amount_due: a.amount,
        facts: faits_de_l_acompte(a),
    })
}

/// La clé de la fusion des sortes (tri **décroissant**) : la date, puis la
/// sorte, puis l'identifiant.
fn cle_de_fusion(p: &PayableVatLiability) -> (NaiveDate, u8, i64) {
    (date_de_fusion(p), rang_de_sorte(p.target), p.target.id())
}

/// Le rang d'une sorte dans la fusion (à date égale, les décomptes avant les
/// acomptes : tri décroissant).
fn rang_de_sorte(t: VatLiabilityTarget) -> u8 {
    match t {
        VatLiabilityTarget::Instalment { .. } => 0,
        VatLiabilityTarget::Return { .. } => 1,
    }
}

/// La date de tri d'une cible payable (fusion des sortes, C-5a-9) :
/// `period_end` d'un décompte, `due_date` d'un acompte.
fn date_de_fusion(p: &PayableVatLiability) -> NaiveDate {
    match &p.facts {
        PayableFacts::Return { period_end, .. } => *period_end,
        PayableFacts::Instalment { due_date, .. } => *due_date,
    }
}

/// Les faits d'affichage de la cible `target` (vue et réponse de l'annulation
/// d'un rapprochement, AC-15), par une lecture **ordinaire** dans la
/// connexion de l'appelant ; `None` si elle n'existe pas pour cette société.
pub async fn facts_of(
    conn: &mut MySqlConnection,
    company_id: i64,
    target: VatLiabilityTarget,
) -> Result<Option<PayableFacts>, DbError> {
    match target {
        VatLiabilityTarget::Return { vat_return_id } => {
            let v = sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
                "SELECT {COLONNES} FROM vat_returns WHERE id = ? AND company_id = ?"
            )))
            .bind(vat_return_id)
            .bind(company_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_db_error)?;
            v.as_ref().map(faits_du_decompte).transpose()
        }
        VatLiabilityTarget::Instalment { vat_instalment_id } => {
            // Requête directe sur la connexion (et non `find_by_id`, générique
            // sur `Acquire` : le futur ne serait plus `Send` pour toute durée).
            let a = sqlx::query_as::<_, VatInstalmentRecord>(sqlx::AssertSqlSafe(format!(
                "SELECT {} FROM vat_instalments WHERE id = ? AND company_id = ?",
                vat_instalments::COLONNES
            )))
            .bind(vat_instalment_id)
            .bind(company_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_db_error)?;
            Ok(a.as_ref().map(faits_de_l_acompte))
        }
    }
}

/// Les cibles payables de la société (AC-3) — lecture **ordinaire**, une fois
/// par requête : un décompte non brouillon (déposé, rouvert ou remplacé, C-4-1),
/// au montant confirmé non nul, non payé ; un acompte non payé (Story 87-5a).
/// La référence RF est facultative (C-4-14). Chaque sorte rend au plus
/// [`VAT_PAYABLE_LIMIT`] lignes, les plus récentes ; les deux listes se
/// fusionnent par date décroissante (`period_end`, `due_date`) puis
/// identifiant décroissant, et se tronquent à la même borne (C-5a-9).
pub async fn find_payable(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<Vec<PayableVatLiability>, DbError> {
    let mut out = Vec::new();
    for sorte in VatLiabilityKind::ALL {
        match sorte {
            VatLiabilityKind::Return => {
                let lignes = sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
                    "SELECT {COLONNES} FROM vat_returns \
                     WHERE company_id = ? AND status <> ? AND amount_due IS NOT NULL \
                     AND amount_due <> 0 AND payment_entry_id IS NULL \
                     ORDER BY period_end DESC, id DESC LIMIT ?"
                )))
                .bind(company_id)
                .bind(VatReturnStatus::Draft.as_str())
                .bind(VAT_PAYABLE_LIMIT)
                .fetch_all(&mut *conn)
                .await
                .map_err(map_db_error)?;
                for v in &lignes {
                    match eligibilite(v)? {
                        Ok(p) => out.push(p),
                        // Le filtre SQL est celui de l'éligibilité : un refus
                        // ici est un invariant rompu.
                        Err(r) => {
                            return Err(DbError::Invariant(format!(
                                "décompte {} lu payable puis refusé : {r:?}",
                                v.id
                            )));
                        }
                    }
                }
            }
            VatLiabilityKind::Instalment => {
                let lignes =
                    sqlx::query_as::<_, VatInstalmentRecord>(sqlx::AssertSqlSafe(format!(
                        "SELECT {} FROM vat_instalments \
                     WHERE company_id = ? AND payment_entry_id IS NULL \
                     ORDER BY due_date DESC, id DESC LIMIT ?",
                        vat_instalments::COLONNES
                    )))
                    .bind(company_id)
                    .bind(VAT_PAYABLE_LIMIT)
                    .fetch_all(&mut *conn)
                    .await
                    .map_err(map_db_error)?;
                for a in &lignes {
                    match eligibilite_de_l_acompte(a) {
                        Ok(p) => out.push(p),
                        Err(r) => {
                            return Err(DbError::Invariant(format!(
                                "acompte {} lu payable puis refusé : {r:?}",
                                a.id
                            )));
                        }
                    }
                }
            }
        }
    }
    // Fusion des sortes (C-5a-9) : date décroissante, puis la sorte, puis
    // l'identifiant — deux identifiants de tables différentes ne se comparent
    // pas entre eux (revue de code P1 de 87-5a, L-9) : la troncature reste
    // déterministe à date égale.
    out.sort_by_key(|p| std::cmp::Reverse(cle_de_fusion(p)));
    out.truncate(usize::try_from(VAT_PAYABLE_LIMIT).unwrap_or(usize::MAX));
    Ok(out)
}

/// Verrouille la cible dans l'ordre des verrous des décomptes (AC-8.3) puis
/// juge son éligibilité sur la ligne verrouillée : pour un décompte,
/// [`vat_returns::lock_for_payment_in_tx`] (sentinelle, `vat_years`, exercice
/// de la date du paiement, versions de la période) ; pour un acompte (Story
/// 87-5a), sentinelle (rang 1), exercice couvrant la date du paiement (rang 3,
/// [`vat_returns::verrouiller_exercices_du_paiement`]) puis la ligne
/// `vat_instalments` (rang 4 bis) — le rang 2 (`vat_years`) est sauté : un
/// acompte ne dépend d'aucune ligne de l'année de TVA, qui peut ne pas exister.
/// Toutes les lectures sont verrouillantes.
pub async fn lock_payable_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    target: VatLiabilityTarget,
    payment_date: NaiveDate,
) -> Result<Result<PayableVatLiability, VatLiabilityRefusal>, DbError> {
    match target {
        VatLiabilityTarget::Return { vat_return_id } => {
            let refus = |refusal| VatLiabilityRefusal::Return {
                vat_return_id,
                refusal,
            };
            match vat_returns::lock_for_payment_in_tx(tx, company_id, vat_return_id, payment_date)
                .await
            {
                Ok(v) => Ok(eligibilite(&v)?.map_err(refus)),
                Err(DbError::NotFound) => Ok(Err(refus(VatReturnRefusal::NotFound))),
                Err(e) => Err(e),
            }
        }
        VatLiabilityTarget::Instalment { vat_instalment_id } => {
            let refus = |refusal| VatLiabilityRefusal::Instalment {
                vat_instalment_id,
                refusal,
            };
            acquire_company_sentinel_lock(tx, company_id).await?;
            vat_returns::verrouiller_exercices_du_paiement(
                tx,
                company_id,
                payment_date,
                payment_date,
            )
            .await?;
            let ligne = sqlx::query_as::<_, VatInstalmentRecord>(sqlx::AssertSqlSafe(format!(
                "SELECT {} FROM vat_instalments WHERE id = ? AND company_id = ? FOR UPDATE",
                vat_instalments::COLONNES
            )))
            .bind(vat_instalment_id)
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;
            Ok(match ligne {
                None => Err(refus(VatInstalmentRefusal::NotFound)),
                Some(a) => eligibilite_de_l_acompte(&a).map_err(refus),
            })
        }
    }
}

/// Marque la cible payée par l'écriture `payment_entry_id` (AC-8.10) —
/// **seule** écriture qui pose `payment_entry_id`, `version + 1`. Gardée par
/// `payment_entry_id IS NULL` et un statut autre que `draft` : une ligne
/// attendue, sinon [`DbError::Invariant`] (les refus d'état sont rendus par
/// [`lock_payable_in_tx`], sous les mêmes verrous, avant l'appel).
pub async fn mark_paid_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    target: VatLiabilityTarget,
    payment_entry_id: i64,
) -> Result<(), DbError> {
    match target {
        VatLiabilityTarget::Return { vat_return_id } => {
            let r = sqlx::query(
                "UPDATE vat_returns SET payment_entry_id = ?, version = version + 1 \
                 WHERE id = ? AND company_id = ? AND payment_entry_id IS NULL AND status <> ?",
            )
            .bind(payment_entry_id)
            .bind(vat_return_id)
            .bind(company_id)
            .bind(VatReturnStatus::Draft.as_str())
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?;
            if r.rows_affected() != 1 {
                return Err(DbError::Invariant(format!(
                    "décompte {vat_return_id} : paiement non posé (payé, brouillon ou absent)"
                )));
            }
            Ok(())
        }
        VatLiabilityTarget::Instalment { vat_instalment_id } => {
            let r = sqlx::query(
                "UPDATE vat_instalments SET payment_entry_id = ?, version = version + 1 \
                 WHERE id = ? AND company_id = ? AND payment_entry_id IS NULL",
            )
            .bind(payment_entry_id)
            .bind(vat_instalment_id)
            .bind(company_id)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?;
            if r.rows_affected() != 1 {
                return Err(DbError::Invariant(format!(
                    "acompte {vat_instalment_id} : paiement non posé (payé ou absent)"
                )));
            }
            Ok(())
        }
    }
}

/// La lecture de la cible que paie une écriture, toujours **ordinaire** —
/// publique pour le test de son plan (`EXPLAIN`, T-32 (a)).
///
/// ⚠️ **Le plan doit passer par l'index `idx_vat_returns_payment_entry`**
/// (`payment_entry_id`, `company_id`) : un parcours par
/// `idx_vat_returns_company_status_period` lirait tous les décomptes déposés de
/// la société à chaque annulation d'une écriture propre (et, en forme
/// verrouillante, les verrouillerait tous).
pub const VAT_RETURN_BY_PAYMENT_ENTRY_SQL: &str =
    "SELECT id FROM vat_returns WHERE company_id = ? AND payment_entry_id = ?";

/// Le verrou de la ligne trouvée par [`VAT_RETURN_BY_PAYMENT_ENTRY_SQL`], par
/// sa clé primaire, gardé par le paiement lu (revue de code P1, L5).
const VAT_RETURN_PAYMENT_LOCK_SQL: &str = "SELECT id FROM vat_returns \
     WHERE id = ? AND company_id = ? AND payment_entry_id = ? FOR UPDATE";

/// La lecture de l'acompte que paie une écriture, toujours **ordinaire**,
/// jamais `FOR UPDATE` (Story 87-5a, AC-12) — publique pour le test de son plan
/// (`EXPLAIN`, T-32) : **l'index `uq_vat_instalments_payment_entry`**, une
/// ligne au plus ; un parcours de `idx_vat_instalments_company_due` lirait tous
/// les acomptes de la société à chaque annulation d'une écriture propre.
pub const VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL: &str =
    "SELECT id FROM vat_instalments WHERE company_id = ? AND payment_entry_id = ?";

/// Le verrou de l'acompte trouvé par [`VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL`],
/// par sa clé primaire, gardé par le paiement lu.
const VAT_INSTALMENT_PAYMENT_LOCK_SQL: &str = "SELECT id FROM vat_instalments \
     WHERE id = ? AND company_id = ? AND payment_entry_id = ? FOR UPDATE";

/// La cible que paie l'écriture `entry_id`, ou `None` (AC-13) — lecture
/// ordinaire ([`Lecture::Conseil`]) ou verrouillante ([`Lecture::Verrouillante`]).
///
/// **Forme verrouillante** (revue de code P1, L5) : lecture ordinaire d'abord,
/// puis `FOR UPDATE` de la **seule ligne trouvée**, par sa clé primaire — une
/// écriture propre ordinaire, qui ne paie rien, ne pose donc aucun verrou
/// d'intervalle sur l'index de `payment_entry_id`.
/// **Précondition** : **si une cible existe**, l'appelant tient la **sentinelle
/// de la société** ([`super::bank_accounts::acquire_company_sentinel_lock`]),
/// et la lecture est la première lecture ordinaire de sa transaction ; sans
/// sentinelle (annulation ordinaire, revue de code P3, L4), la lecture ne peut
/// rien trouver (voir ci-dessous) et une cible trouvée est une précondition
/// rompue. Les deux seuls écrivains de
/// `payment_entry_id` ([`mark_paid_in_tx`], [`clear_payment_in_tx`]) la tiennent
/// aussi : entre la lecture et le verrou, aucun paiement ne se pose ni ne se
/// retire, et la vue, née après la sentinelle, voit tout ce qui a été validé
/// avant — aucune course ne s'ouvre. Une ligne trouvée que le verrou ne
/// retrouve plus signale une précondition rompue : [`DbError::Invariant`].
/// *(Revue de code P2, M1.)* Seul appelant verrouillant,
/// `reconciliation_cancel::cancel_in_tx` ne tient la sentinelle que si la
/// lecture faite hors de sa transaction a vu une cible (ou ne nomme plus
/// l'écriture tenue) ; sinon la lecture ne peut rien trouver — un paiement ne
/// se pose que dans la transaction qui crée son écriture — et une cible
/// trouvée sans sentinelle y arrête le geste.
pub async fn find_by_payment_entry(
    conn: &mut MySqlConnection,
    company_id: i64,
    entry_id: i64,
    lecture: Lecture,
) -> Result<Option<VatLiabilityTarget>, DbError> {
    for sorte in VatLiabilityKind::ALL {
        match sorte {
            VatLiabilityKind::Return => {
                let ids: Vec<i64> = sqlx::query_scalar(VAT_RETURN_BY_PAYMENT_ENTRY_SQL)
                    .bind(company_id)
                    .bind(entry_id)
                    .fetch_all(&mut *conn)
                    .await
                    .map_err(map_db_error)?;
                match ids.as_slice() {
                    [] => {}
                    [vat_return_id] => {
                        if lecture == Lecture::Verrouillante {
                            let tenue: Option<i64> =
                                sqlx::query_scalar(VAT_RETURN_PAYMENT_LOCK_SQL)
                                    .bind(vat_return_id)
                                    .bind(company_id)
                                    .bind(entry_id)
                                    .fetch_optional(&mut *conn)
                                    .await
                                    .map_err(map_db_error)?;
                            if tenue.is_none() {
                                return Err(DbError::Invariant(format!(
                                    "décompte {vat_return_id} : paiement {entry_id} retiré \
                                     entre la lecture et le verrou (sentinelle non tenue ?)"
                                )));
                            }
                        }
                        return Ok(Some(VatLiabilityTarget::Return {
                            vat_return_id: *vat_return_id,
                        }));
                    }
                    _ => {
                        return Err(DbError::Invariant(format!(
                            "l'écriture {entry_id} paie plusieurs décomptes"
                        )));
                    }
                }
            }
            // Story 87-5a : au plus un acompte par écriture
            // (`uq_vat_instalments_payment_entry`). Entre les sortes, aucune
            // contrainte : l'exclusion tient à la construction (une écriture
            // de paiement naît dans l'acceptation qui la pose sur une seule
            // cible, par `mark_paid_in_tx` gardé par `payment_entry_id IS
            // NULL`, sous la sentinelle) ; non contrôlée par une seconde
            // lecture. Même patron que les décomptes : lecture ordinaire, puis
            // verrou de la ligne trouvée par sa clé primaire.
            VatLiabilityKind::Instalment => {
                let id: Option<i64> = sqlx::query_scalar(VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL)
                    .bind(company_id)
                    .bind(entry_id)
                    .fetch_optional(&mut *conn)
                    .await
                    .map_err(map_db_error)?;
                if let Some(vat_instalment_id) = id {
                    if lecture == Lecture::Verrouillante {
                        let tenue: Option<i64> =
                            sqlx::query_scalar(VAT_INSTALMENT_PAYMENT_LOCK_SQL)
                                .bind(vat_instalment_id)
                                .bind(company_id)
                                .bind(entry_id)
                                .fetch_optional(&mut *conn)
                                .await
                                .map_err(map_db_error)?;
                        if tenue.is_none() {
                            return Err(DbError::Invariant(format!(
                                "acompte {vat_instalment_id} : paiement {entry_id} retiré \
                                 entre la lecture et le verrou (sentinelle non tenue ?)"
                            )));
                        }
                    }
                    return Ok(Some(VatLiabilityTarget::Instalment { vat_instalment_id }));
                }
            }
        }
    }
    Ok(None)
}

/// Retire le paiement `payment_entry_id` de la cible, à l'annulation du
/// rapprochement (AC-14) — **seule** écriture qui remet `payment_entry_id` à
/// `NULL`, `version + 1`, gardée par l'écriture retirée : une ligne attendue,
/// sinon [`DbError::Invariant`]. La ligne est déjà tenue (lecture verrouillante
/// de la précision) : aucun verrou neuf.
pub async fn clear_payment_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    target: VatLiabilityTarget,
    payment_entry_id: i64,
) -> Result<(), DbError> {
    match target {
        VatLiabilityTarget::Return { vat_return_id } => {
            let r = sqlx::query(
                "UPDATE vat_returns SET payment_entry_id = NULL, version = version + 1 \
                 WHERE id = ? AND company_id = ? AND payment_entry_id = ?",
            )
            .bind(vat_return_id)
            .bind(company_id)
            .bind(payment_entry_id)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?;
            if r.rows_affected() != 1 {
                return Err(DbError::Invariant(format!(
                    "décompte {vat_return_id} : paiement {payment_entry_id} non retiré"
                )));
            }
            Ok(())
        }
        VatLiabilityTarget::Instalment { vat_instalment_id } => {
            let r = sqlx::query(
                "UPDATE vat_instalments SET payment_entry_id = NULL, version = version + 1 \
                 WHERE id = ? AND company_id = ? AND payment_entry_id = ?",
            )
            .bind(vat_instalment_id)
            .bind(company_id)
            .bind(payment_entry_id)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?;
            if r.rows_affected() != 1 {
                return Err(DbError::Invariant(format!(
                    "acompte {vat_instalment_id} : paiement {payment_entry_id} non retiré"
                )));
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    /// Revue de code P1 de 87-5a (L-9) : à date égale, la fusion ne compare
    /// pas un identifiant de décompte à un identifiant d'acompte — la sorte
    /// départage d'abord, quels que soient les identifiants.
    #[test]
    fn l9_la_sorte_departage_avant_l_identifiant() {
        let jour = d(2027, 5, 30);
        let acompte = PayableVatLiability {
            target: VatLiabilityTarget::Instalment {
                vat_instalment_id: 900,
            },
            rf_reference: None,
            amount_due: Decimal::ONE,
            facts: PayableFacts::Instalment {
                year: 2027,
                sequence: 1,
                due_date: jour,
            },
        };
        let decompte = PayableVatLiability {
            target: VatLiabilityTarget::Return { vat_return_id: 1 },
            rf_reference: None,
            amount_due: Decimal::ONE,
            facts: PayableFacts::Return {
                year: 2027,
                period: 1,
                periodicity: VatPeriodicity::Quarterly,
                kind: VatReturnKind::Initial,
                revision: 1,
                period_start: d(2027, 3, 1),
                period_end: jour,
                status: VatReturnStatus::Filed,
                settlement_pending: false,
            },
        };
        assert!(cle_de_fusion(&decompte) > cle_de_fusion(&acompte));
        let mut v = [acompte.clone(), decompte.clone()];
        v.sort_by_key(|p| std::cmp::Reverse(cle_de_fusion(p)));
        assert_eq!(v[0].target, decompte.target);
    }
}
