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

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_reactive_un_contact(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, version) = ctx.contact(&ctx.admin, "Client à réactiver").await;
    let archive = ctx
        .ok(
            &ctx.admin,
            Method::PUT,
            &format!("/api/v1/contacts/{id}/archive"),
            json!({ "version": version }),
        )
        .await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/contacts/{id}/reactivate"),
        json!({ "version": archive["version"] }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["contact.reactivated"])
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

/// Story 111-2 (#1432, AC4) — un sous-compte créé par la clé sous un parent
/// imputable : la trace du parent (`account.updated`) est, elle aussi, à la clé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_un_sous_compte(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (parent, _) = ctx.compte(&ctx.admin, "6500").await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        "/api/v1/accounts",
        json!({ "number": "6501", "name": "Sous-compte", "accountType": "Expense", "parentId": parent }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["account.created", "account.updated"])
        .await;
}

/// Story 111-2 (#1432, AC4) — le témoin de session de [`cle_cree_un_sous_compte`].
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_un_sous_compte(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (parent, _) = ctx.compte(&ctx.admin, "6500").await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.admin,
        Method::POST,
        "/api/v1/accounts",
        json!({ "number": "6501", "name": "Sous-compte", "accountType": "Expense", "parentId": parent }),
    )
    .await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["account.created", "account.updated"])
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

// ---------------------------------------------------------------------------
// `invoices`, `invoice_settlements_write`, `credit_notes`
// ---------------------------------------------------------------------------

impl Ctx {
    /// Le client de la facture, créé en session.
    async fn client_facture(&self) -> i64 {
        self.contact(&self.admin, "Client de facture").await.0
    }

    /// Le corps d'une facture de 100.— sans TVA, datée de soixante jours avant le jour de test.
    fn corps_facture(&self, contact_id: i64) -> Value {
        json!({
            "contactId": contact_id,
            "date": common::jour::jours_avant(60),
            "lines": [{
                "description": "Prestation",
                "quantity": "1",
                "unitPrice": "100.00",
                "vatRate": "0",
            }],
        })
    }

    /// Une facture brouillon, par la route ; rend `(id, version)`.
    async fn brouillon(&self, token: &str, contact_id: i64) -> (i64, i64) {
        let f = self
            .ok(
                token,
                Method::POST,
                "/api/v1/invoices",
                self.corps_facture(contact_id),
            )
            .await;
        (f["id"].as_i64().unwrap(), f["version"].as_i64().unwrap())
    }

    /// La version courante de la facture.
    async fn version_facture(&self, id: i64) -> i64 {
        self.ok(
            &self.admin,
            Method::GET,
            &format!("/api/v1/invoices/{id}"),
            Value::Null,
        )
        .await["version"]
            .as_i64()
            .unwrap()
    }

