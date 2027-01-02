//! Repository `vat_codes` — les codes TVA d'une société et leurs équivalences
//! (Story tva1-1a, #394).
//!
//! **Multi-tenant** : toutes les fonctions exigent `company_id` ; une
//! équivalence se scope par la société de son code.
//!
//! **Concurrence** : les mutations s'appellent sous le verrou de société
//! (`bank_accounts::acquire_company_sentinel_lock`), pris par le handler —
//! l'unicité d'un code et la règle des codes employés sont des contrôles
//! inter-lignes. [`install_swiss_set_in_tx`] le prend lui-même.
//!
//! **Collation** : `code` est en `utf8mb4_unicode_ci` ; l'existence d'un code se
//! décide **par la base** ([`code_exists_in_tx`]), jamais par une comparaison de
//! chaînes en Rust (`tva` heurte `TVA`).
//!
//! **Juridiction** (Story 81-1c) : un code créé par ce dépôt l'est en `CH`
//! (choix C-1c-13 : aucun code étranger ne se crée par l'API ni par l'écran) ;
//! un `PUT` garde la juridiction du code ; un nom de code reste unique dans la
//! société, toutes juridictions confondues (`uq_vat_codes_company_code`).

use std::collections::HashSet;

use chrono::NaiveDate;
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_codes::{
    CODES_RETIRES_DU_JEU, JEU_SUISSE, TAUX_SUISSES_2018_2023, VatCodeKind, VatMethod,
};
use rust_decimal::Decimal;
use sqlx::mysql::MySqlPool;
use sqlx::{MySql, Transaction};

use super::{audit_log, bank_accounts, vat_rates};
use crate::entities::{
    AUDIT_ENTITY_ID_NONE, NewAuditLogEntry, NewVatRate, VatCode, VatCodeEquivalence, VatCodeFields,
};
use crate::errors::{DbError, map_db_error};

const VAT_CODE_COLS: &str = "id, company_id, code, label, kind, form_box, rate_category, \
     valid_effective, valid_net_tax_rate, valid_flat_rate, deductible_pct, active, version, \
     created_at, updated_at, jurisdiction, reverse_charge, activity_id";

/// **Liste close des emplois d'un code** : les clés étrangères vers
/// `vat_codes(id)` qui font d'un code un code **employé** (`table`, `colonne`).
/// Un code employé ne se supprime pas et ne change ni de genre, ni de chiffre, ni
/// de catégorie, ni de méthodes (AC-11).
///
/// Garde : le test `toute_cle_vers_vat_codes_est_triee` lit
/// `information_schema.KEY_COLUMN_USAGE` et exige que chaque clé étrangère vers
/// `vat_codes` figure ici ou à [`CLES_QUI_NE_SONT_PAS_DES_EMPLOIS`]. Une story qui
/// ajoute une colonne codée (compte, ligne d'écriture, article…) l'inscrit ici.
pub const EMPLOIS: &[(&str, &str)] = &[
    ("vat_code_equivalences", "equivalent_code_id"),
    // Story tva1-4a (AC-7, C-4-12) : la ligne d'écriture codée et le code par
    // défaut d'un compte.
    ("journal_entry_lines", "vat_code_id"),
    ("accounts", "default_vat_code_id"),
    // Story 85-2 (C-2-14) : les documents codés — le code proposé d'un article
    // et le code copié sur une ligne de facture, d'avoir ou de facture
    // fournisseur.
    ("products", "vat_code_id"),
    ("invoice_lines", "vat_code_id"),
    ("credit_note_lines", "vat_code_id"),
    ("supplier_invoice_lines", "vat_code_id"),
    // Story 80-1c : le code TVA d'une fiche de bail, archivée comprise.
    ("leases", "vat_code_id"),
];

/// Les clés étrangères vers `vat_codes(id)` qui ne sont **pas** des emplois :
/// la source d'une équivalence (`ON DELETE CASCADE`), qui disparaît avec son code.
pub const CLES_QUI_NE_SONT_PAS_DES_EMPLOIS: &[(&str, &str)] =
    &[("vat_code_equivalences", "code_id")];

/// Liste les codes d'une société, actifs seuls ou tous, triés par `id` (le
/// handler ordonne pour l'affichage, en Rust : la collation de la base est
/// insensible à la casse).
pub async fn list_by_company<'e, E>(
    executor: E,
    company_id: i64,
    include_inactive: bool,
) -> Result<Vec<VatCode>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    list_by_company_with(executor, company_id, include_inactive).await
}

