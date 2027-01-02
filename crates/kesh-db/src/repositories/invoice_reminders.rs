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
    sqlx::query_as::<_, InvoiceReminder>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM invoice_reminders WHERE id = ? AND company_id = ?"
    )))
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
    sqlx::query_as::<_, InvoiceReminder>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM invoice_reminders \
         WHERE company_id = ? AND invoice_id = ? ORDER BY sent_at DESC, id DESC"
    )))
    .bind(company_id)
    .bind(invoice_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Tous les rappels d'une company (export souveraineté / backup), ordonnés stable.
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<InvoiceReminder>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, InvoiceReminder>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM invoice_reminders WHERE company_id = ? ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Les **frais non encaissés** de chaque facture sous forme jointe, alias `uf`,
/// colonne `unpaid_fees` : `max(0, F − Σ invoice_settlements.fee_amount)` — la même
/// définition que [`unpaid_fees`].
///
/// **`F`, selon la D28** (le dernier rappel d'un niveau fait foi) : les frais du
/// **dernier rappel non annulé** de chaque niveau — plus grand `id`, l'ordre
/// d'enregistrement, jamais `sent_at` qu'un rappel manuel peut antidater —, sommés
/// sur les niveaux ; jamais un `MAX(fee_amount)`.
///
/// Tables dérivées sur toutes les factures, à joindre par `invoice_id` : la forme
/// que lisent la proposition du rapprochement, les candidates du règlement groupé et
/// le détail d'une facture (une sous-requête corrélée par ligne serait un N+1
/// déguisé). Non scopée par société : la jointure se fait sur une facture déjà
/// scopée. **Prérequis : la facture sous l'alias `i`.** Une facture sans rappel n'a
/// pas de ligne : lire `COALESCE(uf.unpaid_fees, 0)`.
///
/// **Coût assumé** (revue P1, LOW 5) : les tables dérivées agrègent les rappels et
/// les règlements de **toutes les sociétés** à chaque requête qui les joint ; le
/// résultat est juste (jointure par `invoice_id`), seul le coût grandit avec le
/// nombre total de rappels de l'installation. Aucune société n'est scopée ici, pour
/// garder une constante sans paramètre liée aux trois sites. À scoper (`company_id`
/// dans les deux agrégats) si une installation héberge un jour beaucoup de sociétés.
pub const UNPAID_FEES_JOIN_SQL: &str = "LEFT JOIN (SELECT f.invoice_id, \
         GREATEST(f.fees - COALESCE(c.collected, 0), 0) AS unpaid_fees \
     FROM (SELECT r.invoice_id, SUM(r.fee_amount) AS fees \
           FROM invoice_reminders r \
           JOIN (SELECT invoice_id, level_number, MAX(id) AS id FROM invoice_reminders \
                 WHERE cancelled_at IS NULL GROUP BY invoice_id, level_number) l ON l.id = r.id \
           GROUP BY r.invoice_id) f \
     LEFT JOIN (SELECT invoice_id, SUM(fee_amount) AS collected FROM invoice_settlements \
                GROUP BY invoice_id) c ON c.invoice_id = f.invoice_id) uf ON uf.invoice_id = i.id";

/// Les frais non encaissés d'**une** facture lus par [`UNPAID_FEES_JOIN_SQL`] — la
/// forme jointe, exposée pour que les tests la comparent à la forme scalaire
/// ([`unpaid_fees`]) : trois sites, une définition (AC 3). Scopée société ; 0 pour
/// une facture absente.
pub async fn unpaid_fees_joined<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
) -> Result<rust_decimal::Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let v: Option<rust_decimal::Decimal> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT COALESCE(uf.unpaid_fees, 0) FROM invoices i {UNPAID_FEES_JOIN_SQL} \
         WHERE i.id = ? AND i.company_id = ?"
    )))
    .bind(invoice_id)
    .bind(company_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)?;
    Ok(at_centime(v.unwrap_or(rust_decimal::Decimal::ZERO)))
}

/// Somme des frais des rappels non annulés, **dédupliquée par niveau** selon la D28
/// (les frais du dernier rappel non annulé de chaque niveau), en **excluant**
/// `exclude_level` (le niveau en cours d'envoi, dont les frais sont ajoutés à part
/// par l'appelant — évite le double comptage H2). 0 si aucun.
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

