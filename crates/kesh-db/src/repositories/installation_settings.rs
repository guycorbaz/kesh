//! Story v0172-session (0.17.3, #876, CR #891) — dépôt du singleton système
//! `_kesh_installation_settings` : les réglages de l'installation faits dans
//! l'interface : la durée d'inactivité de la session et, depuis la story 2067a, le
//! réglage « rester connecté » (interrupteur et durée maximale).
//!
//! Table **système** (comme `_kesh_version` et `_kesh_backup_schedule`) : hors
//! de `TABLES_TO_TRUNCATE`, donc jamais exportée dans un `.keshbackup`, jamais
//! restaurée, jamais vidée par la réinitialisation de démonstration. **Aucune
//! ligne n'est posée par la migration** : tant que rien n'est enregistré,
//! [`get`] rend les défauts du code (`SESSION_IDLE_DEFAULT`, version 0) —
//! précédent `mcp_server_settings`.
//!
//! Verrou optimiste où `version == 0` désigne « aucune ligne » : `INSERT`
//! (une ligne apparue entre-temps ⇒ conflit) ; `version ≥ 1` : `UPDATE …
//! WHERE version = ?`. Le seul écrivain, [`update_settings`], écrit l'audit
//! `admin.session_settings_updated` (`before` / `after`) dans la même
//! transaction ; une valeur inchangée n'écrit rien (ni ligne, ni audit,
//! ni version), comme `backup_schedule::update_settings`.

use sqlx::MySqlPool;

use crate::entities::AUDIT_ENTITY_ID_NONE;
use crate::entities::audit_log::NewAuditLogEntry;
use crate::errors::{DbError, map_db_error};
use crate::repositories::{audit_log, refresh_tokens};

/// Durée d'inactivité minimale (minutes) — miroir de la contrainte
/// `chk_kesh_installation_settings_idle`.
pub const SESSION_IDLE_MIN: i32 = 1;
/// Durée d'inactivité maximale (minutes) : 24 heures.
pub const SESSION_IDLE_MAX: i32 = 1440;
/// Durée d'inactivité par défaut (minutes), tant que rien n'est enregistré.
pub const SESSION_IDLE_DEFAULT: i32 = 60;

/// Story 2067a — durée maximale d'une session « rester connecté » : minimum (jours),
/// miroir de la contrainte `chk_kesh_installation_settings_remember_days`.
pub const REMEMBER_DAYS_MIN: i32 = 1;
/// Durée maximale d'une session « rester connecté » : maximum (jours).
pub const REMEMBER_DAYS_MAX: i32 = 30;
/// Durée maximale par défaut (jours), tant que rien n'est enregistré.
pub const REMEMBER_DAYS_DEFAULT: i32 = 30;

/// Les réglages de l'installation ; `version == 0` : rien n'est enregistré
/// (défauts du code).
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::FromRow)]
pub struct InstallationSettings {
    /// Durée d'inactivité de la session, en minutes, dans
    /// `[SESSION_IDLE_MIN, SESSION_IDLE_MAX]`.
    pub session_idle_minutes: i32,
    /// Verrou optimiste.
    pub version: i32,
    /// Story 2067a — la fonction « rester connecté » est-elle activée ?
    pub remember_device_enabled: bool,
    /// Story 2067a — durée maximale d'une session « rester connecté », en jours,
    /// dans `[REMEMBER_DAYS_MIN, REMEMBER_DAYS_MAX]`.
    pub remember_device_days: i32,
}

impl InstallationSettings {
    /// Les défauts du code (aucune ligne enregistrée).
    pub const DEFAULTS: Self = Self {
        session_idle_minutes: SESSION_IDLE_DEFAULT,
        version: 0,
        remember_device_enabled: true,
        remember_device_days: REMEMBER_DAYS_DEFAULT,
    };
}

/// La durée est-elle dans les bornes ?
pub fn is_valid_session_idle_minutes(minutes: i32) -> bool {
    (SESSION_IDLE_MIN..=SESSION_IDLE_MAX).contains(&minutes)
}

