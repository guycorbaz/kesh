//! Story 35-3 (#537) — un compte désigné aux réglages de facturation et retypé
//! depuis ne reçoit plus d'écriture : la validation d'une facture et celle d'une
//! facture fournisseur rendent **400 `DESIGNATED_ACCOUNT_WRONG_TYPE`**, qui nomme le
//! compte, son réglage, son type et le type attendu (AC7) ; et la page des réglages
//! juge le type par la même constante que la validation, en mots (AC9, D4, D6).
//!
//! Ces tests montent l'application : le catalogue fr-CH y est chargé, si bien que
//! les messages s'assertent ici, et nulle part dans un test unitaire.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::TimeDelta;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::AccountType;
use kesh_db::repositories::company_invoice_settings::{
    CLAIM_SETTING_ACCOUNT_TYPES, VAT_SETTING_ACCOUNT_TYPES,
};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const ADMIN_PASSWORD: &str = "admin123";
const SETTINGS: &str = "/api/v1/company/invoice-settings";

/// La phrase d'action, dernière du message (D2) — neutre depuis la Story 36-9
/// (#1044, D4) : le même refus vient aussi du solde du reste, « l'opération ».
/// La voie générale d'abord, celle d'un compte retypé ensuite (#1065).
const ACTION: &str = "Rien n’a été enregistré. Un administrateur doit désigner, dans le réglage concerné, un compte du bon type — ou, si ce compte a changé de type depuis sa désignation, lui rendre son type d’origine —, puis l’opération pourra être relancée telle quelle.";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
    token: String,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn get(&self, path: &str) -> Value {
        let resp = self
            .client
            .get(self.url(path))
            .bearer_auth(&self.token)
            .send()
            .await
            .unwrap();
        assert!(resp.status().is_success(), "GET {path} : {}", resp.status());
        resp.json().await.unwrap()
    }

    async fn send(&self, method: reqwest::Method, path: &str, body: Value) -> (u16, Value) {
        let resp = self
            .client
            .request(method, self.url(path))
            .bearer_auth(&self.token)
            .json(&body)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap();
        (
            status,
            serde_json::from_str(&text).unwrap_or(Value::String(text)),
        )
    }

    /// Retype un compte par `PUT /api/v1/accounts/{id}` — le chemin réel
    /// (`accounts::update`) —, rôle retiré, confirmation du retypage donnée.
    async fn retype(&self, account_id: i64, account_type: AccountType) {
        let list = self.get("/api/v1/accounts").await;
        let a = list
            .as_array()
            .expect("liste des comptes")
            .iter()
            .find(|a| a["id"] == account_id)
            .expect("compte de la société")
            .clone();
        let (status, body) = self
            .send(
                reqwest::Method::PUT,
                &format!("/api/v1/accounts/{account_id}"),
                json!({
                    "name": a["name"],
                    "accountType": account_type.as_str(),
                    "role": null,
                    "postable": a["postable"],
                    "version": a["version"],
                    // Story 36-9 : le champ est `confirmAccountRetype`
                    // (`routes/accounts.rs:109`) ; `confirmRetype`, écrit ici par
                    // la 35-3, était ignoré — sans effet tant que les comptes
                    // retypés ne portaient aucune écriture.
                    "confirmAccountRetype": true,
                }),
            )
            .await;
        assert_eq!(status, 200, "retypage : {body}");
    }
}

