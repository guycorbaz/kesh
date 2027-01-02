//! Dépôt des immeubles et de leurs objets (Story 80-4a, #223).
//!
//! Patron de la fiche de bail (`leases.rs`) : verrou optimiste `version`, audit
//! dans la transaction, archivage et réactivation. Ce qui lui est propre :
//!
//! - **L'appartenance d'un objet** : il ne porte pas de société. Toute lecture
//!   d'un objet passe par [`units_sql`], seul endroit qui joint son immeuble et
//!   filtre sur `buildings.company_id`. Elle se lit **sans verrou** ; la ligne
//!   de l'objet se verrouille ensuite par son identifiant ([`lock_unit`]),
//!   jamais par la jointure, qui prendrait les deux lignes dans l'ordre du plan.
//! - **L'unicité** : la contrainte de la base décide, archivés compris ; aucune
//!   lecture préalable.
//! - **L'effacement d'un immeuble** le prend `FOR UPDATE`, puis compte ses
//!   objets par une lecture verrouillante ; l'ajout d'un objet lit l'immeuble
//!   `LOCK IN SHARE MODE`. La clé `RESTRICT` reste, inatteignable.
//!
//! **Interblocage connu** : changer le libellé d'un objet réécrit l'index unique
//! qui sert aussi la clé vers l'immeuble ; InnoDB prend alors un verrou partagé
//! sur l'immeuble **après** celui de l'objet, l'ordre inverse de l'effacement de
//! l'immeuble. La route rejoue les deux gestes (`kesh_db::retry`).

use kesh_core::buildings::{BuildingFields, BuildingUnitFields};
use sqlx::mysql::MySqlPool;
use sqlx::{Executor, MySql, Transaction};

use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::building::{
    Building, BuildingUnit, BuildingUnitWithBuilding, BuildingWithCount,
};
use crate::errors::{BuildingRefusal, DbError, map_db_error};
use crate::repositories::audit_log;

/// Colonnes de `buildings`, alias `b`.
const BUILDING_COLUMNS: &str =
    "b.id, b.company_id, b.name, b.address, b.active, b.version, b.created_at, b.updated_at";

/// Colonnes de `building_units`, alias `u`.
const UNIT_COLUMNS: &str = "u.id, u.building_id, u.label, u.unit_usage, u.description, \
    u.floor_area, u.volume, u.active, u.version, u.created_at, u.updated_at";

/// Le nombre d'objets d'un immeuble, archivés compris.
const UNIT_COUNT: &str =
    "(SELECT COUNT(*) FROM building_units n WHERE n.building_id = b.id) AS unit_count";

/// La lecture d'objets avec leur immeuble, **bornée à une société** (premier
/// paramètre lié) ; `rest` ajoute conditions et tri.
fn units_sql(rest: &str) -> String {
    format!(
        "SELECT {UNIT_COLUMNS}, b.name AS building_name, b.active AS building_active \
         FROM building_units u JOIN buildings b ON b.id = u.building_id \
         WHERE b.company_id = ? {rest}"
    )
}

fn building_json(b: &Building) -> serde_json::Value {
    serde_json::json!({
        "id": b.id,
        "companyId": b.company_id,
        "name": b.name,
        "address": b.address,
        "active": b.active,
        "version": b.version,
    })
}

fn unit_json(u: &BuildingUnitWithBuilding) -> serde_json::Value {
    let f = &u.unit;
    serde_json::json!({
        "id": f.id,
        "buildingId": f.building_id,
        "buildingName": u.building_name,
        "label": f.label,
        "usage": f.unit_usage,
        "description": f.description,
        "floorArea": f.floor_area.map(|d| d.to_string()),
        "volume": f.volume.map(|d| d.to_string()),
        "active": f.active,
        "version": f.version,
    })
}

async fn audit_building(
    tx: &mut Transaction<'_, MySql>,
    acteur: Acteur,
    action: &str,
    id: i64,
    details: serde_json::Value,
) -> Result<(), DbError> {
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(acteur, action, "building", id, Some(details)),
    )
    .await
    .map(|_| ())
}

