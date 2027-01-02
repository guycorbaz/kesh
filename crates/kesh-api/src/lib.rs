//! kesh-api — Serveur HTTP Axum pour Kesh.
//!
//! Cette crate expose à la fois un binaire (`main.rs`) et une
//! bibliothèque (`lib.rs`) pour permettre aux tests d'intégration
//! d'importer `build_router` et les helpers de configuration.

// Story 32-3 (essai T1, C-32-3-33) — aucun `unsafe` dans le code de la lib hors
// tests ; `services/mod.rs` porte le même attribut, qu'un rollout ne déplace pas.
#![cfg_attr(not(test), forbid(unsafe_code))]

// `pub(crate)` : module manipulant des secrets (dump complet incl. hash de mots
// de passe), pas d'API publique nécessaire hors crate (review 17-3a Pass 1).
pub mod address_input;
pub(crate) mod admin_backup;
pub mod arret;
pub mod audit;
pub mod audit_labels;
pub mod auth;
pub mod auto_backup;
pub mod config;
pub mod contact_guard;
pub mod dates_recues;
pub mod demarrage;
pub mod document_storage;
pub mod errors;
pub mod exchange_rates;
pub mod exports;
pub(crate) mod extractors;
pub mod helpers;
pub mod horloge;
pub mod http_client;
pub mod inbox_import;
pub mod logging;
pub mod mail;
pub mod mcp;
pub mod middleware;
// Story v0174-mise-a-jour (#847) — appelé par `main.rs`, crate binaire distinct.
pub mod paypal_api;
pub mod pre_upgrade_backup;
pub mod provider_download;
pub mod provider_env;
pub mod qr_decode;
pub mod retry;
pub mod routes;
pub mod services;
pub mod stripe;
pub mod tache_detachee;
pub(crate) mod util;
pub mod vat_tax_account;
pub mod zip_read;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use axum::Router;
use axum::handler::Handler;
use axum::routing::{delete, get, patch, post, put};
use sqlx::MySqlPool;
use tower_http::services::{ServeDir, ServeFile};

use crate::config::Config;
use crate::middleware::adresse_client::CleAdresse;
use crate::middleware::rate_limit::RateLimiter;

/// État partagé injecté dans tous les handlers via `State<AppState>`.
///
/// Story v011-5 — ajout `users_exist: Arc<AtomicBool>` : cache mémoire
/// (initialisé au boot post-`ensure_admin_user`) qui dit si la table `users`
/// contient au moins une ligne. Lu lock-free par `require_auth` (`Acquire`)
/// pour décider du gate `423 Locked` (setup-required) vs `401` nominal. Set
/// à `true` par `setup::create_admin` après INSERT (`Release`). Pas de query
/// DB par requête après le boot (perf préservée). Re-synchronisé par les
/// preset seeds en mode test (TRUNCATE+INSERT, cohérent route `/_test/seed`).
#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub config: Arc<Config>,
    /// Les essais de connexion et de premier compte, par adresse de client
    /// ([`middleware::adresse_client`]).
    pub rate_limiter: Arc<RateLimiter<CleAdresse>>,
    /// Les essais du mot de passe courant au changement de mot de passe, par
    /// utilisateur et par adresse, aux réglages de `rate_limiter`.
    pub rate_limiter_password_change: Arc<RateLimiter<(i64, CleAdresse)>>,
    /// Story 17-4c (DC5) — instance `RateLimiter` **dédiée** au recovery
    /// (`forgot-password`/`reset-password`), distincte de `rate_limiter` (login).
    /// Seuils hardcodés 5 req / 15 min / blocage 30 min (config par env var =
    /// L5 v0.2+). Sémantique always-200 : chaque requête recovery consomme un
    /// slot via `check_and_record` atomique (jamais `reset`), sinon un simple
    /// check serait inerte (catch P3 Opus F1).
    pub rate_limiter_recovery: Arc<RateLimiter<CleAdresse>>,
    /// Story 20-3b1 — instance dédiée à l'envoi de factures par e-mail,
    /// keyée `(company_id, user_id)` (pas IP : l'abus visé est un utilisateur
    /// authentifié qui spamme, décision #15 epic-20). Seuils hardcodés
    /// 20 envois / 15 min / blocage 15 min (config par env var = L5 v0.2+).
    pub rate_limiter_send_email: Arc<RateLimiter<(i64, i64)>>,
    /// Story 66-1a (#1771, F4) — instance **dédiée** à l'e-mail d'essai, keyée
    /// `(company_id, user_id)` : un essai par 30 secondes et par Administrateur
    /// (`build_email_test_rate_limiter`). Indépendante de `rate_limiter_send_email` :
    /// un essai ne retire aucun créneau aux factures, et inversement.
    pub rate_limiter_email_test: Arc<RateLimiter<(i64, i64)>>,
    pub i18n: Arc<kesh_i18n::I18nBundle>,
    pub users_exist: Arc<AtomicBool>,
    /// Story 17-4b — couche d'envoi d'email (recovery + e-mails métier).
    /// `NoopMailer` par défaut (SMTP non configuré / tests), `SmtpMailer` en
    /// prod dès que `config.smtp_configured()` (Story 20-3b1 — plus couplé au
    /// seul flag recovery). Champ `pub` : les tests le mutent
    /// (`Arc::new(MockMailer::new())`).
    pub mailer: Arc<dyn mail::Mailer>,
    /// Story 20-3b1 — `true` ssi la config SMTP est complète ET le mailer réel
    /// a été construit avec succès au boot. Source de vérité du flag
    /// `smtpConfigured` de `/health` et de la garde 412 des endpoints d'envoi
    /// (un `NoopMailer` retournerait Ok et marquerait un envoi fantôme).
    pub smtp_ready: bool,
    /// Story 20-4 — poignée de capture d'e-mails pour les E2E Playwright.
    /// `Some(mock)` UNIQUEMENT quand le boot est en `KESH_TEST_MODE` avec une
    /// config SMTP (factice) complète : `main.rs` substitue alors un
    /// `MockMailer` au `SmtpMailer` réel et garde ce clone (buffer partagé
    /// `Arc<Mutex<…>>`) pour `GET /api/v1/_test/sent-emails`. `None` partout
    /// ailleurs — le endpoint répond 400 `VALIDATION_ERROR` dans ce cas
    /// (déviation documentée 20-4 : pas de variant dédié pour un endpoint
    /// de test, le message diagnostique explicite suffit).
    pub test_mock_mailer: Option<mail::MockMailer>,
    /// Story 31-1c (#503, AC27) — une seule sauvegarde à la fois. Quatre
    /// preneurs, tous en garde **possédée** et toujours **avant** le `FOR UPDATE`
    /// de `_kesh_version` (ou de toute ligne) : la sauvegarde automatique
    /// (`auto_backup::run_once`, en `try_lock_owned`), l'export manuel et
    /// l'import (`routes::admin`, en `lock_owned().await`), et l'écriture des
    /// cours de change (`exchange_rates::recuperation::garde_hors_restauration`,
    /// Story 37-2 — sans lui, une copie qui a lu la base avant une restauration
    /// insérerait, après le commit de celle-ci, des lignes absentes de la
    /// sauvegarde restaurée). Verrou en mémoire : il ne protège pas
    /// deux processus Kesh l'un de l'autre (une instance par base). Champ `pub` :
    /// les tests le tiennent à la main (AC35).
    pub backup_lock: Arc<tokio::sync::Mutex<()>>,
    /// Story 35-5a0 (#929, #1022, #907) — la source de la date du jour des
    /// sites convertis : les routes la lisent (`state.horloge.aujourd_hui()`)
    /// et la passent à `kesh-db`. Les sites qui lisent encore l'heure
    /// (Story 35-5b) sont inventoriés par `tests/date_du_jour_garde.rs`.
    /// L'horloge réelle en production (`main.rs`) ; l'horloge de test
    /// (`horloge::horloge_de_test`) dans `new_for_tests` et les états de test.
    /// Champ `pub` : un test la remplace par une horloge arrêtée.
    pub horloge: Arc<dyn kesh_core::horloge::Horloge>,
    /// Story 37-2 (AC-3) — la source des cours de change : `HttpRateSource`
    /// en production, `MockRateSource` en `KESH_TEST_MODE` et dans
    /// `new_for_tests` (aucun appel sortant). Champ `pub` : les tests la
    /// remplacent.
    pub rate_source: Arc<dyn exchange_rates::RateSource>,
    /// Story 37-2 (AC-3) — une seule récupération de cours à la fois, prise
    /// **par unité** (genre et date) par `exchange_rates::recuperation`.
    pub rate_fetch_lock: Arc<tokio::sync::Mutex<()>>,
    /// Story 37-2 (AC-5) — la mémoire des 15 minutes des `not_published` et
    /// des échecs, par `(genre, rate_date)`.
    pub rate_fetch_memo: Arc<std::sync::Mutex<exchange_rates::RateFetchMemo>>,
    /// Story 37-2 (AC-4) — le dernier tour lancé à la connexion (au plus un
    /// par quart d'heure pour l'installation). Vidé par
    /// `clear_transient_test_state`.
    pub rate_login_trigger: Arc<std::sync::Mutex<Option<std::time::Instant>>>,
    /// Story 37-2 (AC-3) — poignée de la source factice du mode test, pilotée
    /// par `POST /api/v1/_test/exchange-rates/source`. `None` hors
    /// `KESH_TEST_MODE`.
    pub test_rate_source: Option<exchange_rates::MockRateSource>,
    /// Story 38-12a (socle S2) — les téléchargements par l'API des
    /// prestataires : tâches en mémoire du processus, sémaphore et pause
    /// commune par prestataire.
    pub provider_downloads: Arc<provider_download::Downloads>,
}

impl AppState {
    /// Story v011-5 — constructeur **test-only** qui défaute
    /// `users_exist: Arc::new(AtomicBool::new(true))` (cohérent presets
    /// E2E qui créent des users post-bootstrap). Minimise le churn sur
    /// les 28+ sites de tests d'intégration qui construisaient `AppState { ... }`
    /// par struct literal — ces sites utilisent désormais `AppState::new_for_tests`.
    ///
    /// **À ne jamais appeler depuis du code de production** : `main.rs`
    /// construit `AppState` inline avec la valeur réelle (`user_count > 0`).
    #[doc(hidden)]
    pub fn new_for_tests(
        pool: MySqlPool,
        config: Arc<Config>,
        rate_limiter: Arc<RateLimiter<CleAdresse>>,
        i18n: Arc<kesh_i18n::I18nBundle>,
    ) -> Self {
        Self {
            pool,
            rate_limiter_password_change: Arc::new(RateLimiter::new(&config)),
            config,
            rate_limiter,
            i18n,
            users_exist: Arc::new(AtomicBool::new(true)),
            // Story 17-4c (P4-1) — champ défauté DANS LE CORPS : signature
            // `new_for_tests` inchangée → les ~33 call-sites de test restent
            // intacts. Mêmes seuils recovery que la prod (`build_recovery_rate_limiter`).
            rate_limiter_recovery: Arc::new(build_recovery_rate_limiter()),
            // Story 20-3b1 — mêmes seuils send-email que la prod.
            rate_limiter_send_email: Arc::new(build_send_email_rate_limiter()),
            // Story 66-1a — mêmes seuils d'essai que la prod.
            rate_limiter_email_test: Arc::new(build_email_test_rate_limiter()),
            // Story 17-4b (P4-1) — champ défauté DANS LE CORPS : signature
            // `new_for_tests` inchangée → les call-sites de test restent intacts.
            mailer: Arc::new(mail::NoopMailer),
            // Story 20-3b1 — défaut test : SMTP non prêt (les tests d'envoi
            // construisent AppState littéral avec `smtp_ready: true` + MockMailer).
            smtp_ready: false,
            // Story 20-4 — capture d'e-mails réservée au boot test-mode réel.
            test_mock_mailer: None,
            // Story 31-1c — verrou des sauvegardes, libre.
            backup_lock: Arc::new(tokio::sync::Mutex::new(())),
            // Story 35-5a0 — l'horloge de test : arrêtée si la variable
            // d'instant des tests est posée, réelle sinon.
            horloge: horloge::horloge_de_test(),
            // Story 37-2 — source factice, aucun appel sortant.
            rate_source: Arc::new(exchange_rates::MockRateSource::new()),
            rate_fetch_lock: Arc::new(tokio::sync::Mutex::new(())),
            rate_fetch_memo: Arc::default(),
            // Story 37-2 (AC-4) — un tour de connexion tenu pour **récent** :
            // les tests qui se connectent sur une société multi-devises ne
            // lancent aucun tour détaché ; les tests du déclenchement le
            // remettent à `None`.
            rate_login_trigger: Arc::new(std::sync::Mutex::new(Some(std::time::Instant::now()))),
            test_rate_source: None,
            provider_downloads: Arc::default(),
        }
    }

