//! Repository `vat_settings` — les inscriptions au registre des assujettis et les
//! réglages TVA par année d'une société (Story tva1-3).
//!
//! **Multi-tenant** : toutes les fonctions exigent `company_id`.
//!
//! **Concurrence** : les mutations s'appellent sous le verrou de société
//! (`bank_accounts::acquire_company_sentinel_lock`), pris par le handler — le
//! non-chevauchement des inscriptions et les règles qui lisent les années
//! voisines sont des contrôles inter-lignes.
//!
//! **Lecture à une date** : [`status_at`] est générique en exécuteur (pool,
//! connexion ou transaction, par `Acquire`) : tva1-4 l'appelle dans la
//! transaction d'une écriture.
//!
//! **Le réglage suisse** (Story 81-1c, AC-5) : les inscriptions portent une
//! juridiction et un régime. Les lectures du réglage suisse ([`load_for_company`],
//! [`status_at`], [`find_registration_for_company`]) et les écritures
//! ([`create_registration_in_tx`], [`update_registration_in_tx`],
//! [`delete_registration_in_tx`]) ne voient que les inscriptions `CH` /
//! `domestic` — sans quoi une inscription au guichet unique rendrait la société
//! « assujettie » en Suisse ; le dépôt se garde lui-même, la route n'étant pas la
//! seule barrière. `vat_years` est le réglage du **décompte suisse**. Seule
//! [`list_all_registrations_by_company`] (export global) lit toutes les
//! inscriptions.

use chrono::{Datelike, NaiveDate};
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_settings::{ReglageAnnee, StatutTva, VatScheme, statut_a_la_date};
use sqlx::{Acquire, MySql, MySqlConnection, Transaction};

use crate::entities::{VatRegistration, VatRegistrationFields, VatYear};
use crate::errors::{DbError, map_db_error};

const REGISTRATION_COLS: &str = "id, company_id, registered_from, registered_to, vat_number, \
     version, created_at, updated_at, jurisdiction, scheme";

/// Les inscriptions du **réglage suisse** : juridiction `CH`, régime
/// `domestic` (Story 81-1c, AC-5). Deux constantes liées, jamais écrites dans le
/// SQL : chaque requête lie [`JURIDICTION_SUISSE`] et [`REGIME_SUISSE`] à ce
/// fragment.
const FILTRE_SUISSE: &str = "jurisdiction = ? AND scheme = ?";
/// La juridiction du réglage suisse.
const JURIDICTION_SUISSE: Juridiction = Juridiction::CH;
/// Le régime du réglage suisse.
const REGIME_SUISSE: VatScheme = VatScheme::Domestic;

const YEAR_COLS: &str = "id, company_id, year, method, periodicity, consideration, \
     received_authorized_on, afc_reference, prices_include_vat, round_payable_to_5ct, version, \
     created_at, updated_at";

/// Les inscriptions **du réglage suisse** (`CH` / `domestic`, Story 81-1c) et
/// toutes les années d'une société, triées par date de début et par année
/// (chargeur des contrôles et de l'écran).
pub async fn load_for_company<'a, A>(
    acq: A,
    company_id: i64,
) -> Result<(Vec<VatRegistration>, Vec<VatYear>), DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    load_for_company_on(&mut conn, company_id).await
}

/// [`load_for_company`] sur une connexion (celle d'une transaction :
/// `&mut *tx`) — la forme qu'appellent les handlers sous le verrou de société.
pub async fn load_for_company_on(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<(Vec<VatRegistration>, Vec<VatYear>), DbError> {
    let registrations = sqlx::query_as::<_, VatRegistration>(sqlx::AssertSqlSafe(format!(
        "SELECT {REGISTRATION_COLS} FROM vat_registrations WHERE company_id = ? \
         AND {FILTRE_SUISSE} ORDER BY registered_from, id"
    )))
    .bind(company_id)
    .bind(JURIDICTION_SUISSE.as_str())
    .bind(REGIME_SUISSE.as_str())
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let years = sqlx::query_as::<_, VatYear>(sqlx::AssertSqlSafe(format!(
        "SELECT {YEAR_COLS} FROM vat_years WHERE company_id = ? ORDER BY year"
    )))
    .bind(company_id)
    .fetch_all(conn)
    .await
    .map_err(map_db_error)?;
    Ok((registrations, years))
}

/// Le statut TVA d'une société à une date (AC-9) : l'inscription qui couvre la
/// date et le réglage de son année, en deux requêtes indexées, jugés par
/// `statut_a_la_date`.
pub async fn status_at<'a, A>(
    acq: A,
    company_id: i64,
    date: NaiveDate,
) -> Result<StatutTva, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    status_at_on(&mut conn, company_id, date).await
}