async fn audit_unit(
    tx: &mut Transaction<'_, MySql>,
    acteur: Acteur,
    action: &str,
    id: i64,
    details: serde_json::Value,
) -> Result<(), DbError> {
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(acteur, action, "building_unit", id, Some(details)),
    )
    .await
    .map(|_| ())
}

/// Conclut la transaction : validée si `r` est `Ok`, annulée sinon.
pub(super) async fn conclude<T>(
    tx: Transaction<'_, MySql>,
    r: Result<T, DbError>,
) -> Result<T, DbError> {
    match r {
        Ok(v) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(v)
        }
        Err(e) => {
            // L'erreur du geste prime sur celle de l'annulation.
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Une violation de la contrainte d'unicité `key` devient `refusal` ; toute
/// autre erreur passe inchangée.
fn unique_to(key: &str, refusal: BuildingRefusal) -> impl Fn(sqlx::Error) -> DbError {
    move |e| match map_db_error(e) {
        DbError::UniqueConstraintViolation(m) if m.contains(key) => DbError::Building(refusal),
        other => other,
    }
}

fn name_taken(e: sqlx::Error) -> DbError {
    unique_to("uq_buildings_company_name", BuildingRefusal::NameTaken)(e)
}

fn label_taken(e: sqlx::Error) -> DbError {
    unique_to(
        "uq_building_units_building_label",
        BuildingRefusal::LabelTaken,
    )(e)
}

fn inserted_id(r: &sqlx::mysql::MySqlQueryResult) -> Result<i64, DbError> {
    i64::try_from(r.last_insert_id())
        .ok()
        .filter(|id| *id > 0)
        .ok_or_else(|| DbError::Invariant("last_insert_id invalide (immeubles)".into()))
}

// ---------------------------------------------------------------------------
// Immeubles
// ---------------------------------------------------------------------------

/// L'immeuble, sa ligne verrouillée : `FOR UPDATE`, ou partagée.
async fn lock_building(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    exclusive: bool,
) -> Result<Building, DbError> {
    let lock = if exclusive {
        "FOR UPDATE"
    } else {
        "LOCK IN SHARE MODE"
    };
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {BUILDING_COLUMNS} FROM buildings b WHERE b.id = ? AND b.company_id = ? {lock}"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)
}

async fn read_building<'e, E>(
    executor: E,
    company_id: i64,
    id: i64,
) -> Result<Option<BuildingWithCount>, DbError>
where
    E: Executor<'e, Database = MySql>,
{
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {BUILDING_COLUMNS}, {UNIT_COUNT} FROM buildings b \
         WHERE b.id = ? AND b.company_id = ?"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Relit l'immeuble qu'on vient d'écrire.
async fn reread_building(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<BuildingWithCount, DbError> {
    read_building(&mut **tx, company_id, id)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("immeuble {id} introuvable après écriture")))
}

/// Les immeubles de la société, triés par nom ; les archivés seulement si
/// `include_archived`.
pub async fn list(
    pool: &MySqlPool,
    company_id: i64,
    include_archived: bool,
) -> Result<Vec<BuildingWithCount>, DbError> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {BUILDING_COLUMNS}, {UNIT_COUNT} FROM buildings b \
         WHERE b.company_id = ? AND (b.active = TRUE OR ?) ORDER BY b.name, b.id"
    )))
    .bind(company_id)
    .bind(include_archived)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Un immeuble et ses objets, archivés compris, triés par libellé ; `None` s'il
/// n'existe pas dans la société.
pub async fn find(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<(BuildingWithCount, Vec<BuildingUnitWithBuilding>)>, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = async {
        let Some(building) = read_building(&mut *tx, company_id, id).await? else {
            return Ok(None);
        };
        let units = sqlx::query_as(sqlx::AssertSqlSafe(units_sql(
            "AND u.building_id = ? ORDER BY u.label, u.id",
        )))
        .bind(company_id)
        .bind(id)
        .fetch_all(&mut *tx)
        .await
        .map_err(map_db_error)?;
        Ok(Some((building, units)))
    }
    .await;
    conclude(tx, r).await
}