async fn login(base_url: &str, client: &reqwest::Client) -> String {
    let body: Value = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

async fn spawn_app(pool: &MySqlPool) -> TestApp {
    let config = Config::from_fields_for_test(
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
    );
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = Arc::new(
        kesh_i18n::I18nBundle::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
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
    let token = login(&base_url, &client).await;
    TestApp {
        base_url,
        client,
        token,
    }
}

/// Le montage `seed_accounting_company` (créance `1100` actif, TVA due `2000`
/// passif, exercice 2020-2030), l'arrondi à 5 centimes désactivé, et un contact
/// client et fournisseur.
async fn setup(pool: &MySqlPool) -> (TestApp, SeededCompany, i64) {
    let seeded = seed_accounting_company(pool).await.unwrap();
    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, seeded.company_id)
        .await
        .unwrap();
    let app = spawn_app(pool).await;
    let (status, contact) = app
        .send(
            reqwest::Method::POST,
            "/api/v1/contacts",
            json!({
                "contactType": "Entreprise",
                "name": "Tiers 35-3 SA",
                "isClient": true,
                "isSupplier": true,
            }),
        )
        .await;
    assert_eq!(status, 201, "contact : {contact}");
    let contact_id = contact["id"].as_i64().unwrap();
    (app, seeded, contact_id)
}

async fn new_account(pool: &MySqlPool, company_id: i64, number: &str, kind: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, ?, 'Compte 35-3', ?) RETURNING id",
    )
    .bind(company_id)
    .bind(number)
    .bind(kind)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une facture brouillon de 100.00 HT à 8.1 % (TVA due écrite).
async fn draft_invoice(app: &TestApp, contact_id: i64) -> i64 {
    let (status, inv) = app
        .send(
            reqwest::Method::POST,
            "/api/v1/invoices",
            json!({
                "contactId": contact_id,
                "date": "2026-06-15",
                "paymentTerms": null,
                "lines": [{
                    "description": "Prestation",
                    "quantity": "1",
                    "unitPrice": "100.00",
                    "vatRate": "8.10",
                }],
            }),
        )
        .await;
    assert_eq!(status, 201, "facture : {inv}");
    inv["id"].as_i64().unwrap()
}

