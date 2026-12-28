//! Routes `/api/v1/vat-instalments` — les acomptes du décompte annuel (Story
//! 87-5a, Epic 87, conception § 6.3).
//!
//! - `GET /vat-instalments?year=` : les acomptes de l'année, les acomptes
//!   légaux attendus, le reste à payer du décompte annuel et l'avertissement
//!   de révocation ; tous rôles, clés d'API `read` comprises ; sans trace. Le
//!   handler passe les paramètres bruts au service (`acomptes_tva`), qui exige
//!   d'abord puis valide `year`.
//! - `POST /vat-instalments`, `PUT /vat-instalments/{id}`,
//!   `DELETE /vat-instalments/{id}` : saisir, modifier, supprimer un acompte ;
//!   Comptable et Administrateur, clés `read-write` du même rang. Chaque
//!   écriture est une transaction, avec son audit (`vat_instalment.created`,
//!   `.updated`, `.deleted`, acteur par `NewAuditLogEntry::par(user.acteur(), …)`,
//!   clé d'API nommée — Story 110-2), rejouée
//!   sur interblocage (`retry_app_on_deadlock`) : elle prend la sentinelle de
//!   la société (rang 1) puis la ligne (rang 4 bis).
//!
//! **Jamais un refus pour un acompte inattendu** (principe 5) : une année non
//! annuelle, une séquence, une échéance ou un montant inattendus se signalent
//! par des notices. Se refusent seulement l'impossible (montant ≤ 0 ou au-delà
//! du centime, séquence hors 1 à 3, RF invalide, doublon de séquence) et un
//! acompte payé (sa note seule reste modifiable, C-5a-5).
//!
//! La société est celle de `current_user`, jamais un paramètre ; un acompte
//! d'une autre société rend `404 VAT_INSTALMENT_NOT_FOUND`.

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use chrono::NaiveDate;
use kesh_core::accounting::vat_instalments::{AcompteSaisi, notices_d_un_acompte};
use kesh_core::accounting::vat_payment::{self, MotifMontantDu, montant_en_texte};
use kesh_core::accounting::vat_settings::ReglageAnnee;
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::vat_instalment::{
    NewVatInstalment, VatInstalmentChanges, VatInstalmentRecord,
};
use kesh_db::errors::DbError;
use kesh_db::repositories::{audit_log, vat_instalments};
use rust_decimal::Decimal;
use serde::Deserialize;
use sqlx::{MySql, Transaction};

use crate::AppState;
use crate::errors::{AppError, t};
use crate::extractors::impl_validation_extractor;
use crate::middleware::auth::CurrentUser;
use crate::retry::retry_app_on_deadlock;
use crate::services::acces::ContexteAcces;
use crate::services::acomptes_tva::{
    self, AcompteRendu, AcomptesDeLAnnee, EXIGENCE_SAISIR_ACOMPTES,
};
use crate::services::paiement_tva;
use crate::services::parametres::annee_du_chemin;

use super::tx::{begin, commit};

/// La longueur maximale d'une note (colonne `VARCHAR(500)`).
pub const NOTE_MAX_CHARS: usize = 500;

// ---------------------------------------------------------------------------
// Corps des requêtes
// ---------------------------------------------------------------------------

/// Corps de `POST /vat-instalments` (AC-8).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateVatInstalmentBody {
    pub year: i32,
    pub sequence: i32,
    #[serde(deserialize_with = "crate::dates_recues::date")]
    pub due_date: NaiveDate,
    pub amount: String,
    #[serde(default)]
    pub rf_reference: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

impl_validation_extractor!(
    CreateVatInstalmentExtractor,
    CreateVatInstalmentBody,
    "year, sequence, dueDate, amount, rfReference?, note?"
);

/// Corps de `PUT /vat-instalments/{id}` (AC-9) : `year` et `sequence` ne
/// changent pas (C-5a-4) ; `rfReference` et `note` **absents** gardent leur
/// valeur, **présents** à `null`, vides ou blancs l'effacent (C-5a-18).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateVatInstalmentBody {
    pub version: i32,
    #[serde(deserialize_with = "crate::dates_recues::date")]
    pub due_date: NaiveDate,
    pub amount: String,
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub rf_reference: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub note: Option<Option<String>>,
}