/// [`list_by_company`] dans la transaction de l'appelant (Story 82-3a, AC-3 :
/// lecture dans l'instantané de la route de proposition). Même corps.
pub async fn list_by_company_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    include_inactive: bool,
) -> Result<Vec<VatCode>, DbError> {
    list_by_company_with(&mut **tx, company_id, include_inactive).await
}

/// Le corps partagé de [`list_by_company`] et [`list_by_company_in_tx`].
async fn list_by_company_with<'e, E>(
    executor: E,
    company_id: i64,
    include_inactive: bool,
) -> Result<Vec<VatCode>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let filtre = if include_inactive {
        ""
    } else {
        " AND active = TRUE"
    };
    sqlx::query_as::<_, VatCode>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_CODE_COLS} FROM vat_codes WHERE company_id = ?{filtre} ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Toutes les équivalences des codes d'une société, triées par `id`.
pub async fn list_equivalences_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<VatCodeEquivalence>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    list_equivalences_by_company_with(executor, company_id).await
}

/// [`list_equivalences_by_company`] dans la transaction de l'appelant (Story
/// 82-3b, AC-3 : la page du recodage se lit dans un instantané). Même corps.
pub async fn list_equivalences_by_company_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
) -> Result<Vec<VatCodeEquivalence>, DbError> {
    list_equivalences_by_company_with(&mut **tx, company_id).await
}

/// Le corps partagé de [`list_equivalences_by_company`] et
/// [`list_equivalences_by_company_in_tx`].
async fn list_equivalences_by_company_with<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<VatCodeEquivalence>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, VatCodeEquivalence>(
        "SELECT e.id, e.code_id, e.method, e.equivalent_code_id \
         FROM vat_code_equivalences e JOIN vat_codes c ON c.id = e.code_id \
         WHERE c.company_id = ? ORDER BY e.id",
    )
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Les identifiants des codes **employés** d'une société (au moins un emploi de
/// [`EMPLOIS`]), pour le champ `inUse` de la liste.
pub async fn in_use_ids(pool: &MySqlPool, company_id: i64) -> Result<HashSet<i64>, DbError> {
    let mut ids = HashSet::new();
    for (table, colonne) in EMPLOIS {
        let rows: Vec<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT DISTINCT t.{colonne} FROM {table} t \
             JOIN vat_codes c ON c.id = t.{colonne} WHERE c.company_id = ?"
        )))
        .bind(company_id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
        ids.extend(rows);
    }
    Ok(ids)
}

/// Un code d'une société, par son id ; `None` s'il n'existe pas **ou** s'il est
/// d'une autre société (indiscernables, 404).
pub async fn find_by_id_for_company(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<VatCode>, DbError> {
    sqlx::query_as::<_, VatCode>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_CODE_COLS} FROM vat_codes WHERE id = ? AND company_id = ?"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Story 83-4a (AC-15) — les codes d'acquisition **actifs** d'une société,
/// triés par `id`, lus par la proposition (la famille d'une acquisition se
/// choisit en `kesh-core`, par chiffre de déduction et catégorie). Lecture non
/// verrouillante, dans la transaction de l'appelant.
pub async fn active_acquisitions_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
) -> Result<Vec<VatCode>, DbError> {
    sqlx::query_as::<_, VatCode>(sqlx::AssertSqlSafe(format!(
        "SELECT {VAT_CODE_COLS} FROM vat_codes \
         WHERE company_id = ? AND kind = ? AND active = TRUE ORDER BY id"
    )))
    .bind(company_id)
    .bind(VatCodeKind::Acquisition.as_str())
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Story 83-1b (AC-4, AC-6) — les codes d'une société parmi `ids`, **actifs ou
/// non** (un code désactivé après coup garde ses lignes passées dans le
/// décompte), triés par `id` ; un identifiant d'une autre société n'est pas
/// rendu. Une liste vide ne fait aucune requête. Générique sur l'exécuteur.
pub async fn find_by_ids_for_company<'e, E>(
    executor: E,
    company_id: i64,
    ids: &[i64],
) -> Result<Vec<VatCode>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let marques = std::iter::repeat_n("?", ids.len())
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT {VAT_CODE_COLS} FROM vat_codes WHERE company_id = ? AND id IN ({marques}) \
         ORDER BY id"
    );
    let mut query =
        sqlx::query_as::<_, VatCode>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for id in ids {
        query = query.bind(*id);
    }
    query.fetch_all(executor).await.map_err(map_db_error)
}

