//! Repository `vat_activities` — les activités TVA d'une société (Story 86-1a,
//! Epic 86 — TDFN et taux forfaitaires).
//!
//! **Multi-tenant** : toutes les fonctions exigent `company_id`.
//!
//! **Concurrence** : les écritures s'appellent **sous le verrou de société**
//! (`bank_accounts::acquire_company_sentinel_lock`), pris par l'appelant (la route
//! de Story 86-1b) — l'unicité d'un numéro et la règle des activités employées
//! sont des contrôles inter-lignes. Ordre des verrous : sentinelle de société →
//! activité → taux nets (`vat_net_rates`).
//!
//! **Chemins d'écriture** (inventaire clos, fiche 86-1a) : [`create_in_tx`],
//! [`update_in_tx`], [`delete_in_tx`] — et, hors de ce module, l'import
//! d'installation (sauvegarde) et le vidage de test.

use sqlx::{MySql, Transaction};

use super::vat_net_rates;
use crate::entities::{VatActivity, VatActivityFields, VatNetRate};
use crate::errors::{DbError, map_db_error};

const VAT_ACTIVITY_COLS: &str =
    "id, company_id, activity_number, label, active, version, created_at, updated_at";

/// **Liste close des emplois d'une activité** : les clés étrangères vers
/// `vat_activities(id)` qui font d'une activité une activité **employée**
/// (`table`, `colonne`) — un code TVA d'activité, et, depuis la Story 86-3b
/// (AC-8), une ligne d'écriture d'exportation rattachée à son activité. Une table
/// sans `company_id` y figure avec son parent à [`PARENTS_DE_SOCIETE`].
///
/// Garde : le test `toute_cle_vers_vat_activities_est_triee` lit
/// `information_schema.KEY_COLUMN_USAGE` et exige que chaque clé étrangère vers
/// `vat_activities` figure ici ou à [`CLES_QUI_NE_SONT_PAS_DES_EMPLOIS`].
pub const EMPLOIS: &[(&str, &str)] = &[
    ("vat_codes", "activity_id"),
    // Story 86-3b (AC-8) : l'activité d'une ligne d'exportation.
    ("journal_entry_lines", "vat_activity_id"),
];

/// Story 86-3b (AC-8) — les tables d'[`EMPLOIS`] **sans** `company_id` :
/// (`table`, table parente qui porte `company_id`, colonne de la table qui la
/// référence). [`references_of_in_tx`] y compte les emplois par jointure, pour
/// ne jamais compter ceux d'une autre société.
pub const PARENTS_DE_SOCIETE: &[(&str, &str, &str)] =
    &[("journal_entry_lines", "journal_entries", "entry_id")];

/// Les clés étrangères vers `vat_activities(id)` qui ne sont **pas** des
/// emplois : les taux nets de l'activité, que [`delete_in_tx`] supprime avec
/// elle (explicitement : la clé est `RESTRICT`, jamais `CASCADE`).
pub const CLES_QUI_NE_SONT_PAS_DES_EMPLOIS: &[(&str, &str)] = &[("vat_net_rates", "activity_id")];

/// Les activités d'une société, actives seules ou toutes, triées par numéro
/// **à l'octet** (`BINARY`). Générique sur l'exécuteur : se lit dans la
/// transaction de l'appelant (Story 86-3) comme sur le pool.
pub async fn list_by_company<'e, E>(
    executor: E,
    company_id: i64,
    include_inactive: bool,
) -> Result<Vec<VatActivity>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let filtre = if include_inactive {
        ""
    } else {
        " AND active = TRUE"
    };
    sqlx::query_as::<_, VatActivity>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_ACTIVITY_COLS} FROM vat_activities WHERE company_id = ?{filtre} \
         ORDER BY BINARY activity_number, id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Une activité de la société, ou `None` (absente ou d'une autre société).
pub async fn find_by_id_for_company<'e, E>(
    executor: E,
    company_id: i64,
    id: i64,
) -> Result<Option<VatActivity>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, VatActivity>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_ACTIVITY_COLS} FROM vat_activities WHERE id = ? AND company_id = ?"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Story 86-3b (AC-3) — parmi `ids`, ceux qui sont des activités **de la
/// société** (actives ou non), en une requête `IN` non verrouillante. Vide pour
/// `ids` vide (aucune requête).
pub async fn ids_de_la_societe<'e, E>(
    executor: E,
    company_id: i64,
    ids: &[i64],
) -> Result<std::collections::BTreeSet<i64>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    if ids.is_empty() {
        return Ok(std::collections::BTreeSet::new());
    }
    let places = vec!["?"; ids.len()].join(", ");
    let sql = format!("SELECT id FROM vat_activities WHERE company_id = ? AND id IN ({places})");
    let mut q = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for id in ids {
        q = q.bind(id);
    }
    Ok(q.fetch_all(executor)
        .await
        .map_err(map_db_error)?
        .into_iter()
        .collect())
}