    /// Une facture validée (par session), rend son identifiant.
    async fn validee(&self, contact_id: i64) -> i64 {
        let (id, _) = self.brouillon(&self.admin, contact_id).await;
        self.ok(
            &self.admin,
            Method::POST,
            &format!("/api/v1/invoices/{id}/validate"),
            json!({}),
        )
        .await;
        id
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_une_facture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let avant = max_audit_id(&pool).await;
    ctx.brouillon(&ctx.cle, client).await;
    ctx.assert_a_la_cle(&pool, avant, &["invoice.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_une_facture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let avant = max_audit_id(&pool).await;
    ctx.brouillon(&ctx.admin, client).await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["invoice.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_modifie_une_facture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let (id, version) = ctx.brouillon(&ctx.admin, client).await;
    let avant = max_audit_id(&pool).await;
    let mut corps = ctx.corps_facture(client);
    corps["version"] = json!(version);
    corps["lines"][0]["unitPrice"] = json!("120.00");
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/invoices/{id}"),
        corps,
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["invoice.updated"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_valide_une_facture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let (id, _) = ctx.brouillon(&ctx.admin, client).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        &format!("/api/v1/invoices/{id}/validate"),
        json!({}),
    )
    .await;
    ctx.assert_a_la_cle(
        &pool,
        avant,
        &["invoice.validated", "journal_entry.created"],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_valide_une_facture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let (id, _) = ctx.brouillon(&ctx.admin, client).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.admin,
        Method::POST,
        &format!("/api/v1/invoices/{id}/validate"),
        json!({}),
    )
    .await;
    ctx.assert_a_l_utilisateur(
        &pool,
        avant,
        &["invoice.validated", "journal_entry.created"],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_devalide_une_facture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let id = ctx.validee(client).await;
    let version = ctx.version_facture(id).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        &format!("/api/v1/invoices/{id}/unvalidate"),
        json!({ "version": version }),
    )
    .await;
    ctx.assert_a_la_cle(
        &pool,
        avant,
        &["invoice.unvalidated", "journal_entry.deleted"],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_suspend_puis_reprend_les_rappels(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let id = ctx.validee(client).await;
    let version = ctx.version_facture(id).await;
    let avant = max_audit_id(&pool).await;
    let r = ctx
        .ok(
            &ctx.cle,
            Method::PUT,
            &format!("/api/v1/invoices/{id}/dunning-pause"),
            json!({ "version": version, "note": "litige" }),
        )
        .await;
    ctx.assert_a_la_cle(&pool, avant, &["invoice.dunning_paused"])
        .await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/invoices/{id}/dunning-resume"),
        json!({ "version": r["version"] }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["invoice.dunning_resumed"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_un_avoir(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let id = ctx.validee(client).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": common::jour::jours_avant(30) }),
    )
    .await;
    ctx.assert_a_la_cle(
        &pool,
        avant,
        &[
            "credit_note.created",
            "journal_entry.created",
            "invoice.cancelled",
            "lettering.created",
        ],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_un_avoir(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let id = ctx.validee(client).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.admin,
        Method::POST,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": common::jour::jours_avant(30) }),
    )
    .await;
    ctx.assert_a_l_utilisateur(
        &pool,
        avant,
        &[
            "credit_note.created",
            "journal_entry.created",
            "invoice.cancelled",
            "lettering.created",
        ],
    )
    .await;
}

impl Ctx {
    /// Règle `montant` d'une facture par le compte `1000` ; `token` fait le geste.
    async fn regle(&self, token: &str, id: i64, montant: &str) {
        let version = self.version_facture(id).await;
        self.ok(
            token,
            Method::POST,
            &format!("/api/v1/invoices/{id}/settlements"),
            json!({
                "settlementType": "internal_account",
                "accountId": self.seeded.accounts["1000"],
                "amount": montant,
                "settledOn": common::jour::jours_avant(30),
                "version": version,
            }),
        )
        .await;
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_regle_une_facture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let id = ctx.validee(client).await;
    let avant = max_audit_id(&pool).await;
    ctx.regle(&ctx.cle, id, "40.00").await;
    ctx.assert_a_la_cle(
        &pool,
        avant,
        &["invoice.partially_settled", "journal_entry.created"],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_regle_une_facture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let client = ctx.client_facture().await;
    let id = ctx.validee(client).await;
    let avant = max_audit_id(&pool).await;
    ctx.regle(&ctx.admin, id, "40.00").await;
    ctx.assert_a_l_utilisateur(
        &pool,
        avant,
        &["invoice.partially_settled", "journal_entry.created"],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_solde_le_reste_d_une_facture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    kesh_db::test_fixtures::designate_rounding_account(&pool, ctx.seeded.company_id)
        .await
        .unwrap();
    let client = ctx.client_facture().await;
    let id = ctx.validee(client).await;
    ctx.regle(&ctx.admin, id, "99.97").await;
    let version = ctx.version_facture(id).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        &format!("/api/v1/invoices/{id}/write-off"),
        json!({
            "nature": "rounding", "settledOn": common::jour::jours_avant(30), "version": version
        }),
    )
    .await;
    ctx.assert_a_la_cle(
        &pool,
        avant,
        &[
            "invoice.written_off",
            "lettering.created",
            "journal_entry.created",
        ],
    )
    .await;
}

// ---------------------------------------------------------------------------
// `products`
// ---------------------------------------------------------------------------

impl Ctx {
    /// Un article, par la route ; rend `(id, version)`.
    async fn article(&self, token: &str, nom: &str) -> (i64, i64) {
        let a = self
            .ok(
                token,
                Method::POST,
                "/api/v1/products",
                json!({ "name": nom, "unitPrice": "100.00", "vatRate": "8.10" }),
            )
            .await;
        (a["id"].as_i64().unwrap(), a["version"].as_i64().unwrap())
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_un_article(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.article(&ctx.cle, "Conseil").await;
    ctx.assert_a_la_cle(&pool, avant, &["product.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_un_article(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.article(&ctx.admin, "Conseil").await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["product.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_modifie_un_article(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, version) = ctx.article(&ctx.admin, "Conseil").await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/products/{id}"),
        json!({ "name": "Conseil modifié", "unitPrice": "120.00", "vatRate": "8.10", "version": version }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["product.updated"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_archive_un_article(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, version) = ctx.article(&ctx.admin, "Conseil").await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/products/{id}/archive"),
        json!({ "version": version }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["product.archived"])
        .await;
}

// ---------------------------------------------------------------------------
// `reconciliation_rules`
// ---------------------------------------------------------------------------

impl Ctx {
    /// Une règle d'affectation, par la route ; rend son identifiant.
    async fn regle_rapprochement(&self, token: &str) -> i64 {
        self.ok(
            token,
            Method::POST,
            "/api/v1/reconciliation/rules",
            json!({
                "label": "Swisscom",
                "matchType": "counterparty_contains",
                "matchValue": "Swisscom",
                "counterpartyAccountId": self.seeded.accounts["4000"],
                "priority": 100,
            }),
        )
        .await["id"]
            .as_i64()
            .unwrap()
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_une_regle_de_rapprochement(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.regle_rapprochement(&ctx.cle).await;
    ctx.assert_a_la_cle(&pool, avant, &["reconciliation_rule.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_une_regle_de_rapprochement(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.regle_rapprochement(&ctx.admin).await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["reconciliation_rule.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_modifie_une_regle_de_rapprochement(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let id = ctx.regle_rapprochement(&ctx.admin).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::PATCH,
        &format!("/api/v1/reconciliation/rules/{id}"),
        json!({ "expectedVersion": 1, "label": "Swisscom renommée" }),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["reconciliation_rule.updated"])
        .await;
}

/// AC3 — la suppression d'une règle **active** et celle d'une règle **déjà
/// inactive**, faites par la même clé, portent la même attribution (#431 : la
/// seconde était à la clé, la première à l'utilisateur).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_supprime_une_regle_active_puis_inactive(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let id = ctx.regle_rapprochement(&ctx.admin).await;
    let chemin = format!("/api/v1/reconciliation/rules/{id}");

    let avant = max_audit_id(&pool).await;
    ctx.ok(&ctx.cle, Method::DELETE, &chemin, Value::Null).await;
    ctx.assert_a_la_cle(&pool, avant, &["reconciliation_rule.deleted"])
        .await;

    // La règle est désormais inactive : la route écrit une entrée « sans effet ».
    let avant = max_audit_id(&pool).await;
    ctx.ok(&ctx.cle, Method::DELETE, &chemin, Value::Null).await;
    ctx.assert_a_la_cle(&pool, avant, &["reconciliation_rule.deleted"])
        .await;
}

// ---------------------------------------------------------------------------
// `supplier_invoices`, `payment_batches`
// ---------------------------------------------------------------------------

impl Ctx {
    /// Le compte créanciers par défaut posé (configuration : le seed n'en pose
    /// pas) et un fournisseur, par la route ; rend son identifiant.
    async fn fournisseur(&self, pool: &MySqlPool) -> i64 {
        sqlx::query(
            "UPDATE company_invoice_settings SET default_payable_account_id = ? \
             WHERE company_id = ?",
        )
        .bind(self.seeded.accounts["2000"])
        .bind(self.seeded.company_id)
        .execute(pool)
        .await
        .unwrap();
        self.ok(
            &self.admin,
            Method::POST,
            "/api/v1/contacts",
            json!({ "contactType": "Entreprise", "name": "Fournisseur SA", "isSupplier": true }),
        )
        .await["id"]
            .as_i64()
            .unwrap()
    }

    /// Le corps d'une facture fournisseur de 100.— sans TVA.
    fn corps_fournisseur(&self, fournisseur: i64, numero: &str) -> Value {
        json!({
            "contactId": fournisseur,
            "supplierInvoiceNumber": numero,
            "invoiceDate": "2026-06-15",
            "lines": [{
                "description": "Prestation",
                "quantity": "1",
                "unitPrice": "100.00",
                "vatRate": "0",
                "expenseAccountId": self.seeded.accounts["4000"],
            }],
        })
    }

    /// Une facture fournisseur brouillon ; rend `(id, version)`.
    async fn brouillon_fournisseur(
        &self,
        token: &str,
        fournisseur: i64,
        numero: &str,
    ) -> (i64, i64) {
        let f = self
            .ok(
                token,
                Method::POST,
                "/api/v1/supplier-invoices",
                self.corps_fournisseur(fournisseur, numero),
            )
            .await;
        (f["id"].as_i64().unwrap(), f["version"].as_i64().unwrap())
    }

    /// Une facture fournisseur validée (par session), avec un IBAN de
    /// créancier ; rend son identifiant.
    async fn ouverte_fournisseur(&self, pool: &MySqlPool, fournisseur: i64, numero: &str) -> i64 {
        let (id, version) = self
            .brouillon_fournisseur(&self.admin, fournisseur, numero)
            .await;
        self.ok(
            &self.admin,
            Method::POST,
            &format!("/api/v1/supplier-invoices/{id}/validate"),
            json!({ "version": version }),
        )
        .await;
        sqlx::query("UPDATE supplier_invoices SET creditor_iban = ? WHERE id = ?")
            .bind("CH5604835012345678009")
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
        id
    }

    /// Règle la facture fournisseur `id` par le compte `1000`.
    async fn paie_fournisseur(&self, token: &str, id: i64) {
        self.ok(
            token,
            Method::POST,
            &format!("/api/v1/supplier-invoices/{id}/pay"),
            json!({
                "settlementType": "internal_account",
                "accountId": self.seeded.accounts["1000"],
                "paymentDate": "2026-06-20"
            }),
        )
        .await;
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_une_facture_fournisseur(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.brouillon_fournisseur(&ctx.cle, fournisseur, "FF-1")
        .await;
    ctx.assert_a_la_cle(&pool, avant, &["supplier_invoice.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_une_facture_fournisseur(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.brouillon_fournisseur(&ctx.admin, fournisseur, "FF-1")
        .await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["supplier_invoice.created"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_modifie_une_facture_fournisseur(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let (id, version) = ctx
        .brouillon_fournisseur(&ctx.admin, fournisseur, "FF-1")
        .await;
    let avant = max_audit_id(&pool).await;
    let mut corps = ctx.corps_fournisseur(fournisseur, "FF-1");
    corps["version"] = json!(version);
    corps["lines"][0]["unitPrice"] = json!("120.00");
    ctx.ok(
        &ctx.cle,
        Method::PUT,
        &format!("/api/v1/supplier-invoices/{id}"),
        corps,
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["supplier_invoice.updated"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_valide_une_facture_fournisseur(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let (id, version) = ctx
        .brouillon_fournisseur(&ctx.admin, fournisseur, "FF-1")
        .await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        &format!("/api/v1/supplier-invoices/{id}/validate"),
        json!({ "version": version }),
    )
    .await;
    ctx.assert_a_la_cle(
        &pool,
        avant,
        &["supplier_invoice.validated", "journal_entry.created"],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_paie_une_facture_fournisseur(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let id = ctx.ouverte_fournisseur(&pool, fournisseur, "FF-1").await;
    let avant = max_audit_id(&pool).await;
    ctx.paie_fournisseur(&ctx.cle, id).await;
    ctx.assert_a_la_cle(
        &pool,
        avant,
        &[
            "supplier_invoice.paid",
            "journal_entry.created",
            "lettering.created",
        ],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_paie_une_facture_fournisseur(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let id = ctx.ouverte_fournisseur(&pool, fournisseur, "FF-1").await;
    let avant = max_audit_id(&pool).await;
    ctx.paie_fournisseur(&ctx.admin, id).await;
    ctx.assert_a_l_utilisateur(
        &pool,
        avant,
        &[
            "supplier_invoice.paid",
            "journal_entry.created",
            "lettering.created",
        ],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_annule_une_facture_fournisseur(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let id = ctx.ouverte_fournisseur(&pool, fournisseur, "FF-1").await;
    ctx.paie_fournisseur(&ctx.admin, id).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        &format!("/api/v1/supplier-invoices/{id}/cancel"),
        json!({}),
    )
    .await;
    // Annulation d'une facture payée : le règlement est défait, l'écriture contre-passée.
    ctx.assert_a_la_cle(
        &pool,
        avant,
        &[
            "supplier_invoice.cancelled",
            "lettering.created",
            "lettering.removed",
            "journal_entry.reversed",
            "journal_entry.created",
        ],
    )
    .await;
}

impl Ctx {
    /// Un compte bancaire lié au compte `1020`, par configuration ; rend son identifiant.
    async fn banque_liee(&self, pool: &MySqlPool) -> i64 {
        mark_onboarding_complete(pool).await.unwrap();
        let grand_livre: i64 = sqlx::query_scalar(
            "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
             VALUES (?, '1020', 'Banque', 'Asset', 1, 1) RETURNING id",
        )
        .bind(self.seeded.company_id)
        .fetch_one(pool)
        .await
        .unwrap();
        let banque = self
            .ok(
                &self.admin,
                Method::POST,
                "/api/v1/bank-accounts",
                json!({ "bankName": "Banque Source", "iban": "CH9300762011623852957", "isPrimary": true }),
            )
            .await["id"]
            .as_i64()
            .unwrap();
        sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
            .bind(grand_livre)
            .bind(banque)
            .execute(pool)
            .await
            .unwrap();
        banque
    }

    /// Un lot de paiement d'une facture ; rend son identifiant.
    async fn lot(&self, token: &str, banque: i64, facture: i64) -> i64 {
        let r = self
            .ok(
                token,
                Method::POST,
                "/api/v1/payment-batches",
                json!({
                    "bankAccountId": banque,
                    "requestedExecutionDate": "2026-07-01",
                    "supplierInvoiceIds": [facture]
                }),
            )
            .await;
        r["batch"]["id"]
            .as_i64()
            .unwrap_or_else(|| panic!("lot : {r}"))
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_cree_un_lot_de_paiement(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let facture = ctx.ouverte_fournisseur(&pool, fournisseur, "FF-1").await;
    let banque = ctx.banque_liee(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.lot(&ctx.cle, banque, facture).await;
    ctx.assert_a_la_cle(&pool, avant, &["payment_batch.generated"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_cree_un_lot_de_paiement(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let facture = ctx.ouverte_fournisseur(&pool, fournisseur, "FF-1").await;
    let banque = ctx.banque_liee(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.lot(&ctx.admin, banque, facture).await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["payment_batch.generated"])
        .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_confirme_un_lot_de_paiement(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let facture = ctx.ouverte_fournisseur(&pool, fournisseur, "FF-1").await;
    let banque = ctx.banque_liee(&pool).await;
    let lot = ctx.lot(&ctx.admin, banque, facture).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        &format!("/api/v1/payment-batches/{lot}/confirm"),
        json!({ "paymentDate": common::jour::jours_avant(1) }),
    )
    .await;
    // Confirmer règle les factures du lot : le paiement, son écriture et le lot.
    ctx.assert_a_la_cle(
        &pool,
        avant,
        &[
            "payment_batch.confirmed",
            "supplier_invoice.paid",
            "journal_entry.created",
            "lettering.created",
        ],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_annule_un_lot_de_paiement(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let facture = ctx.ouverte_fournisseur(&pool, fournisseur, "FF-1").await;
    let banque = ctx.banque_liee(&pool).await;
    let lot = ctx.lot(&ctx.admin, banque, facture).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        &format!("/api/v1/payment-batches/{lot}/cancel"),
        json!({}),
    )
    .await;
    ctx.assert_a_la_cle(&pool, avant, &["payment_batch.cancelled"])
        .await;
}

// ---------------------------------------------------------------------------
// Revue P1 de la 110-2 : routes de la table A sans test, témoin de session,
// export CSV du journal
// ---------------------------------------------------------------------------

/// Témoin de session de `opening_complement` : le même geste, en session.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_complete_les_soldes_d_ouverture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    ctx.report_a_nouveau().await;
    ctx.ouverture(&ctx.admin).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.admin,
        Method::POST,
        "/api/v1/opening-balances/complete",
        json!({ "lines": [
            { "accountId": ctx.seeded.accounts["1100"], "debit": "50.00", "credit": "0" },
        ]}),
    )
    .await;
    ctx.assert_a_l_utilisateur(&pool, avant, &["journal_entry.created"])
        .await;
}

impl Ctx {
    /// Un document fournisseur sans QR, déposé par le dépôt ; rend son identifiant
    /// et son dossier temporaire, effacé quand le test le lâche.
    async fn document_fournisseur(&self, pool: &MySqlPool) -> (i64, tempfile::TempDir) {
        let dossier = tempfile::tempdir().expect("dossier temporaire");
        let doc = kesh_api::document_storage::store_document(
            dossier.path(),
            b"document fictif de la 110-2",
            "pdf",
            "document-fictif.pdf",
            kesh_api::document_storage::mime_for_ext("pdf"),
        )
        .expect("store_document");
        let id = kesh_db::repositories::imported_supplier_invoices::create(
            pool,
            &kesh_db::entities::NewImportedSupplierInvoice::without_qr(self.seeded.company_id, doc),
        )
        .await
        .expect("document fournisseur")
        .id;
        (id, dossier)
    }

    /// Le corps de `POST /imported-supplier-invoices/{id}/complete`.
    fn corps_completion(&self, fournisseur: i64, numero: &str) -> Value {
        json!({
            "contactId": fournisseur,
            "invoiceDate": "2026-06-15",
            "supplierInvoiceNumber": numero,
            "dueDate": "2026-07-15",
            "lines": [{
                "description": "Prestation",
                "quantity": "1",
                "unitPrice": "100.00",
                "vatRate": "0",
                "expenseAccountId": self.seeded.accounts["4000"],
            }],
        })
    }
}

/// Les entrées que la complétion d'un document écrit (la comparaison trie les deux listes).
const ACTIONS_COMPLETION: &[&str] = &[
    "imported_supplier_invoice.completed",
    "supplier_invoice.created",
];

/// Les entrées que la finalisation écrit sur le montage du test (société déjà
/// dotée de ses réglages, de ses taux et de son plan ; exercice supprimé).
const ACTIONS_FINALISATION: &[&str] = &[
    "fiscal_year.created",
    "vat_code.swiss_set_installed",
    "installation.step_completed",
];

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_complete_un_document_fournisseur(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let (doc, _dossier) = ctx.document_fournisseur(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.cle,
        Method::POST,
        &format!("/api/v1/imported-supplier-invoices/{doc}/complete"),
        ctx.corps_completion(fournisseur, "FF-C-1"),
    )
    .await;
    let traces = audit_depuis(&pool, avant).await;
    assert_toutes_a_la_cle(&traces, ctx.cle_id, ctx.createur, ACTIONS_COMPLETION);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_complete_un_document_fournisseur(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let fournisseur = ctx.fournisseur(&pool).await;
    let (doc, _dossier) = ctx.document_fournisseur(&pool).await;
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.admin,
        Method::POST,
        &format!("/api/v1/imported-supplier-invoices/{doc}/complete"),
        ctx.corps_completion(fournisseur, "FF-C-2"),
    )
    .await;
    let traces = audit_depuis(&pool, avant).await;
    assert_toutes_a_l_utilisateur(&traces, ctx.seeded.admin_user_id, ACTIONS_COMPLETION);
}

/// La finalisation de l'installation en session d'Administrateur : chaque entrée
/// du journal porte l'utilisateur, aucune clé.
///
/// Story 113-1 (#2072, décision de Guy du 2026-12-23) : ce test menait
/// `finalize` par une clé et prouvait que l'exercice créé la portait. Les étapes
/// de l'assistant sont désormais fermées à toute clé d'API
/// (`API_KEY_ADMIN_FORBIDDEN`, prouvé une fois dans la boucle de
/// `admin_pat_denied_e2e`) : l'attribution à une clé est devenue inatteignable,
/// le test se remonte en session et garde l'objet qu'aucun autre n'assertit — la
/// suite des entrées et leur acteur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn session_finalise_l_installation(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    sqlx::query("DELETE FROM fiscal_years WHERE company_id = ?")
        .bind(ctx.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    // La ligne `onboarding_state` n'existe pas encore : on la pose, puis on la
    // ramène à l'étape 7, celle d'où `finalize` s'exécute.
    mark_onboarding_complete(&pool).await.unwrap();
    sqlx::query("UPDATE onboarding_state SET step_completed = 7")
        .execute(&pool)
        .await
        .unwrap();
    let avant = max_audit_id(&pool).await;
    ctx.ok(
        &ctx.admin,
        Method::POST,
        "/api/v1/onboarding/finalize",
        json!({}),
    )
    .await;
    let traces = audit_depuis(&pool, avant).await;
    assert_toutes_a_l_utilisateur(&traces, ctx.seeded.admin_user_id, ACTIONS_FINALISATION);
}

/// L'export CSV du journal (session d'administrateur, la route est fermée aux
/// clés) porte le numéro de la clé dans la colonne *Clé API* pour un geste de clé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_export_csv_porte_le_numero_de_la_cle(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    ctx.contact(&ctx.cle, "Contact de la clé").await;
    // Le numéro de la trace que le geste de la clé vient d'écrire, puis celui de
    // la trace d'un geste de session : la ligne de l'une porte la clé, celle de
    // l'autre une cellule vide.
    let n_cle = max_audit_id(&pool).await;
    ctx.contact(&ctx.admin, "Contact de la session").await;
    let n_session = max_audit_id(&pool).await;
    assert!(
        n_session > n_cle,
        "le geste de session doit écrire une trace"
    );
    let resp = ctx
        .client
        .get(ctx.url("/api/v1/audit-log/export.csv"))
        .bearer_auth(&ctx.admin)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let octets = resp.bytes().await.unwrap();
    let texte = String::from_utf8(octets[3..].to_vec()).expect("CSV en UTF-8 avec BOM");
    let mut lignes = texte.lines();
    let entete: Vec<&str> = lignes.next().unwrap().split(';').collect();
    let col = entete
        .iter()
        .position(|c| *c == "Clé API")
        .unwrap_or_else(|| panic!("colonne « Clé API » absente : {entete:?}"));
    let cellules: Vec<Vec<&str>> = lignes.map(|l| l.split(';').collect()).collect();
    let cellule_de = |n: i64| -> &str {
        let n = n.to_string();
        cellules
            .iter()
            .find(|c| c.first() == Some(&n.as_str()))
            .unwrap_or_else(|| panic!("la trace {n} est absente de l'export"))
            .get(col)
            .copied()
            .unwrap_or_else(|| panic!("la trace {n} n'a pas de colonne {col}"))
    };
    assert_eq!(
        cellule_de(n_cle),
        ctx.cle_id.to_string(),
        "ligne du geste de la clé"
    );
    assert_eq!(cellule_de(n_session), "", "ligne du geste de session");
}