/// Les équivalences d'un code, triées par `id`.
pub async fn equivalences_of_in_tx(
    tx: &mut Transaction<'_, MySql>,
    code_id: i64,
) -> Result<Vec<VatCodeEquivalence>, DbError> {
    sqlx::query_as::<_, VatCodeEquivalence>(
        "SELECT id, code_id, method, equivalent_code_id FROM vat_code_equivalences \
         WHERE code_id = ? ORDER BY id",
    )
    .bind(code_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Un code `code` existe-t-il dans la société (hors `exclude_id`) ? La
/// comparaison est celle de la **base** (collation insensible à la casse et au
/// remplissage).
pub async fn code_exists_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    code: &str,
    exclude_id: Option<i64>,
) -> Result<bool, DbError> {
    let row: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM vat_codes WHERE company_id = ? AND code = ? AND id <> ? LIMIT 1",
    )
    .bind(company_id)
    .bind(code)
    .bind(exclude_id.unwrap_or(0))
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(row.is_some())
}

/// Crée un code **suisse** (`jurisdiction = 'CH'`, Story 81-1c, C-1c-13). À
/// appeler sous le verrou de société, après validation. Un doublon que le
/// contrôle préalable n'aurait pas vu remonte en
/// `DbError::UniqueConstraintViolation`.
pub async fn create_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    f: &VatCodeFields,
) -> Result<VatCode, DbError> {
    let result = sqlx::query(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
            rate_category, valid_effective, valid_net_tax_rate, valid_flat_rate, deductible_pct, \
            active, reverse_charge, activity_id, version) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 0)",
    )
    .bind(company_id)
    .bind(Juridiction::CH.as_str())
    .bind(&f.code)
    .bind(&f.label)
    .bind(f.kind.as_str())
    .bind(f.form_box.map(i16::try_from).transpose().map_err(|_| {
        DbError::Invariant("form_box hors de SMALLINT (validé par valider_code)".into())
    })?)
    .bind(f.rate_category.as_deref())
    .bind(f.methods.effective)
    .bind(f.methods.net_tax_rate)
    .bind(f.methods.flat_rate)
    .bind(f.deductible_pct)
    .bind(f.active)
    .bind(f.reverse_charge)
    .bind(f.activity_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let id = i64::try_from(result.last_insert_id())
        .map_err(|_| DbError::Invariant("last_insert_id overflow (vat_codes)".into()))?;
    find_by_id_for_company(tx, company_id, id)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("vat_code {id} introuvable après INSERT")))
}

/// Remplace les champs d'un code, avec **verrou optimiste** (`version`). Code
/// absent ou d'une autre société → `DbError::NotFound` ; version périmée →
/// `DbError::OptimisticLockConflict`. À appeler sous le verrou de société.
pub async fn update_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    f: &VatCodeFields,
    expected_version: i32,
) -> Result<VatCode, DbError> {
    let existing = find_by_id_for_company(tx, company_id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    if existing.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    let rows = sqlx::query(
        "UPDATE vat_codes SET code = ?, label = ?, kind = ?, form_box = ?, rate_category = ?, \
            valid_effective = ?, valid_net_tax_rate = ?, valid_flat_rate = ?, deductible_pct = ?, \
            active = ?, reverse_charge = ?, activity_id = ?, version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ?",
    )
    .bind(&f.code)
    .bind(&f.label)
    .bind(f.kind.as_str())
    .bind(f.form_box.map(i16::try_from).transpose().map_err(|_| {
        DbError::Invariant("form_box hors de SMALLINT (validé par valider_code)".into())
    })?)
    .bind(f.rate_category.as_deref())
    .bind(f.methods.effective)
    .bind(f.methods.net_tax_rate)
    .bind(f.methods.flat_rate)
    .bind(f.deductible_pct)
    .bind(f.active)
    .bind(f.reverse_charge)
    .bind(f.activity_id)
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
    find_by_id_for_company(tx, company_id, id)
        .await?
        .ok_or(DbError::NotFound)
}

/// Supprime un code, avec verrou optimiste ; ses équivalences sources partent
/// avec lui (`CASCADE`). L'appelant a compté ses emplois
/// ([`references_of_in_tx`], lecture non verrouillante) ; un emploi posé entre
/// ce décompte et la suppression fait échouer le `DELETE` sur la clé étrangère
/// `RESTRICT` de l'emploi — [`DbError::ForeignKeyViolation`] dont le message
/// commence par `Cannot delete or update a parent row` (1451), que la route
/// traduit en `409 VAT_CODE_IN_USE` (Story tva1-4a, AC-7, C-0-4). Absent ou
/// d'une autre société → `NotFound`.
pub async fn delete_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
) -> Result<VatCode, DbError> {
    let existing = find_by_id_for_company(tx, company_id, id)
        .await?
        .ok_or(DbError::NotFound)?;
    if existing.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    let rows = sqlx::query("DELETE FROM vat_codes WHERE id = ? AND company_id = ? AND version = ?")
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
    Ok(existing)
}

