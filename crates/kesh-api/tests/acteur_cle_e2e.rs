//! Story 110-2 (#431) — **toute action faite par une clé d'API est journalisée
//! au nom de la clé** : `actor_type = 'api_key'`, `actor_api_key_id` = la clé,
//! `user_id` = son créateur, pour **toutes** les entrées que le geste écrit
//! (le geste et ses sous-gestes : écriture, contre-passation, lettrage…).
//!
//! Un test relève l'identifiant maximal d'`audit_log` avant le geste
//! (`max_audit_id`), joue le geste par HTTP sous le jeton de la clé
//! `read-write`, puis lit **toutes** les entrées écrites depuis
//! (`audit_depuis`) et les compare à la liste exacte des actions attendues
//! (`assert_toutes_a_la_cle`) : un site du chemin qui perdrait la clé, sous
//! quelque forme que ce soit, rougit. Les tests `session_*` sont les témoins
//! (AC2) : le même geste, fait par session, reste à `('user', NULL, utilisateur)`.
//!
//! ⛔ **Les états se construisent par les routes** ; la configuration (société,
//! comptes, exercice) vient de `seed_accounting_company`.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::TimeDelta;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::test_fixtures::{SeededCompany, mark_onboarding_complete, seed_accounting_company};
use reqwest::Method;
use serde_json::{Value, json};
use sqlx::MySqlPool;

mod common {
    pub mod audit_traces;
    pub mod jour;
}
use common::audit_traces::{
    assert_toutes_a_l_utilisateur, assert_toutes_a_la_cle, audit_depuis, create_key_via_http,
    createur_de_la_cle, max_audit_id,
};

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const ADMIN_PASSWORD: &str = "admin123";

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        ADMIN_PASSWORD.to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

/// Le contexte d'un test : le serveur, la session de l'Administrateur, la clé
/// `read-write` qu'il a créée, et la société semée.
struct Ctx {
    base_url: String,
    client: reqwest::Client,
    /// Jeton de session de l'Administrateur.
    admin: String,
    /// Secret clair de la clé `read-write`.
    cle: String,
    cle_id: i64,
    /// Le créateur de la clé (`user_id` attendu des entrées de la clé).
    createur: i64,
    seeded: SeededCompany,
}

impl Ctx {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    /// Une requête sous `token`, rendue brute : statut et corps.
    async fn envoie(&self, token: &str, method: Method, path: &str, body: Value) -> (u16, Value) {
        let mut req = self
            .client
            .request(method, self.url(path))
            .bearer_auth(token);
        if !body.is_null() {
            req = req.json(&body);
        }
        let resp = req.send().await.unwrap();
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap();
        (
            status,
            serde_json::from_str(&text).unwrap_or(Value::String(text)),
        )
    }

    /// Une requête qui doit réussir (2xx).
    async fn ok(&self, token: &str, method: Method, path: &str, body: Value) -> Value {
        let (status, corps) = self.envoie(token, method.clone(), path, body).await;
        assert!(
            (200..300).contains(&status),
            "{method} {path} : {status} {corps}"
        );
        corps
    }

    /// Les entrées d'audit écrites depuis `avant`, attendues **toutes à la clé**
    /// (`actions` : liste exacte, multiplicité comprise).
    async fn assert_a_la_cle(&self, pool: &MySqlPool, avant: i64, actions: &[&str]) {
        let traces = audit_depuis(pool, avant).await;
        assert_toutes_a_la_cle(&traces, self.cle_id, self.createur, actions);
    }

    /// Le témoin de session : toutes à `('user', NULL, administrateur)`.
    async fn assert_a_l_utilisateur(&self, pool: &MySqlPool, avant: i64, actions: &[&str]) {
        let traces = audit_depuis(pool, avant).await;
        assert_toutes_a_l_utilisateur(&traces, self.seeded.admin_user_id, actions);
    }
}

async fn login(client: &reqwest::Client, base_url: &str, username: &str) -> String {
    let body: Value = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": username, "password": ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    body["accessToken"]
        .as_str()
        .unwrap_or_else(|| panic!("login {username} : {body}"))
        .to_string()
}

