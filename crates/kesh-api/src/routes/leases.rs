//! Routes de la fiche de bail (Stories 80-1a, 80-4b et 116-3, #223).
//!
//! - `GET /api/v1/leases` et `GET /api/v1/leases/{id}` : tout rôle
//!   authentifié ;
//! - `POST /api/v1/leases`, `PUT /api/v1/leases/{id}`,
//!   `PUT /api/v1/leases/{id}/archive`, `PUT /api/v1/leases/{id}/reactivate` :
//!   Comptable et Administrateur (une clé d'API d'écriture agit comme un
//!   comptable, et l'audit porte la clé).
//!
//! Tout est scopé par la société de l'utilisateur : une fiche d'une autre
//! société est introuvable (404). Les corps passent par un extracteur qui rend
//! tout rejet en `400 VALIDATION_ERROR` (jamais le 422 natif d'Axum). Les
//! refus propres à la fiche portent les codes `LEASE_*` ([`AppError::Lease`]).
//!
//! Les quatre écritures se rejouent sur un interblocage (`kesh_db::retry`) : voir
//! l'en-tête de `kesh_db::repositories::leases`.

use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use std::collections::{HashMap, HashSet};

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use kesh_core::leases::{
    self as rules, AmountEntry, ChargesRegime, LeaseDraft, LeaseRuleError, LeaseState,
};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::contact::Contact;
use kesh_db::entities::lease::{
    LeaseAmount, LeaseFields, LeasePartyRole, LeaseWithAmounts, NewLease, NewLeaseAmount,
    NewLeaseParty,
};
use kesh_db::errors::{DbError, LeaseRefusal};
use kesh_db::repositories::leases::{self, LeaseListQuery};
use kesh_db::repositories::{vat_codes, vat_lines, vat_settings};
use kesh_db::retry::retry_on_deadlock;

use crate::AppState;
use crate::contact_guard::{ContactRefusal, contact_of_company};
use crate::errors::{AppError, LeaseError};
use crate::extractors::impl_validation_extractor;
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::routes::ListResponse;
use crate::routes::vat::requete;

/// Limite maximale d'une page de la liste.
const MAX_LIST_LIMIT: i64 = 100;
/// Page par défaut.
const DEFAULT_LIST_LIMIT: i64 = 20;
/// Nombre de personnes qu'une fiche admet, hors du destinataire des factures.
const MAX_PARTIES: usize = 20;
/// Plafond anti-DoS du paramètre `search`, propre à ce fichier : celui de
/// `routes/products.rs` (même valeur) y est privé.
const MAX_SEARCH_LEN: usize = 100;

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

/// Paramètres de `GET /leases`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListLeasesQuery {
    #[serde(default)]
    pub include_archived: bool,
    #[serde(default)]
    pub search: Option<String>,
    /// Seulement les baux des objets de cet immeuble.
    #[serde(default)]
    pub building_id: Option<i64>,
    /// Seulement les baux de cet objet.
    #[serde(default)]
    pub unit_id: Option<i64>,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: Option<i64>,
}

/// Une ligne de l'historique reçue.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmountRequest {
    #[serde(deserialize_with = "crate::dates_recues::date")]
    pub valid_from: NaiveDate,
    /// Montant en chaîne JSON (F15).
    pub rent_amount: Decimal,
    /// `included` (absent ou `null`), `statement` ; `flat` et `advance` sont
    /// refusés par une règle, non par la lecture du corps.
    #[serde(default)]
    pub charges_regime: Option<String>,
    #[serde(default)]
    pub charges_amount: Option<Decimal>,
}

/// Une personne du bail reçue (Story 116-3).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyRequest {
    pub contact_id: i64,
    /// `tenant` (cotitulaire), `spouse`, `guarantor` ou `occupant` ; un autre est
    /// refusé par une règle, non par la lecture du corps.
    pub role: String,
}

/// La périodicité et le mois d'ancrage par défaut : un bail mensuel, dès janvier.
fn un() -> i32 {
    1
}