/// Story 2067a — la durée maximale « rester connecté » est-elle dans les bornes ?
pub fn is_valid_remember_device_days(days: i32) -> bool {
    (REMEMBER_DAYS_MIN..=REMEMBER_DAYS_MAX).contains(&days)
}

const SELECT_SQL: &str = "SELECT session_idle_minutes, version, remember_device_enabled, \
     remember_device_days FROM _kesh_installation_settings WHERE id = 1";

/// Les réglages, ou les défauts du code s'il n'y a pas de ligne. N'écrit rien.
pub async fn get(pool: &MySqlPool) -> Result<InstallationSettings, DbError> {
    Ok(sqlx::query_as::<_, InstallationSettings>(SELECT_SQL)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)?
        .unwrap_or(InstallationSettings::DEFAULTS))
}

/// Story 113-6b (#958) — [`get`] **dans la transaction de l'appelant**, qui
/// retient le réglage en lecture partagée jusqu'à la fin de celle-ci : son
/// enregistrement ([`update_settings`]) attend la fin de la transaction, et une
/// autre lecture partagée ne l'attend pas. La ligne rendue est la ligne courante.
///
/// Pour qui **ouvre une session** (connexion, renouvellement) : le réglage se lit
/// avant le compte ([`crate::repositories::users::lock_by_id_shared_in_tx`]).
///
/// Sans ligne enregistrée, rend les défauts du code ; le premier enregistrement
/// attend de même la fin de la transaction.
pub async fn get_shared_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
) -> Result<InstallationSettings, DbError> {
    Ok(
        sqlx::query_as::<_, InstallationSettings>(sqlx::AssertSqlSafe(format!(
            "{SELECT_SQL} LOCK IN SHARE MODE"
        )))
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?
        .unwrap_or(InstallationSettings::DEFAULTS),
    )
}

/// Enregistre la durée d'inactivité sous verrou optimiste et écrit l'audit
/// `admin.session_settings_updated` dans la même transaction.
///
/// - valeur hors bornes ⇒ [`DbError::Invariant`] (le handler la refuse avant,
///   en 400) ;
/// - version périmée, ou ligne apparue alors que `expected_version == 0` ⇒
///   [`DbError::OptimisticLockConflict`] ;
/// - ⚠️ deux appels simultanés à `expected_version == 0` sur table vide
///   s'interbloquent (verrous d'intervalle du `FOR UPDATE`, puis deux
///   `INSERT`) : la victime rend `DbError::Sqlx` (1213), **pas** le conflit.
///   L'appelant rejoue par `kesh_db::retry::retry_on_deadlock` ; le rejeu voit
///   la ligne et rend le conflit (route `session_settings`, choix C-v0172s-59) ;
/// - valeur inchangée ⇒ rien d'écrit, l'état courant est rendu.
#[cfg(test)]
pub async fn update_session_idle_minutes(
    pool: &MySqlPool,
    expected_version: i32,
    user_id: i64,
    minutes: i32,
) -> Result<InstallationSettings, DbError> {
    // La durée seule : l'interrupteur et D restent ce qu'ils sont (aucune coupure,
    // donc aucune révocation : l'horloge passée n'est jamais lue).
    Ok(update_settings(
        pool,
        expected_version,
        user_id,
        SettingsChange {
            session_idle_minutes: Some(minutes),
            ..SettingsChange::default()
        },
        chrono::Utc::now().naive_utc(),
    )
    .await?
    .settings)
}

/// Story 2067a — ce que l'Administrateur change ; `None` = inchangé.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SettingsChange {
    pub session_idle_minutes: Option<i32>,
    pub remember_device_enabled: Option<bool>,
    pub remember_device_days: Option<i32>,
}

/// Story 2067a — résultat de [`update_settings`] : les réglages après écriture, et,
/// si la fonction « rester connecté » vient d'être **coupée**, le nombre de sessions
/// marquées vivantes fermées.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsUpdate {
    pub settings: InstallationSettings,
    pub revoked_sessions: Option<u64>,
}