impl_validation_extractor!(
    UpdateVatInstalmentExtractor,
    UpdateVatInstalmentBody,
    "version, dueDate, amount, rfReference?, note?"
);

/// Corps de `DELETE /vat-instalments/{id}` (AC-9).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeleteVatInstalmentBody {
    pub version: i32,
}

impl_validation_extractor!(
    DeleteVatInstalmentExtractor,
    DeleteVatInstalmentBody,
    "version"
);

// ---------------------------------------------------------------------------
// La validation des champs (AC-8)
// ---------------------------------------------------------------------------

/// `amount` : décimal strictement positif, au centime au plus (grammaire de
/// `vat_payment::lire_montant_du`, seule lecture d'un montant saisi de la TVA).
pub fn montant_de_l_acompte(texte: &str) -> Result<Decimal, AppError> {
    let m = vat_payment::lire_montant_du(texte).map_err(|m| {
        AppError::Validation(match m {
            MotifMontantDu::Invalide => t(
                "error-vat-instalment-amount-invalid",
                "amount : un montant décimal positif est attendu, avec le point comme séparateur (par exemple 1500.00).",
            ),
            MotifMontantDu::Echelle => t(
                "error-vat-instalment-amount-scale",
                "amount : deux décimales au plus.",
            ),
            MotifMontantDu::TropGrand => t(
                "error-vat-instalment-amount-too-large",
                "amount : le montant dépasse quinze chiffres avant la virgule.",
            ),
        })
    })?;
    if m <= Decimal::ZERO {
        return Err(AppError::Validation(t(
            "error-vat-instalment-amount-not-positive",
            "amount : le montant d’un acompte est strictement positif.",
        )));
    }
    Ok(m)
}

/// `sequence` : de 1 à 3 (Q-5a-5, art. 86a LTVA : trois acomptes au plus).
fn sequence_de_l_acompte(sequence: i32) -> Result<i8, AppError> {
    i8::try_from(sequence)
        .ok()
        .filter(|s| (1..=3).contains(s))
        .ok_or_else(|| {
            AppError::Validation(t(
                "error-vat-instalment-sequence-invalid",
                "sequence : un numéro d’acompte de 1 à 3 est attendu.",
            ))
        })
}

/// `note` : rognée, vide → `None`, plus de 500 caractères → `400`.
fn note_de_l_acompte(brut: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(s) = brut.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if s.chars().count() > NOTE_MAX_CHARS {
        return Err(AppError::Validation(t(
            "error-vat-instalment-note-too-long",
            "note : 500 caractères au plus.",
        )));
    }
    Ok(Some(s.to_string()))
}

/// `rfReference` : vide ou blanche → `None` ; sinon contrôlée (ISO 11649) et
/// normalisée, ou `400 VAT_RF_REFERENCE_INVALID` (aide de 104-3).
fn reference_de_l_acompte(brut: Option<&str>) -> Result<Option<String>, AppError> {
    Ok(paiement_tva::reference_du_corps(brut)?.map(|r| r.as_str().to_string()))
}

// ---------------------------------------------------------------------------
// Audit
// ---------------------------------------------------------------------------

/// Un acompte dans les `details` d'audit (clés en `snake_case`, C-5a-17).
fn details_de_l_acompte(a: &VatInstalmentRecord) -> serde_json::Value {
    serde_json::json!({
        "year": a.year,
        "sequence": a.sequence,
        "due_date": a.due_date,
        "amount": montant_en_texte(a.amount),
        "rf_reference": a.rf_reference,
        "note": a.note,
    })
}

/// Les codes des notices d'une saisie, pour l'audit.
fn codes_des_notices(
    a: &VatInstalmentRecord,
    reglage: Option<&ReglageAnnee>,
) -> Result<serde_json::Value, AppError> {
    let codes: Vec<&str> = notices_d_un_acompte(&acompte_saisi(a)?, reglage)
        .iter()
        .map(|n| n.code)
        .collect();
    Ok(serde_json::json!(codes))
}

