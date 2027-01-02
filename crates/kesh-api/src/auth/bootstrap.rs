//! Bootstrap : matrice 6 cas (Story v011-5) — création/recovery du compte
//! admin selon l'état de la DB et la présence des vars `KESH_ADMIN_*`.
//!
//! Appelé depuis `main.rs` après l'exécution des migrations. Idempotent
//! et tolérant aux race conditions (démarrage concurrent de plusieurs
//! instances contre la même DB) : la réparation qui précède les cas
//! (Story 15-7b3) verrouille `companies … FOR UPDATE` en premier, si bien
//! que deux instances se **sérialisent** sur elle **dès que la base porte au
//! moins une société** — la seconde attend le `commit` de la première, puis
//! ne trouve plus rien à réparer. Sur une base sans société, ce verrou ne
//! tient aucune ligne : elles se sérialisent alors sur les lignes `users`,
//! `api_keys` et `mcp_keys` (dans cet ordre) que verrouille la règle des
//! principaux (raisonné, non testé).
//!
//! **Avant la matrice, à chaque démarrage** (Story 15-7b3, #528, #542) :
//! réparation de l'installation (`companies::repair_installation_in_tx`) —
//! principaux orphelins d'une remise à zéro v0.12.x, sociétés provisoires
//! superflues. Rien sur une installation saine ; un échec est journalisé et
//! **n'empêche pas** le démarrage.
//!
//! **Matrice 6 cas** (cf. story v011-5 Scope) :
//!
//! | # | users | has_admin_env | comportement                                                  |
//! |---|-------|---------------|---------------------------------------------------------------|
//! | 1 | 0     | false         | INSERT stub company si aucune société (#542) ; admin via `/setup` |
//! | 2 | 0     | true          | INSERT stub + admin (bootstrap déclaratif, ≡ v011-2)           |
//! | 3 | > 0   | false         | no-op (régime nominal ; la réparation l'a précédé)             |
//! | 4 | > 0   | true, match user, hash identique | no-op silencieux + warn « retirer les vars » |
//! | 5 | > 0   | true, match user, hash diff | **RECOVERY** : warn préventif + une transaction (UPDATE + audit_log + revoke_all) + error! ; une étape échoue : rien ne change, erreur rendue |
//! | 6 | > 0   | true, no match  | no-op + warn « no user matches KESH_ADMIN_USERNAME=<x> »      |
//!
//! Retourne le `user_count` post-bootstrap (utilisé par `main.rs` pour
//! initialiser `AppState::users_exist`).

use kesh_db::entities::{Language, NewAuditLogEntry, NewUser, Role};
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::companies::{self, RepairTrigger};
use kesh_db::repositories::{audit_log, refresh_tokens, users};
use sqlx::MySqlPool;

use crate::auth::password::{hash_password_async, verify_password_async};
use crate::config::Config;
use crate::errors::AppError;

/// Aides de montage réservées aux tests (Story 15-7b3, C-15-7b3-4) : hors
/// de `kesh-db/src`, incluses ici pour le seul binaire de tests unitaires.
#[cfg(test)]
#[path = "../../../kesh-db/tests/support/installations_atteintes.rs"]
mod installations_atteintes;

// Les valeurs d'une société provisoire (`STUB_COMPANY_NAME`,
// `STUB_COMPANY_ADDRESS`) et son insertion (`companies::insert_stub`) vivent
// dans `kesh_db::repositories::companies` depuis la Story 15-7b2 : partagées par
// le bootstrap, le choix de la langue et la remise à zéro (`kesh-seed`, qui ne
// dépend pas de `kesh-api`).

