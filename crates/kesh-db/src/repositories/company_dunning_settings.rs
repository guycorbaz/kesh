//! Repository du singleton `company_dunning_settings` + seed idempotent des niveaux
//! par défaut.
//!
//! Calqué sur `company_invoice_settings` : get-or-create via `INSERT IGNORE` + `SELECT`
//! (course absorbée par le PK `company_id`), verrou optimiste `version`, no-op KF-004,
//! audit. `seeded_at` n'est jamais piloté par `update` — uniquement par [`ensure_seeded_in_tx`].

use crate::entities::audit_log::NewAuditLogEntry;
use crate::entities::{CompanyDunningSettings, CompanyDunningSettingsUpdate};
use crate::errors::{DbError, map_db_error};
use crate::repositories::{audit_log, bank_accounts};
use sqlx::{MySql, MySqlPool, Transaction};

const COLUMNS: &str = "company_id, grace_period_days, fee_income_account_id, seeded_at, version, \
     created_at, updated_at";

/// La grâce d'une société **sans ligne de réglages** (Story 118-8, #2272) : celle que la ligne aurait
/// si elle était créée. C'est le `DEFAULT` de `company_dunning_settings.grace_period_days`
/// (migration 20260714000001), que le seed ne réécrit jamais (H1 code-review) ; le test
/// `default_grace_is_the_column_default` tient les deux ensemble.
pub const DEFAULT_GRACE_PERIOD_DAYS: i32 = 5;

fn settings_snapshot_json(s: &CompanyDunningSettings) -> serde_json::Value {
    serde_json::json!({
        "companyId": s.company_id,
        "gracePeriodDays": s.grace_period_days,
        "feeIncomeAccountId": s.fee_income_account_id,
        "seededAt": s.seeded_at,
        "version": s.version,
    })
}

fn is_no_op_change(
    before: &CompanyDunningSettings,
    changes: &CompanyDunningSettingsUpdate,
) -> bool {
    before.grace_period_days == changes.grace_period_days
        && changes
            .fee_income_account_id
            .is_none_or(|wanted| wanted == before.fee_income_account_id)
}

/// Source unique du SELECT de la ligne de réglages ; `suffixe` : `""` ou
/// `" FOR UPDATE"`.
fn select_sql(suffixe: &str) -> String {
    format!("SELECT {COLUMNS} FROM company_dunning_settings WHERE company_id = ?{suffixe}")
}

/// Lit la ligne de réglages de relance, **sans l'écrire ni la verrouiller** (Story
/// 110-5, #465 : l'export de souveraineté la lit dans son instantané en lecture
/// seule, où `get_or_create_default*` — `INSERT IGNORE`, `FOR UPDATE` — n'entrent
/// pas). Même requête que [`get_or_create_default_in_tx`], sans `INSERT` ni
/// `FOR UPDATE` ; `None` si la société n'a pas encore de ligne.
pub async fn find_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Option<CompanyDunningSettings>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, CompanyDunningSettings>(sqlx::AssertSqlSafe(select_sql("")))
        .bind(company_id)
        .fetch_optional(executor)
        .await
        .map_err(map_db_error)
}

/// Get-or-create au niveau pool. MIRROR : garder synchronisé avec la variante `_in_tx`.
pub async fn get_or_create_default(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<CompanyDunningSettings, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let settings = get_or_create_default_in_tx(&mut tx, company_id).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(settings)
}