/// [`status_at`] sur une connexion (celle d'une transaction : `&mut *tx`).
pub async fn status_at_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    date: NaiveDate,
) -> Result<StatutTva, DbError> {
    Ok(status_and_number_at_on(conn, company_id, date).await?.0)
}

/// Vrai si la TVA s'écrit ligne à ligne à `date` : société inscrite, année à la
/// méthode effective (ni taux net, ni taux forfaitaire).
pub async fn tva_par_ecriture_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    date: NaiveDate,
) -> Result<bool, DbError> {
    Ok(match status_at_on(conn, company_id, date).await? {
        StatutTva::NonAssujetti { .. } => false,
        StatutTva::Assujetti { reglage, .. } => !reglage.method.impot_au_decompte(),
    })
}

/// Story 85-6 (AC-11) — [`status_at`] **et** le numéro TVA de l'inscription qui
/// couvre la date, lu sur la ligne `vat_registrations` que la même requête
/// charge (même filtre suisse, aucune seconde requête). Le numéro n'est rendu
/// que si la date est assujettie (inscription **et** année réglée) ; il est
/// stocké normalisé (`CHE` + 9 chiffres), la mise en forme revient à l'appelant.
pub async fn status_and_number_at<'a, A>(
    acq: A,
    company_id: i64,
    date: NaiveDate,
) -> Result<(StatutTva, Option<String>), DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    status_and_number_at_on(&mut conn, company_id, date).await
}

/// [`status_and_number_at`] sur une connexion — la seule requête du statut à
/// une date, que [`status_at_on`] réemploie.
pub async fn status_and_number_at_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    date: NaiveDate,
) -> Result<(StatutTva, Option<String>), DbError> {
    let registration = sqlx::query_as::<_, VatRegistration>(sqlx::AssertSqlSafe(format!(
        "SELECT {REGISTRATION_COLS} FROM vat_registrations \
         WHERE company_id = ? AND {FILTRE_SUISSE} AND registered_from <= ? \
           AND (registered_to IS NULL OR registered_to >= ?) \
         ORDER BY registered_from LIMIT 1"
    )))
    .bind(company_id)
    .bind(JURIDICTION_SUISSE.as_str())
    .bind(REGIME_SUISSE.as_str())
    .bind(date)
    .bind(date)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let year = sqlx::query_as::<_, VatYear>(sqlx::AssertSqlSafe(format!(
        "SELECT {YEAR_COLS} FROM vat_years WHERE company_id = ? AND year = ?"
    )))
    .bind(company_id)
    .bind(date.year())
    .fetch_optional(conn)
    .await
    .map_err(map_db_error)?;
    let inscriptions: Vec<_> = registration.iter().map(|r| r.inscription()).collect();
    let annees: Vec<ReglageAnnee> = year
        .map(|y| {
            y.reglage().ok_or_else(|| {
                DbError::Invariant(format!("vat_years {} : énumération inconnue", y.id))
            })
        })
        .transpose()?
        .into_iter()
        .collect();
    let statut = statut_a_la_date(&inscriptions, &annees, date);
    let numero = match statut {
        StatutTva::Assujetti { .. } => registration.map(|r| r.vat_number),
        StatutTva::NonAssujetti { .. } => None,
    };
    Ok((statut, numero))
}

/// Point d'accroche des dépôts (AC-8 de tva1-3, branché par la Story 84-1,
/// AC-11) : `true` si la société porte, pour cette année, un décompte **déjà
/// déposé** — `filed_at IS NOT NULL`, statuts `filed`, `reopened` et
/// `superseded`, concordance `annual` comprise (TVA-0002 : pas de changement de
/// méthode dans une année qui a un dépôt, rouvert ou non ; C-1-16).
///
/// Lecture **verrouillante** (`LOCK IN SHARE MODE`), qui attend un dépôt
/// concurrent non commité ; les routes des réglages la lisent après la
/// sentinelle de société qu'elles prennent déjà (sous-suite de l'ordre C-0-8).
///
/// Générique en exécuteur comme [`status_at`] : un pool ou une transaction ;
/// [`year_has_filed_period_on`] est la forme sur connexion.
pub async fn year_has_filed_period<'a, A>(
    acq: A,
    company_id: i64,
    year: i32,
) -> Result<bool, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    year_has_filed_period_on(&mut conn, company_id, year).await
}

