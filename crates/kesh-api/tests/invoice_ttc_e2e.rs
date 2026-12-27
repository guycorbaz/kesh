//! End-to-end HTTP tests — Story 21-2a (#246) : montant TTC canonique sur les
//! surfaces API.
//!
//! Couvre l'AC 17 : `totalTtc` sur les réponses facture (détail + liste),
//! KPI de l'échéancier en TTC, export CSV échéancier en TTC, `{amount}` du
//! preview e-mail en TTC, et parité multi-taux avec le débit créance.
//!
//! Harnais calqué sur `contact_payment_terms_e2e.rs` (21-1).

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use chrono::TimeDelta;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::{users, vat_rates};
use serde_json::json;
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "e2e-test-password".to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

async fn spawn_app(pool: MySqlPool) -> TestApp {
    let config = test_config();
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
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);

    let app = build_router(state.clone(), "nonexistent-static-dir".to_string());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind should succeed");
    let addr: SocketAddr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });

    let deadline = Duration::from_secs(2);
    let start = std::time::Instant::now();
    loop {
        match tokio::net::TcpStream::connect(addr).await {
            Ok(_) => break,
            Err(_) if start.elapsed() < deadline => {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            Err(e) => panic!("test server did not become ready: {e}"),
        }
    }

    TestApp {
        base_url: format!("http://{}", addr),
        client: reqwest::Client::new(),
    }
}

async fn login(app: &TestApp, username: &str, password: &str) -> String {
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": username, "password": password}))
        .send()
        .await
        .expect("login should succeed");
    let body: serde_json::Value = resp.json().await.expect("json body");
    body["accessToken"]
        .as_str()
        .expect("accessToken present")
        .to_string()
}