/// Matrice 6 cas du bootstrap admin v011-5.
///
/// Retourne le `user_count` post-bootstrap (utilisé par `main.rs` pour
/// initialiser `AppState::users_exist`).
///
/// **Détection `has_admin_env`** : `Some` ET non-vide pour les deux vars.
/// L'invariant `Config::from_env` (story v011-5 AC #0) garantit
/// `Some(s) ⟹ !s.is_empty()` ; le double-check `.is_empty()` est défensif.
///
/// **Lecture unique** des compteurs `company_count` et `user_count` au
/// début, partagée par toutes les branches (cleanup orphan stub race cas 2
/// inclus). La société provisoire n'est insérée (cas 1 et 2) que sur une base
/// **sans société** (Story 15-7b2, #542) : un démarrage n'en ajoute jamais une
/// seconde.
///
/// **Réparation, en tête, avant la lecture des compteurs** (Story 15-7b3,
/// AC 2 ; #528, #542) : [`repair_installation_at_startup`] — principaux
/// orphelins rattachés et clés d'API orphelines révoquées, sociétés
/// provisoires superflues supprimées ; l'entrée `installation.repaired` est
/// signée par le plus ancien administrateur actif **bien que personne ne l'ait
/// faite** (`details.trigger = "startup"`). Les compteurs reflètent ainsi
/// l'état réparé. **Invariant** : la réparation n'insère ni ne supprime aucune
/// ligne de `users`, et ne ramène jamais le nombre de sociétés à zéro (la plus
/// petite est conservée) ; la garde `company_count == 0` des cas 1 et 2 et la
/// relecture `ORDER BY id LIMIT 1` du cas 2 prennent donc les mêmes décisions
/// qu'avant elle. **Un échec ne refuse pas le démarrage** : l'installation
/// démarre dans l'état qu'elle avait.
pub async fn ensure_admin_user(pool: &MySqlPool, config: &Config) -> Result<i64, AppError> {
    repair_installation_at_startup(pool).await;

    let company_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies")
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::Internal(format!("bootstrap company count: {e}")))?;

    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::Internal(format!("bootstrap user count: {e}")))?;

    let has_admin_env = config
        .admin_username
        .as_deref()
        .is_some_and(|u| !u.is_empty())
        && config
            .admin_password
            .as_deref()
            .is_some_and(|p| !p.is_empty());

    match (user_count, has_admin_env) {
        // Cas 1 — aucun utilisateur + pas d'env : créer la société provisoire
        // **si aucune société n'existe** (Story 15-7b2, AC 13, #542 — sans
        // cette garde, chaque redémarrage avant `/setup` en ajoutait une, et
        // `seed_demo` comme la remise à zéro rendaient 500). Même garde que le
        // cas 2. L'admin sera créé via `POST /api/v1/setup/admin` (flow web).
        (0, false) => {
            if company_count == 0 {
                insert_stub_company(pool).await?;
            } else {
                tracing::info!(
                    company_count,
                    "bootstrap: société déjà présente, aucune société provisoire ajoutée"
                );
            }
            tracing::info!(
                "bootstrap: setup-required — créer l'admin via POST /api/v1/setup/admin"
            );
            // user_count post-bootstrap reste 0 (le setup-UI fera l'INSERT).
            Ok(0)
        }
        // Cas 2 — DB vide + env set : comportement v011-2 préservé.
        (0, true) => {
            // SAFETY (invariant from_env): admin_username/password Some non-empty.
            let admin_username = config
                .admin_username
                .as_ref()
                .expect("has_admin_env ⟹ admin_username Some non-vide")
                .clone();
            let admin_password = config
                .admin_password
                .as_ref()
                .expect("has_admin_env ⟹ admin_password Some non-vide")
                .clone();

            // Choix de la company target : si DB est COMPLÈTEMENT vide
            // (`company_count == 0`), créer une stub ; sinon (partial state :
            // company existe sans user, ex. wizard onboarding interrompu),
            // attacher l'admin à la company existante (préservation v011-2).
            let (company_id, created_stub_this_boot): (i64, bool) = if company_count == 0 {
                let stub_id = insert_stub_company(pool).await?;
                tracing::info!(
                    stub_company_id = stub_id,
                    "bootstrap: company stub créée (DB vide). Compléter l'onboarding via l'UI."
                );
                (stub_id, true)
            } else {
                let existing_id: i64 =
                    sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
                        .fetch_one(pool)
                        .await
                        .map_err(|e| {
                            AppError::Internal(format!("bootstrap get first company: {e}"))
                        })?;
                tracing::info!(
                    existing_company_id = existing_id,
                    "bootstrap: company préexistante, admin rattaché (partial state)"
                );
                (existing_id, false)
            };

            let hash = hash_password_async(admin_password).await?;

            // Story 25-1b (AC 6) — ce chemin crée le MÊME premier administrateur
            // que `POST /api/v1/setup/admin`, et n'écrivait aucune trace.
            // Sans lui, la réponse à « qui a créé le premier administrateur ? »
            // dépendrait SILENCIEUSEMENT du chemin d'installation — et ce chemin
            // n'étant pas une route, il échappait aussi aux issues #434 et #435.
            //
            // Acteur = la cible : il n'y a ni `CurrentUser`, ni jeton, ni identité
            // antérieure. Même patron que `setup.rs` et que le break-glass ci-dessous.
            let result = async {
                let mut tx = pool.begin().await.map_err(map_db_error)?;
                let created = users::create_in_tx(
                    &mut tx,
                    NewUser {
                        username: admin_username.clone(),
                        password_hash: hash,
                        role: Role::Admin,
                        active: true,
                        company_id,
                        // Bootstrap par env vars : pas d'email (Story 17-4a).
                        // L'admin pourra le renseigner via /users ou re-setup.
                        email: None,
                    },
                )
                .await?;
                audit_log::insert_in_tx(
                    &mut tx,
                    NewAuditLogEntry::user(
                        created.id,
                        "user.created",
                        "user",
                        created.id,
                        Some(serde_json::json!({
                            "username": created.username,
                            "role": created.role,
                            "company_id": created.company_id,
                            "first_admin": true,
                            "bootstrap": true,
                        })),
                    ),
                )
                .await?;
                tx.commit().await.map_err(map_db_error)?;
                Ok::<_, DbError>(created)
            }
            .await;

            match result {
                Ok(_) => {
                    tracing::info!(
                        username = %admin_username,
                        "bootstrap: utilisateur admin créé — CHANGEZ LE MOT DE PASSE"
                    );
                    Ok(1)
                }
                Err(DbError::UniqueConstraintViolation(_)) => {
                    // Race condition : autre instance a bootstrappé.
                    tracing::info!("bootstrap: admin créé en parallèle par un autre process");
                    // Cleanup orphan stub (cas 2 race v011-2 Pass 1) — uniquement
                    // si on a créé la stub CE boot. Si on a attaché à une
                    // company préexistante, ne PAS la supprimer.
                    if created_stub_this_boot {
                        if let Err(e) = sqlx::query("DELETE FROM companies WHERE id = ?")
                            .bind(company_id)
                            .execute(pool)
                            .await
                        {
                            tracing::warn!(
                                orphan_company_id = company_id,
                                error = %e,
                                "bootstrap: échec suppression company stub orpheline (non-fatal)"
                            );
                        } else {
                            tracing::info!(
                                orphan_company_id = company_id,
                                "bootstrap: company stub orpheline supprimée après race admin"
                            );
                        }
                    }
                    // user_count final inconnu (l'autre instance peut avoir
                    // créé 1+ users) → relit la DB.
                    refresh_user_count(pool).await
                }
                Err(other) => Err(AppError::Database(other)),
            }
        }
        // Cas 3 — users > 0 + pas d'env : régime nominal post-bootstrap.
        (n, false) => {
            tracing::info!(existing_users = n, "bootstrap: régime nominal (skip)");
            Ok(n)
        }
        // Cas 4/5/6 — users > 0 + env set : recovery / no-op / no-match.
        (n, true) => {
            // SAFETY (invariant from_env): admin_username/password Some non-empty.
            let admin_username = config
                .admin_username
                .as_ref()
                .expect("has_admin_env ⟹ admin_username Some non-vide")
                .as_str();
            let admin_password = config
                .admin_password
                .as_ref()
                .expect("has_admin_env ⟹ admin_password Some non-vide")
                .clone();

            let user_opt = users::find_by_username(pool, admin_username).await?;

            match user_opt {
                // Cas 6 — env set mais aucun user ne matche le username.
                None => {
                    tracing::warn!(
                        kesh_admin_username = %admin_username,
                        "bootstrap: no user matches KESH_ADMIN_USERNAME, recovery skipped"
                    );
                    Ok(n)
                }
                Some(u) => {
                    // Verify Argon2 — sépare cas 4 (hash identique) du cas 5
                    // (hash diff = recovery).
                    let hash_matches =
                        verify_password_async(admin_password.clone(), u.password_hash.clone())
                            .await?;

                    if hash_matches {
                        // Cas 4 — hash identique : no-op silencieux (préserve
                        // l'idempotence des reboots avec .env non purgé).
                        tracing::warn!(
                            username = %u.username,
                            "bootstrap: vars .env présentes mais hash inchangé — RETIRER LES VARS DE .ENV"
                        );
                        Ok(n)
                    } else {
                        // Cas 5 — RECOVERY BREAK-GLASS.
                        // Warning préventif AVANT toute mutation (Q1 Option B).
                        tracing::warn!(
                            username = %u.username,
                            "⚠️ Recovery break-glass déclenché pour user '{}' — son mot de passe \
                             est remplacé par celui de KESH_ADMIN_PASSWORD, même s'il a été changé \
                             dans Kesh. Retirez ensuite KESH_ADMIN_USERNAME et KESH_ADMIN_PASSWORD de \
                             .env, puis lancez « docker compose up -d kesh-api ».",
                            u.username
                        );

                        // Hash du nouveau password (hors transaction, calcul CPU).
                        let new_hash = hash_password_async(admin_password).await?;

                        // Une seule transaction (Story 113-6a, #958) : le mot de
                        // passe, l'entrée d'audit et la fermeture des sessions du
                        // compte. Si une étape échoue, la transaction est annulée
                        // et l'erreur remonte : rien n'a changé — l'ancien mot de
                        // passe vaut, aucune entrée, les sessions restent
                        // ouvertes — et `main.rs` arrête le démarrage. Le compte
                        // est écrit en premier, avant `refresh_tokens` (la règle
                        // commune, cf. `routes::auth::refresh`).
                        let mut tx = pool
                            .begin()
                            .await
                            .map_err(|e| AppError::Internal(format!("recovery tx begin: {e}")))?;

                        sqlx::query("UPDATE users SET password_hash = ? WHERE username = ?")
                            .bind(&new_hash)
                            .bind(&u.username)
                            .execute(&mut *tx)
                            .await
                            .map_err(|e| {
                                AppError::Internal(format!("recovery UPDATE password: {e}"))
                            })?;

                        audit_log::insert_in_tx(
                            &mut tx,
                            // Story 17-2a — bootstrap (pas de CurrentUser ni de PAT) → ::user.
                            NewAuditLogEntry::user(
                                u.id,
                                "admin_break_glass_reset",
                                "user",
                                u.id,
                                Some(serde_json::json!({
                                    "username": u.username,
                                    "trigger": "env_vars_present_hash_diff",
                                })),
                            ),
                        )
                        .await?;

                        // **Reason `"password_change"`** : la contrainte CHECK
                        // `chk_refresh_tokens_revoked_reason` (migration
                        // `20260406000001`) limite à 5 valeurs whitelist
                        // {logout, rotation, password_change, admin_disable,
                        // theft_detected}. Recovery break-glass = changement de
                        // password admin → mapping sémantique le plus proche.
                        // Le motif détaillé est dans `audit_log.action = "admin_break_glass_reset"`
                        // (VARCHAR libre). Évite une migration `ALTER CHECK`
                        // dédiée pour v0.1.2.
                        let revoked_count = refresh_tokens::revoke_all_for_user_in_tx(
                            &mut tx,
                            u.id,
                            "password_change",
                        )
                        .await
                        .map_err(|e| {
                            AppError::Internal(format!("recovery revoke sessions: {e}"))
                        })?;

                        tx.commit()
                            .await
                            .map_err(|e| AppError::Internal(format!("recovery tx commit: {e}")))?;

                        tracing::info!(
                            revoked_count,
                            "bootstrap: refresh tokens révoqués avec le recovery"
                        );

                        tracing::error!(
                            username = %u.username,
                            "🔓 Recovery effectué — RETIRER LES VARS DE .ENV"
                        );

                        Ok(n)
                    }
                }
            }
        }
    }
}