/// L'activité, verrouillée (`FOR UPDATE`) dans la transaction. Absente ou d'une
/// autre société → `NotFound`.
pub(crate) async fn lock_for_company_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<VatActivity, DbError> {
    sqlx::query_as::<_, VatActivity>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_ACTIVITY_COLS} FROM vat_activities WHERE id = ? AND company_id = ? \
         FOR UPDATE"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)
}

/// Un numéro `numero` existe-t-il dans la société (hors `except_id`) ? La
/// comparaison est celle de la base, à l'octet (`BINARY`) comme le `CHECK` du
/// numéro.
pub async fn number_exists_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    numero: &str,
    except_id: Option<i64>,
) -> Result<bool, DbError> {
    let row: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM vat_activities \
         WHERE company_id = ? AND BINARY activity_number = BINARY ? AND id <> ? LIMIT 1",
    )
    .bind(company_id)
    .bind(numero)
    .bind(except_id.unwrap_or(0))
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(row.is_some())
}

/// Crée une activité. **Sous le verrou de société**, après validation
/// (`valider_activite`, [`number_exists_in_tx`]) ; un doublon que le contrôle
/// préalable n'aurait pas vu remonte en `DbError::UniqueConstraintViolation`.
pub async fn create_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    f: &VatActivityFields,
) -> Result<VatActivity, DbError> {
    let result = sqlx::query(
        "INSERT INTO vat_activities (company_id, activity_number, label, active, version) \
         VALUES (?, ?, ?, ?, 0)",
    )
    .bind(company_id)
    .bind(&f.activity_number)
    .bind(&f.label)
    .bind(f.active)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let id = i64::try_from(result.last_insert_id())
        .map_err(|_| DbError::Invariant("last_insert_id overflow (vat_activities)".into()))?;
    find_by_id_for_company(&mut **tx, company_id, id)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("vat_activity {id} introuvable après INSERT")))
}

/// Remplace les champs d'une activité, avec **verrou optimiste** (`version`).
/// **Sous le verrou de société.** Absente ou d'une autre société → `NotFound` ;
/// version périmée → `OptimisticLockConflict`.
pub async fn update_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    f: &VatActivityFields,
    expected_version: i32,
) -> Result<VatActivity, DbError> {
    let existing = lock_for_company_in_tx(tx, company_id, id).await?;
    if existing.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    let rows = sqlx::query(
        "UPDATE vat_activities SET activity_number = ?, label = ?, active = ?, \
            version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ?",
    )
    .bind(&f.activity_number)
    .bind(&f.label)
    .bind(f.active)
    .bind(id)
    .bind(company_id)
    .bind(expected_version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }
    find_by_id_for_company(&mut **tx, company_id, id)
        .await?
        .ok_or(DbError::NotFound)
}