fn acompte_saisi(a: &VatInstalmentRecord) -> Result<AcompteSaisi, AppError> {
    acomptes_tva::acompte_saisi(a)
}

async fn auditer(
    tx: &mut Transaction<'_, MySql>,
    entree: NewAuditLogEntry,
) -> Result<(), AppError> {
    audit_log::insert_in_tx(tx, entree).await?;
    Ok(())
}

/// Le refus d'un dépôt d'acompte : `NotFound` → `404 VAT_INSTALMENT_NOT_FOUND`,
/// les autres erreurs telles quelles (version périmée → `409
/// OPTIMISTIC_LOCK_CONFLICT`).
fn erreur_de_l_acompte(e: DbError, id: i64) -> AppError {
    match e {
        DbError::NotFound => AppError::VatInstalmentNotFound {
            vat_instalment_id: id,
        },
        autre => AppError::Database(autre),
    }
}

// ---------------------------------------------------------------------------
// GET
// ---------------------------------------------------------------------------

/// `GET /api/v1/vat-instalments?year=` (AC-7).
pub async fn list_vat_instalments(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(paires): Query<Vec<(String, String)>>,
) -> Result<Json<AcomptesDeLAnnee>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        acomptes_tva::acomptes_de_l_annee(&acces, &state.lecture(), &paires).await?,
    ))
}

// ---------------------------------------------------------------------------
// POST
// ---------------------------------------------------------------------------

