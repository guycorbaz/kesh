//! Story 33-7 (#435) — ce que le journal d'audit dit des gestes d'authentification :
//! le changement de mot de passe et la révocation de masse d'un vol de jeton
//! s'y inscrivent ; connexion, déconnexion, renouvellement et battement d'activité
//! ne s'y inscrivent pas (décision de Guy du 2026-11-06).
//!
//! Lus en base, par une table `audit_log` qui ne contient que ce que les gestes
//! du test y ont écrit.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::TimeDelta;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::{McpScope, NewUser, Role, SendValidation};
use kesh_db::repositories::refresh_tokens::token_digest;
use kesh_db::repositories::users;
use serde_json::{Value, json};
use sqlx::MySqlPool;

mod common;

const MDP: &str = "ancien-mot-de-passe-33-7";
const NOUVEAU_MDP: &str = "nouveau-mot-de-passe-33-7";
const SECRET_JWT: &str = "test-secret-32-bytes-minimum-test-secret-padding";

const PASSWORD_CHANGED: &str = "auth.password_changed";
const SESSION_THEFT: &str = "auth.session_theft_detected";

struct App {
    base: String,
    client: reqwest::Client,
}

impl App {
    fn url(&self, chemin: &str) -> String {
        format!("{}{chemin}", self.base)
    }

    async fn login(&self, username: &str, mdp: &str) -> reqwest::Response {
        self.client
            .post(self.url("/api/v1/auth/login"))
            .json(&json!({ "username": username, "password": mdp }))
            .send()
            .await
            .unwrap()
    }

    /// Une connexion réussie : `(jeton d'accès, jeton de renouvellement)`.
    async fn session(&self, username: &str) -> (String, String) {
        let r = self.login(username, MDP).await;
        assert_eq!(r.status(), 200, "connexion");
        // Story 113-2 (#2070) : le jeton de renouvellement se lit dans le cookie.
        let rt = common::refresh_cookie(&r);
        let b: Value = r.json().await.unwrap();
        (b["accessToken"].as_str().unwrap().to_string(), rt)
    }

    async fn refresh(&self, jeton: &str) -> reqwest::Response {
        self.client
            .post(self.url("/api/v1/auth/refresh"))
            .json(&json!({ "refreshToken": jeton }))
            .send()
            .await
            .unwrap()
    }

    /// `PUT /auth/password` sous l'autorisation `bearer`.
    async fn changer_mdp(&self, bearer: &str, courant: &str, nouveau: &str) -> reqwest::Response {
        self.client
            .put(self.url("/api/v1/auth/password"))
            .bearer_auth(bearer)
            .json(&json!({ "currentPassword": courant, "newPassword": nouveau }))
            .send()
            .await
            .unwrap()
    }
}

fn config() -> Config {
    config_avec_seuil(100)
}

/// [`config`], pour un limiteur qui bloque après `essais` connexions refusées.
fn config_avec_seuil(essais: u32) -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "e2e-test-admin-password".to_string(),
        SECRET_JWT.to_string(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        essais,
        TimeDelta::minutes(30),
        12,
    )
}

async fn lancer(pool: MySqlPool) -> App {
    lancer_avec(pool, config()).await
}

async fn lancer_avec(pool: MySqlPool, config: Config) -> App {
    let limiteur = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = Arc::new(
        kesh_i18n::I18nBundle::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("i18n"),
    );
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(limiteur), i18n);
    let app = build_router(state, "dossier-statique-inexistant".to_string());
    let ecoute = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = ecoute.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            ecoute,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    App {
        base: format!("http://{addr}"),
        client: reqwest::Client::new(),
    }
}

/// Un utilisateur de la société de test ; son identifiant.
async fn utilisateur(pool: &MySqlPool, nom: &str, role: Role) -> i64 {
    common::create_test_company(pool).await;
    let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    users::create(
        pool,
        NewUser {
            username: nom.to_string(),
            password_hash: hash_password(MDP).unwrap(),
            role,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id
}

/// Les entrées de l'action : `(user_id, entity_type, entity_id, actor_type, details_json)`.
type Entree = (i64, String, i64, String, Option<Vec<u8>>);

async fn entrees(pool: &MySqlPool, action: &str) -> Vec<Entree> {
    sqlx::query_as(
        "SELECT user_id, entity_type, entity_id, actor_type, details_json \
         FROM audit_log WHERE action = ? ORDER BY id",
    )
    .bind(action)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Recule la rotation d'un jeton au-delà de la grâce (sans `sleep`, patron de
/// `replay_after_rotation_aged`, `auth_e2e.rs`).
async fn reculer_rotation(pool: &MySqlPool, jeton: &str) {
    let r = sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3) - INTERVAL 60 SECOND WHERE token = ?",
    )
    .bind(token_digest(jeton))
    .execute(pool)
    .await
    .unwrap();
    assert_eq!(r.rows_affected(), 1, "la rotation est bien reculée");
}

/// Une rotation réussie de `jeton`, reculée hors de la grâce : le jeton est
/// désormais rejouable en vol.
async fn jeton_rejouable(app: &App, pool: &MySqlPool, jeton: &str) {
    assert_eq!(app.refresh(jeton).await.status(), 200, "rotation");
    reculer_rotation(pool, jeton).await;
}

fn code(b: &Value) -> &str {
    b["error"]["code"].as_str().unwrap_or("")
}

// ---------------------------------------------------------------------------
// AC-1 et AC-2 — le changement de mot de passe
// ---------------------------------------------------------------------------

/// AC-1 — une entrée, sur l'utilisateur, sans détail : aucun secret nulle part.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn changement_reussi_une_entree_sans_detail(pool: MySqlPool) {
    let u = utilisateur(&pool, "alice", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, _) = app.session("alice").await;

    let r = app.changer_mdp(&acces, MDP, NOUVEAU_MDP).await;
    assert_eq!(r.status(), 200);

    let e = entrees(&pool, PASSWORD_CHANGED).await;
    assert_eq!(e.len(), 1, "une seule entrée");
    let (user_id, entity_type, entity_id, actor_type, details) = &e[0];
    assert_eq!(*user_id, u);
    assert_eq!(entity_type, "user");
    assert_eq!(*entity_id, u);
    assert_eq!(actor_type, "user");
    assert_eq!(*details, None, "details_json nul");

    // Aucun mot de passe ni condensat dans la ligne, toutes colonnes confondues.
    let condensat: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = ?")
        .bind(u)
        .fetch_one(&pool)
        .await
        .unwrap();
    let ligne: String = sqlx::query_scalar(
        "SELECT CAST(CONCAT_WS('|', user_id, actor_label, action, entity_type, entity_id, \
         COALESCE(details_json, ''), actor_type) AS CHAR) FROM audit_log WHERE action = ?",
    )
    .bind(PASSWORD_CHANGED)
    .fetch_one(&pool)
    .await
    .unwrap();
    for secret in [MDP, NOUVEAU_MDP, condensat.as_str()] {
        assert!(!ligne.contains(secret), "secret dans la ligne : {ligne}");
    }
}

/// AC-2 — mot de passe courant faux, ou nouveau refusé : aucune entrée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn changement_refuse_aucune_entree(pool: MySqlPool) {
    utilisateur(&pool, "bob", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, _) = app.session("bob").await;

    let r = app
        .changer_mdp(&acces, "mauvais-mot-de-passe", NOUVEAU_MDP)
        .await;
    assert_eq!(r.status(), 401, "mot de passe courant faux");
    let r = app.changer_mdp(&acces, MDP, "court").await;
    assert_eq!(r.status(), 400, "nouveau refusé");

    assert!(entrees(&pool, PASSWORD_CHANGED).await.is_empty());
    assert_eq!(app.login("bob", MDP).await.status(), 200, "inchangé");
}

/// AC-2 — même transaction : si l'entrée ne s'écrit pas, le mot de passe reste
/// l'ancien, et les sessions restent ouvertes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn entree_impossible_le_mot_de_passe_reste_l_ancien(pool: MySqlPool) {
    let u = utilisateur(&pool, "carole", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, renouvellement) = app.session("carole").await;
    sqlx::raw_sql(
        "CREATE TRIGGER t_337_mdp BEFORE INSERT ON audit_log FOR EACH ROW \
         BEGIN IF NEW.action = 'auth.password_changed' THEN \
         SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '33-7 atomicity'; END IF; END",
    )
    .execute(&pool)
    .await
    .unwrap();

    let r = app.changer_mdp(&acces, MDP, NOUVEAU_MDP).await;
    assert_eq!(r.status(), 500);

    sqlx::raw_sql("DROP TRIGGER t_337_mdp")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        app.login("carole", MDP).await.status(),
        200,
        "l'ancien vaut"
    );
    assert_eq!(
        app.login("carole", NOUVEAU_MDP).await.status(),
        401,
        "le nouveau ne vaut pas"
    );
    let actifs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND token = ? AND revoked_at IS NULL",
    )
    .bind(u)
    .bind(token_digest(&renouvellement))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(actifs, 1, "la session d'origine reste ouverte");
}

