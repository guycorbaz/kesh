//! Repository de l'historique des rappels débiteurs (`invoice_reminders`).
//!
//! Table **append-only** : jamais de `DELETE`/`UPDATE` destructif — l'annulation d'un
//! envoi accidentel est un `cancelled_at` SOFT (préserve la preuve pré-contentieuse).
//! Le **niveau courant** d'une facture = `MAX(level_number)` des rappels **non-annulés**
//! (PAS un COUNT — permet le ré-envoi et le rappel manuel à niveau choisi sans fausser
//! la cadence, D18). Toutes les lectures/écritures sont scopées `company_id` (anti-IDOR :
//! cross-tenant → vide / not-found, jamais 403).

use crate::entities::{InvoiceReminder, NewInvoiceReminder};
use crate::errors::{DbError, map_db_error};
use sqlx::{MySql, MySqlPool, Transaction};

const COLUMNS: &str = "id, company_id, invoice_id, level_number, fee_amount, sent_at, channel, \
     sent_to, subject, body, note, actor_user_id, cancelled_at, created_at";

/// Un rappel par id, scopé company, sous tx (pour l'annulation Admin).
pub async fn find_by_id_for_company(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<InvoiceReminder>, DbError> {
    sqlx::query_as::<_, InvoiceReminder>(&format!(
        "SELECT {COLUMNS} FROM invoice_reminders WHERE id = ? AND company_id = ?"
    ))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Historique complet d'une facture (annulés inclus, distinguables par `cancelled_at`),
/// le plus récent d'abord. Scopé company.
pub async fn list_for_invoice(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
) -> Result<Vec<InvoiceReminder>, DbError> {
    sqlx::query_as::<_, InvoiceReminder>(&format!(
        "SELECT {COLUMNS} FROM invoice_reminders \
         WHERE company_id = ? AND invoice_id = ? ORDER BY sent_at DESC, id DESC"
    ))
    .bind(company_id)
    .bind(invoice_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Tous les rappels d'une company (export souveraineté / backup), ordonnés stable.
pub async fn list_all_by_company(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<Vec<InvoiceReminder>, DbError> {
    sqlx::query_as::<_, InvoiceReminder>(&format!(
        "SELECT {COLUMNS} FROM invoice_reminders WHERE company_id = ? ORDER BY id"
    ))
    .bind(company_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Somme des frais des rappels non-annulés, **dédupliquée par niveau** (un même niveau
/// ré-émis — D18 — ne compte le frais qu'UNE fois : `MAX(fee_amount)`), en **excluant**
/// `exclude_level` (le niveau en cours d'envoi, dont le frais de config est ajouté à part
/// par l'appelant — évite le double comptage H2). Pour `{totalDue}` (21-5b). 0 si aucun.
///
/// Générique sur l'exécuteur (Story 25-4-b2) : les montants d'un rappel se lisent
/// dans UNE transaction, avec le reste dû et le réglé, pour voir le même instantané.
pub async fn sum_fees_deduped_excluding<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
    exclude_level: i16,
) -> Result<rust_decimal::Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sum_fees_deduped_inner(executor, company_id, invoice_id, Some(exclude_level)).await
}

/// Somme des frais des rappels non-annulés, dédupliquée par niveau, **tous niveaux**
/// (Story 67-1a, M-P5-2) : `F`, la borne des frais qu'un paiement peut encaisser, la
/// part des frais dans la QR d'un rappel et dans la proposition du rapprochement. Un
/// niveau ré-émis compte **une fois** (`MAX(fee_amount)` par niveau) ; un rappel
/// annulé (`cancelled_at` posé) est écarté. 0 si aucun.
///
/// Même exécuteur générique que [`sum_fees_deduped_excluding`] : dans une
/// transaction, après [`lock_for_invoice_in_tx`] pour un règlement.
pub async fn sum_fees_deduped<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
) -> Result<rust_decimal::Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sum_fees_deduped_inner(executor, company_id, invoice_id, None).await
}

async fn sum_fees_deduped_inner<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
    exclude_level: Option<i16>,
) -> Result<rust_decimal::Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let sum: Option<rust_decimal::Decimal> = sqlx::query_scalar(
        "SELECT SUM(fee) FROM ( \
            SELECT level_number, MAX(fee_amount) AS fee FROM invoice_reminders \
            WHERE company_id = ? AND invoice_id = ? AND cancelled_at IS NULL \
              AND (? IS NULL OR level_number <> ?) \
            GROUP BY level_number \
         ) t",
    )
    .bind(company_id)
    .bind(invoice_id)
    .bind(exclude_level)
    .bind(exclude_level)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)?;
    Ok(sum.unwrap_or(rust_decimal::Decimal::ZERO))
}

/// Verrouille (`FOR UPDATE`) les rappels d'une facture, annulés compris (Story
/// 67-1a, M5). **Ordre des verrous : la facture d'abord, puis ses rappels** — le
/// règlement et l'annulation d'un rappel les prennent dans cet ordre, si bien que
/// l'un attend l'autre au lieu de se croiser.
pub async fn lock_for_invoice_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
) -> Result<(), DbError> {
    sqlx::query(
        "SELECT id FROM invoice_reminders WHERE company_id = ? AND invoice_id = ? FOR UPDATE",
    )
    .bind(company_id)
    .bind(invoice_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(())
}

/// Niveau courant d'une facture = `MAX(level_number)` des rappels **non-annulés**
/// (0 si aucun), sous tx (calcul à faire sous le même verrou que l'insertion).
pub async fn current_level_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
) -> Result<i16, DbError> {
    let max: Option<i16> = sqlx::query_scalar(
        "SELECT MAX(level_number) FROM invoice_reminders \
         WHERE company_id = ? AND invoice_id = ? AND cancelled_at IS NULL",
    )
    .bind(company_id)
    .bind(invoice_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(max.unwrap_or(0))
}

/// Variante pool (lecture hors tx) — utile aux tests et lectures simples.
pub async fn current_level(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
) -> Result<i16, DbError> {
    let max: Option<i16> = sqlx::query_scalar(
        "SELECT MAX(level_number) FROM invoice_reminders \
         WHERE company_id = ? AND invoice_id = ? AND cancelled_at IS NULL",
    )
    .bind(company_id)
    .bind(invoice_id)
    .fetch_one(pool)
    .await
    .map_err(map_db_error)?;
    Ok(max.unwrap_or(0))
}

/// Append d'un rappel (manuel en 21-5a ; e-mail en 21-5b réutilisera ce chemin), sous tx.
/// Le caller écrit l'audit `invoice.reminder_sent` dans la MÊME tx.
pub async fn insert_in_tx(
    tx: &mut Transaction<'_, MySql>,
    new: &NewInvoiceReminder,
) -> Result<InvoiceReminder, DbError> {
    let result = sqlx::query(
        "INSERT INTO invoice_reminders \
         (company_id, invoice_id, level_number, fee_amount, sent_at, channel, sent_to, \
          subject, body, note, actor_user_id) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new.company_id)
    .bind(new.invoice_id)
    .bind(new.level_number)
    .bind(new.fee_amount)
    .bind(new.sent_at)
    .bind(new.channel.as_str())
    .bind(new.sent_to.as_deref())
    .bind(&new.subject)
    .bind(&new.body)
    .bind(new.note.as_deref())
    .bind(new.actor_user_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;

    find_by_id_for_company(tx, new.company_id, result.last_insert_id() as i64)
        .await?
        .ok_or_else(|| DbError::Invariant("rappel introuvable après insertion".into()))
}

/// Annulation d'un rappel **gardée** (Story 67-1a, D12, M5) — la seule que la route
/// d'annulation emploie : verrou de la facture, puis de ses rappels (même ordre que
/// le règlement), puis refus [`DbError::ReminderFeeCollected`] de **tout rappel non
/// annulé** de la facture dès que `Σ invoice_settlements.fee_amount > 0` : pour
/// revenir en arrière, on annule d'abord l'encaissement, puis les rappels (critère
/// confirmé par le Project Lead le 2026-11-30). Un rappel **déjà annulé** reste
/// idempotent, hors du refus. Un rappel à frais qui s'annule change ce que la
/// facture peut encaisser : `invoices.version` monte, pour que l'acceptation d'un
/// rapprochement lue sur son instantané soit refusée (invariant du règlement).
///
/// Facture ou rappel absents, ou d'une autre société/facture : `NotFound`.
/// Rend `true` si le rappel vient d'être annulé.
pub async fn cancel_guarded_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
    reminder_id: i64,
) -> Result<bool, DbError> {
    let locked: Option<i64> =
        sqlx::query_scalar("SELECT id FROM invoices WHERE id = ? AND company_id = ? FOR UPDATE")
            .bind(invoice_id)
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;
    locked.ok_or(DbError::NotFound)?;
    lock_for_invoice_in_tx(tx, company_id, invoice_id).await?;
    let reminder = find_by_id_for_company(tx, company_id, reminder_id)
        .await?
        .filter(|r| r.invoice_id == invoice_id)
        .ok_or(DbError::NotFound)?;
    if reminder.cancelled_at.is_some() {
        return Ok(false);
    }
    if crate::repositories::invoice_settlements::collected_fees(&mut **tx, company_id, invoice_id)
        .await?
        > rust_decimal::Decimal::ZERO
    {
        return Err(DbError::ReminderFeeCollected { invoice_id });
    }
    let cancelled = cancel_in_tx(tx, company_id, reminder_id).await?;
    if cancelled && reminder.fee_amount > rust_decimal::Decimal::ZERO {
        sqlx::query(
            "UPDATE invoices SET version = version + 1, updated_at = NOW(3) \
             WHERE id = ? AND company_id = ?",
        )
        .bind(invoice_id)
        .bind(company_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    }
    Ok(cancelled)
}

/// Annulation SOFT d'un rappel (Admin) : pose `cancelled_at = UTC_TIMESTAMP(6)`. Scopé
/// company. Idempotent : ne réécrit pas un `cancelled_at` déjà posé (garde `IS NULL`).
/// Retourne `true` si une ligne active a été annulée, `false` sinon (déjà annulé /
/// introuvable / cross-tenant). Le caller écrit l'audit `invoice.reminder_cancelled`.
pub async fn cancel_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<bool, DbError> {
    let rows = sqlx::query(
        "UPDATE invoice_reminders SET cancelled_at = UTC_TIMESTAMP(6) \
         WHERE id = ? AND company_id = ? AND cancelled_at IS NULL",
    )
    .bind(id)
    .bind(company_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    Ok(rows > 0)
}
