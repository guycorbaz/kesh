//! Repository `vat_net_rates` — le taux net d'une activité TVA pour une année
//! civile (Story 86-1a, Epic 86 — TDFN et taux forfaitaires).
//!
//! **Multi-tenant** : toute requête filtre `company_id` ; le `company_id` d'un
//! taux écrit est celui de l'activité lue sous verrou (une activité d'une autre
//! société rend `NotFound`).
//!
//! **Concurrence** : les écritures s'appellent **sous le verrou de société**
//! (`bank_accounts::acquire_company_sentinel_lock`), pris par l'appelant ; ordre
//! des verrous : sentinelle → activité → taux nets.
//!
//! **Chemins d'écriture** (inventaire clos, fiche 86-1a) : [`upsert_in_tx`],
//! [`delete_in_tx`], `vat_activities::delete_in_tx` (les taux d'une activité
//! supprimée) — et l'import d'installation. Aucune garde de dépôt n'y viendra : un
//! taux modifié après le dépôt d'une période n'est pas refusé, la Story 86-5a2
//! rend un avertissement à la route (`VAT_NET_RATE_CHANGED_AFTER_FILING`).

use sqlx::{MySql, Transaction};

use super::vat_activities;
use crate::entities::{VatNetRate, VatNetRateFields};
use crate::errors::{DbError, map_db_error};

const VAT_NET_RATE_COLS: &str = "id, company_id, activity_id, year, method, rate, own_rate, \
     granted_on, afc_reference, version, created_at, updated_at";

/// Les taux d'une activité de la société, par année décroissante.
pub async fn list_for_activity<'e, E>(
    executor: E,
    company_id: i64,
    activity_id: i64,
) -> Result<Vec<VatNetRate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, VatNetRate>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_NET_RATE_COLS} FROM vat_net_rates \
         WHERE company_id = ? AND activity_id = ? ORDER BY year DESC"
    )))
    .bind(company_id)
    .bind(activity_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Le taux net d'une activité de la société pour une année, ou `None`. Lu par
/// Story 86-1b, sous le verrou de société, pour la valeur « avant » de l'audit
/// `vat_net_rate.set` (C-1-20).
pub async fn find_for_activity_year<'e, E>(
    executor: E,
    company_id: i64,
    activity_id: i64,
    year: i16,
) -> Result<Option<VatNetRate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, VatNetRate>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_NET_RATE_COLS} FROM vat_net_rates \
         WHERE company_id = ? AND activity_id = ? AND year = ?"
    )))
    .bind(company_id)
    .bind(activity_id)
    .bind(year)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Tous les taux nets d'une année pour la société, en une requête, triés par
/// activité (la lecture de la saisie, Story 86-3, et du formulaire, Story
/// 86-5a1).
pub async fn list_for_company_year<'e, E>(
    executor: E,
    company_id: i64,
    year: i16,
) -> Result<Vec<VatNetRate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, VatNetRate>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_NET_RATE_COLS} FROM vat_net_rates \
         WHERE company_id = ? AND year = ? ORDER BY activity_id"
    )))
    .bind(company_id)
    .bind(year)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Tous les taux nets de la société, en une requête, triés par activité puis par
/// année décroissante (l'export CSV global ; revue de code P2, L5).
pub async fn list_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<VatNetRate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, VatNetRate>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_NET_RATE_COLS} FROM vat_net_rates \
         WHERE company_id = ? ORDER BY activity_id, year DESC"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Les taux d'une activité, verrouillés (`FOR UPDATE`), par année décroissante