/// Story 2067a — enregistre les réglages sous verrou optimiste, mêmes règles que
/// [`update_session_idle_minutes`] (qui en est le cas particulier), pour les trois
/// champs : durée d'inactivité, interrupteur « rester connecté », durée maximale D.
///
/// - un champ hors bornes ⇒ [`DbError::Invariant`] ;
/// - **coupure** (`true → false` de l'interrupteur, y compris sur table vide, où
///   il vaut `true` par défaut) : dans la **même transaction**, les sessions
///   marquées sont révoquées (`admin_disable`) et `admin.remember_device_disabled`
///   est écrit avec le nombre de sessions **vivantes** fermées ; une panne de l'un
///   ou de l'autre défait tout (interrupteur resté activé) ;
/// - enregistrer D seul ne révoque rien.
pub async fn update_settings(
    pool: &MySqlPool,
    expected_version: i32,
    user_id: i64,
    change: SettingsChange,
    now: chrono::NaiveDateTime,
) -> Result<SettingsUpdate, DbError> {
    if let Some(m) = change.session_idle_minutes
        && !is_valid_session_idle_minutes(m)
    {
        return Err(DbError::Invariant(format!(
            "durée d'inactivité hors bornes : {m}"
        )));
    }
    if let Some(d) = change.remember_device_days
        && !is_valid_remember_device_days(d)
    {
        return Err(DbError::Invariant(format!(
            "durée « rester connecté » hors bornes : {d}"
        )));
    }
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let before = sqlx::query_as::<_, InstallationSettings>(sqlx::AssertSqlSafe(format!(
        "{SELECT_SQL} FOR UPDATE"
    )))
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_db_error)?
    .unwrap_or(InstallationSettings::DEFAULTS);
    if before.version != expected_version {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::OptimisticLockConflict);
    }
    let minutes = change
        .session_idle_minutes
        .unwrap_or(before.session_idle_minutes);
    let enabled = change
        .remember_device_enabled
        .unwrap_or(before.remember_device_enabled);
    let days = change
        .remember_device_days
        .unwrap_or(before.remember_device_days);
    if before.session_idle_minutes == minutes
        && before.remember_device_enabled == enabled
        && before.remember_device_days == days
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Ok(SettingsUpdate {
            settings: before,
            revoked_sessions: None,
        });
    }
    if expected_version == 0 {
        let inserted = sqlx::query(
            "INSERT INTO _kesh_installation_settings \
             (id, session_idle_minutes, remember_device_enabled, remember_device_days, version) \
             VALUES (1, ?, ?, ?, 1)",
        )
        .bind(minutes)
        .bind(enabled)
        .bind(days)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error);
        match inserted {
            Ok(_) => {}
            Err(DbError::UniqueConstraintViolation(_)) => {
                tx.rollback().await.map_err(map_db_error)?;
                return Err(DbError::OptimisticLockConflict);
            }
            Err(e) => return Err(e),
        }
    } else {
        let rows = sqlx::query(
            "UPDATE _kesh_installation_settings SET session_idle_minutes = ?, \
             remember_device_enabled = ?, remember_device_days = ?, \
             version = version + 1 WHERE id = 1 AND version = ?",
        )
        .bind(minutes)
        .bind(enabled)
        .bind(days)
        .bind(expected_version)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
        if rows == 0 {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::OptimisticLockConflict);
        }
    }
    let after = sqlx::query_as::<_, InstallationSettings>(SELECT_SQL)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::user(
            user_id,
            "admin.session_settings_updated",
            "installation",
            AUDIT_ENTITY_ID_NONE,
            Some(serde_json::json!({
                "before": {
                    "sessionIdleMinutes": before.session_idle_minutes,
                    "rememberDeviceEnabled": before.remember_device_enabled,
                    "rememberDeviceDays": before.remember_device_days,
                },
                "after": {
                    "sessionIdleMinutes": after.session_idle_minutes,
                    "rememberDeviceEnabled": after.remember_device_enabled,
                    "rememberDeviceDays": after.remember_device_days,
                },
            })),
        ),
    )
    .await?;
    // Coupure de la fonction (C8) : révocation et audit dans la même transaction.
    let mut revoked_sessions = None;
    if before.remember_device_enabled && !after.remember_device_enabled {
        let n = refresh_tokens::revoke_remembered_in_tx(&mut tx, "admin_disable", now).await?;
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::user(
                user_id,
                "admin.remember_device_disabled",
                "installation",
                AUDIT_ENTITY_ID_NONE,
                Some(serde_json::json!({ "revoked_sessions": n })),
            ),
        )
        .await?;
        revoked_sessions = Some(n);
    }
    tx.commit().await.map_err(map_db_error)?;
    Ok(SettingsUpdate {
        settings: after,
        revoked_sessions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{NewUser, Role};
    use crate::repositories::users;

    async fn admin(pool: &MySqlPool) -> i64 {
        crate::test_fixtures::seed_stub_company_only(pool)
            .await
            .unwrap();
        let company_id: i64 = sqlx::query_scalar("SELECT MIN(id) FROM companies")
            .fetch_one(pool)
            .await
            .unwrap();
        users::create(
            pool,
            NewUser {
                username: "admin-reglages".into(),
                password_hash: "$argon2id$v=19$m=19456,t=2,p=1$mock$mock_hash_for_tests".into(),
                role: Role::Admin,
                active: true,
                company_id,
                email: None,
            },
        )
        .await
        .unwrap()
        .id
    }

    async fn audits(pool: &MySqlPool) -> Vec<serde_json::Value> {
        let rows: Vec<Option<Vec<u8>>> = sqlx::query_scalar(
            "SELECT details_json FROM audit_log \
             WHERE action = 'admin.session_settings_updated' ORDER BY id",
        )
        .fetch_all(pool)
        .await
        .unwrap();
        rows.into_iter()
            .map(|b| serde_json::from_slice(&b.unwrap_or_default()).unwrap())
            .collect()
    }

    async fn rows(pool: &MySqlPool) -> i64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM _kesh_installation_settings")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn empty_table_reads_the_defaults(pool: MySqlPool) {
        assert_eq!(
            get(&pool).await.unwrap(),
            InstallationSettings {
                session_idle_minutes: 60,
                version: 0,
                ..InstallationSettings::DEFAULTS
            }
        );
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn update_inserts_then_updates_with_audit_and_lock(pool: MySqlPool) {
        let uid = admin(&pool).await;
        let s = update_session_idle_minutes(&pool, 0, uid, 90)
            .await
            .unwrap();
        assert_eq!(
            s,
            InstallationSettings {
                session_idle_minutes: 90,
                version: 1,
                ..InstallationSettings::DEFAULTS
            }
        );
        let a = audits(&pool).await;
        assert_eq!(a.len(), 1);
        assert_eq!(a[0]["before"]["sessionIdleMinutes"], 60);
        assert_eq!(a[0]["after"]["sessionIdleMinutes"], 90);

        assert!(matches!(
            update_session_idle_minutes(&pool, 0, uid, 30).await,
            Err(DbError::OptimisticLockConflict)
        ));
        let s = update_session_idle_minutes(&pool, 1, uid, 30)
            .await
            .unwrap();
        assert_eq!(s.version, 2);
        assert_eq!(get(&pool).await.unwrap().session_idle_minutes, 30);
        assert_eq!(audits(&pool).await.len(), 2);
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn unchanged_value_writes_nothing(pool: MySqlPool) {
        let uid = admin(&pool).await;
        let s = update_session_idle_minutes(&pool, 0, uid, 60)
            .await
            .unwrap();
        assert_eq!(s, InstallationSettings::DEFAULTS);
        assert_eq!(rows(&pool).await, 0, "aucune ligne créée");
        assert!(audits(&pool).await.is_empty(), "aucun audit");

        update_session_idle_minutes(&pool, 0, uid, 90)
            .await
            .unwrap();
        let s = update_session_idle_minutes(&pool, 1, uid, 90)
            .await
            .unwrap();
        assert_eq!(s.version, 1, "version inchangée");
        assert_eq!(audits(&pool).await.len(), 1, "aucun audit de plus");
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn out_of_range_values_are_refused(pool: MySqlPool) {
        let uid = admin(&pool).await;
        for m in [0, 1441, -5] {
            assert!(matches!(
                update_session_idle_minutes(&pool, 0, uid, m).await,
                Err(DbError::Invariant(_))
            ));
        }
        assert_eq!(rows(&pool).await, 0);
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn constraints_refuse_bad_rows(pool: MySqlPool) {
        sqlx::query("INSERT INTO _kesh_installation_settings (id) VALUES (1)")
            .execute(&pool)
            .await
            .unwrap();
        for sql in [
            "INSERT INTO _kesh_installation_settings (id) VALUES (2)",
            "UPDATE _kesh_installation_settings SET session_idle_minutes = 0 WHERE id = 1",
            "UPDATE _kesh_installation_settings SET session_idle_minutes = 1441 WHERE id = 1",
        ] {
            assert!(
                sqlx::query(sqlx::AssertSqlSafe(sql))
                    .execute(&pool)
                    .await
                    .is_err(),
                "la contrainte doit refuser : {sql}"
            );
        }
    }

    /// Story 2067a (AC 5, T-19, M8) — la contrainte SQL refuse D = 0 et D = 31, et
    /// le dépôt aussi ; les bornes 1 et 30 passent.
    #[sqlx::test(migrations = "./test-schema")]
    async fn remember_days_are_bounded_by_repository_and_constraint(pool: MySqlPool) {
        let uid = admin(&pool).await;
        let now = chrono::Utc::now().naive_utc();
        for d in [0, 31, -1, 365] {
            assert!(matches!(
                update_settings(
                    &pool,
                    0,
                    uid,
                    SettingsChange {
                        remember_device_days: Some(d),
                        ..SettingsChange::default()
                    },
                    now
                )
                .await,
                Err(DbError::Invariant(_))
            ));
        }
        assert_eq!(rows(&pool).await, 0, "rien d'écrit");
        assert!(audits(&pool).await.is_empty(), "aucun audit");

        sqlx::query("INSERT INTO _kesh_installation_settings (id) VALUES (1)")
            .execute(&pool)
            .await
            .unwrap();
        for d in [0, 31] {
            assert!(
                sqlx::query("UPDATE _kesh_installation_settings SET remember_device_days = ?")
                    .bind(d)
                    .execute(&pool)
                    .await
                    .is_err(),
                "la contrainte doit refuser D = {d}"
            );
        }
        for d in [1, 30] {
            sqlx::query("UPDATE _kesh_installation_settings SET remember_device_days = ?")
                .bind(d)
                .execute(&pool)
                .await
                .unwrap();
        }
    }

    async fn sessions_marquees(pool: &MySqlPool, user_id: i64, n: usize) -> Vec<String> {
        let mut tokens = Vec::new();
        for _ in 0..n {
            let t = uuid::Uuid::new_v4().to_string();
            refresh_tokens::create(
                pool,
                crate::entities::NewRefreshToken {
                    user_id,
                    token: t.clone(),
                    expires_at: (chrono::Utc::now() + chrono::Duration::days(5)).naive_utc(),
                    remember_device: true,
                },
            )
            .await
            .unwrap();
            tokens.push(t);
        }
        tokens
    }

    async fn vivantes(pool: &MySqlPool) -> i64 {
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM refresh_tokens WHERE remember_device = TRUE AND revoked_at IS NULL",
        )
        .fetch_one(pool)
        .await
        .unwrap()
    }

    async fn coupures(pool: &MySqlPool) -> Vec<serde_json::Value> {
        let rows: Vec<Option<Vec<u8>>> = sqlx::query_scalar(
            "SELECT details_json FROM audit_log \
             WHERE action = 'admin.remember_device_disabled' ORDER BY id",
        )
        .fetch_all(pool)
        .await
        .unwrap();
        rows.into_iter()
            .map(|b| serde_json::from_slice(&b.unwrap_or_default()).unwrap())
            .collect()
    }

    fn off() -> SettingsChange {
        SettingsChange {
            remember_device_enabled: Some(false),
            ..SettingsChange::default()
        }
    }

    /// Story 2067a (C8, T-17, T-17b, M9, M19) — la coupure sur **table vide** (version
    /// 0) ferme les sessions marquées vivantes et écrit l'audit avec leur nombre ;
    /// une seconde coupure n'écrit rien ; D seul ne révoque rien.
    #[sqlx::test(migrations = "./test-schema")]
    async fn coupure_sur_table_vide_revoque_et_audite_une_seule_fois(pool: MySqlPool) {
        let uid = admin(&pool).await;
        let now = chrono::Utc::now().naive_utc();
        sessions_marquees(&pool, uid, 2).await;

        // D seul : aucune révocation, aucune entrée de coupure.
        let r = update_settings(
            &pool,
            0,
            uid,
            SettingsChange {
                remember_device_days: Some(7),
                ..SettingsChange::default()
            },
            now,
        )
        .await
        .unwrap();
        assert_eq!(r.revoked_sessions, None);
        assert_eq!(r.settings.remember_device_days, 7);
        assert_eq!(vivantes(&pool).await, 2);
        assert!(coupures(&pool).await.is_empty());

        let r = update_settings(&pool, 1, uid, off(), now).await.unwrap();
        assert_eq!(r.revoked_sessions, Some(2));
        assert!(!r.settings.remember_device_enabled);
        assert_eq!(vivantes(&pool).await, 0);
        let c = coupures(&pool).await;
        assert_eq!(c.len(), 1);
        assert_eq!(c[0]["revoked_sessions"], 2);

        // Seconde coupure : valeur inchangée, rien d'écrit.
        let r = update_settings(&pool, 2, uid, off(), now).await.unwrap();
        assert_eq!(r.revoked_sessions, None);
        assert_eq!(coupures(&pool).await.len(), 1);
    }

    /// Story 2067a (C8, M19) — la coupure **sur table vide, version 0**, est bien un
    /// `true → false` (l'interrupteur vaut `true` par défaut).
    #[sqlx::test(migrations = "./test-schema")]
    async fn coupure_au_premier_enregistrement_est_vue(pool: MySqlPool) {
        let uid = admin(&pool).await;
        let now = chrono::Utc::now().naive_utc();
        sessions_marquees(&pool, uid, 1).await;
        let r = update_settings(&pool, 0, uid, off(), now).await.unwrap();
        assert_eq!(r.revoked_sessions, Some(1));
        assert_eq!(r.settings.session_idle_minutes, 60, "N inchangé");
        assert_eq!(vivantes(&pool).await, 0);
        assert_eq!(coupures(&pool).await.len(), 1);
    }

    /// Story 2067a — réactiver ne rouvre aucune session fermée.
    #[sqlx::test(migrations = "./test-schema")]
    async fn reactiver_ne_rouvre_rien(pool: MySqlPool) {
        let uid = admin(&pool).await;
        let now = chrono::Utc::now().naive_utc();
        sessions_marquees(&pool, uid, 1).await;
        update_settings(&pool, 0, uid, off(), now).await.unwrap();
        let r = update_settings(
            &pool,
            1,
            uid,
            SettingsChange {
                remember_device_enabled: Some(true),
                ..SettingsChange::default()
            },
            now,
        )
        .await
        .unwrap();
        assert!(r.settings.remember_device_enabled);
        assert_eq!(vivantes(&pool).await, 0);
    }

    #[test]
    fn system_table_is_not_in_the_backup_inventory() {
        assert!(
            !crate::backup::TABLES_TO_TRUNCATE.contains(&"_kesh_installation_settings"),
            "_kesh_installation_settings est une table système : l'ajouter à l'inventaire \
             rendrait toute sauvegarde antérieure inimportable"
        );
    }
}