/// AC-2 — une clé `read-write` qui présente le bon mot de passe : 403
/// `API_KEY_OPERATION_FORBIDDEN`, rien d'écrit, aucun cookie. Une clé `read`
/// reste arrêtée avant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_cle_d_api_ne_change_pas_le_mot_de_passe(pool: MySqlPool) {
    utilisateur(&pool, "denis", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, _) = app.session("denis").await;
    let (_, rw) =
        common::create_key_via_http(&app.client, &app.base, &acces, "rw", "read-write").await;
    let (_, ro) = common::create_key_via_http(&app.client, &app.base, &acces, "ro", "read").await;

    let r = app.changer_mdp(&rw, MDP, NOUVEAU_MDP).await;
    assert_eq!(r.status(), 403);
    assert!(
        r.headers().get_all("set-cookie").iter().next().is_none(),
        "aucun cookie"
    );
    let b: Value = r.json().await.unwrap();
    assert_eq!(code(&b), "API_KEY_OPERATION_FORBIDDEN");

    let r = app.changer_mdp(&ro, MDP, NOUVEAU_MDP).await;
    assert_eq!(r.status(), 403);
    let b: Value = r.json().await.unwrap();
    assert_eq!(code(&b), "API_KEY_READ_ONLY");

    assert!(entrees(&pool, PASSWORD_CHANGED).await.is_empty());
    assert_eq!(app.login("denis", MDP).await.status(), 200, "inchangé");
    assert_eq!(app.login("denis", NOUVEAU_MDP).await.status(), 401);
}

/// AC-2 — le refus précède la lecture du corps : une clé au corps illisible reçoit le
/// même 403 (patron d'`activity`, #899). Une session au corps illisible reçoit,
/// elle, le refus du corps : c'est la sonde qui montre que ce corps est bien refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_cle_au_corps_illisible_recoit_le_403(pool: MySqlPool) {
    utilisateur(&pool, "lena", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, _) = app.session("lena").await;
    let (_, rw) =
        common::create_key_via_http(&app.client, &app.base, &acces, "rw", "read-write").await;
    let illisible = |bearer: String| {
        app.client
            .put(app.url("/api/v1/auth/password"))
            .bearer_auth(bearer)
            .header("Content-Type", "application/json")
            .body("{pas du json")
            .send()
    };

    let r = illisible(rw).await.unwrap();
    assert_eq!(r.status(), 403);
    let b: Value = r.json().await.unwrap();
    assert_eq!(code(&b), "API_KEY_OPERATION_FORBIDDEN");

    let r = illisible(acces).await.unwrap();
    assert_eq!(r.status(), 400, "session : le refus du corps, inchangé");
}

// ---------------------------------------------------------------------------
// Story 113-3 (#958) — le changement de mot de passe, d'un bloc ; les clés
// refusées sur la route
// ---------------------------------------------------------------------------

/// La session `jeton` de `u` est-elle encore ouverte (non révoquée) ?
async fn session_ouverte(pool: &MySqlPool, u: i64, jeton: &str) -> bool {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND token = ? AND revoked_at IS NULL",
    )
    .bind(u)
    .bind(token_digest(jeton))
    .fetch_one(pool)
    .await
    .unwrap();
    n == 1
}

/// Après une panne du changement : rien n'a changé. L'ancien mot de passe vaut, le
/// nouveau non ; la session d'origine reste ouverte ; aucune entrée.
async fn rien_n_a_change(app: &App, pool: &MySqlPool, nom: &str, u: i64, jeton: &str) {
    assert!(
        session_ouverte(pool, u, jeton).await,
        "la session d'origine reste ouverte"
    );
    assert!(
        entrees(pool, PASSWORD_CHANGED).await.is_empty(),
        "aucune entrée auth.password_changed"
    );
    assert_eq!(app.login(nom, MDP).await.status(), 200, "l'ancien vaut");
    assert_eq!(
        app.login(nom, NOUVEAU_MDP).await.status(),
        401,
        "le nouveau ne vaut pas"
    );
}

/// AC2 — la fermeture des sessions échoue : 500, et rien n'a changé.
/// Mutation tuée : M1 (fermeture des sessions placée après le `commit`, sur le pool).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mot_de_passe_inchange_si_la_revocation_echoue(pool: MySqlPool) {
    let u = utilisateur(&pool, "irene", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, renouvellement) = app.session("irene").await;
    common::panne_de_base::poser(
        &pool,
        "UPDATE",
        "refresh_tokens",
        "revoked_reason",
        "'password_change'",
    )
    .await;

    let r = app.changer_mdp(&acces, MDP, NOUVEAU_MDP).await;
    assert!(
        r.headers().get_all("set-cookie").iter().next().is_none(),
        "aucun cookie"
    );
    common::panne_de_base::assert_500_sans_fuite(r).await;

    common::panne_de_base::retirer(&pool).await;
    rien_n_a_change(&app, &pool, "irene", u, &renouvellement).await;
}

/// AC3 — panne pendant le changement : 500, et rien n'a changé (la session d'origine
/// n'est pas révoquée).
/// Mutation tuée : M2 (l'étape exercée placée après le `commit`, sur le pool).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mot_de_passe_inchange_si_la_session_neuve_echoue(pool: MySqlPool) {
    let u = utilisateur(&pool, "jules", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, renouvellement) = app.session("jules").await;
    common::panne_de_base::poser(&pool, "INSERT", "refresh_tokens", "user_id", &u.to_string())
        .await;

    let r = app.changer_mdp(&acces, MDP, NOUVEAU_MDP).await;
    assert!(
        r.headers().get_all("set-cookie").iter().next().is_none(),
        "aucun cookie"
    );
    common::panne_de_base::assert_500_sans_fuite(r).await;

    common::panne_de_base::retirer(&pool).await;
    rien_n_a_change(&app, &pool, "jules", u, &renouvellement).await;
}

/// Le haché du mot de passe de `u`, tel qu'il est en base.
async fn hache(pool: &MySqlPool, u: i64) -> String {
    sqlx::query_scalar("SELECT password_hash FROM users WHERE id = ?")
        .bind(u)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Pose l'état `actif` du compte `u`, sans passer par la route (les sessions
/// restent telles quelles).
async fn poser_actif(pool: &MySqlPool, u: i64, actif: bool) {
    let r = sqlx::query("UPDATE users SET active = ? WHERE id = ?")
        .bind(actif)
        .bind(u)
        .execute(pool)
        .await
        .unwrap();
    assert_eq!(r.rows_affected(), 1, "l'état du compte est posé");
}

/// Le changement de mot de passe est refusé à un compte inactif : 401
/// `UNAUTHENTICATED`, mot de passe inchangé, aucune entrée, aucun cookie, aucune
/// session de plus. Témoin positif : le compte réactivé, la même requête aboutit.
/// Mutation tuée : la condition `active = TRUE` retirée de l'écriture du mot de passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn changement_refuse_a_un_compte_inactif(pool: MySqlPool) {
    let u = utilisateur(&pool, "karl", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, renouvellement) = app.session("karl").await;
    let avant = hache(&pool, u).await;
    poser_actif(&pool, u, false).await;

    let r = app.changer_mdp(&acces, MDP, NOUVEAU_MDP).await;
    assert_eq!(r.status(), 401);
    assert!(
        r.headers().get_all("set-cookie").iter().next().is_none(),
        "aucun cookie"
    );
    let b: Value = r.json().await.unwrap();
    assert_eq!(code(&b), "UNAUTHENTICATED");
    assert_eq!(hache(&pool, u).await, avant, "mot de passe inchangé");
    assert!(
        entrees(&pool, PASSWORD_CHANGED).await.is_empty(),
        "aucune entrée auth.password_changed"
    );
    assert!(
        session_ouverte(&pool, u, &renouvellement).await,
        "la session d'origine n'est pas touchée"
    );
    let sessions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ?")
        .bind(u)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sessions, 1, "aucune session de plus");

    // Témoin positif : le refus tient à l'état du compte, non au montage.
    poser_actif(&pool, u, true).await;
    let r = app.changer_mdp(&acces, MDP, NOUVEAU_MDP).await;
    assert_eq!(r.status(), 200, "compte actif : le changement aboutit");
    assert_eq!(entrees(&pool, PASSWORD_CHANGED).await.len(), 1);
}

/// Un troisième mot de passe, posé par une autre écriture pendant la requête.
const AUTRE_MDP: &str = "autre-mot-de-passe-113-3";

/// Attend (dix secondes au plus) qu'une autre connexion de la base de test
/// exécute une requête qui répond à `motif` (`LIKE`) — en attente d'un verrou,
/// pour une requête qui finirait en microsecondes. Sonde `PROCESSLIST` (patron
/// de `credit_card_e2e.rs`) ; le texte montre les `?`.
async fn attendre_requete_en_cours(pool: &MySqlPool, motif: &str) {
    for _ in 0..200 {
        let n: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM information_schema.PROCESSLIST \
             WHERE DB = DATABASE() AND ID <> CONNECTION_ID() AND INFO LIKE ?",
        )
        .bind(motif)
        .fetch_one(pool)
        .await
        .unwrap();
        if n > 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("aucune requête en cours ne répond à {motif:?}");
}