/// `(numéro, réglage, attendu, réel)` de `details.rejected`, dans l'ordre.
fn rejected(body: &Value) -> Vec<(String, String, String, String)> {
    body["error"]["details"]["rejected"]
        .as_array()
        .unwrap_or_else(|| panic!("details.rejected attendu : {body}"))
        .iter()
        .map(|r| {
            assert!(r["accountId"].is_i64(), "accountId : {r}");
            // Story 85-4a (revue de code P3, L-2) : un refus de TYPE ne porte pas
            // les champs du refus de rôle (`expectedRole`, `actualRole`).
            let o = r.as_object().unwrap();
            assert!(
                !o.contains_key("expectedRole") && !o.contains_key("actualRole"),
                "refus de type sans champs de rôle : {r}"
            );
            (
                r["accountNumber"].as_str().unwrap().to_string(),
                r["setting"].as_str().unwrap().to_string(),
                r["expectedType"].as_str().unwrap().to_string(),
                r["actualType"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn r(n: &str, s: &str, e: &str, a: &str) -> (String, String, String, String) {
    (n.into(), s.into(), e.into(), a.into())
}

/// AC7 — la créance retypée en passif : 400, le code, les `details`, et le
/// message fr-CH entier — numéro, réglage en mots, *Administration →
/// Facturation*, types en mots, phrase d'action.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_sale_validation_names_the_retyped_receivable(pool: MySqlPool) {
    let (app, seeded, contact) = setup(&pool).await;
    let id = draft_invoice(&app, contact).await;
    app.retype(seeded.accounts["1100"], AccountType::Liability)
        .await;

    let (status, body) = app
        .send(
            reqwest::Method::POST,
            &format!("/api/v1/invoices/{id}/validate"),
            json!({}),
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "DESIGNATED_ACCOUNT_WRONG_TYPE");
    assert_eq!(
        rejected(&body),
        vec![r("1100", "receivable", "Asset", "Liability")]
    );
    assert_eq!(
        body["error"]["message"],
        format!(
            "Le compte 1100, désigné comme compte créance client dans Administration → Facturation, est un compte de passif ; ce réglage demande un compte d’actif. {ACTION}"
        )
    );
    let inv = app.get(&format!("/api/v1/invoices/{id}")).await;
    assert_eq!(inv["status"], "draft", "la facture reste brouillon");
}

/// Story 85-8b (AC-2, T-5) — un refus de **type** garde sa phrase d'action de
/// type : la phrase de rôle (refus de rôle de la TVA due, 85-4a) ne la remplace
/// que quand tous les comptes refusés le sont pour leur rôle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_refus_de_type_garde_sa_phrase(pool: MySqlPool) {
    let (app, seeded, contact) = setup(&pool).await;
    let id = draft_invoice(&app, contact).await;
    app.retype(seeded.accounts["1100"], AccountType::Liability)
        .await;
    let (status, body) = app
        .send(
            reqwest::Method::POST,
            &format!("/api/v1/invoices/{id}/validate"),
            json!({}),
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "DESIGNATED_ACCOUNT_WRONG_TYPE");
    let message = body["error"]["message"].as_str().unwrap();
    assert!(
        message.ends_with(ACTION),
        "phrase d'action de type : {body}"
    );
    assert!(!message.contains("rôle"), "aucune phrase de rôle : {body}");
}

/// AC7 — deux comptes aux types attendus différents (créance en passif, TVA due
/// en actif) : deux phrases justes, par numéro, une seule phrase d'action.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_sale_validation_names_two_accounts_in_one_refusal(pool: MySqlPool) {
    let (app, seeded, contact) = setup(&pool).await;
    let id = draft_invoice(&app, contact).await;
    app.retype(seeded.accounts["1100"], AccountType::Liability)
        .await;
    app.retype(seeded.accounts["2000"], AccountType::Asset)
        .await;

    let (status, body) = app
        .send(
            reqwest::Method::POST,
            &format!("/api/v1/invoices/{id}/validate"),
            json!({}),
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "DESIGNATED_ACCOUNT_WRONG_TYPE");
    assert_eq!(
        rejected(&body),
        vec![
            r("1100", "receivable", "Asset", "Liability"),
            r("2000", "vatPayable", "Liability", "Asset"),
        ]
    );
    assert_eq!(
        body["error"]["message"],
        format!(
            "Le compte 1100, désigné comme compte créance client dans Administration → Facturation, est un compte de passif ; ce réglage demande un compte d’actif. Le compte 2000, désigné comme compte TVA due dans Administration → Facturation, est un compte d’actif ; ce réglage demande un compte de passif. {ACTION}"
        )
    );
}

/// AC7 (V3-3) — côté achat, créanciers `2000` retypés en actif et TVA
/// récupérable `1171` retypée en passif : le refus se lit par numéro, `1171`
/// puis `2000`, alors que l'ordre des rôles donnerait `2000` puis `1171`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_purchase_validation_orders_the_accounts_by_number(pool: MySqlPool) {
    let (app, seeded, supplier) = setup(&pool).await;
    let recoverable = new_account(&pool, seeded.company_id, "1171", "Asset").await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ?, \
         default_vat_recoverable_account_id = ? WHERE company_id = ?",
    )
    .bind(seeded.accounts["2000"])
    .bind(recoverable)
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let (status, inv) = app
        .send(
            reqwest::Method::POST,
            "/api/v1/supplier-invoices",
            json!({
                "contactId": supplier,
                "supplierInvoiceNumber": "FF-353-1",
                "invoiceDate": "2026-06-15",
                "dueDate": null,
                "lines": [{
                    "description": "Fourniture",
                    "quantity": "1",
                    "unitPrice": "100.00",
                    "vatRate": "8.10",
                    "expenseAccountId": seeded.accounts["4000"],
                }],
            }),
        )
        .await;
    assert_eq!(status, 201, "brouillon fournisseur : {inv}");
    app.retype(seeded.accounts["2000"], AccountType::Asset)
        .await;
    app.retype(recoverable, AccountType::Liability).await;

    let (status, body) = app
        .send(
            reqwest::Method::POST,
            &format!("/api/v1/supplier-invoices/{}/validate", inv["id"]),
            json!({ "version": inv["version"] }),
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "DESIGNATED_ACCOUNT_WRONG_TYPE");
    assert_eq!(
        rejected(&body),
        vec![
            r("1171", "vatRecoverable", "Asset", "Liability"),
            r("2000", "payable", "Liability", "Asset"),
        ]
    );
    assert_eq!(
        body["error"]["message"],
        format!(
            "Le compte 1171, désigné comme compte TVA récupérable dans Administration → Facturation, est un compte de passif ; ce réglage demande un compte d’actif. Le compte 2000, désigné comme compte créanciers dans Administration → Facturation, est un compte d’actif ; ce réglage demande un compte de passif. {ACTION}"
        )
    );
    // #1063 : rien n'est écrit — la facture fournisseur reste brouillon, sans numéro
    // interne, à la même version. (Contrat à travers la route : l'attribution du
    // numéro et le refus partagent une transaction, le `rollback` défait un ordre
    // inversé ; ce test ne prétend pas le détecter.)
    let after = app
        .get(&format!("/api/v1/supplier-invoices/{}", inv["id"]))
        .await;
    assert_eq!(after["status"], "draft", "la facture reste brouillon");
    assert!(
        after["internalNumber"].is_null(),
        "aucun numéro interne attribué : {after}"
    );
    assert_eq!(after["version"], inv["version"], "version inchangée");
}

