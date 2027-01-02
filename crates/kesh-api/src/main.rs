//! Point d'entrée du serveur kesh-api.
//!
//! Ordre de démarrage :
//! 1. Logging (tracing)
//! 2. Config (échec fatal si `KESH_JWT_SECRET` absent ou trop court, ou si
//!    l'import et les documents partagent leur dossier)
//! 3. Pool MariaDB **obligatoire** — revirement story 1.5 vs 1.2 :
//!    sans DB, l'auth ne peut pas fonctionner, le serveur refuse de
//!    démarrer. Le healthcheck `/health` conserve son comportement
//!    dégradé (503) pour les pertes de DB **après** démarrage.
//!    Downgrade protection (story 10-2) — `check_downgrade_protection`
//!    lit `_kesh_version.kesh_version_min_required` et refuse le boot si
//!    le binaire courant est plus ancien que ce min_required (évite une
//!    corruption silencieuse sur downgrade par erreur).
//!    3c. Sauvegarde avant mise à jour (story v0174-mise-a-jour, #847) —
//!    `pre_upgrade_backup::sauvegarder_avant_migration` : s'il reste des
//!    migrations à appliquer, une sauvegarde complète (base et pièces) dans
//!    `<KESH_ADMIN_BACKUP_DIR>/pre-upgrade/` ; son échec refuse le démarrage
//!    **avant** toute migration (échappatoire
//!    `KESH_SKIP_PRE_UPGRADE_BACKUP=<version exacte>`).
//! 4. Migrations (`MIGRATOR.run()`) — avance partielle de la story 8.2,
//!    strictement limitée à `run()`.
//!    Record boot version (story 10-2) — `record_boot_version` met à
//!    jour `_kesh_version.kesh_version_last_applied` + `last_boot_at`
//!    pour audit. Non-fatal si échec.
//! 5. Bootstrap (`ensure_admin_user`) : à **chaque** démarrage, réparation
//!    de l'installation (Story 15-7b3 — #528, #542 ; non bloquante), puis
//!    création de l'administrateur si la table users est vide.
//!    Prompts standard du serveur MCP (Story 32-10a-i, AC-i11) —
//!    `amorcer_standards` les installe dans chaque société, ou les met au
//!    texte de cette version là où ils ne sont pas personnalisés ; **après**
//!    le bootstrap, qui pose la société provisoire d'une base vide. Non
//!    fatal : un échec est journalisé et le démarrage continue (les standards
//!    reviennent au démarrage suivant). Garde : `amorcage_au_demarrage`
//!    (`tests/prompts_amorcage.rs`).
//! 6. Build router + axum::serve.

use std::sync::Arc;

use std::net::SocketAddr;

use kesh_api::{
    AppState,
    auth::bootstrap,
    build_router,
    config::{Config, LogConfig},
    logging,
    mail::{self, Mailer},
    middleware::rate_limit::RateLimiter,
};
use kesh_db::entities::mcp_prompt_standards::STANDARDS;
use sqlx::mysql::MySqlPoolOptions;