async fn create_company_user(
    pool: &MySqlPool,
    company_id: i64,
    username: &str,
    password: &str,
) -> i64 {
    let hash = hash_password(password).expect("hash should succeed");
    let user = users::create(
        pool,
        NewUser {
            username: username.to_string(),
            password_hash: hash,
            role: Role::Comptable,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .expect("user create should succeed");
    user.id
}

/// Société seedée (exercice + comptes + settings + taux TVA suisses).
async fn create_seeded_company(pool: &MySqlPool) -> i64 {
    let company_result = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('TTC Test Co', 'Test Address\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(pool)
    .await
    .expect("company insert");
    let company_id = company_result.last_insert_id() as i64;

    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice 2020-2030', '2020-01-01', '2030-12-31', 'Open')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("fiscal_year insert");

    let mut accounts = std::collections::HashMap::new();
    for (code, name, account_type) in &[
        ("1100", "Créances", "Asset"),
        ("2000", "TVA due", "Liability"),
        ("3000", "Ventes", "Revenue"),
    ] {
        let result = sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind(code)
        .bind(name)
        .bind(account_type)
        .execute(pool)
        .await
        .expect("account insert");
        accounts.insert(*code, result.last_insert_id() as i64);
    }

    sqlx::query(
        "INSERT INTO company_invoice_settings \
         (company_id, default_receivable_account_id, default_revenue_account_id, \
          default_vat_payable_account_id, default_sales_journal) \
         VALUES (?, ?, ?, ?, 'Ventes')",
    )
    .bind(company_id)
    .bind(accounts["1100"])
    .bind(accounts["3000"])
    .bind(accounts["2000"])
    .execute(pool)
    .await
    .expect("company_invoice_settings insert");

    vat_rates::seed_default_swiss_rates(pool, company_id)
        .await
        .expect("vat_rates seed");

    company_id
}

async fn create_contact(app: &TestApp, token: &str, name: &str) -> i64 {
    let resp = app
        .client
        .post(app.url("/api/v1/contacts"))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({
            "contactType": "Entreprise",
            "name": name,
            "isClient": true,
            "isSupplier": false,
            "email": "client@example.ch",
        }))
        .send()
        .await
        .expect("contact create");
    assert_eq!(resp.status(), 201);
    resp.json::<serde_json::Value>().await.expect("json")["id"]
        .as_i64()
        .unwrap()
}

/// Crée une facture 1 ligne 100.00 @ 8.1 % et retourne la réponse JSON.
async fn create_invoice_81(app: &TestApp, token: &str, contact_id: i64) -> serde_json::Value {
    let resp = app
        .client
        .post(app.url("/api/v1/invoices"))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({
            "contactId": contact_id,
            "date": "2026-07-01",
            "lines": [
                {"description": "Conseil", "quantity": "1", "unitPrice": "100.00", "vatRate": "8.10"}
            ]
        }))
        .send()
        .await
        .expect("invoice create");
    assert_eq!(resp.status(), 201);
    resp.json().await.expect("invoice json")
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn total_ttc_on_detail_list_summary_and_csv(pool: MySqlPool) {
    let company_id = create_seeded_company(&pool).await;
    create_company_user(&pool, company_id, "ttc_user", "password-12345").await;
    let app = spawn_app(pool.clone()).await;
    let token = login(&app, "ttc_user", "password-12345").await;

    let contact_id = create_contact(&app, &token, "TTC Client").await;
    let invoice = create_invoice_81(&app, &token, contact_id).await;

    // (a) Détail : totalTtc = 108.10, totalAmount = 100.00 (HT, compat).
    // Les Decimal sérialisent avec leur scale (DECIMAL(19,4) → 4 décimales).
    assert_eq!(invoice["totalAmount"], "100.0000");
    assert_eq!(invoice["totalTtc"], "108.1000");

    // Liste générale : idem sur l'item.
    let list: serde_json::Value = app
        .client
        .get(app.url("/api/v1/invoices"))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("list")
        .json()
        .await
        .expect("json");
    let item = &list["items"][0];
    assert_eq!(item["totalTtc"], "108.1000");
    assert_eq!(item["totalAmount"], "100.0000");

    // Valider la facture pour l'échéancier (unpaid = validated + non payée).
    let id = invoice["id"].as_i64().unwrap();
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{id}/validate")))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("validate");
    assert_eq!(resp.status(), 200);

    // (b) KPI échéancier en TTC.
    let due: serde_json::Value = app
        .client
        .get(app.url("/api/v1/invoices/due-dates"))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("due-dates")
        .json()
        .await
        .expect("json");
    assert_eq!(due["summary"]["unpaidCount"], 1);
    assert_eq!(due["summary"]["unpaidTotal"], "108.1000");
    assert_eq!(due["items"][0]["totalTtc"], "108.1000");

    // (c) Export CSV échéancier : colonne total en TTC.
    let csv = app
        .client
        .get(app.url("/api/v1/invoices/due-dates/export.csv"))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("csv");
    assert_eq!(csv.status(), 200);
    let text = String::from_utf8_lossy(&csv.bytes().await.unwrap()).to_string();
    assert!(
        text.contains("108.10"),
        "CSV doit contenir le TTC 108.10, got: {text}"
    );
    assert!(
        !text.contains(";100.00;"),
        "le HT nu ne doit plus apparaître comme total dû, got: {text}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn email_preview_amount_is_ttc(pool: MySqlPool) {
    let company_id = create_seeded_company(&pool).await;
    create_company_user(&pool, company_id, "ttc_mail", "password-12345").await;
    let app = spawn_app(pool.clone()).await;
    let token = login(&app, "ttc_mail", "password-12345").await;

    let contact_id = create_contact(&app, &token, "TTC Mail Client").await;
    let invoice = create_invoice_81(&app, &token, contact_id).await;
    let id = invoice["id"].as_i64().unwrap();

    let resp = app
        .client
        .get(app.url(&format!("/api/v1/invoices/{id}/email-preview")))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("preview");
    assert_eq!(resp.status(), 200);
    let preview: serde_json::Value = resp.json().await.expect("json");
    let body = preview["body"].as_str().expect("body");
    assert!(
        body.contains("108.10"),
        "{{amount}} du preview doit être le TTC 108.10, got body: {body}"
    );
    assert!(
        !body.contains("100.00"),
        "le HT ne doit pas apparaître comme montant dû, got body: {body}"
    );
}

/// Parité multi-taux : totalTtc de l'API == débit créance de l'écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn multi_rate_total_ttc_matches_journal_receivable(pool: MySqlPool) {
    let company_id = create_seeded_company(&pool).await;
    create_company_user(&pool, company_id, "ttc_multi", "password-12345").await;
    let app = spawn_app(pool.clone()).await;
    let token = login(&app, "ttc_multi", "password-12345").await;

    let contact_id = create_contact(&app, &token, "TTC Multi").await;
    let resp = app
        .client
        .post(app.url("/api/v1/invoices"))
        .header("Authorization", format!("Bearer {token}"))
        // Taux réellement seedés (Swiss VAT) — le handler valide les taux.
        .json(&json!({
            "contactId": contact_id,
            "date": "2026-07-01",
            "lines": [
                {"description": "A", "quantity": "1", "unitPrice": "100.00", "vatRate": "8.10"},
                {"description": "B", "quantity": "1", "unitPrice": "200.00", "vatRate": "2.60"},
                {"description": "C", "quantity": "1", "unitPrice": "50.00", "vatRate": "3.80"},
                {"description": "D", "quantity": "1", "unitPrice": "10.00", "vatRate": "0.00"}
            ]
        }))
        .send()
        .await
        .expect("invoice create");
    assert_eq!(resp.status(), 201);
    let invoice: serde_json::Value = resp.json().await.expect("json");
    let id = invoice["id"].as_i64().unwrap();
    // HT 360.00 ; TVA 8.10 + 5.20 + 1.90 + 0 = 15.20 ; TTC 375.20.
    assert_eq!(invoice["totalTtc"], "375.2000");

    // #151 : récap TVA par taux — 0 % exclu, trié décroissant, arrondi par ligne.
    let vb = invoice["vatBreakdown"]
        .as_array()
        .expect("vatBreakdown array");
    assert_eq!(vb.len(), 3, "3 taux positifs (0 % exclu)");
    let rates: Vec<&str> = vb
        .iter()
        .map(|v| v["ratePercent"].as_str().unwrap())
        .collect();
    assert_eq!(rates, ["8.10", "3.80", "2.60"], "tri taux décroissant");
    let parse = |v: &serde_json::Value| {
        v.as_str()
            .unwrap()
            .parse::<rust_decimal::Decimal>()
            .unwrap()
    };
    // Σ TVA == 15.20 (= TTC − HT).
    let sum_vat: rust_decimal::Decimal = vb.iter().map(|v| parse(&v["vatAmount"])).sum();
    assert_eq!(sum_vat, "15.20".parse::<rust_decimal::Decimal>().unwrap());
    // Taux normal 8.10 % : base 100.00, TVA 8.10.
    assert_eq!(parse(&vb[0]["baseHt"]), "100.00".parse().unwrap());
    assert_eq!(parse(&vb[0]["vatAmount"]), "8.10".parse().unwrap());
    // Taux réduit 2.60 % sur 200.00 → 5.20.
    assert_eq!(parse(&vb[2]["vatAmount"]), "5.20".parse().unwrap());

    // Validation → le débit créance porte exactement le même TTC.
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{id}/validate")))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("validate");
    assert_eq!(resp.status(), 200);
    let receivable_debit: rust_decimal::Decimal = sqlx::query_scalar(
        "SELECT jel.debit FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         JOIN invoices i ON i.journal_entry_id = je.id \
         JOIN accounts a ON a.id = jel.account_id \
         WHERE i.id = ? AND a.number = '1100'",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .expect("receivable debit");
    assert_eq!(receivable_debit.to_string(), "375.2000");
}

// ─── Story 90-1 (#1874, AC 9) — le TTC d'un avoir, sur la liste et le détail ──

/// `GET` authentifié, corps JSON.
async fn get_json(app: &TestApp, token: &str, path: &str) -> serde_json::Value {
    let resp = app
        .client
        .get(app.url(path))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("get");
    assert_eq!(resp.status(), 200, "GET {path}");
    resp.json().await.expect("json")
}

/// Valide la facture `id`, puis émet son avoir : rend la réponse du `POST`.
async fn validate_then_credit(app: &TestApp, token: &str, id: i64) -> serde_json::Value {
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{id}/validate")))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("validate");
    assert_eq!(resp.status(), 200);
    let resp = app
        .client
        .post(app.url("/api/v1/credit-notes"))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({"invoiceId": id, "date": "2026-07-02"}))
        .send()
        .await
        .expect("credit note");
    assert_eq!(resp.status(), 201);
    resp.json().await.expect("credit note json")
}

fn dec_of(v: &serde_json::Value) -> rust_decimal::Decimal {
    v.as_str()
        .unwrap_or_else(|| panic!("montant attendu en chaîne : {v}"))
        .parse()
        .expect("décimal")
}

/// La liste des avoirs rend `totalTtc` (le HT `totalAmount` reste, inchangé), le
/// détail et le `POST` le même. Arrondi nul (100.00 à 8.1 % : 108.10).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn credit_note_list_and_detail_carry_total_ttc(pool: MySqlPool) {
    let company_id = create_seeded_company(&pool).await;
    create_company_user(&pool, company_id, "ttc_avoir", "password-12345").await;
    let app = spawn_app(pool.clone()).await;
    let token = login(&app, "ttc_avoir", "password-12345").await;
    let contact_id = create_contact(&app, &token, "TTC Avoir").await;
    let invoice = create_invoice_81(&app, &token, contact_id).await;
    let posted = validate_then_credit(&app, &token, invoice["id"].as_i64().unwrap()).await;
    let cn_id = posted["id"].as_i64().unwrap();

    let list = get_json(&app, &token, "/api/v1/credit-notes").await;
    let item = &list["items"][0];
    assert_eq!(item["id"], cn_id);
    assert_eq!(item["totalTtc"], "108.1000");
    assert_eq!(item["totalAmount"], "100.0000", "le HT reste sur le fil");

    let detail = get_json(&app, &token, &format!("/api/v1/credit-notes/{cn_id}")).await;
    assert_eq!(dec_of(&detail["totalTtc"]), dec_of(&item["totalTtc"]));
    assert_eq!(dec_of(&posted["totalTtc"]), dec_of(&item["totalTtc"]));
}

/// Arrondi non nul (M1 de B2-P2) : 100.03 à 8.1 % = 108.13 brut, arrondi à 5
/// centimes (108.15, +0.02). La liste (SQL) et le détail (Rust) rendent tous
/// deux le pied de l'avoir (`pied_d_avoir`, Story 85-3), comparés en
/// `Decimal`. Mutation : `from_parts` (ou le helper) sans `rounding_amount`
/// rougit ce test.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn credit_note_total_ttc_counts_its_copied_rounding(pool: MySqlPool) {
    let company_id = create_seeded_company(&pool).await;
    kesh_db::test_fixtures::designate_rounding_account(&pool, company_id)
        .await
        .expect("compte d'arrondi");
    create_company_user(&pool, company_id, "ttc_arrondi", "password-12345").await;
    let app = spawn_app(pool.clone()).await;
    let token = login(&app, "ttc_arrondi", "password-12345").await;
    let contact_id = create_contact(&app, &token, "TTC Arrondi").await;
    let resp = app
        .client
        .post(app.url("/api/v1/invoices"))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({
            "contactId": contact_id,
            "date": "2026-07-01",
            "lines": [
                {"description": "Conseil", "quantity": "1", "unitPrice": "100.03", "vatRate": "8.10"}
            ]
        }))
        .send()
        .await
        .expect("invoice create");
    assert_eq!(resp.status(), 201);
    let invoice: serde_json::Value = resp.json().await.expect("json");
    let posted = validate_then_credit(&app, &token, invoice["id"].as_i64().unwrap()).await;
    let cn_id = posted["id"].as_i64().unwrap();

    let (cn, lines) = kesh_db::repositories::credit_notes::get(&pool, company_id, cn_id)
        .await
        .unwrap()
        .expect("avoir");
    assert!(
        !cn.rounding_amount.is_zero(),
        "l'avoir doit porter un arrondi non nul"
    );
    // Story 85-3 : le pied de l'avoir (règle de l'avoir, celle de sa facture).
    let attendu = kesh_db::repositories::invoices::pied_d_avoir(&cn, &lines)
        .expect("pied")
        .total;
    assert_eq!(attendu, "108.15".parse::<rust_decimal::Decimal>().unwrap());

    let list = get_json(&app, &token, "/api/v1/credit-notes").await;
    assert_eq!(dec_of(&list["items"][0]["totalTtc"]), attendu, "liste");
    let detail = get_json(&app, &token, &format!("/api/v1/credit-notes/{cn_id}")).await;
    assert_eq!(dec_of(&detail["totalTtc"]), attendu, "détail");
    assert_eq!(dec_of(&posted["totalTtc"]), attendu, "POST");
}