/// Crée un immeuble ; audit `building.created`.
pub async fn create(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    fields: &BuildingFields,
) -> Result<BuildingWithCount, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = async {
        let inserted =
            sqlx::query("INSERT INTO buildings (company_id, name, address) VALUES (?, ?, ?)")
                .bind(company_id)
                .bind(&fields.name)
                .bind(&fields.address)
                .execute(&mut *tx)
                .await
                .map_err(name_taken)?;
        let id = inserted_id(&inserted)?;
        let created = reread_building(&mut tx, company_id, id).await?;
        let details = building_json(&created.building);
        audit_building(&mut tx, acteur, "building.created", id, details).await?;
        Ok(created)
    }
    .await;
    conclude(tx, r).await
}

/// Modifie un immeuble **actif**. Ordre des refus : introuvable, archivé,
/// version périmée (même à corps identique). Sans changement, rien ne s'écrit,
/// ni version ni audit ; sinon audit `building.updated` (`{before, after}`).
pub async fn update(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    id: i64,
    version: i32,
    fields: &BuildingFields,
) -> Result<BuildingWithCount, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = async {
        let before = lock_building(&mut tx, company_id, id, true).await?;
        if !before.active {
            return Err(DbError::Building(BuildingRefusal::BuildingArchived));
        }
        if before.version != version {
            return Err(DbError::OptimisticLockConflict);
        }
        if before.name == fields.name && before.address == fields.address {
            return reread_building(&mut tx, company_id, id).await;
        }
        sqlx::query(
            "UPDATE buildings SET name = ?, address = ?, version = version + 1 \
             WHERE id = ? AND company_id = ?",
        )
        .bind(&fields.name)
        .bind(&fields.address)
        .bind(id)
        .bind(company_id)
        .execute(&mut *tx)
        .await
        .map_err(name_taken)?;
        let after = reread_building(&mut tx, company_id, id).await?;
        let details = serde_json::json!({
            "before": building_json(&before),
            "after": building_json(&after.building),
        });
        audit_building(&mut tx, acteur, "building.updated", id, details).await?;
        Ok(after)
    }
    .await;
    conclude(tx, r).await
}

/// Archive (`active = false`) ou réactive un immeuble, sans toucher ses objets ;
/// audit `building.archived` ou `building.reactivated`.
pub async fn set_active(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    id: i64,
    version: i32,
    active: bool,
) -> Result<BuildingWithCount, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = async {
        let before = lock_building(&mut tx, company_id, id, true).await?;
        if before.active == active {
            return Err(DbError::Building(if active {
                BuildingRefusal::BuildingNotArchived
            } else {
                BuildingRefusal::BuildingArchived
            }));
        }
        if before.version != version {
            return Err(DbError::OptimisticLockConflict);
        }
        sqlx::query(
            "UPDATE buildings SET active = ?, version = version + 1 \
             WHERE id = ? AND company_id = ?",
        )
        .bind(active)
        .bind(id)
        .bind(company_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        let after = reread_building(&mut tx, company_id, id).await?;
        let action = if active {
            "building.reactivated"
        } else {
            "building.archived"
        };
        let details = building_json(&after.building);
        audit_building(&mut tx, acteur, action, id, details).await?;
        Ok(after)
    }
    .await;
    conclude(tx, r).await
}

/// Efface un immeuble **sans objet**, actif ou archivé ; audit
/// `building.deleted`. Un objet, même archivé → [`BuildingRefusal::InUse`].
///
/// Le compte des objets est une lecture **verrouillante** : elle voit un objet
/// validé pendant l'attente du verrou de l'immeuble, et interdit d'en ajouter.
pub async fn delete(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    id: i64,
    version: i32,
) -> Result<(), DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = async {
        let before = lock_building(&mut tx, company_id, id, true).await?;
        if before.version != version {
            return Err(DbError::OptimisticLockConflict);
        }
        let unit_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM building_units WHERE building_id = ? LOCK IN SHARE MODE",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if unit_count > 0 {
            return Err(DbError::Building(BuildingRefusal::InUse { unit_count }));
        }
        sqlx::query("DELETE FROM buildings WHERE id = ? AND company_id = ?")
            .bind(id)
            .bind(company_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        audit_building(
            &mut tx,
            acteur,
            "building.deleted",
            id,
            building_json(&before),
        )
        .await
    }
    .await;
    conclude(tx, r).await
}