/// Supprime une activité et **ses taux nets**, avec verrou optimiste. **Sous le
/// verrou de société.** Lit d'abord l'activité `FOR UPDATE` (contrôle de
/// version), puis supprime ses taux, puis l'activité — l'ordre des verrous du
/// module. Rend l'activité et les taux supprimés, pour l'audit (Story 86-1b).
///
/// L'appelant a compté ses emplois ([`references_of_in_tx`]) ; un emploi posé
/// entre ce décompte et la suppression fait échouer le `DELETE` sur la clé
/// `RESTRICT` de `vat_codes` ou de `journal_entry_lines` (Story 86-3b)
/// (`DbError::ForeignKeyViolation`, 1451). Absente ou
/// d'une autre société → `NotFound`.
pub async fn delete_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
) -> Result<(VatActivity, Vec<VatNetRate>), DbError> {
    let existing = lock_for_company_in_tx(tx, company_id, id).await?;
    if existing.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    let taux = vat_net_rates::lock_for_activity_in_tx(tx, company_id, id).await?;
    sqlx::query("DELETE FROM vat_net_rates WHERE activity_id = ? AND company_id = ?")
        .bind(id)
        .bind(company_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    let rows =
        sqlx::query("DELETE FROM vat_activities WHERE id = ? AND company_id = ? AND version = ?")
            .bind(id)
            .bind(company_id)
            .bind(expected_version)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?
            .rows_affected();
    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }
    Ok((existing, taux))
}

/// Les emplois d'une activité : pour chaque site de [`EMPLOIS`] qui en porte, le
/// couple (`table.colonne`, nombre de lignes de la société). Vide : l'activité
/// n'est pas employée. Une table d'[`EMPLOIS`] porte `company_id`, ou se compte
/// par jointure sur son parent ([`PARENTS_DE_SOCIETE`], Story 86-3b).
pub async fn references_of_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    activity_id: i64,
) -> Result<Vec<(String, i64)>, DbError> {
    let mut emplois = Vec::new();
    for (table, colonne) in EMPLOIS {
        let requete = match PARENTS_DE_SOCIETE.iter().find(|(t, _, _)| t == table) {
            Some((_, parent, cle)) => format!(
                "SELECT COUNT(*) FROM {table} t JOIN {parent} p ON p.id = t.{cle} \
                 WHERE p.company_id = ? AND t.{colonne} = ?"
            ),
            None => format!("SELECT COUNT(*) FROM {table} WHERE company_id = ? AND {colonne} = ?"),
        };
        let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(requete.as_str()))
            .bind(company_id)
            .bind(activity_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(map_db_error)?;
        if n > 0 {
            emplois.push((format!("{table}.{colonne}"), n));
        }
    }
    Ok(emplois)
}

// --- Story 86-3 (AC-10) : la lecture des parts des activités ------------------

/// Ce que lit [`lire_parts`] : la méthode de l'année demandée (`None` = non
/// réglée), les activités de la société (numéro, libellé, active) et le calcul de
/// `kesh_core::accounting::vat_activity_shares::calculer_parts`.
#[derive(Debug, Clone)]
pub struct PartsLues {
    pub methode: Option<kesh_core::accounting::vat_codes::VatMethod>,
    pub activites: Vec<VatActivity>,
    pub parts: kesh_core::accounting::vat_activity_shares::PartsDeLAnnee,
}