/// #1062 — un MÊME compte, désigné aux deux réglages que la vente juge (créance et
/// TVA due) et du mauvais type pour les deux : deux entrées, même numéro, dans
/// l'ordre des réglages, deux phrases, une seule phrase d'action. Le compte est
/// posé par SQL : la route des réglages refuserait son type, et aucun retypage ne
/// peut faire partager un compte à la créance `1100` et à la TVA due `2000`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_sale_validation_names_the_same_account_wrong_for_two_settings(pool: MySqlPool) {
    let (app, seeded, contact) = setup(&pool).await;
    let id = draft_invoice(&app, contact).await;
    new_account(&pool, seeded.company_id, "6999", "Expense").await;
    let shared: i64 =
        sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = '6999'")
            .bind(seeded.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_receivable_account_id = ?, \
         default_vat_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(shared)
    .bind(shared)
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();

    let (status, body) = app
        .send(
            reqwest::Method::POST,
            &format!("/api/v1/invoices/{id}/validate"),
            json!({}),
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "DESIGNATED_ACCOUNT_WRONG_TYPE");
    assert_eq!(
        rejected(&body),
        vec![
            r("6999", "receivable", "Asset", "Expense"),
            r("6999", "vatPayable", "Liability", "Expense"),
        ]
    );
    assert_eq!(
        body["error"]["message"],
        format!(
            "Le compte 6999, désigné comme compte créance client dans Administration → Facturation, est un compte de charge ; ce réglage demande un compte d’actif. Le compte 6999, désigné comme compte TVA due dans Administration → Facturation, est un compte de charge ; ce réglage demande un compte de passif. {ACTION}"
        )
    );
    let inv = app.get(&format!("/api/v1/invoices/{id}")).await;
    assert_eq!(inv["status"], "draft", "la facture reste brouillon");
}