/// [`year_has_filed_period`] sur une connexion (celle d'une transaction :
/// `&mut *tx`) — patron [`status_at`] / [`status_at_on`] (C-3-31 : le futur
/// d'un handler reste `Send`).
pub async fn year_has_filed_period_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
) -> Result<bool, DbError> {
    let deposes: Vec<(i64,)> = sqlx::query_as(
        "SELECT id FROM vat_returns WHERE company_id = ? AND year = ? \
         AND filed_at IS NOT NULL LIMIT 1 LOCK IN SHARE MODE",
    )
    .bind(company_id)
    .bind(year)
    .fetch_all(conn)
    .await
    .map_err(map_db_error)?;
    Ok(!deposes.is_empty())
}

// ---------------------------------------------------------------------------
// Inscriptions
// ---------------------------------------------------------------------------

/// Toutes les inscriptions d'une société, **toutes juridictions et tous régimes**,
/// triées par `id` (Story 81-1c, AC-5) : l'export global, qui n'est pas une
/// lecture du réglage suisse (`vat_registrations.csv` porte `jurisdiction` et
/// `scheme`).
pub async fn list_all_registrations_by_company<'a, A>(
    acq: A,
    company_id: i64,
) -> Result<Vec<VatRegistration>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    list_all_registrations_by_company_on(&mut conn, company_id).await
}

/// [`list_all_registrations_by_company`] sur une connexion (celle d'un
/// instantané : Story 110-5, #465). Forme concrète, non générique : l'export
/// global, dont le futur doit être `Send`, ne peut pas passer `&mut
/// MySqlConnection` à un paramètre `Acquire` (« `Acquire` is not general
/// enough »).
pub async fn list_all_registrations_by_company_on(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<Vec<VatRegistration>, DbError> {
    sqlx::query_as::<_, VatRegistration>(sqlx::AssertSqlSafe(format!(
        "SELECT {REGISTRATION_COLS} FROM vat_registrations WHERE company_id = ? ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(conn)
    .await
    .map_err(map_db_error)
}

/// Une inscription **du réglage suisse** d'une société, par son id ; `None` si
/// elle n'existe pas, si elle est d'une autre société **ou** d'une autre
/// juridiction ou d'un autre régime (indiscernables, 404 ; Story 81-1c, AC-5).
pub async fn find_registration_for_company(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<VatRegistration>, DbError> {
    sqlx::query_as::<_, VatRegistration>(sqlx::AssertSqlSafe(format!(
        "SELECT {REGISTRATION_COLS} FROM vat_registrations WHERE id = ? AND company_id = ? \
         AND {FILTRE_SUISSE}"
    )))
    .bind(id)
    .bind(company_id)
    .bind(JURIDICTION_SUISSE.as_str())
    .bind(REGIME_SUISSE.as_str())
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Crée une inscription **suisse** (`CH`, `domestic`, écrits en toutes lettres ;
/// Story 81-1c, AC-5). À appeler sous le verrou de société, après contrôle.
pub async fn create_registration_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    f: &VatRegistrationFields,
) -> Result<VatRegistration, DbError> {
    let result = sqlx::query(
        "INSERT INTO vat_registrations (company_id, jurisdiction, scheme, registered_from, \
            registered_to, vat_number, version) VALUES (?, ?, ?, ?, ?, ?, 0)",
    )
    .bind(company_id)
    .bind(JURIDICTION_SUISSE.as_str())
    .bind(REGIME_SUISSE.as_str())
    .bind(f.registered_from)
    .bind(f.registered_to)
    .bind(&f.vat_number)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let id = i64::try_from(result.last_insert_id())
        .map_err(|_| DbError::Invariant("last_insert_id overflow (vat_registrations)".into()))?;
    find_registration_for_company(tx, company_id, id)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("vat_registration {id} introuvable")))
}

/// Remplace une inscription, avec **verrou optimiste**. Absente ou d'une autre
/// société → `NotFound` ; version périmée → `OptimisticLockConflict`.
pub async fn update_registration_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    f: &VatRegistrationFields,
    expected_version: i32,
) -> Result<VatRegistration, DbError> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE vat_registrations SET registered_from = ?, registered_to = ?, vat_number = ?, \
            version = version + 1 WHERE id = ? AND company_id = ? AND version = ? \
            AND {FILTRE_SUISSE}"
    )))
    .bind(f.registered_from)
    .bind(f.registered_to)
    .bind(&f.vat_number)
    .bind(id)
    .bind(company_id)
    .bind(expected_version)
    .bind(JURIDICTION_SUISSE.as_str())
    .bind(REGIME_SUISSE.as_str())
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        return Err(
            match find_registration_for_company(tx, company_id, id).await? {
                None => DbError::NotFound,
                Some(_) => DbError::OptimisticLockConflict,
            },
        );
    }
    find_registration_for_company(tx, company_id, id)
        .await?
        .ok_or(DbError::NotFound)
}

