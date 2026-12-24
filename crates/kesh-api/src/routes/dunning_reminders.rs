//! Routes des rappels débiteurs (Story 21-5a, #231) — données & éligibilité.
//!
//! - `GET  /api/v1/dunning/reminders` (Comptable+) : factures à rappeler, groupées par contact.
//! - `PUT  /api/v1/invoices/{id}/dunning-pause`  (Comptable+) : suspend les rappels.
//! - `PUT  /api/v1/invoices/{id}/dunning-resume` (Comptable+) : reprend les rappels.
//! - `POST /api/v1/invoices/{id}/reminders/manual` (Comptable+) : enregistre un rappel papier.
//! - `POST /api/v1/invoices/{id}/reminders/{reminderId}/cancel` (Admin) : annule un rappel (soft).
//! - `GET  /api/v1/invoices/{id}/reminders` (tous rôles) : historique des rappels.
//!
//! Scoping company systématique (anti-IDOR : cross-tenant → 404, jamais 403). L'envoi
//! e-mail (unitaire/lot) est **21-5b** ; le frontend **21-6**.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::{InvoiceReminder, NewInvoiceReminder, ReminderChannel};
use kesh_db::errors::DbError;
use kesh_db::repositories::{
    audit_log, dunning_eligibility, dunning_levels, invoice_reminders, invoices,
};

use crate::AppState;
use crate::audit::AuditActor;
use crate::dates_recues::borner;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;