/// Le changement de mot de passe est refusé si le mot de passe du compte a été
/// changé entre-temps : 401 `UNAUTHENTICATED`, le mot de passe posé entre-temps
/// reste, aucune entrée, aucun cookie, aucune session de plus. Montage : une
/// autre écriture du mot de passe est tenue ouverte, la requête l'attend (vue en
/// attente par la sonde), puis l'écriture est validée. Témoin positif : la même
/// demande, faite avec le mot de passe désormais courant, aboutit.
/// Mutation tuée : la condition sur le mot de passe courant retirée de l'écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn changement_refuse_si_le_mot_de_passe_a_change_entre_temps(pool: MySqlPool) {
    let u = utilisateur(&pool, "lena", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, renouvellement) = app.session("lena").await;
    let entre_temps = hash_password(AUTRE_MDP).unwrap();

    let mut tenue = pool.begin().await.unwrap();
    let r = sqlx::query("UPDATE users SET password_hash = ?, version = version + 1 WHERE id = ?")
        .bind(&entre_temps)
        .bind(u)
        .execute(&mut *tenue)
        .await
        .unwrap();
    assert_eq!(r.rows_affected(), 1, "montage : l'autre écriture est tenue");

    let demande = app
        .client
        .put(app.url("/api/v1/auth/password"))
        .bearer_auth(&acces)
        .json(&json!({ "currentPassword": MDP, "newPassword": NOUVEAU_MDP }));
    let tache = tokio::spawn(async move { demande.send().await.unwrap() });
    attendre_requete_en_cours(&pool, "UPDATE users SET password_hash%").await;
    tenue.commit().await.unwrap();

    let r = tache.await.unwrap();
    assert_eq!(r.status(), 401);
    assert!(
        r.headers().get_all("set-cookie").iter().next().is_none(),
        "aucun cookie"
    );
    let b: Value = r.json().await.unwrap();
    assert_eq!(code(&b), "UNAUTHENTICATED");
    assert_eq!(
        hache(&pool, u).await,
        entre_temps,
        "le mot de passe posé entre-temps reste"
    );
    assert!(
        entrees(&pool, PASSWORD_CHANGED).await.is_empty(),
        "aucune entrée auth.password_changed"
    );
    assert!(
        session_ouverte(&pool, u, &renouvellement).await,
        "la session d'origine n'est pas touchée"
    );
    let sessions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ?")
        .bind(u)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sessions, 1, "aucune session de plus");

    // Témoin positif : le refus tient au mot de passe changé, non au montage.
    let r = app.changer_mdp(&acces, AUTRE_MDP, NOUVEAU_MDP).await;
    assert_eq!(
        r.status(),
        200,
        "mot de passe courant : le changement aboutit"
    );
    assert_eq!(entrees(&pool, PASSWORD_CHANGED).await.len(), 1);
}

/// AC7 — après le refus d'une clé : mot de passe inchangé, aucune entrée.
async fn cle_refusee_rien_d_ecrit(app: &App, pool: &MySqlPool, nom: &str, r: reqwest::Response) {
    assert_eq!(r.status(), 401);
    assert!(
        r.headers().get_all("set-cookie").iter().next().is_none(),
        "aucun cookie"
    );
    let b: Value = r.json().await.unwrap();
    assert_eq!(code(&b), "UNAUTHENTICATED");
    assert!(entrees(pool, PASSWORD_CHANGED).await.is_empty());
    assert_eq!(app.login(nom, MDP).await.status(), 200, "inchangé");
}

/// AC7 — une clé `read-write` révoquée : 401 sur `PUT /auth/password`.
/// Non-régression, sans mutation propre (prédicat tué par `revoked_pat_returns_401`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_cle_revoquee_est_refusee_sur_le_mot_de_passe(pool: MySqlPool) {
    utilisateur(&pool, "karim", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, _) = app.session("karim").await;
    let (id, rw) =
        common::create_key_via_http(&app.client, &app.base, &acces, "rw", "read-write").await;
    let r = app
        .client
        .delete(app.url(&format!("/api/v1/settings/api-keys/{id}")))
        .bearer_auth(&acces)
        .json(&json!({ "version": 1 }))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204, "révocation");

    let r = app.changer_mdp(&rw, MDP, NOUVEAU_MDP).await;
    cle_refusee_rien_d_ecrit(&app, &pool, "karim", r).await;
}

/// AC7 — une clé `read-write` échue : 401 sur `PUT /auth/password`.
/// Non-régression, sans mutation propre (prédicat tué par `expired_pat_returns_401`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_cle_echue_est_refusee_sur_le_mot_de_passe(pool: MySqlPool) {
    utilisateur(&pool, "laure", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, _) = app.session("laure").await;
    let (id, rw) =
        common::create_key_via_http(&app.client, &app.base, &acces, "rw", "read-write").await;
    let r = sqlx::query("UPDATE api_keys SET expires_at = NOW(3) - INTERVAL 1 DAY WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(r.rows_affected(), 1, "montage : clé échue");

    let r = app.changer_mdp(&rw, MDP, NOUVEAU_MDP).await;
    cle_refusee_rien_d_ecrit(&app, &pool, "laure", r).await;
}

/// AC7 — une clé du serveur MCP, active : 401 sur `PUT /auth/password`.
/// Non-régression, sans mutation propre (aucune ligne isolée ne la refuse).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_cle_mcp_est_refusee_sur_le_mot_de_passe(pool: MySqlPool) {
    let u = utilisateur(&pool, "maya", Role::Admin).await;
    let company_id: i64 = sqlx::query_scalar("SELECT company_id FROM users WHERE id = ?")
        .bind(u)
        .fetch_one(&pool)
        .await
        .unwrap();
    let app = lancer(pool.clone()).await;
    let (_, jeton) = common::mcp::cle(
        &pool,
        company_id,
        u,
        &[McpScope::BooksRead],
        SendValidation::Exempt,
    )
    .await;
    assert!(jeton.starts_with("kesh_mcp_"), "montage : jeton MCP");

    let r = app.changer_mdp(&jeton, MDP, NOUVEAU_MDP).await;
    cle_refusee_rien_d_ecrit(&app, &pool, "maya", r).await;
}

// ---------------------------------------------------------------------------
// AC-3 — le vol de jeton
// ---------------------------------------------------------------------------

/// Fait échoir un jeton non révoqué : c'est ainsi que finit une session inactive, dont
/// la ligne reste à `revoked_at IS NULL` jusqu'à la purge du démarrage.
async fn faire_echoir(pool: &MySqlPool, jeton: &str) {
    let r = sqlx::query(
        "UPDATE refresh_tokens SET expires_at = NOW(3) - INTERVAL 1 HOUR WHERE token = ?",
    )
    .bind(token_digest(jeton))
    .execute(pool)
    .await
    .unwrap();
    assert_eq!(r.rows_affected(), 1, "le jeton est bien échu");
}

/// Les lignes de l'utilisateur encore à `revoked_at IS NULL`.
async fn non_revoquees(pool: &MySqlPool, u: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND revoked_at IS NULL",
    )
    .bind(u)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// M-E1 — `revoked_sessions` compte les sessions vivantes : une ligne échue à côté de
/// deux vivantes est révoquée, sans être comptée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_session_echue_n_est_pas_comptee(pool: MySqlPool) {
    let u = utilisateur(&pool, "marc", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt_a) = app.session("marc").await;
    let (_, rt_echu) = app.session("marc").await;
    let (_, _rt_c) = app.session("marc").await;
    jeton_rejouable(&app, &pool, &rt_a).await;
    faire_echoir(&pool, &rt_echu).await;
    assert_eq!(non_revoquees(&pool, u).await, 3, "montage : trois lignes");

    assert_eq!(app.refresh(&rt_a).await.status(), 401);

    let e = entrees(&pool, SESSION_THEFT).await;
    assert_eq!(e.len(), 1, "une entrée");
    let d: Value = serde_json::from_slice(e[0].4.as_ref().unwrap()).unwrap();
    assert_eq!(
        d,
        json!({ "revoked_sessions": 2 }),
        "deux sessions vivantes"
    );
    assert_eq!(
        non_revoquees(&pool, u).await,
        0,
        "la ligne échue est révoquée aussi"
    );
}

/// M-E1 — aucune session vivante : rien à annoncer, aucune entrée ; la ligne échue est
/// tout de même révoquée, et le rejeu reste un 401.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sans_session_vivante_aucune_entree(pool: MySqlPool) {
    let u = utilisateur(&pool, "nina", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("nina").await;
    let r = app.refresh(&rt).await;
    assert_eq!(r.status(), 200, "rotation");
    let neuf = common::refresh_cookie(&r);
    reculer_rotation(&pool, &rt).await;
    faire_echoir(&pool, &neuf).await;
    assert_eq!(
        non_revoquees(&pool, u).await,
        1,
        "montage : une ligne échue"
    );

    assert_eq!(app.refresh(&rt).await.status(), 401);

    assert!(entrees(&pool, SESSION_THEFT).await.is_empty());
    assert_eq!(non_revoquees(&pool, u).await, 0, "révoquée quand même");
}

/// L-E5 — un rejeu après une reconnexion du titulaire révoque une session neuve : il
/// s'écrit donc de nouveau. La borne est d'une entrée par lot de sessions.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_rejeu_apres_reconnexion_s_ecrit_de_nouveau(pool: MySqlPool) {
    utilisateur(&pool, "olga", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("olga").await;
    jeton_rejouable(&app, &pool, &rt).await;
    assert_eq!(app.refresh(&rt).await.status(), 401);
    assert_eq!(entrees(&pool, SESSION_THEFT).await.len(), 1);

    let _ = app.session("olga").await;
    assert_eq!(app.refresh(&rt).await.status(), 401);

    let e = entrees(&pool, SESSION_THEFT).await;
    assert_eq!(e.len(), 2, "une entrée par lot de sessions");
    let d: Value = serde_json::from_slice(e[1].4.as_ref().unwrap()).unwrap();
    assert_eq!(d, json!({ "revoked_sessions": 1 }));
}