/// Get-or-create sous transaction (verrouille la row `FOR UPDATE`). MIRROR de
/// [`get_or_create_default`].
pub async fn get_or_create_default_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
) -> Result<CompanyDunningSettings, DbError> {
    sqlx::query("INSERT IGNORE INTO company_dunning_settings (company_id) VALUES (?)")
        .bind(company_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    sqlx::query_as::<_, CompanyDunningSettings>(sqlx::AssertSqlSafe(select_sql(" FOR UPDATE")))
        .bind(company_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)
}

/// Met à jour la grâce (verrou optimiste + no-op KF-004 + audit). `seeded_at`
/// n'est jamais modifié ici.
pub async fn update(
    pool: &MySqlPool,
    company_id: i64,
    expected_version: i32,
    user_id: i64,
    changes: CompanyDunningSettingsUpdate,
) -> Result<CompanyDunningSettings, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    // Story 90-3 (#1876) : le verrou sentinelle de la société d'abord (même ordre que le
    // seed et les écritures de niveaux : sentinelle, puis réglages), pour que l'effacement
    // du compte et l'ajout de frais à un niveau se sérialisent.
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;

    sqlx::query("INSERT IGNORE INTO company_dunning_settings (company_id) VALUES (?)")
        .bind(company_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

    let before = sqlx::query_as::<_, CompanyDunningSettings>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM company_dunning_settings WHERE company_id = ?"
    )))
    .bind(company_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_db_error)?;

    if before.version != expected_version {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::OptimisticLockConflict);
    }

    if is_no_op_change(&before, &changes) {
        tx.rollback().await.map_err(map_db_error)?;
        return Ok(before);
    }

    // Story 90-3 (#1876) : effacer RÉELLEMENT un compte désigné (même devenu
    // inutilisable) est refusé tant qu'un niveau porte des frais. Un `null` sur une
    // installation déjà sans compte n'efface rien et passe ; la grâce seule (`None`)
    // aussi. Placé après la version (409) et le no-op.
    if changes.fee_income_account_id == Some(None)
        && before.fee_income_account_id.is_some()
        && any_level_has_fee(&mut tx, company_id).await?
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::DunningFeeAccountRequired);
    }

    // Story 67-1a (D2) : `None` = inchangé. Un compte désigné est contrôlé sous
    // verrou ; effacer la désignation (`Some(None)`) ne l'est pas.
    let fee_income_account_id = changes
        .fee_income_account_id
        .unwrap_or(before.fee_income_account_id);
    if let Some(account_id) = fee_income_account_id
        && Some(account_id) != before.fee_income_account_id
    {
        let usable = usable_fee_income_account(&mut tx, company_id, account_id).await?;
        let claim = sqlx::query_scalar::<_, Option<i64>>(
            "SELECT default_receivable_account_id FROM company_invoice_settings WHERE company_id = ?",
        )
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?
        .flatten();
        if usable.is_none() || claim == Some(account_id) {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::DunningFeeAccountInvalid { account_id });
        }
    }

    let rows = sqlx::query(
        "UPDATE company_dunning_settings SET grace_period_days = ?, fee_income_account_id = ?, \
         version = version + 1 WHERE company_id = ? AND version = ?",
    )
    .bind(changes.grace_period_days)
    .bind(fee_income_account_id)
    .bind(company_id)
    .bind(expected_version)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::OptimisticLockConflict);
    }

    let after = sqlx::query_as::<_, CompanyDunningSettings>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM company_dunning_settings WHERE company_id = ?"
    )))
    .bind(company_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_db_error)?;

    let details = serde_json::json!({
        "before": settings_snapshot_json(&before),
        "after": settings_snapshot_json(&after),
    });
    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::user(
            user_id,
            "company_dunning_settings.updated",
            "company_dunning_settings",
            company_id,
            Some(details),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }

    tx.commit().await.map_err(map_db_error)?;
    Ok(after)
}