/// Le corps d'un `POST` ou d'un `PUT` de fiche : le `PUT` remplace tout,
/// l'historique compris (F4). `contactId` et `unitId` sont obligatoires au `POST` ;
/// au `PUT`, absents ou égaux à ceux de la fiche. `version`, `parties`, `familyHome` et
/// `jointLiability` sont obligatoires au `PUT` : un client qui ne connaît pas ces
/// champs est refusé, au lieu d'effacer en silence ce qu'ils portent.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseRequest {
    #[serde(default)]
    pub contact_id: Option<i64>,
    #[serde(default)]
    pub unit_id: Option<i64>,
    #[serde(deserialize_with = "crate::dates_recues::date")]
    pub start_date: NaiveDate,
    #[serde(default)]
    pub fixed_term: bool,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub end_date: Option<NaiveDate>,
    #[serde(default)]
    pub due_terms: Option<String>,
    #[serde(default)]
    pub notice_months: Option<i32>,
    #[serde(default)]
    pub termination_terms: Option<String>,
    #[serde(default)]
    pub reference_rate: Option<Decimal>,
    #[serde(default)]
    pub cpi_at_signature: Option<String>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub last_adjustment_date: Option<NaiveDate>,
    #[serde(default)]
    pub deposit_held: bool,
    #[serde(default)]
    pub deposit_amount: Option<Decimal>,
    #[serde(default)]
    pub deposit_bank: Option<String>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub deposit_date: Option<NaiveDate>,
    #[serde(default)]
    pub remark: Option<String>,
    /// Durée d'une période facturée, en mois : 1 (par défaut), 3, 6 ou 12.
    #[serde(default = "un")]
    pub billing_months: i32,
    /// Un mois où une période commence, 1 par défaut.
    #[serde(default = "un")]
    pub billing_anchor_month: i32,
    #[serde(default)]
    pub standing_order: bool,
    pub rent_account_id: i64,
    /// Le code TVA du loyer (Story 80-1c), facultatif. Absent ou `null` au
    /// `PUT` : il s'efface (remplacement complet, comme l'article). Un ancien
    /// `vatRate` est ignoré (aucun `deny_unknown_fields`).
    #[serde(default)]
    pub vat_code_id: Option<i64>,
    pub amounts: Vec<AmountRequest>,
    /// Les personnes du bail (Story 116-3) ; absentes à la création : aucune.
    #[serde(default)]
    pub parties: Option<Vec<PartyRequest>>,
    #[serde(default)]
    pub family_home: Option<bool>,
    /// Trois états : absent, `null` (non renseigné), ou un booléen.
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub joint_liability: Option<Option<bool>>,
    #[serde(default)]
    pub version: Option<i32>,
}

impl_validation_extractor!(
    LeaseBody,
    LeaseRequest,
    "startDate, rentAccountId, amounts ; contactId et unitId à la création ; vatCodeId facultatif ; parties, familyHome et jointLiability à la modification ; montants en chaînes"
);

/// Le corps d'un archivage ou d'une réactivation.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionRequest {
    pub version: i32,
}

impl_validation_extractor!(VersionBody, VersionRequest, "version");

/// Le locataire, tel que la liste et la fiche le rendent.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseContact {
    pub id: i64,
    pub name: String,
}

/// L'objet loué.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseUnit {
    pub id: i64,
    pub label: String,
}

/// L'immeuble de l'objet loué.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseBuilding {
    pub id: i64,
    pub name: String,
    pub address: Option<String>,
}

/// Une ligne de l'historique rendue.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AmountResponse {
    pub valid_from: NaiveDate,
    pub rent_amount: Decimal,
    pub charges_regime: String,
    /// `null` tant que le régime n'en porte pas (« comprises », « au décompte »).
    pub charges_amount: Option<Decimal>,
}

/// Une personne du bail rendue (Story 116-3).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyResponse {
    pub contact_id: i64,
    pub name: String,
    pub role: LeasePartyRole,
    /// `false` : le contact est archivé.
    pub active: bool,
}

/// Un élément de `GET /leases` ; ni les personnes du bail, ni les deux aide-mémoire
/// n'y figurent.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseListItem {
    pub id: i64,
    pub contact: LeaseContact,
    pub unit: LeaseUnit,
    pub building: LeaseBuilding,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub billing_months: i8,
    pub billing_anchor_month: i8,
    pub standing_order: bool,
    pub state: &'static str,
    /// Le loyer d'un mois en vigueur au jour de Zurich ; `null` avant l'entrée seulement.
    pub current_rent: Option<Decimal>,
    /// Le régime des charges en vigueur ce jour-là ; `null` avant l'entrée.
    pub current_charges_regime: Option<&'static str>,
    pub rent_account_id: i64,
    /// Le code TVA de la fiche (Story 80-1c), `null` sans code.
    pub vat_code_id: Option<i64>,
    /// Ce que le code a de défectueux à la date du prochain loyer
    /// ([`vat_code_issues`]) ; `null` sans avertissement.
    pub vat_code_issue: Option<&'static str>,
    pub created_at: NaiveDateTime,
    pub active: bool,
    pub version: i32,
}