/// Story 86-3 (AC-10) — **la** lecture des parts des activités de l'année
/// `annee`, sur la connexion donnée (celle d'un instantané de lecture,
/// `kesh_db::snapshot::ReadSnapshot`) : les réglages des années `Y−N … Y`
/// (`N = PERIODES_AVANT_CADUCITE`), les lignes codées suisses de ces années
/// (`vat_form::lignes_codees_suisses`, **aucune requête neuve** sur les lignes),
/// leurs codes (`vat_codes::find_by_ids_for_company`, qui porte `activity_id`),
/// les taux nets de l'année `Y` et les activités ; puis le calcul pur. Seules les
/// lignes `base` d'un code d'activité, d'une vente au chiffre des exonérées ou de
/// la procédure de déclaration entrent (`nature_de_la_ligne`, par le genre et le
/// chiffre). Une année est **close** quand `annee ≤ derniere_annee_close` (posé
/// par le service depuis le jour de Zurich). Activités listées, dans l'ordre du
/// numéro : les actives, celles qui portent un taux de l'année `Y`, et celles qui
/// portent une ligne d'une année du tableau (inactives comprises).
pub async fn lire_parts(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    annee: i32,
    derniere_annee_close: i32,
) -> Result<PartsLues, DbError> {
    use kesh_core::accounting::vat_activity_shares::{
        AnneeDActivites, LigneDActivite, NatureDeLigne, TauxDeLAnnee, calculer_parts,
        debut_du_tableau, nature_de_la_ligne, periodes,
    };
    use kesh_core::accounting::vat_lines::VatLineRole;
    use std::collections::{BTreeSet, HashMap};

    use super::{vat_codes, vat_form, vat_lines, vat_settings};

    let premiere = annee - periodes();
    let date = |y: i32, m: u32, j: u32| {
        chrono::NaiveDate::from_ymd_opt(y, m, j)
            .ok_or_else(|| DbError::Invariant(format!("année {y} hors bornes")))
    };

    // Les réglages des années.
    let (_, years) = vat_settings::load_for_company_on(&mut *conn, company_id).await?;
    let mut annees = Vec::new();
    let mut methode = None;
    for y in premiere..=annee {
        let m = match years.iter().find(|v| i32::from(v.year) == y) {
            Some(v) => Some(
                v.reglage()
                    .ok_or_else(|| {
                        DbError::Invariant(format!("vat_years {} : énumération inconnue", v.id))
                    })?
                    .method,
            ),
            None => None,
        };
        if y == annee {
            methode = m;
        }
        annees.push(AnneeDActivites {
            annee: y,
            methode: m,
            close: y <= derniere_annee_close,
        });
    }

    // Les lignes codées suisses et leurs codes.
    let lues = vat_form::lignes_codees_suisses(
        &mut *conn,
        company_id,
        date(premiere, 1, 1)?,
        date(annee, 12, 31)?,
    )
    .await?;
    let ids: Vec<i64> = lues
        .iter()
        .map(|l| l.vat_code_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut codes = HashMap::new();
    for c in vat_codes::find_by_ids_for_company(&mut *conn, company_id, &ids).await? {
        let lu = vat_lines::code_lu(&c)?;
        codes.insert(c.id, (lu, c.activity_id));
    }
    let mut lignes = Vec::new();
    for l in lues.iter().filter(|l| l.vat_role == VatLineRole::Base) {
        let Some((lu, activite)) = codes.get(&l.vat_code_id) else {
            continue;
        };
        let Some(nature) = nature_de_la_ligne(lu.kind, lu.form_box, activite.is_some()) else {
            continue;
        };
        lignes.push(LigneDActivite {
            nature,
            // Story 86-3b (AC-7) : une exportation porte l'activité de sa ligne
            // (`journal_entry_lines.vat_activity_id`), `None` = non ventilée.
            activity_id: match nature {
                NatureDeLigne::Activite => *activite,
                NatureDeLigne::Exoneree => l.activity_id,
                NatureDeLigne::ProcedureDeDeclaration => None,
            },
            annee: chrono::Datelike::year(&l.entry_date),
            debit: l.debit,
            credit: l.credit,
        });
    }

    // Les taux nets de l'année demandée.
    let annee_i16 = i16::try_from(annee)
        .map_err(|_| DbError::Invariant(format!("année {annee} hors bornes")))?;
    let mut taux = Vec::new();
    for t in vat_net_rates::list_for_company_year(&mut *conn, company_id, annee_i16).await? {
        let method = t.method().ok_or_else(|| {
            DbError::Invariant(format!(
                "taux net {} : méthode illisible « {} »",
                t.id, t.method
            ))
        })?;
        taux.push(TauxDeLAnnee {
            activity_id: t.activity_id,
            method,
            own_rate: t.own_rate,
            rate: t.rate,
        });
    }

    // Les activités à lister, par numéro.
    let activites = list_by_company(&mut *conn, company_id, true).await?;
    let debut = debut_du_tableau(annee, annee <= derniere_annee_close);
    let portees: BTreeSet<i64> = lignes
        .iter()
        .filter(|l| l.annee >= debut)
        .filter_map(|l| l.activity_id)
        .collect();
    let ordre: Vec<i64> = activites
        .iter()
        .filter(|a| {
            a.active || portees.contains(&a.id) || taux.iter().any(|t| t.activity_id == a.id)
        })
        .map(|a| a.id)
        .collect();

    let parts = calculer_parts(annee, &annees, &lignes, &taux, &ordre);
    Ok(PartsLues {
        methode,
        activites,
        parts,
    })
}