#[tokio::main]
async fn main() {
    // 1. Logging — Story v011-1.
    //
    // `.env` est chargé ICI (avant `LogConfig::from_env()`) pour que les vars
    // `KESH_LOG_FILE_*` d'un fichier `.env` soient visibles ; `Config::from_env()`
    // le rechargera (idempotent, n'écrase pas les vars déjà définies).
    dotenvy::dotenv().ok();

    // `LogConfig` (parsing infaillible) est lu AVANT l'init du subscriber : son
    // layer fichier en a besoin. Les warnings de fallback sont rejoués APRÈS
    // l'init (sinon perdus). Le `WorkerGuard` doit rester vivant tout le
    // programme → lié à `_log_guard` (non droppé avant la fin de `main`).
    //
    // Limitation connue v0.1 : les `std::process::exit(1)` sur les paths
    // d'erreur fatale de boot (config, DB, migrations) ci-dessous ne droppent
    // PAS `_log_guard` → les tout derniers logs fichier du buffer non-bloquant
    // peuvent être perdus. stdout (`docker logs`) reste fiable pour ces erreurs ;
    // acceptable v0.1 (cf. note process::exit du bloc downgrade protection).
    let (log_config, log_warnings) = LogConfig::from_env();
    let _log_guard = logging::init_tracing(&log_config);
    for warning in &log_warnings {
        tracing::warn!("{warning}");
    }

    // 1-bis. Story 71-5 (#1807) — l'écoute des signaux, **avant** tout le reste :
    // sous `init: true`, SIGTERM tue sinon le processus tout de suite, au milieu
    // d'une sauvegarde d'avant mise à jour ou d'une migration. Posée ici, elle
    // mémorise le signal dans `arret` ; rien ne le lit avant la fin du
    // démarrage, qui va donc à son terme (voir plus bas).
    let arret = tokio_util::sync::CancellationToken::new();
    kesh_api::arret::ecouter(arret.clone());

    // 2. Config
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Erreur de configuration: {}", e);
            std::process::exit(1);
        }
    };
    tracing::info!("{}", config.ligne_des_proxys());

    // 2-0. Story 120-7c — un dossier d'import qui est aussi celui des documents
    // archivés : l'import les effacerait. Refus avant tout.
    if let Err(e) =
        kesh_api::demarrage::verifier_dossiers_distincts(&config.inbox_dir, &config.documents_dir)
    {
        tracing::error!("Erreur de configuration: {}", e);
        std::process::exit(1);
    }

    // 2-bis. Story 71-5 (#1807) — les `.partial` laissés par une écriture
    // interrompue (arrêt brutal) : rien n'écrit encore, on les supprime tous.
    let supprimes = kesh_api::auto_backup::supprimer_les_partiels_au_demarrage(
        std::path::Path::new(&config.admin_backup_dir),
    );
    if supprimes > 0 {
        tracing::info!(
            supprimes,
            "sauvegardes partielles résiduelles supprimées au démarrage"
        );
    }

    // 3. Pool MariaDB — obligatoire (story 1.5). La session de chaque
    // connexion est remise à zéro à son retour au pool (#842, #540) : un verrou
    // de compte ou `FOREIGN_KEY_CHECKS = 0` laissés par une requête abandonnée
    // ne survivent pas.
    let ouverture = async {
        let options = kesh_db::pool::options_de_connexion(&config.database_url)?;
        kesh_db::pool::avec_remise_a_zero_de_session(MySqlPoolOptions::new())
            .max_connections(5)
            .acquire_timeout(config.db_connect_timeout)
            .connect_with(options)
            .await
    };
    let pool = match ouverture.await {
        Ok(pool) => {
            tracing::info!("Base de données : connectée");
            pool
        }
        Err(e) => {
            // Story 15-13a (#551) : un 1045 (identifiant refusé) reçoit un
            // indice — le piège le plus probable après la 0.13.0 est un mot de
            // passe neuf écrit dans `.env` alors que MariaDB garde celui de la
            // création. Ni le message ni l'indice ne citent l'URL.
            let indice =
                kesh_api::config::indice_connexion(kesh_api::config::numero_erreur_mariadb(&e))
                    .map(|i| format!(" — {i}"))
                    .unwrap_or_default();
            tracing::error!(
                "Base de données indisponible au démarrage — l'authentification ne peut pas fonctionner sans DB. Arrêt. Erreur : {}{}",
                e,
                indice
            );
            std::process::exit(1);
        }
    };

    // 3a-bis. #946 — une MariaDB trop ancienne se dit au journal, sans arrêter le
    // démarrage. Une version illisible n'avertit pas.
    if let Ok(version) = kesh_db::version::lire_version_mariadb(&pool).await
        && kesh_db::version::mariadb_trop_ancienne(&version) == Some(true)
    {
        let (majeur, mineur) = kesh_db::version::MARIADB_MINIMUM;
        tracing::warn!(
            version = %version,
            "MariaDB {version} est trop ancienne : Kesh demande la version {majeur}.{mineur} au minimum. La liste des factures fournisseur triée par numéro interne échouera."
        );
    }

    // 3b. Downgrade protection (story 10-2)
    //
    // Hypothèse mono-instance v0.1 : Kesh tourne en single-process sur NAS
    // Synology (docker-compose 1 replica). Le pattern check → MIGRATOR.run()
    // → record n'est pas protégé contre 2 instances concurrentes — le bump
    // multi-instance sera traité en v0.2 (advisory lock GET_LOCK ou similaire).
    //
    // Note `std::process::exit(1)` : termine le processus sans exécuter les
    // destructors Rust (pool MariaDB pas fermé gracefully). Acceptable v0.1
    // sur ce path car le pool n'a fait qu'un SELECT court (pas de transactions
    // ouvertes côté serveur). Pattern à reviser si une future Story introduit
    // des transactions writeable avant le check.
    let outcome = match kesh_db::version::check_downgrade_protection(
        &pool,
        env!("CARGO_PKG_VERSION"),
    )
    .await
    {
        Ok(o) => o,
        Err(err @ kesh_db::version::VersionError::DowngradeRefused { .. }) => {
            // Réutilise le Display français du variant plutôt que de dupliquer
            // le message ici (évite drift maintenance).
            tracing::error!("FATAL : {}", err);
            std::process::exit(1);
        }
        Err(e) => {
            tracing::error!(
                "Vérification de version DB échouée (refus du boot pour éviter une corruption silencieuse de données) : {}",
                e
            );
            std::process::exit(1);
        }
    };
    match &outcome {
        kesh_db::version::DowngradeCheckOutcome::FreshInstall => {
            tracing::info!(
                "Vérification de version DB : fresh install (table _kesh_version absente, sera créée par MIGRATOR.run())"
            );
        }
        kesh_db::version::DowngradeCheckOutcome::Aligned => {
            tracing::info!(
                "Vérification de version DB : binaire v{} aligné avec kesh_version_min_required",
                env!("CARGO_PKG_VERSION")
            );
        }
        kesh_db::version::DowngradeCheckOutcome::BinaryAhead { db_min, binary } => {
            tracing::info!(
                "Vérification de version DB : binaire v{} > kesh_version_min_required v{} (upgrade)",
                binary,
                db_min
            );
        }
    }

    // 3c. Sauvegarde avant mise à jour (story v0174-mise-a-jour, #847) — s'il
    //     reste des migrations, une sauvegarde complète de l'état d'avant ;
    //     un refus arrête le démarrage AVANT toute migration. Les
    //     avertissements se décident sur l'issue rendue (C-v0174m-34).
    {
        use kesh_api::pre_upgrade_backup::{self as avant_maj, Issue};
        let vers = env!("CARGO_PKG_VERSION");
        match avant_maj::sauvegarder_avant_migration(
            &pool,
            &config,
            &outcome,
            vers,
            Arc::new(kesh_api::auto_backup::RealBackupEnv),
            chrono::Utc::now().naive_utc(),
        )
        .await
        {
            Err(refus) => {
                tracing::error!("{}", avant_maj::message_de_refus(&refus, vers));
                std::process::exit(1);
            }
            Ok(Issue::Contournee) => {
                tracing::warn!("{}", avant_maj::message_echappatoire_utilisee(vers));
            }
            Ok(Issue::Ecrite {
                chemin,
                echappatoire_ignoree,
                dossier_non_synchronise,
            }) => {
                if let Some(valeur) = echappatoire_ignoree {
                    tracing::warn!("{}", avant_maj::message_echappatoire_ignoree(&valeur, vers));
                }
                if let Some(erreur) = dossier_non_synchronise {
                    tracing::warn!(
                        "{}",
                        avant_maj::message_dossier_non_synchronise(&chemin, &erreur)
                    );
                }
            }
            Ok(Issue::InstallationNeuve | Issue::AJour | Issue::Interrompue) => {}
        }
    }

    // 4. Migrations
    if let Err(e) = kesh_db::MIGRATOR.run(&pool).await {
        tracing::error!("Échec des migrations : {}", e);
        std::process::exit(1);
    }
    tracing::info!("Migrations appliquées");

    // 4-bis. Réconciliation des canoniques des numéros de client (Story 22-1,
    // D6 ; Story 106-1, #2049). Idempotente : une lecture quand tout est
    // rempli. Kesh **démarre** malgré des fiches fautives (collision entre
    // actifs, forme normalisée trop longue) : les fiches saines sont
    // réconciliées, les fautives restent telles quelles, nommées par un
    // avertissement (et par le bandeau de l'Administrateur). Seule une panne de
    // base arrête le démarrage.
    match kesh_api::demarrage::remplir_numeros_client(&pool).await {
        Ok(rapport) => {
            if rapport.written() > 0 {
                tracing::info!(
                    "Backfill client_number_canonical : {} ligne(s) remplie(s)",
                    rapport.written()
                );
            }
            if !rapport.est_vide() {
                tracing::warn!(
                    "Numéros de client à corriger (Kesh démarre ; fiches fautives laissées telles quelles) :\n{}",
                    rapport.rapport()
                );
            }
        }
        Err(e) => {
            tracing::error!("{e}");
            std::process::exit(1);
        }
    }

    // 4b. Record boot version (story 10-2) — non-fatal si échec
    if let Err(e) = kesh_db::version::record_boot_version(&pool, env!("CARGO_PKG_VERSION")).await {
        tracing::warn!(
            "Impossible d'enregistrer la version de boot (non-fatal) : {}",
            e
        );
    }

    // 5. Bootstrap admin (Story v011-5 matrice 6 cas — retourne user_count
    //    post-bootstrap pour initialiser AppState::users_exist).
    let user_count = match bootstrap::ensure_admin_user(&pool, &config).await {
        Ok(count) => count,
        Err(e) => {
            tracing::error!("Échec du bootstrap admin : {}", e);
            std::process::exit(1);
        }
    };

    // 5a. Prompts standard du serveur MCP (Story 32-10a-i, AC-i11) : après le
    //     bootstrap, qui crée la société provisoire d'une base vide. Non
    //     fatal ; le rapport est compté, sans texte.
    match kesh_db::repositories::mcp_prompts::amorcer_standards(&pool, STANDARDS).await {
        Ok(r) => tracing::info!(
            societes = r.societes,
            creations = r.creations,
            mises_a_jour = r.mises_a_jour,
            retraits = r.retraits,
            "prompts standard du serveur MCP amorcés"
        ),
        Err(e) => tracing::error!(
            "amorçage des prompts standard du serveur MCP en échec (non fatal, repris au \
             prochain démarrage) : {e}"
        ),
    }

    // 5b. Pré-chauffage du DUMMY_HASH — fait au démarrage pour que toute
    // défaillance d'Argon2 (OsRng indisponible) apparaisse ici et pas
    // dans le handler du premier login.
    kesh_api::auth::password::warm_up_dummy_hash();

    // 5c. Nettoyage des refresh tokens expirés/révoqués > 7 jours (story 1.6),
    //     et des jetons clairs d'avant la 0.17.4 (#890, C-v0174s-6).
    let cleanup_cutoff = (chrono::Utc::now() - chrono::TimeDelta::days(7)).naive_utc();
    match kesh_db::repositories::refresh_tokens::delete_expired_and_revoked(&pool, cleanup_cutoff)
        .await
    {
        Ok(count) => {
            if count > 0 {
                tracing::info!(
                    "startup cleanup: {} expired, revoked or pre-0.17.4 tokens removed",
                    count
                );
            }
        }
        Err(e) => {
            tracing::warn!("startup cleanup failed (non-fatal): {}", e);
        }
    }

    // 5d. (Story v0172-session, 0.17.3) Le contrôle de cohérence entre la durée
    //     d'inactivité et la durée de vie du cookie de renouvellement est
    //     retiré : la durée d'inactivité vit en base, réglée dans l'interface.

    // 6. i18n (story 2.1)
    let locales_dir = std::path::PathBuf::from(
        kesh_api::config::env_nonempty("KESH_LOCALES_DIR").unwrap_or_else(|| {
            // En dev : relatif au binaire, en prod : /app/locales
            if std::path::Path::new("crates/kesh-i18n/locales").exists() {
                "crates/kesh-i18n/locales".to_string()
            } else {
                "locales".to_string()
            }
        }),
    );
    let i18n_bundle = match kesh_i18n::I18nBundle::load(&locales_dir) {
        Ok(b) => {
            tracing::info!(
                "i18n : {} locales chargées depuis {}",
                kesh_i18n::Locale::ALL.len(),
                locales_dir.display()
            );
            Arc::new(b)
        }
        Err(e) => {
            tracing::error!("Échec du chargement i18n : {}", e);
            std::process::exit(1);
        }
    };

    // Initialiser les messages d'erreur i18n
    kesh_api::errors::init_error_i18n(i18n_bundle.clone(), config.locale);

    // 7. Build router + serve
    let static_dir = kesh_api::config::env_nonempty("KESH_STATIC_DIR")
        .unwrap_or_else(|| "frontend/build".into());
    let bind_addr = format!("{}:{}", config.host, config.port);

    let rate_limiter = RateLimiter::new(&config);
    let rate_limiter_password_change = RateLimiter::new(&config);
    // Story 17-4c (DC5) — instance dédiée recovery (seuils hardcodés 5/15min/30min,
    // partagés avec les tests via `build_recovery_rate_limiter`).
    let rate_limiter_recovery = kesh_api::build_recovery_rate_limiter();

    // Story 17-4b — couche email recovery. Story 20-3b1 (décision #3 epic-20) :
    // le mailer SMTP est construit dès que le SMTP est configuré
    // (`config.smtp_configured()`), plus seulement quand le recovery est
    // activé — l'envoi de factures par e-mail ne dépend pas du flag recovery.
    // Si le feature recovery est activé, la config SMTP a déjà été validée
    // fail-fast au boot (`ConfigError::IncompleteSmtpConfig`). Construit avant
    // le move de `config`/`i18n`. Le transport lettre (relay STARTTLS +
    // credentials) est construit ici une seule fois.
    let mut smtp_ready = false;
    // Story 20-4 — poignée de capture E2E (Some uniquement en test-mode+SMTP).
    let mut test_mock_mailer: Option<mail::MockMailer> = None;
    let mailer: Arc<dyn Mailer> = if config.test_mode && config.smtp_configured() {
        // Story 20-4 — KESH_TEST_MODE avec config SMTP (factice) complète :
        // substituer un MockMailer capturant au SmtpMailer réel. Un host
        // factice passerait le build (lettre ne connecte qu'à l'envoi) mais
        // échouerait au send() — la capture rend le round-trip Playwright
        // possible via GET /api/v1/_test/sent-emails. Garde-fou : un
        // KESH_TEST_MODE=true avec bind non-loopback REFUSE de démarrer
        // (ConfigError::TestModeWithPublicBind, config.rs — 0.0.0.0 rejeté,
        // qui est le défaut docker-compose) : une fuite du flag en prod
        // standard casse le boot bruyamment au lieu d'avaler les e-mails.
        let mock = mail::MockMailer::new();
        test_mock_mailer = Some(mock.clone());
        smtp_ready = true;
        tracing::warn!(
            "KESH_TEST_MODE + SMTP configuré — MockMailer actif : AUCUN e-mail réel ne part, capture via /api/v1/_test/sent-emails."
        );
        Arc::new(mock)
    } else if config.smtp_configured() || config.forgot_password_enabled {
        match mail::SmtpMailer::from_config(
            &config,
            i18n_bundle.clone(),
            mail::PASSWORD_RESET_TTL_MINUTES,
        ) {
            Ok(m) => {
                tracing::info!(
                    "SMTP configuré (relay {}:{}, TLS={}) — recovery email {}, envoi de factures par e-mail disponible",
                    config.smtp_host.as_deref().unwrap_or("?"),
                    config.smtp_port,
                    config.smtp_tls,
                    if config.forgot_password_enabled {
                        "ACTIVÉ"
                    } else {
                        "désactivé (KESH_FEATURE_FORGOT_PASSWORD=false)"
                    }
                );
                // Review 17-4b Pass 3 — avec TLS désactivé, l'AUTH SMTP
                // (mot de passe) ET le token de reset transitent EN CLAIR.
                if !config.smtp_tls {
                    tracing::warn!(
                        "KESH_SMTP_TLS=false — l'authentification SMTP (mot de passe) et les \
                         liens de reset transiteront EN CLAIR sur le réseau. Réservé à un LAN \
                         strictement isolé ; ne JAMAIS utiliser vers un relay Internet."
                    );
                }
                // Story 20-3b1 — mailer réel construit ET config complète →
                // envoi de factures disponible (flag /health + garde 412).
                smtp_ready = config.smtp_configured();
                Arc::new(m)
            }
            Err(detail) if config.forgot_password_enabled => {
                // Vars absentes = inatteignable si le fail-fast boot a fait son
                // travail ; l'init du relay STARTTLS peut, elle, légitimement
                // échouer ici. Même pattern exit(1) que les erreurs Config boot.
                tracing::error!(
                    "KESH_FEATURE_FORGOT_PASSWORD=true mais le build du mailer SMTP a échoué ({detail}) — abandon."
                );
                std::process::exit(1);
            }
            Err(detail) => {
                // Story 20-3b1 — dégradation gracieuse : SMTP configuré pour
                // l'envoi de factures seulement (recovery off) → pas de
                // fail-fast boot ; l'envoi restera indisponible (NoopMailer,
                // les endpoints le signalent via la garde 412).
                tracing::error!(
                    "Config SMTP présente mais build du mailer échoué ({detail}) — envoi d'e-mails indisponible (fallback NoopMailer)."
                );
                Arc::new(mail::NoopMailer)
            }
        }
    } else {
        tracing::info!(
            "SMTP non configuré — recovery break-glass KESH_ADMIN_USERNAME/KESH_ADMIN_PASSWORD, envoi de factures par e-mail indisponible."
        );
        Arc::new(mail::NoopMailer)
    };

    // Story 37-2 (AC-3) — la source des cours de change : le client HTTP de
    // l'AFC en production ; en KESH_TEST_MODE, la source factice (aucun appel
    // sortant), pilotée par POST /api/v1/_test/exchange-rates/source.
    let mut test_rate_source: Option<kesh_api::exchange_rates::MockRateSource> = None;
    let rate_source: Arc<dyn kesh_api::exchange_rates::RateSource> = if config.test_mode {
        let mock = kesh_api::exchange_rates::MockRateSource::new();
        test_rate_source = Some(mock.clone());
        tracing::warn!(
            "KESH_TEST_MODE — source des cours factice : AUCUN appel à l'AFC, pilotage via /api/v1/_test/exchange-rates/source."
        );
        Arc::new(mock)
    } else {
        // Revue d'intégration de l'équipe de Guy : un client HTTP impossible
        // à construire n'empêche plus le démarrage (le serveur s'arrêtait,
        // mono-devise compris) ; la récupération des cours répond 503.
        kesh_api::exchange_rates::production_rate_source(
            kesh_api::exchange_rates::HttpRateSource::new(),
        )
    };
    let test_mode = config.test_mode;

    let pool_arret = pool.clone();
    let state = AppState {
        pool,
        config: Arc::new(config),
        rate_limiter: Arc::new(rate_limiter),
        rate_limiter_password_change: Arc::new(rate_limiter_password_change),
        // Story 17-4c (DC5) — limiter recovery dédié.
        rate_limiter_recovery: Arc::new(rate_limiter_recovery),
        // Story 20-3b1 — limiter envoi de factures par e-mail (company, user).
        rate_limiter_send_email: Arc::new(kesh_api::build_send_email_rate_limiter()),
        // Story 66-1a — limiter de l'e-mail d'essai (company, user), un par 30 s.
        rate_limiter_email_test: Arc::new(kesh_api::build_email_test_rate_limiter()),
        i18n: i18n_bundle,
        // Story v011-5 — cache mémoire `users_exist` init avec la valeur réelle
        // DB post-bootstrap. Le middleware 423 Locked lit ce flag lock-free
        // (`Ordering::Acquire`) ; setup-admin.create_admin le bascule à `true`
        // après INSERT réussi (`Ordering::Release`, paire happens-before).
        users_exist: Arc::new(std::sync::atomic::AtomicBool::new(user_count > 0)),
        // Story 17-4b — mailer recovery + métier (SmtpMailer ou NoopMailer).
        mailer,
        // Story 20-3b1 — envoi de factures disponible (cf. construction mailer).
        smtp_ready,
        // Story 20-4 — capture d'e-mails E2E (test-mode uniquement).
        test_mock_mailer,
        // Story 31-1c — une seule sauvegarde à la fois (AC27).
        backup_lock: Arc::new(tokio::sync::Mutex::new(())),
        // Story 35-5a0 — l'horloge réelle ; le binaire servi ne lit jamais
        // la variable d'instant des tests.
        horloge: Arc::new(kesh_api::horloge::HorlogeSysteme),
        // Story 37-2 (AC-3, AC-4) — source des cours, verrou, mémoire des
        // 15 minutes, dernier tour de connexion.
        rate_source,
        rate_fetch_lock: Arc::new(tokio::sync::Mutex::new(())),
        rate_fetch_memo: Arc::default(),
        rate_login_trigger: Arc::new(std::sync::Mutex::new(None)),
        test_rate_source,
        // Story 38-12a — téléchargements par l'API des prestataires.
        provider_downloads: Default::default(),
    };

    // Story 31-1c (#503, AC26) — la sauvegarde automatique faite par Kesh :
    // ici et ici seulement (ni `build_router`, ni les tests), premier contrôle
    // 5 minutes après le démarrage. Garde lexicale :
    // `auto_backup::tests::lancement_par_main_seulement`.
    //
    // Story 71-5 (#1807) — un signal reçu pendant le démarrage (sauvegarde,
    // migrations) a été mémorisé et n'a rien coupé : le démarrage est allé à son
    // terme. On sort maintenant, proprement, sans servir ni lancer de tâche.
    if arret.is_cancelled() {
        tracing::info!(
            "Arrêt demandé pendant le démarrage : démarrage terminé, sortie sans servir"
        );
        // Même borne que l'arrêt normal : la fermeture ne doit jamais bloquer.
        if tokio::time::timeout(kesh_api::arret::DELAI_ARRET, pool_arret.close())
            .await
            .is_err()
        {
            tracing::warn!(
                "Fermeture du pool : délai de {} s dépassé, sortie forcée",
                kesh_api::arret::DELAI_ARRET.as_secs()
            );
        }
        drop(_log_guard);
        std::process::exit(0);
    }

    // `arret` : jeton d'arrêt propre (posé en tête de `main`) ; les tâches de
    // fond le lisent entre deux tours.
    let mut taches = vec![kesh_api::auto_backup::spawn(state.clone(), arret.clone())];

    // Story 37-2 (AC-4) — la récupération automatique des cours de change :
    // ici et ici seulement, jamais en KESH_TEST_MODE (un tour tomberait au
    // milieu de la suite E2E). Garde lexicale :
    // `exchange_rates::tests::lancement_par_main_seulement`.
    if !test_mode {
        taches.push(kesh_api::exchange_rates::spawn(
            state.clone(),
            arret.clone(),
        ));
    }

    let app = build_router(state, static_dir);

    tracing::info!("Kesh démarré sur http://{}", bind_addr);
    tracing::info!("Healthcheck : http://{}/health", bind_addr);

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .unwrap_or_else(|e| {
            tracing::error!("Impossible de bind sur {} : {}", bind_addr, e);
            std::process::exit(1);
        });

    // Story 71-5 (#1807) — arrêt propre : le serveur cesse d'accepter et laisse
    // finir les requêtes en cours (`with_graceful_shutdown`) ; l'ensemble, tâches
    // de fond comprises, tient dans `DELAI_ARRET`.
    let arret_serveur = arret.clone();
    let mut serveur = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(async move { arret_serveur.cancelled().await })
        .await
    });
    let mut serveur_fini = false;
    tokio::select! {
        fin = &mut serveur => {
            // Le serveur ne s'arrête de lui-même que sur une erreur.
            serveur_fini = true;
            match fin {
                Ok(Ok(())) => {}
                Ok(Err(e)) => {
                    tracing::error!("Erreur serveur : {e}");
                    std::process::exit(1);
                }
                Err(e) => {
                    tracing::error!("Tâche serveur interrompue : {e}");
                    std::process::exit(1);
                }
            }
        }
        () = arret.cancelled() => {}
    }
    arret.cancel();
    let attente = async {
        if !serveur_fini {
            let _ = (&mut serveur).await;
        }
        for tache in taches {
            let _ = tache.await;
        }
        // Le pool se ferme dans la borne : MariaDB ne journalise pas de
        // connexions abandonnées pour les requêtes finies.
        pool_arret.close().await;
    };
    if tokio::time::timeout(kesh_api::arret::DELAI_ARRET, attente)
        .await
        .is_err()
    {
        tracing::warn!(
            "Arrêt : délai de {} s dépassé (requête ou sauvegarde en cours), sortie forcée",
            kesh_api::arret::DELAI_ARRET.as_secs()
        );
    } else {
        tracing::info!("Arrêt propre terminé");
    }
    // Sortie explicite : la chute du runtime attendrait sans limite un
    // `spawn_blocking` en cours (écriture d'une sauvegarde). Le garde du journal
    // fichier se lâche d'abord, pour vider son tampon.
    drop(_log_guard);
    std::process::exit(0);
}