/// Remplace les équivalences d'un code par `equivalences` (méthode, code
/// cible), validées par l'appelant (une par méthode, cible de la même société,
/// active et valide pour la méthode).
pub async fn replace_equivalences_in_tx(
    tx: &mut Transaction<'_, MySql>,
    code_id: i64,
    equivalences: &[(VatMethod, i64)],
) -> Result<(), DbError> {
    sqlx::query("DELETE FROM vat_code_equivalences WHERE code_id = ?")
        .bind(code_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    for (method, cible) in equivalences {
        sqlx::query(
            "INSERT INTO vat_code_equivalences (code_id, method, equivalent_code_id) \
             VALUES (?, ?, ?)",
        )
        .bind(code_id)
        .bind(method.as_str())
        .bind(cible)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    }
    Ok(())
}

/// Story 86-1b (AC-7) — **ajoute** au code `code_id` de la société les
/// équivalences `equivalences` (méthode, code cible), validées par l'appelant
/// (méthodes absentes du code, cibles de la société) : aucun autre champ du code
/// n'est réécrit, aucune équivalence existante n'est effacée (contrairement à
/// [`replace_equivalences_in_tx`]). La `version` du code est incrémentée **une
/// fois par appel** (et `updated_at` posé) : un `PUT` parti de la version lue
/// avant l'ajout est refusé au verrou optimiste au lieu d'effacer l'équivalence
/// ajoutée. Le code est lu `FOR UPDATE` dans la société : absent ou d'une autre
/// société → `NotFound`. **Sous le verrou de société.** Rend le code relu.
pub async fn add_equivalences_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    code_id: i64,
    equivalences: &[(VatMethod, i64)],
) -> Result<VatCode, DbError> {
    let verrouille: Option<i64> =
        sqlx::query_scalar("SELECT id FROM vat_codes WHERE id = ? AND company_id = ? FOR UPDATE")
            .bind(code_id)
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;
    if verrouille.is_none() {
        return Err(DbError::NotFound);
    }
    for (method, cible) in equivalences {
        sqlx::query(
            "INSERT INTO vat_code_equivalences (code_id, method, equivalent_code_id) \
             VALUES (?, ?, ?)",
        )
        .bind(code_id)
        .bind(method.as_str())
        .bind(cible)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    }
    sqlx::query(
        "UPDATE vat_codes SET version = version + 1, updated_at = CURRENT_TIMESTAMP(3) \
         WHERE id = ? AND company_id = ?",
    )
    .bind(code_id)
    .bind(company_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    find_by_id_for_company(tx, company_id, code_id)
        .await?
        .ok_or(DbError::NotFound)
}

/// Les emplois d'un code : pour chaque site de [`EMPLOIS`] qui en porte, le
/// couple (`table.colonne`, nombre de lignes). Vide : le code n'est pas employé.
pub async fn references_of_in_tx(
    tx: &mut Transaction<'_, MySql>,
    code_id: i64,
) -> Result<Vec<(String, i64)>, DbError> {
    let mut emplois = Vec::new();
    for (table, colonne) in EMPLOIS {
        let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM {table} WHERE {colonne} = ?"
        )))
        .bind(code_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)?;
        if n > 0 {
            emplois.push((format!("{table}.{colonne}"), n));
        }
    }
    Ok(emplois)
}