/// AC-3 — rejeu hors de la grâce : une entrée attribuée au titulaire, le nombre
/// de sessions révoquées juste, 401 inchangé. Second rejeu : 401, rien de plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn vol_de_jeton_une_entree_puis_plus_rien(pool: MySqlPool) {
    let u = utilisateur(&pool, "eve", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt_a) = app.session("eve").await;
    let (_, _rt_b) = app.session("eve").await;
    // Deux sessions actives après la rotation : le jeton neuf de A, et B.
    jeton_rejouable(&app, &pool, &rt_a).await;

    let r = app.refresh(&rt_a).await;
    assert_eq!(r.status(), 401);
    let corps_premier: Value = r.json().await.unwrap();

    let e = entrees(&pool, SESSION_THEFT).await;
    assert_eq!(e.len(), 1, "une entrée");
    let (user_id, entity_type, entity_id, actor_type, details) = &e[0];
    assert_eq!(*user_id, u, "attribuée au titulaire de la session");
    assert_eq!(entity_type, "user");
    assert_eq!(*entity_id, u);
    assert_eq!(actor_type, "user");
    let d: Value = serde_json::from_slice(details.as_ref().unwrap()).unwrap();
    assert_eq!(d, json!({ "revoked_sessions": 2 }));

    // Second rejeu du même jeton : aucune session ne reste, rien ne s'écrit.
    let r = app.refresh(&rt_a).await;
    assert_eq!(r.status(), 401);
    let corps_second: Value = r.json().await.unwrap();
    assert_eq!(corps_premier, corps_second, "même réponse");
    assert_eq!(entrees(&pool, SESSION_THEFT).await.len(), 1, "rien de plus");
}

/// AC-3 — si l'entrée est refusée, le 401 et la révocation tiennent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn vol_de_jeton_entree_impossible_la_revocation_tient(pool: MySqlPool) {
    let u = utilisateur(&pool, "fanny", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("fanny").await;
    jeton_rejouable(&app, &pool, &rt).await;
    sqlx::raw_sql(
        "CREATE TRIGGER t_337_vol BEFORE INSERT ON audit_log FOR EACH ROW \
         BEGIN IF NEW.action = 'auth.session_theft_detected' THEN \
         SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '33-7 best effort'; END IF; END",
    )
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(app.refresh(&rt).await.status(), 401);

    sqlx::raw_sql("DROP TRIGGER t_337_vol")
        .execute(&pool)
        .await
        .unwrap();
    assert!(entrees(&pool, SESSION_THEFT).await.is_empty());
    let actifs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND revoked_at IS NULL",
    )
    .bind(u)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(actifs, 0, "révocation faite");
}

/// AC-3 — rejeu dans la grâce : aucune entrée (et sessions intactes).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rejeu_dans_la_grace_aucune_entree(pool: MySqlPool) {
    utilisateur(&pool, "gaston", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("gaston").await;
    assert_eq!(app.refresh(&rt).await.status(), 200, "rotation");

    assert_eq!(app.refresh(&rt).await.status(), 401, "rejeu dans la grâce");
    assert!(entrees(&pool, SESSION_THEFT).await.is_empty());
}

/// AC-3 — refus simple (jeton révoqué par une déconnexion) : aucune entrée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn jeton_de_session_fermee_aucune_entree(pool: MySqlPool) {
    utilisateur(&pool, "helene", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("helene").await;
    let r = app
        .client
        .post(app.url("/api/v1/auth/logout"))
        .json(&json!({ "refreshToken": rt }))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204, "déconnexion");

    assert_eq!(app.refresh(&rt).await.status(), 401);
    assert!(entrees(&pool, SESSION_THEFT).await.is_empty());
}

// ---------------------------------------------------------------------------
// AC-4 — ce qui ne se trace pas, avec sa sonde positive
// ---------------------------------------------------------------------------

/// AC-4 — connexion, renouvellement, battement, déconnexion : aucune écriture au
/// journal. **Sonde positive** : le vol de jeton, sur la même table et la même
/// requête de comptage, en écrit une — sans quoi « 0 » pourrait venir d'un
/// comptage mort.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_gestes_de_session_ne_se_tracent_pas(pool: MySqlPool) {
    utilisateur(&pool, "ines", Role::Comptable).await;
    let app = lancer(pool.clone()).await;

    let (_, rt) = app.session("ines").await;
    let r = app.refresh(&rt).await;
    assert_eq!(r.status(), 200, "renouvellement ordinaire");
    let rt2 = common::refresh_cookie(&r);
    let b: Value = r.json().await.unwrap();
    let acces = b["accessToken"].as_str().unwrap().to_string();
    let r = app
        .client
        .post(app.url("/api/v1/auth/activity"))
        .header(
            "Cookie",
            format!("kesh_access_token={acces}; kesh_refresh_token={rt2}"),
        )
        .json(&json!({ "idleMs": 0 }))
        .send()
        .await
        .unwrap();
    assert!(r.status().is_success(), "battement : {}", r.status());
    let r = app
        .client
        .post(app.url("/api/v1/auth/logout"))
        .json(&json!({ "refreshToken": rt2 }))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204, "déconnexion");
    assert_eq!(common::audit_count(&pool).await, 0, "aucune entrée");

    // La sonde positive.
    let (_, rt3) = app.session("ines").await;
    jeton_rejouable(&app, &pool, &rt3).await;
    assert_eq!(app.refresh(&rt3).await.status(), 401);
    assert_eq!(common::audit_count(&pool).await, 1, "le vol, lui, s'écrit");
}

// ---------------------------------------------------------------------------
// AC-5 — le vocabulaire
// ---------------------------------------------------------------------------

/// AC-5 — les deux actions se filtrent à l'écran : la route de vocabulaire les
/// rend, traduites.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_deux_actions_sont_au_vocabulaire(pool: MySqlPool) {
    utilisateur(&pool, "julie", Role::Admin).await;
    let app = lancer(pool.clone()).await;
    let (acces, _) = app.session("julie").await;

    let r = app
        .client
        .get(app.url("/api/v1/audit-log/vocabulary"))
        .bearer_auth(&acces)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let b: Value = r.json().await.unwrap();
    let actions = b["actions"].as_array().unwrap();
    for code in [PASSWORD_CHANGED, SESSION_THEFT] {
        let a = actions
            .iter()
            .find(|a| a["code"] == code)
            .unwrap_or_else(|| panic!("{code} absente du vocabulaire"));
        assert_ne!(a["label"], code, "{code} : un libellé, non le code brut");
    }
}

// ---------------------------------------------------------------------------
// Story 113-6a (#958) — le renouvellement et la réinitialisation d'urgence
// s'écrivent d'un bloc ; le renouvellement et les gestes qui ferment les
// sessions d'un compte suivent une même règle.
// ---------------------------------------------------------------------------

const SONDE_COMPTE_EXCLUSIVE: &str = "SELECT id FROM users WHERE id = ? FOR UPDATE NOWAIT";
const SONDE_COMPTE_PARTAGEE: &str = "SELECT id FROM users WHERE id = ? LOCK IN SHARE MODE NOWAIT";
const SONDE_SESSION: &str = "SELECT id FROM refresh_tokens WHERE id = ? FOR UPDATE NOWAIT";

/// Lance `POST /auth/refresh` dans une tâche, pour l'observer pendant qu'elle court.
fn renouvellement_en_tache(app: &App, jeton: &str) -> tokio::task::JoinHandle<reqwest::Response> {
    let demande = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({ "refreshToken": jeton }));
    tokio::spawn(async move { demande.send().await.unwrap() })
}

fn sans_cookie(r: &reqwest::Response) -> bool {
    r.headers().get_all("set-cookie").iter().next().is_none()
}