/// La fiche entière (`GET /leases/{id}`, et réponse des écritures).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseResponse {
    pub id: i64,
    pub contact: LeaseContact,
    pub unit: LeaseUnit,
    pub building: LeaseBuilding,
    pub start_date: NaiveDate,
    pub fixed_term: bool,
    pub end_date: Option<NaiveDate>,
    pub due_terms: Option<String>,
    pub notice_months: Option<i16>,
    pub termination_terms: Option<String>,
    pub reference_rate: Option<Decimal>,
    pub cpi_at_signature: Option<String>,
    pub last_adjustment_date: Option<NaiveDate>,
    pub deposit_held: bool,
    pub deposit_amount: Option<Decimal>,
    pub deposit_bank: Option<String>,
    pub deposit_date: Option<NaiveDate>,
    pub remark: Option<String>,
    pub billing_months: i8,
    pub billing_anchor_month: i8,
    pub standing_order: bool,
    pub rent_account_id: i64,
    /// Le code TVA de la fiche (Story 80-1c), `null` sans code.
    pub vat_code_id: Option<i64>,
    /// Ce que le code a de défectueux à la date du prochain loyer
    /// ([`vat_code_issues`]) ; `null` sans avertissement.
    pub vat_code_issue: Option<&'static str>,
    /// Triées par date croissante.
    pub amounts: Vec<AmountResponse>,
    /// Dans l'ordre de leur saisie.
    pub parties: Vec<PartyResponse>,
    pub family_home: bool,
    /// `null` : non renseigné.
    pub joint_liability: Option<bool>,
    pub state: &'static str,
    pub current_rent: Option<Decimal>,
    pub current_charges_regime: Option<&'static str>,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Une ligne persistée, vue par les règles de `kesh-core`. Un régime inconnu,
/// que la contrainte de la base exclut, est une erreur interne.
pub(super) fn amount_entry(a: &LeaseAmount) -> Result<AmountEntry, AppError> {
    Ok(AmountEntry {
        valid_from: a.valid_from,
        rent_amount: a.rent_amount,
        charges_regime: ChargesRegime::parse(&a.charges_regime).ok_or_else(|| {
            AppError::Internal(format!(
                "régime de charges inconnu « {} » (lease_amounts {})",
                a.charges_regime, a.id
            ))
        })?,
        charges_amount: a.charges_amount,
    })
}

/// L'état (F12, « archivé » prime) et la ligne de montants en vigueur au jour
/// `today`, `None` avant l'entrée.
fn state_and_amounts(
    l: &LeaseWithAmounts,
    today: NaiveDate,
) -> Result<(&'static str, Option<AmountEntry>), AppError> {
    let entries = l
        .amounts
        .iter()
        .map(amount_entry)
        .collect::<Result<Vec<_>, _>>()?;
    let state = if l.lease.active {
        rules::lease_state(l.lease.start_date, l.lease.end_date, today)
    } else {
        LeaseState::Archived
    };
    Ok((state.as_str(), rules::rent_at(&entries, today)))
}

impl LeaseListItem {
    fn new(
        l: LeaseWithAmounts,
        today: NaiveDate,
        vat_code_issue: Option<&'static str>,
    ) -> Result<Self, AppError> {
        let (state, current) = state_and_amounts(&l, today)?;
        Ok(Self {
            id: l.lease.id,
            contact: LeaseContact {
                id: l.lease.contact_id,
                name: l.contact_name,
            },
            unit: LeaseUnit {
                id: l.lease.unit_id,
                label: l.unit_label,
            },
            building: LeaseBuilding {
                id: l.building_id,
                name: l.building_name,
                address: l.building_address,
            },
            start_date: l.lease.start_date,
            end_date: l.lease.end_date,
            billing_months: l.lease.billing_months,
            billing_anchor_month: l.lease.billing_anchor_month,
            standing_order: l.lease.standing_order,
            state,
            current_rent: current.map(|a| a.rent_amount),
            current_charges_regime: current.map(|a| a.charges_regime.as_str()),
            rent_account_id: l.lease.rent_account_id,
            vat_code_id: l.lease.vat_code_id,
            vat_code_issue,
            created_at: l.lease.created_at,
            active: l.lease.active,
            version: l.lease.version,
        })
    }
}