/// Le compte de produit d'un compte donné, s'il est **utilisable** pour les frais de
/// rappel : de la société, actif, imputable, de type produit, en CHF — verrouillé
/// `FOR UPDATE`. `None` sinon. Cœur commun de l'écriture des réglages et de
/// [`fee_income_account_for_write`].
async fn usable_fee_income_account(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    account_id: i64,
) -> Result<Option<i64>, DbError> {
    sqlx::query_scalar::<_, i64>(
        "SELECT id FROM accounts WHERE id = ? AND company_id = ? AND active = TRUE \
         AND postable = TRUE AND account_type = ? AND currency IS NULL FOR UPDATE",
    )
    .bind(account_id)
    .bind(company_id)
    .bind(crate::entities::AccountType::Revenue)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Le compte de produit des frais de rappel, **relu au moment d'écrire** un règlement
/// qui porte des frais (Story 67-1a, D2, M4) : désigné dans les réglages de rappel,
/// et encore utilisable (actif, imputable, produit, CHF), verrouillé `FOR UPDATE`.
///
/// Absent ou inutilisable → [`DbError::DunningFeeAccountNotConfigured`]. ⛔ Jamais de
/// repli sur un compte déduit. Que ce compte ne soit pas la créance se vérifie par
/// l'appelant (`refuse_if_claim_account`, rôle `DunningFeeIncome`).
///
/// **Ordres de verrous** (revue P1, LOW 6, assumés) : le règlement groupé et
/// `accept_one_invoice` prennent ce compte `FOR UPDATE` **avant** l'`UPDATE
/// invoices`, alors que `settle_invoice` prend la facture d'abord — le même motif
/// existe déjà avec le compte d'arrondi. Et le changement de devise d'un compte
/// prend `company_dunning_settings` en partage après le compte, alors que `update`
/// prend les réglages puis le compte. Dans les deux cas MariaDB détecte
/// l'interblocage : l'une des deux transactions est rejouée ou refusée, jamais
/// bloquée ni écrite à moitié.
pub async fn fee_income_account_for_write(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
) -> Result<i64, DbError> {
    let designated: Option<Option<i64>> = sqlx::query_scalar(
        "SELECT fee_income_account_id FROM company_dunning_settings WHERE company_id = ?",
    )
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let Some(account_id) = designated.flatten() else {
        return Err(DbError::DunningFeeAccountNotConfigured);
    };
    usable_fee_income_account(conn, company_id, account_id)
        .await?
        .ok_or(DbError::DunningFeeAccountNotConfigured)
}

/// Story 90-3 (#1876) — **des frais de rappel ne s'enregistrent pas sans compte de
/// produit des frais utilisable**. À appeler dans la transaction qui écrit un niveau,
/// sous le verrou sentinelle de la société, **avant** l'écriture.
///
/// `fee` ≤ 0.00 → `Ok` sans rien lire. Sinon, le compte est relu comme au règlement
/// ([`fee_income_account_for_write`] : désigné, de la société, actif, imputable, de
/// produit, en CHF) ; son absence devient [`DbError::DunningFeeAccountRequired`]. Aucune
/// autre erreur n'est convertie.
///
/// Le contrôle vit dans les handlers de niveaux, non dans `dunning_levels::create_for_company`
/// ni `update_for_company`, que les fixtures de test appellent directement.
pub async fn require_fee_account_for_fee(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    fee: rust_decimal::Decimal,
) -> Result<(), DbError> {
    if fee <= rust_decimal::Decimal::ZERO {
        return Ok(());
    }
    match fee_income_account_for_write(conn, company_id).await {
        Ok(_) => Ok(()),
        Err(DbError::DunningFeeAccountNotConfigured) => Err(DbError::DunningFeeAccountRequired),
        Err(e) => Err(e),
    }
}

/// Un niveau de rappel de la société porte-t-il des frais (> 0.00) ? (Story 90-3.)
async fn any_level_has_fee(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
) -> Result<bool, DbError> {
    sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM dunning_levels WHERE company_id = ? AND fee_amount > 0)",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Niveaux par défaut seedés au premier accès : (délai depuis étape précédente, frais CHF).
/// 1er rappel +10j, 2e +10j, dernier rappel +10j (D7), **tous sans frais** (Story 90-3,
/// #1876, décision Q1 = A du Project Lead) : des frais exigent un compte de produit des
/// frais utilisable, que l'administrateur désigne avant de les fixer.
const DEFAULT_LEVELS: [(i32, &str); 3] = [(10, "0.00"), (10, "0.00"), (10, "0.00")];

/// Seed idempotent des 3 niveaux par défaut + grâce, SOUS sentinel lock (D7).
///
/// - Prend le sentinel lock company (sérialise avec les mutations CRUD dunning).
/// - Crée la row settings si absente (`get_or_create_default_in_tx`).
/// - **Si `seeded_at IS NULL`** : insère les 3 niveaux, **sauf si la société en a déjà
///   un** (créé par l'API avant le premier accès, #2290) : ses niveaux ne changent pas et
///   aucun n'est ajouté ; puis pose `seeded_at = NOW()` dans les deux cas.
/// - **Si `seeded_at IS NOT NULL`** : no-op (déjà seedé une fois → une table `dunning_levels`
///   vide = désactivation VOLONTAIRE, pas de résurrection).
///
/// ⚠️ Le seed **NE touche PAS `grace_period_days`** (H1 code-review) : la grâce par défaut
/// (5) vient du DEFAULT DB posé à la création de la row (`INSERT IGNORE`). Réécrire la grâce
/// ici écraserait silencieusement une valeur déjà personnalisée par un `update()` antérieur
/// (cas `PUT` avant le 1er `GET`) — perte de donnée sans piste d'audit.
///
/// Idempotent et race-safe : deux appels concurrents se sérialisent sur le sentinel lock ;
/// le second voit `seeded_at` posé et ne re-seede pas.
pub async fn ensure_seeded_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
) -> Result<CompanyDunningSettings, DbError> {
    bank_accounts::acquire_company_sentinel_lock(tx, company_id).await?;
    let settings = get_or_create_default_in_tx(tx, company_id).await?;

    if settings.seeded_at.is_some() {
        return Ok(settings);
    }

    let has_levels: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM dunning_levels WHERE company_id = ?)")
            .bind(company_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(map_db_error)?;
    let to_insert: &[(i32, &str)] = if has_levels { &[] } else { &DEFAULT_LEVELS };
    for (level_idx, (delay_days, fee)) in to_insert.iter().enumerate() {
        let level_number = (level_idx + 1) as i16;
        let fee: rust_decimal::Decimal = fee.parse().expect("frais de niveau par défaut valide");
        sqlx::query(
            "INSERT INTO dunning_levels (company_id, level_number, delay_days, fee_amount, version) \
             VALUES (?, ?, ?, ?, 0)",
        )
        .bind(company_id)
        .bind(level_number)
        .bind(delay_days)
        .bind(fee)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    }

    // NE PAS toucher grace_period_days (H1) — voir doc de la fonction.
    sqlx::query(
        "UPDATE company_dunning_settings \
         SET seeded_at = NOW(3), version = version + 1 \
         WHERE company_id = ?",
    )
    .bind(company_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;

    // Relire l'état post-seed.
    sqlx::query_as::<_, CompanyDunningSettings>(sqlx::AssertSqlSafe(select_sql("")))
        .bind(company_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)
}