/// Réparation de l'installation au démarrage — Story 15-7b3 (AC 2 ; choix
/// C-15-7-38, C-15-7-47).
///
/// Une transaction : `repair_installation_in_tx(Startup)`, puis `commit`
/// **dans tous les cas** — sur `None` aussi, la transaction ayant pu supprimer
/// des sociétés provisoires d'une base sans utilisateur. Sur `Some`, le
/// rapport est journalisé ici (`info!`) ; le cas sans utilisateur l'est par la
/// fonction elle-même.
///
/// **Non bloquante** : une erreur est journalisée (`error!`), la transaction
/// annulée *best-effort* (l'erreur du `rollback` en `warn!`, jamais
/// substituée), et le démarrage se poursuit sur l'installation **inchangée**
/// — mode dégradé (écrans de la société en erreur, connexion et export de
/// sauvegarde disponibles) : une réparation qui échoue ne doit pas rendre
/// l'installation **moins** utilisable qu'avant. **Pas de rejeu** : le
/// démarrage précède l'ouverture du port, aucune transaction HTTP ne peut
/// interbloquer ; un 1205/1213 ne viendrait que d'un client SQL externe, et
/// un redémarrage le lève.
async fn repair_installation_at_startup(pool: &MySqlPool) {
    let attempt = async {
        let mut tx = pool.begin().await.map_err(map_db_error)?;
        match companies::repair_installation_in_tx(&mut tx, RepairTrigger::Startup).await {
            Ok(report) => {
                tx.commit().await.map_err(map_db_error)?;
                Ok(report)
            }
            Err(e) => {
                if let Err(rollback) = tx.rollback().await {
                    tracing::warn!(
                        error = %rollback,
                        "réparation de l'installation au démarrage : échec du rollback"
                    );
                }
                Err(e)
            }
        }
    }
    .await;
    match attempt {
        Ok(Some(report)) => tracing::info!(
            company_id = ?report.company_id,
            stub_companies_removed = ?report.stub_companies_removed,
            users_repointed = report.principals.user_ids.len(),
            api_keys_revoked = report.principals.api_keys_revoked.len(),
            api_keys_repointed = report.principals.api_keys_repointed,
            mcp_keys_revoked = report.principals.mcp_keys_revoked.len(),
            mcp_keys_repointed = report.principals.mcp_keys_repointed,
            "réparation de l'installation au démarrage : faite (entrée installation.repaired)"
        ),
        Ok(None) => {}
        Err(e) => tracing::error!(
            "réparation de l'installation au démarrage : {e} — démarrage poursuivi, \
             installation inchangée"
        ),
    }
}

/// INSERT d'une company stub (`is_stub = TRUE`). Helper partagé entre cas
/// 1 et cas 2. Renvoie l'ID de la company stub créée.
async fn insert_stub_company(pool: &MySqlPool) -> Result<i64, AppError> {
    kesh_db::repositories::companies::insert_stub(pool, Language::Fr)
        .await
        .map_err(|e| AppError::Internal(format!("bootstrap create stub company: {e}")))
}

/// Re-SELECT du user_count post-INSERT pour le cas 2 race.
async fn refresh_user_count(pool: &MySqlPool) -> Result<i64, AppError> {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::Internal(format!("bootstrap final user count: {e}")))
}

#[cfg(test)]
mod tests {
    use super::installations_atteintes;
    use super::*;
    use crate::auth::password::hash_password_async;
    use crate::config::test_helpers::make_test_config;

    /// Story v011-5 — Config avec env admin vars présentes (cas 2/4/5/6).
    fn test_config_with_env() -> Config {
        make_test_config("admin", "test-bootstrap-password")
    }

    /// Story v011-5 — Config SANS env admin vars (cas 1/3).
    fn test_config_no_env() -> Config {
        let mut c = make_test_config("admin", "test-bootstrap-password");
        c.admin_username = None;
        c.admin_password = None;
        c
    }

    /// Cas 1 (NEW v011-5) — DB vide + pas d'env : ne crée QUE la stub company,
    /// pas d'admin.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn bootstrap_db_empty_no_env_creates_stub_only(pool: MySqlPool) {
        let config = test_config_no_env();

        let count = ensure_admin_user(&pool, &config)
            .await
            .expect("bootstrap should succeed on empty DB without env");
        assert_eq!(count, 0, "no admin should be created");

        // 1 stub company, pas d'user.
        let company_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies")
            .fetch_one(&pool)
            .await
            .expect("count companies");
        assert_eq!(company_count, 1, "exactly one stub company must be created");

        let is_stub: bool = sqlx::query_scalar("SELECT is_stub FROM companies LIMIT 1")
            .fetch_one(&pool)
            .await
            .expect("select is_stub");
        assert!(is_stub, "company must be marked is_stub=TRUE");