// ---------- DTOs de réponse ----------

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderCandidateResponse {
    pub invoice_id: i64,
    pub invoice_number: Option<String>,
    pub due_date: chrono::NaiveDate,
    pub current_level: i16,
    pub next_level: Option<i16>,
    pub terminal: bool,
    pub last_reminder_at: Option<NaiveDateTime>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactGroup {
    pub contact_id: i64,
    pub contact_name: String,
    pub has_email: bool,
    pub invoices: Vec<ReminderCandidateResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderListResponse {
    pub groups: Vec<ContactGroup>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderResponse {
    pub id: i64,
    pub level_number: i16,
    pub fee_amount: Decimal,
    pub sent_at: NaiveDateTime,
    pub channel: String,
    pub sent_to: Option<String>,
    pub subject: String,
    pub body: String,
    pub note: Option<String>,
    pub cancelled_at: Option<NaiveDateTime>,
}

impl From<InvoiceReminder> for ReminderResponse {
    fn from(r: InvoiceReminder) -> Self {
        Self {
            id: r.id,
            level_number: r.level_number,
            fee_amount: r.fee_amount,
            sent_at: r.sent_at,
            channel: r.channel,
            sent_to: r.sent_to,
            subject: r.subject,
            body: r.body,
            note: r.note,
            cancelled_at: r.cancelled_at,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DunningPauseResponse {
    pub invoice_id: i64,
    pub dunning_paused_at: Option<NaiveDateTime>,
    pub dunning_paused_note: Option<String>,
    pub version: i32,
}

// ---------- DTOs de requête ----------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PauseBody {
    pub version: i32,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeBody {
    pub version: i32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualReminderBody {
    pub level_number: i16,
    /// Instant UTC sans suffixe de fuseau ; le refus du futur et la D29 le jugent au jour de Zurich.
    pub sent_at: NaiveDateTime,
    pub note: Option<String>,
    /// Story 67-1a (H-P2-1) — frais de ce rappel, de 0 aux frais du niveau, au
    /// centime ; absent → les frais du niveau.
    #[serde(default)]
    pub fee_amount: Option<Decimal>,
}

/// Les frais retenus pour un rappel **unitaire** (Story 67-1a, H-P2-1) — une seule
/// règle pour l'aperçu, l'envoi par e-mail et le rappel manuel : absents → les frais
/// du niveau ; présents → `0 ≤ f ≤ frais du niveau`, au centime, sinon
/// [`AppError::ReminderFeeAmountInvalid`] (400 `REMINDER_FEE_AMOUNT_INVALID`).
pub(crate) fn reminder_fee(
    requested: Option<Decimal>,
    level_fee: Decimal,
) -> Result<Decimal, AppError> {
    let Some(f) = requested else {
        return Ok(level_fee);
    };
    if f < Decimal::ZERO || f > level_fee || f.round_dp(2) != f {
        return Err(AppError::ReminderFeeAmountInvalid { level_fee });
    }
    Ok(f)
}

fn validate_version(version: i32) -> Result<(), AppError> {
    if version < 0 {
        return Err(AppError::Validation("version invalide".to_string()));
    }
    Ok(())
}

/// Longueur max d'une note de suspension (`invoices.dunning_paused_note VARCHAR(500)`).
const PAUSE_NOTE_MAX: usize = 500;
/// Longueur max d'une note de rappel manuel (`invoice_reminders.note TEXT`, borné par
/// hygiène applicative).
const REMINDER_NOTE_MAX: usize = 5000;

/// Rejette (400) une note dépassant `max` caractères. Délègue à
/// [`crate::helpers::validate_text_len`] (21-5b Pass 3 — la même garde est requise
/// sur `subject`/`body` du rappel e-mail ; une seule implémentation).
fn validate_note_len(note: &Option<String>, max: usize) -> Result<(), AppError> {
    match note {
        Some(n) => crate::helpers::validate_text_len(n, max, "note"),
        None => Ok(()),
    }
}

/// Convertit une `DbError` de `set_dunning_pause` en `AppError` (la reprise sur une
/// facture non suspendue remonte `InvalidInput("notPaused")`).
fn map_pause_error(e: DbError) -> AppError {
    match e {
        DbError::InvalidInput(code) if code == "notPaused" => AppError::InvoiceNotPaused,
        other => other.into(),
    }
}

// ---------- Handlers ----------

/// Liste des factures à rappeler, groupées par contact (Comptable+).
pub async fn list_reminders(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
) -> Result<Json<ReminderListResponse>, AppError> {
    // Story 35-5b (#929) — l'éligibilité se juge au jour de Zurich.
    let candidates = dunning_eligibility::list_reminder_candidates(
        &state.pool,
        current_user.company_id,
        state.horloge.aujourd_hui(),
    )
    .await?;

    // Groupage par contact (les candidates sont déjà ordonnées par nom de contact).
    let mut groups: Vec<ContactGroup> = Vec::new();
    for c in candidates {
        let candidate = ReminderCandidateResponse {
            invoice_id: c.invoice_id,
            invoice_number: c.invoice_number,
            due_date: c.due_date,
            current_level: c.current_level,
            next_level: c.next_level,
            terminal: c.terminal,
            last_reminder_at: c.last_reminder_at,
        };
        match groups.last_mut() {
            Some(g) if g.contact_id == c.contact_id => g.invoices.push(candidate),
            _ => groups.push(ContactGroup {
                contact_id: c.contact_id,
                contact_name: c.contact_name,
                has_email: c.has_email,
                invoices: vec![candidate],
            }),
        }
    }

    Ok(Json(ReminderListResponse { groups }))
}

/// Suspend les rappels d'une facture (Comptable+).
pub async fn pause_dunning(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(body): Json<PauseBody>,
) -> Result<Json<DunningPauseResponse>, AppError> {
    validate_version(body.version)?;
    validate_note_len(&body.note, PAUSE_NOTE_MAX)?;
    let invoice = invoices::set_dunning_pause(
        &state.pool,
        current_user.acteur(),
        id,
        current_user.company_id,
        body.version,
        true,
        body.note,
    )
    .await
    .map_err(map_pause_error)?;
    Ok(Json(DunningPauseResponse {
        invoice_id: invoice.id,
        dunning_paused_at: invoice.dunning_paused_at,
        dunning_paused_note: invoice.dunning_paused_note,
        version: invoice.version,
    }))
}

/// Reprend les rappels d'une facture suspendue (Comptable+).
pub async fn resume_dunning(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(body): Json<ResumeBody>,
) -> Result<Json<DunningPauseResponse>, AppError> {
    validate_version(body.version)?;
    let invoice = invoices::set_dunning_pause(
        &state.pool,
        current_user.acteur(),
        id,
        current_user.company_id,
        body.version,
        false,
        None,
    )
    .await
    .map_err(map_pause_error)?;
    Ok(Json(DunningPauseResponse {
        invoice_id: invoice.id,
        dunning_paused_at: invoice.dunning_paused_at,
        dunning_paused_note: invoice.dunning_paused_note,
        version: invoice.version,
    }))
}

/// Enregistre un rappel manuel (papier) — le cycle avance sans e-mail (Comptable+).
pub async fn record_manual_reminder(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(body): Json<ManualReminderBody>,
) -> Result<(StatusCode, Json<ReminderResponse>), AppError> {
    if body.level_number < 1 {
        return Err(AppError::Validation(
            "niveau de rappel invalide".to_string(),
        ));
    }
    // Garde : un JOUR de Zurich à venir gèlerait le cycle (D29 et éligibilité se jugent
    // au jour de Zurich). `sent_at`, un instant UTC naïf, est donc refusé à partir du début
    // du jour de Zurich suivant celui du serveur ; un instant encore à venir dans la journée
    // passe. Comparaison d'instants, sans convertir `sent_at` : `jour_suisse` paniquerait
    // pour un instant proche de `NaiveDateTime::MAX` (Story 102-1, #2042).
    if let Some(demain) = state.horloge.aujourd_hui().succ_opt()
        && body.sent_at.and_utc() >= kesh_core::horloge::debut_du_jour_suisse(demain)
    {
        return Err(AppError::ReminderDateInFuture);
    }
    // Story 33-4 — après le refus du futur, qui garde son code : reste le passé
    // que la base ne sait pas tenir.
    borner(body.sent_at.date(), "sentAt")?;
    validate_note_len(&body.note, REMINDER_NOTE_MAX)?;

    // Snapshot du frais du niveau visé (config courante).
    let level = dunning_levels::find_by_level_number(
        &state.pool,
        current_user.company_id,
        body.level_number,
    )
    .await?
    .ok_or(AppError::DunningLevelNotFound)?;
    // Story 67-1a (H-P2-1) : les frais saisis, contrôlés AVANT toute écriture.
    let fee_amount = reminder_fee(body.fee_amount, level.fee_amount)?;

    let subject = format!("Rappel manuel — niveau {}", body.level_number);
    let reminder_body = body.note.clone().unwrap_or_default();

    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("begin tx: {e}")))?;

    // Re-vérifie les gardes d'éligibilité SOUS VERROU (`FOR UPDATE`) dans la même tx
    // que l'insertion — évite un TOCTOU avec un `mark_as_paid` concurrent (AC 15).
    let invoice = invoices::find_scoped_for_update_in_tx(&mut tx, current_user.company_id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    if invoice.status != "validated" {
        return Err(AppError::InvoiceNotValidated);
    }
    if invoice.paid_at.is_some() {
        return Err(AppError::InvoiceAlreadyPaid);
    }

    // Story 67-1a — le dernier rappel non annulé du niveau, lu sous le verrou de la
    // facture (tout écrivain de rappels le tient d'abord) : il sert la garde de la
    // date (D29) et la règle de version (M-P3-1).
    let last = invoice_reminders::last_active_of_level_in_tx(
        &mut tx,
        current_user.company_id,
        id,
        body.level_number,
    )
    .await?;
    // D29 — un rappel ne se date pas d'avant le dernier de son niveau, au JOUR DE
    // ZURICH (celui que l'historique affiche) : `sent_at` est un instant UTC naïf.
    // Même jour, quelle que soit l'heure : accepté. Rien n'est encore écrit : le
    // refus abandonne la transaction.
    if let Some(l) = &last
        && kesh_core::horloge::jour_suisse(body.sent_at.and_utc())
            < kesh_core::horloge::jour_suisse(l.sent_at.and_utc())
    {
        return Err(AppError::ReminderSentBeforeLast {
            level_number: body.level_number,
            last_sent_at: l.sent_at,
        });
    }

    let created = invoice_reminders::insert_after_invoice_lock_in_tx(
        &mut tx,
        &NewInvoiceReminder {
            company_id: current_user.company_id,
            invoice_id: id,
            level_number: body.level_number,
            fee_amount,
            sent_at: body.sent_at,
            channel: ReminderChannel::Manual,
            sent_to: None,
            subject,
            body: reminder_body,
            note: body.note,
            actor_user_id: Some(current_user.user_id),
        },
        last.as_ref(),
    )
    .await?;

    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::from_current_user(
            &current_user,
            "invoice.reminder_sent",
            "invoice",
            id,
            Some(serde_json::json!({
                "reminderId": created.id,
                "levelNumber": created.level_number,
                "channel": "manual",
                // Story 67-1a (piste de contrôle) : les frais retenus et ceux du
                // niveau, pour qu'un frais réduit à la main se retrouve.
                "feeAmount": created.fee_amount,
                "levelFee": level.fee_amount,
            })),
        ),
    )
    .await?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("commit tx: {e}")))?;

    Ok((StatusCode::CREATED, Json(created.into())))
}

/// Annule (soft) un rappel envoyé par erreur (Admin). Idempotent.
pub async fn cancel_reminder(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((id, reminder_id)): Path<(i64, i64)>,
) -> Result<Json<ReminderResponse>, AppError> {
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(format!("begin tx: {e}")))?;

    // Story 67-1a (D12, M5) : verrou facture puis rappels, refus
    // `REMINDER_FEE_COLLECTED` tant que des frais sont encaissés sur la facture.
    let newly_cancelled =
        invoice_reminders::cancel_guarded_in_tx(&mut tx, current_user.company_id, id, reminder_id)
            .await?;
    let reminder =
        invoice_reminders::find_by_id_for_company(&mut tx, current_user.company_id, reminder_id)
            .await?
            .ok_or(DbError::NotFound)?;

    if newly_cancelled {
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::from_current_user(
                &current_user,
                "invoice.reminder_cancelled",
                "invoice",
                id,
                Some(serde_json::json!({
                    "reminderId": reminder_id,
                    "levelNumber": reminder.level_number,
                })),
            ),
        )
        .await?;
    }

    // Re-lecture pour refléter `cancelled_at` (posé cette tx ou déjà présent).
    let updated =
        invoice_reminders::find_by_id_for_company(&mut tx, current_user.company_id, reminder_id)
            .await?
            .ok_or(DbError::NotFound)?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("commit tx: {e}")))?;

    Ok(Json(updated.into()))
}

/// Historique des rappels d'une facture (tous rôles authentifiés).
pub async fn list_reminder_history(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<ReminderResponse>>, AppError> {
    // Vérification explicite d'appartenance de la facture au tenant (cohérent avec
    // record_manual_reminder) — 404 si absente/cross-tenant, en plus du scoping DB des rappels.
    invoices::find_by_id_with_lines(&state.pool, current_user.company_id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    let reminders =
        invoice_reminders::list_for_invoice(&state.pool, current_user.company_id, id).await?;
    Ok(Json(reminders.into_iter().map(Into::into).collect()))
}