/// L'identifiant de la session du `jeton`.
async fn id_session(pool: &MySqlPool, jeton: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM refresh_tokens WHERE token = ?")
        .bind(token_digest(jeton))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Un refus du renouvellement : 401 `INVALID_REFRESH_TOKEN`, sans cookie.
async fn assert_renouvellement_refuse(r: reqwest::Response) {
    assert_eq!(r.status(), 401, "le renouvellement est refusé");
    assert!(sans_cookie(&r), "aucun cookie");
    let b: Value = r.json().await.unwrap();
    assert_eq!(code(&b), "INVALID_REFRESH_TOKEN");
}

/// AC1 — une session fermée par un geste ne se renouvelle pas : 401, aucun
/// cookie, aucune session vivante. Le geste (mot de passe, puis fermeture des
/// sessions du compte, par les fonctions du dépôt) est validé pendant que le
/// renouvellement court.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn renouvellement_refuse_une_session_fermee(pool: MySqlPool) {
    let u = utilisateur(&pool, "rene", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("rene").await;
    let nouveau = hash_password(NOUVEAU_MDP).unwrap();

    let mut geste = pool.begin().await.unwrap();
    users::update_password_in_tx(&mut geste, u, &nouveau)
        .await
        .unwrap();
    kesh_db::repositories::refresh_tokens::revoke_all_for_user_in_tx(
        &mut geste,
        u,
        "password_change",
    )
    .await
    .unwrap();

    let tache = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
    assert!(
        vue,
        "le renouvellement est retenu à la création de sa session"
    );
    geste.commit().await.unwrap();

    assert_renouvellement_refuse(tache.await.unwrap()).await;
    assert_eq!(non_revoquees(&pool, u).await, 0, "aucune session vivante");
}

/// AC2 — une erreur de la base à la création de la session neuve : 500 sans
/// texte interne, aucun cookie, et rien n'a changé — la session se renouvelle
/// encore, une fois la cause levée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn renouvellement_inchange_si_la_creation_echoue(pool: MySqlPool) {
    let u = utilisateur(&pool, "sami", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("sami").await;
    common::panne_de_base::poser(&pool, "INSERT", "refresh_tokens", "user_id", &u.to_string())
        .await;

    let r = app.refresh(&rt).await;
    assert!(sans_cookie(&r), "aucun cookie");
    common::panne_de_base::assert_500_sans_fuite(r).await;
    assert!(
        session_ouverte(&pool, u, &rt).await,
        "la session présentée n'est pas touchée"
    );

    common::panne_de_base::retirer(&pool).await;
    assert_eq!(
        app.refresh(&rt).await.status(),
        200,
        "la cause levée, la session se renouvelle"
    );
}

/// La règle commune, premier cas : tant qu'un geste tient le compte, le
/// renouvellement attend sans avoir touché la session présentée ; il aboutit
/// ensuite.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn renouvellement_suit_la_regle_commune_premier_cas(pool: MySqlPool) {
    let u = utilisateur(&pool, "tara", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("tara").await;
    let session = id_session(&pool, &rt).await;

    let mut geste = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM users WHERE id = ? FOR UPDATE")
        .bind(u)
        .fetch_one(&mut *geste)
        .await
        .unwrap();

    let tache = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
    assert!(vue, "le renouvellement attend le geste");
    assert!(
        session_ouverte(&pool, u, &rt).await,
        "pendant l'attente, la session présentée n'est pas fermée"
    );
    assert!(
        kesh_db::test_fixtures::sonde_verrou_nowait(&pool, SONDE_SESSION, session).await,
        "pendant l'attente, la session présentée n'est pas retenue"
    );
    geste.commit().await.unwrap();

    assert_eq!(tache.await.unwrap().status(), 200);
}

/// La règle commune, second cas : pendant que le renouvellement crée sa session,
/// le compte est retenu contre un geste qui fermerait ses sessions, et reste
/// lisible par un autre renouvellement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn renouvellement_suit_la_regle_commune_second_cas(pool: MySqlPool) {
    let u = utilisateur(&pool, "ugo", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("ugo").await;
    common::barriere::marquer_session(&pool, &rt).await;
    let barriere = common::barriere::poser(&pool).await;

    let tache = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
    assert!(
        vue,
        "le renouvellement est retenu à la création de sa session"
    );
    assert!(
        !kesh_db::test_fixtures::sonde_verrou_nowait(&pool, SONDE_COMPTE_EXCLUSIVE, u).await,
        "pendant la création, le compte est retenu contre un geste"
    );
    assert!(
        kesh_db::test_fixtures::sonde_verrou_nowait(&pool, SONDE_COMPTE_PARTAGEE, u).await,
        "pendant la création, le compte reste lisible par un autre renouvellement"
    );
    barriere.lever().await;

    assert_eq!(tache.await.unwrap().status(), 200);
    common::barriere::retirer(&pool).await;
}

/// AC3 — un renouvellement et un changement de mot de passe du même compte,
/// lancés ensemble sur les routes réelles : les deux aboutissent, la session
/// créée par le renouvellement est fermée par le changement, et le compte n'a
/// plus qu'une session vivante, celle du changement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn renouvellement_et_changement_de_mot_de_passe_aboutissent(pool: MySqlPool) {
    let u = utilisateur(&pool, "vera", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, rt) = app.session("vera").await;
    common::barriere::marquer_session(&pool, &rt).await;
    let barriere = common::barriere::poser(&pool).await;

    let renouvellement = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 1, || renouvellement.is_finished()).await;
    assert!(
        vue,
        "le renouvellement est retenu à la création de sa session"
    );
    let demande = app
        .client
        .put(app.url("/api/v1/auth/password"))
        .bearer_auth(&acces)
        .json(&json!({ "currentPassword": MDP, "newPassword": NOUVEAU_MDP }));
    let geste = tokio::spawn(async move { demande.send().await.unwrap() });
    let vue = common::barriere::en_attente(&pool, 2, || geste.is_finished()).await;
    assert!(
        vue,
        "le changement de mot de passe attend le renouvellement"
    );
    barriere.lever().await;

    let r = renouvellement.await.unwrap();
    assert_eq!(r.status(), 200, "le renouvellement aboutit");
    let neuve = common::refresh_cookie(&r);
    let g = geste.await.unwrap();
    assert_eq!(g.status(), 200, "le changement de mot de passe aboutit");
    let du_geste = common::refresh_cookie(&g);
    common::barriere::retirer(&pool).await;

    let motif: Option<String> =
        sqlx::query_scalar("SELECT revoked_reason FROM refresh_tokens WHERE token = ?")
            .bind(token_digest(&neuve))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        motif.as_deref(),
        Some("password_change"),
        "la session créée par le renouvellement est fermée par le changement"
    );
    assert_eq!(
        non_revoquees(&pool, u).await,
        1,
        "une seule session vivante"
    );
    assert!(
        session_ouverte(&pool, u, &du_geste).await,
        "celle du changement de mot de passe"
    );
}

/// AC4 — le rejeu d'un jeton déjà renouvelé suit la règle commune : il attend
/// le compte sans avoir touché aux sessions, puis rend 401, ferme les sessions
/// du compte et écrit son entrée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rejeu_suit_la_regle_commune(pool: MySqlPool) {
    let u = utilisateur(&pool, "willy", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt_a) = app.session("willy").await;
    let (_, rt_b) = app.session("willy").await;
    jeton_rejouable(&app, &pool, &rt_a).await;
    let vivante = id_session(&pool, &rt_b).await;

    let mut autre = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM users WHERE id = ? LOCK IN SHARE MODE")
        .bind(u)
        .fetch_one(&mut *autre)
        .await
        .unwrap();

    let tache = renouvellement_en_tache(&app, &rt_a);
    let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
    assert!(vue, "le rejeu attend le compte");
    assert!(
        kesh_db::test_fixtures::sonde_verrou_nowait(&pool, SONDE_SESSION, vivante).await,
        "pendant l'attente, les sessions du compte ne sont pas retenues"
    );
    autre.commit().await.unwrap();

    assert_renouvellement_refuse(tache.await.unwrap()).await;
    assert_eq!(non_revoquees(&pool, u).await, 0, "aucune session vivante");
    assert_eq!(entrees(&pool, SESSION_THEFT).await.len(), 1, "une entrée");
}

/// AC7 — un compte inactif ne renouvelle pas sa session, même si ses sessions
/// n'ont pas été fermées : 401, aucune session de plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn renouvellement_refuse_un_compte_inactif(pool: MySqlPool) {
    let u = utilisateur(&pool, "xena", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("xena").await;
    poser_actif(&pool, u, false).await;

    assert_renouvellement_refuse(app.refresh(&rt).await).await;
    let sessions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ?")
        .bind(u)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sessions, 1, "aucune session de plus");

    // Témoin positif : le refus tient à l'état du compte, non au montage.
    poser_actif(&pool, u, true).await;
    assert_eq!(app.refresh(&rt).await.status(), 200, "compte actif");
}

/// AC5 — si la fermeture des sessions échoue, la réinitialisation d'urgence
/// rend une erreur et rien n'a changé : l'ancien mot de passe vaut, le nouveau
/// non, aucune entrée, la session du compte vit. Ni l'erreur rendue ni le
/// journal ne portent le mot de passe ou son empreinte, et le message de succès
/// n'est pas écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reinitialisation_d_urgence_inchangee_si_la_fermeture_echoue(pool: MySqlPool) {
    let u = utilisateur(&pool, "admin", Role::Admin).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("admin").await;
    let avant = hache(&pool, u).await;
    let config = config();
    let mdp_env = config
        .admin_password
        .clone()
        .expect("mot de passe de secours");
    common::panne_de_base::poser(
        &pool,
        "UPDATE",
        "refresh_tokens",
        "revoked_reason",
        "'password_change'",
    )
    .await;

    let capture = common::capture_trace::CaptureTrace::installer();
    let rendu = kesh_api::auth::bootstrap::ensure_admin_user(&pool, &config).await;
    common::panne_de_base::retirer(&pool).await;

    assert!(rendu.is_err(), "la réinitialisation rend une erreur");
    let e = rendu.unwrap_err();
    for texte in [format!("{e}"), format!("{e:?}")] {
        assert!(!texte.contains(&mdp_env), "mot de passe dans l'erreur");
        assert!(!texte.contains("$argon2"), "empreinte dans l'erreur");
    }
    capture.exiger("Recovery break-glass");
    capture.exiger_absent(&mdp_env);
    capture.exiger_absent("$argon2");
    capture.exiger_absent("Recovery effectué");
    drop(capture);

    assert_eq!(hache(&pool, u).await, avant, "mot de passe inchangé");
    assert_eq!(app.login("admin", MDP).await.status(), 200, "l'ancien vaut");
    assert_eq!(
        app.login("admin", &mdp_env).await.status(),
        401,
        "le nouveau ne vaut pas"
    );
    assert!(
        entrees(&pool, "admin_break_glass_reset").await.is_empty(),
        "aucune entrée"
    );
    assert!(session_ouverte(&pool, u, &rt).await, "la session vit");
}