/// `F`, **tous niveaux** (Story 67-1a, D28) : les frais du dernier rappel non annulé
/// (plus grand `id`) de chaque niveau, sommés. Un niveau réémis compte une fois, et
/// pour les frais de son dernier rappel ; un rappel annulé est écarté (annuler le
/// dernier d'un niveau redonne la place au précédent). 0 si aucun.
///
/// Ce n'est pas encore ce qu'un paiement peut encaisser : voir [`unpaid_fees`], qui
/// retranche la part déjà encaissée.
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
    let sum: Option<rust_decimal::Decimal> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT SUM(r.fee_amount) {LAST_FEES_SCALAR_FROM}"
    )))
    .bind(company_id)
    .bind(invoice_id)
    .bind(exclude_level)
    .bind(exclude_level)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)?;
    Ok(sum.unwrap_or(rust_decimal::Decimal::ZERO))
}

/// Le `FROM … JOIN` de la forme scalaire de `F` (D28) pour une facture, un niveau
/// éventuellement exclu. Paramètres : `company_id`, `invoice_id`, `exclude_level`
/// (deux fois, `NULL` pour aucun).
const LAST_FEES_SCALAR_FROM: &str = "FROM invoice_reminders r \
     JOIN (SELECT level_number, MAX(id) AS id FROM invoice_reminders \
           WHERE company_id = ? AND invoice_id = ? AND cancelled_at IS NULL \
             AND (? IS NULL OR level_number <> ?) \
           GROUP BY level_number) l ON l.id = r.id";

/// **Les frais non encaissés** d'une facture (Story 67-1a) : `max(0, F − Σ
/// invoice_settlements.fee_amount)`, en une requête (un seul instantané). **La
/// seule fonction** que lisent le règlement manuel, l'acceptation d'un
/// rapprochement et le détail d'une facture ; la QR d'un rappel lit sa variante
/// [`unpaid_fees_if_sent`], la proposition et le groupe sa forme jointe
/// ([`UNPAID_FEES_JOIN_SQL`]). Un règlement annulé est supprimé : il ne compte pas.
///
/// Sous les verrous de la facture puis de ses rappels quand elle borne une
/// écriture du règlement manuel ; sur l'instantané, gardée par le contrôle de
/// version, à l'acceptation d'un rapprochement.
pub async fn unpaid_fees<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
) -> Result<rust_decimal::Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    unpaid_fees_inner(executor, company_id, invoice_id, None).await
}

/// [`unpaid_fees`] **tel qu'il sera après l'envoi** d'un rappel du niveau
/// `level_number` à `level_fee` (D28 : ce rappel devient le dernier de son niveau) :
/// `max(0, F des autres niveaux + level_fee − Σ fee_amount)`. C'est la part des
/// frais que porte la QR d'un rappel (D10), égale à [`unpaid_fees`] lu après
/// l'enregistrement, réémission à frais réduits comprise.
pub async fn unpaid_fees_if_sent<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
    level_number: i16,
    level_fee: rust_decimal::Decimal,
) -> Result<rust_decimal::Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    unpaid_fees_inner(
        executor,
        company_id,
        invoice_id,
        Some((level_number, level_fee)),
    )
    .await
}

async fn unpaid_fees_inner<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
    sent: Option<(i16, rust_decimal::Decimal)>,
) -> Result<rust_decimal::Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let (exclude_level, added) = match sent {
        Some((level, fee)) => (Some(level), fee),
        None => (None, rust_decimal::Decimal::ZERO),
    };
    let v: rust_decimal::Decimal = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT GREATEST( \
             COALESCE((SELECT SUM(r.fee_amount) {LAST_FEES_SCALAR_FROM}), 0) + ? \
             - COALESCE((SELECT SUM(fee_amount) FROM invoice_settlements \
                         WHERE company_id = ? AND invoice_id = ?), 0), \
             0)"
    )))
    .bind(company_id)
    .bind(invoice_id)
    .bind(exclude_level)
    .bind(exclude_level)
    .bind(added)
    .bind(company_id)
    .bind(invoice_id)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)?;
    Ok(at_centime(v))
}

/// Un montant de frais à deux décimales exactement (`0.00` sans frais) : les frais
/// sont tenus au centime, et l'API les rend sous cette forme. `pub(crate)` : le
/// compte client (`customer_accounts`, Story 72-1) rend ses frais sous la même forme.
pub(crate) fn at_centime(mut v: rust_decimal::Decimal) -> rust_decimal::Decimal {
    v.rescale(2);
    v
}