// ---------------------------------------------------------------------------
// Objets
// ---------------------------------------------------------------------------

/// Un objet de la société et son immeuble, **sans verrou**.
async fn read_unit(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<BuildingUnitWithBuilding, DbError> {
    sqlx::query_as(sqlx::AssertSqlSafe(units_sql("AND u.id = ?")))
        .bind(company_id)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)
}

/// L'objet, sa **seule** ligne verrouillée `FOR UPDATE`, après contrôle de la
/// société par [`read_unit`]. L'état de l'immeuble y est lu sans verrou : un
/// archivage de l'immeuble au même instant peut passer entre les deux, course
/// bénigne et assumée.
async fn lock_unit(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<BuildingUnitWithBuilding, DbError> {
    let found = read_unit(tx, company_id, id).await?;
    let unit = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {UNIT_COLUMNS} FROM building_units u WHERE u.id = ? FOR UPDATE"
    )))
    .bind(id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)?;
    Ok(BuildingUnitWithBuilding { unit, ..found })
}

/// Tous les objets de la société, triés par immeuble puis libellé ;
/// `available_only` : seulement ceux qui sont actifs dans un immeuble actif.
pub async fn list_units(
    pool: &MySqlPool,
    company_id: i64,
    available_only: bool,
) -> Result<Vec<BuildingUnitWithBuilding>, DbError> {
    sqlx::query_as(sqlx::AssertSqlSafe(units_sql(
        "AND ((u.active = TRUE AND b.active = TRUE) OR NOT ?) ORDER BY b.name, b.id, u.label, u.id",
    )))
    .bind(company_id)
    .bind(available_only)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Ajoute un objet à un immeuble **actif** ; audit `building_unit.created`.
///
/// L'immeuble se lit en partage : l'ajout attend un effacement en cours, puis
/// rend `NotFound` si l'immeuble a disparu.
pub async fn create_unit(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    building_id: i64,
    fields: &BuildingUnitFields,
) -> Result<BuildingUnitWithBuilding, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = async {
        let building = lock_building(&mut tx, company_id, building_id, false).await?;
        if !building.active {
            return Err(DbError::Building(BuildingRefusal::BuildingArchived));
        }
        let inserted = sqlx::query(
            "INSERT INTO building_units \
             (building_id, label, unit_usage, description, floor_area, volume) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(building_id)
        .bind(&fields.label)
        .bind(fields.usage.as_str())
        .bind(&fields.description)
        .bind(fields.floor_area)
        .bind(fields.volume)
        .execute(&mut *tx)
        .await
        .map_err(label_taken)?;
        let id = inserted_id(&inserted)?;
        let created = read_unit(&mut tx, company_id, id).await?;
        audit_unit(
            &mut tx,
            acteur,
            "building_unit.created",
            id,
            unit_json(&created),
        )
        .await?;
        Ok(created)
    }
    .await;
    conclude(tx, r).await
}

/// Modifie un objet **actif** d'un immeuble **actif** (l'immeuble ne se change
/// pas). Ordre des refus : introuvable, immeuble archivé, objet archivé, version
/// périmée. Sans changement, rien ne s'écrit ; sinon audit
/// `building_unit.updated` (`{before, after}`).
pub async fn update_unit(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    id: i64,
    version: i32,
    fields: &BuildingUnitFields,
) -> Result<BuildingUnitWithBuilding, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = async {
        let before = lock_unit(&mut tx, company_id, id).await?;
        if !before.building_active {
            return Err(DbError::Building(BuildingRefusal::BuildingArchived));
        }
        let u = &before.unit;
        if !u.active {
            return Err(DbError::Building(BuildingRefusal::UnitArchived));
        }
        if u.version != version {
            return Err(DbError::OptimisticLockConflict);
        }
        if u.label == fields.label
            && u.unit_usage == fields.usage.as_str()
            && u.description == fields.description
            && u.floor_area == fields.floor_area
            && u.volume == fields.volume
        {
            return Ok(before);
        }
        sqlx::query(
            "UPDATE building_units SET label = ?, unit_usage = ?, description = ?, \
             floor_area = ?, volume = ?, version = version + 1 WHERE id = ?",
        )
        .bind(&fields.label)
        .bind(fields.usage.as_str())
        .bind(&fields.description)
        .bind(fields.floor_area)
        .bind(fields.volume)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(label_taken)?;
        let after = read_unit(&mut tx, company_id, id).await?;
        let details = serde_json::json!({
            "before": unit_json(&before),
            "after": unit_json(&after),
        });
        audit_unit(&mut tx, acteur, "building_unit.updated", id, details).await?;
        Ok(after)
    }
    .await;
    conclude(tx, r).await
}