    /// Story 32-3 — la poignée de **lecture** des livres que reçoivent les
    /// services (`crate::services`), sur `pool`.
    ///
    /// C'est la `Lecture` **ordinaire** : celle de l'API, et la `garde` du MCP
    /// (règle « servi », authentification). Les outils du MCP lisent, eux, sur
    /// le pool en lecture seule que construit `build_router_avec_registre`
    /// (Q11, tranchée le 2026-10-24 ; Story 32-6a).
    /// Méthode, et non champ : `AppState` se construit aussi par littéral dans
    /// des tests.
    pub fn lecture(&self) -> services::poignees::Lecture {
        services::poignees::Lecture::new(self.pool.clone(), self.horloge.clone())
    }

    /// Story 32-3 — la poignée d'écriture de la **trace** d'audit des lectures.
    ///
    /// Distincte de la `Lecture` : la lecture seule du MCP (Q11, tranchée le
    /// 2026-10-24, réalisée par la 32-6a) vise la seule lecture des outils, la
    /// trace devant écrire ; elle enveloppe `pool`.
    pub fn trace(&self) -> services::poignees::Trace {
        services::poignees::Trace::new(self.pool.clone())
    }
}

/// Story 17-4c (DC5) — construit l'instance `RateLimiter` dédiée recovery avec
/// les seuils hardcodés (5 req / fenêtre 15 min / blocage 30 min). Partagé entre
/// `main.rs` (prod) et `AppState::new_for_tests` pour éviter toute divergence des
/// constantes. Config par env var = limitation L5 (v0.2+).
pub fn build_recovery_rate_limiter() -> RateLimiter<CleAdresse> {
    RateLimiter::with_thresholds(
        5,
        std::time::Duration::from_secs(15 * 60),
        std::time::Duration::from_secs(30 * 60),
    )
}

/// Story 20-3b1 — construit l'instance `RateLimiter` dédiée à l'envoi de
/// factures par e-mail, keyée `(company_id, user_id)`. Seuils hardcodés
/// 20 envois / fenêtre 15 min / blocage 15 min (assez large pour une PME qui
/// envoie sa facturation mensuelle à la main, assez serré pour stopper un
/// spam authentifié — un lot > 20 attend le déblocage). Partagé prod /
/// `new_for_tests` (config par env var = L5 v0.2+).
pub fn build_send_email_rate_limiter() -> RateLimiter<(i64, i64)> {
    RateLimiter::with_thresholds(
        20,
        std::time::Duration::from_secs(15 * 60),
        std::time::Duration::from_secs(15 * 60),
    )
}

/// Story 66-1a (#1771, F4) — construit l'instance `RateLimiter` dédiée à l'e-mail
/// d'essai, keyée `(company_id, user_id)` : **un** essai par fenêtre de 30 secondes
/// (`mail::echeance::FENETRE_ESSAI`), bloqué 30 secondes. À `max = 1`, la première
/// tentative bloque la clé ; deux clics simultanés n'envoient qu'un courriel. Partagé prod
/// / `new_for_tests`. En mémoire : un redémarrage le remet à zéro.
pub fn build_email_test_rate_limiter() -> RateLimiter<(i64, i64)> {
    RateLimiter::with_thresholds(
        1,
        mail::echeance::FENETRE_ESSAI,
        mail::echeance::FENETRE_ESSAI,
    )
}

/// Construit le routeur principal de l'application (routes publiques
/// uniquement dans cette story).
///
/// - `/health` (public) — healthcheck DB
/// - `/api/v1/auth/login` (public) — authentification
/// - `/api/v1/auth/logout` (public) — invalidation refresh_token
///
/// Les stories futures ajouteront des routes protégées par JWT en
/// construisant un sous-routeur qui applique le middleware
/// `crate::middleware::auth::require_auth` via `route_layer`, puis
/// en le mergeant via `Router::merge()` dans `main.rs`.
///
/// **Note Axum 0.8** : `route_layer` sur un router vide panique
/// (`Adding a route_layer before any routes is a no-op`). On ne
/// construit le sous-routeur protégé qu'au moment où des routes lui
/// sont effectivement ajoutées.
///
/// Le `static_dir` contient le SPA SvelteKit buildé (`frontend/build`),
/// servi en fallback par `ServeDir`/`ServeFile`.
///
/// Story 32-6a — monte aussi `/mcp` avec le registre de production
/// ([`mcp::Registre::standard`]) ; `main.rs` n'appelle que cette fonction.
pub fn build_router(state: AppState, static_dir: String) -> Router {
    build_router_avec_registre(state, static_dir, mcp::Registre::standard())
}

/// Le service de fichiers statiques du repli — **une** fonction, appelée pour
/// le repli du routeur et pour la réponse de route absente de `/mcp` (Story
/// 32-6a, AC-a3) : les deux réponses sont celles du même service.
fn service_statique(static_dir: &str) -> mcp::ServiceStatique {
    ServeDir::new(static_dir).fallback(ServeFile::new(format!("{}/index.html", static_dir)))
}