/// #1064 — l'avoir n'est pas soumis au contrôle de type des comptes désignés
/// (manuel utilisateur, « Rôles des comptes » : une facture émise reste toujours
/// annulable) : sur la créance `1100` retypée en passif, puis sur la TVA due `2000`
/// retypée en actif, `POST /api/v1/credit-notes` rend 201 ; l'écriture inverse crédite
/// la créance lue sur l'écriture de la facture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac10_credit_note_stays_possible_on_a_retyped_receivable_and_vat_payable(pool: MySqlPool) {
    let (app, seeded, contact) = setup(&pool).await;
    // Deux factures validées AVANT tout retypage (la validation refuserait ensuite).
    let mut invoices = Vec::new();
    for _ in 0..2 {
        let id = draft_invoice(&app, contact).await;
        let (status, validated) = app
            .send(
                reqwest::Method::POST,
                &format!("/api/v1/invoices/{id}/validate"),
                json!({}),
            )
            .await;
        assert_eq!(status, 200, "validation : {validated}");
        invoices.push(id);
    }
    let receivable = seeded.accounts["1100"];

    // La créance retypée en passif : l'avoir passe (201) et crédite `1100`.
    app.retype(receivable, AccountType::Liability).await;
    let (status, note) = app
        .send(
            reqwest::Method::POST,
            "/api/v1/credit-notes",
            json!({ "invoiceId": invoices[0], "date": "2026-06-16" }),
        )
        .await;
    assert_eq!(status, 201, "avoir sur la créance retypée : {note}");
    let entry = app
        .get(&format!(
            "/api/v1/journal-entries/{}",
            note["journalEntryId"]
        ))
        .await;
    let credited: Vec<&Value> = entry["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| {
            l["accountId"] == receivable
                && l["credit"]
                    .as_str()
                    .and_then(|c| c.parse::<rust_decimal::Decimal>().ok())
                    .is_some_and(|c| c > rust_decimal::Decimal::ZERO)
        })
        .collect();
    assert_eq!(
        credited.len(),
        1,
        "l'écriture inverse crédite la créance : {entry}"
    );

    // La TVA due retypée en actif (la créance rendue à son type) : l'avoir passe encore.
    app.retype(receivable, AccountType::Asset).await;
    app.retype(seeded.accounts["2000"], AccountType::Asset)
        .await;
    let (status, note) = app
        .send(
            reqwest::Method::POST,
            "/api/v1/credit-notes",
            json!({ "invoiceId": invoices[1], "date": "2026-06-16" }),
        )
        .await;
    assert_eq!(status, 201, "avoir sur la TVA due retypée : {note}");
}

/// Story 85-1 (AC-7, C-1-2), qui lève le refus de la Story 36-9 (#1044, AC7) — le
/// **solde du reste** en escompte d'une facture à TVA dont le compte de TVA due a
/// été retypé en actif depuis sa désignation passe en 200 : la TVA se corrige sur
/// le compte que la vente a crédité, tel qu'il est (« mêmes comptes que l'origine,
/// seule l'inactivité bloque »). L'écriture débite ce compte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_write_off_passes_on_the_retyped_vat_payable_of_the_sale(pool: MySqlPool) {
    let (app, seeded, contact) = setup(&pool).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_discount_account_id = ? WHERE company_id = ?",
    )
    .bind(seeded.accounts["4000"])
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let id = draft_invoice(&app, contact).await;
    let (status, validated) = app
        .send(
            reqwest::Method::POST,
            &format!("/api/v1/invoices/{id}/validate"),
            json!({}),
        )
        .await;
    assert_eq!(status, 200, "validation : {validated}");
    app.retype(seeded.accounts["2000"], AccountType::Asset)
        .await;
    let before = app.get(&format!("/api/v1/invoices/{id}")).await;

    let (status, body) = app
        .send(
            reqwest::Method::POST,
            &format!("/api/v1/invoices/{id}/write-off"),
            json!({
                "nature": "discount",
                "settledOn": "2026-06-15",
                "version": before["version"],
            }),
        )
        .await;
    assert_eq!(status, 200, "le solde passe sur le compte retypé : {body}");
    let after = app.get(&format!("/api/v1/invoices/{id}")).await;
    assert!(!after["paidAt"].is_null(), "la facture est payée");
    let vat_debits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines jel \
         JOIN invoice_settlements s ON s.journal_entry_id = jel.entry_id \
         WHERE s.invoice_id = ? AND jel.account_id = ? AND jel.debit > 0",
    )
    .bind(id)
    .bind(seeded.accounts["2000"])
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        vat_debits >= 1,
        "la TVA est corrigée sur le compte de la vente"
    );
}