impl LeaseResponse {
    fn new(
        l: LeaseWithAmounts,
        today: NaiveDate,
        vat_code_issue: Option<&'static str>,
    ) -> Result<Self, AppError> {
        let (state, current) = state_and_amounts(&l, today)?;
        let parties = l.parties.ok_or_else(|| {
            AppError::Internal(format!("bail {} rendu sans ses personnes", l.lease.id))
        })?;
        let f = l.lease;
        Ok(Self {
            id: f.id,
            contact: LeaseContact {
                id: f.contact_id,
                name: l.contact_name,
            },
            unit: LeaseUnit {
                id: f.unit_id,
                label: l.unit_label,
            },
            building: LeaseBuilding {
                id: l.building_id,
                name: l.building_name,
                address: l.building_address,
            },
            start_date: f.start_date,
            fixed_term: f.fixed_term,
            end_date: f.end_date,
            due_terms: f.due_terms,
            notice_months: f.notice_months,
            termination_terms: f.termination_terms,
            reference_rate: f.reference_rate,
            cpi_at_signature: f.cpi_at_signature,
            last_adjustment_date: f.last_adjustment_date,
            deposit_held: f.deposit_held,
            deposit_amount: f.deposit_amount,
            deposit_bank: f.deposit_bank,
            deposit_date: f.deposit_date,
            remark: f.remark,
            billing_months: f.billing_months,
            billing_anchor_month: f.billing_anchor_month,
            standing_order: f.standing_order,
            rent_account_id: f.rent_account_id,
            vat_code_id: f.vat_code_id,
            vat_code_issue,
            amounts: l
                .amounts
                .into_iter()
                .map(|a| AmountResponse {
                    valid_from: a.valid_from,
                    rent_amount: a.rent_amount,
                    charges_regime: a.charges_regime,
                    charges_amount: a.charges_amount,
                })
                .collect(),
            parties: parties
                .into_iter()
                .map(|p| PartyResponse {
                    contact_id: p.contact_id,
                    name: p.contact_name,
                    role: p.role,
                    active: p.contact_active,
                })
                .collect(),
            family_home: f.family_home,
            joint_liability: f.joint_liability,
            state,
            current_rent: current.map(|a| a.rent_amount),
            current_charges_regime: current.map(|a| a.charges_regime.as_str()),
            active: f.active,
            version: f.version,
            created_at: f.created_at,
            updated_at: f.updated_at,
        })
    }
}

// ---------------------------------------------------------------------------
// Aides
// ---------------------------------------------------------------------------