/// AC2 — une erreur de la base au renouvellement s'écrit au journal du serveur
/// avec le nom de l'opération et de son étape.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn erreur_du_renouvellement_nomme_l_operation(pool: MySqlPool) {
    let u = utilisateur(&pool, "yann", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("yann").await;
    let (_, rt_rejoue) = app.session("yann").await;
    jeton_rejouable(&app, &pool, &rt_rejoue).await;
    let capture = common::capture_trace::CaptureTrace::installer();

    // La création de la session neuve.
    common::panne_de_base::poser(&pool, "INSERT", "refresh_tokens", "user_id", &u.to_string())
        .await;
    let r = app.refresh(&rt).await;
    common::panne_de_base::retirer(&pool).await;
    assert_eq!(r.status(), 500);
    capture.exiger("refresh");
    capture.exiger_ensemble(&["ERROR", "refresh create"]);

    // La fermeture des sessions, au rejeu d'un jeton déjà renouvelé.
    common::panne_de_base::poser(
        &pool,
        "UPDATE",
        "refresh_tokens",
        "revoked_reason",
        "'theft_detected'",
    )
    .await;
    let r = app.refresh(&rt_rejoue).await;
    common::panne_de_base::retirer(&pool).await;
    assert_eq!(r.status(), 500);
    capture.exiger_ensemble(&["ERROR", "refresh replay revoke"]);
}

/// Deux renouvellements du même jeton, lancés ensemble : un seul aboutit,
/// l'autre rend 401 ; la session neuve vit, et rien ne s'écrit au journal
/// d'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_renouvellements_du_meme_jeton_un_seul_aboutit(pool: MySqlPool) {
    let u = utilisateur(&pool, "zoe", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("zoe").await;
    common::barriere::marquer_session(&pool, &rt).await;
    let barriere = common::barriere::poser(&pool).await;

    let premier = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 1, || premier.is_finished()).await;
    assert!(
        vue,
        "le premier renouvellement est retenu à la création de sa session"
    );
    let second = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 2, || second.is_finished()).await;
    assert!(vue, "le second renouvellement attend le premier");
    barriere.lever().await;

    let r = premier.await.unwrap();
    assert_eq!(r.status(), 200, "le premier aboutit");
    let neuve = common::refresh_cookie(&r);
    assert_renouvellement_refuse(second.await.unwrap()).await;
    common::barriere::retirer(&pool).await;

    assert!(
        session_ouverte(&pool, u, &neuve).await,
        "la session neuve vit"
    );
    assert!(
        entrees(&pool, SESSION_THEFT).await.is_empty(),
        "aucune entrée auth.session_theft_detected"
    );
}

// ---------------------------------------------------------------------------
// Story 113-6b (#958) — la connexion et la déconnexion s'écrivent d'un bloc,
// le réglage « rester connecté » se lit dans la transaction qui ouvre la
// session, et le battement désigne la session par son identifiant.
// ---------------------------------------------------------------------------

/// Lance une demande dans une tâche, pour l'observer pendant qu'elle court.
fn en_tache(demande: reqwest::RequestBuilder) -> tokio::task::JoinHandle<reqwest::Response> {
    tokio::spawn(async move { demande.send().await.unwrap() })
}

/// La demande de connexion, « rester connecté » compris.
fn connexion(app: &App, nom: &str, mdp: &str, rester_connecte: bool) -> reqwest::RequestBuilder {
    app.client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": nom, "password": mdp, "rememberDevice": rester_connecte }))
}

/// La demande de déconnexion de la session du `jeton`.
fn deconnexion(app: &App, jeton: &str) -> reqwest::RequestBuilder {
    app.client
        .post(app.url("/api/v1/auth/logout"))
        .json(&json!({ "refreshToken": jeton }))
}

/// La demande de battement de la session du `jeton`, sous le jeton d'accès `acces`.
fn battement(app: &App, acces: &str, jeton: &str) -> reqwest::RequestBuilder {
    app.client
        .post(app.url("/api/v1/auth/activity"))
        .header(
            "Cookie",
            format!("kesh_access_token={acces}; kesh_refresh_token={jeton}"),
        )
        .json(&json!({ "idleMs": 0 }))
}

/// Un refus de la connexion : 401 `INVALID_CREDENTIALS`, sans cookie.
async fn assert_connexion_refusee(r: reqwest::Response) {
    assert_eq!(r.status(), 401, "la connexion est refusée");
    assert!(sans_cookie(&r), "aucun cookie");
    let b: Value = r.json().await.unwrap();
    assert_eq!(code(&b), "INVALID_CREDENTIALS");
}

/// Une déconnexion aboutie : 204, et les deux cookies expirés.
fn assert_deconnexion_aboutie(r: &reqwest::Response) {
    assert_eq!(r.status(), 204, "la déconnexion aboutit");
    let cookies: Vec<&str> = r
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|c| c.to_str().ok())
        .collect();
    for nom in ["kesh_access_token=;", "kesh_refresh_token=;"] {
        assert!(
            cookies
                .iter()
                .any(|c| c.starts_with(nom) && c.contains("Max-Age=0")),
            "le cookie {nom} est expiré : {cookies:?}"
        );
    }
}

/// Le nombre de sessions du compte, ouvertes ou non.
async fn sessions(pool: &MySqlPool, u: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ?")
        .bind(u)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Le motif de fermeture de la session du `jeton`.
async fn motif(pool: &MySqlPool, jeton: &str) -> Option<String> {
    sqlx::query_scalar("SELECT revoked_reason FROM refresh_tokens WHERE token = ?")
        .bind(token_digest(jeton))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Une session du compte, écrite par SQL ; `n` la distingue des autres.
async fn session_par_sql(pool: &MySqlPool, u: i64, n: u32) {
    sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token, expires_at) \
         VALUES (?, ?, '2031-01-02 03:04:05')",
    )
    .bind(u)
    .bind(format!("00000000-0000-0000-0000-{n:012}"))
    .execute(pool)
    .await
    .unwrap();
}

/// Le montage des tests qui jouent un geste pendant un renouvellement : la session
/// du jeton rendu, marquée pour la barrière, et soixante autres sessions du compte.
///
/// ⚠️ Le montage est fixe : les autres sessions s'écrivent par
/// [`session_par_sql`], jamais par la route de connexion. Le choix du jeton fait
/// partie du montage : ne pas le simplifier.
async fn session_du_croisement(pool: &MySqlPool, u: i64) -> String {
    let jeton = loop {
        let candidat = uuid::Uuid::new_v4().to_string();
        if token_digest(&candidat).starts_with("fff") {
            break candidat;
        }
    };
    kesh_db::repositories::refresh_tokens::create(
        pool,
        kesh_db::entities::NewRefreshToken {
            user_id: u,
            token: jeton.clone(),
            expires_at: (chrono::Utc::now() + TimeDelta::hours(1)).naive_utc(),
            remember_device: false,
        },
    )
    .await
    .unwrap();
    for n in 1..=60 {
        session_par_sql(pool, u, n).await;
    }
    sqlx::raw_sql("ANALYZE TABLE refresh_tokens")
        .execute(pool)
        .await
        .unwrap();
    common::barriere::marquer_session(pool, &jeton).await;
    jeton
}

/// Un jeton d'accès du compte, sans passer par la connexion.
async fn acces_fabrique(pool: &MySqlPool, u: i64) -> String {
    let compte = users::find_by_id(pool, u).await.unwrap().unwrap();
    kesh_api::auth::jwt::encode_session(
        u,
        compte.role,
        compte.company_id,
        SECRET_JWT.as_bytes(),
        TimeDelta::minutes(15),
        (chrono::Utc::now() + TimeDelta::hours(1)).timestamp(),
        false,
    )
    .unwrap()
}

/// Enregistre le réglage avec la fonction « rester connecté » activée.
async fn enregistrer_reglage(pool: &MySqlPool) {
    sqlx::query(
        "INSERT INTO _kesh_installation_settings \
         (id, session_idle_minutes, remember_device_enabled, remember_device_days, version) \
         VALUES (1, 60, TRUE, 30, 1)",
    )
    .execute(pool)
    .await
    .unwrap();
}

/// Ouvre une transaction qui tient la ligne du réglage.
async fn tenir_reglage(pool: &MySqlPool) -> sqlx::Transaction<'static, sqlx::MySql> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM _kesh_installation_settings WHERE id = 1 FOR UPDATE")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx
}

/// Coupe « rester connecté » dans la transaction de l'appelant.
async fn couper(tx: &mut sqlx::Transaction<'_, sqlx::MySql>) {
    sqlx::query(
        "UPDATE _kesh_installation_settings \
         SET remember_device_enabled = FALSE, version = version + 1 WHERE id = 1",
    )
    .execute(&mut **tx)
    .await
    .unwrap();
}