/// (suppression de l'activité, pour l'audit).
pub(crate) async fn lock_for_activity_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    activity_id: i64,
) -> Result<Vec<VatNetRate>, DbError> {
    sqlx::query_as::<_, VatNetRate>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_NET_RATE_COLS} FROM vat_net_rates \
         WHERE company_id = ? AND activity_id = ? ORDER BY year DESC FOR UPDATE"
    )))
    .bind(company_id)
    .bind(activity_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Le taux d'une activité pour une année, verrouillé (`FOR UPDATE`).
async fn lock_one_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    activity_id: i64,
    year: i16,
) -> Result<Option<VatNetRate>, DbError> {
    sqlx::query_as::<_, VatNetRate>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_NET_RATE_COLS} FROM vat_net_rates \
         WHERE company_id = ? AND activity_id = ? AND year = ? FOR UPDATE"
    )))
    .bind(company_id)
    .bind(activity_id)
    .bind(year)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Écrit le taux d'une activité pour une année : **création** sans version
/// (aucun taux pour l'année), **remplacement** avec la version égale du taux
/// existant ; sinon `OptimisticLockConflict` (patron de `put_year`). **Sous le
/// verrou de société**, après validation (`valider_taux_net`). L'activité est lue
/// `FOR UPDATE` dans la société (absente ou d'une autre société → `NotFound`).
/// Rend le taux écrit.
pub async fn upsert_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    activity_id: i64,
    year: i16,
    f: &VatNetRateFields,
    expected_version: Option<i32>,
) -> Result<VatNetRate, DbError> {
    let activite = vat_activities::lock_for_company_in_tx(tx, company_id, activity_id).await?;
    let existant = lock_one_in_tx(tx, activite.company_id, activity_id, year).await?;
    match (&existant, expected_version) {
        (None, None) => {
            sqlx::query(
                "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate, \
                    own_rate, granted_on, afc_reference, version) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0)",
            )
            .bind(activite.company_id)
            .bind(activity_id)
            .bind(year)
            .bind(f.method.as_str())
            .bind(f.rate)
            .bind(f.own_rate)
            .bind(f.granted_on)
            .bind(f.afc_reference.as_deref())
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?;
        }
        (Some(e), Some(v)) if e.version == v => {
            let rows = sqlx::query(
                "UPDATE vat_net_rates SET method = ?, rate = ?, own_rate = ?, granted_on = ?, \
                    afc_reference = ?, version = version + 1 \
                 WHERE id = ? AND company_id = ? AND version = ?",
            )
            .bind(f.method.as_str())
            .bind(f.rate)
            .bind(f.own_rate)
            .bind(f.granted_on)
            .bind(f.afc_reference.as_deref())
            .bind(e.id)
            .bind(activite.company_id)
            .bind(v)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?
            .rows_affected();
            if rows == 0 {
                return Err(DbError::OptimisticLockConflict);
            }
        }
        _ => return Err(DbError::OptimisticLockConflict),
    }
    find_for_activity_year(&mut **tx, activite.company_id, activity_id, year)
        .await?
        .ok_or_else(|| {
            DbError::Invariant(format!(
                "vat_net_rate {activity_id}/{year} introuvable après écriture"
            ))
        })
}

/// Supprime le taux d'une activité pour une année, avec verrou optimiste.
/// **Sous le verrou de société.** Activité absente ou d'une autre société, ou
/// aucun taux pour l'année → `NotFound` ; version périmée →
/// `OptimisticLockConflict`. Rend le taux supprimé (la valeur « avant » de
/// `vat_net_rate.deleted`, Story 86-1b).
pub async fn delete_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    activity_id: i64,
    year: i16,
    expected_version: i32,
) -> Result<VatNetRate, DbError> {
    let activite = vat_activities::lock_for_company_in_tx(tx, company_id, activity_id).await?;
    let existant = lock_one_in_tx(tx, activite.company_id, activity_id, year)
        .await?
        .ok_or(DbError::NotFound)?;
    if existant.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    let rows =
        sqlx::query("DELETE FROM vat_net_rates WHERE id = ? AND company_id = ? AND version = ?")
            .bind(existant.id)
            .bind(activite.company_id)
            .bind(expected_version)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?
            .rows_affected();
    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }
    Ok(existant)
}