/// [`build_router`] avec un registre d'outils MCP choisi — pour les tests.
///
/// ⚠️ Exige un runtime Tokio : le pool des outils du MCP
/// (`kesh_db::pool::pool_lecture_seule`) est paresseux mais lance ses tâches
/// d'entretien.
#[doc(hidden)]
pub fn build_router_avec_registre(
    state: AppState,
    static_dir: String,
    registre: mcp::Registre,
) -> Router {
    let fallback = service_statique(&static_dir);

    // Story 1.8 : sous-routeurs par niveau de rôle (RBAC)
    //
    // Ordre de construction : require_role (inner) → merge → require_auth (outer)
    // Ordre d'exécution (oignon) : require_auth EN PREMIER → require_role EN SECOND → handler

    // Admin-only routes : gestion des utilisateurs
    // KESH-ADMIN-ROUTES-BEGIN
    // ⚠️ Bloc borné — Story 22-4a (#167). Le test `admin_pat_denied_e2e` lit CE
    // fichier par `include_str!`, compte les constructeurs de méthode entre les
    // deux marqueurs, et exige exactement 90 (89 avant la réunion des prix datés, 70-1c, le retrait d'un prix : +1 ; 83 avant la réunion des loyers et de la 0.32.0, qui unit les ajouts des deux ; 80-6, le réglage « Gérer des loyers et des baux » : +1 ; 82 après la 113-1, les dix étapes de l'assistant de configuration : +10 ; 72 après la 106-1, numéros de client à corriger, unie par la fusion de l'Epic 106 : +1 ; 71 après la 84-4a, réouverture d'un décompte de TVA : +1 ; fusion de la v0.26.0, 96-6 : +1 ; fusion de la v0.25.0, 89-1 : +2 ; 67 après la fusion des Epics 81 et 88 : 66 après la tva1-3, 61 après la tva1-1a, 58 après la 88-1a, 57 après la 66-1a, 56 après la 64-1, 55 avant elle). Toute route ajoutée ici sans son
    // couple dans la liste du test fait ROUGIR le test : c'est le rappel qui
    // manquait, et qui a laissé 16 routes sur 19 sans garde anti-PAT.
    // Ne pas déplacer ni reformuler les marqueurs sans ajuster le test.
    let admin_routes = Router::new()
        .route(
            "/api/v1/users",
            get(routes::users::list_users).post(routes::users::create_user),
        )
        .route(
            "/api/v1/users/{id}",
            get(routes::users::get_user).put(routes::users::update_user),
        )
        .route(
            "/api/v1/users/{id}/disable",
            put(routes::users::disable_user),
        )
        .route(
            "/api/v1/users/{id}/reset-password",
            put(routes::users::reset_password),
        )
        // Story 5.2 : config facturation (Admin uniquement).
        .route(
            "/api/v1/company/invoice-settings",
            put(routes::company_invoice_settings::update_invoice_settings),
        )
        // Story 11-1 : CRUD des taux TVA (Admin, FR54). Le GET /vat-rates reste
        // dans les routes authentifiées (tous rôles) — seules les mutations sont
        // ici (écart intentionnel vs bank_accounts qui est Comptable+).
        .route("/api/v1/vat-rates", post(routes::vat::create_vat_rate))
        .route(
            "/api/v1/vat-rates/{id}",
            put(routes::vat::update_vat_rate).delete(routes::vat::deactivate_vat_rate),
        )
        // Story tva1-1a (#394) : mutations des codes TVA (Admin). Le GET
        // /vat-codes reste dans les routes authentifiées (tous rôles).
        .route(
            "/api/v1/vat-codes",
            post(routes::vat_codes::create_vat_code),
        )
        .route(
            "/api/v1/vat-codes/swiss-set",
            post(routes::vat_codes::install_swiss_set),
        )
        .route(
            "/api/v1/vat-codes/{id}",
            put(routes::vat_codes::update_vat_code).delete(routes::vat_codes::delete_vat_code),
        )
        // Story 86-1b (Epic 86) : mutations des activités TVA, de leurs taux nets
        // et confirmation des codes d'activité (Admin). Les GET restent dans les
        // routes authentifiées (tous rôles, clés `read` comprises).
        .route(
            "/api/v1/vat-activities",
            post(routes::vat_activities::create_vat_activity),
        )
        .route(
            "/api/v1/vat-activities/{id}",
            put(routes::vat_activities::update_vat_activity)
                .delete(routes::vat_activities::delete_vat_activity),
        )
        .route(
            "/api/v1/vat-activities/{id}/codes",
            post(routes::vat_activities::confirm_activity_codes),
        )
        .route(
            "/api/v1/vat-activities/{id}/net-rates/{year}",
            put(routes::vat_activities::put_net_rate)
                .delete(routes::vat_activities::delete_net_rate),
        )
        // Story tva1-3 : mutations des réglages TVA (Admin). Les deux GET
        // /vat-settings restent dans les routes authentifiées (tous rôles).
        .route(
            "/api/v1/vat-settings/registrations",
            post(routes::vat_settings::create_registration),
        )
        .route(
            "/api/v1/vat-settings/registrations/{id}",
            put(routes::vat_settings::update_registration)
                .delete(routes::vat_settings::delete_registration),
        )
        .route(
            "/api/v1/vat-settings/years/{year}",
            put(routes::vat_settings::put_year).delete(routes::vat_settings::delete_year),
        )
        // Story 21-3 : socle rappels (Admin). GET dans les routes authentifiées.
        .route(
            "/api/v1/company/dunning-settings",
            put(routes::company_dunning_settings::update_dunning_settings),
        )
        .route(
            "/api/v1/dunning-levels",
            post(routes::dunning_levels::create_dunning_level),
        )
        .route(
            "/api/v1/dunning-levels/{id}",
            put(routes::dunning_levels::update_dunning_level)
                .delete(routes::dunning_levels::delete_dunning_level),
        )
        // #219, restreint par #440 : le DELETE ne traite plus QUE les
        // brouillons — une facture validée se dévalide d'abord, et rend sinon
        // `409 INVOICE_MUST_BE_UNVALIDATED_FIRST`. Admin uniquement : effacer
        // reste réservé, là où dévaliser est ouvert au Comptable. Même path que le PUT
        // (comptable_routes) mais méthode disjointe : les deux MethodRouter
        // fusionnent au merge sans conflit.
        .route(
            "/api/v1/invoices/{id}",
            delete(routes::invoices::delete_invoice),
        )
        // Story v017-4a (#849, AC-9) : le DELETE d'un BROUILLON de facture
        // fournisseur, Admin uniquement et fermé aux clés, comme celui de la
        // facture client. Même path que le GET (lectures) et le PUT
        // (comptable_routes) : méthodes disjointes, fusionnées au merge.
        .route(
            "/api/v1/supplier-invoices/{id}",
            delete(routes::supplier_invoices::delete_supplier_invoice),
        )
        // Story 21-5a : annulation (soft) d'un rappel envoyé par erreur — Admin.
        .route(
            "/api/v1/invoices/{id}/reminders/{reminderId}/cancel",
            post(routes::dunning_reminders::cancel_reminder),
        )
        // Story 17-3a : export complet d'installation (.keshbackup, Admin + anti-PAT).
        .route("/api/v1/admin/full-export", get(routes::admin::full_export))
        // Story 17-3c : import complet d'installation (multipart, Admin + anti-PAT).
        // DefaultBodyLimit propre (KESH_ADMIN_IMPORT_MAX_MB / admin_import_max_mib).
        .route(
            "/api/v1/admin/full-import",
            post(routes::admin::full_import).layer(axum::extract::DefaultBodyLimit::max(
                // saturating_mul : évite l'overflow usize sur cible 32-bit
                // (10240 MiB * 1024² > u32::MAX) — review Pass 3.
                (state.config.admin_import_max_mib as usize).saturating_mul(1024 * 1024),
            )),
        )
        // Story 31-1c (#503) : la sauvegarde automatique — réglage et état,
        // « Sauvegarder maintenant », liste et téléchargement des sauvegardes
        // du serveur (Admin ; le téléchargement porte aussi `ensure_not_pat`).
        .route(
            "/api/v1/admin/backup-schedule",
            get(routes::backup_schedule::get_backup_schedule)
                .put(routes::backup_schedule::update_backup_schedule),
        )
        .route(
            "/api/v1/admin/backup-schedule/run",
            post(routes::backup_schedule::run_backup_now),
        )
        // Story 106-1 (#2049) : les fiches de client à corriger (bandeau de
        // l'Administrateur), relues à chaque appel.
        .route(
            "/api/v1/admin/client-number-issues",
            get(routes::client_number_issues::get_client_number_issues),
        )
        .route(
            "/api/v1/admin/backups",
            get(routes::backup_schedule::list_backups),
        )
        .route(
            "/api/v1/admin/backups/{kind}/{name}",
            get(routes::backup_schedule::download_backup),
        )
        // Story v0172-session (0.17.3, CR #891) : la durée d'inactivité de la
        // session, réglée dans Administration → Paramètres (Admin ; un PAT
        // reçoit la couche anti-PAT). Audit `admin.session_settings_updated`.
        .route(
            "/api/v1/admin/session-settings",
            get(routes::session_settings::get_session_settings)
                .put(routes::session_settings::update_session_settings),
        )
        // Story 32-5c (refs #723) : les clés du serveur MCP et ses réglages
        // (Admin ; un PAT reçoit la couche anti-PAT, une clé MCP n'est pas
        // reconnue par `require_auth` — 401). Les deux `GET` ne portent pas
        // `ensure_not_pat` : la couche suffit (C-32-5-17).
        .route(
            "/api/v1/admin/mcp/keys",
            get(routes::mcp_keys::list_mcp_keys).post(routes::mcp_keys::create_mcp_key),
        )
        .route(
            "/api/v1/admin/mcp/keys/{id}",
            delete(routes::mcp_keys::revoke_mcp_key),
        )
        .route(
            "/api/v1/admin/mcp/keys/{id}/send-validation",
            put(routes::mcp_keys::set_mcp_key_send_validation),
        )
        .route(
            "/api/v1/admin/mcp/settings",
            get(routes::mcp_server_settings::get_mcp_server_settings)
                .put(routes::mcp_server_settings::update_mcp_server_settings),
        )
        // Story 32-8b (refs #723) : les envois du serveur MCP à valider — la
        // liste, le détail (contenu compris) et la décision. Admin seulement,
        // par une SESSION : un PAT reçoit la couche anti-PAT, une clé MCP n'est
        // pas reconnue par `require_auth` (401) — l'agent ne peut pas valider
        // son propre envoi (C-32-8-10).
        .route(
            "/api/v1/admin/mcp/sends",
            get(routes::mcp_envois::lister_envois),
        )
        .route(
            "/api/v1/admin/mcp/sends/{id}",
            get(routes::mcp_envois::detail_envoi),
        )
        .route(
            "/api/v1/admin/mcp/sends/{id}/decision",
            post(routes::mcp_envois::decider_envoi),
        )
        // Story 32-10a-iii (refs #723) : les prompts du serveur MCP — liste,
        // détail (historique, textes servis), prompt neuf, version
        // d'administrateur, approbation et refus d'une proposition d'agent,
        // retour au standard. Admin seulement, par une SESSION : aucune clé ne
        // peut approuver (AC-iii7, P22).
        .route(
            "/api/v1/admin/mcp/prompts",
            get(routes::mcp_prompts::lister_prompts).post(routes::mcp_prompts::creer_prompt),
        )
        .route(
            "/api/v1/admin/mcp/prompts/{id}",
            get(routes::mcp_prompts::detail_prompt),
        )
        .route(
            "/api/v1/admin/mcp/prompts/{id}/versions",
            post(routes::mcp_prompts::ajouter_version),
        )
        .route(
            "/api/v1/admin/mcp/prompts/{id}/versions/{numero}/approve",
            post(routes::mcp_prompts::approuver_version),
        )
        .route(
            "/api/v1/admin/mcp/prompts/{id}/versions/{numero}/refuse",
            post(routes::mcp_prompts::refuser_version),
        )
        .route(
            "/api/v1/admin/mcp/prompts/{id}/standard",
            post(routes::mcp_prompts::revenir_au_standard),
        )
        // Story 20-1 : socle templates d'e-mail (Admin-only — pas de lecture
        // Comptable+ v1, seul consommateur = section Admin dédiée 20-2).
        .route(
            "/api/v1/admin/email-templates",
            get(routes::email_templates::list_email_templates),
        )
        .route(
            "/api/v1/admin/email-templates/{template_type}/{language}",
            get(routes::email_templates::get_email_template)
                .put(routes::email_templates::update_email_template)
                .delete(routes::email_templates::restore_email_template_default),
        )
        // Story 20-3b1 : e-mail de contact de la société (Reply-To des
        // e-mails métier). Admin-only, cohérent avec la config templates.
        .route(
            "/api/v1/companies/current/email",
            put(routes::companies::update_company_email),
        )
        // Story 16-3a (#151) : téléphone et site web de la société, rendus sur
        // le PDF de facture. Même routeur Admin-only que la route e-mail
        // ci-dessus — ce sont les mêmes coordonnées d'émetteur.
        .route(
            "/api/v1/companies/current/contact-details",
            put(routes::companies::update_company_contact_details),
        )
        // Story 33-5 (#909) : corriger l'adresse de la société après l'assistant.
        .route(
            "/api/v1/companies/current/address",
            put(routes::companies::update_company_address),
        )
        // Story 37-1 (AC-3) : le réglage multi-devises (mode irréversible et
        // comptes de différence de change). Administrateur en session seul,
        // jamais par une clé d'API, comme les autres `PUT /companies/current/*`.
        .route(
            "/api/v1/companies/current/currency-settings",
            put(routes::companies::update_currency_settings),
        )
        // Story 80-6 (AC-8) : le réglage « Gérer des loyers et des baux », qui montre
        // ou cache un groupe du menu. Administrateur en session seul.
        .route(
            "/api/v1/companies/current/leases-settings",
            put(routes::companies::update_leases_settings),
        )
        // Story v0190-nom-societe (#1097) : corriger le nom de la société, que
        // la QR-facture peut refuser après l'assistant.
        .route(
            "/api/v1/companies/current/name",
            put(routes::companies::update_company_name),
        )
        // Story 96-6 (#1959) : ajouter, corriger ou effacer le numéro IDE de la
        // société (clé `ideNumber` exigée, `null` ou vide efface).
        .route(
            "/api/v1/companies/current/ide",
            put(routes::companies::update_company_ide),
        )
        // Story 14-2 : réouverture d'un exercice clôturé (Admin uniquement +
        // motif obligatoire + audit + garde LIFO). Plus strict que la clôture
        // (Comptable+, comptable_routes) — opération réglementaire sensible.
        .route(
            "/api/v1/fiscal-years/{id}/reopen",
            post(routes::fiscal_years::reopen_fiscal_year),
        )
        // Story 84-4a : ROUVRIR un décompte de TVA déposé. Admin seul, motif
        // obligatoire, fermé aux clés d'API (`ensure_not_pat`) — comme la
        // réouverture d'exercice : rouvrir défait le gel d'une période déposée.
        .route(
            "/api/v1/vat-returns/{id}/reopen",
            post(routes::vat_returns::reopen_vat_return),
        )
        // Story 24-4c (#380) : RECULER ou RETIRER le verrou de période.
        // ⛔ Admin uniquement + motif obligatoire, exactement comme la
        // réouverture d'exercice ci-dessus — et pour la même raison :
        // verrouiller est un geste d'hygiène, DÉVERROUILLER DÉFAIT UNE
        // GARANTIE. La pose, elle, vit dans `comptable_routes`.
        .route(
            "/api/v1/companies/current/books-lock/release",
            post(routes::companies::unlock_company_books),
        )
        // Story 88-1a : RECULER ou RETIRER le gel d'un compte. Admin seul,
        // motif obligatoire, fermée aux clés — comme la levée du verrou de
        // période ci-dessus. La pose vit dans `comptable_routes`.
        .route(
            "/api/v1/accounts/{id}/freeze/release",
            post(routes::accounts::unfreeze_account),
        )
        // Story 25-1a (#377) : RÉINITIALISER les données de démonstration.
        // ⛔ **Déplacée depuis `authenticated_routes`** — elle y vivait sans
        // `require_admin_role`, donc atteignable par TOUT rôle authentifié.
        //
        // Ses gardes étaient des ÉTATS, pas des droits : `step_completed >= 7`,
        // `!is_demo && > 2`, le drapeau `KESH_PRODUCTION_RESET`. *Un état se
        // contourne en amenant le système dans l'état voulu ; un droit, non.*
        //
        // Elle efface `audit_log` (`kesh-seed`) — c'était le second des trois
        // chemins par lesquels la piste de contrôle se perdait — et, depuis la
        // Story 15-7b2 (#434), y INSCRIT son geste (`installation.reset`), en
        // une transaction qui porte les trois gardes sous son verrou.
        .route("/api/v1/onboarding/reset", post(routes::onboarding::reset))
        // Story 113-1 (#2072) : les dix étapes de l'assistant de configuration
        // rejoignent la remise à zéro. Garde de droit, et non plus seulement
        // d'état : Administrateur en session seul, fermées à toute clé d'API
        // (décision de Guy du 2026-12-23). `GET /onboarding/state` reste dans
        // `authenticated_routes`.
        .route(
            "/api/v1/onboarding/language",
            post(routes::onboarding::set_language),
        )
        .route(
            "/api/v1/onboarding/mode",
            post(routes::onboarding::set_mode),
        )
        .route(
            "/api/v1/onboarding/seed-demo",
            post(routes::onboarding::seed_demo),
        )
        .route(
            "/api/v1/onboarding/start-production",
            post(routes::onboarding::start_production),
        )
        .route(
            "/api/v1/onboarding/org-type",
            post(routes::onboarding::set_org_type),
        )
        .route(
            "/api/v1/onboarding/accounting-language",
            post(routes::onboarding::set_accounting_language),
        )
        .route(
            "/api/v1/onboarding/coordinates",
            post(routes::onboarding::set_coordinates),
        )
        .route(
            "/api/v1/onboarding/bank-account",
            post(routes::onboarding::set_bank_account),
        )
        .route(
            "/api/v1/onboarding/skip-bank",
            post(routes::onboarding::skip_bank),
        )
        .route(
            "/api/v1/onboarding/finalize",
            post(routes::onboarding::finalize),
        )
        // Story 25-6-b (#387, arbitrage 7) : REFIGER le PDF d'une facture dont
        // le fichier a disparu. Admin uniquement, refusé aux clés d'API : le
        // geste remplace définitivement la référence au document d'origine.
        .route(
            "/api/v1/invoices/{id}/pdf/refreeze",
            post(routes::invoice_pdf::refreeze_invoice_pdf),
        )
        // Story 64-1 (#1712) : le mode d'interface (Guidé/Expert) est un réglage de
        // l'INSTALLATION (table mono-ligne `onboarding_state`), qui s'impose à tous
        // les utilisateurs : qui administre l'installation le règle, ni un rôle de
        // lecture, ni une clé d'API. Le mode n'ouvre aucun droit (présentation seule).
        .route("/api/v1/profile/mode", put(routes::profile::set_mode))
        // Story 66-1a (#1771, D1, D2) : l'e-mail d'essai. Administrateur seul, refusé
        // aux clés d'API : il éprouve le transport des factures et ses secrets.
        .route(
            "/api/v1/admin/email-test",
            post(routes::email_test::send_test_email),
        )
        // Story 70-1c (#1832, DP18, F1) : retirer un prix daté de l'historique d'un
        // article est réservé à l'Administrateur connecté, clé d'API exclue. Même chemin
        // que le `PUT` de remplacement (`comptable_routes`, Story 70-1b-4), méthode
        // disjointe : les deux MethodRouter fusionnent, chacun gardant ses gardes.
        .route(
            "/api/v1/products/{id}/prices/{price_id}",
            delete(routes::products::remove_product_price),
        )
        // Story 89-1 (#1873, #1913, M-4, M-5) : libérer une facture d'un lot
        // téléchargé ou confirmé, annuler un lot téléchargé. Administrateur en
        // session seul : l'attestation (« vérifié dans mon e-banking ») ne se
        // délègue pas à une clé d'API.
        .route(
            "/api/v1/payment-batches/{id}/items/{supplier_invoice_id}/release",
            post(routes::payment_batches::release_payment_batch_item),
        )
        .route(
            "/api/v1/payment-batches/{id}/cancel-declared",
            post(routes::payment_batches::cancel_payment_batch_declared),
        )
        // ⚠️⚠️ TOUTE ROUTE S'AJOUTE AU-DESSUS DE CETTE LIGNE. ⚠️⚠️
        //
        // `route_layer` n'enveloppe que les routes DÉJÀ enregistrées au moment
        // où il est appelé (axum `routing/path_router.rs`, `self.routes.into_iter()`).
        // Une route chaînée après — ici, ou par une réaffectation
        // `admin_routes = admin_routes.route(...)` écrite plus loin dans ce
        // fichier — COMPILE, ne panique pas, et échappe aux DEUX couches : ni
        // RBAC, ni anti-PAT. Elle ne garderait que `require_auth`, c'est-à-dire
        // l'authentification sans l'autorisation.
        //
        // Le test `admin_pat_denied_e2e` l'interdit par deux assertions de
        // source, dans le bloc et sur le fichier entier (Story 22-4a, #167).
        .route_layer(axum::middleware::from_fn(
            crate::middleware::rbac::require_admin_role,
        ))
        // Story 22-4a (#167) — un PAT n'atteint aucune route d'administration.
        // Posée APRÈS le RBAC, donc extérieure à lui, donc elle répond la
        // première : le code est `API_KEY_ADMIN_FORBIDDEN` même pour un PAT
        // créé par un Comptable (décision D6).
        .route_layer(axum::middleware::from_fn(
            crate::middleware::rbac::require_not_pat,
        ));
    // KESH-ADMIN-ROUTES-END

    // Routes comptable+ (Admin + Comptable) : modification du plan comptable,
    // saisie d'écritures en partie double
    let comptable_routes = Router::new()
        .route("/api/v1/accounts", post(routes::accounts::create_account))
        // Story 46-5a — créer des groupes et y ranger des comptes, tout ou
        // rien. Administrateur et Comptable ; fermée à toute clé d'API (le
        // handler refuse une clé `read-write`, `API_KEY_OPERATION_FORBIDDEN`).
        .route(
            "/api/v1/accounts/groups",
            post(routes::accounts::apply_groups),
        )
        // Story 82-3a — les codes TVA par défaut proposés (lecture, ouverte à
        // toute clé) et leur pose en lot (`{ accepted, failed }`, fermée à
        // toute clé : le handler refuse une clé `read-write`).
        .route(
            "/api/v1/accounts/vat-defaults/proposals",
            get(routes::accounts::list_vat_default_proposals),
        )
        .route(
            "/api/v1/accounts/vat-defaults",
            post(routes::accounts::apply_vat_defaults),
        )
        .route(
            "/api/v1/accounts/{id}",
            put(routes::accounts::update_account),
        )
        .route(
            "/api/v1/accounts/{id}/archive",
            put(routes::accounts::archive_account),
        )
        // Story 14-3a (#269) — réactivation d'un compte archivé.
        .route(
            "/api/v1/accounts/{id}/reactivate",
            put(routes::accounts::reactivate_account),
        )
        // Story 88-1a — POSER ou AVANCER le gel d'un compte (Admin + Comptable,
        // clé `read-write` admise, comme `books-lock`). La levée est Admin seule.
        .route(
            "/api/v1/accounts/{id}/freeze",
            post(routes::accounts::freeze_account),
        )
        // Story 37-2 (AC-5) — récupérer les cours d'un mois ou d'un jour
        // (Administrateur ou Comptable ; société multi-devises).
        .route(
            "/api/v1/exchange-rates/fetch",
            post(routes::exchange_rates::fetch_rates),
        )
        // Story 37-2 (AC-5) — cours retenus par la société : saisie, ↑,
        // corrections de l'AFC à annoncer et leur acquittement.
        .route(
            "/api/v1/exchange-rates/rates",
            put(routes::exchange_rates::put_rate),
        )
        .route(
            "/api/v1/exchange-rates/rates/reset",
            post(routes::exchange_rates::reset_rate),
        )
        .route(
            "/api/v1/exchange-rates/notices",
            get(routes::exchange_rates::list_notices),
        )
        .route(
            "/api/v1/exchange-rates/notices/acknowledge",
            post(routes::exchange_rates::acknowledge_notices),
        )
        .route(
            "/api/v1/journal-entries",
            post(routes::journal_entries::create_journal_entry),
        )
        // Story 82-1a (#396) — l'assistant de TVA : propose les lignes codées
        // d'un achat ou d'une vente, sans rien écrire. Mêmes rôles que la
        // création d'une écriture (Admin + Comptable ; clé d'API `read-write`,
        // une clé `read` arrêtée en amont comme sur tout `POST`).
        .route(
            "/api/v1/journal-entries/vat-assistant",
            post(routes::journal_entries::vat_assistant),
        )
        // Story 37-3b (AC-2 bis) — conversion entre deux devises : deux
        // écritures par le compte de conversion. Mêmes rôles que la création
        // d'une écriture (Admin + Comptable ; clé d'API `read-write`).
        .route(
            "/api/v1/journal-entries/conversions",
            post(routes::journal_entries::create_conversion),
        )
        .route(
            "/api/v1/journal-entries/{id}",
            put(routes::journal_entries::update_journal_entry)
                .delete(routes::journal_entries::delete_journal_entry),
        )
        // Story 87-3a (AC-7) — la confirmation de la transition convenu ↔ reçu
        // (Admin + Comptable ; clé `read-write`) ; la lecture est dans
        // `authenticated_routes`, même chemin, méthode disjointe.
        .route(
            "/api/v1/vat-transitions/{year}",
            post(routes::vat_mode_transitions::post_vat_transition),
        )
        // Story 41-4a (#235) — joindre un fichier à une écriture (multipart),
        // le rattacher, l'effacer : Admin + Comptable, clé `read-write`. Limite
        // propre à la route : la pièce et son enveloppe multipart. Les lectures
        // sont aux `authenticated_routes`, au même nom de paramètre.
        .route(
            "/api/v1/journal-entries/{id}/documents",
            post(routes::journal_entry_documents::post_document).layer(
                axum::extract::DefaultBodyLimit::max(
                    routes::journal_entry_documents::MAX_BYTES
                        + routes::journal_entry_documents::ENVELOPE_BYTES,
                ),
            ),
        )
        .route(
            "/api/v1/journal-entry-documents/{doc_id}/attach",
            post(routes::journal_entry_documents::attach_document),
        )
        .route(
            "/api/v1/journal-entry-documents/{doc_id}",
            delete(routes::journal_entry_documents::delete_document),
        )
        // Story 84-3a — les décomptes de TVA déposés : le brouillon, le dépôt et
        // la suppression d'un brouillon (Admin + Comptable ; clé `read-write`).
        // Mêmes chemins que les lectures (`authenticated_routes`) : méthodes
        // disjointes, fusionnées au merge sans conflit.
        .route(
            "/api/v1/vat-returns",
            post(routes::vat_returns::create_vat_return),
        )
        .route(
            "/api/v1/vat-returns/{id}/file",
            post(routes::vat_returns::file_vat_return),
        )
        // Story 84-4a : le brouillon rectificatif d'une version rouverte.
        .route(
            "/api/v1/vat-returns/{id}/corrections",
            post(routes::vat_returns::create_vat_return_correction),
        )
        .route(
            "/api/v1/vat-returns/{id}",
            delete(routes::vat_returns::delete_vat_return),
        )
        // Story tva4b-1 : comptabiliser un décompte déposé, et annuler la
        // comptabilisation (Admin + Comptable, clé `read-write`) ; la lecture
        // (`GET`, tous rôles) est aux `authenticated_routes`.
        .route(
            "/api/v1/vat-returns/{id}/settlement",
            post(routes::vat_returns::settle_vat_return)
                .delete(routes::vat_returns::cancel_vat_return_settlement),
        )
        // Story tva4b-3 : la référence RF et le montant à payer d'un décompte
        // déposé (Admin + Comptable, clé `read-write`), et leur proposition lue
        // du PDF du portail (mêmes rôles, clés `read` admises : lecture).
        .route(
            "/api/v1/vat-returns/{id}/payment",
            put(routes::vat_returns::set_vat_return_payment),
        )
        .route(
            "/api/v1/vat-returns/{id}/payment/proposal",
            get(routes::vat_returns::get_vat_return_payment_proposal),
        )
        // Story 87-5a : saisir, modifier, supprimer un acompte du décompte
        // annuel (Admin + Comptable, clé `read-write`). La lecture est aux
        // `authenticated_routes`.
        .route(
            "/api/v1/vat-instalments",
            post(routes::vat_instalments::create_vat_instalment),
        )
        .route(
            "/api/v1/vat-instalments/{id}",
            put(routes::vat_instalments::update_vat_instalment)
                .delete(routes::vat_instalments::delete_vat_instalment),
        )
        // Story 84-6a : joindre une pièce à un décompte déposé (multipart ;
        // Admin + Comptable, clé `read-write`). Limite propre : la pièce
        // (`VAT_DOCUMENT_MAX_BYTES`) et son enveloppe multipart. Aucune route
        // de suppression : une pièce se conserve (art. 70 LTVA), un `DELETE`
        // rend 405. Les lectures sont aux `authenticated_routes`.
        .route(
            "/api/v1/vat-returns/{id}/documents",
            post(routes::vat_return_documents::post_document).layer(
                axum::extract::DefaultBodyLimit::max(
                    routes::vat_return_documents::VAT_DOCUMENT_MAX_BYTES
                        + routes::vat_return_documents::VAT_DOCUMENT_ENVELOPE_BYTES,
                ),
            ),
        )
        // Story 24-4c (#380) : POSER ou AVANCER le verrou de période.
        // ⛔ Admin + Comptable : verrouiller doit pouvoir se faire souvent et
        // sans cérémonie. La levée est Admin-only (cf. `admin` ci-dessus).
        .route(
            "/api/v1/companies/current/books-lock",
            post(routes::companies::lock_company_books),
        )
        // Story 24-4a (#380) — contre-passation. ⛔ Sous `comptable_routes` comme
        // create/update/delete : Consultation ne contre-passe pas.
        .route(
            "/api/v1/journal-entries/{id}/reverse",
            post(routes::journal_entries::reverse_journal_entry),
        )
        // Story 82-2a — le geste « attributs de ligne » (code TVA, rôle,
        // groupe, base, compte analytique, libellé), lignes mises à jour en
        // place. Même rang que le `PUT` : Admin et Comptable ; clé `read-write`.
        .route(
            "/api/v1/journal-entries/{id}/line-attributes",
            patch(routes::journal_entries::patch_line_attributes),
        )
        // Story 82-3b — le recodage des lignes sans code TVA : la liste
        // (lecture, ouverte aux clés `read` d'un Administrateur ou d'un
        // Comptable) et le lot (`{ accepted, failed }`, clés `read-write`).
        .route(
            "/api/v1/vat-recoding/lines",
            get(routes::vat_recoding::list_recoding_lines),
        )
        .route(
            "/api/v1/vat-recoding/apply",
            post(routes::vat_recoding::apply_recoding),
        )
        // Story 82-4a — l'appariement des lignes de TVA sans code : la liste
        // (lecture, clés `read` admises) et le lot (clés `read-write`).
        .route(
            "/api/v1/vat-recoding/pairings",
            get(routes::vat_recoding::list_pairings),
        )
        .route(
            "/api/v1/vat-recoding/pairings/apply",
            post(routes::vat_recoding::apply_pairings),
        )
        // Story 29-1b (#232) — contre-passation au premier jour de l'exercice
        // suivant (transitoires). Même rang que `/reverse` : Admin et Comptable.
        .route(
            "/api/v1/journal-entries/{id}/reverse-at-next-fiscal-year-start",
            post(routes::journal_entries::reverse_journal_entry_at_next_fiscal_year_start),
        )
        // Story 15-1a-i (#518) — lettrage manuel : poser et retirer la marque.
        // ⛔ Sous `comptable_routes`, AVANT son `route_layer` : Consultation ne
        // lettre ni ne délettre (403). La lecture est en `authenticated_routes`.
        .route(
            "/api/v1/letterings",
            post(routes::letterings::create_lettering),
        )
        .route(
            "/api/v1/letterings/{key}",
            delete(routes::letterings::delete_lettering),
        )
        // Story 14-4 : bilan d'ouverture (soldes de départ) — Comptable+.
        // Le GET /status est ici aussi (PAS authenticated_routes qui
        // laisserait passer Consultation, P1-M2-ECH).
        .route(
            "/api/v1/opening-balances",
            post(routes::opening_balances::generate_opening_balances),
        )
        .route(
            "/api/v1/opening-balances/status",
            get(routes::opening_balances::opening_balances_status),
        )
        // Story 25-7 (#445) : compléter un compte de bilan oublié à l'ouverture.
        .route(
            "/api/v1/opening-balances/complete",
            post(routes::opening_balances::complete_opening_balances),
        )
        // Story 4.1 : mutations carnet d'adresses
        .route("/api/v1/contacts", post(routes::contacts::create_contact))
        .route(
            "/api/v1/contacts/{id}",
            put(routes::contacts::update_contact),
        )
        .route(
            "/api/v1/contacts/{id}/archive",
            put(routes::contacts::archive_contact),
        )
        .route(
            "/api/v1/contacts/{id}/reactivate",
            put(routes::contacts::reactivate_contact),
        )
        // #213 : personnes de contact d'une entreprise (CRM, informatif).
        .route(
            "/api/v1/contacts/{id}/persons",
            post(routes::contact_persons::create_person),
        )
        .route(
            "/api/v1/contact-persons/{id}",
            put(routes::contact_persons::update_person)
                .delete(routes::contact_persons::delete_person),
        )
        // Story 4.2 : mutations catalogue produits
        .route("/api/v1/products", post(routes::products::create_product))
        .route(
            "/api/v1/products/{id}",
            put(routes::products::update_product),
        )
        .route(
            "/api/v1/products/{id}/archive",
            put(routes::products::archive_product),
        )
        // Story 80-1a (#223) : écritures de la fiche de bail (Comptable+).
        .route("/api/v1/leases", post(routes::leases::create_lease))
        .route("/api/v1/leases/{id}", put(routes::leases::update_lease))
        .route(
            "/api/v1/leases/{id}/archive",
            put(routes::leases::archive_lease),
        )
        .route(
            "/api/v1/leases/{id}/reactivate",
            put(routes::leases::reactivate_lease),
        )
        // Story 80-5a (#223) : les factures de loyer d'un mois (Comptable+).
        .route(
            "/api/v1/leases/invoices/prepare",
            post(routes::lease_invoices::prepare_rent_invoices),
        )
        .route(
            "/api/v1/leases/invoices/validate",
            post(routes::lease_invoices::validate_rent_invoices),
        )
        // Story 80-4a (#223) : écritures des immeubles et de leurs objets
        // (Comptable+), effacement compris.
        .route(
            "/api/v1/buildings",
            post(routes::buildings::create_building),
        )
        .route(
            "/api/v1/buildings/{id}",
            put(routes::buildings::update_building).delete(routes::buildings::delete_building),
        )
        .route(
            "/api/v1/buildings/{id}/archive",
            put(routes::buildings::archive_building),
        )
        .route(
            "/api/v1/buildings/{id}/reactivate",
            put(routes::buildings::reactivate_building),
        )
        .route(
            "/api/v1/buildings/{id}/units",
            post(routes::buildings::create_unit),
        )
        .route(
            "/api/v1/building-units/{id}",
            put(routes::buildings::update_unit).delete(routes::buildings::delete_unit),
        )
        .route(
            "/api/v1/building-units/{id}/archive",
            put(routes::buildings::archive_unit),
        )
        .route(
            "/api/v1/building-units/{id}/reactivate",
            put(routes::buildings::reactivate_unit),
        )
        // Story 70-1a (#1832, F4) : ajout d'un prix daté. Story 70-1c (DP18) : une date
        // passée est refusée à qui n'est pas un administrateur connecté ; le retrait,
        // lui, est une route d'administration (`admin_routes`, ci-dessus).
        .route(
            "/api/v1/products/{id}/prices",
            post(routes::products::add_product_price),
        )
        // Story 70-1b-4 (#1832, G1) : remplacer le prix daté d'aujourd'hui, ouvert au
        // comptable et aux clés `read-write` ; toute autre entrée est refusée au dépôt.
        .route(
            "/api/v1/products/{id}/prices/{price_id}",
            put(routes::products::replace_product_price),
        )
        // Story 5.1 : mutations factures brouillon (PUT Comptable+).
        // #219, restreint par #440 : le DELETE d'une facture — **brouillon
        // seulement** désormais — est réservé Admin. L'asymétrie est voulue :
        // dévaliser est réversible et ouvert au Comptable, effacer ne l'est pas.
        // Enregistré dans `admin_routes` (même path, méthode disjointe,
        // mergé sans conflit, cf. pattern vat-rates GET/POST).
        .route("/api/v1/invoices", post(routes::invoices::create_invoice))
        .route(
            "/api/v1/invoices/{id}",
            put(routes::invoices::update_invoice),
        )
        // Story 12.1 : création d'avoir (create+issue atomique, Comptable+)
        .route(
            "/api/v1/credit-notes",
            post(routes::credit_notes::create_credit_note),
        )
        // Story 12.2 : factures fournisseurs — mutations (Comptable+)
        .route(
            "/api/v1/supplier-invoices",
            post(routes::supplier_invoices::create_supplier_invoice),
        )
        // Story v017-4a (#849) : modifier un brouillon (PUT), le valider, le
        // dévalider — Comptable+, clés `read-write` admises.
        .route(
            "/api/v1/supplier-invoices/{id}",
            put(routes::supplier_invoices::update_supplier_invoice),
        )
        .route(
            "/api/v1/supplier-invoices/{id}/validate",
            post(routes::supplier_invoices::validate_supplier_invoice),
        )
        .route(
            "/api/v1/supplier-invoices/{id}/unvalidate",
            post(routes::supplier_invoices::unvalidate_supplier_invoice),
        )
        .route(
            "/api/v1/supplier-invoices/{id}/pay",
            post(routes::supplier_invoices::pay_supplier_invoice),
        )
        .route(
            "/api/v1/supplier-invoices/{id}/cancel",
            post(routes::supplier_invoices::cancel_supplier_invoice),
        )
        // Story 25-3-a-2 (#414) : annuler le RÈGLEMENT (paid → open), par
        // contre-passation — distinct de l'annulation de la facture ci-dessus.
        .route(
            "/api/v1/supplier-invoices/{id}/settlement/cancel",
            post(routes::supplier_invoices::cancel_supplier_invoice_settlement),
        )
        // Story 12.4 : scan QR-facture → pré-remplissage (Comptable+, lecture seule).
        .route(
            "/api/v1/supplier-invoices/scan-qr",
            post(routes::supplier_invoices::scan_qr_supplier_invoice),
        )
        // Story 12.5c : import répertoire de factures (#194) — Comptable+.
        .route(
            "/api/v1/inbox-import",
            post(routes::imported_supplier_invoices::post_inbox_import),
        )
        .route(
            "/api/v1/imported-supplier-invoices",
            get(routes::imported_supplier_invoices::list_imported),
        )
        // Story 73-1b (#1404) : un document par identifiant (lecture, Comptable+).
        .route(
            "/api/v1/imported-supplier-invoices/{id}",
            get(routes::imported_supplier_invoices::get_imported),
        )
        .route(
            "/api/v1/imported-supplier-invoices/{id}/complete",
            post(routes::imported_supplier_invoices::complete_import),
        )
        .route(
            "/api/v1/imported-supplier-invoices/{id}/discard",
            post(routes::imported_supplier_invoices::discard_import),
        )
        .route(
            "/api/v1/imported-supplier-invoices/{id}/source-document",
            get(routes::imported_supplier_invoices::get_imported_source_document),
        )
        // Story 30-2b (AC14) : fournisseurs proposés par l'IBAN du document —
        // lecture, Comptable+ comme le reste du dossier d'import.
        .route(
            "/api/v1/imported-supplier-invoices/{id}/supplier-candidates",
            get(routes::imported_supplier_invoices::get_supplier_candidates),
        )
        // Story 30-2c (AC19, AC24) : joindre un document à traiter à une facture
        // existante, le détacher — Comptable+, clés `read-write` comme la
        // complétion. La LECTURE du document d'une facture est montée parmi les
        // lectures (AC22, C-30-2-14).
        .route(
            "/api/v1/supplier-invoices/{id}/source-document",
            post(routes::imported_supplier_invoices::attach_source_document)
                .delete(routes::imported_supplier_invoices::detach_source_document),
        )
        // Story 12.3 : lots de paiement pain.001 — mutations (Comptable+)
        .route(
            "/api/v1/payment-batches",
            post(routes::payment_batches::create_payment_batch),
        )
        .route(
            "/api/v1/payment-batches/{id}/confirm",
            post(routes::payment_batches::confirm_payment_batch),
        )
        .route(
            "/api/v1/payment-batches/{id}/cancel",
            post(routes::payment_batches::cancel_payment_batch),
        )
        // Story 5.2 : validation facture draft → validated
        .route(
            "/api/v1/invoices/{id}/validate",
            post(routes::invoices::validate_invoice_handler),
        )
        // Story 25-2-b-1 (#440) — la dévalidation, au même endroit que la
        // validation : Administrateur ET Comptable, clés API admises.
        .route(
            "/api/v1/invoices/{id}/unvalidate",
            post(routes::invoices::unvalidate_invoice_handler),
        )
        // Story 115-1 (#1609) — le PDF d'origine d'une facture émise hors de
        // Kesh (multipart) : Admin + Comptable, clé `read-write`. La limite de
        // corps est celle d'une pièce jointe à une écriture.
        .route(
            "/api/v1/invoices/{id}/original-pdf",
            put(routes::invoice_original_pdf::put_original_pdf).layer(
                axum::extract::DefaultBodyLimit::max(
                    routes::journal_entry_documents::MAX_BYTES
                        + routes::journal_entry_documents::ENVELOPE_BYTES,
                ),
            ),
        )
        // Story 5.4 : marquage manuel paiement + export CSV échéancier
        // (Comptable+ — review pass 1 G2 B / B2).
        .route(
            "/api/v1/invoices/due-dates/export.csv",
            get(routes::invoices::export_due_dates_csv_handler),
        )
        // Story 21-7 : export CSV de la balance âgée — Comptable+ (D24, anti-
        // exfiltration débiteurs, symétrique de l'export échéancier ci-dessus).
        // La VUE JSON reste tous rôles dans `authenticated_routes`.
        .route(
            "/api/v1/reports/aged-receivables/export",
            get(routes::reports::export_aged_receivables),
        )
        // Story 24-3 (#372) — « enregistrer un règlement » REMPLACE `mark-paid`
        // et `unmark-paid`, tous deux supprimés.
        //
        // ⚠️ Un marquage qui n'écrivait rien s'annulait gratuitement ; un
        // règlement qui produit son écriture s'annule par CONTRE-PASSATION —
        // route ci-dessous (Story 25-3-a-1, #414).
        .route(
            "/api/v1/invoices/{id}/settlements",
            post(routes::invoices::settle_invoice_handler),
        )
        .route(
            "/api/v1/invoices/{id}/settlements/{settlement_id}/cancel",
            post(routes::invoices::cancel_invoice_settlement_handler),
        )
        // Story 25-4-d2a (#384, #490) — solder le reste (Comptable+).
        .route(
            "/api/v1/invoices/{id}/write-off",
            post(routes::invoices::write_off_invoice_handler),
        )
        // Story 36-16a (#1167) — changer le compte analytique d'une facture et
        // de toutes ses écritures, quel que soit son statut (Comptable+, clés
        // `read-write` ; période close : Administrateur en session seulement).
        .route(
            "/api/v1/invoices/{id}/reassign-project",
            post(routes::invoices::reassign_project_handler),
        )
        // Story 21-5a — rappels débiteurs (Comptable+) : liste à rappeler groupée
        // par contact, suspension/reprise par facture, enregistrement d'un rappel manuel.
        .route(
            "/api/v1/dunning/reminders",
            get(routes::dunning_reminders::list_reminders),
        )
        .route(
            "/api/v1/invoices/{id}/dunning-pause",
            put(routes::dunning_reminders::pause_dunning),
        )
        .route(
            "/api/v1/invoices/{id}/dunning-resume",
            put(routes::dunning_reminders::resume_dunning),
        )
        .route(
            "/api/v1/invoices/{id}/reminders/manual",
            post(routes::dunning_reminders::record_manual_reminder),
        )
        // Story 21-5b — envoi de rappels par e-mail (Comptable+) : preview, unitaire, lot.
        .route(
            "/api/v1/invoices/{id}/reminder-preview",
            get(routes::invoice_email::preview_reminder_email),
        )
        .route(
            "/api/v1/invoices/{id}/reminders/send",
            post(routes::invoice_email::send_reminder),
        )
        .route(
            "/api/v1/dunning/reminders/send-batch",
            post(routes::invoice_email::send_reminder_batch),
        )
        // Story 20-3b1 — envoi de facture par e-mail (preview + send,
        // destinataire verrouillé contacts.email, rate-limité, gate SMTP 412).
        .route(
            "/api/v1/invoices/{id}/email-preview",
            get(routes::invoice_email::preview_invoice_email),
        )
        .route(
            "/api/v1/invoices/{id}/send-email",
            post(routes::invoice_email::send_invoice_email),
        )
        // Story 3.7 : mutations exercices comptables
        .route(
            "/api/v1/fiscal-years",
            post(routes::fiscal_years::create_fiscal_year),
        )
        .route(
            "/api/v1/fiscal-years/{id}",
            put(routes::fiscal_years::update_fiscal_year),
        )
        .route(
            "/api/v1/fiscal-years/{id}/close",
            post(routes::fiscal_years::close_fiscal_year),
        )
        // Story 37-2 (AC-5, U4) — genres des cours d'ouverture et de clôture.
        .route(
            "/api/v1/fiscal-years/{id}/rate-kinds",
            put(routes::fiscal_years::update_rate_kinds),
        )
        // Story 37-5 (AC-1, AC-2, AC-5) — réévaluation de fin d'exercice :
        // aperçu (POST, n'écrit rien — Consultation 403 comme tout POST) et
        // passation. Clés d'API admises, comme la clôture.
        .route(
            "/api/v1/fiscal-years/{id}/fx-revaluation/preview",
            post(routes::fx_revaluation::preview_revaluation),
        )
        .route(
            "/api/v1/fiscal-years/{id}/fx-revaluation",
            post(routes::fx_revaluation::post_revaluation),
        )
        // Story 8-1b : import bancaire CAMT.053 (Comptable+ uniquement
        // pour les mutations — POST preview + POST create).
        // DefaultBodyLimit appliqué localement pour ces deux endpoints
        // multipart (cf. KESH_BANK_IMPORT_MAX_MB / config.bank_import_max_mib).
        // Story 27-1 : suppression d'un import non rapproché (Comptable+) ;
        // le GET du même chemin reste dans `authenticated_routes`.
        .route(
            "/api/v1/bank-imports/preview",
            post(routes::bank_imports::preview).layer(axum::extract::DefaultBodyLimit::max(
                (state.config.bank_import_max_mib as usize) * 1024 * 1024,
            )),
        )
        .route(
            "/api/v1/bank-imports",
            post(routes::bank_imports::create).layer(axum::extract::DefaultBodyLimit::max(
                (state.config.bank_import_max_mib as usize) * 1024 * 1024,
            )),
        )
        .route(
            "/api/v1/bank-imports/{id}",
            delete(routes::bank_imports::delete),
        )
        // Story 38-11b (Epic 38) : import du CSV PayPal d'un compte PayPal,
        // ventilé par devise (Comptable+, clés `read-write` comme l'import
        // bancaire ; même limite de taille).
        .route(
            "/api/v1/paypal-imports",
            post(routes::paypal_imports::create).layer(axum::extract::DefaultBodyLimit::max(
                (state.config.bank_import_max_mib as usize) * 1024 * 1024,
            )),
        )
        // Story 39-11b (Epic 39) : import d'un ou plusieurs relevés CSV d'un
        // compte Wise, un fichier par devise (Comptable+, clés `read-write`
        // comme l'import bancaire ; même limite de taille, pour le corps entier).
        .route(
            "/api/v1/wise-imports",
            post(routes::wise_imports::create).layer(axum::extract::DefaultBodyLimit::max(
                (state.config.bank_import_max_mib as usize) * 1024 * 1024,
            )),
        )
        // Story 40-7b (Epic 40) : import du rapport Stripe « Itemized payout
        // reconciliation » d'un compte Stripe, ventilé par devise (mêmes
        // droits et même limite que l'import PayPal).
        .route(
            "/api/v1/stripe-imports",
            post(routes::stripe_imports::create).layer(axum::extract::DefaultBodyLimit::max(
                (state.config.bank_import_max_mib as usize) * 1024 * 1024,
            )),
        )
        // Story 38-12a (Epic 38, phase 2) : téléchargement des transactions
        // d'un compte PayPal par l'API (Comptable+, sessions seules : une clé
        // d'API est refusée dans le gestionnaire).
        .route(
            "/api/v1/paypal-downloads",
            post(routes::paypal_downloads::create),
        )
        .route(
            "/api/v1/paypal-downloads/{job_id}",
            get(routes::paypal_downloads::show),
        )
        // Story 40-8b (Epic 40, phase 2) : téléchargement des versements d'un
        // compte Stripe par l'API (mêmes droits que PayPal : Comptable+,
        // sessions seules, la clé d'API refusée dans le gestionnaire).
        .route(
            "/api/v1/stripe-downloads",
            post(routes::stripe_downloads::create),
        )
        .route(
            "/api/v1/stripe-downloads/{job_id}",
            get(routes::stripe_downloads::show),
        )
        // Story 38-11c2 (Epic 38) : revue et acceptation PayPal, sur le moteur
        // commun aux prestataires (Comptable+ ; revue en lecture pour toute
        // clé, acceptation pour les clés `read-write`, rejouée sur
        // interblocage).
        .route("/api/v1/paypal/review", get(routes::paypal::review))
        .route(
            "/api/v1/paypal/accept",
            post(routes::paypal::accept_proposals),
        )
        // Story 39-11c (Epic 39) : revue et acceptation Wise, sur le même
        // moteur (mêmes rôles et clés ; acceptation rejouée sur interblocage).
        .route("/api/v1/wise/review", get(routes::wise::review))
        .route("/api/v1/wise/accept", post(routes::wise::accept_proposals))
        // Story 40-7c (Epic 40) : revue et acceptation Stripe, sur le même
        // moteur (mêmes droits ; propositions `link_entry`, `fee`, `payout`).
        .route("/api/v1/stripe/review", get(routes::stripe::review))
        .route(
            "/api/v1/stripe/accept",
            post(routes::stripe::accept_proposals),
        )
        // Story v016-2a (#816) : saisir un relevé à la main (Comptable+, clés
        // `read-write` comme l'import). Corps JSON borné par une limite PROPRE,
        // indépendante de `KESH_BANK_IMPORT_MAX_MB` (revue de code P1, E1) :
        // 500 lignes pleines approchent 2,1 Mo, la limite est de 3 Mio.
        .route(
            "/api/v1/bank-imports/manual/preview",
            post(routes::bank_statements_manual::preview).layer(
                axum::extract::DefaultBodyLimit::max(
                    routes::bank_statements_manual::MANUAL_STATEMENT_BODY_LIMIT_BYTES,
                ),
            ),
        )
        .route(
            "/api/v1/bank-imports/manual",
            post(routes::bank_statements_manual::create).layer(
                axum::extract::DefaultBodyLimit::max(
                    routes::bank_statements_manual::MANUAL_STATEMENT_BODY_LIMIT_BYTES,
                ),
            ),
        )
        // Story 8-2 : write profils CSV (Comptable+).
        .route("/api/v1/bank-profiles", post(routes::bank_profiles::create))
        .route(
            "/api/v1/bank-profiles/{id}",
            axum::routing::put(routes::bank_profiles::update).delete(routes::bank_profiles::delete),
        )
        // Story 8-4 : routes réconciliation (Comptable+, FR44).
        .route(
            "/api/v1/reconciliation/proposals",
            get(routes::reconciliation::get_proposals),
        )
        .route(
            "/api/v1/reconciliation/accept",
            post(routes::reconciliation::post_accept),
        )
        .route(
            "/api/v1/reconciliation/reject",
            post(routes::reconciliation::post_reject),
        )
        // Story 8-5a-base : route réconciliation manuelle (Comptable+, FR45).
        .route(
            "/api/v1/reconciliation/manual",
            post(routes::reconciliation::post_manual),
        )
        // Story 8-5a-bis : route éclatement de transaction (Comptable+, FR48).
        .route(
            "/api/v1/reconciliation/split",
            post(routes::reconciliation::post_split),
        )
        // Story 25-3-b (#418) : annuler un rapprochement (Comptable+, clés API
        // d'écriture admises). La lecture calcule, pour UNE transaction, ce qui
        // empêche d'annuler — au clic, pas dans le détail d'un import.
        .route(
            "/api/v1/reconciliation/transactions/{id}",
            get(routes::reconciliation::get_reconciliation_transaction),
        )
        .route(
            "/api/v1/reconciliation/transactions/{id}/cancel",
            post(routes::reconciliation::post_cancel_reconciliation),
        )
        // Story 28-5a (#526) : annuler le rejet d'une transaction (Comptable+,
        // clés API d'écriture admises, comme `/reject` et `…/cancel`).
        .route(
            "/api/v1/reconciliation/transactions/{id}/unreject",
            post(routes::reconciliation::post_unreject_transaction),
        )
        // Story 29-8 (#670) : rattacher une transaction au règlement saisi
        // depuis la fiche de la facture (Comptable+, clés API d'écriture
        // admises) — la liste des candidats, puis le rattachement.
        .route(
            "/api/v1/reconciliation/transactions/{id}/link-candidates",
            get(routes::reconciliation::get_link_candidates),
        )
        // Story 43-2 (#823) : les factures candidates d'un règlement groupé
        // (Comptable+, lecture ; clés d'API en lecture admises).
        .route(
            "/api/v1/reconciliation/transactions/{id}/group-candidates",
            get(routes::reconciliation_group::get_group_candidates),
        )
        .route(
            "/api/v1/reconciliation/transactions/{id}/link",
            post(routes::reconciliation::post_link_transaction),
        )
        // Story v017-3a (#671) : rattacher une transaction à une écriture déjà
        // passée (Comptable+, clés API d'écriture admises) — la liste des
        // écritures candidates, puis le rattachement.
        .route(
            "/api/v1/reconciliation/transactions/{id}/entry-candidates",
            get(routes::reconciliation::get_entry_candidates),
        )
        .route(
            "/api/v1/reconciliation/transactions/{id}/link-entry",
            post(routes::reconciliation::post_link_entry),
        )
        // Story 8-5a-zero : configuration `bank_account.journal_account_id`
        // (Comptable+ pour la mutation, foundation FR45/FR48).
        // Story v014-1 : CRUD complet post-onboarding (POST/PUT/DELETE).
        .route(
            "/api/v1/bank-accounts",
            post(routes::bank_accounts::create_bank_account),
        )
        .route(
            "/api/v1/bank-accounts/{id}",
            patch(routes::bank_accounts::patch_bank_account_journal_link)
                .put(routes::bank_accounts::update_bank_account)
                .delete(routes::bank_accounts::archive_bank_account),
        )
        // Story 28-4a (#642) : clore un compte bancaire (lecture seule,
        // historique conservé) et le rouvrir.
        .route(
            "/api/v1/bank-accounts/{id}/close",
            post(routes::bank_accounts::close_bank_account),
        )
        .route(
            "/api/v1/bank-accounts/{id}/reopen",
            post(routes::bank_accounts::reopen_bank_account),
        )
        // Story 34-2 (#533) : saisir le solde d'ouverture d'un compte bancaire
        // existant, lié (Comptable+, clés API d'écriture admises).
        .route(
            "/api/v1/bank-accounts/{id}/opening-balance",
            post(routes::bank_accounts::enter_opening_balance),
        )
        // Story 8-5b : CRUD règles d'affectation (Comptable+ mutations).
        .route(
            "/api/v1/reconciliation/rules",
            post(routes::reconciliation_rules::post_create),
        )
        .route(
            "/api/v1/reconciliation/rules/{id}",
            patch(routes::reconciliation_rules::patch).delete(routes::reconciliation_rules::delete),
        )
        // Story 17-2a : gestion des clés API externes (PAT). Guard Comptable+
        // (DC4). DC6 : gestion interdite via PAT — les handlers rejettent
        // 403 API_KEY_MANAGEMENT_FORBIDDEN si current_user.api_key_id.is_some().
        .route(
            "/api/v1/settings/api-keys",
            get(routes::api_keys::list).post(routes::api_keys::create),
        )
        .route(
            "/api/v1/settings/api-keys/{id}",
            delete(routes::api_keys::revoke),
        )
        // Story 19-1 (Epic 19) : CRUD projets analytiques (Comptable+ mutations).
        .route("/api/v1/projects", post(routes::projects::create_project))
        .route(
            "/api/v1/projects/{id}",
            put(routes::projects::update_project),
        )
        .route(
            "/api/v1/projects/{id}/archive",
            post(routes::projects::archive_project),
        )
        .route(
            "/api/v1/projects/{id}/unarchive",
            post(routes::projects::unarchive_project),
        )
        // Story 25-1c-a (#378) — consultation du journal d'audit. Le bloc porte
        // `require_comptable_role` : le rôle Consultation est refusé en 403
        // (AC 6). ⚠️ Les clés API, elles, sont refusées par `ensure_not_pat` en
        // tête de CHAQUE handler — ce bloc n'a pas de couche anti-clé, et le
        // garde-fou d'`admin_pat_denied_e2e` interdit un second consommateur de
        // `require_not_pat`.
        .route("/api/v1/audit-log", get(routes::audit_log::list_audit_log))
        .route(
            "/api/v1/audit-log/vocabulary",
            get(routes::audit_log::vocabulary),
        )
        .route(
            "/api/v1/audit-log/export.csv",
            get(routes::audit_log::export_audit_log_csv),
        )
        // Story 96-7 (#1982) — l'export de souveraineté (`audit_log.csv` compris)
        // se lit comme le journal : Comptable et Admin. Le refus des clés est en
        // tête du handler (`ApiKeyOperationForbidden`), pas en couche (second
        // consommateur de `require_not_pat` interdit). L'anti-IDOR tient au
        // `route_layer(require_auth)` de `protected`, que ce bloc partage.
        .route(
            "/api/v1/exports/global.zip",
            get(routes::exports::export_global),
        )
        .route_layer(axum::middleware::from_fn(
            crate::middleware::rbac::require_comptable_role,
        ));

    // Routes authentifiées (tout rôle) : changement de mot de passe, i18n, lecture de l'état de l'onboarding, companies, consultation plan comptable, lecture écritures
    let authenticated_routes = Router::new()
        .route("/api/v1/accounts", get(routes::accounts::list_accounts))
        // Story 100-1 (#2056) — le plan comptable imprimé (PDF) ou exporté (CSV),
        // tout rôle ; route statique voisine de `/accounts/{id}` (comme `/groups`).
        .route(
            "/api/v1/accounts/export",
            get(routes::accounts::export_plan_comptable),
        )
        // Story 37-2 (AC-5) — état de la dernière récupération des cours
        // (tout rôle authentifié ; société multi-devises).
        .route(
            "/api/v1/exchange-rates/status",
            get(routes::exchange_rates::get_fetch_status),
        )
        // Story 37-2 (AC-5) — cases d'un mois ou d'un jour, cours effectif et
        // tableau annuel d'un exercice (lecture seule, tout rôle).
        .route(
            "/api/v1/exchange-rates",
            get(routes::exchange_rates::list_rates),
        )
        .route(
            "/api/v1/exchange-rates/lookup",
            get(routes::exchange_rates::lookup_rate),
        )
        .route(
            "/api/v1/fiscal-years/{id}/exchange-rates",
            get(routes::exchange_rates::fiscal_year_rates),
        )
        .route(
            "/api/v1/journal-entries",
            get(routes::journal_entries::list_journal_entries),
        )
        // Détail d'une écriture (lecture, tout rôle authentifié — symétrique
        // de la liste ci-dessus ; mutations PUT/DELETE en comptable_routes).
        .route(
            "/api/v1/journal-entries/{id}",
            get(routes::journal_entries::get_journal_entry),
        )
        // Story 55-3a (#1607) — les justificatifs d'une écriture (lecture, tout
        // rôle authentifié, comme le détail ; aucun PDF n'est figé).
        .route(
            "/api/v1/journal-entries/{id}/documents",
            get(routes::journal_entries::get_journal_entry_documents),
        )
        // Story 41-4a (#235) — les pièces à rattacher, et les octets d'une pièce.
        .route(
            "/api/v1/journal-entry-documents",
            get(routes::journal_entry_documents::list_unattached),
        )
        .route(
            "/api/v1/journal-entry-documents/{doc_id}",
            get(routes::journal_entry_documents::get_document),
        )
        // Story 15-1a-i (#518) — lecture d'un groupe de lettrage (tout rôle).
        .route(
            "/api/v1/letterings/{key}",
            get(routes::letterings::get_lettering),
        )
        // Story 15-1b (#518) — postes ouverts et propositions (tout rôle, lecture).
        .route(
            "/api/v1/accounts/{id}/open-items",
            get(routes::letterings::get_open_items),
        )
        .route(
            "/api/v1/accounts/{id}/lettering-proposals",
            get(routes::letterings::get_lettering_proposals),
        )
        // Story 74-4a — le résumé d'un compte pour la bulle « i » (tout rôle,
        // lecture, sans trace ; jamais servi au MCP).
        .route(
            "/api/v1/accounts/{id}/summary",
            get(routes::reports::account_summary),
        )
        // Story 4.1 : lecture carnet d'adresses (tout rôle authentifié)
        .route("/api/v1/contacts", get(routes::contacts::list_contacts))
        .route("/api/v1/contacts/{id}", get(routes::contacts::get_contact))
        .route(
            "/api/v1/contacts/{id}/persons",
            get(routes::contact_persons::list_persons),
        )
        // Story 72-1 : le compte d'un client (tout rôle, lecture, sans trace ;
        // jamais servi au MCP).
        .route(
            "/api/v1/contacts/{id}/account",
            get(routes::contacts::get_customer_account),
        )
        // Story 4.2 : lecture catalogue produits (tout rôle authentifié)
        .route("/api/v1/products", get(routes::products::list_products))
        .route("/api/v1/products/{id}", get(routes::products::get_product))
        // Story 80-1a (#223) : lecture des fiches de bail (tout rôle authentifié).
        .route("/api/v1/leases", get(routes::leases::list_leases))
        .route("/api/v1/leases/{id}", get(routes::leases::get_lease))
        // Story 80-5a-bis (#223) : l'état des loyers d'un mois (tout rôle).
        .route(
            "/api/v1/leases/invoices",
            get(routes::lease_invoices::list_month_invoices),
        )
        // Story 80-5b (#223) : le PDF réuni des loyers d'un mois, son sommaire puis le
        // fichier (tout rôle, comme le PDF d'une facture ; ⚠️ figent les PDF).
        .route(
            "/api/v1/leases/invoices/pdf/contents",
            get(routes::lease_invoices_pdf::get_month_pdf_contents),
        )
        .route(
            "/api/v1/leases/invoices/pdf",
            get(routes::lease_invoices_pdf::get_month_pdf),
        )
        // Story 80-4a (#223) : lecture des immeubles et des objets (tout rôle).
        .route("/api/v1/buildings", get(routes::buildings::list_buildings))
        .route(
            "/api/v1/buildings/{id}",
            get(routes::buildings::get_building),
        )
        .route("/api/v1/building-units", get(routes::buildings::list_units))
        // Story 70-1a (#1832, F7, F8) : l'historique des prix et les types.
        .route(
            "/api/v1/products/{id}/prices",
            get(routes::products::list_product_prices),
        )
        .route(
            "/api/v1/product-types",
            get(routes::products::list_product_types),
        )
        // Story 7.2 (KF-003) : lecture taux TVA configurés pour la company.
        .route("/api/v1/vat-rates", get(routes::vat::list_vat_rates))
        // Story tva1-1a (#394) : lecture des codes TVA (tout rôle, clés d'API comprises).
        .route("/api/v1/vat-codes", get(routes::vat_codes::list_vat_codes))
        // Story tva1-4b (#396) : le code TVA proposé pour un compte à une date
        // (tout rôle, clés d'API comprises ; lecture seule).
        .route(
            "/api/v1/vat-codes/proposal",
            get(routes::vat_codes::get_vat_code_proposal),
        )
        // Story 86-1b (Epic 86) : lecture des activités TVA, de leurs taux nets et
        // de la proposition des codes d'activité (tout rôle, clés d'API comprises).
        .route(
            "/api/v1/vat-activities",
            get(routes::vat_activities::list_vat_activities),
        )
        // Story 86-3 (AC-11) : les parts des activités (tout rôle, clés d'API comprises ;
        // lecture seule, aucun outil MCP). Segment statique, prioritaire sur `{id}`.
        .route(
            "/api/v1/vat-activities/shares",
            get(routes::vat_activities::get_vat_activity_shares),
        )
        .route(
            "/api/v1/vat-activities/{id}",
            get(routes::vat_activities::get_vat_activity),
        )
        .route(
            "/api/v1/vat-activities/{id}/net-rates",
            get(routes::vat_activities::list_net_rates),
        )
        .route(
            "/api/v1/vat-activities/{id}/code-proposal",
            get(routes::vat_activities::get_code_proposal),
        )
        // Story tva1-3 : lecture des réglages TVA et du statut à une date (tout
        // rôle, clés d'API comprises).
        .route(
            "/api/v1/vat-settings",
            get(routes::vat_settings::get_vat_settings),
        )
        .route(
            "/api/v1/vat-settings/status",
            get(routes::vat_settings::get_vat_status),
        )
        // Story 83-1b : les périodes de TVA d'une année et le formulaire de
        // décompte de chacune (tout rôle, clés d'API comprises ; lecture seule).
        .route(
            "/api/v1/vat-periods/{year}",
            get(routes::vat_periods::get_vat_periods),
        )
        .route(
            "/api/v1/vat-periods/{year}/{period}/form",
            get(routes::vat_periods::get_vat_period_form),
        )
        // Story 87-3a (AC-6) : la transition convenu ↔ reçu proposée (tout
        // rôle, clés d'API comprises ; aucune écriture).
        .route(
            "/api/v1/vat-transitions/{year}",
            get(routes::vat_mode_transitions::get_vat_transition),
        )
        // Story 83-3a : la concordance de la TVA d'une période (tout rôle, clés
        // d'API comprises ; lecture seule, aucun outil MCP).
        .route(
            "/api/v1/vat-periods/{year}/{period}/concordance",
            get(routes::vat_periods::get_vat_period_concordance),
        )
        // Story 83-2a : les exports du formulaire (PDF dans la langue de la
        // comptabilité, CSV des lignes comptées) ; tout rôle, clés d'API comprises.
        .route(
            "/api/v1/vat-periods/{year}/{period}/form/export",
            get(routes::vat_periods::export_vat_period_form),
        )
        // Story 83-5b : le décompte au format XML du portail de l'AFC (eCH-0217) ;
        // tout rôle, clés d'API comprises, aucun outil MCP ; trace `report.exported`.
        .route(
            "/api/v1/vat-periods/{year}/{period}/xml",
            get(routes::vat_periods::export_vat_xml),
        )
        // Story 84-3a : les décomptes de TVA déposés, en lecture (tout rôle, clés
        // d'API comprises, aucun outil MCP) ; le XML de l'instantané trace
        // `report.exported`. Les écritures sont aux `comptable_routes`.
        .route(
            "/api/v1/vat-returns",
            get(routes::vat_returns::list_vat_returns),
        )
        // Story 84-5 (AC-10) : la concordance annuelle, route statique à côté de
        // `{id}` (axum 0.8 : la route statique l'emporte, précédent
        // `vat-codes/swiss-set`) ; lecture, tous rôles, clés `read` comprises.
        .route(
            "/api/v1/vat-returns/annual-reconciliation",
            get(routes::vat_returns::get_annual_reconciliation),
        )
        .route(
            "/api/v1/vat-returns/{id}",
            get(routes::vat_returns::get_vat_return),
        )
        .route(
            "/api/v1/vat-returns/{id}/lines",
            get(routes::vat_returns::get_vat_return_lines),
        )
        .route(
            "/api/v1/vat-returns/{id}/xml",
            get(routes::vat_returns::export_vat_return_xml),
        )
        // Story 87-4 : l'échéancier de la TVA (lecture, tous rôles, clés d'API
        // comprises, aucun outil MCP, sans trace).
        .route(
            "/api/v1/vat-calendar",
            get(routes::vat_calendar::get_vat_calendar),
        )
        // Story 87-5a : les acomptes du décompte annuel (lecture, tous rôles,
        // clés d'API comprises, aucun outil MCP, sans trace).
        .route(
            "/api/v1/vat-instalments",
            get(routes::vat_instalments::list_vat_instalments),
        )
        // Story tva4b-1 : la proposition de l'écriture de décompte, ou
        // l'écriture passée (tout rôle, clés d'API comprises ; jamais au MCP).
        .route(
            "/api/v1/vat-returns/{id}/settlement",
            get(routes::vat_returns::get_vat_return_settlement),
        )
        // Story 84-6a : les pièces d'un décompte, en lecture (tout rôle, clés
        // d'API comprises) ; l'ajout est aux `comptable_routes`.
        .route(
            "/api/v1/vat-returns/{id}/documents",
            get(routes::vat_return_documents::list_documents),
        )
        .route(
            "/api/v1/vat-returns/{id}/documents/{doc_id}",
            get(routes::vat_return_documents::get_document),
        )
        // Story 21-3 : lecture des niveaux de rappel + réglages (tout rôle auth).
        // Le GET settings déclenche le seed lazy des défauts.
        .route(
            "/api/v1/dunning-levels",
            get(routes::dunning_levels::list_dunning_levels),
        )
        .route(
            "/api/v1/company/dunning-settings",
            get(routes::company_dunning_settings::get_dunning_settings),
        )
        // Story 5.1 : lecture factures (tout rôle authentifié)
        .route("/api/v1/invoices", get(routes::invoices::list_invoices))
        // Story 5.4 : échéancier en lecture (segment statique, prioritaire sur {id}).
        // L'export CSV est restreint au rôle Comptable+ (voir comptable_routes)
        // — décision review pass 1 G2 B (B2) : prévenir l'exfiltration de
        // 10'000 lignes par un rôle Consultation lecture-seule.
        .route(
            "/api/v1/invoices/due-dates",
            get(routes::invoices::list_due_dates_handler),
        )
        .route("/api/v1/invoices/{id}", get(routes::invoices::get_invoice))
        // Story 21-5a : historique des rappels d'une facture (tout rôle authentifié).
        .route(
            "/api/v1/invoices/{id}/reminders",
            get(routes::dunning_reminders::list_reminder_history),
        )
        // Story 25-3-a-1 (#414) : les règlements d'une facture, avec ce qui
        // empêche de les annuler (tout rôle authentifié).
        .route(
            "/api/v1/invoices/{id}/settlements",
            get(routes::invoices::list_invoice_settlements_handler),
        )
        // Story 5.3 : téléchargement PDF QR Bill (tout rôle authentifié)
        .route(
            "/api/v1/invoices/{id}/pdf",
            get(routes::invoice_pdf::get_invoice_pdf),
        )
        // Story 12.1 : lectures avoirs (tout rôle authentifié)
        .route(
            "/api/v1/credit-notes",
            get(routes::credit_notes::list_credit_notes),
        )
        .route(
            "/api/v1/credit-notes/{id}",
            get(routes::credit_notes::get_credit_note),
        )
        .route(
            "/api/v1/credit-notes/{id}/pdf",
            get(routes::credit_notes::get_credit_note_pdf),
        )
        // Story 12.2 : lectures factures fournisseurs (tout rôle authentifié)
        .route(
            "/api/v1/supplier-invoices",
            get(routes::supplier_invoices::list_supplier_invoices),
        )
        .route(
            "/api/v1/supplier-invoices/{id}",
            get(routes::supplier_invoices::get_supplier_invoice),
        )
        // Story 30-2c (AC22, C-30-2-14) : le document d'une facture se lit par
        // tout rôle authentifié, comme la fiche qu'il illustre ; celui d'un
        // document à traiter reste Comptable+ (bloc des mutations ci-dessus).
        .route(
            "/api/v1/supplier-invoices/{id}/source-document",
            get(routes::imported_supplier_invoices::get_supplier_invoice_source_document),
        )
        // Story 12.3 : lectures lots de paiement + download pain.001 (tout rôle authentifié)
        .route(
            "/api/v1/payment-batches",
            get(routes::payment_batches::list_payment_batches),
        )
        .route(
            "/api/v1/payment-batches/{id}",
            get(routes::payment_batches::get_payment_batch),
        )
        .route(
            "/api/v1/payment-batches/{id}/pain001",
            get(routes::payment_batches::get_payment_batch_pain001),
        )
        // Story 5.2 : lecture config facturation (tout rôle authentifié)
        .route(
            "/api/v1/company/invoice-settings",
            get(routes::company_invoice_settings::get_invoice_settings),
        )
        .route("/api/v1/auth/password", put(routes::auth::change_password))
        // Story 10-5 — endpoint /me pour restaurer l'état frontend post-hydrate
        // (le JWT en cookie HttpOnly n'est pas décodable côté JS).
        .route("/api/v1/auth/me", get(routes::auth::me))
        // Story v0172-session (0.17.3, #876) — le battement d'activité :
        // prolonge l'échéance d'inactivité de la session (jeton d'accès valide,
        // `idle_exp` comprise ; clés d'API refusées par `ensure_not_pat`).
        .route("/api/v1/auth/activity", post(routes::auth::activity))
        .route("/api/v1/i18n/messages", get(routes::i18n::get_messages))
        .route(
            "/api/v1/companies/current",
            get(routes::companies::get_current),
        )
        // Story 113-1 (#2072) : seule la LECTURE de l'état de l'assistant reste ici,
        // ouverte à tout rôle — la mise en page de l'application la lit pour tout
        // utilisateur connecté (renvoi vers l'assistant, bannière, mode Guidé/Expert).
        // Les dix étapes sont dans le bloc d'administration.
        .route(
            "/api/v1/onboarding/state",
            get(routes::onboarding::get_state),
        )
        // Story 3.7 : lecture exercices comptables (tout rôle authentifié)
        .route(
            "/api/v1/fiscal-years",
            get(routes::fiscal_years::list_fiscal_years),
        )
        .route(
            "/api/v1/fiscal-years/{id}",
            get(routes::fiscal_years::get_fiscal_year),
        )
        // Story 29-1a (#232) : contrôles préalables à la clôture, lecture seule
        // (tout rôle authentifié, clés d'API comprises — comme les rapports).
        .route(
            "/api/v1/fiscal-years/{id}/closing-checks",
            get(routes::fiscal_years::get_closing_checks),
        )
        // Story 8-1b : lecture imports bancaires (tout rôle authentifié,
        // multi-tenant scoping via current_user.company_id du JWT).
        .route("/api/v1/bank-imports", get(routes::bank_imports::list))
        .route(
            "/api/v1/bank-imports/{id}",
            get(routes::bank_imports::detail),
        )
        // Story 8-2 : lecture profils CSV bancaires (tous rôles
        // authentifiés, multi-tenant KF-002).
        .route("/api/v1/bank-profiles", get(routes::bank_profiles::list))
        .route(
            "/api/v1/bank-profiles/{id}",
            get(routes::bank_profiles::detail),
        )
        // Story 8-5a-zero : lecture des bank_accounts de la company
        // (tous rôles authentifiés, multi-tenant KF-002).
        .route(
            "/api/v1/bank-accounts",
            get(routes::bank_accounts::list_bank_accounts),
        )
        // Story 19-1 : lecture projets analytiques (tous rôles authentifiés).
        .route("/api/v1/projects", get(routes::projects::list_projects))
        .route("/api/v1/projects/{id}", get(routes::projects::get_project))
        // Story 8-5b : lecture règles d'affectation (tous rôles authentifiés).
        .route(
            "/api/v1/reconciliation/rules",
            get(routes::reconciliation_rules::list),
        )
        .route(
            "/api/v1/reconciliation/rules/{id}",
            get(routes::reconciliation_rules::detail),
        )
        // Story 9-1 : rapports comptables (tous rôles authentifiés — lecture seule, FR65).
        .route(
            "/api/v1/reports/balance-sheet",
            get(routes::reports::get_balance_sheet),
        )
        // Story 33-3a (#918) : les chiffres des graphiques de l'accueil, sans trace.
        .route(
            "/api/v1/reports/homepage-summary",
            get(routes::reports::homepage_summary),
        )
        .route(
            "/api/v1/reports/income-statement",
            get(routes::reports::get_income_statement),
        )
        .route(
            "/api/v1/reports/trial-balance",
            get(routes::reports::get_trial_balance),
        )
        .route(
            "/api/v1/reports/journals",
            get(routes::reports::get_journal_report),
        )
        // Story 24-1 : grand livre — l'extrait d'un compte.
        //
        // ⚠️ Le SEUL rapport SANS `fiscalYearId` : il franchit la borne
        // d'exercice, sans quoi il ne concorderait pas avec le bilan, qui est
        // cumulatif depuis l'origine. Ses params sont `from`/`to`.
        .route(
            "/api/v1/reports/general-ledger",
            get(routes::reports::get_general_ledger),
        )
        // ⚠️ L'export n'est PAS paginé : l'écran s'arrête à 500 lignes par
        // compte, le livre produit doit être entier (Olico art. 3).
        .route(
            "/api/v1/reports/general-ledger/export",
            get(routes::reports::export_general_ledger),
        )
        // Story 21-7 : balance âgée débiteurs — VUE JSON tous rôles (D-7b/D24).
        // L'export CSV est Comptable+ → monté dans `comptable_routes` (ci-dessous).
        .route(
            "/api/v1/reports/aged-receivables",
            get(routes::reports::get_aged_receivables),
        )
        // Story 9-2a : export PDF/CSV des 4 rapports comptables. Routes DOIVENT
        // rester dans `authenticated_routes` AVANT le `;` (Pass 1 BH-H1) sinon
        // routes orphelines hors guards → 401 silencieusement bypass → IDOR cross-tenant.
        .route(
            "/api/v1/reports/balance-sheet/export",
            get(routes::reports::export_balance_sheet),
        )
        .route(
            "/api/v1/reports/income-statement/export",
            get(routes::reports::export_income_statement),
        )
        .route(
            "/api/v1/reports/trial-balance/export",
            get(routes::reports::export_trial_balance),
        )
        .route(
            "/api/v1/reports/journals/export",
            get(routes::reports::export_journal_report),
        )
        // Story 19-6a : rapport « Dépenses par projet » (JSON + export PDF/CSV).
        // DOIT rester dans `authenticated_routes` AVANT le `;` (anti-IDOR, BH-H1).
        .route(
            "/api/v1/reports/project-expenses",
            get(routes::reports::get_project_expenses),
        )
        .route(
            "/api/v1/reports/project-expenses/export",
            get(routes::reports::export_project_expenses),
        )
        // Story 19-6b : rapport « Rendement par projet » (JSON + export PDF/CSV).
        // DOIT rester dans `authenticated_routes` AVANT le `;` (anti-IDOR, BH-H1).
        .route(
            "/api/v1/reports/project-return",
            get(routes::reports::get_project_return),
        )
        .route(
            "/api/v1/reports/project-return/export",
            get(routes::reports::export_project_return),
        );

    // Merge + auth JWT (couche de base pour toutes les routes protégées)
    let protected = Router::new()
        .merge(admin_routes)
        .merge(comptable_routes)
        .merge(authenticated_routes)
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            crate::middleware::auth::require_auth,
        ));

    let mut main_router = Router::new()
        .route("/health", get(routes::health::health_check))
        .route("/api/v1/auth/login", post(routes::auth::login))
        .route("/api/v1/auth/logout", post(routes::auth::logout))
        .route("/api/v1/auth/refresh", post(routes::auth::refresh))
        // Story v011-5 — endpoint setup-admin self-service (route publique,
        // auto-disable au 1er admin créé via gate `user_count > 0` → 410).
        // Pas de `route_layer(require_auth)` — c'est précisément le but : créer
        // le 1er admin SANS auth préalable. Le handler intègre son propre
        // check rate-limit IP (cohérent /login).
        .route("/api/v1/setup/admin", post(routes::setup::create_admin));

    // Story 17-4c (DC9/AC15-16) — recovery self-service. Les 2 endpoints publics
    // (pré-login, hors `require_auth`) ne sont montés QUE si le feature est activé
    // (`KESH_FEATURE_FORGOT_PASSWORD`). Désactivé → routes absentes → `404`
    // (fallback break-glass `KESH_ADMIN_USERNAME`/`KESH_ADMIN_PASSWORD`). Même
    // pattern conditionnel que le bloc `test_mode` ci-dessous. Montés AVANT
    // `.merge(protected)`.
    if state.config.forgot_password_enabled {
        main_router = main_router
            .route(
                "/api/v1/auth/forgot-password",
                post(routes::auth::forgot_password),
            )
            .route(
                "/api/v1/auth/reset-password",
                post(routes::auth::reset_password),
            );
    }

    main_router = main_router.merge(protected);

    // Story 32-6a (refs #723) — l'endpoint `/mcp`, monté par `route_service`
    // comme un **service** à état propre (`EtatMcp`), non par un `MethodRouter` :
    // son futur suit le même chemin que le repli statique (`Endpoint::Route`,
    // non « top level »), si bien qu'Axum n'y ajoute ni `Allow` ni
    // `content-length` — un `/mcp` non servi est indiscernable d'une route
    // absente (C-32-6-2, C-32-6-40). Hors de `require_auth` : sa garde est la
    // sienne (clé MCP seulement). Les outils lisent sur un pool en lecture
    // seule, construit ici une fois, dont MariaDB interrompt toute instruction
    // au-delà du délai d'un outil (revue P1, E1) ; la `garde` est la `Lecture`
    // ordinaire. Story 32-8b (refs #723) : le pool en lecture seule, lié **une
    // fois**, est enveloppé deux fois — la lecture des outils et la relecture
    // des envois (`kesh_lire_envoi`) ; le dépôt des envois écrit sur le pool
    // ordinaire. Story 32-10a-ii : la lecture des prompts (`prompts/list`,
    // `prompts/get`) est une troisième enveloppe du même pool en lecture seule
    // (AC-ii3). Story 32-10a-iii : la proposition d'un prompt par un agent
    // écrit sur le pool ordinaire, par sa poignée (AC-iii1).
    let delai = registre.delai();
    let pool_outils =
        kesh_db::pool::pool_lecture_seule(&state.pool, mcp::MCP_POOL_CONNEXIONS, delai);
    // Story 35-5a0 — la lecture des outils porte la MÊME horloge que l'état.
    let horloge_outils = state.horloge.clone();
    let lecture_pool = services::poignees::Lecture::new(pool_outils.clone(), horloge_outils);
    let lecture_outils = mcp::LectureOutils::nouvelle(lecture_pool);
    let lecture_envois = services::poignees::LectureEnvois::new(pool_outils.clone());
    let lecture_prompts = services::poignees::LecturePrompts::new(pool_outils);
    let ecriture_envois = services::poignees::EcritureEnvois::new(state.pool.clone());
    let ecriture_prompts = services::poignees::EcriturePrompts::new(state.pool.clone());
    let etat_mcp = mcp::EtatMcp {
        origines_propres: mcp::origines_propres(
            state.config.port,
            state.config.public_base_url.as_deref(),
        ),
        garde: state.lecture(),
        lecture: lecture_outils,
        trace: state.trace(),
        lecture_envois,
        ecriture_envois,
        lecture_prompts,
        ecriture_prompts,
        registre: Arc::new(registre),
        statique: fallback.clone(),
    };
    main_router = main_router.route_service("/mcp", routes::mcp::recevoir.with_state(etat_mcp));

    // Story 6.4 : routes /api/v1/_test/* gated par test_mode (runtime branch,
    // pas Cargo feature — évite drift build CI vs prod). Le garde-fou
    // `ConfigError::TestModeWithPublicBind` refuse déjà le démarrage si
    // test_mode=true + bind non-loopback, donc arriver ici avec test_mode=true
    // implique un bind loopback strict.
    if state.config.test_mode {
        tracing::warn!(
            "KESH_TEST_MODE=true — /api/v1/_test/* exposé (DEV/CI ONLY, jamais en prod)"
        );
        main_router = main_router.nest("/api/v1/_test", routes::test_endpoints::router());
    }

    // Story 10-5 (T5.2 / Pass 3 F-CSP-API-ATTACK-SURFACE-P3-3) — CSP middleware
    // appliqué APRÈS `fallback_service()` pour envelopper aussi le ServeDir
    // (gotcha Axum 0.8 : `.layer()` AVANT `.fallback_service()` n'enveloppe
    // PAS le fallback qui est un Service séparé). Le filtre content-type
    // dans `csp_html` n'émet le header que pour les réponses HTML, donc
    // application globale safe (pas de pollution JSON `/api/v1/*`).
    main_router
        .fallback_service(fallback)
        .layer(axum::middleware::from_fn(crate::middleware::csp::csp_html))
        .with_state(state)
}

// NOTE: les stories futures ajouteront leurs routes protégées en
// construisant un sous-routeur ainsi :
//
// ```ignore
// let protected = Router::new()
//     .route("/api/v1/accounts", get(...))
//     .route("/api/v1/journal-entries", post(...))
//     .route_layer(axum::middleware::from_fn_with_state(
//         state.clone(),
//         crate::middleware::auth::require_auth,
//     ));
// let app = build_router(state, static_dir).merge(protected);
// ```
//
// **Important Axum 0.8** : le `route_layer` doit venir APRÈS les
// `route(...)`, sinon Axum panique avec « Adding a route_layer before
// any routes is a no-op ».