/// AC1 — la connexion relit le mot de passe du compte dans la transaction qui
/// ouvre la session : changé entre-temps, elle est refusée comme un mauvais mot
/// de passe, et comptée par le limiteur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn connexion_relit_le_mot_de_passe_du_compte(pool: MySqlPool) {
    let u = utilisateur(&pool, "aline", Role::Comptable).await;
    let app = lancer_avec(pool.clone(), config_avec_seuil(5)).await;
    for _ in 0..4 {
        assert_eq!(app.login("aline", "mauvais-mdp-113").await.status(), 401);
    }
    let nouveau = hash_password(NOUVEAU_MDP).unwrap();

    let mut geste = pool.begin().await.unwrap();
    users::update_password_in_tx(&mut geste, u, &nouveau)
        .await
        .unwrap();
    kesh_db::repositories::refresh_tokens::revoke_all_for_user_in_tx(
        &mut geste,
        u,
        "password_change",
    )
    .await
    .unwrap();

    let tache = en_tache(connexion(&app, "aline", MDP, false));
    let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
    assert!(vue, "la connexion attend le geste");
    geste.commit().await.unwrap();

    assert_connexion_refusee(tache.await.unwrap()).await;
    assert_eq!(sessions(&pool, u).await, 0, "aucune session");

    let r = app.login("aline", NOUVEAU_MDP).await;
    assert_eq!(r.status(), 429, "le refus est compté par le limiteur");
    let b: Value = r.json().await.unwrap();
    assert_eq!(code(&b), "RATE_LIMITED");
}

/// AC1 — la connexion relit l'état du compte dans la transaction qui ouvre la
/// session : désactivé entre-temps, elle est refusée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn connexion_relit_l_etat_du_compte(pool: MySqlPool) {
    let u = utilisateur(&pool, "basile", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let compte = users::find_by_id(&pool, u).await.unwrap().unwrap();

    let mut geste = pool.begin().await.unwrap();
    users::update_role_and_active_in_tx(
        &mut geste,
        u,
        compte.version,
        kesh_db::entities::UserUpdate {
            role: compte.role,
            active: false,
            email: compte.email,
        },
    )
    .await
    .unwrap();
    kesh_db::repositories::refresh_tokens::revoke_all_for_user_in_tx(
        &mut geste,
        u,
        "admin_disable",
    )
    .await
    .unwrap();

    let tache = en_tache(connexion(&app, "basile", MDP, false));
    let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
    assert!(vue, "la connexion attend le geste");
    geste.commit().await.unwrap();

    assert_connexion_refusee(tache.await.unwrap()).await;
    assert_eq!(sessions(&pool, u).await, 0, "aucune session");
}

/// AC1 — la réponse et le jeton d'accès décrivent le compte lu dans la transaction
/// qui ouvre la session : son rôle changé entre-temps, ils portent le nouveau.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn connexion_rend_le_role_du_compte_relu(pool: MySqlPool) {
    let u = utilisateur(&pool, "blanche", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let compte = users::find_by_id(&pool, u).await.unwrap().unwrap();

    let mut geste = pool.begin().await.unwrap();
    users::update_role_and_active_in_tx(
        &mut geste,
        u,
        compte.version,
        kesh_db::entities::UserUpdate {
            role: Role::Consultation,
            active: true,
            email: compte.email,
        },
    )
    .await
    .unwrap();

    let tache = en_tache(connexion(&app, "blanche", MDP, false));
    let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
    assert!(vue, "la connexion attend le geste");
    geste.commit().await.unwrap();

    let r = tache.await.unwrap();
    assert_eq!(r.status(), 200, "la connexion aboutit");
    let b: Value = r.json().await.unwrap();
    assert_eq!(b["role"], "Consultation", "le rôle de la réponse");
    let jeton = kesh_api::auth::jwt::decode_session(
        b["accessToken"].as_str().unwrap(),
        SECRET_JWT.as_bytes(),
    )
    .unwrap();
    assert_eq!(
        jeton.claims.role,
        Role::Consultation.as_str(),
        "le rôle du jeton d'accès"
    );
}

/// AC1 — la session se crée dans la transaction qui lit le compte : pendant la
/// création, le compte est retenu contre un geste, et reste lisible par une
/// autre connexion.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn connexion_ouvre_la_session_sous_le_compte(pool: MySqlPool) {
    let u = utilisateur(&pool, "carmen", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let barriere = common::barriere::poser_si(&pool, "NEW.remember_device = TRUE").await;

    let tache = en_tache(connexion(&app, "carmen", MDP, true));
    let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
    assert!(vue, "la connexion est retenue à la création de sa session");
    assert!(
        !kesh_db::test_fixtures::sonde_verrou_nowait(&pool, SONDE_COMPTE_EXCLUSIVE, u).await,
        "pendant la création, le compte est retenu contre un geste"
    );
    assert!(
        kesh_db::test_fixtures::sonde_verrou_nowait(&pool, SONDE_COMPTE_PARTAGEE, u).await,
        "pendant la création, le compte reste lisible par une autre connexion"
    );
    barriere.lever().await;

    assert_eq!(tache.await.unwrap().status(), 200);
    common::barriere::retirer(&pool).await;
}

/// AC2 — une erreur de la base à la création de la session : 500 sans texte
/// interne, aucun cookie, aucune session ; le journal nomme l'opération et son
/// étape.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn connexion_inchangee_si_la_creation_echoue(pool: MySqlPool) {
    let u = utilisateur(&pool, "didier", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let capture = common::capture_trace::CaptureTrace::installer();
    common::panne_de_base::poser(&pool, "INSERT", "refresh_tokens", "user_id", &u.to_string())
        .await;

    let r = app.login("didier", MDP).await;
    common::panne_de_base::retirer(&pool).await;
    assert!(sans_cookie(&r), "aucun cookie");
    common::panne_de_base::assert_500_sans_fuite(r).await;
    assert_eq!(sessions(&pool, u).await, 0, "aucune session");
    capture.exiger_ensemble(&["ERROR", "login create"]);
}

/// AC4 — la connexion lit le réglage dans la transaction qui ouvre la session,
/// avant le compte : la fonction coupée entre-temps, la session ouverte est
/// ordinaire. Deux montages : réglage déjà enregistré, puis jamais enregistré.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn connexion_lit_le_reglage_avant_le_compte(pool: MySqlPool) {
    let u = utilisateur(&pool, "elsa", Role::Comptable).await;
    let app = lancer(pool.clone()).await;

    for enregistre in [true, false] {
        sqlx::raw_sql("DELETE FROM refresh_tokens; DELETE FROM _kesh_installation_settings")
            .execute(&pool)
            .await
            .unwrap();
        let mut coupure = if enregistre {
            enregistrer_reglage(&pool).await;
            tenir_reglage(&pool).await
        } else {
            let mut tx = pool.begin().await.unwrap();
            sqlx::query(
                "INSERT INTO _kesh_installation_settings \
                 (id, session_idle_minutes, remember_device_enabled, remember_device_days, \
                  version) VALUES (1, 60, TRUE, 30, 1)",
            )
            .execute(&mut *tx)
            .await
            .unwrap();
            tx
        };

        let tache = en_tache(connexion(&app, "elsa", MDP, true));
        let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
        assert!(
            vue,
            "la connexion attend le réglage (enregistré : {enregistre})"
        );
        assert!(
            kesh_db::test_fixtures::sonde_verrou_nowait(&pool, SONDE_COMPTE_EXCLUSIVE, u).await,
            "pendant l'attente, le compte n'est pas retenu"
        );
        assert_eq!(sessions(&pool, u).await, 0, "aucune session encore");
        couper(&mut coupure).await;
        coupure.commit().await.unwrap();

        let r = tache.await.unwrap();
        assert_eq!(r.status(), 200, "la demande est ignorée sans erreur");
        let b: Value = r.json().await.unwrap();
        assert_eq!(b["rememberDevice"], false, "la session est ordinaire");
        let marquees: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND remember_device = TRUE",
        )
        .bind(u)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(marquees, 0, "aucune session marquée");
        assert_eq!(sessions(&pool, u).await, 1, "une session ouverte");
    }
}

/// AC4 — le renouvellement lit le réglage dans sa transaction, avant le compte :
/// la fonction coupée entre-temps, la session marquée ne se renouvelle pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn renouvellement_lit_le_reglage_avant_le_compte(pool: MySqlPool) {
    let u = utilisateur(&pool, "fabrice", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    enregistrer_reglage(&pool).await;
    let r = connexion(&app, "fabrice", MDP, true).send().await.unwrap();
    assert_eq!(r.status(), 200, "connexion");
    let rt = common::refresh_cookie(&r);
    let session = id_session(&pool, &rt).await;
    let mut coupure = tenir_reglage(&pool).await;

    let tache = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
    assert!(vue, "le renouvellement attend le réglage");
    assert!(
        session_ouverte(&pool, u, &rt).await,
        "pendant l'attente, la session présentée n'est pas fermée"
    );
    assert!(
        kesh_db::test_fixtures::sonde_verrou_nowait(&pool, SONDE_SESSION, session).await,
        "pendant l'attente, la session présentée n'est pas retenue"
    );
    assert!(
        kesh_db::test_fixtures::sonde_verrou_nowait(&pool, SONDE_COMPTE_EXCLUSIVE, u).await,
        "pendant l'attente, le compte n'est pas retenu"
    );
    couper(&mut coupure).await;
    kesh_db::repositories::refresh_tokens::revoke_remembered_in_tx(
        &mut coupure,
        "admin_disable",
        chrono::Utc::now().naive_utc(),
    )
    .await
    .unwrap();
    coupure.commit().await.unwrap();

    assert_renouvellement_refuse(tache.await.unwrap()).await;
    assert_eq!(non_revoquees(&pool, u).await, 0, "aucune session vivante");
}