/// La transaction de la création : sentinelle, insertion, audit.
async fn creer(
    state: &AppState,
    user: &CurrentUser,
    new: &NewVatInstalment,
    reglage: Option<&ReglageAnnee>,
) -> Result<VatInstalmentRecord, AppError> {
    let mut tx = begin(state).await?;
    let a = match vat_instalments::create_in_tx(&mut tx, user.company_id, new.clone(), user.user_id)
        .await
    {
        Ok(a) => a,
        Err(DbError::UniqueConstraintViolation(_)) => {
            drop(tx);
            let existant =
                vat_instalments::find_by_slot(&state.pool, user.company_id, new.year, new.sequence)
                    .await?;
            return Err(AppError::VatInstalmentSequenceTaken {
                year: i32::from(new.year),
                // `sequence` est validée de 1 à 3 avant l'insertion : la
                // conversion ne peut échouer, un échec est un invariant rompu
                // (revue de code P1, L-11), jamais une séquence 0 servie.
                sequence: u32::try_from(new.sequence).map_err(|_| {
                    AppError::Internal(format!("séquence d'acompte {} hors de u32", new.sequence))
                })?,
                existing_id: existant.map(|e| e.id),
            });
        }
        Err(e) => return Err(AppError::Database(e)),
    };
    let mut details = details_de_l_acompte(&a);
    details["notices"] = codes_des_notices(&a, reglage)?;
    auditer(
        &mut tx,
        NewAuditLogEntry::par(
            user.acteur(),
            "vat_instalment.created",
            "vat_instalment",
            a.id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(a)
}

/// `POST /api/v1/vat-instalments` (AC-8) : `201`, l'acompte et ses notices.
pub async fn create_vat_instalment(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    CreateVatInstalmentExtractor(body): CreateVatInstalmentExtractor,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_SAISIR_ACOMPTES)?;
    let year = annee_du_chemin(&body.year.to_string())?;
    let sequence = sequence_de_l_acompte(body.sequence)?;
    let amount = montant_de_l_acompte(&body.amount)?;
    let rf_reference = reference_de_l_acompte(body.rf_reference.as_deref())?;
    let note = note_de_l_acompte(body.note.as_deref())?;
    let new = NewVatInstalment {
        // `annee_du_chemin` borne déjà l'année (quatre chiffres) : la conversion
        // ne peut échouer ; un échec est un invariant, non un refus à traduire
        // (revue de code P1, L-11).
        year: i16::try_from(year)
            .map_err(|_| AppError::Internal(format!("année d'acompte {year} hors de i16")))?,
        sequence,
        due_date: body.due_date,
        amount,
        rf_reference,
        note,
    };
    let reglage = acomptes_tva::reglage_pour_la_saisie(&acces, &state.lecture(), year).await?;
    let a = retry_app_on_deadlock("vat_instalments::create", || {
        creer(&state, &current_user, &new, reglage.as_ref())
    })
    .await?;
    let rendu: AcompteRendu =
        acomptes_tva::acompte_de_l_enregistrement(&acces, &state.lecture(), &a).await?;
    Ok((StatusCode::CREATED, Json(rendu)).into_response())
}

// ---------------------------------------------------------------------------
// PUT
// ---------------------------------------------------------------------------

/// Les valeurs demandées par un `PUT`, déjà validées.
struct Demande {
    version: i32,
    due_date: NaiveDate,
    amount: Decimal,
    /// `None` : inchangée ; `Some(v)` : posée (ou effacée si `v` vaut `None`).
    rf_reference: Option<Option<String>>,
    note: Option<Option<String>>,
}

/// La transaction de la modification (AC-9) : sentinelle et ligne verrouillée,
/// puis absente, version, payé (sauf la note seule), valeurs identiques (rien
/// d'écrit ni de tracé), écriture et audit.
async fn modifier(
    state: &AppState,
    user: &CurrentUser,
    id: i64,
    d: &Demande,
    reglage: Option<&ReglageAnnee>,
) -> Result<VatInstalmentRecord, AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    let a = vat_instalments::lock_for_update_in_tx(&mut tx, company_id, id)
        .await?
        .ok_or(AppError::VatInstalmentNotFound {
            vat_instalment_id: id,
        })?;
    if a.version != d.version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    let changes = VatInstalmentChanges {
        due_date: d.due_date,
        amount: d.amount,
        rf_reference: d
            .rf_reference
            .clone()
            .unwrap_or_else(|| a.rf_reference.clone()),
        note: d.note.clone().unwrap_or_else(|| a.note.clone()),
    };
    let identiques = changes.due_date == a.due_date
        && changes.amount == a.amount
        && changes.rf_reference == a.rf_reference
        && changes.note == a.note;
    if identiques {
        // Valeurs identiques : rien n'est écrit ni tracé (patron C-3-5).
        return Ok(a);
    }
    if let Some(payment_entry_id) = a.payment_entry_id {
        let fige_change = changes.due_date != a.due_date
            || changes.amount != a.amount
            || changes.rf_reference != a.rf_reference;
        if fige_change {
            return Err(AppError::VatInstalmentPaid {
                vat_instalment_id: id,
                payment_entry_id,
            });
        }
    }
    let nouveau = vat_instalments::update_in_tx(&mut tx, company_id, id, d.version, changes)
        .await
        .map_err(|e| erreur_de_l_acompte(e, id))?;
    let details = serde_json::json!({
        "previous": details_de_l_acompte(&a),
        "new": details_de_l_acompte(&nouveau),
        "notices": codes_des_notices(&nouveau, reglage)?,
    });
    auditer(
        &mut tx,
        NewAuditLogEntry::par(
            user.acteur(),
            "vat_instalment.updated",
            "vat_instalment",
            id,
            Some(details),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(nouveau)
}

/// `PUT /api/v1/vat-instalments/{id}` (AC-9) : `200`, l'acompte et ses notices.
pub async fn update_vat_instalment(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    UpdateVatInstalmentExtractor(body): UpdateVatInstalmentExtractor,
) -> Result<Json<AcompteRendu>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_SAISIR_ACOMPTES)?;
    let d = Demande {
        version: body.version,
        due_date: body.due_date,
        amount: montant_de_l_acompte(&body.amount)?,
        rf_reference: body
            .rf_reference
            .map(|v| reference_de_l_acompte(v.as_deref()))
            .transpose()?,
        note: body
            .note
            .map(|v| note_de_l_acompte(v.as_deref()))
            .transpose()?,
    };
    // Le réglage de l'année de l'acompte, pour les notices de l'audit : lu
    // avant la transaction (aucune lecture dans la transaction avant les
    // verrous) ; l'année d'un acompte ne change jamais (C-5a-4).
    let existant = vat_instalments::find_by_id(&state.pool, current_user.company_id, id)
        .await?
        .ok_or(AppError::VatInstalmentNotFound {
            vat_instalment_id: id,
        })?;
    let reglage =
        acomptes_tva::reglage_pour_la_saisie(&acces, &state.lecture(), i32::from(existant.year))
            .await?;
    let a = retry_app_on_deadlock("vat_instalments::update", || {
        modifier(&state, &current_user, id, &d, reglage.as_ref())
    })
    .await?;
    Ok(Json(
        acomptes_tva::acompte_de_l_enregistrement(&acces, &state.lecture(), &a).await?,
    ))
}