/// Le dernier rappel non annulé d'un niveau (plus grand `id`), ce que lisent la règle
/// de version (un rappel qui abaisse les frais de son niveau monte
/// `invoices.version`, M-P3-1) et la garde de la date d'envoi (D29).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastOfLevel {
    pub id: i64,
    pub fee_amount: rust_decimal::Decimal,
    /// Instant UTC naïf, tel que stocké.
    pub sent_at: chrono::NaiveDateTime,
}

/// [`LastOfLevel`] d'une facture et d'un niveau, sous la transaction de l'appelant —
/// **après le verrou de la facture** (tout écrivain de `invoice_reminders` le tient
/// d'abord : pas besoin de verrouiller les rappels). `None` si le niveau n'a aucun
/// rappel non annulé.
pub async fn last_active_of_level_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
    level_number: i16,
) -> Result<Option<LastOfLevel>, DbError> {
    let row: Option<(i64, rust_decimal::Decimal, chrono::NaiveDateTime)> = sqlx::query_as(
        "SELECT id, fee_amount, sent_at FROM invoice_reminders \
         WHERE company_id = ? AND invoice_id = ? AND level_number = ? \
           AND cancelled_at IS NULL \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(company_id)
    .bind(invoice_id)
    .bind(level_number)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(row.map(|(id, fee_amount, sent_at)| LastOfLevel {
        id,
        fee_amount,
        sent_at,
    }))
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

/// Le niveau courant d'une facture (`0` sans rappel) et l'instant de son dernier rappel, sous tx : les
/// rappels **non annulés**, tous canaux ; l'instant est celui du plus récent, quel que soit son niveau
/// (Story 118-8, #2272 : ce qu'il faut au lot pour juger comme la liste).
pub async fn current_level_and_last_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
) -> Result<(i16, Option<chrono::NaiveDateTime>), DbError> {
    let (niveau, dernier): (Option<i16>, Option<chrono::NaiveDateTime>) = sqlx::query_as(
        "SELECT MAX(level_number), MAX(sent_at) FROM invoice_reminders \
         WHERE company_id = ? AND invoice_id = ? AND cancelled_at IS NULL",
    )
    .bind(company_id)
    .bind(invoice_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok((niveau.unwrap_or(0), dernier))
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

/// Enregistre un rappel **sous le verrou de la facture, déjà pris par l'appelant**
/// (Story 67-1a, M-P3-1) : insertion, puis — si ses frais sont **strictement
/// inférieurs** à ceux de `last`, le dernier rappel non annulé de son niveau lu par
/// l'appelant sous le même verrou ([`last_active_of_level_in_tx`]) — la montée de
/// `invoices.version` dans la même transaction. D28 : le rappel enregistré devient le dernier de
/// son niveau, si bien qu'un frais réduit **baisse** les frais non encaissés ;
/// l'acceptation d'un rapprochement ou un règlement groupé lus avant doivent alors
/// échouer à leur contrôle de version, faute de quoi ils encaisseraient plus que la
/// borne relue. Un rappel qui monte ou garde les frais ne change pas la version.
pub async fn insert_after_invoice_lock_in_tx(
    tx: &mut Transaction<'_, MySql>,
    new: &NewInvoiceReminder,
    last: Option<&LastOfLevel>,
) -> Result<InvoiceReminder, DbError> {
    let created = insert_in_tx(tx, new).await?;
    if last.is_some_and(|l| new.fee_amount < l.fee_amount) {
        sqlx::query(
            "UPDATE invoices SET version = version + 1, updated_at = NOW(3) \
             WHERE id = ? AND company_id = ?",
        )
        .bind(new.invoice_id)
        .bind(new.company_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    }
    Ok(created)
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
/// **Cas limite assumé** (revue P1, LOW 9) : annuler un **dernier rappel à frais
/// nuls** quand le précédent du niveau valait davantage **relève** les frais non
/// encaissés (`F` remonte) sans monter la version. C'est le sens sûr : une
/// acceptation lue avant refuse (montant exact non atteint) ou envoie l'excédent à
/// l'écart sous plafond ; elle n'encaisse jamais plus que ce qui est dû.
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