/// AC3 — une déconnexion qui présente un jeton déjà renouvelé ferme toutes les
/// sessions du compte, quel que soit l'âge du renouvellement ; celles des autres
/// comptes ne changent pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deconnexion_d_un_jeton_deja_renouvele(pool: MySqlPool) {
    let u = utilisateur(&pool, "gilles", Role::Comptable).await;
    let w = utilisateur(&pool, "hanna", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt_z) = app.session("hanna").await;

    for ancien in [false, true] {
        let (_, rt_b) = app.session("gilles").await;
        let (_, rt_e) = app.session("gilles").await;
        let r = app.refresh(&rt_b).await;
        assert_eq!(r.status(), 200, "renouvellement");
        let rt_c = common::refresh_cookie(&r);
        if ancien {
            reculer_rotation(&pool, &rt_b).await;
        }

        let r = deconnexion(&app, &rt_b).send().await.unwrap();
        assert_deconnexion_aboutie(&r);
        assert_eq!(
            non_revoquees(&pool, u).await,
            0,
            "aucune session vivante (renouvellement ancien : {ancien})"
        );
        for jeton in [&rt_c, &rt_e] {
            assert_eq!(motif(&pool, jeton).await.as_deref(), Some("logout"));
        }
        assert_eq!(motif(&pool, &rt_b).await.as_deref(), Some("rotation"));
        assert!(
            session_ouverte(&pool, w, &rt_z).await,
            "la session de l'autre compte vit"
        );
    }
}

/// AC3 — la déconnexion d'une session ne ferme qu'elle ; répétée, elle aboutit
/// encore et ne ferme rien de plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deconnexion_ne_ferme_que_sa_session(pool: MySqlPool) {
    let u = utilisateur(&pool, "irene", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt_b) = app.session("irene").await;
    let (_, rt_e) = app.session("irene").await;

    for _ in 0..2 {
        let r = deconnexion(&app, &rt_b).send().await.unwrap();
        assert_deconnexion_aboutie(&r);
        assert_eq!(motif(&pool, &rt_b).await.as_deref(), Some("logout"));
        assert!(
            session_ouverte(&pool, u, &rt_e).await,
            "l'autre session du compte vit"
        );
    }
}

/// AC3 — la déconnexion suit la règle commune : elle attend le compte sans avoir
/// touché à la session, puis la ferme.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deconnexion_lit_le_compte_avant_la_session(pool: MySqlPool) {
    let u = utilisateur(&pool, "jules", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("jules").await;
    let session = id_session(&pool, &rt).await;
    let mut autre = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM users WHERE id = ? LOCK IN SHARE MODE")
        .bind(u)
        .fetch_one(&mut *autre)
        .await
        .unwrap();

    let tache = en_tache(deconnexion(&app, &rt));
    let vue = common::barriere::en_attente(&pool, 1, || tache.is_finished()).await;
    assert!(vue, "la déconnexion attend le compte");
    assert!(
        session_ouverte(&pool, u, &rt).await,
        "pendant l'attente, la session n'est pas fermée"
    );
    assert!(
        kesh_db::test_fixtures::sonde_verrou_nowait(&pool, SONDE_SESSION, session).await,
        "pendant l'attente, la session n'est pas retenue"
    );
    autre.commit().await.unwrap();

    assert_deconnexion_aboutie(&tache.await.unwrap());
    assert_eq!(motif(&pool, &rt).await.as_deref(), Some("logout"));
}

/// AC2 — une erreur de la base à la fermeture de la session : 500 sans texte
/// interne, la session vit ; le journal nomme l'opération et son étape.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deconnexion_inchangee_si_la_fermeture_echoue(pool: MySqlPool) {
    let u = utilisateur(&pool, "karim", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("karim").await;
    let capture = common::capture_trace::CaptureTrace::installer();
    common::panne_de_base::poser(
        &pool,
        "UPDATE",
        "refresh_tokens",
        "revoked_reason",
        "'logout'",
    )
    .await;

    let r = deconnexion(&app, &rt).send().await.unwrap();
    common::panne_de_base::retirer(&pool).await;
    common::panne_de_base::assert_500_sans_fuite(r).await;
    assert!(session_ouverte(&pool, u, &rt).await, "la session vit");
    capture.exiger_ensemble(&["ERROR", "logout revoke"]);
}

/// AC3 — une déconnexion et un renouvellement de la même session, le
/// renouvellement d'abord : les deux aboutissent, et le compte n'a plus aucune
/// session vivante.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deconnexion_pendant_un_renouvellement(pool: MySqlPool) {
    let u = utilisateur(&pool, "lucie", Role::Comptable).await;
    let w = utilisateur(&pool, "marin", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    session_par_sql(&pool, w, 99).await;
    let rt = session_du_croisement(&pool, u).await;
    let barriere = common::barriere::poser(&pool).await;

    let renouvellement = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 1, || renouvellement.is_finished()).await;
    assert!(
        vue,
        "le renouvellement est retenu à la création de sa session"
    );
    let depart = en_tache(deconnexion(&app, &rt));
    let vue = common::barriere::en_attente(&pool, 2, || depart.is_finished()).await;
    assert!(vue, "la déconnexion attend le renouvellement");
    barriere.lever().await;

    let r = renouvellement.await.unwrap();
    assert_eq!(r.status(), 200, "le renouvellement aboutit");
    let neuve = common::refresh_cookie(&r);
    assert_deconnexion_aboutie(&depart.await.unwrap());
    common::barriere::retirer(&pool).await;

    assert_eq!(non_revoquees(&pool, u).await, 0, "aucune session vivante");
    assert_eq!(motif(&pool, &neuve).await.as_deref(), Some("logout"));
    assert_eq!(
        non_revoquees(&pool, w).await,
        1,
        "la session de l'autre compte vit"
    );
}

/// AC3 — une déconnexion et un renouvellement de la même session, la
/// déconnexion d'abord : elle aboutit, le renouvellement est refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deconnexion_avant_un_renouvellement(pool: MySqlPool) {
    let u = utilisateur(&pool, "nadia", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (_, rt) = app.session("nadia").await;
    let tenue = tenir_session(&pool, &rt).await;

    let depart = en_tache(deconnexion(&app, &rt));
    let vue = common::barriere::en_attente(&pool, 1, || depart.is_finished()).await;
    assert!(vue, "la déconnexion attend la session");
    let renouvellement = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 2, || renouvellement.is_finished()).await;
    assert!(vue, "le renouvellement attend");
    tenue.commit().await.unwrap();

    assert_deconnexion_aboutie(&depart.await.unwrap());
    assert_renouvellement_refuse(renouvellement.await.unwrap()).await;
    assert_eq!(non_revoquees(&pool, u).await, 0, "aucune session vivante");
}

/// Ouvre une transaction qui tient la session du `jeton`.
async fn tenir_session(pool: &MySqlPool, jeton: &str) -> sqlx::Transaction<'static, sqlx::MySql> {
    let session = id_session(pool, jeton).await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM refresh_tokens WHERE id = ? FOR UPDATE")
        .bind(session)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx
}

/// AC9 — un battement et un renouvellement de la même session, le
/// renouvellement d'abord : il aboutit, et le battement est refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn battement_pendant_un_renouvellement(pool: MySqlPool) {
    let u = utilisateur(&pool, "oscar", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let acces = acces_fabrique(&pool, u).await;
    let rt = session_du_croisement(&pool, u).await;
    let barriere = common::barriere::poser(&pool).await;

    let renouvellement = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 1, || renouvellement.is_finished()).await;
    assert!(
        vue,
        "le renouvellement est retenu à la création de sa session"
    );
    let bat = en_tache(battement(&app, &acces, &rt));
    let vue = common::barriere::en_attente(&pool, 2, || bat.is_finished()).await;
    assert!(vue, "le battement attend le renouvellement");
    barriere.lever().await;

    let r = renouvellement.await.unwrap();
    assert_eq!(r.status(), 200, "le renouvellement aboutit");
    let neuve = common::refresh_cookie(&r);
    let r = bat.await.unwrap();
    assert_eq!(r.status(), 401, "le battement est refusé");
    assert!(sans_cookie(&r), "aucun cookie");
    common::barriere::retirer(&pool).await;

    assert_eq!(motif(&pool, &rt).await.as_deref(), Some("rotation"));
    assert!(
        session_ouverte(&pool, u, &neuve).await,
        "la session neuve vit"
    );
}

/// AC9 — un battement et un renouvellement de la même session, le battement
/// d'abord : les deux aboutissent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn battement_avant_un_renouvellement(pool: MySqlPool) {
    let u = utilisateur(&pool, "paula", Role::Comptable).await;
    let app = lancer(pool.clone()).await;
    let (acces, rt) = app.session("paula").await;
    let tenue = tenir_session(&pool, &rt).await;

    let bat = en_tache(battement(&app, &acces, &rt));
    let vue = common::barriere::en_attente(&pool, 1, || bat.is_finished()).await;
    assert!(vue, "le battement attend la session");
    let renouvellement = renouvellement_en_tache(&app, &rt);
    let vue = common::barriere::en_attente(&pool, 2, || renouvellement.is_finished()).await;
    assert!(vue, "le renouvellement attend");
    tenue.commit().await.unwrap();

    assert_eq!(bat.await.unwrap().status(), 200, "le battement aboutit");
    let r = renouvellement.await.unwrap();
    assert_eq!(r.status(), 200, "le renouvellement aboutit");
    assert!(
        session_ouverte(&pool, u, &common::refresh_cookie(&r)).await,
        "la session neuve vit"
    );
}