// ---------------------------------------------------------------------------
// DELETE
// ---------------------------------------------------------------------------

/// La transaction de la suppression (AC-9) : sentinelle et ligne verrouillée,
/// puis absente, version, payé ; suppression gardée et audit.
async fn supprimer(
    state: &AppState,
    user: &CurrentUser,
    id: i64,
    version: i32,
) -> Result<(), AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    let a = vat_instalments::lock_for_update_in_tx(&mut tx, company_id, id)
        .await?
        .ok_or(AppError::VatInstalmentNotFound {
            vat_instalment_id: id,
        })?;
    if a.version != version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    if let Some(payment_entry_id) = a.payment_entry_id {
        return Err(AppError::VatInstalmentPaid {
            vat_instalment_id: id,
            payment_entry_id,
        });
    }
    vat_instalments::delete_in_tx(&mut tx, company_id, id, version)
        .await
        .map_err(|e| erreur_de_l_acompte(e, id))?;
    auditer(
        &mut tx,
        NewAuditLogEntry::par(
            user.acteur(),
            "vat_instalment.deleted",
            "vat_instalment",
            id,
            Some(details_de_l_acompte(&a)),
        ),
    )
    .await?;
    commit(tx).await?;
    Ok(())
}

/// `DELETE /api/v1/vat-instalments/{id}` (AC-9) : un acompte non payé ; `204`.
pub async fn delete_vat_instalment(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    DeleteVatInstalmentExtractor(body): DeleteVatInstalmentExtractor,
) -> Result<Response, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_SAISIR_ACOMPTES)?;
    retry_app_on_deadlock("vat_instalments::delete", || {
        supprimer(&state, &current_user, id, body.version)
    })
    .await?;
    Response::builder()
        .status(StatusCode::NO_CONTENT)
        .body(Body::empty())
        .map_err(|e| AppError::Internal(format!("response build: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn montant_strictement_positif_au_centime() {
        assert_eq!(montant_de_l_acompte("1500.00").unwrap(), dec!(1500));
        assert_eq!(montant_de_l_acompte(" 0.05 ").unwrap(), dec!(0.05));
        for refuse in ["0", "-1", "1.234", "abc", "1'500", ""] {
            assert!(montant_de_l_acompte(refuse).is_err(), "{refuse}");
        }
    }

    #[test]
    fn sequence_de_un_a_trois() {
        assert_eq!(sequence_de_l_acompte(1).unwrap(), 1);
        assert_eq!(sequence_de_l_acompte(3).unwrap(), 3);
        for refuse in [0, 4, -1, 300] {
            assert!(sequence_de_l_acompte(refuse).is_err(), "{refuse}");
        }
    }

    #[test]
    fn note_rognee_videe_bornee() {
        assert_eq!(
            note_de_l_acompte(Some("  x  ")).unwrap().as_deref(),
            Some("x")
        );
        assert_eq!(note_de_l_acompte(Some("   ")).unwrap(), None);
        assert_eq!(note_de_l_acompte(None).unwrap(), None);
        assert!(note_de_l_acompte(Some(&"é".repeat(500))).is_ok());
        assert!(note_de_l_acompte(Some(&"é".repeat(501))).is_err());
    }
}