        let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&pool)
            .await
            .expect("count users");
        assert_eq!(user_count, 0, "no admin must be created (setup-required)");
    }

    /// Cas 2 — DB vide + env set : stub + admin (v011-2 préservé).
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn bootstrap_db_empty_with_env_creates_stub_and_admin(pool: MySqlPool) {
        let config = test_config_with_env();

        let count = ensure_admin_user(&pool, &config)
            .await
            .expect("bootstrap should succeed on empty DB with env");
        assert_eq!(count, 1, "one admin must be created");

        // 1 company stub, 1 admin attaché.
        let companies: Vec<(i64, bool)> = sqlx::query_as("SELECT id, is_stub FROM companies")
            .fetch_all(&pool)
            .await
            .expect("select companies");
        assert_eq!(companies.len(), 1);
        assert!(companies[0].1);

        let users: Vec<(String, String, i64)> =
            sqlx::query_as("SELECT username, role, company_id FROM users")
                .fetch_all(&pool)
                .await
                .expect("select users");
        assert_eq!(users.len(), 1);
        assert_eq!(users[0].0, "admin");
        assert_eq!(users[0].1, "Admin");
        assert_eq!(users[0].2, companies[0].0);
    }

    /// Cas 2 bis — bootstrap idempotent on empty DB avec env.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn bootstrap_idempotent_on_empty_db(pool: MySqlPool) {
        let config = test_config_with_env();

        ensure_admin_user(&pool, &config)
            .await
            .expect("first bootstrap");
        ensure_admin_user(&pool, &config)
            .await
            .expect("second bootstrap");

        let company_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies")
            .fetch_one(&pool)
            .await
            .expect("count");
        assert_eq!(company_count, 1, "no duplicate stub");

        let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&pool)
            .await
            .expect("count");
        assert_eq!(user_count, 1, "no duplicate admin");
    }

    /// Story 15-7b2, test 14 (AC 13, #542) — démarrages répétés sans
    /// utilisateur ni variable d'administrateur : **une** société provisoire,
    /// jamais une par démarrage. Chaque appel rend `Ok(0)`.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn bootstrap_no_env_restarts_add_no_second_stub(pool: MySqlPool) {
        let config = test_config_no_env();
        let count = |pool: MySqlPool, table: &'static str| async move {
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
                "SELECT COUNT(*) FROM {table}"
            )))
            .fetch_one(&pool)
            .await
            .expect("count")
        };
        for start in 1..=2 {
            assert_eq!(ensure_admin_user(&pool, &config).await.unwrap(), 0);
            assert_eq!(
                count(pool.clone(), "companies").await,
                1,
                "démarrage {start}"
            );
            assert_eq!(count(pool.clone(), "users").await, 0, "démarrage {start}");
        }
        assert_eq!(ensure_admin_user(&pool, &config).await.unwrap(), 0);
        assert_eq!(
            count(pool.clone(), "companies").await,
            1,
            "troisième démarrage"
        );
    }

    /// Cas 2 ter — partial state : une company existe déjà mais aucun user.
    /// Le bootstrap crée l'admin sur la company existante.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn bootstrap_creates_admin_on_existing_company(pool: MySqlPool) {
        sqlx::query(
            "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
             VALUES (?, ?, ?, ?, ?)"
        )
        .bind("Test Company")
        .bind("123 Test St")
        .bind("Independant")
        .bind("FR")
        .bind("FR")
        .execute(&pool)
        .await
        .expect("company insert");

        let config = test_config_with_env();

        let count = ensure_admin_user(&pool, &config)
            .await
            .expect("bootstrap should succeed");
        assert_eq!(count, 1);

        let users: Vec<(String, String, bool)> =
            sqlx::query_as("SELECT username, role, active FROM users")
                .fetch_all(&pool)
                .await
                .expect("select");

        assert_eq!(users.len(), 1);
        assert_eq!(users[0].0, "admin");
        assert_eq!(users[0].1, "Admin");
        assert!(users[0].2);

        // Pas de nouveau stub : la company préexistante reste unique.
        let companies_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies")
            .fetch_one(&pool)
            .await
            .expect("count companies");
        assert_eq!(companies_count, 1);
    }

    /// Cas 3 — users > 0 + pas d'env : no-op.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn bootstrap_users_exist_no_env_noop(pool: MySqlPool) {
        // Seed : 1 company + 1 user pré-existant.
        sqlx::query(
            "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
             VALUES (?, ?, ?, ?, ?)"
        )
        .bind("Test Company")
        .bind("123 Test St")
        .bind("Independant")
        .bind("FR")
        .bind("FR")
        .execute(&pool)
        .await
        .expect("company insert");

        let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies LIMIT 1")
            .fetch_one(&pool)
            .await
            .expect("get company_id");

        sqlx::query(
            "INSERT INTO users (username, password_hash, role, active, company_id) VALUES (?, ?, ?, ?, ?)"
        )
        .bind("alice")
        .bind("$argon2id$v=19$m=19456,t=2,p=1$dGVzdHNhbHQ$dGVzdGhhc2h0ZXN0aGFzaHRlc3RoYXNo")
        .bind("Comptable")
        .bind(true)
        .bind(company_id)
        .execute(&pool)
        .await
        .expect("pre-insert user");

        let config = test_config_no_env();
        let count = ensure_admin_user(&pool, &config).await.expect("bootstrap");
        assert_eq!(count, 1);

        let usernames: Vec<String> = sqlx::query_scalar("SELECT username FROM users")
            .fetch_all(&pool)
            .await
            .expect("select");
        assert_eq!(usernames, vec!["alice".to_string()]);
    }

    /// Cas 4 (NEW v011-5) — recovery hash identique : no-op silencieux.
    /// Le user existe, env set, hash matche → pas de modification DB.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn bootstrap_recovery_same_hash_noop(pool: MySqlPool) {
        // Seed : 1 company + 1 admin avec un hash CONNU.
        sqlx::query(
            "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
             VALUES (?, ?, ?, ?, ?)"
        )
        .bind("Test Company")
        .bind("Addr")
        .bind("Independant")
        .bind("FR")
        .bind("FR")
        .execute(&pool)
        .await
        .expect("company insert");

        let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies LIMIT 1")
            .fetch_one(&pool)
            .await
            .expect("company_id");

        // Hash le password "test-bootstrap-password" pour qu'il matche l'env.
        let hash_initial = hash_password_async("test-bootstrap-password".to_string())
            .await
            .expect("hash");

        sqlx::query(
            "INSERT INTO users (username, password_hash, role, active, company_id) VALUES (?, ?, ?, ?, ?)"
        )
        .bind("admin")
        .bind(&hash_initial)
        .bind("Admin")
        .bind(true)
        .bind(company_id)
        .execute(&pool)
        .await
        .expect("pre-insert admin");

        let config = test_config_with_env();
        let count = ensure_admin_user(&pool, &config)
            .await
            .expect("bootstrap recovery same-hash");
        assert_eq!(count, 1);

        // Hash inchangé.
        let hash_after: String =
            sqlx::query_scalar("SELECT password_hash FROM users WHERE username = ?")
                .bind("admin")
                .fetch_one(&pool)
                .await
                .expect("select hash");
        assert_eq!(
            hash_after, hash_initial,
            "hash must remain unchanged (no-op)"
        );

        // Pas d'audit log.
        let audit_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_log WHERE action = 'admin_break_glass_reset'",
        )
        .fetch_one(&pool)
        .await
        .expect("audit count");
        assert_eq!(audit_count, 0, "no audit log entry (no-op)");
    }

    /// Cas 5 (NEW v011-5) — recovery hash diff : UPDATE password + audit_log + revoke tokens.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn bootstrap_recovery_diff_hash_resets(pool: MySqlPool) {
        // Seed : 1 company + 1 admin avec un hash D'UN AUTRE password.
        sqlx::query(
            "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
             VALUES (?, ?, ?, ?, ?)"
        )
        .bind("Test Company")
        .bind("Addr")
        .bind("Independant")
        .bind("FR")
        .bind("FR")
        .execute(&pool)
        .await
        .expect("company insert");

        let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies LIMIT 1")
            .fetch_one(&pool)
            .await
            .expect("company_id");

        let hash_old = hash_password_async("OLD-password-different".to_string())
            .await
            .expect("hash");

        sqlx::query(
            "INSERT INTO users (username, password_hash, role, active, company_id) VALUES (?, ?, ?, ?, ?)"
        )
        .bind("admin")
        .bind(&hash_old)
        .bind("Admin")
        .bind(true)
        .bind(company_id)
        .execute(&pool)
        .await
        .expect("pre-insert admin");

        let admin_id: i64 = sqlx::query_scalar("SELECT id FROM users WHERE username = ?")
            .bind("admin")
            .fetch_one(&pool)
            .await
            .expect("admin_id");

        // Seed : 2 refresh tokens actifs pour l'admin (vérifier revocation).
        // UUIDs requis (DB constraint `chk_refresh_tokens_token_format`).
        let token1 = uuid::Uuid::new_v4().to_string();
        let token2 = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES (?, ?, ?), (?, ?, ?)",
        )
        .bind(admin_id)
        .bind(&token1)
        .bind(chrono::Utc::now().naive_utc() + chrono::Duration::days(1))
        .bind(admin_id)
        .bind(&token2)
        .bind(chrono::Utc::now().naive_utc() + chrono::Duration::days(1))
        .execute(&pool)
        .await
        .expect("seed refresh_tokens");

        let config = test_config_with_env();
        let count = ensure_admin_user(&pool, &config)
            .await
            .expect("bootstrap recovery diff-hash");
        assert_eq!(count, 1);

        // Hash changé (différent du seed `hash_old`).
        let hash_new: String =
            sqlx::query_scalar("SELECT password_hash FROM users WHERE username = ?")
                .bind("admin")
                .fetch_one(&pool)
                .await
                .expect("select hash");
        assert_ne!(hash_new, hash_old, "hash must be reset by recovery");

        // Le nouveau password matche le hash.
        let verifies = verify_password_async("test-bootstrap-password".to_string(), hash_new)
            .await
            .expect("verify");
        assert!(verifies, "new hash must verify against env password");

        // Audit log entry présente avec les champs attendus.
        let audit: Vec<(i64, String, String, i64)> = sqlx::query_as(
            "SELECT user_id, action, entity_type, entity_id FROM audit_log WHERE action = 'admin_break_glass_reset'",
        )
        .fetch_all(&pool)
        .await
        .expect("audit query");
        assert_eq!(audit.len(), 1, "exactly one recovery audit entry");
        assert_eq!(audit[0].0, admin_id);
        assert_eq!(audit[0].1, "admin_break_glass_reset");
        assert_eq!(audit[0].2, "user");
        assert_eq!(audit[0].3, admin_id);

        // Refresh tokens révoqués. Debug : inspecter le state complet d'abord.
        let all_tokens: Vec<(i64, String, Option<chrono::NaiveDateTime>, Option<String>)> =
            sqlx::query_as("SELECT user_id, token, revoked_at, revoked_reason FROM refresh_tokens")
                .fetch_all(&pool)
                .await
                .expect("all tokens");
        // `revoked_reason = 'password_change'` (cf. cas 5 bootstrap — contrainte
        // CHECK limite à un whitelist, le motif détaillé est dans audit_log.action).
        let revoked_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND revoked_at IS NOT NULL AND revoked_reason = 'password_change'",
        )
        .bind(admin_id)
        .fetch_one(&pool)
        .await
        .expect("revoked count");
        assert_eq!(
            revoked_count, 2,
            "both refresh tokens must be revoked, full state: {:?}",
            all_tokens
        );
        // Story 113-6a (#958) : le compte n'a plus aucune session non révoquée.
        let restantes: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND revoked_at IS NULL",
        )
        .bind(admin_id)
        .fetch_one(&pool)
        .await
        .expect("remaining count");
        assert_eq!(restantes, 0, "no live session must remain");
    }

    /// Cas 6 (NEW v011-5) — env set, no match username : no-op + warn.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn bootstrap_recovery_no_match_username_warns(pool: MySqlPool) {
        sqlx::query(
            "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
             VALUES (?, ?, ?, ?, ?)"
        )
        .bind("Test Company")
        .bind("Addr")
        .bind("Independant")
        .bind("FR")
        .bind("FR")
        .execute(&pool)
        .await
        .expect("company insert");

        let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies LIMIT 1")
            .fetch_one(&pool)
            .await
            .expect("company_id");

        // Seed un user avec un username différent de l'env (`admin` dans config).
        let hash = hash_password_async("alice-password".to_string())
            .await
            .expect("hash");

        sqlx::query(
            "INSERT INTO users (username, password_hash, role, active, company_id) VALUES (?, ?, ?, ?, ?)"
        )
        .bind("alice")
        .bind(&hash)
        .bind("Admin")
        .bind(true)
        .bind(company_id)
        .execute(&pool)
        .await
        .expect("pre-insert alice");

        let alice_hash_before: String =
            sqlx::query_scalar("SELECT password_hash FROM users WHERE username = ?")
                .bind("alice")
                .fetch_one(&pool)
                .await
                .expect("select alice hash");

        let config = test_config_with_env(); // KESH_ADMIN_USERNAME=admin
        let count = ensure_admin_user(&pool, &config)
            .await
            .expect("bootstrap no-match");
        assert_eq!(count, 1);

        // alice inchangée.
        let alice_hash_after: String =
            sqlx::query_scalar("SELECT password_hash FROM users WHERE username = ?")
                .bind("alice")
                .fetch_one(&pool)
                .await
                .expect("select alice hash");
        assert_eq!(alice_hash_after, alice_hash_before);

        // Pas de nouvel user `admin` créé.
        let admin_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE username = 'admin'")
                .fetch_one(&pool)
                .await
                .expect("admin count");
        assert_eq!(admin_count, 0);

        // Pas d'audit log.
        let audit_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_log WHERE action = 'admin_break_glass_reset'",
        )
        .fetch_one(&pool)
        .await
        .expect("audit count");
        assert_eq!(audit_count, 0);
    }

    /// Atomicité recovery cas 5 : si audit_log::insert_in_tx échoue
    /// (FK violation simulée via user_id inexistant), le password n'est PAS
    /// modifié (transaction rollback).
    ///
    /// **Note** : ne peut pas vraiment force-fail `insert_in_tx` ici sans
    /// mocking. Test approximé en vérifiant que la combinaison
    /// `UPDATE + audit + commit` est cohérente. Le test cas 5
    /// (`bootstrap_recovery_diff_hash_resets`) prouve déjà que les 3 effets
    /// (UPDATE password, INSERT audit, revoke tokens) sont effectifs ensemble.
    ///
    /// Pour un test rollback réel : il faudrait soit injecter un trait mockable,
    /// soit casser le schéma audit_log temporairement (TRUNCATE puis ré-INSERT
    /// admin avec un id désaligné). Hors scope v011-5 — limitation documentée.
    ///
    /// Depuis la Story 113-6a (#958), l'annulation réelle est testée sur la
    /// fermeture des sessions :
    /// `reinitialisation_d_urgence_inchangee_si_la_fermeture_echoue`
    /// (`tests/auth_audit_e2e.rs`).
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn bootstrap_recovery_atomicity_smoke(pool: MySqlPool) {
        sqlx::query(
            "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
             VALUES (?, ?, ?, ?, ?)"
        )
        .bind("Test Company")
        .bind("Addr")
        .bind("Independant")
        .bind("FR")
        .bind("FR")
        .execute(&pool)
        .await
        .expect("company insert");

        let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies LIMIT 1")
            .fetch_one(&pool)
            .await
            .expect("company_id");

        let hash_old = hash_password_async("different-password".to_string())
            .await
            .expect("hash");

        sqlx::query(
            "INSERT INTO users (username, password_hash, role, active, company_id) VALUES (?, ?, ?, ?, ?)"
        )
        .bind("admin")
        .bind(&hash_old)
        .bind("Admin")
        .bind(true)
        .bind(company_id)
        .execute(&pool)
        .await
        .expect("pre-insert admin");

        let config = test_config_with_env();
        ensure_admin_user(&pool, &config).await.expect("bootstrap");

        // Vérification : UPDATE et audit_log atomiques (les 2 ou aucun).
        let hash_after: String =
            sqlx::query_scalar("SELECT password_hash FROM users WHERE username = ?")
                .bind("admin")
                .fetch_one(&pool)
                .await
                .expect("select hash");
        let audit_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_log WHERE action = 'admin_break_glass_reset'",
        )
        .fetch_one(&pool)
        .await
        .expect("audit");

        // Atomicité : si UPDATE a passé, audit existe ; sinon ni l'un ni l'autre.
        let updated = hash_after != hash_old;
        let has_audit = audit_count == 1;
        assert_eq!(
            updated, has_audit,
            "atomicity broken: UPDATE applied without audit OR audit without UPDATE"
        );
    }

    // --- Story 15-7b3 — réparation des installations atteintes (#528, #542) ---

    /// Un id qu'aucune société ne porte : la société effacée par une remise à
    /// zéro v0.12.x.
    const DEAD: i64 = 999_999;

    async fn insert_company(pool: &MySqlPool, is_stub: bool) -> i64 {
        sqlx::query(
            "INSERT INTO companies (name, address, org_type, accounting_language, \
             instance_language, is_stub) VALUES ('Société', 'Rue', 'Independant', 'FR', 'FR', ?)",
        )
        .bind(is_stub)
        .execute(pool)
        .await
        .expect("insert company")
        .last_insert_id() as i64
    }

    async fn insert_user(
        pool: &MySqlPool,
        name: &str,
        role: &str,
        active: bool,
        company: i64,
    ) -> i64 {
        sqlx::query(
            "INSERT INTO users (username, password_hash, role, active, company_id) \
             VALUES (?, 'argon2id-hash-placeholder-long-enough', ?, ?, ?)",
        )
        .bind(name)
        .bind(role)
        .bind(active)
        .bind(company)
        .execute(pool)
        .await
        .expect("insert user")
        .last_insert_id() as i64
    }

    /// Une clé d'API créée comme la route la crée (`generate_pat` +
    /// `create_in_tx`) ; rend `(id, empreinte)`.
    async fn create_key(pool: &MySqlPool, company: i64, creator: i64, name: &str) -> (i64, String) {
        let (_token, key_hash) = crate::auth::api_key::generate_pat();
        let mut tx = pool.begin().await.unwrap();
        let key = kesh_db::repositories::api_keys::create_in_tx(
            &mut tx,
            kesh_db::entities::NewApiKey {
                company_id: company,
                created_by_user_id: creator,
                name: name.into(),
                key_hash: key_hash.clone(),
                scope: kesh_db::entities::ApiKeyScope::ReadWrite,
                expires_at: None,
            },
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
        (key.id, key_hash)
    }

    async fn revoke_key(pool: &MySqlPool, company: i64, id: i64) {
        let mut tx = pool.begin().await.unwrap();
        kesh_db::repositories::api_keys::revoke_in_tx(&mut tx, company, id, 1)
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }

    /// `(company_id, revoked_at IS NOT NULL, version)` d'une clé.
    async fn key_row(pool: &MySqlPool, id: i64) -> (i64, bool, i32) {
        sqlx::query_as(
            "SELECT company_id, revoked_at IS NOT NULL, version FROM api_keys WHERE id = ?",
        )
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
    }

    async fn user_companies(pool: &MySqlPool) -> Vec<i64> {
        sqlx::query_scalar("SELECT company_id FROM users ORDER BY id")
            .fetch_all(pool)
            .await
            .unwrap()
    }

    async fn company_ids(pool: &MySqlPool) -> Vec<i64> {
        sqlx::query_scalar("SELECT id FROM companies ORDER BY id")
            .fetch_all(pool)
            .await
            .unwrap()
    }

    /// Les entrées `installation.repaired` : `(user_id, company_id, details)`.
    async fn repaired_entries(pool: &MySqlPool) -> Vec<(i64, Option<i64>, serde_json::Value)> {
        sqlx::query_as(
            "SELECT user_id, company_id, details_json FROM audit_log \
             WHERE action = 'installation.repaired' ORDER BY id",
        )
        .fetch_all(pool)
        .await
        .unwrap()
    }

    /// La clé telle que l'entrée la décrit.
    async fn revoked_key_json(pool: &MySqlPool, id: i64) -> serde_json::Value {
        let (name, created_by_user_id, created_at, last_used_at): (
            String,
            i64,
            chrono::NaiveDateTime,
            Option<chrono::NaiveDateTime>,
        ) = sqlx::query_as(
            "SELECT name, created_by_user_id, created_at, last_used_at FROM api_keys WHERE id = ?",
        )
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();
        serde_json::to_value(kesh_db::repositories::companies::RevokedApiKey {
            id,
            name,
            created_by_user_id,
            created_at,
            last_used_at,
        })
        .unwrap()
    }

    /// Montage du test 1 : une société ; U (Comptable), A0 (administrateur
    /// **inactif**), A1 (administrateur actif) — dans cet ordre, si bien que
    /// A1 n'est ni le plus petit utilisateur ni le plus petit administrateur ;
    /// deux clés créées par A1, dont une déjà révoquée ; puis l'état orphelin.
    struct Montage1 {
        company: i64,
        users: [i64; 3],
        a1: i64,
        active_key: (i64, String),
        revoked_key: i64,
    }

    async fn montage_1(pool: &MySqlPool, with_active_admin: bool) -> Montage1 {
        let company = insert_company(pool, false).await;
        let u = insert_user(pool, "u", "Comptable", true, company).await;
        let a0 = insert_user(pool, "a0", "Admin", false, company).await;
        let a1 = insert_user(pool, "a1", "Admin", with_active_admin, company).await;
        let active_key = create_key(pool, company, a1, "intégration").await;
        let (revoked_key, _) = create_key(pool, company, a1, "ancienne").await;
        revoke_key(pool, company, revoked_key).await;
        installations_atteintes::rendre_principaux_orphelins(pool, DEAD).await;
        Montage1 {
            company,
            users: [u, a0, a1],
            a1,
            active_key,
            revoked_key,
        }
    }

    /// Test 1 (15-7b3, AC 1, 2, 4) — au démarrage, une installation atteinte par
    /// #528 est réparée : utilisateurs rattachés, clé active **révoquée puis**
    /// repointée, clé déjà révoquée repointée sans changer ; une entrée signée
    /// par l'administrateur **actif** de plus petit id ; un second démarrage
    /// n'écrit rien.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn startup_repairs_orphan_principals(pool: MySqlPool) {
        let m = montage_1(&pool, true).await;
        let revoked_before = key_row(&pool, m.revoked_key).await;
        assert_eq!(revoked_before, (DEAD, true, 2), "montage");
        assert_eq!(
            key_row(&pool, m.active_key.0).await,
            (DEAD, false, 1),
            "montage"
        );

        assert_eq!(
            ensure_admin_user(&pool, &test_config_no_env())
                .await
                .unwrap(),
            3
        );

        assert_eq!(user_companies(&pool).await, vec![m.company; 3]);
        assert_eq!(key_row(&pool, m.active_key.0).await, (m.company, true, 2));
        assert!(
            kesh_db::repositories::api_keys::find_active_auth_by_key_hash(&pool, &m.active_key.1)
                .await
                .unwrap()
                .is_none(),
            "la clé révoquée n'authentifie plus"
        );
        assert_eq!(key_row(&pool, m.revoked_key).await, (m.company, true, 2));
        let listed: Vec<i64> =
            kesh_db::repositories::api_keys::list_by_company(&pool, m.company, true)
                .await
                .unwrap()
                .iter()
                .map(|k| k.id)
                .collect();
        assert_eq!(listed.len(), 2);
        assert!(listed.contains(&m.active_key.0) && listed.contains(&m.revoked_key));

        let entries = repaired_entries(&pool).await;
        assert_eq!(entries.len(), 1, "{entries:?}");
        let (actor, company_id, details) = &entries[0];
        assert_eq!(
            *actor, m.a1,
            "acteur : l'administrateur actif de plus petit id"
        );
        assert_eq!(*company_id, Some(m.company));
        assert_eq!(
            *details,
            serde_json::json!({
                "company_id": m.company,
                "stub_companies_removed": [],
                "users_repointed": 3,
                "user_ids": m.users,
                "api_keys_revoked": [revoked_key_json(&pool, m.active_key.0).await],
                "api_keys_repointed": 2,
                "mcp_keys_revoked": [],
                "mcp_keys_repointed": 0,
                "trigger": "startup",
            })
        );

        assert_eq!(
            ensure_admin_user(&pool, &test_config_no_env())
                .await
                .unwrap(),
            3
        );
        assert_eq!(
            repaired_entries(&pool).await.len(),
            1,
            "second démarrage : rien d'écrit"
        );
    }

    /// Test 1, variante saine — principaux rattachés : aucune entrée.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn startup_on_a_sane_installation_writes_nothing(pool: MySqlPool) {
        let company = insert_company(&pool, false).await;
        let a = insert_user(&pool, "a", "Admin", true, company).await;
        create_key(&pool, company, a, "saine").await;
        assert_eq!(
            ensure_admin_user(&pool, &test_config_no_env())
                .await
                .unwrap(),
            1
        );
        assert!(repaired_entries(&pool).await.is_empty());
    }

    /// Test 1, variante sans administrateur actif — U et A0 seulement : l'entrée
    /// est signée par l'utilisateur de plus petit id, U.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn startup_without_active_admin_signs_with_the_smallest_user(pool: MySqlPool) {
        let m = montage_1(&pool, false).await;
        assert_eq!(
            ensure_admin_user(&pool, &test_config_no_env())
                .await
                .unwrap(),
            3
        );
        let entries = repaired_entries(&pool).await;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].0, m.users[0], "acteur : U");
    }

    /// Test 1, variante deux sociétés non provisoires — la seconde n'est pas
    /// supprimée ; aucun rattachement (aucune société ne serait sûre), clé
    /// active révoquée sur son id mort ; une entrée `company_id: null`.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn startup_with_two_companies_revokes_without_reattaching(pool: MySqlPool) {
        let m = montage_1(&pool, true).await;
        let second = insert_company(&pool, false).await;
        assert_eq!(
            ensure_admin_user(&pool, &test_config_no_env())
                .await
                .unwrap(),
            3
        );
        assert_eq!(company_ids(&pool).await, vec![m.company, second]);
        assert_eq!(user_companies(&pool).await, vec![DEAD; 3]);
        assert_eq!(key_row(&pool, m.active_key.0).await, (DEAD, true, 2));
        let entries = repaired_entries(&pool).await;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].2["company_id"], serde_json::Value::Null);
        assert_eq!(entries[0].2["users_repointed"], 0);
        assert_eq!(entries[0].2["api_keys_repointed"], 0);
        assert_eq!(entries[0].2["mcp_keys_repointed"], 0);
        assert_eq!(entries[0].2["mcp_keys_revoked"], serde_json::json!([]));
        assert_eq!(
            entries[0].2["stub_companies_removed"],
            serde_json::json!([])
        );
    }

    /// Test 1, variante aucune société — clé active révoquée, non repointée,
    /// utilisateurs inchangés ; une entrée `company_id: null`.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn startup_without_any_company_only_revokes(pool: MySqlPool) {
        let m = montage_1(&pool, true).await;
        sqlx::query("DELETE FROM companies")
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(
            ensure_admin_user(&pool, &test_config_no_env())
                .await
                .unwrap(),
            3
        );
        assert!(company_ids(&pool).await.is_empty());
        assert_eq!(user_companies(&pool).await, vec![DEAD; 3]);
        assert_eq!(key_row(&pool, m.active_key.0).await, (DEAD, true, 2));
        let entries = repaired_entries(&pool).await;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].2["company_id"], serde_json::Value::Null);
        assert_eq!(entries[0].2["users_repointed"], 0);
        assert_eq!(entries[0].2["api_keys_repointed"], 0);
        assert_eq!(entries[0].2["mcp_keys_repointed"], 0);
        assert_eq!(entries[0].2["mcp_keys_revoked"], serde_json::json!([]));
    }

    /// Porte l'onboarding à l'étape 2 (langue et mode choisis), l'état que
    /// `seed_demo` exige.
    async fn onboarding_at_step_2(pool: &MySqlPool) {
        kesh_db::repositories::onboarding::init_state(pool)
            .await
            .unwrap();
        sqlx::query("UPDATE onboarding_state SET step_completed = 2, ui_mode = 'guided'")
            .execute(pool)
            .await
            .unwrap();
    }

    /// Test 4 (i) (15-7b3, AC 1, 2 ; #542) — deux sociétés provisoires de plus
    /// (redémarrages v0.12.x simulés) : au démarrage suivant, seule reste celle
    /// de l'administrateur ; une entrée les nomme ; `seed_demo` passe ensuite.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn startup_removes_superfluous_stubs_and_demo_seeds(pool: MySqlPool) {
        let config = test_config_with_env();
        assert_eq!(ensure_admin_user(&pool, &config).await.unwrap(), 1);
        let admin_company = company_ids(&pool).await[0];
        let mut extra = Vec::new();
        for _ in 0..2 {
            extra.push(
                kesh_db::repositories::companies::insert_stub(&pool, Language::Fr)
                    .await
                    .unwrap(),
            );
        }

        assert_eq!(ensure_admin_user(&pool, &config).await.unwrap(), 1);

        assert_eq!(company_ids(&pool).await, vec![admin_company]);
        let entries = repaired_entries(&pool).await;
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0].2["stub_companies_removed"],
            serde_json::json!(extra)
        );
        assert_eq!(entries[0].2["users_repointed"], 0);
        assert_eq!(entries[0].2["company_id"], admin_company);

        onboarding_at_step_2(&pool).await;
        let admin: i64 = sqlx::query_scalar("SELECT id FROM users")
            .fetch_one(&pool)
            .await
            .unwrap();
        // Story 35-5b (D3, D9) : une date fixe — le test ne lit aucune horloge.
        let jour = chrono::NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
        kesh_seed::seed_demo(&pool, &config.locale, (admin, None), jour)
            .await
            .expect("seed_demo ne rend plus 500 sur plusieurs sociétés provisoires");
    }

    /// Test 4 (ii) — une société provisoire désignée par une clé d'API n'est
    /// **pas** supprimée (comportement ; `api_keys` est en `RESTRICT`, la garde
    /// et le point de sauvegarde s'y recouvrent).
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn startup_keeps_a_stub_referenced_by_an_api_key(pool: MySqlPool) {
        let config = test_config_with_env();
        ensure_admin_user(&pool, &config).await.unwrap();
        let admin_company = company_ids(&pool).await[0];
        let admin: i64 = sqlx::query_scalar("SELECT id FROM users")
            .fetch_one(&pool)
            .await
            .unwrap();
        let referenced = kesh_db::repositories::companies::insert_stub(&pool, Language::Fr)
            .await
            .unwrap();
        create_key(&pool, referenced, admin, "sur le stub").await;
        let free = kesh_db::repositories::companies::insert_stub(&pool, Language::Fr)
            .await
            .unwrap();

        ensure_admin_user(&pool, &config).await.unwrap();

        assert_eq!(company_ids(&pool).await, vec![admin_company, referenced]);
        let entries = repaired_entries(&pool).await;
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0].2["stub_companies_removed"],
            serde_json::json!([free])
        );
    }

    /// Test 4 (iii) — sans utilisateur, trois sociétés provisoires : deux
    /// supprimées, la plus petite conservée, **aucune** entrée d'audit.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn startup_without_users_removes_stubs_silently(pool: MySqlPool) {
        let mut stubs = Vec::new();
        for _ in 0..3 {
            stubs.push(
                kesh_db::repositories::companies::insert_stub(&pool, Language::Fr)
                    .await
                    .unwrap(),
            );
        }
        assert_eq!(
            ensure_admin_user(&pool, &test_config_no_env())
                .await
                .unwrap(),
            0
        );
        assert_eq!(company_ids(&pool).await, vec![stubs[0]]);
        let audit: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(audit, 0);
    }

    /// Test 4 (iv) — montage défensif (#542 cumulé avec #528) : trois sociétés
    /// provisoires sans principal, utilisateur orphelin ⇒ `MIN(id)` conservée,
    /// deux supprimées, l'utilisateur rattaché.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn startup_repairs_stubs_and_orphans_together(pool: MySqlPool) {
        let mut stubs = Vec::new();
        for _ in 0..3 {
            stubs.push(
                kesh_db::repositories::companies::insert_stub(&pool, Language::Fr)
                    .await
                    .unwrap(),
            );
        }
        insert_user(&pool, "seul", "Admin", true, stubs[0]).await;
        installations_atteintes::rendre_principaux_orphelins(&pool, DEAD).await;

        assert_eq!(
            ensure_admin_user(&pool, &test_config_no_env())
                .await
                .unwrap(),
            1
        );

        assert_eq!(company_ids(&pool).await, vec![stubs[0]]);
        assert_eq!(user_companies(&pool).await, vec![stubs[0]]);
        let entries = repaired_entries(&pool).await;
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0].2["stub_companies_removed"],
            serde_json::json!([stubs[1], stubs[2]])
        );
        assert_eq!(entries[0].2["users_repointed"], 1);
    }

    /// Test 5 (15-7b3, AC 2) — un échec de la réparation **n'empêche pas** le
    /// démarrage : `Ok(3)`, installation inchangée ; le déclencheur retiré, le
    /// démarrage suivant répare.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn startup_repair_failure_does_not_block_startup(pool: MySqlPool) {
        let m = montage_1(&pool, true).await;
        installations_atteintes::poser_declencheur_en_echec(
            &pool,
            "t_15_7b3_audit",
            "BEFORE INSERT ON audit_log",
            None,
        )
        .await;

        assert_eq!(
            ensure_admin_user(&pool, &test_config_no_env())
                .await
                .unwrap(),
            3
        );

        assert_eq!(
            user_companies(&pool).await,
            vec![DEAD; 3],
            "installation inchangée"
        );
        assert_eq!(key_row(&pool, m.active_key.0).await, (DEAD, false, 1));
        assert!(repaired_entries(&pool).await.is_empty());

        sqlx::raw_sql("DROP TRIGGER t_15_7b3_audit")
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(
            ensure_admin_user(&pool, &test_config_no_env())
                .await
                .unwrap(),
            3
        );
        assert_eq!(user_companies(&pool).await, vec![m.company; 3]);
        assert_eq!(key_row(&pool, m.active_key.0).await, (m.company, true, 2));
        assert_eq!(repaired_entries(&pool).await.len(), 1);
    }
}