/// AC9 (D4) — la page des réglages juge les quatre champs par la constante que
/// lit la validation : un compte du type qu'elle donne passe, un compte de charge
/// est refusé ; le refus du compte débiteurs dit le type attendu EN MOTS (D6).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac9_settings_route_reads_the_same_types_as_the_validation(pool: MySqlPool) {
    let (app, seeded, _) = setup(&pool).await;
    let c = seeded.company_id;
    // Un compte neuf, actif et imputable, par type : chaque champ CHANGE de valeur.
    let mut fresh = std::collections::HashMap::new();
    for (number, kind) in [
        ("1180", AccountType::Asset),
        ("1181", AccountType::Asset),
        ("2080", AccountType::Liability),
        ("2081", AccountType::Liability),
    ] {
        fresh
            .entry(kind.as_str())
            .or_insert_with(Vec::new)
            .push(new_account(&pool, c, number, kind.as_str()).await);
    }
    let expense = new_account(&pool, c, "4080", "Expense").await;
    // #1060 : le message ENTIER de chaque refus, écrit en littéral (l'attendu ne
    // sort pas du code : un `format!` recomposerait le libellé et le mot).
    let fields = [
        (
            "defaultReceivableAccountId",
            CLAIM_SETTING_ACCOUNT_TYPES.receivable,
            "Compte créance : type de compte incompatible (attendu : actif)",
        ),
        (
            "defaultPayableAccountId",
            CLAIM_SETTING_ACCOUNT_TYPES.payable,
            "Compte créanciers : type de compte incompatible (attendu : passif)",
        ),
        (
            "defaultVatPayableAccountId",
            VAT_SETTING_ACCOUNT_TYPES.payable,
            "Compte TVA due : type de compte incompatible (attendu : passif)",
        ),
        (
            "defaultVatRecoverableAccountId",
            VAT_SETTING_ACCOUNT_TYPES.recoverable,
            "Compte TVA récupérable : type de compte incompatible (attendu : actif)",
        ),
    ];
    for (field, expected, message) in fields {
        let mut body = app.get(SETTINGS).await;
        body[field] = json!(expense);
        let (status, refused) = app.send(reqwest::Method::PUT, SETTINGS, body).await;
        assert_eq!(
            status, 400,
            "{field} : un compte de charge est refusé : {refused}"
        );
        assert_eq!(
            refused["error"]["message"], message,
            "{field} : le type attendu, en mots"
        );

        let candidates = fresh
            .get_mut(expected.as_str())
            .expect("compte du type attendu");
        let account = candidates.pop().expect("un compte neuf par champ");
        let mut body = app.get(SETTINGS).await;
        body[field] = json!(account);
        let (status, saved) = app.send(reqwest::Method::PUT, SETTINGS, body).await;
        assert_eq!(
            status,
            200,
            "{field} : un compte {} passe : {saved}",
            expected.as_str()
        );
    }

    // Le message, en mots, pour le compte débiteurs.
    let mut body = app.get(SETTINGS).await;
    body["defaultReceivableAccountId"] = json!(expense);
    let (status, refused) = app.send(reqwest::Method::PUT, SETTINGS, body).await;
    assert_eq!(status, 400);
    assert_eq!(
        refused["error"]["message"],
        "Compte créance : type de compte incompatible (attendu : actif)"
    );

    // #1060 : le compte d'arrondi n'est pas de la boucle (`[Expense, Revenue]`,
    // `resolve_designated_account`) : un compte d'actif y est refusé, « charge ou produit ».
    let asset = new_account(&pool, c, "1182", "Asset").await;
    let mut body = app.get(SETTINGS).await;
    body["defaultRoundingAccountId"] = json!(asset);
    let (status, refused) = app.send(reqwest::Method::PUT, SETTINGS, body).await;
    assert_eq!(status, 400, "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "Compte de différences d'arrondi : type de compte incompatible (attendu : charge ou produit)"
    );
}