/// Un texte facultatif réduit de ses blancs de tête et de fin ; vide → `None`.
fn trimmed(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Normalise le corps, le juge par `kesh-core` et rend les champs à écrire. Le rôle de
/// chaque personne se lit ici ; ses contacts se jugent à [`check_parties`].
fn fields_of(req: LeaseRequest) -> Result<LeaseFields, AppError> {
    let rule = |e: LeaseRuleError| AppError::Lease(LeaseError::Rule(e));
    let amounts = req
        .amounts
        .iter()
        .enumerate()
        .map(|(rent_index, a)| {
            let charges_regime = match a.charges_regime.as_deref() {
                None => ChargesRegime::Included,
                Some(nom) => {
                    ChargesRegime::parse(nom).ok_or(rule(LeaseRuleError::AmountFieldInvalid {
                        field: "chargesRegime",
                        rent_index,
                    }))?
                }
            };
            Ok(AmountEntry {
                valid_from: a.valid_from,
                rent_amount: a.rent_amount,
                charges_regime,
                charges_amount: a.charges_amount,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    let draft = LeaseDraft {
        start_date: req.start_date,
        fixed_term: req.fixed_term,
        end_date: req.end_date,
        due_terms: trimmed(req.due_terms),
        notice_months: req.notice_months,
        termination_terms: trimmed(req.termination_terms),
        reference_rate: req.reference_rate,
        cpi_at_signature: trimmed(req.cpi_at_signature),
        deposit_held: req.deposit_held,
        deposit_amount: req.deposit_amount,
        deposit_bank: trimmed(req.deposit_bank),
        deposit_date: req.deposit_date,
        remark: trimmed(req.remark),
        billing_months: req.billing_months,
        billing_anchor_month: req.billing_anchor_month,
        amounts,
    };
    rules::validate(&draft).map_err(rule)?;
    let parties = req
        .parties
        .unwrap_or_default()
        .into_iter()
        .enumerate()
        .map(|(index, p)| {
            Ok(NewLeaseParty {
                contact_id: p.contact_id,
                role: p
                    .role
                    .parse()
                    .map_err(|_| AppError::Lease(LeaseError::PartyRoleInvalid { index }))?,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    Ok(LeaseFields {
        start_date: draft.start_date,
        fixed_term: draft.fixed_term,
        end_date: draft.end_date,
        due_terms: draft.due_terms,
        // Borné à 0..=24 par `validate` : la conversion ne peut pas échouer.
        notice_months: draft
            .notice_months
            .map(|n| i16::try_from(n).unwrap_or(i16::MAX)),
        termination_terms: draft.termination_terms,
        reference_rate: draft.reference_rate,
        cpi_at_signature: draft.cpi_at_signature,
        last_adjustment_date: req.last_adjustment_date,
        deposit_held: draft.deposit_held,
        deposit_amount: draft.deposit_amount,
        deposit_bank: draft.deposit_bank,
        deposit_date: draft.deposit_date,
        remark: draft.remark,
        // Jugés par `validate` (1, 3, 6, 12 ; 1..=12), comme le préavis.
        billing_months: i8::try_from(draft.billing_months).unwrap_or(i8::MAX),
        billing_anchor_month: i8::try_from(draft.billing_anchor_month).unwrap_or(i8::MAX),
        standing_order: req.standing_order,
        rent_account_id: req.rent_account_id,
        vat_code_id: req.vat_code_id,
        family_home: req.family_home.unwrap_or(false),
        joint_liability: req.joint_liability.flatten(),
        parties,
        amounts: draft
            .amounts
            .iter()
            .map(|a| NewLeaseAmount {
                valid_from: a.valid_from,
                rent_amount: a.rent_amount,
                charges_regime: a.charges_regime,
                charges_amount: a.charges_amount,
            })
            .collect(),
    })
}

/// Le locataire existe, est de la société et n'est pas archivé : contrôlé à la
/// création d'une fiche, puisqu'il ne se change pas (Story 80-4b), et avant chaque
/// facture de loyer (Story 80-5a).
pub(super) async fn check_tenant(
    state: &AppState,
    company_id: i64,
    contact_id: i64,
) -> Result<Contact, AppError> {
    match contact_of_company(&state.pool, contact_id, company_id).await? {
        Ok(contact) => Ok(contact),
        Err(ContactRefusal::Unknown) => Err(AppError::Lease(LeaseError::TenantInvalid)),
        Err(ContactRefusal::Archived) => Err(AppError::Lease(LeaseError::TenantArchived)),
    }
}

/// Les personnes du bail (Story 116-3) : 20 au plus, chacune une seule fois, sans le
/// destinataire des factures (`contact_id`) ; un contact de la société, actif s'il est
/// **ajouté**. Une personne déjà sur la fiche (`deja_liees`) a été contrôlée à son
/// ajout : archivée depuis, elle reste. Le premier refus, dans l'ordre de la liste.
///
/// `deja_liees` se lit hors transaction : la version de la fiche, relue sous verrou
/// par le dépôt, garantit qu'elles n'ont pas changé entre-temps.
async fn check_parties(
    state: &AppState,
    company_id: i64,
    contact_id: i64,
    parties: &[NewLeaseParty],
    deja_liees: &HashSet<i64>,
) -> Result<(), AppError> {
    let refus = |e: LeaseError| Err(AppError::Lease(e));
    if parties.len() > MAX_PARTIES {
        return refus(LeaseError::PartyTooMany);
    }
    let mut vues = HashSet::new();
    for (index, p) in parties.iter().enumerate() {
        if p.contact_id == contact_id {
            return refus(LeaseError::PartyIsTenant { index });
        }
        if !vues.insert(p.contact_id) {
            return refus(LeaseError::Refused(LeaseRefusal::PartyDuplicate { index }));
        }
        if deja_liees.contains(&p.contact_id) {
            continue;
        }
        match contact_of_company(&state.pool, p.contact_id, company_id).await? {
            Ok(_) => {}
            Err(ContactRefusal::Unknown) => {
                return refus(LeaseError::Refused(LeaseRefusal::PartyInvalid { index }));
            }
            Err(ContactRefusal::Archived) => {
                return refus(LeaseError::PartyArchived { index });
            }
        }
    }
    Ok(())
}

/// Le code TVA de la fiche (Story 80-1c, AC-6) : un code de la société, actif,
/// de vente — **le** contrôle de l'article et de la ligne de facture
/// (`vat_lines::controler_code_de_vente`), dans une transaction courte. Appelé à
/// la création si un code est posé, et au `PUT` seulement si le code change vers
/// une valeur non nulle (décision du Project Lead du 2026-12-24). Ni
/// l'inscription ni la méthode ne se jugent à la saisie : elles font
/// l'avertissement `vatCodeIssue`.
///
/// Les trois refus gardent les codes d'erreur de TVA existants, avec les
/// messages propres au bail ([`LeaseError::VatCode`]).
async fn check_vat_code(
    state: &AppState,
    company_id: i64,
    vat_code_id: i64,
) -> Result<(), AppError> {
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("begin tx: {e}")))?;
    let lu = vat_lines::controler_code_de_vente(&mut tx, company_id, vat_code_id, None, true).await;
    let _ = tx.rollback().await;
    match lu {
        Ok(_) => Ok(()),
        Err(DbError::VatDocumentRefused(refus)) => match LeaseError::du_code_tva(&refus) {
            Some(e) => Err(AppError::Lease(e)),
            None => Err(DbError::VatDocumentRefused(refus).into()),
        },
        Err(e) => Err(e.into()),
    }
}

/// L'avertissement `vatCodeIssue` de chaque fiche de `fiches`, dans leur ordre
/// (Story 80-1c, AC-8). La règle est dans `kesh-core`
/// ([`rules::lease_vat_code_issue`]) ; ici, seulement les lectures :
///
/// - la date de jugement de chaque fiche est celle de son **prochain loyer**
///   ([`rules::prochain_loyer_facturable`]) ; une fiche archivée, ou sans loyer
///   à venir, n'a pas de date et ne porte aucun avertissement ;
/// - si aucune fiche n'a de date, rien n'est lu ;
/// - sinon **une** lecture des codes de la société, et **une** lecture du
///   statut TVA par date distincte : d'ordinaire une, celle du prochain 1er ;
///   s'y ajoutent celles des baux à venir et des périodicités de plusieurs mois
///   de la page.
///
/// Les lectures sont à [`vat_code_issues_at`].
async fn vat_code_issues(
    state: &AppState,
    company_id: i64,
    fiches: &[&LeaseWithAmounts],
    today: NaiveDate,
) -> Result<Vec<Option<&'static str>>, AppError> {
    let jours: Vec<Option<NaiveDate>> = fiches
        .iter()
        .map(|l| {
            if l.lease.active {
                rules::prochain_loyer_facturable(&l.lease.calendrier(), today)
            } else {
                None
            }
        })
        .collect();
    vat_code_issues_at(state, company_id, fiches, &jours).await
}

/// Le même avertissement, chaque fiche jugée à **sa** date de `jours` (même rang) ;
/// aucun sans date. L'état du mois des loyers y donne le début de chaque période
/// (Story 80-5a-bis).
///
/// Un code porté mais introuvable (la clé étrangère l'exclut) rend `null`, sans
/// passer pour un « bail sans code ».
pub(super) async fn vat_code_issues_at(
    state: &AppState,
    company_id: i64,
    fiches: &[&LeaseWithAmounts],
    jours: &[Option<NaiveDate>],
) -> Result<Vec<Option<&'static str>>, AppError> {
    if jours.iter().all(Option::is_none) {
        return Ok(vec![None; fiches.len()]);
    }
    let codes: HashMap<i64, _> = vat_codes::list_by_company(&state.pool, company_id, true)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let mut statuts = HashMap::new();
    for jour in jours.iter().flatten() {
        if !statuts.contains_key(jour) {
            let statut = vat_settings::status_at(&state.pool, company_id, *jour).await?;
            statuts.insert(*jour, statut);
        }
    }
    let mut issues = Vec::with_capacity(fiches.len());
    for (l, jour) in fiches.iter().zip(jours) {
        let Some(jour) = jour else {
            issues.push(None);
            continue;
        };
        let code = match l.lease.vat_code_id {
            None => None,
            Some(id) => match codes.get(&id) {
                Some(c) => Some((vat_lines::code_lu(c)?, c.activity_id.is_some())),
                None => {
                    issues.push(None);
                    continue;
                }
            },
        };
        let defaut = match l
            .rent_account_default_vat_code_id
            .and_then(|id| codes.get(&id))
        {
            Some(c) => Some(vat_lines::code_lu(c)?),
            None => None,
        };
        issues.push(
            rules::lease_vat_code_issue(
                code.as_ref().map(|(code, activite)| (code, *activite)),
                statuts.get(jour),
                defaut.as_ref(),
            )
            .map(rules::LeaseVatCodeIssue::as_str),
        );
    }
    Ok(issues)
}

/// La réponse d'une fiche entière, son avertissement calculé.
async fn lease_response(
    state: &AppState,
    company_id: i64,
    lease: LeaseWithAmounts,
) -> Result<LeaseResponse, AppError> {
    let today = state.horloge.aujourd_hui();
    let issue = vat_code_issues(state, company_id, &[&lease], today).await?[0];
    LeaseResponse::new(lease, today, issue)
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// `GET /api/v1/leases` — liste paginée, triée par locataire, immeuble, puis
/// objet. Une requête illisible → 400 JSON ([`requete`]).
pub async fn list_leases(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<ListLeasesQuery>, QueryRejection>,
) -> Result<Json<ListResponse<LeaseListItem>>, AppError> {
    let params = requete(query)?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let limit = params.limit.unwrap_or(DEFAULT_LIST_LIMIT);
    if !(1..=MAX_LIST_LIMIT).contains(&limit) {
        return Err(AppError::Validation(format!(
            "limit doit être compris entre 1 et {MAX_LIST_LIMIT}"
        )));
    }
    let offset = params.offset.unwrap_or(0);
    if offset < 0 {
        return Err(AppError::Validation(
            "offset doit être positif ou nul".into(),
        ));
    }
    if let Some(ref s) = params.search
        && s.trim().chars().count() > MAX_SEARCH_LEN
    {
        return Err(AppError::Validation(format!(
            "search doit faire au plus {MAX_SEARCH_LEN} caractères"
        )));
    }
    let result = leases::list_by_company(
        &state.pool,
        company.id,
        LeaseListQuery {
            search: params.search,
            include_archived: params.include_archived,
            building_id: params.building_id,
            unit_id: params.unit_id,
            limit,
            offset,
        },
    )
    .await?;
    let today = state.horloge.aujourd_hui();
    let issues = vat_code_issues(
        &state,
        company.id,
        &result.items.iter().collect::<Vec<_>>(),
        today,
    )
    .await?;
    let items = result
        .items
        .into_iter()
        .zip(issues)
        .map(|(l, issue)| LeaseListItem::new(l, today, issue))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(ListResponse {
        items,
        total: result.total,
        limit: result.limit,
        offset: result.offset,
    }))
}

/// `GET /api/v1/leases/{id}` — la fiche entière.
pub async fn get_lease(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<LeaseResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let lease = leases::find_by_id(&state.pool, company.id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    Ok(Json(lease_response(&state, company.id, lease).await?))
}

/// `POST /api/v1/leases` — crée une fiche. Ordre : règles de `kesh-core`,
/// locataire, personnes du bail, code TVA (s'il est posé), puis, dans la transaction du
/// dépôt, le compte du loyer, l'objet et le chevauchement.
pub async fn create_lease(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    LeaseBody(req): LeaseBody,
) -> Result<(StatusCode, Json<LeaseResponse>), AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let Some(contact_id) = req.contact_id else {
        return Err(AppError::Validation("contactId est obligatoire".into()));
    };
    let Some(unit_id) = req.unit_id else {
        return Err(AppError::Validation("unitId est obligatoire".into()));
    };
    let fields = fields_of(req)?;
    check_tenant(&state, company.id, contact_id).await?;
    check_parties(
        &state,
        company.id,
        contact_id,
        &fields.parties,
        &HashSet::new(),
    )
    .await?;
    if let Some(code) = fields.vat_code_id {
        check_vat_code(&state, company.id, code).await?;
    }
    let acteur = Acteur::from(&current_user);
    let new = NewLease {
        company_id: company.id,
        contact_id,
        unit_id,
        fields,
    };
    let created = retry_on_deadlock("leases::create", || {
        leases::create(&state.pool, acteur, new.clone())
    })
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(lease_response(&state, company.id, created).await?),
    ))
}

/// `PUT /api/v1/leases/{id}` — remplace la fiche et son historique. Ordre des
/// contrôles (AC-9) : fiche lue hors transaction ; archivée → 409
/// `LEASE_ARCHIVED` ; `version` périmée → 409 (même pour un corps identique) ;
/// `contactId` ou `unitId` présent et différent → 409, ni l'un ni l'autre ne se
/// change (Story 80-4b) ; `parties`, `familyHome` ou `jointLiability` absent → 400
/// (Story 116-3) ; règles de `kesh-core` ; personnes du bail ; code TVA **seulement s'il
/// change** vers une valeur non nulle (Story 80-1c ; absent ou `null`, il
/// s'efface) ; puis, dans la transaction du dépôt, le compte du loyer s'il change
/// (F14) et le chevauchement.
pub async fn update_lease(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    LeaseBody(req): LeaseBody,
) -> Result<Json<LeaseResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let Some(version) = req.version else {
        return Err(AppError::Validation("version est obligatoire".into()));
    };
    let before = leases::find_by_id(&state.pool, company.id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    if !before.lease.active {
        return Err(AppError::Lease(LeaseError::Refused(LeaseRefusal::Archived)));
    }
    if before.lease.version != version {
        return Err(DbError::OptimisticLockConflict.into());
    }
    if req
        .contact_id
        .is_some_and(|id| id != before.lease.contact_id)
    {
        return Err(AppError::Lease(LeaseError::TenantImmutable));
    }
    if req.unit_id.is_some_and(|id| id != before.lease.unit_id) {
        return Err(AppError::Lease(LeaseError::UnitImmutable));
    }
    let manquant = if req.parties.is_none() {
        Some("parties")
    } else if req.family_home.is_none() {
        Some("familyHome")
    } else if req.joint_liability.is_none() {
        Some("jointLiability")
    } else {
        None
    };
    if let Some(field) = manquant {
        return Err(AppError::Lease(LeaseError::FieldMissing { field }));
    }
    let fields = fields_of(req)?;
    let deja_liees: HashSet<i64> = before
        .parties
        .iter()
        .flatten()
        .map(|p| p.contact_id)
        .collect();
    check_parties(
        &state,
        company.id,
        before.lease.contact_id,
        &fields.parties,
        &deja_liees,
    )
    .await?;
    // Le code ne se contrôle que s'il change (décision du Project Lead du
    // 2026-12-24) : un code désactivé depuis reste sur la fiche, et
    // l'avertissement `vatCodeIssue` le signale.
    if let Some(code) = fields.vat_code_id
        && fields.vat_code_id != before.lease.vat_code_id
    {
        check_vat_code(&state, company.id, code).await?;
    }
    let acteur = Acteur::from(&current_user);
    let updated = retry_on_deadlock("leases::update", || {
        leases::update(&state.pool, company.id, id, version, acteur, fields.clone())
    })
    .await?;
    Ok(Json(lease_response(&state, company.id, updated).await?))
}

/// `PUT /api/v1/leases/{id}/archive` — archive une fiche active.
pub async fn archive_lease(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionBody(req): VersionBody,
) -> Result<Json<LeaseResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    let lease = retry_on_deadlock("leases::archive", || {
        leases::archive(&state.pool, company.id, id, req.version, acteur)
    })
    .await?;
    Ok(Json(lease_response(&state, company.id, lease).await?))
}

/// `PUT /api/v1/leases/{id}/reactivate` — réactive une fiche archivée, si son
/// objet et son immeuble sont actifs et qu'aucun autre bail ne la chevauche. Ni le
/// locataire, ni le compte du loyer, ni le code TVA ne sont recontrôlés (F11).
pub async fn reactivate_lease(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    VersionBody(req): VersionBody,
) -> Result<Json<LeaseResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    let lease = retry_on_deadlock("leases::reactivate", || {
        leases::reactivate(&state.pool, company.id, id, req.version, acteur)
    })
    .await?;
    Ok(Json(lease_response(&state, company.id, lease).await?))
}