async fn setup(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.unwrap();
    let config = test_config();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = Arc::new(
        kesh_i18n::I18nBundle::load(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
    let app = build_router(state, "nonexistent-static-dir".to_string());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    let base_url = format!("http://{addr}");
    let client = reqwest::Client::new();
    let admin = login(&client, &base_url, "admin").await;
    let (cle_id, cle) =
        create_key_via_http(&client, &base_url, &admin, "cle-110-2", "read-write").await;
    let createur = createur_de_la_cle(pool, cle_id).await;
    assert_eq!(
        createur, seeded.admin_user_id,
        "la clé est celle de l'admin"
    );
    Ctx {
        base_url,
        client,
        admin,
        cle,
        cle_id,
        createur,
        seeded,
    }
}

// ---------------------------------------------------------------------------
// Les gestes, rejouables sous n'importe quel jeton
// ---------------------------------------------------------------------------

impl Ctx {
    /// Un contact client, par la route ; rend `(id, version)`.
    async fn contact(&self, token: &str, nom: &str) -> (i64, i64) {
        let c = self
            .ok(
                token,
                Method::POST,
                "/api/v1/contacts",
                json!({ "contactType": "Entreprise", "name": nom, "isClient": true }),
            )
            .await;
        (c["id"].as_i64().unwrap(), c["version"].as_i64().unwrap())
    }

    /// Pose le verrou de période (`books.locked`), en deçà de la veille.
    async fn verrouille(&self, token: &str) {
        let jusqu_au = common::jour::jours_avant(30);
        self.ok(
            token,
            Method::POST,
            "/api/v1/companies/current/books-lock",
            json!({ "through": jusqu_au }),
        )
        .await;
    }
}

// ---------------------------------------------------------------------------
// Pilote : `companies`, `contacts`
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_verrouille_les_livres(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.verrouille(&ctx.cle).await;
    ctx.assert_a_la_cle(&pool, avant, &["books.locked"]).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_verrouille_les_livres(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.verrouille(&ctx.admin).await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["books.locked"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_un_contact(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.contact(&ctx.cle, "Client créé par clé").await;
    ctx.assert_a_la_cle(&pool, avant, &["contact.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_un_contact(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.contact(&ctx.admin, "Client créé en session").await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["contact.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_modifie_un_contact(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, version) = ctx.contact(&ctx.admin, "Client à modifier").await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/contacts/{id}"),
        json!({
            "contactType": "Entreprise", "name": "Client modifié", "isClient": true,
            "version": version,
        }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["contact.updated"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_archive_un_contact(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, version) = ctx.contact(&ctx.admin, "Client à archiver").await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/contacts/{id}/archive"),
        json!({ "version": version }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["contact.archived"])
        .await;
}

// ---------------------------------------------------------------------------
// `accounts`
// ---------------------------------------------------------------------------

impl Ctx {
    /// Un compte de charges, par la route ; rend `(id, version)`.
    async fn compte(&self, token: &str, numero: &str) -> (i64, i64) {
        let c = self
            .ok(
                token,
                Method::POST,
                "/api/v1/accounts",
                json!({ "number": numero, "name": format!("Compte {numero}"), "accountType": "Expense" }),
            )
            .await;
        (c["id"].as_i64().unwrap(), c["version"].as_i64().unwrap())
    }

    /// Archive le compte `id` à `version` ; rend la version suivante.
    async fn archive_compte(&self, token: &str, id: i64, version: i64) -> i64 {
        let c = self
            .ok(
                token,
                Method::PUT,
                &format!("/api/v1/accounts/{id}/archive"),
                json!({ "version": version }),
            )
            .await;
        c["version"].as_i64().unwrap()
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_un_compte(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.compte(&ctx.cle, "6500").await;
    ctx.assert_a_la_cle(&pool, avant, &["account.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_un_compte(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.compte(&ctx.admin, "6500").await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["account.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_modifie_un_compte(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, version) = ctx.compte(&ctx.admin, "6500").await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/accounts/{id}"),
        json!({
            "name": "Compte renommé", "accountType": "Expense",
            "role": null, "postable": true, "version": version
        }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["account.updated"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_archive_un_compte(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, version) = ctx.compte(&ctx.admin, "6500").await;
    let avant = max_audit_id(&pool).await;
    ctx.archive_compte(&ctx.cle, id, version).await;
    ctx.assert_a_la_cle(&pool, avant, &["account.archived"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_reactive_un_compte(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, version) = ctx.compte(&ctx.admin, "6500").await;
    let version = ctx.archive_compte(&ctx.admin, id, version).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/accounts/{id}/reactivate"),
        json!({ "version": version }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["account.reactivated"])
        .await;
}

// ---------------------------------------------------------------------------
// `bank_profiles`
// ---------------------------------------------------------------------------

/// Un profil d'import bancaire valide (mêmes champs que `bank_profiles_e2e`).
fn profil_bancaire(nom: &str) -> Value {
    json!({
        "bankName": nom,
        "filenamePattern": r"^export-\d+\.csv$",
        "columnMapping": { "date": 0, "amount": 1, "reference": 2, "details": 3 },
        "dateFormat": "%Y-%m-%d",
        "decimalSeparator": ".",
        "fieldSeparator": ";",
        "encoding": null,
        "headerRowCount": 1,
        "debitSign": "positive"
    })
}

impl Ctx {
    /// Un profil d'import, par la route ; rend son identifiant.
    async fn profil(&self, token: &str, nom: &str) -> i64 {
        self.ok(
            token,
            Method::POST,
            "/api/v1/bank-profiles",
            profil_bancaire(nom),
        )
        .await["id"]
            .as_i64()
            .unwrap()
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_un_profil_bancaire(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.profil(&ctx.cle, "UBS").await;
    ctx.assert_a_la_cle(&pool, avant, &["bank_profile.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_un_profil_bancaire(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.profil(&ctx.admin, "UBS").await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["bank_profile.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_modifie_un_profil_bancaire(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let id = ctx.profil(&ctx.admin, "UBS").await;
    let avant = max_audit_id(&pool).await;
    let mut modifie = profil_bancaire("UBS");
    modifie["dateFormat"] = json!("%d.%m.%Y");
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/bank-profiles/{id}"),
        modifie,
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["bank_profile.updated"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_supprime_un_profil_bancaire(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let id = ctx.profil(&ctx.admin, "UBS").await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::DELETE,
        &format!("/api/v1/bank-profiles/{id}"),
        Value::Null,
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["bank_profile.deleted"])
        .await;
}

// ---------------------------------------------------------------------------
// `fiscal_years`
// ---------------------------------------------------------------------------

impl Ctx {
    /// Un exercice 2019 (le seed pose 2020-2030), par la route ; rend son identifiant.
    async fn exercice(&self, token: &str) -> i64 {
        self.ok(
            token,
            Method::POST,
            "/api/v1/fiscal-years",
            json!({ "name": "Exercice 2019", "startDate": "2019-01-01", "endDate": "2019-12-31" }),
        )
        .await["id"]
            .as_i64()
            .unwrap()
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_un_exercice(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.exercice(&ctx.cle).await;
    ctx.assert_a_la_cle(&pool, avant, &["fiscal_year.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_un_exercice(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.exercice(&ctx.admin).await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["fiscal_year.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_renomme_un_exercice(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let id = ctx.exercice(&ctx.admin).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/fiscal-years/{id}"),
        json!({ "name": "Exercice 2019 renommé" }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["fiscal_year.updated"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cloture_un_exercice(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let id = ctx.exercice(&ctx.admin).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        &format!("/api/v1/fiscal-years/{id}/close"),
        Value::Null,
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["fiscal_year.closed"])
        .await;
}

// ---------------------------------------------------------------------------
// `journal_entries::create_opening_entry`, `opening_complement`
// ---------------------------------------------------------------------------

impl Ctx {
    /// Saisit les soldes d'ouverture (1000 au débit, 2000 au crédit) sous `token`.
    async fn ouverture(&self, token: &str) {
        self.ok(
            token,
            Method::POST,
            "/api/v1/opening-balances",
            json!({ "lines": [
                { "accountId": self.seeded.accounts["1000"], "debit": "1000.00", "credit": "0" },
                { "accountId": self.seeded.accounts["2000"], "debit": "0", "credit": "1000.00" },
            ]}),
        )
        .await;
    }

    /// Le compte de report à nouveau (rôle `RetainedEarnings`), par la route.
    async fn report_a_nouveau(&self) {
        self.ok(
            &self.admin,
            Method::POST,
            "/api/v1/accounts",
            json!({
                "number": "2970", "name": "Report à nouveau",
                "accountType": "Liability", "role": "RetainedEarnings"
            }),
        )
        .await;
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_saisit_les_soldes_d_ouverture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.ouverture(&ctx.cle).await;
    ctx.assert_a_la_cle(&pool, avant, &["journal_entry.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_saisit_les_soldes_d_ouverture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.ouverture(&ctx.admin).await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["journal_entry.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_complete_les_soldes_d_ouverture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    ctx.report_a_nouveau().await;
    ctx.ouverture(&ctx.admin).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        "/api/v1/opening-balances/complete",
        json!({ "lines": [
            { "accountId": ctx.seeded.accounts["1100"], "debit": "50.00", "credit": "0" },
        ]}),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["journal_entry.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_saisit_le_solde_d_un_compte_bancaire(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    mark_onboarding_complete(&pool).await.unwrap();
    ctx.report_a_nouveau().await;
    let banque = ctx
        .ok(
            &ctx.admin,
            Method::POST,
            "/api/v1/bank-accounts",
            json!({ "bankName": "Banque Test", "iban": "CH9300762011623852957", "isPrimary": true }),
        )
        .await["id"]
        .as_i64()
        .unwrap();
    // Le compte de banque propre (1100 et 1000 sont désignés par la facturation).
    let compte_banque = ctx
        .ok(
            &ctx.admin,
            Method::POST,
            "/api/v1/accounts",
            json!({ "number": "1020", "name": "Banque propre", "accountType": "Asset" }),
        )
        .await["id"]
        .as_i64()
        .unwrap();
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(compte_banque)
        .bind(banque)
        .execute(&pool)
        .await
        .unwrap();
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        &format!("/api/v1/bank-accounts/{banque}/opening-balance"),
        json!({ "amount": "75.25", "side": "debit" }),
    )
    .await;
    ctx.assert_a_la_cle(
        &pool,
        avant,
        &[
            "bank_account.opening_balance_entered",
            "journal_entry.created",
        ],
    )
    .await;
}