/// Pourquoi un taux du jeu n'a pas été installé (AC-8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateSkipReason {
    /// La clé `(company_id, jurisdiction, rate, valid_from)` est prise — le taux du jeu est
    /// déjà installé. Contrôlée en premier.
    Exists,
    /// Un taux **actif** de la catégorie chevauche la période.
    Overlap,
}

impl RateSkipReason {
    /// Valeur JSON (`exists`, `overlap`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Exists => "exists",
            Self::Overlap => "overlap",
        }
    }
}

/// Un taux du jeu, désigné par sa catégorie et son début de validité.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateRef {
    pub category: String,
    pub valid_from: NaiveDate,
}

/// Compte rendu de [`install_swiss_set_in_tx`] (AC-8). Ni société ni identifiant
/// interne : des codes et des taux désignés par leur catégorie et leur date.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SwissSetReport {
    pub codes_installed: Vec<String>,
    pub codes_skipped: Vec<String>,
    /// Story 83-4a (AC-14) — les anciens codes de `CODES_RETIRES_DU_JEU`
    /// retirés (chiffre posé, désactivés) ; vide d'ordinaire.
    pub codes_retired: Vec<String>,
    /// Story 86-4c (AC-18) — le code à option du jeu resté dans la forme que le
    /// jeu posait jusqu'ici (trois méthodes), à qui la réinstallation a retiré
    /// la TDFN et le taux forfaitaire (art. 77 al. 3 OTVA pour la TDFN, art. 97
    /// al. 3 OTVA pour le forfait) ; vide d'ordinaire.
    pub codes_restricted: Vec<String>,
    pub rates_installed: Vec<RateRef>,
    pub rates_skipped: Vec<(RateRef, RateSkipReason)>,
}

impl SwissSetReport {
    /// `true` si l'installation a inséré au moins un code ou un taux, retiré un
    /// ancien code (Story 83-4a) ou restreint le code à option (Story 86-4c) —
    /// seul cas où elle s'inscrit au journal d'audit (choix C-1-19).
    pub fn installed_anything(&self) -> bool {
        !self.codes_installed.is_empty()
            || !self.rates_installed.is_empty()
            || !self.codes_retired.is_empty()
            || !self.codes_restricted.is_empty()
    }

    /// Le compte rendu en JSON, clés en `snake_case` (détail de l'entrée d'audit)
    /// ou en `camelCase` (réponse de la route).
    pub fn to_json(&self, camel: bool) -> serde_json::Value {
        let k = |snake: &'static str, camel_key: &'static str| {
            if camel { camel_key } else { snake }
        };
        let rate = |r: &RateRef| {
            let mut m = serde_json::Map::new();
            m.insert("category".into(), r.category.clone().into());
            m.insert(
                k("valid_from", "validFrom").into(),
                r.valid_from.to_string().into(),
            );
            m
        };
        let mut o = serde_json::Map::new();
        o.insert(
            k("codes_installed", "codesInstalled").into(),
            self.codes_installed.clone().into(),
        );
        o.insert(
            k("codes_skipped", "codesSkipped").into(),
            self.codes_skipped.clone().into(),
        );
        o.insert(
            k("codes_retired", "codesRetired").into(),
            self.codes_retired.clone().into(),
        );
        o.insert(
            k("codes_restricted", "codesRestricted").into(),
            self.codes_restricted.clone().into(),
        );
        o.insert(
            k("rates_installed", "ratesInstalled").into(),
            self.rates_installed
                .iter()
                .map(|r| serde_json::Value::Object(rate(r)))
                .collect::<Vec<_>>()
                .into(),
        );
        o.insert(
            k("rates_skipped", "ratesSkipped").into(),
            self.rates_skipped
                .iter()
                .map(|(r, reason)| {
                    let mut m = rate(r);
                    m.insert("reason".into(), reason.as_str().into());
                    serde_json::Value::Object(m)
                })
                .collect::<Vec<_>>()
                .into(),
        );
        serde_json::Value::Object(o)
    }
}