// ─── Story 85-3 — le pied (`footer`) et la règle d'arrondi des pièces neuves ──

/// AC-9, AC-10, AC-11, AC-13 — une facture créée par la route prend `per_rate` :
/// deux lignes de 4.995 à 8,1 % ont 0.81 de TVA (par taux), non 0.80 (par ligne).
/// `footer` est exposé sur le brouillon, la pièce validée et l'avoir ; `totalTtc`
/// et `vatBreakdown` en sont tirés ; le débit créance de l'écriture vaut le total ;
/// l'avoir total éteint le reste dû ; la pièce d'une autre société reste 404.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn footer_and_per_rate_rule_on_a_new_invoice(pool: MySqlPool) {
    let company_id = create_seeded_company(&pool).await;
    create_company_user(&pool, company_id, "pied_853", "password-12345").await;
    let app = spawn_app(pool.clone()).await;
    let token = login(&app, "pied_853", "password-12345").await;
    let contact_id = create_contact(&app, &token, "Client Pied").await;
    let resp = app
        .client
        .post(app.url("/api/v1/invoices"))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({
            "contactId": contact_id,
            "date": "2026-07-01",
            "lines": [
                {"description": "A", "quantity": "1", "unitPrice": "4.995", "vatRate": "8.10"},
                {"description": "B", "quantity": "1", "unitPrice": "4.995", "vatRate": "8.10"}
            ]
        }))
        .send()
        .await
        .expect("invoice create");
    assert_eq!(resp.status(), 201);
    let draft: serde_json::Value = resp.json().await.expect("json");
    let id = draft["id"].as_i64().unwrap();
    assert_eq!(
        draft["vatRounding"], "per_rate",
        "pièce neuve : règle par taux"
    );
    let footer = &draft["footer"];
    assert_eq!(dec_of(&footer["net"]), dec_of(&json!("9.99")));
    assert_eq!(footer["vatByRate"].as_array().unwrap().len(), 1);
    assert_eq!(footer["vatByRate"][0]["rate"], "8.10");
    assert_eq!(
        dec_of(&footer["vatByRate"][0]["vat"]),
        dec_of(&json!("0.81"))
    );
    assert_eq!(dec_of(&footer["gross"]), dec_of(&json!("10.80")));
    assert_eq!(
        dec_of(&draft["totalTtc"]),
        dec_of(&footer["gross"]),
        "brouillon : brut"
    );
    assert_eq!(
        dec_of(&draft["vatBreakdown"][0]["vatAmount"]),
        dec_of(&footer["vatByRate"][0]["vat"]),
        "vatBreakdown tiré du pied"
    );
    // La règle est en base, figée.
    let regle: String = sqlx::query_scalar("SELECT vat_rounding FROM invoices WHERE id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(regle, "per_rate");

    // Validée puis créditée : footer, totalTtc, reste dû et écriture d'accord.
    let avoir = validate_then_credit(&app, &token, id).await;
    let detail = get_json(&app, &token, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(detail["vatRounding"], "per_rate");
    assert_eq!(dec_of(&detail["footer"]["total"]), dec_of(&json!("10.80")));
    assert_eq!(
        dec_of(&detail["totalTtc"]),
        dec_of(&detail["footer"]["total"])
    );
    assert_eq!(
        dec_of(&detail["amountDue"]),
        rust_decimal::Decimal::ZERO,
        "avoir total"
    );
    let debit: rust_decimal::Decimal = sqlx::query_scalar(
        "SELECT jel.debit FROM journal_entry_lines jel JOIN invoices i ON i.journal_entry_id = jel.entry_id \
         WHERE i.id = ? AND jel.debit > 0 ORDER BY jel.id LIMIT 1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        debit,
        dec_of(&detail["footer"]["total"]),
        "débit créance = total du pied"
    );
    assert_eq!(
        avoir["vatRounding"], "per_rate",
        "l'avoir prend la règle de sa facture"
    );
    assert_eq!(dec_of(&avoir["footer"]["total"]), dec_of(&json!("10.80")));
    assert_eq!(
        dec_of(&avoir["totalTtc"]),
        dec_of(&avoir["footer"]["total"])
    );
    let cn_id = avoir["id"].as_i64().unwrap();
    let cn = get_json(&app, &token, &format!("/api/v1/credit-notes/{cn_id}")).await;
    assert_eq!(cn["footer"], avoir["footer"]);

    // Une autre société : 404 sur la facture et l'avoir, comme avant.
    let autre = create_seeded_company(&pool).await;
    create_company_user(&pool, autre, "pied_853_autre", "password-12345").await;
    let token_autre = login(&app, "pied_853_autre", "password-12345").await;
    for path in [
        format!("/api/v1/invoices/{id}"),
        format!("/api/v1/credit-notes/{cn_id}"),
    ] {
        let resp = app
            .client
            .get(app.url(&path))
            .header("Authorization", format!("Bearer {token_autre}"))
            .send()
            .await
            .expect("get");
        assert_eq!(resp.status(), 404, "{path}");
    }
}

/// AC-9 — la règle d'une pièce existante ne change jamais : un brouillon
/// `per_line` (pièce d'avant 85-3) garde sa règle après un `PUT`, la validation
/// et le retour en brouillon ; son pied reste par ligne (0.80, non 0.81).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_existing_per_line_draft_keeps_its_rule(pool: MySqlPool) {
    let company_id = create_seeded_company(&pool).await;
    kesh_db::test_fixtures::designate_rounding_account(&pool, company_id)
        .await
        .expect("compte d'arrondi");
    create_company_user(&pool, company_id, "pied_853_old", "password-12345").await;
    let app = spawn_app(pool.clone()).await;
    let token = login(&app, "pied_853_old", "password-12345").await;
    let contact_id = create_contact(&app, &token, "Client Ancien").await;
    let lignes = json!([
        {"description": "A", "quantity": "1", "unitPrice": "4.995", "vatRate": "8.10"},
        {"description": "B", "quantity": "1", "unitPrice": "4.995", "vatRate": "8.10"}
    ]);
    let resp = app
        .client
        .post(app.url("/api/v1/invoices"))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({"contactId": contact_id, "date": "2026-07-01", "lines": lignes}))
        .send()
        .await
        .expect("create");
    assert_eq!(resp.status(), 201);
    let id = resp.json::<serde_json::Value>().await.unwrap()["id"]
        .as_i64()
        .unwrap();
    // Une pièce d'avant 85-3 : la règle par ligne (le défaut de la colonne).
    sqlx::query("UPDATE invoices SET vat_rounding = 'per_line' WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let detail = get_json(&app, &token, &format!("/api/v1/invoices/{id}")).await;
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/invoices/{id}")))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({
            "contactId": contact_id,
            "date": "2026-07-02",
            "lines": lignes,
            "version": detail["version"]
        }))
        .send()
        .await
        .expect("put");
    assert_eq!(resp.status(), 200, "{:?}", resp.text().await);
    let detail = get_json(&app, &token, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(detail["vatRounding"], "per_line", "PUT : règle gardée");
    assert_eq!(
        dec_of(&detail["footer"]["vatByRate"][0]["vat"]),
        dec_of(&json!("0.80"))
    );
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{id}/validate")))
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("validate");
    assert_eq!(resp.status(), 200, "validate");
    let validee: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(
        validee["vatRounding"], "per_line",
        "validation : règle gardée"
    );
    // Le total d'une pièce `per_line` : 9.99 + 0.80 = 10.79, arrondi à 10.80.
    assert_eq!(dec_of(&validee["footer"]["gross"]), dec_of(&json!("10.79")));
    assert_eq!(
        dec_of(&validee["footer"]["rounding"]),
        dec_of(&json!("0.01"))
    );
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{id}/unvalidate")))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({"version": validee["version"]}))
        .send()
        .await
        .expect("unvalidate");
    assert_eq!(resp.status(), 200, "unvalidate");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(
        body["vatRounding"], "per_line",
        "retour en brouillon : règle gardée"
    );
}