/// Supprime une inscription, avec verrou optimiste ; rend la ligne supprimée.
pub async fn delete_registration_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
) -> Result<VatRegistration, DbError> {
    let existing = find_registration_for_company(tx, company_id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    if existing.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "DELETE FROM vat_registrations WHERE id = ? AND company_id = ? AND version = ? \
         AND {FILTRE_SUISSE}"
    )))
    .bind(id)
    .bind(company_id)
    .bind(expected_version)
    .bind(JURIDICTION_SUISSE.as_str())
    .bind(REGIME_SUISSE.as_str())
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }
    Ok(existing)
}

// ---------------------------------------------------------------------------
// Années
// ---------------------------------------------------------------------------

/// Le réglage d'une année d'une société, ou `None`.
pub async fn find_year_for_company(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    year: i32,
) -> Result<Option<VatYear>, DbError> {
    sqlx::query_as::<_, VatYear>(sqlx::AssertSqlSafe(format!(
        "SELECT {YEAR_COLS} FROM vat_years WHERE company_id = ? AND year = ?"
    )))
    .bind(company_id)
    .bind(year)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Crée le réglage d'une année. À appeler sous le verrou de société.
pub async fn create_year_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    r: &ReglageAnnee,
) -> Result<VatYear, DbError> {
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration, \
            received_authorized_on, afc_reference, prices_include_vat, round_payable_to_5ct, \
            version) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 0)",
    )
    .bind(company_id)
    .bind(r.year)
    .bind(r.method.as_str())
    .bind(r.periodicity.as_str())
    .bind(r.consideration.as_str())
    .bind(r.received_authorized_on)
    .bind(r.afc_reference.as_deref())
    .bind(r.prices_include_vat)
    .bind(r.round_payable_to_5ct)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    find_year_for_company(tx, company_id, r.year)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("vat_year {} introuvable", r.year)))
}

/// Remplace le réglage d'une année, avec verrou optimiste.
pub async fn update_year_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    r: &ReglageAnnee,
    expected_version: i32,
) -> Result<VatYear, DbError> {
    let rows = sqlx::query(
        "UPDATE vat_years SET method = ?, periodicity = ?, consideration = ?, \
            received_authorized_on = ?, afc_reference = ?, prices_include_vat = ?, \
            round_payable_to_5ct = ?, version = version + 1 \
         WHERE company_id = ? AND year = ? AND version = ?",
    )
    .bind(r.method.as_str())
    .bind(r.periodicity.as_str())
    .bind(r.consideration.as_str())
    .bind(r.received_authorized_on)
    .bind(r.afc_reference.as_deref())
    .bind(r.prices_include_vat)
    .bind(r.round_payable_to_5ct)
    .bind(company_id)
    .bind(r.year)
    .bind(expected_version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        return Err(match find_year_for_company(tx, company_id, r.year).await? {
            None => DbError::NotFound,
            Some(_) => DbError::OptimisticLockConflict,
        });
    }
    find_year_for_company(tx, company_id, r.year)
        .await?
        .ok_or(DbError::NotFound)
}

/// Supprime le réglage d'une année, avec verrou optimiste ; rend la ligne.
pub async fn delete_year_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    year: i32,
    expected_version: i32,
) -> Result<VatYear, DbError> {
    let existing = find_year_for_company(tx, company_id, year)
        .await?
        .ok_or(DbError::NotFound)?;
    if existing.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    let rows =
        sqlx::query("DELETE FROM vat_years WHERE company_id = ? AND year = ? AND version = ?")
            .bind(company_id)
            .bind(year)
            .bind(expected_version)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?
            .rows_affected();
    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }
    Ok(existing)
}