/// Installe le jeu suisse (AC-8) dans la transaction de l'appelant : les codes de
/// [`JEU_SUISSE`] absents, puis les taux de [`TAUX_SUISSES_2018_2023`] absents.
///
/// Story 81-1c (AC-11) : le jeu est le **jeu définitif** de codes lisibles
/// (trente et un depuis la Story 85-6b1) ; un code déjà présent est ignoré, **rien
/// n'est renommé, fusionné ni supprimé** (une base qui porte l'ancien jeu de
/// 81-1a reçoit les codes du jeu à côté des anciens ; aucune version publiée ne
/// l'a livré, choix C-0-11). Codes et taux sont installés en `CH`.
///
/// - prend **lui-même** le verrou de société (sans effet s'il est déjà tenu) ;
/// - l'absence d'un code se décide **par la base** (collation : un `tva` saisi
///   compte comme `TVA` présent) ;
/// - `INSERT` **simple**, jamais `INSERT IGNORE` (qui changerait un refus de
///   `CHECK` ou de clé étrangère en avertissement) : une erreur remonte et
///   annule la transaction ;
/// - ne modifie **aucun** code ni taux existant, **à deux exceptions près** ; la
///   première est bornée à `CODES_RETIRES_DU_JEU` (Story 83-4a, AC-14) : un ancien code de
///   cette liste présent dans la forme qu'installait la Story 81-1c (genre
///   `acquisition`, `CH`, aucun chiffre) reçoit le chiffre de déduction de son
///   remplaçant (l'effet qu'il avait déjà : aucun chiffre passé ne bouge), est
///   désactivé et voit sa `version` incrémentée ; ses lignes restent intactes.
///   Un code de même nom d'une autre forme n'est pas touché ; la seconde (Story
///   86-4c, AC-18 ; art. 77 al. 3 OTVA pour la TDFN, art. 97 al. 3 OTVA pour le
///   forfait) : le code à option du jeu (entrée au
///   chiffre `CHIFFRE_OPTION`), présent dans la forme que le jeu posait jusqu'ici
///   (genre `sale`, `CH`, même chiffre, même catégorie, les trois méthodes
///   cochées), perd `net_tax_rate` et `flat_rate`, `version` incrémentée — ni
///   désactivé ni renommé ; `active`, libellé, part déductible, équivalences et
///   lignes restent intacts ; un code ainsi modifié par ailleurs, ou de même nom
///   d'une autre forme, n'est pas touché (`codes_restricted`) ;
/// - un taux n'est pas inséré si la clé `(company_id, jurisdiction, rate,
///   valid_from)` est prise
///   (`exists`, contrôlé en premier) ou si un taux **actif** de sa catégorie
///   chevauche la période (`overlap`).
///
/// Ordre des verrous : `companies → vat_codes → vat_rates`. N'écrit pas
/// d'audit : l'appelant appelle [`trace_swiss_set_in_tx`]. Ne commite jamais.
pub async fn install_swiss_set_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
) -> Result<SwissSetReport, DbError> {
    bank_accounts::acquire_company_sentinel_lock(tx, company_id).await?;
    let mut report = SwissSetReport::default();

    for c in JEU_SUISSE {
        if code_exists_in_tx(tx, company_id, c.code, None).await? {
            report.codes_skipped.push(c.code.to_string());
            continue;
        }
        let f = VatCodeFields {
            code: c.code.to_string(),
            label: c.label_key.to_string(),
            kind: c.kind,
            form_box: c.form_box,
            rate_category: c.rate_category.map(str::to_string),
            methods: c.methods,
            deductible_pct: Decimal::new(10000, 2),
            active: true,
            reverse_charge: c.reverse_charge,
            // Story 86-1a : le jeu suisse n'a aucun code d'activité.
            activity_id: None,
        };
        create_in_tx(tx, company_id, &f).await?;
        report.codes_installed.push(c.code.to_string());
    }

    // Story 83-4a (AC-14) : les anciens codes retirés du jeu.
    for (ancien, remplacant) in CODES_RETIRES_DU_JEU {
        let chiffre = JEU_SUISSE
            .iter()
            .find(|c| c.code == *remplacant)
            .and_then(|c| c.form_box)
            .and_then(|b| i16::try_from(b).ok())
            .ok_or_else(|| {
                DbError::Invariant(format!(
                    "remplaçant {remplacant} de {ancien} absent du jeu ou sans chiffre"
                ))
            })?;
        let modifies = sqlx::query(
            "UPDATE vat_codes SET form_box = ?, active = FALSE, version = version + 1 \
             WHERE company_id = ? AND code = ? AND kind = ? AND jurisdiction = ? \
             AND form_box IS NULL",
        )
        .bind(chiffre)
        .bind(company_id)
        .bind(*ancien)
        .bind(VatCodeKind::Acquisition.as_str())
        .bind(Juridiction::CH.as_str())
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
        if modifies > 0 {
            report.codes_retired.push(ancien.to_string());
        }
    }

    // Story 86-4c (AC-18) : la seconde exception — le code à option resté dans la
    // forme que le jeu posait jusqu'ici (trois méthodes) perd la TDFN et le taux
    // forfaitaire (art. 77 al. 3 OTVA pour la TDFN, art. 97 al. 3 OTVA pour le
    // forfait). Nom, chiffre et catégorie lus sur
    // l'entrée du jeu au chiffre de l'option, jamais écrits ici.
    let option = JEU_SUISSE
        .iter()
        .find(|c| {
            c.kind == VatCodeKind::Sale
                && c.form_box == Some(kesh_core::accounting::vat_form::CHIFFRE_OPTION)
        })
        .ok_or_else(|| DbError::Invariant("code à option absent du jeu suisse".into()))?;
    let chiffre_option = i16::try_from(kesh_core::accounting::vat_form::CHIFFRE_OPTION)
        .map_err(|_| DbError::Invariant("chiffre de l'option hors de SMALLINT".into()))?;
    let restreints = sqlx::query(
        "UPDATE vat_codes SET valid_net_tax_rate = FALSE, valid_flat_rate = FALSE, \
         version = version + 1 \
         WHERE company_id = ? AND code = ? AND kind = ? AND jurisdiction = ? \
         AND form_box = ? AND rate_category = ? AND valid_effective = TRUE \
         AND valid_net_tax_rate = TRUE AND valid_flat_rate = TRUE",
    )
    .bind(company_id)
    .bind(option.code)
    .bind(VatCodeKind::Sale.as_str())
    .bind(Juridiction::CH.as_str())
    .bind(chiffre_option)
    .bind(option.rate_category)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if restreints > 0 {
        report.codes_restricted.push(option.code.to_string());
    }

    for t in TAUX_SUISSES_2018_2023 {
        let r = RateRef {
            category: t.category.to_string(),
            valid_from: t.valid_from_date(),
        };
        if vat_rates::key_exists_in_tx(
            tx,
            company_id,
            Juridiction::CH,
            t.rate(),
            t.valid_from_date(),
        )
        .await?
        {
            report.rates_skipped.push((r, RateSkipReason::Exists));
            continue;
        }
        if vat_rates::has_overlap_in_category(
            tx,
            company_id,
            Juridiction::CH,
            t.category,
            t.valid_from_date(),
            Some(t.valid_to_date()),
            0,
        )
        .await?
        {
            report.rates_skipped.push((r, RateSkipReason::Overlap));
            continue;
        }
        vat_rates::create_for_company(
            tx,
            &NewVatRate {
                company_id,
                jurisdiction: Juridiction::CH,
                category: t.category.to_string(),
                label: t.label_key.to_string(),
                rate: t.rate(),
                valid_from: t.valid_from_date(),
                valid_to: Some(t.valid_to_date()),
            },
        )
        .await?;
        report.rates_installed.push(r);
    }
    Ok(report)
}

/// **Le seul écrivain** de l'entrée `vat_code.swiss_set_installed` (AC-9) :
/// appelé par `finalize`, `seed_demo` et `POST /vat-codes/swiss-set`. N'écrit
/// rien si le compte rendu n'installe rien (choix C-1-19). Composée par
/// `NewAuditLogEntry::for_actor` : attribuée à la clé d'API quand elle agit
/// (#431). Détail en `snake_case`.
pub async fn trace_swiss_set_in_tx(
    tx: &mut Transaction<'_, MySql>,
    user_id: i64,
    api_key_id: Option<i64>,
    report: &SwissSetReport,
) -> Result<(), DbError> {
    if !report.installed_anything() {
        return Ok(());
    }
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            user_id,
            api_key_id,
            "vat_code.swiss_set_installed",
            "vat_code",
            AUDIT_ENTITY_ID_NONE,
            Some(report.to_json(false)),
        ),
    )
    .await?;
    Ok(())
}