/// Archive (`active = false`) ou réactive un objet ; la réactivation veut un
/// immeuble actif. Audit `building_unit.archived` ou `.reactivated`.
pub async fn set_unit_active(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    id: i64,
    version: i32,
    active: bool,
) -> Result<BuildingUnitWithBuilding, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = async {
        let before = lock_unit(&mut tx, company_id, id).await?;
        if active && !before.building_active {
            return Err(DbError::Building(BuildingRefusal::BuildingArchived));
        }
        if before.unit.active == active {
            return Err(DbError::Building(if active {
                BuildingRefusal::UnitNotArchived
            } else {
                BuildingRefusal::UnitArchived
            }));
        }
        if before.unit.version != version {
            return Err(DbError::OptimisticLockConflict);
        }
        sqlx::query("UPDATE building_units SET active = ?, version = version + 1 WHERE id = ?")
            .bind(active)
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        let after = read_unit(&mut tx, company_id, id).await?;
        let action = if active {
            "building_unit.reactivated"
        } else {
            "building_unit.archived"
        };
        audit_unit(&mut tx, acteur, action, id, unit_json(&after)).await?;
        Ok(after)
    }
    .await;
    conclude(tx, r).await
}

/// Efface un objet **qu'aucun bail ne cite**, actif ou archivé ; audit
/// `building_unit.deleted`. Un bail, même archivé → [`BuildingRefusal::UnitInUse`].
///
/// La création d'un bail prend aussi l'objet `FOR UPDATE` ; la lecture des baux
/// est **verrouillante**, pour voir un bail validé pendant l'attente. La clé
/// `RESTRICT` reste, inatteignable.
pub async fn delete_unit(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    id: i64,
    version: i32,
) -> Result<(), DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = async {
        let before = lock_unit(&mut tx, company_id, id).await?;
        if before.unit.version != version {
            return Err(DbError::OptimisticLockConflict);
        }
        let lease_id: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM leases WHERE unit_id = ? ORDER BY id LIMIT 1 LOCK IN SHARE MODE",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if let Some(lease_id) = lease_id {
            return Err(DbError::Building(BuildingRefusal::UnitInUse { lease_id }));
        }
        sqlx::query("DELETE FROM building_units WHERE id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        audit_unit(
            &mut tx,
            acteur,
            "building_unit.deleted",
            id,
            unit_json(&before),
        )
        .await
    }
    .await;
    conclude(tx, r).await
}

// ---------------------------------------------------------------------------
// Export de souveraineté
// ---------------------------------------------------------------------------

/// Tous les immeubles de la société, archivés compris, par identifiant.
/// Générique sur l'exécuteur : l'export lit sur la connexion de son instantané.
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<Building>, DbError>
where
    E: Executor<'e, Database = MySql>,
{
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {BUILDING_COLUMNS} FROM buildings b WHERE b.company_id = ? ORDER BY b.id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Tous les objets de la société, archivés compris, par identifiant.
pub async fn list_all_units_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<BuildingUnit>, DbError>
where
    E: Executor<'e, Database = MySql>,
{
    let rows: Vec<BuildingUnitWithBuilding> =
        sqlx::query_as(sqlx::AssertSqlSafe(units_sql("ORDER BY u.id")))
            .bind(company_id)
            .fetch_all(executor)
            .await
            .map_err(map_db_error)?;
    Ok(rows.into_iter().map(|r| r.unit).collect())
}
