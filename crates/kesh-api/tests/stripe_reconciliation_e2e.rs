//! Story 40-7c (Epic 40, phase 1) — la revue et l'acceptation Stripe, par les
//! routes `GET /api/v1/stripe/review` et `POST /api/v1/stripe/accept`, sur le
//! moteur commun des prestataires (`routes::provider_accept`).
//!
//! Montage : le CSV fictif de 40-7a importé par la route de 40-7b dans trois
//! soldes (CHF, EUR, USD) d'un compte « Stripe boutique » ; écritures de vente
//! posées par `POST /journal-entries` (comme le script des boutiques) ; cours
//! mensuels posés en base ; comptes de versement : la banque principale (CHF)
//! et un compte Wise EUR fictif écrit en base (posé par le dépôt, écrit avant
//! que la route des comptes bancaires n'admette un compte Wise ; la réception
//! s'y insère par le dépôt). Fixtures fictives seulement.
//!
//! ⚠️ Harnais recopié (`test_config`, `spawn_app`, `forge_jwt`), comme dans
//! chacun des fichiers E2E de ce répertoire (choix C70).

mod common;

use std::collections::BTreeSet;
use std::net::SocketAddr;
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta, Utc};
use common::capture_rejeu::CaptureRejeu;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::{BankImportSourceFormat, NewBankImport, NewBankTransaction};
use kesh_db::repositories::bank_imports;
use kesh_db::test_fixtures::{
    SeededCompany, attendre_une_requete_en_cours, disable_rounding_to_5_centimes,
    mark_onboarding_complete, seed_accounting_company,
};
use reqwest::multipart;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::{MySql, MySqlPool, Transaction};

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";
const FIXTURE: &[u8] =
    include_bytes!("../../kesh-import/tests/fixtures/stripe-itemized-payout-fictif.csv");
const STRIPE: &str = "Stripe boutique";

#[derive(Clone)]
struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        TEST_ADMIN_PASSWORD.to_string(),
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
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);
    let app = build_router(state.clone(), "nonexistent-static-dir".to_string());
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
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match tokio::net::TcpStream::connect(addr).await {
            Ok(_) => break,
            Err(_) if std::time::Instant::now() < deadline => {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            Err(e) => panic!("test server not ready in 2s: {e}"),
        }
    }
    TestApp {
        base_url: format!("http://{addr}"),
        client: reqwest::Client::new(),
    }
}

fn forge_jwt(user_id: i64, role: &str, company_id: i64) -> String {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        company_id,
        iat: now,
        exp: now + 3600,
    };
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
    )
    .unwrap()
}

/// Société multi-devises, trois soldes Stripe (CHF avec frais CHF et
/// versement vers la banque principale ; EUR avec frais EUR et versement vers
/// un compte Wise EUR ; USD sans frais ni versement), cours mensuels de
/// janvier à mars 2020, et le fichier de 40-7a importé.
struct Ctx {
    pool: MySqlPool,
    app: TestApp,
    jwt: String,
    seeded: SeededCompany,
    chf: i64,
    eur: i64,
    usd: i64,
    frais_chf: i64,
    frais_eur: i64,
    produit: i64,
    banque: i64,
    wise_eur_ledger: i64,
    ba_banque: i64,
    ba_wise: i64,
    ba_chf: i64,
    ba_eur: i64,
}

async fn compte(
    pool: &MySqlPool,
    company_id: i64,
    numero: &str,
    type_: &str,
    devise: Option<&str>,
) -> i64 {
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable, currency) \
         VALUES (?, ?, ?, ?, 1, 1, ?)",
    )
    .bind(company_id)
    .bind(numero)
    .bind(format!("Compte {numero}"))
    .bind(type_)
    .bind(devise)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

async fn cours(pool: &MySqlPool, company_id: i64, devise: &str, mois: &str, valeur: &str) {
    sqlx::query(
        "INSERT INTO exchange_rates (company_id, currency, kind, rate_date, rate, source) \
         VALUES (?, ?, 'month', ?, ?, 'afc')",
    )
    .bind(company_id)
    .bind(devise)
    .bind(mois)
    .bind(valeur)
    .execute(pool)
    .await
    .unwrap();
}

fn d(s: &str) -> NaiveDate {
    NaiveDate::from_str(s).unwrap()
}

fn hash64(seed: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    seed.hash(&mut h);
    format!("{:0>64x}", h.finish())
}

/// Le montage sans import (un test l'importe en deux fichiers).
async fn monter_sans_import(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    disable_rounding_to_5_centimes(pool, seeded.company_id)
        .await
        .expect("arrondi");
    let c = seeded.company_id;
    let gain = compte(pool, c, "6950", "Revenue", None).await;
    let perte = compte(pool, c, "6960", "Expense", None).await;
    let transit = compte(pool, c, "1090", "Asset", None).await;
    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = TRUE, fx_gain_account_id = ?, \
         fx_loss_account_id = ?, fx_transit_account_id = ? WHERE id = ?",
    )
    .bind(gain)
    .bind(perte)
    .bind(transit)
    .bind(c)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("UPDATE fiscal_years SET multi_currency = TRUE WHERE id = ?")
        .bind(seeded.fiscal_year_id)
        .execute(pool)
        .await
        .unwrap();
    for mois in ["2020-01-01", "2020-02-01", "2020-03-01"] {
        cours(pool, c, "EUR", mois, "0.95").await;
        cours(pool, c, "USD", mois, "0.90").await;
    }
    let banque = compte(pool, c, "1020", "Asset", None).await;
    let ba_banque = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Banque', 'CH9300762011623852957', TRUE, ?)",
    )
    .bind(c)
    .bind(banque)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let wise_eur_ledger = compte(pool, c, "1025", "Asset", Some("EUR")).await;
    let ba_wise = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, is_primary, journal_account_id, \
         provider, provider_account) VALUES (?, 'Wise', FALSE, ?, 'wise', 'Wise fictif')",
    )
    .bind(c)
    .bind(wise_eur_ledger)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let mut ctx = Ctx {
        pool: pool.clone(),
        app: spawn_app(pool.clone()).await,
        jwt: forge_jwt(seeded.admin_user_id, "Admin", c),
        chf: compte(pool, c, "1030", "Asset", None).await,
        eur: compte(pool, c, "1031", "Asset", Some("EUR")).await,
        usd: compte(pool, c, "1032", "Asset", Some("USD")).await,
        frais_chf: compte(pool, c, "6940", "Expense", None).await,
        frais_eur: compte(pool, c, "6941", "Expense", Some("EUR")).await,
        produit: compte(pool, c, "3400", "Revenue", None).await,
        banque,
        wise_eur_ledger,
        ba_banque,
        ba_wise,
        seeded,
        ba_chf: 0,
        ba_eur: 0,
    };
    ctx.ba_chf = ctx
        .solde(ctx.chf, Some(ctx.frais_chf), Some(ctx.ba_banque))
        .await;
    ctx.ba_eur = ctx
        .solde(ctx.eur, Some(ctx.frais_eur), Some(ctx.ba_wise))
        .await;
    ctx.solde(ctx.usd, None, None).await;
    ctx
}

async fn monter(pool: &MySqlPool) -> Ctx {
    let ctx = monter_sans_import(pool).await;
    let (s, b) = ctx.importer(FIXTURE).await;
    assert_eq!(s, 201, "import : {b}");
    ctx
}

impl Ctx {
    async fn req(
        &self,
        methode: reqwest::Method,
        chemin: &str,
        corps: Option<Value>,
        jeton: &str,
    ) -> (u16, Value) {
        let mut r = self
            .app
            .client
            .request(methode, format!("{}{chemin}", self.app.base_url))
            .bearer_auth(jeton);
        if let Some(c) = corps {
            r = r.json(&c);
        }
        let resp = r.send().await.unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    async fn post(&self, chemin: &str, corps: Value) -> (u16, Value) {
        self.req(reqwest::Method::POST, chemin, Some(corps), &self.jwt)
            .await
    }

    async fn count(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn solde(&self, ledger: i64, fee: Option<i64>, payout: Option<i64>) -> i64 {
        let (s, b) = self
            .post(
                "/api/v1/bank-accounts",
                json!({
                    "bankName": "Stripe",
                    "journalAccountId": ledger,
                    "stripe": { "account": STRIPE, "feeAccountId": fee, "payoutBankAccountId": payout },
                }),
            )
            .await;
        assert_eq!(s, 201, "solde Stripe : {b}");
        b["id"].as_i64().unwrap()
    }

    async fn importer(&self, fichier: &[u8]) -> (u16, Value) {
        let form = multipart::Form::new()
            .part(
                "file",
                multipart::Part::bytes(fichier.to_vec())
                    .file_name("payouts.csv")
                    .mime_str("text/csv")
                    .unwrap(),
            )
            .text("account", STRIPE.to_string());
        let resp = self
            .app
            .client
            .post(format!("{}/api/v1/stripe-imports", self.app.base_url))
            .bearer_auth(&self.jwt)
            .multipart(form)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    /// Une écriture passée par `POST /journal-entries` : débit `debit`
    /// (en devise si `devise` porte montant et cours), crédit `credit`, au
    /// même CHF.
    async fn ecriture(
        &self,
        date: &str,
        libelle: &str,
        debit: (i64, Option<(&str, &str)>),
        credit: (i64, Option<(&str, &str)>),
        chf: &str,
    ) -> i64 {
        let ligne = |compte: i64, sens_debit: bool, devise: Option<(&str, &str)>| {
            let mut l = if sens_debit {
                json!({ "accountId": compte, "debit": chf, "credit": "0" })
            } else {
                json!({ "accountId": compte, "debit": "0", "credit": chf })
            };
            if let Some((montant, cours)) = devise {
                l["foreign"] = json!({ "amount": montant, "rate": cours, "rateSource": "manual" });
            }
            l
        };
        let (s, b) = self
            .post(
                "/api/v1/journal-entries",
                json!({
                    "entryDate": date,
                    "journal": "Ventes",
                    "description": libelle,
                    "lines": [ligne(debit.0, true, debit.1), ligne(credit.0, false, credit.1)],
                }),
            )
            .await;
        assert_eq!(s, 201, "écriture : {b}");
        b["id"].as_i64().unwrap()
    }

    /// Une vente de la boutique : débit du solde Stripe `ledger`, crédit du
    /// produit.
    async fn vente(
        &self,
        date: &str,
        libelle: &str,
        ledger: i64,
        chf: &str,
        devise: Option<(&str, &str)>,
    ) -> i64 {
        self.ecriture(date, libelle, (ledger, devise), (self.produit, None), chf)
            .await
    }

    /// Les ventes des boutiques : deux concordantes (CHF, EUR), une au mauvais
    /// montant (ch_TEST0002), deux pour la même charge (ch_TEST0004), une sans
    /// charge (ch_TESTSANS) ; ch_TEST0099 n'a pas de vente.
    async fn ventes(&self) -> std::collections::HashMap<&'static str, i64> {
        let mut v = std::collections::HashMap::new();
        v.insert(
            "1",
            self.vente(
                "2020-01-29",
                "Boutique, commande 1001 · TXN ch_TEST0001",
                self.chf,
                "100.00",
                None,
            )
            .await,
        );
        v.insert(
            "2",
            self.vente(
                "2020-01-30",
                "Boutique, commande 1002 (ch_TEST0002)",
                self.chf,
                "55.00",
                None,
            )
            .await,
        );
        v.insert(
            "3",
            self.vente(
                "2020-02-05",
                "Boutique, commande 1003 · TXN ch_TEST0003",
                self.eur,
                "190.00",
                Some(("200", "0.95")),
            )
            .await,
        );
        for (cle, libelle) in [
            ("4a", "Boutique, commande 1004 · ch_TEST0004"),
            ("4b", "Doublon de la commande 1004 · ch_TEST0004"),
        ] {
            v.insert(
                cle,
                self.vente(
                    "2020-02-12",
                    libelle,
                    self.usd,
                    "36.00",
                    Some(("40", "0.90")),
                )
                .await,
            );
        }
        v.insert(
            "sans",
            self.vente(
                "2020-02-13",
                "Boutique, commande 1009 · ch_TESTSANS",
                self.eur,
                "9.50",
                Some(("10", "0.95")),
            )
            .await,
        );
        v
    }

    async fn revue_avec(&self, jeton: &str) -> (u16, Value) {
        self.req(
            reqwest::Method::GET,
            &format!(
                "/api/v1/stripe/review?account=Stripe%20boutique&fiscalYearId={}",
                self.seeded.fiscal_year_id
            ),
            None,
            jeton,
        )
        .await
    }

    async fn revue(&self) -> Value {
        let (s, b) = self.revue_avec(&self.jwt).await;
        assert_eq!(s, 200, "revue : {b}");
        b
    }

    async fn accepter(&self, propositions: Vec<Value>) -> (u16, Value) {
        self.post(
            "/api/v1/stripe/accept",
            json!({ "account": STRIPE, "proposals": propositions }),
        )
        .await
    }

    async fn tx(&self, transaction_id: &str) -> i64 {
        sqlx::query_scalar("SELECT id FROM bank_transactions WHERE transaction_id = ?")
            .bind(transaction_id)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn etat(&self, id: i64) -> (String, Option<i64>) {
        sqlx::query_as("SELECT status, matched_entry_id FROM bank_transactions WHERE id = ?")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn ecritures(&self) -> i64 {
        self.count("SELECT COUNT(*) FROM journal_entries").await
    }

    /// Une transaction insérée par le dépôt sur le compte bancaire `bank` (la
    /// réception d'un versement, côté banque ou Wise).
    async fn reception(&self, bank: i64, montant: &str, devise: &str, le: &str) -> i64 {
        let jour = d(le);
        let cle = format!("{bank}-{montant}-{devise}-{le}");
        let mut tx = self.pool.begin().await.unwrap();
        let (_, txs) = bank_imports::create_with_transactions(
            &mut tx,
            NewBankImport {
                company_id: self.seeded.company_id,
                bank_account_id: bank,
                filename: "reception.xml".into(),
                file_hash: hash64(&cle),
                source_format: BankImportSourceFormat::Camt053V04,
                statement_id: Some(format!("RECEPTION-{cle}")),
                period_from: jour,
                period_to: jour,
                opening_balance: None,
                closing_balance: None,
                transaction_count: 1,
                imported_by_user_id: self.seeded.admin_user_id,
            },
            vec![NewBankTransaction {
                company_id: self.seeded.company_id,
                bank_account_id: bank,
                booking_date: jour,
                value_date: Some(jour),
                amount: Decimal::from_str(montant).unwrap(),
                currency: devise.into(),
                reference: None,
                details: "Argent reçu de Stripe".into(),
                end_to_end_id: None,
                transaction_id: None,
                counterparty_iban: None,
                counterparty_name: Some("Stripe".into()),
                counterparty_email: None,
                provider_type: None,
            }],
        )
        .await
        .expect("import de la réception");
        tx.commit().await.unwrap();
        txs[0].id
    }

    async fn rattacher(&self, transaction: i64, ecriture: i64) -> (u16, Value) {
        self.post(
            &format!("/api/v1/reconciliation/transactions/{transaction}/link-entry"),
            json!({ "journalEntryId": ecriture }),
        )
        .await
    }
}

/// La proposition de la revue qui porte la transaction `id`.
fn proposition(revue: &Value, id: i64) -> Value {
    revue["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["transaction"]["id"] == id)
        .cloned()
        .unwrap_or_else(|| panic!("aucune proposition pour {id} : {revue}"))
}

/// `(motif, transactionId)` d'une liste, en ensemble (l'ordre est celui des
/// dates, contrôlé ailleurs par la revue commune).
fn codes(liste: &Value) -> BTreeSet<(String, Option<String>)> {
    liste
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["code"].as_str().unwrap().to_string(),
                f["transaction"]["transactionId"]
                    .as_str()
                    .map(str::to_string),
            )
        })
        .collect()
}

fn genres(revue: &Value) -> BTreeSet<(String, String)> {
    revue["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["type"].as_str().unwrap().to_string(),
                p["transaction"]["transactionId"]
                    .as_str()
                    .unwrap()
                    .to_string(),
            )
        })
        .collect()
}

fn paire(code: &str, txid: Option<&str>) -> (String, Option<String>) {
    (code.to_string(), txid.map(str::to_string))
}

/// Une ligne lue : compte, débit, crédit, montant en devise, cours.
type Ligne = (i64, Decimal, Decimal, Option<Decimal>, Option<Decimal>);

async fn lignes(pool: &MySqlPool, ecriture: i64) -> Vec<Ligne> {
    sqlx::query_as(
        "SELECT account_id, debit, credit, amount_currency, exchange_rate \
         FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(ecriture)
    .fetch_all(pool)
    .await
    .unwrap()
}

// ============================================================
// AC-1 à AC-6 — la revue, puis tout accepter
// ============================================================

/// La revue liste ce qu'il faut et n'écrit rien ; l'acceptation du tout
/// rattache les charges, écrit frais et versements au bon CHF, à la date de
/// la transaction, au libellé de l'import ; la seconde revue ne propose plus
/// rien et liste les versements sans réception ; une réception EUR rattachée
/// fait disparaître l'écart, une réception CHF du même nombre est refusée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn revue_puis_acceptation_du_tout(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let ecritures_avant = ctx.ecritures().await;
    let audit_avant = ctx.count("SELECT COUNT(*) FROM audit_log").await;

    let revue = ctx.revue().await;
    assert_eq!(revue["account"], STRIPE);
    assert_eq!(
        ctx.ecritures().await,
        ecritures_avant,
        "la revue n'écrit rien"
    );
    assert_eq!(
        ctx.count("SELECT COUNT(*) FROM audit_log").await,
        audit_avant,
        "la revue ne trace rien"
    );
    let p = |g: &str, t: &str| (g.to_string(), t.to_string());
    assert_eq!(
        genres(&revue),
        BTreeSet::from([
            p("link_entry", "txn_TEST0001"),
            p("fee", "txn_TEST0001:FEE"),
            p("fee", "txn_TEST0002:FEE"),
            p("fee", "txn_TEST0003:FEE"),
            p("fee", "txn_TEST0004"),
            p("payout", "po_TEST0001"),
            p("link_entry", "txn_TEST0005"),
            p("fee", "txn_TEST0005:FEE"),
            p("fee", "txn_TEST0006:FEE"),
            p("fee", "txn_TEST0007"),
            p("fee", "txn_TEST0007:FEE"),
            p("payout", "po_TEST0002"),
        ]),
        "{revue}"
    );
    assert_eq!(revue["counts"]["proposals"], 12);
    let lien = proposition(&revue, ctx.tx("txn_TEST0005").await);
    assert_eq!(lien["journalEntryId"], ventes["3"]);
    assert_eq!(lien["entry"]["ids"], json!(["ch_TEST0003"]));
    let versement = proposition(&revue, ctx.tx("po_TEST0002").await);
    assert_eq!(versement["payoutBankAccountId"], ctx.ba_wise);
    assert_eq!(versement["payoutAccountLabel"], "Wise");
    assert_eq!(versement["transaction"]["amount"], "-270.30");
    assert!(!revue.to_string().contains("vat"), "aucun code TVA");
    assert_eq!(
        codes(&revue["gaps"]),
        BTreeSet::from([
            paire("amount_or_currency_mismatch", Some("txn_TEST0002")),
            paire("receipt_without_sale", Some("txn_TEST0006")),
            paire("sale_without_receipt", None),
        ]),
        "{revue}"
    );
    assert_eq!(
        codes(&revue["toReview"]),
        BTreeSet::from([
            paire("refund", Some("txn_TEST0003")),
            paire("ambiguous_sale", Some("txn_TEST0008")),
            paire("fee_account_missing", Some("txn_TEST0008:FEE")),
            paire("payout_account_missing", Some("po_TEST0003")),
            paire("other_category", Some("txn_TEST0009")),
            paire("payout_reversal", Some("po_TEST0004")),
        ]),
        "{revue}"
    );

    // Tout accepter, en renvoyant les propositions de la revue telles quelles.
    let propositions: Vec<Value> = revue["proposals"].as_array().unwrap().clone();
    let (s, b) = ctx.accepter(propositions).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"], json!([]), "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 12, "{b}");
    // Les charges pointent leur vente ; aucune écriture pour elles.
    assert_eq!(
        ctx.etat(ctx.tx("txn_TEST0001").await).await,
        ("reconciled".into(), Some(ventes["1"]))
    );
    assert_eq!(
        ctx.etat(ctx.tx("txn_TEST0005").await).await,
        ("reconciled".into(), Some(ventes["3"]))
    );
    assert_eq!(
        ctx.ecritures().await,
        ecritures_avant + 10,
        "dix écritures : huit frais, deux versements"
    );
    // Frais CHF : à la date de la charge (non à sa date de disponibilité), au
    // libellé de la transaction.
    let frais_tx = ctx.tx("txn_TEST0001:FEE").await;
    let frais = ctx.etat(frais_tx).await.1.unwrap();
    assert_eq!(
        lignes(&pool, frais).await,
        vec![
            (ctx.chf, dec!(0), dec!(3.20), None, None),
            (ctx.frais_chf, dec!(3.20), dec!(0), None, None),
        ]
    );
    let (journal, libelle, date): (String, String, NaiveDate) =
        sqlx::query_as("SELECT journal, description, entry_date FROM journal_entries WHERE id = ?")
            .bind(frais)
            .fetch_one(&pool)
            .await
            .unwrap();
    let details: String = sqlx::query_scalar("SELECT details FROM bank_transactions WHERE id = ?")
        .bind(frais_tx)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(journal, "Banque");
    assert_eq!(libelle, details, "le libellé de la transaction");
    assert!(
        libelle.starts_with("Frais Stripe · Encaissement Stripe de 100.00 CHF -3.20=96.80 CHF"),
        "{libelle}"
    );
    assert!(libelle.ends_with(" - po_TEST0001"), "{libelle}");
    assert_eq!(date, d("2020-01-29"), "date de la charge, non 2020-02-03");
    // Frais rendus (remboursement) : débit du solde.
    let rendu = ctx.etat(ctx.tx("txn_TEST0003:FEE").await).await.1.unwrap();
    assert_eq!(
        lignes(&pool, rendu).await[0],
        (ctx.chf, dec!(0.60), dec!(0), None, None)
    );
    // Frais EUR au cours de février : 6.00 EUR, 5.70 CHF, des deux côtés.
    let frais_eur = ctx.etat(ctx.tx("txn_TEST0005:FEE").await).await.1.unwrap();
    assert_eq!(
        lignes(&pool, frais_eur).await,
        vec![
            (
                ctx.eur,
                dec!(0),
                dec!(5.70),
                Some(dec!(6.00)),
                Some(dec!(0.95))
            ),
            (
                ctx.frais_eur,
                dec!(5.70),
                dec!(0),
                Some(dec!(6.00)),
                Some(dec!(0.95))
            ),
        ]
    );
    // Versement EUR : débit Wise EUR, crédit solde Stripe EUR, 270.30 EUR au
    // même cours, même CHF ; daté du versement.
    let po2 = ctx.tx("po_TEST0002").await;
    let e_po2 = ctx.etat(po2).await.1.unwrap();
    let l = lignes(&pool, e_po2).await;
    assert_eq!(l.len(), 2);
    assert_eq!((l[0].0, l[1].0), (ctx.eur, ctx.wise_eur_ledger), "{l:?}");
    assert_eq!(l[0].2, l[1].1, "même CHF");
    assert_eq!(
        (l[0].3, l[0].4, l[1].3, l[1].4),
        (
            Some(dec!(270.30)),
            Some(dec!(0.95)),
            Some(dec!(270.30)),
            Some(dec!(0.95))
        )
    );
    let (libelle, date): (String, NaiveDate) =
        sqlx::query_as("SELECT description, entry_date FROM journal_entries WHERE id = ?")
            .bind(e_po2)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(libelle, "Versement Stripe po_TEST0002 270.30 EUR");
    assert_eq!(date, d("2020-02-10"));
    // Versement CHF : vers la banque principale, 125.15.
    let e_po1 = ctx.etat(ctx.tx("po_TEST0001").await).await.1.unwrap();
    assert_eq!(
        lignes(&pool, e_po1).await,
        vec![
            (ctx.chf, dec!(0), dec!(125.15), None, None),
            (ctx.banque, dec!(125.15), dec!(0), None, None),
        ]
    );
    // Une trace par proposition acceptée, sous l'acteur.
    assert_eq!(
        ctx.count(
            "SELECT COUNT(*) FROM audit_log WHERE action = 'provider.proposal_accepted' \
             AND actor_type = 'user' AND JSON_VALUE(details_json, '$.provider') = 'stripe'"
        )
        .await,
        12
    );

    // Seconde revue : plus rien à proposer ; les deux versements attendent leur
    // réception.
    let seconde = ctx.revue().await;
    assert_eq!(seconde["proposals"], json!([]), "{seconde}");
    let mut attendu = codes(&revue["gaps"]);
    attendu.insert(paire("payout_without_receipt", Some("po_TEST0001")));
    attendu.insert(paire("payout_without_receipt", Some("po_TEST0002")));
    assert_eq!(codes(&seconde["gaps"]), attendu, "{seconde}");
    assert_eq!(codes(&seconde["toReview"]), codes(&revue["toReview"]));
    let ecart = seconde["gaps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["transaction"]["transactionId"] == "po_TEST0002")
        .unwrap();
    assert_eq!(
        ecart["details"],
        json!({ "payoutId": "po_TEST0002", "journalEntryId": e_po2, "payoutBankAccountId": ctx.ba_wise })
    );

    // AC-1 : une transaction CHF du même nombre ne se rattache pas à l'écriture
    // d'un versement EUR ; la réception Wise EUR, si (autre côté, même devise).
    let chf = ctx
        .reception(ctx.ba_banque, "270.30", "CHF", "2020-02-11")
        .await;
    let (s, b) = ctx.rattacher(chf, e_po2).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (409, Some("RECONCILIATION_ENTRY_NOT_LINKABLE")),
        "{b}"
    );
    let wise = ctx
        .reception(ctx.ba_wise, "270.30", "EUR", "2020-02-11")
        .await;
    let (s, b) = ctx.rattacher(wise, e_po2).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        ctx.count(&format!(
            "SELECT COUNT(*) FROM bank_transactions WHERE matched_entry_id = {e_po2}"
        ))
        .await,
        2,
        "deux transactions sur l'écriture du versement"
    );
    let troisieme = ctx.revue().await;
    let sans_reception: Vec<&Value> = troisieme["gaps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g["code"] == "payout_without_receipt")
        .collect();
    assert_eq!(sans_reception.len(), 1, "{troisieme}");
    assert_eq!(
        sans_reception[0]["transaction"]["transactionId"],
        "po_TEST0001"
    );
}

// ============================================================
// Décision (c) du 21.11 — ce qu'on n'accepte pas se traite à la main par l'API
// ============================================================

/// Une proposition qu'on n'accepte pas reste proposée ; une ligne à examiner
/// (remboursement CHF, retour de versement USD) se traite par une écriture
/// passée à la main, en devise, puis le rattachement — et sort de la revue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn non_accepte_reste_propose_et_se_traite_a_la_main(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let revue = ctx.revue().await;
    let n = revue["counts"]["proposals"].as_i64().unwrap();
    assert_eq!(
        n, 10,
        "sans vente : huit frais et deux versements — {revue}"
    );
    // On accepte un seul frais : les autres propositions restent.
    let frais = proposition(&revue, ctx.tx("txn_TEST0001:FEE").await);
    let (s, b) = ctx.accepter(vec![frais]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let seconde = ctx.revue().await;
    assert_eq!(seconde["counts"]["proposals"], n - 1, "{seconde}");

    // Le remboursement CHF : écriture à la main, puis rattachement.
    let remboursement = ctx.tx("txn_TEST0003").await;
    let e = ctx
        .ecriture(
            "2020-01-31",
            "Remboursement de la vente A",
            (ctx.produit, None),
            (ctx.chf, None),
            "20.00",
        )
        .await;
    let (s, b) = ctx.rattacher(remboursement, e).await;
    assert_eq!(s, 200, "{b}");
    // Le retour de versement USD : écriture en devise, puis rattachement.
    let retour = ctx.tx("txn_TEST0009").await;
    let e = ctx
        .ecriture(
            "2020-02-20",
            "Retour du versement po_TEST0003",
            (ctx.produit, None),
            (ctx.usd, Some(("38.54", "0.90"))),
            "34.69",
        )
        .await;
    let (s, b) = ctx.rattacher(retour, e).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(retour).await, ("reconciled".into(), Some(e)));
    let troisieme = ctx.revue().await;
    let restes = codes(&troisieme["toReview"]);
    assert!(
        !restes.contains(&paire("refund", Some("txn_TEST0003"))),
        "{troisieme}"
    );
    assert!(
        !restes.contains(&paire("other_category", Some("txn_TEST0009"))),
        "{troisieme}"
    );
    assert_eq!(troisieme["counts"]["proposals"], n - 1);
}

// ============================================================
// AC-4 c — versement importé en deux fichiers
// ============================================================

/// Un versement dont les lignes arrivent par deux fichiers : son montant est
/// fixé au premier, la ligne du second le fait mentir → écart
/// `payout_total_mismatch`, aucune proposition.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_importe_en_deux_fichiers_ecart_de_total(pool: MySqlPool) {
    let ctx = monter_sans_import(&pool).await;
    let entete = std::str::from_utf8(FIXTURE)
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .to_string();
    let premier = format!(
        "{entete}\npo_DEUX,2020-02-03 00:00:00,txn_D1,2020-01-29 10:00:00,2020-02-03 00:00:00,chf,100.00,3.20,96.80,charge,Vente 1,ch_D1,ch_D1\n"
    );
    let second = format!(
        "{entete}\npo_DEUX,2020-02-03 00:00:00,txn_D2,2020-01-30 10:00:00,2020-02-03 00:00:00,chf,50.00,1.75,48.25,charge,Vente 2,ch_D2,ch_D2\n"
    );
    let (s, b) = ctx.importer(premier.as_bytes()).await;
    assert_eq!(s, 201, "{b}");
    let (s, b) = ctx.importer(second.as_bytes()).await;
    assert_eq!(s, 201, "{b}");
    let revue = ctx.revue().await;
    assert!(
        !genres(&revue).iter().any(|(g, _)| g == "payout"),
        "{revue}"
    );
    let ecart = revue["gaps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["code"] == "payout_total_mismatch")
        .unwrap_or_else(|| panic!("écart de total attendu : {revue}"));
    assert_eq!(
        ecart["details"],
        json!({ "payoutId": "po_DEUX", "expected": "96.80", "found": "145.05" })
    );
    // L'acceptation forcée du versement est périmée, rien d'écrit.
    let po = ctx.tx("po_DEUX").await;
    let avant = ctx.ecritures().await;
    let (s, b) = ctx
        .accepter(vec![json!({ "type": "payout", "bankTransactionId": po })])
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE");
    assert_eq!(b["failed"][0]["details"]["reason"], "payout_total_mismatch");
    assert_eq!(ctx.ecritures().await, avant);
}

// ============================================================
// AC-6 — rejugement, refus par proposition
// ============================================================

/// Un versement accepté deux fois : la seconde est périmée, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_accepte_deux_fois_le_second_perime(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let revue = ctx.revue().await;
    let v = proposition(&revue, ctx.tx("po_TEST0002").await);
    let (s, b) = ctx.accepter(vec![v.clone()]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    assert_eq!(b["accepted"][0]["type"], "payout");
    let avant = ctx.ecritures().await;
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]));
    assert_eq!(b["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE");
    assert_eq!(
        b["failed"][0]["details"]["reason"],
        "transaction_not_pending"
    );
    assert_eq!(ctx.ecritures().await, avant, "rien d'écrit");
}

/// Règle le compte de versement du solde Stripe qui porte le compte du plan
/// `ledger` (SQL direct : le garde de l'API refuserait certains réglages que
/// les tests de refus veulent pourtant atteindre).
async fn regler_versement(ctx: &Ctx, ledger: i64, destination: i64) {
    sqlx::query("UPDATE bank_accounts SET payout_bank_account_id = ? WHERE journal_account_id = ?")
        .bind(destination)
        .bind(ledger)
        .execute(&ctx.pool)
        .await
        .unwrap();
}

/// Un compte bancaire ordinaire de plus, au compte du plan donné (ou sans).
async fn banque_de_plus(ctx: &Ctx, nom: &str, iban: &str, ledger: Option<i64>) -> i64 {
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, ?, ?, FALSE, ?)",
    )
    .bind(ctx.seeded.company_id)
    .bind(nom)
    .bind(iban)
    .bind(ledger)
    .execute(&ctx.pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Un `payout` forcé par un client d'API est rejugé à l'acceptation (revue P1
/// M1) : un retour de versement et un versement de montant positif sont
/// périmés sous leur motif, sans écriture — le sens de l'écriture serait sinon
/// inversé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_a_retour_ou_positif_refuse_a_l_acceptation(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    // Le solde USD n'a pas de compte de versement : on lui en règle un, en
    // USD aussi, pour que seul le rejugement du versement puisse refuser (une
    // destination CHF ferait refuser par `STRIPE_PAYOUT_ACCOUNT_INVALID`,
    // motif `currency`).
    let usd_destination = compte(&pool, ctx.seeded.company_id, "1033", "Asset", Some("USD")).await;
    let ba_usd = banque_de_plus(
        &ctx,
        "Banque USD",
        "CH4431999123000889012",
        Some(usd_destination),
    )
    .await;
    regler_versement(&ctx, ctx.usd, ba_usd).await;
    // Un versement positif (frais seuls : − Σ net > 0) en CHF.
    let entete = std::str::from_utf8(FIXTURE)
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .to_string();
    let positif = format!(
        "{entete}\npo_POS,2020-02-20 00:00:00,txn_POS1,2020-02-18 10:00:00,2020-02-20 00:00:00,chf,-5.00,0.00,-5.00,fee,Frais fictifs seuls,,\n"
    );
    let (s, b) = ctx.importer(positif.as_bytes()).await;
    assert_eq!(s, 201, "{b}");
    let avant = ctx.ecritures().await;
    for (versement, motif) in [
        ("po_TEST0004", "payout_reversal"),
        ("po_POS", "payout_not_negative"),
    ] {
        let id = ctx.tx(versement).await;
        let (s, b) = ctx
            .accepter(vec![json!({ "type": "payout", "bankTransactionId": id })])
            .await;
        assert_eq!(s, 200, "{versement} : {b}");
        assert_eq!(b["accepted"], json!([]), "{versement} : {b}");
        assert_eq!(
            b["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE",
            "{versement} : {b}"
        );
        assert_eq!(b["failed"][0]["details"]["reason"], motif, "{b}");
        assert_eq!(ctx.etat(id).await, ("pending".into(), None), "{versement}");
    }
    assert_eq!(ctx.ecritures().await, avant, "rien d'écrit");
}

/// Les refus propres à la destination d'un versement (revue P1 L3) : compte
/// sans compte du plan (`BANK_ACCOUNT_NOT_CONFIGURED`), compte du plan d'un
/// autre type (`VALIDATION_ERROR`) ou d'une autre devise que le solde
/// (`STRIPE_PAYOUT_ACCOUNT_INVALID`, `currency`) ; rien d'écrit, le versement
/// reste à traiter.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn destination_de_versement_sans_plan_de_mauvais_type_ou_de_mauvaise_devise(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0001").await; // CHF
    let avant = ctx.ecritures().await;

    let sans_plan = banque_de_plus(&ctx, "Sans plan", "CH5604835012345678009", None).await;
    regler_versement(&ctx, ctx.chf, sans_plan).await;
    let (s, b) = ctx
        .accepter(vec![json!({ "type": "payout", "bankTransactionId": po })])
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"][0]["errorCode"], "BANK_ACCOUNT_NOT_CONFIGURED",
        "{b}"
    );
    assert_eq!(b["failed"][0]["details"]["bankAccountId"], sans_plan);

    let mauvais_type =
        banque_de_plus(&ctx, "Charge", "CH4431999123000889012", Some(ctx.frais_chf)).await;
    regler_versement(&ctx, ctx.chf, mauvais_type).await;
    let (s, b) = ctx
        .accepter(vec![json!({ "type": "payout", "bankTransactionId": po })])
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"][0]["errorCode"], "VALIDATION_ERROR", "{b}");
    assert_eq!(
        b["failed"][0]["details"]["reason"], "counterparty_wrong_type",
        "{b}"
    );

    // Un solde CHF versé sur un compte du plan en EUR : la règle du réglage,
    // rejugée (revue d'intégration de l'Epic 39, M2).
    regler_versement(&ctx, ctx.chf, ctx.ba_wise).await;
    let (s, b) = ctx
        .accepter(vec![json!({ "type": "payout", "bankTransactionId": po })])
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"][0]["errorCode"], "STRIPE_PAYOUT_ACCOUNT_INVALID",
        "{b}"
    );
    assert_eq!(b["failed"][0]["details"]["reason"], "currency", "{b}");
    assert_eq!(b["failed"][0]["details"]["bankAccountId"], ctx.ba_wise);
    assert_eq!(ctx.ecritures().await, avant, "rien d'écrit");
    assert_eq!(ctx.etat(po).await, ("pending".into(), None));
}

/// La garde `locked_accounts` d'`accept_payout` (revue P1 L1) : une destination
/// que le lot n'a pas verrouillée périme la proposition
/// (`provider_settings_changed`) ; verrouillée, le versement s'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn destination_non_verrouillee_perime_le_versement(pool: MySqlPool) {
    use kesh_api::routes::provider_accept::{AcceptContext, EngineProposal, Refusal};
    use kesh_api::routes::stripe::{OwnProposal, StripeProposal};
    let ctx = monter(&pool).await;
    let c = ctx.seeded.company_id;
    let po = ctx.tx("po_TEST0002").await;
    let proposition = StripeProposal::Own(OwnProposal::Payout {
        bank_transaction_id: po,
        payout_bank_account_id: None,
    });
    for (verrouilles, attendu_perime) in [(vec![], true), (vec![ctx.ba_wise], false)] {
        let mut tx = pool.begin().await.unwrap();
        let balances = kesh_db::repositories::bank_accounts::list_provider_balances(
            &mut *tx,
            c,
            kesh_reconciliation::stripe::SPEC.provider,
            STRIPE,
        )
        .await
        .unwrap();
        let contexte = AcceptContext {
            spec: &kesh_reconciliation::stripe::SPEC,
            company_id: c,
            acteur: kesh_db::entities::audit_log::Acteur {
                user_id: ctx.seeded.admin_user_id,
                api_key_id: None,
            },
            account: STRIPE,
            balances: balances.into_iter().map(|b| (b.account.id, b)).collect(),
            locked_entries: Default::default(),
            ambiguous_sales: Default::default(),
            locked_accounts: &verrouilles,
        };
        let r = proposition.accept(&mut tx, &contexte).await;
        tx.rollback().await.unwrap();
        match (r, attendu_perime) {
            (Err(Refusal::Failed(f)), true) => {
                assert_eq!(f.error_code, "PROVIDER_PROPOSAL_STALE");
                assert_eq!(f.details.unwrap()["reason"], "provider_settings_changed");
            }
            (Ok(a), false) => assert_eq!(a.kind, "payout"),
            (r, _) => panic!("verrouillés {verrouilles:?} : {r:?}"),
        }
    }
}

/// La vente rattachée entre la revue et l'acceptation : le rattachement de la
/// charge est périmé ; le reste du lot est accepté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn vente_rattachee_entre_la_revue_et_l_acceptation(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let revue = ctx.revue().await;
    let charge = ctx.tx("txn_TEST0001").await;
    let lien = proposition(&revue, charge);
    let frais = proposition(&revue, ctx.tx("txn_TEST0001:FEE").await);
    sqlx::query(
        "UPDATE bank_transactions SET matched_entry_id = ?, status = 'reconciled' WHERE id = ?",
    )
    .bind(ventes["1"])
    .bind(ctx.tx("txn_TEST0002").await)
    .execute(&pool)
    .await
    .unwrap();
    let (s, b) = ctx.accepter(vec![lien, frais]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    assert_eq!(b["accepted"][0]["type"], "fee");
    assert_eq!(b["failed"][0]["bankTransactionId"], charge);
    assert_eq!(b["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE");
    assert_eq!(b["failed"][0]["details"]["reason"], "entry_linked");
    assert_eq!(ctx.etat(charge).await, ("pending".into(), None));
}

/// Le compte de versement changé, archivé ou clos entre la revue et
/// l'acceptation : la proposition de la revue est périmée (changé, archivé) ou
/// refusée `BANK_ACCOUNT_CLOSED` (clos) ; rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_de_versement_change_archive_ou_clos_depuis_la_revue(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let revue = ctx.revue().await;
    let po = ctx.tx("po_TEST0002").await;
    let v = proposition(&revue, po);
    let avant = ctx.ecritures().await;
    let raison = |b: &Value| {
        (
            b["failed"][0]["errorCode"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            b["failed"][0]["details"]["reason"]
                .as_str()
                .unwrap_or("")
                .to_string(),
        )
    };

    // Changé : un autre compte Wise EUR.
    let autre = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, is_primary, journal_account_id, \
         provider, provider_account) VALUES (?, 'Wise 2', FALSE, ?, 'wise', 'Wise fictif 2')",
    )
    .bind(ctx.seeded.company_id)
    .bind(ctx.wise_eur_ledger)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let regler = |dest: i64| {
        sqlx::query("UPDATE bank_accounts SET payout_bank_account_id = ? WHERE id = ?")
            .bind(dest)
            .bind(ctx.ba_eur)
            .execute(&pool)
    };
    regler(autre).await.unwrap();
    let (s, b) = ctx.accepter(vec![v.clone()]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        raison(&b),
        (
            "PROVIDER_PROPOSAL_STALE".into(),
            "provider_settings_changed".into()
        ),
        "{b}"
    );
    regler(ctx.ba_wise).await.unwrap();

    // Archivé.
    sqlx::query("UPDATE bank_accounts SET archived = TRUE WHERE id = ?")
        .bind(ctx.ba_wise)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = ctx.accepter(vec![v.clone()]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        raison(&b),
        (
            "PROVIDER_PROPOSAL_STALE".into(),
            "payout_account_archived".into()
        ),
        "{b}"
    );
    // La revue ne le propose plus : compte de versement inutilisable.
    let r = ctx.revue().await;
    assert!(
        codes(&r["toReview"]).contains(&paire("payout_account_missing", Some("po_TEST0002"))),
        "{r}"
    );
    sqlx::query("UPDATE bank_accounts SET archived = FALSE, closed_on = '2020-12-31' WHERE id = ?")
        .bind(ctx.ba_wise)
        .execute(&pool)
        .await
        .unwrap();

    // Clos.
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"][0]["errorCode"], "BANK_ACCOUNT_CLOSED", "{b}");
    assert_eq!(b["failed"][0]["details"]["bankAccountId"], ctx.ba_wise);
    assert_eq!(ctx.ecritures().await, avant, "rien d'écrit");
    assert_eq!(ctx.etat(po).await, ("pending".into(), None));
}

/// Cours absent : les frais et le versement EUR de février en `failed[]`
/// (`RATE_UNAVAILABLE`), le reste (CHF) accepté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cours_absent_dans_failed_le_reste_accepte(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    sqlx::query("DELETE FROM exchange_rates WHERE currency = 'EUR' AND rate_date = '2020-02-01'")
        .execute(&pool)
        .await
        .unwrap();
    let revue = ctx.revue().await;
    let po2 = ctx.tx("po_TEST0002").await;
    let frais_chf = ctx.tx("txn_TEST0001:FEE").await;
    let (s, b) = ctx
        .accepter(vec![
            proposition(&revue, po2),
            proposition(&revue, frais_chf),
        ])
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["accepted"][0]["bankTransactionIds"],
        json!([frais_chf]),
        "{b}"
    );
    assert_eq!(
        b["failed"],
        json!([{
            "bankTransactionId": po2,
            "errorCode": "RATE_UNAVAILABLE",
            "details": { "currency": "EUR", "month": "2020-02-01" },
        }])
    );
    assert_eq!(ctx.etat(po2).await.0, "pending");
}

/// Refus globaux (400, 404) et types non admis pour Stripe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_globaux_et_types_non_admis(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let fy = ctx.seeded.fiscal_year_id;
    let (s, b) = ctx
        .req(
            reqwest::Method::GET,
            &format!("/api/v1/stripe/review?account=Inconnu&fiscalYearId={fy}"),
            None,
            &ctx.jwt,
        )
        .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (404, Some("PROVIDER_ACCOUNT_NOT_FOUND"))
    );
    let (s, b) = ctx
        .req(
            reqwest::Method::GET,
            "/api/v1/stripe/review?account=Stripe%20boutique&fiscalYearId=999999",
            None,
            &ctx.jwt,
        )
        .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (404, Some("FISCAL_YEAR_NOT_FOUND"))
    );
    let frais = ctx.tx("txn_TEST0001:FEE").await;
    let corps = |p: Value| json!({ "account": STRIPE, "proposals": p });
    for p in [
        json!([]),
        json!([{ "type": "rule", "bankTransactionId": frais, "ruleId": 1, "counterpartyAccountId": ctx.frais_chf }]),
        json!([{ "type": "withdrawal", "bankTransactionId": frais, "counterpartyAccountId": ctx.banque }]),
        json!([{ "type": "payout", "bankTransactionId": 0 }]),
        json!([
            { "type": "fee", "bankTransactionId": frais, "feeAccountId": ctx.frais_chf },
            { "type": "payout", "bankTransactionId": frais },
        ]),
        json!([{ "type": "inconnu", "bankTransactionId": frais }]),
    ] {
        let (s, b) = ctx.post("/api/v1/stripe/accept", corps(p.clone())).await;
        assert_eq!(s, 400, "{p} : {b}");
        assert_eq!(b["error"]["code"], "VALIDATION_ERROR");
    }
    let (s, b) = ctx
        .post(
            "/api/v1/stripe/accept",
            json!({ "account": "Inconnu", "proposals": [{ "type": "payout", "bankTransactionId": frais }] }),
        )
        .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (404, Some("PROVIDER_ACCOUNT_NOT_FOUND"))
    );
    // Un frais proposé en versement : genre rejugé, périmé.
    let (s, b) = ctx
        .accepter(vec![
            json!({ "type": "payout", "bankTransactionId": frais }),
        ])
        .await;
    assert_eq!(s, 200);
    assert_eq!(b["failed"][0]["details"]["reason"], "kind_changed", "{b}");
}

/// Clé d'API `read` : admise à la revue, refusée à l'acceptation (403) ; une
/// clé `read-write` accepte, et la trace porte la clé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cles_d_api(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let cle = |scope: &'static str| {
        let ctx = &ctx;
        async move {
            let (s, b) = ctx
                .post(
                    "/api/v1/settings/api-keys",
                    json!({ "name": format!("clé {scope}"), "scope": scope }),
                )
                .await;
            assert_eq!(s, 201, "{b}");
            b["key"].as_str().unwrap().to_string()
        }
    };
    let lecture = cle("read").await;
    let (s, _) = ctx.revue_avec(&lecture).await;
    assert_eq!(s, 200);
    let po = ctx.tx("po_TEST0001").await;
    let corps =
        json!({ "account": STRIPE, "proposals": [{ "type": "payout", "bankTransactionId": po }] });
    let (s, _) = ctx
        .req(
            reqwest::Method::POST,
            "/api/v1/stripe/accept",
            Some(corps.clone()),
            &lecture,
        )
        .await;
    assert_eq!(s, 403);
    assert_eq!(ctx.etat(po).await.0, "pending");
    let ecriture = cle("read-write").await;
    let (s, b) = ctx
        .req(
            reqwest::Method::POST,
            "/api/v1/stripe/accept",
            Some(corps),
            &ecriture,
        )
        .await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    assert_eq!(
        ctx.count(
            "SELECT COUNT(*) FROM audit_log WHERE action = 'provider.proposal_accepted' \
             AND actor_type = 'api_key' AND actor_api_key_id IS NOT NULL"
        )
        .await,
        1
    );
}

// ============================================================
// AC-6 — annulation d'un versement avant sa réception
// ============================================================

/// Le geste existant (`…/cancel`) contre-passe l'écriture d'un versement dont
/// la réception n'est pas rattachée ; le versement redevient proposable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annulation_d_un_versement_avant_reception(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let revue = ctx.revue().await;
    let po = ctx.tx("po_TEST0001").await;
    let (s, b) = ctx.accepter(vec![proposition(&revue, po)]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = ctx.etat(po).await.1.unwrap();
    let (s, b) = ctx
        .post(
            &format!("/api/v1/reconciliation/transactions/{po}/cancel"),
            json!({}),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(po).await, ("pending".into(), None));
    assert_eq!(
        ctx.count(&format!(
            "SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = {ecriture}"
        ))
        .await,
        1,
        "l'écriture du versement est contre-passée"
    );
    let seconde = ctx.revue().await;
    assert!(
        genres(&seconde).contains(&("payout".to_string(), "po_TEST0001".to_string())),
        "{seconde}"
    );
}

// ============================================================
// Correctif des prestataires (#1539) — un versement n'est écrit qu'une fois
// ============================================================

/// Les trois premiers pas du scénario du défaut (#1539) : le versement
/// `po_TEST0001` (solde CHF, versé sur la banque CHF) accepté, la réception de
/// la banque rattachée à son écriture, puis l'annulation du **côté Stripe** —
/// qui ne retire que le lien (`unlink_only`) : l'écriture reste, rapprochée de
/// la réception. Rend (versement, ancienne proposition, écriture, réception).
async fn detacher_un_versement(ctx: &Ctx) -> (i64, Value, i64, i64) {
    let po = ctx.tx("po_TEST0001").await;
    let ancienne = proposition(&ctx.revue().await, po);
    assert_eq!(ancienne["type"], "payout", "{ancienne}");
    // 1. Accepter le versement.
    let (s, b) = ctx.accepter(vec![ancienne.clone()]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    // 2. Rattacher la réception de la banque à son écriture.
    let reception = ctx
        .reception(ctx.ba_banque, "125.15", "CHF", "2020-02-04")
        .await;
    let (s, b) = ctx.rattacher(reception, ecriture).await;
    assert_eq!(s, 200, "{b}");
    // 3. Annuler côté Stripe : le lien seul.
    let (s, b) = ctx
        .post(
            &format!("/api/v1/reconciliation/transactions/{po}/cancel"),
            json!({}),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(po).await, ("pending".into(), None));
    assert_eq!(
        ctx.etat(reception).await,
        ("reconciled".into(), Some(ecriture))
    );
    assert_eq!(
        ctx.count(&format!(
            "SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = {ecriture}"
        ))
        .await,
        0,
        "l'écriture du versement reste"
    );
    (po, ancienne, ecriture, reception)
}

/// Le motif « à examiner » de la transaction `id` dans la revue.
fn motif_de(revue: &Value, id: i64) -> Value {
    revue["toReview"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["transaction"]["id"] == id)
        .cloned()
        .unwrap_or_else(|| panic!("transaction {id} absente de « à examiner » : {revue}"))
}

/// Le scénario du défaut, pas à pas ([`detacher_un_versement`], puis la
/// revue) : le versement redevenu pending n'est plus proposé, il est « à
/// examiner » sous `already_posted` (l'écriture nommée), la règle commune des
/// prestataires ; l'acceptation forcée de l'ancienne proposition est refusée
/// `PROVIDER_TRANSACTION_ALREADY_POSTED`, en `200`, sans seconde écriture ni
/// trace ; le rattachement à l'écriture existante, que le motif conseille,
/// passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_deja_ecrit_puis_detache_ni_propose_ni_ecrit_deux_fois(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (po, ancienne, ecriture, _) = detacher_un_versement(&ctx).await;
    // 4. Revoir : plus proposé, à examiner, l'écriture nommée.
    let revue = ctx.revue().await;
    assert!(
        !genres(&revue).contains(&("payout".to_string(), "po_TEST0001".to_string())),
        "{revue}"
    );
    let motif = motif_de(&revue, po);
    assert_eq!(motif["code"], "already_posted", "{motif}");
    assert_eq!(motif["details"], json!({ "journalEntryId": ecriture }));
    // L'acceptation forcée de l'ancienne proposition : refusée, rien d'écrit.
    let avant = ctx.ecritures().await;
    let audit_avant = ctx.count("SELECT COUNT(*) FROM audit_log").await;
    let (s, b) = ctx.accepter(vec![ancienne]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(
        b["failed"],
        json!([{
            "bankTransactionId": po,
            "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
            "details": { "journalEntryId": ecriture },
        }]),
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant, "aucune seconde écriture");
    assert_eq!(
        ctx.count("SELECT COUNT(*) FROM audit_log").await,
        audit_avant,
        "aucune trace d'acceptation"
    );
    assert_eq!(ctx.etat(po).await, ("pending".into(), None));
    // Le geste conseillé : rattacher le versement à son écriture.
    let (s, b) = ctx.rattacher(po, ecriture).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(po).await, ("reconciled".into(), Some(ecriture)));
}

/// Revue P1 (L2) : la règle passe **avant** les contrôles du compte de
/// versement, à la revue comme à l'acceptation. Le versement détaché, puis son
/// compte de versement retiré des réglages : la revue dit `already_posted`, non
/// `payout_account_missing` ; l'acceptation forcée de l'ancienne proposition
/// (qui nomme l'ancien compte) est refusée `PROVIDER_TRANSACTION_ALREADY_POSTED`,
/// non périmée sous `provider_settings_changed`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_deja_ecrit_refuse_avant_les_controles_de_destination(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (po, ancienne, ecriture, _) = detacher_un_versement(&ctx).await;
    sqlx::query("UPDATE bank_accounts SET payout_bank_account_id = NULL WHERE id = ?")
        .bind(ctx.ba_chf)
        .execute(&ctx.pool)
        .await
        .unwrap();
    let motif = motif_de(&ctx.revue().await, po);
    assert_eq!(motif["code"], "already_posted", "{motif}");
    let avant = ctx.ecritures().await;
    let audit_avant = ctx.count("SELECT COUNT(*) FROM audit_log").await;
    let (s, b) = ctx.accepter(vec![ancienne]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"],
        json!([{
            "bankTransactionId": po,
            "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
            "details": { "journalEntryId": ecriture },
        }]),
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant);
    assert_eq!(
        ctx.count("SELECT COUNT(*) FROM audit_log").await,
        audit_avant,
        "aucune trace d'acceptation"
    );
}

/// Importe un second versement `po_TEST0009`, de même net que `po_TEST0001`
/// (125.15 CHF), et rend sa transaction.
async fn importer_un_second_versement_de_meme_montant(ctx: &Ctx) -> i64 {
    let entete = std::str::from_utf8(FIXTURE)
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .to_string();
    let second = format!(
        "{entete}\npo_TEST0009,2020-03-02 00:00:00,txn_TEST0099,2020-02-28 10:00:00,2020-03-02 00:00:00,chf,125.15,0.00,125.15,charge,Vente fictive Z,ch_TEST0098,ch_TEST0098\n"
    );
    let (s, b) = ctx.importer(second.as_bytes()).await;
    assert_eq!(s, 201, "{b}");
    ctx.tx("po_TEST0009").await
}

/// Revue P1 (M1) de la #1534, réglée par la règle commune qui **nomme** la
/// transaction et par la clé `po_…` de Stripe (correctif L3) : tant que
/// `po_TEST0001` est détaché, un second versement **de même montant**
/// (`po_TEST0009`) n'est pas « déjà comptabilisé » — l'écriture nomme
/// `po_TEST0001`, non lui. Seul le détaché passe « à examiner » ; l'autre est
/// proposé et s'accepte, par une écriture à lui, et le détaché reste « à
/// examiner » sur la sienne, puis se rattache.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_versements_de_meme_montant_seul_le_detache_est_a_examiner(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (po, _, ecriture, _) = detacher_un_versement(&ctx).await;
    let po2 = importer_un_second_versement_de_meme_montant(&ctx).await;
    let revue = ctx.revue().await;
    let motif = motif_de(&revue, po);
    assert_eq!(motif["code"], "already_posted", "{motif}");
    assert_eq!(motif["details"], json!({ "journalEntryId": ecriture }));
    assert!(
        !revue["toReview"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["transaction"]["id"] == po2),
        "le second versement n'est pas à examiner : {revue}"
    );
    let v = proposition(&revue, po2);
    assert_eq!(v["type"], "payout", "{v}");
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture2 = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    assert_ne!(ecriture2, ecriture, "une écriture à lui");
    assert_eq!(ctx.etat(po2).await, ("reconciled".into(), Some(ecriture2)));
    // Le détaché reste à examiner, sur son écriture ; il s'y rattache.
    let motif = motif_de(&ctx.revue().await, po);
    assert_eq!(motif["code"], "already_posted", "{motif}");
    assert_eq!(motif["details"], json!({ "journalEntryId": ecriture }));
    let (s, b) = ctx.rattacher(po, ecriture).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(po).await, ("reconciled".into(), Some(ecriture)));
}

/// Correctif L3 (revue de la #1534) : le libellé de l'écriture du versement
/// porte **aussi** une charge et un paiement (`ch_…`, `py_…`, ajoutés à la
/// main). Avant, ces jetons le privaient du nom (`po_…` n'était pas lu) et du
/// repli prudent (le libellé portait un identifiant) : le versement détaché
/// redevenait proposé, et son acceptation écrivait une seconde fois. Il reste
/// « à examiner » sous `already_posted`, son acceptation forcée est refusée
/// sans rien écrire ; le second versement de même montant reste proposé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_detache_libelle_portant_aussi_une_charge(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (po, ancienne, ecriture, _) = detacher_un_versement(&ctx).await;
    sqlx::query(
        "UPDATE journal_entries SET description = CONCAT(description, ' ch_TEST7777 py_TEST7778') WHERE id = ?",
    )
    .bind(ecriture)
    .execute(&ctx.pool)
    .await
    .unwrap();
    let po2 = importer_un_second_versement_de_meme_montant(&ctx).await;
    let revue = ctx.revue().await;
    let motif = motif_de(&revue, po);
    assert_eq!(motif["code"], "already_posted", "{motif}");
    assert_eq!(motif["details"], json!({ "journalEntryId": ecriture }));
    assert_eq!(proposition(&revue, po2)["type"], "payout");
    let avant = ctx.ecritures().await;
    let (s, b) = ctx.accepter(vec![ancienne]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"],
        json!([{
            "bankTransactionId": po,
            "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
            "details": { "journalEntryId": ecriture },
        }]),
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant, "aucune seconde écriture");
}

/// #1539 — l'angle mort de la #1534 : l'écriture du versement, passée ou
/// reprise à la main, ne porte **qu'une** charge ou un paiement (`jeton`), sans
/// le `po_…`. Elle ne nomme aucun versement, et la charge, d'un autre genre de
/// clé, ne fait pas d'elle l'écriture d'un autre versement : le repli prudent
/// la retient. Le versement détaché est « à examiner » sous `already_posted`,
/// son acceptation forcée est refusée sans rien écrire. Le second versement de
/// même montant est retenu lui aussi, par prudence (l'écriture ne dit pas
/// lequel elle porte) ; une fois le détaché rattaché à son écriture, son côté
/// Stripe n'est plus libre, et le second redevient proposé et s'accepte, par
/// une écriture à lui.
async fn versement_detache_libelle_sans_po(pool: MySqlPool, jeton: &str) {
    let ctx = monter(&pool).await;
    let (po, ancienne, ecriture, _) = detacher_un_versement(&ctx).await;
    sqlx::query("UPDATE journal_entries SET description = ? WHERE id = ?")
        .bind(format!("Versement Stripe {jeton} 125.15 CHF"))
        .bind(ecriture)
        .execute(&ctx.pool)
        .await
        .unwrap();
    let po2 = importer_un_second_versement_de_meme_montant(&ctx).await;
    let revue = ctx.revue().await;
    for id in [po, po2] {
        let motif = motif_de(&revue, id);
        assert_eq!(motif["code"], "already_posted", "{jeton} : {motif}");
        assert_eq!(motif["details"], json!({ "journalEntryId": ecriture }));
    }
    let avant = ctx.ecritures().await;
    let audit_avant = ctx.count("SELECT COUNT(*) FROM audit_log").await;
    let (s, b) = ctx.accepter(vec![ancienne]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(
        b["failed"],
        json!([{
            "bankTransactionId": po,
            "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
            "details": { "journalEntryId": ecriture },
        }]),
        "{jeton} : {b}"
    );
    assert_eq!(ctx.ecritures().await, avant, "aucune seconde écriture");
    assert_eq!(
        ctx.count("SELECT COUNT(*) FROM audit_log").await,
        audit_avant,
        "aucune trace d'acceptation"
    );
    assert_eq!(ctx.etat(po).await, ("pending".into(), None));
    // Le détaché rattaché à son écriture : le second redevient proposé.
    let (s, b) = ctx.rattacher(po, ecriture).await;
    assert_eq!(s, 200, "{b}");
    let revue = ctx.revue().await;
    let v = proposition(&revue, po2);
    assert_eq!(v["type"], "payout", "{v}");
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture2 = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    assert_ne!(ecriture2, ecriture, "une écriture à lui");
    assert_eq!(ctx.etat(po2).await, ("reconciled".into(), Some(ecriture2)));
    assert_eq!(ctx.etat(po).await, ("reconciled".into(), Some(ecriture)));
}

/// [`versement_detache_libelle_sans_po`] avec une charge `ch_…`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_detache_libelle_ne_portant_qu_une_charge(pool: MySqlPool) {
    versement_detache_libelle_sans_po(pool, "ch_TEST7777").await;
}

/// [`versement_detache_libelle_sans_po`] avec un paiement `py_…`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_detache_libelle_ne_portant_qu_un_paiement(pool: MySqlPool) {
    versement_detache_libelle_sans_po(pool, "py_TEST7778").await;
}

/// La sonde positive : un versement jamais écrit reste proposé et s'accepte,
/// à côté de deux écritures de son montant qui ne sont **pas** « l'autre côté »
/// de son écriture — une saisie manuelle au compte du solde Stripe, non
/// rattachée, et une écriture de la banque, rattachée à une réception, qui ne
/// touche pas le compte du solde Stripe — et après l'acceptation de ses frais.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_jamais_ecrit_reste_propose_a_cote_d_ecritures_de_meme_montant(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let frais: Vec<Value> = ctx.revue().await["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["type"] == "fee")
        .cloned()
        .collect();
    assert!(!frais.is_empty());
    let (s, b) = ctx.accepter(frais).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    // Saisie manuelle du versement, non rattachée.
    ctx.ecriture(
        "2020-02-03",
        "Versement Stripe saisi à la main",
        (ctx.banque, None),
        (ctx.chf, None),
        "125.15",
    )
    .await;
    // Écriture de même montant, rapprochée de la banque, sans ligne au solde Stripe.
    let autre = ctx
        .ecriture(
            "2020-02-04",
            "Encaissement sans rapport",
            (ctx.banque, None),
            (ctx.produit, None),
            "125.15",
        )
        .await;
    let reception = ctx
        .reception(ctx.ba_banque, "125.15", "CHF", "2020-02-04")
        .await;
    let (s, b) = ctx.rattacher(reception, autre).await;
    assert_eq!(s, 200, "{b}");
    let po = ctx.tx("po_TEST0001").await;
    let revue = ctx.revue().await;
    assert!(
        !revue["toReview"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["code"] == "already_posted"),
        "{revue}"
    );
    let v = proposition(&revue, po);
    assert_eq!(v["type"], "payout", "{v}");
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    assert_eq!(b["accepted"][0]["type"], "payout");
}

// ============================================================
// AC-6 — interblocage dans une proposition : rejeu, jamais dans failed[]
// ============================================================

/// Une transaction de test **alourdie** (la victime choisie par InnoDB est la
/// plus légère).
async fn transaction_lourde(pool: &MySqlPool) -> Transaction<'static, MySql> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS lest_rejeu (id INT AUTO_INCREMENT PRIMARY KEY, x INT) \
         ENGINE=InnoDB",
    )
    .execute(pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    for _ in 0..10 {
        sqlx::query("INSERT INTO lest_rejeu (x) SELECT seq FROM seq_1_to_50")
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx
}

/// Le patron du rejeu (`rejeu_interblocage_e2e.rs`) : la transaction de test
/// tient la ligne du versement ; l'acceptation, qui a écrit l'écriture (et
/// tient l'exercice), attend la ligne pour la rapprocher ; le test demande
/// l'exercice → InnoDB annule l'acceptation, qui doit être **rejouée** (témoin
/// `stripe::accept`) et réussir, sans ligne dans `failed[]`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue_versement(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0002").await;
    let avant = ctx.ecritures().await;
    let capture = CaptureRejeu::installer();
    let mut lourde = transaction_lourde(&ctx.pool).await;
    sqlx::query("SELECT id FROM bank_transactions WHERE id = ? FOR UPDATE")
        .bind(po)
        .fetch_all(&mut *lourde)
        .await
        .unwrap();
    let app = ctx.app.clone();
    let jwt = ctx.jwt.clone();
    let route = tokio::spawn(async move {
        let resp = app
            .client
            .post(format!("{}/api/v1/stripe/accept", app.base_url))
            .bearer_auth(jwt)
            .json(&json!({ "account": STRIPE, "proposals": [{ "type": "payout", "bankTransactionId": po }] }))
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json::<Value>().await.unwrap_or(Value::Null))
    });
    assert!(
        attendre_une_requete_en_cours(&ctx.pool, &["UPDATE bank_transactions"], || route
            .is_finished())
        .await,
        "l'acceptation devait attendre la ligne du versement"
    );
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(ctx.seeded.fiscal_year_id)
        .fetch_all(&mut *lourde)
        .await
        .expect("la transaction de test doit survivre à l'interblocage");
    lourde.rollback().await.unwrap();
    let (status, corps) = route.await.unwrap();
    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["failed"], json!([]), "{corps}");
    assert_eq!(corps["accepted"].as_array().unwrap().len(), 1, "{corps}");
    capture.exiger_un_rejeu("stripe::accept");
    assert_eq!(ctx.ecritures().await, avant + 1, "une seule écriture");
    assert_eq!(ctx.etat(po).await.0, "reconciled");
}

// ============================================================
// Volume — 600 transactions et 600 écritures de vente
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cout_de_la_revue_600_transactions_600_ecritures(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let c = ctx.seeded.company_id;
    let import: i64 =
        sqlx::query_scalar("SELECT MIN(id) FROM bank_imports WHERE bank_account_id = ?")
            .bind(ctx.ba_eur)
            .fetch_one(&pool)
            .await
            .unwrap();
    let mut tx = pool.begin().await.unwrap();
    for i in 0..600 {
        let charge = format!("ch_PERF{i:08}");
        sqlx::query(
            "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, \
             amount, currency, details, transaction_id, reference, end_to_end_id, provider_type) \
             VALUES (?, ?, ?, '2020-06-01', 10.00, 'EUR', '', ?, ?, 'po_PERF', 'charge')",
        )
        .bind(c)
        .bind(import)
        .bind(ctx.ba_eur)
        .bind(format!("txn_PERF{i:08}"))
        .bind(&charge)
        .execute(&mut *tx)
        .await
        .unwrap();
        let e = sqlx::query(
            "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
             journal, description) VALUES (?, ?, ?, '2020-06-01', 'Ventes', ?)",
        )
        .bind(c)
        .bind(ctx.seeded.fiscal_year_id)
        .bind(100_000 + i as i64)
        .bind(format!("Vente boutique · {charge}"))
        .execute(&mut *tx)
        .await
        .unwrap()
        .last_insert_id() as i64;
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
             amount_currency, exchange_rate, rate_source) VALUES \
             (?, ?, 1, 9.50, 0, 10.00, 0.95, 'manual'), (?, ?, 2, 0, 9.50, NULL, NULL, NULL)",
        )
        .bind(e)
        .bind(ctx.eur)
        .bind(e)
        .bind(ctx.produit)
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
    let debut = std::time::Instant::now();
    let revue = ctx.revue().await;
    let duree = debut.elapsed();
    eprintln!("revue Stripe de 600 transactions et 600 écritures : {duree:?}");
    let liens = revue["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["type"] == "link_entry")
        .count();
    assert_eq!(liens, 600, "les 600 ventes rattachables");
    assert!(duree < std::time::Duration::from_secs(10), "{duree:?}");
}

// ============================================================
// Revue d'intégration de l'Epic 39, M2 — la destination rejugée
// ============================================================

/// Le compte de versement **change** après le réglage du compte Stripe — il
/// devient un compte PayPal ou Stripe (un `PUT` le permet tant qu'il n'a pas
/// de transaction), il est archivé, clos, ou lié à un compte du plan d'une
/// autre devise que le solde : la revue ne propose plus le versement et le
/// met à examiner sous `payout_account_missing`, au motif nommé ; la
/// proposition de la revue d'avant est refusée à l'acceptation, sans
/// écriture. Les changements se posent en SQL : ce sont ceux que les routes
/// admettent sur le compte de destination (40-7b ne le garde pas).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn destination_devenue_inutilisable_rejugee_a_la_revue_et_a_l_acceptation(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0002").await; // solde EUR, versé sur le compte Wise EUR
    let v = proposition(&ctx.revue().await, po);
    assert_eq!(v["payoutBankAccountId"], ctx.ba_wise, "{v}");
    let avant = ctx.ecritures().await;
    let chf_ledger = compte(&pool, ctx.seeded.company_id, "1027", "Asset", None).await;
    let poser = |sql: &'static str| {
        let pool = pool.clone();
        let id = ctx.ba_wise;
        async move {
            sqlx::query(sql).bind(id).execute(&pool).await.unwrap();
        }
    };
    let remettre = "UPDATE bank_accounts SET account_kind = 'bank', provider = 'wise', \
                    provider_account = 'Wise fictif', archived = FALSE, closed_on = NULL \
                    WHERE id = ?";
    let cas: [(&str, &str, (&str, &str)); 6] = [
        (
            "UPDATE bank_accounts SET provider = NULL, provider_account = NULL, \
             account_kind = 'credit_card' WHERE id = ?",
            "credit_card",
            ("STRIPE_PAYOUT_ACCOUNT_INVALID", "credit_card"),
        ),
        (
            "UPDATE bank_accounts SET provider = 'paypal' WHERE id = ?",
            "paypal",
            ("STRIPE_PAYOUT_ACCOUNT_INVALID", "paypal"),
        ),
        (
            "UPDATE bank_accounts SET provider = 'stripe' WHERE id = ?",
            "stripe",
            ("STRIPE_PAYOUT_ACCOUNT_INVALID", "stripe"),
        ),
        (
            "UPDATE bank_accounts SET archived = TRUE WHERE id = ?",
            "archived",
            ("PROVIDER_PROPOSAL_STALE", "payout_account_archived"),
        ),
        (
            "UPDATE bank_accounts SET closed_on = '2020-12-31' WHERE id = ?",
            "closed",
            ("BANK_ACCOUNT_CLOSED", ""),
        ),
        (
            // Le compte du plan passe en CHF (posé ci-dessous, par identifiant).
            "UPDATE bank_accounts SET provider = 'wise' WHERE id = ?",
            "currency",
            ("STRIPE_PAYOUT_ACCOUNT_INVALID", "currency"),
        ),
    ];
    for (sql, motif, (code, raison)) in cas {
        poser(sql).await;
        if motif == "currency" {
            sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
                .bind(chf_ledger)
                .bind(ctx.ba_wise)
                .execute(&pool)
                .await
                .unwrap();
        }
        // Revue : plus de proposition de versement ; à examiner, au motif nommé.
        let revue = ctx.revue().await;
        assert!(
            !revue["proposals"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["bankTransactionId"] == po),
            "{motif} : {revue}"
        );
        let examen = revue["toReview"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["transaction"]["id"] == po)
            .unwrap_or_else(|| panic!("{motif} : {revue}"));
        assert_eq!(examen["code"], "payout_account_missing", "{motif}");
        assert_eq!(
            examen["details"],
            json!({ "payoutId": "po_TEST0002", "reason": motif }),
            "{motif}"
        );
        // Acceptation de la proposition d'avant : refusée, sans écriture.
        let (s, b) = ctx.accepter(vec![v.clone()]).await;
        assert_eq!(s, 200, "{motif} : {b}");
        assert_eq!(b["accepted"], json!([]), "{motif} : {b}");
        assert_eq!(b["failed"][0]["bankTransactionId"], po, "{motif} : {b}");
        assert_eq!(b["failed"][0]["errorCode"], code, "{motif} : {b}");
        if raison.is_empty() {
            assert_eq!(b["failed"][0]["details"]["bankAccountId"], ctx.ba_wise);
        } else {
            assert_eq!(b["failed"][0]["details"]["reason"], raison, "{motif} : {b}");
        }
        if code == "STRIPE_PAYOUT_ACCOUNT_INVALID" {
            assert_eq!(b["failed"][0]["details"]["bankAccountId"], ctx.ba_wise);
        }
        assert_eq!(ctx.ecritures().await, avant, "{motif} : rien d'écrit");
        assert_eq!(ctx.etat(po).await, ("pending".into(), None), "{motif}");
        poser(remettre).await;
    }
    // Remis en état (Wise, compte du plan EUR) : de nouveau proposé et accepté.
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(ctx.wise_eur_ledger)
        .bind(ctx.ba_wise)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    assert_eq!(b["accepted"][0]["type"], "payout");
}

/// La chaîne d'un versement Stripe vers un **compte bancaire ordinaire**
/// (revue d'intégration de l'Epic 39, L3) : proposé par la revue, accepté,
/// l'écart `payout_without_receipt` paraît ; la réception de la banque,
/// rattachée à l'écriture du versement, le fait disparaître. (Le côté Wise,
/// par la route générique `link-entry`, est joué par
/// `revue_puis_acceptation_du_tout` ; le rattachement par la revue Wise,
/// `POST /wise/accept`, est de l'Epic 39 et se teste avec sa route.)
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_vers_une_banque_puis_reception_l_ecart_disparait(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0001").await; // solde CHF, versé sur la banque CHF
    let v = proposition(&ctx.revue().await, po);
    assert_eq!(v["payoutBankAccountId"], ctx.ba_banque, "{v}");
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let sans_reception = |revue: &Value| {
        revue["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["code"] == "payout_without_receipt" && g["transaction"]["id"] == po)
    };
    let revue = ctx.revue().await;
    assert!(sans_reception(&revue), "{revue}");
    let reception = ctx
        .reception(ctx.ba_banque, "125.15", "CHF", "2020-02-04")
        .await;
    let (s, b) = ctx.rattacher(reception, ecriture).await;
    assert_eq!(s, 200, "{b}");
    let revue = ctx.revue().await;
    assert!(!sans_reception(&revue), "{revue}");
}

// ============================================================
// Story 74-2 (#1596) — la réception d'un versement n'est pas écrite deux fois
// par la réconciliation générique
// ============================================================

/// L'écriture manuelle de la réconciliation générique sur `reception` (compte
/// de la banque), contrepartie le compte de produit.
async fn ecriture_manuelle_generique(ctx: &Ctx, reception: i64) -> (u16, Value) {
    ctx.post(
        "/api/v1/reconciliation/manual",
        json!({
            "bankAccountId": ctx.ba_banque,
            "bankTransactionId": reception,
            "counterpartyAccountId": ctx.produit,
            "description": "Encaissement",
        }),
    )
    .await
}

/// Le refus de la Story 74-2, `details` compris.
fn assert_deja_passe(s: u16, b: &Value, reception: i64, ecriture: i64) {
    assert_eq!(s, 409, "{b}");
    assert_eq!(
        b["error"]["code"], "RECONCILIATION_ALREADY_POSTED_BY_PROVIDER",
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "bankTransactionId": reception, "journalEntryId": ecriture }),
        "{b}"
    );
}

/// AC8 — le scénario de #1596, de bout en bout : versement accepté par la
/// revue, réception rattachée à son écriture, puis **annulée côté banque** (le
/// lien seul est retiré, l'écriture reste rapprochée du versement) ;
/// l'écriture manuelle de la réconciliation générique sur la réception est
/// refusée `409`, rien d'écrit ; le rattachement passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s74_2_reception_annulee_cote_banque_pas_ecrite_deux_fois(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0001").await;
    let (s, b) = ctx
        .accepter(vec![proposition(&ctx.revue().await, po)])
        .await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let reception = ctx
        .reception(ctx.ba_banque, "125.15", "CHF", "2020-02-04")
        .await;
    let (s, b) = ctx.rattacher(reception, ecriture).await;
    assert_eq!(s, 200, "{b}");
    // Annuler côté banque : le lien seul.
    let (s, b) = ctx
        .post(
            &format!("/api/v1/reconciliation/transactions/{reception}/cancel"),
            json!({}),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(reception).await, ("pending".into(), None));
    assert_eq!(ctx.etat(po).await, ("reconciled".into(), Some(ecriture)));
    let avant = ctx.ecritures().await;
    let (s, b) = ecriture_manuelle_generique(&ctx, reception).await;
    assert_deja_passe(s, &b, reception, ecriture);
    assert_eq!(ctx.ecritures().await, avant, "aucune seconde écriture");
    let (s, b) = ctx.rattacher(reception, ecriture).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        ctx.etat(reception).await,
        ("reconciled".into(), Some(ecriture))
    );
}

/// AC8 — la réception importée **après** l'acceptation du versement, jamais
/// rattachée : même refus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s74_2_reception_jamais_rattachee_pas_ecrite_deux_fois(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0001").await;
    let (s, b) = ctx
        .accepter(vec![proposition(&ctx.revue().await, po)])
        .await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let reception = ctx
        .reception(ctx.ba_banque, "125.15", "CHF", "2020-02-04")
        .await;
    let avant = ctx.ecritures().await;
    let (s, b) = ecriture_manuelle_generique(&ctx, reception).await;
    assert_deja_passe(s, &b, reception, ecriture);
    assert_eq!(ctx.ecritures().await, avant, "aucune seconde écriture");
}

/// Story 82-5a (L3 de la revue de code P1) — le code TVA de la ligne de frais
/// Stripe, par la revue et l'acceptation Stripe : le compte de frais CHF porte
/// un défaut hors champ, la revue le montre `coded` et l'acceptation de la
/// proposition **renvoyée telle quelle** code la ligne en base seule, trace
/// `vat` à l'audit ; un code d'achat explicite sur un autre frais CHF écrit la
/// base et l'impôt préalable (7,7 % en 2020) au compte désigné. Codes
/// retrouvés par genre et catégorie, jamais par leur nom.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s825a_frais_stripe_codes_par_la_revue_et_l_acceptation(pool: MySqlPool) {
    use common::tva_contrepartie::{
        assujettir, code_du_jeu, defaut_du_compte, derniere_trace, installer, lignes_codees,
    };
    use kesh_core::accounting::vat_codes::VatMethod;

    let ctx = monter(&pool).await;
    let c = ctx.seeded.company_id;
    let tva = installer(&pool, c).await;
    assujettir(&pool, c, 2020, &[(2020, VatMethod::Effective)]).await;
    let hors = code_du_jeu(&pool, c, "outside", None, true, true).await;
    let achat = code_du_jeu(&pool, c, "purchase", Some("normal"), true, false).await;
    defaut_du_compte(&pool, ctx.frais_chf, Some(hors)).await;

    let pur = ctx.tx("txn_TEST0004").await;
    let sur_vente = ctx.tx("txn_TEST0001:FEE").await;
    let revue = ctx.revue().await;
    let p_pur = proposition(&revue, pur);
    assert_eq!(p_pur["vat"]["status"], "coded", "{p_pur}");
    assert_eq!(p_pur["vat"]["vatCodeId"], hors, "{p_pur}");
    assert_eq!(proposition(&revue, sur_vente)["vat"]["status"], "coded");

    // La proposition de la revue, renvoyée telle quelle (son `vat` compris).
    let (s, b) = ctx.accepter(vec![p_pur]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let e = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let lignes = lignes_codees(&pool, e).await;
    assert_eq!(lignes.len(), 2, "{lignes:?}");
    let frais = lignes.iter().find(|l| l.0 == ctx.frais_chf).unwrap();
    assert_eq!(
        (frais.3, frais.4.as_deref(), frais.5),
        (Some(hors), Some("base"), Some(1)),
        "{lignes:?}"
    );
    let trace = derniere_trace(&pool, "provider.proposal_accepted").await;
    assert_eq!(
        trace["vat"],
        json!({ "vat_code_id": hors, "source": "account", "tax_line": false }),
        "{trace}"
    );

    // Un code d'achat explicite : base 2.97 et impôt préalable 0.23 (3.20 CHF
    // TVA comprise à 7,7 %).
    let mut p = proposition(&ctx.revue().await, sur_vente);
    p["vatCodeId"] = json!(achat);
    let (s, b) = ctx.accepter(vec![p]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let e = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let lignes = lignes_codees(&pool, e).await;
    let codees: Vec<_> = lignes
        .iter()
        .filter(|l| l.3.is_some())
        .map(|l| (l.0, l.1, l.2, l.3, l.4.clone(), l.5))
        .collect();
    assert_eq!(
        codees,
        vec![
            (
                ctx.frais_chf,
                dec!(2.97),
                dec!(0),
                Some(achat),
                Some("base".into()),
                Some(1)
            ),
            (
                tva.prealable,
                dec!(0.23),
                dec!(0),
                Some(achat),
                Some("tax".into()),
                Some(1)
            ),
        ],
        "{lignes:?}"
    );
    let trace = derniere_trace(&pool, "provider.proposal_accepted").await;
    assert_eq!(
        trace["vat"],
        json!({ "vat_code_id": achat, "source": "override", "tax_line": true, "tax_line_computed": true }),
        "{trace}"
    );
}

// ============================================================
// Story 110-4 (#1850) — la revue signale d'une ligne à pastille bleue un montant
// identique déjà comptabilisé sur un autre compte bancaire
// ============================================================

/// La table `sameAmountReceived` de la revue : une liste d'objets (vide quand
/// rien), jamais absente.
fn bleus(revue: &Value) -> Vec<Value> {
    revue["sameAmountReceived"]
        .as_array()
        .unwrap_or_else(|| panic!("`sameAmountReceived` doit être une liste : {revue}"))
        .clone()
}

/// L'entrée de la table pour la proposition de la transaction `id`.
fn bleu_de(revue: &Value, id: i64) -> Option<Value> {
    bleus(revue)
        .into_iter()
        .find(|b| b["proposedTransactionId"] == id)
}

impl Ctx {
    /// Une réception `+montant` sur `bank`, datée `le`, comptabilisée par une
    /// écriture `D ledger / C produit` rapprochée d'elle (le geste de la
    /// réconciliation générique) : (transaction, écriture).
    async fn reception_passee(
        &self,
        bank: i64,
        ledger: i64,
        devise: Option<(&str, &str)>,
        montant: &str,
        chf: &str,
        le: &str,
    ) -> (i64, i64) {
        let devise_txt = if devise.is_some() { "EUR" } else { "CHF" };
        let t = self.reception(bank, montant, devise_txt, le).await;
        let e = self
            .ecriture(
                le,
                "Encaissement",
                (ledger, devise),
                (self.produit, None),
                chf,
            )
            .await;
        let (s, b) = self.rattacher(t, e).await;
        assert_eq!(s, 200, "rattachement de la réception : {b}");
        (t, e)
    }
}

/// AC1, AC2 — le versement Stripe de 125.15 CHF, sa réception comptabilisée
/// `D banque / C produit` à trois jours : la revue porte le bleu (champs
/// compris) et l'acceptation passe comme avant ; une fois acceptée et sa
/// réception rattachée à l'écriture du versement, la revue n'a plus de
/// proposition à signaler (la transaction n'est plus en attente). Le bleu qui
/// disparaît avec sa cause est dans `s110_4_le_bleu_disparait_avec_sa_cause`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s110_4_bleu_versement_non_bloquant(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0001").await;
    let revue = ctx.revue().await;
    assert_eq!(bleus(&revue), Vec::<Value>::new(), "rien avant : {revue}");
    let v = proposition(&revue, po);
    assert_eq!(v["type"], "payout", "{v}");
    let jour = v["transaction"]["date"].as_str().unwrap().to_string();
    assert_eq!(jour, "2020-02-03", "{v}");

    let (reception, ecriture) = ctx
        .reception_passee(
            ctx.ba_banque,
            ctx.banque,
            None,
            "125.15",
            "125.15",
            "2020-02-06",
        )
        .await;
    let numero: i64 = sqlx::query_scalar("SELECT entry_number FROM journal_entries WHERE id = ?")
        .bind(ecriture)
        .fetch_one(&pool)
        .await
        .unwrap();
    let revue = ctx.revue().await;
    let b = bleu_de(&revue, po).unwrap_or_else(|| panic!("le bleu manque : {revue}"));
    assert_eq!(b["bankTransactionId"], reception, "{b}");
    assert_eq!(b["journalEntryId"], ecriture, "{b}");
    assert_eq!(b["entryNumber"], numero, "{b}");
    assert_eq!(b["bookingDate"], "2020-02-06", "{b}");
    assert_eq!(b["bankAccountId"], ctx.ba_banque, "{b}");
    assert_eq!(b["bankAccountLabel"], "Banque", "{b}");
    assert_eq!(b["amount"], "125.15", "{b}");
    assert_eq!(bleus(&revue).len(), 1, "un seul bleu : {revue}");
    // Les autres propositions (frais, rattachements) n'en portent pas.
    for p in revue["proposals"].as_array().unwrap() {
        if p["type"] != "payout" {
            assert!(
                bleu_de(&revue, p["transaction"]["id"].as_i64().unwrap()).is_none(),
                "{p}"
            );
        }
    }

    // AC2 — non bloquant : la proposition de la revue s'accepte comme avant.
    let (s, b) = ctx.accepter(vec![proposition(&revue, po)]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let versement = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    assert_ne!(versement, ecriture);
    // La sortie du manuel : annuler le rapprochement de la réception, puis la
    // rattacher à l'écriture du versement ; la revue n'a plus rien à signaler.
    let (s, b) = ctx
        .post(
            &format!("/api/v1/reconciliation/transactions/{reception}/cancel"),
            json!({}),
        )
        .await;
    assert_eq!(s, 200, "annulation : {b}");
    let (s, b) = ctx.rattacher(reception, versement).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(bleus(&ctx.revue().await), Vec::<Value>::new());
}

/// AC5 — le compte de versement est un compte Wise (EUR) : la réception Wise
/// passée `D Wise / C produit` donne le bleu au versement `po_TEST0002`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s110_4_bleu_compte_de_versement_wise(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0002").await;
    let (reception, ecriture) = ctx
        .reception_passee(
            ctx.ba_wise,
            ctx.wise_eur_ledger,
            Some(("270.30", "1.00")),
            "270.30",
            "270.30",
            "2020-02-11",
        )
        .await;
    let revue = ctx.revue().await;
    let b = bleu_de(&revue, po).unwrap_or_else(|| panic!("le bleu manque : {revue}"));
    assert_eq!(b["bankTransactionId"], reception, "{b}");
    assert_eq!(b["journalEntryId"], ecriture, "{b}");
    assert_eq!(b["bankAccountLabel"], "Wise", "{b}");
    assert_eq!(b["amount"], "270.30", "{b}");
    // Le versement CHF, lui, n'a pas de réception : pas de bleu.
    assert!(
        bleu_de(&revue, ctx.tx("po_TEST0001").await).is_none(),
        "{revue}"
    );
}

/// Le bleu disparaît avec sa cause : la réception annulée (rapprochement
/// annulé, écriture contre-passée) pendant que le versement attend encore, la
/// revue n'a plus de bleu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s110_4_le_bleu_disparait_avec_sa_cause(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0001").await;
    let (reception, _) = ctx
        .reception_passee(
            ctx.ba_banque,
            ctx.banque,
            None,
            "125.15",
            "125.15",
            "2020-02-06",
        )
        .await;
    let revue = ctx.revue().await;
    assert!(bleu_de(&revue, po).is_some(), "le bleu est là : {revue}");
    let (s, b) = ctx
        .post(
            &format!("/api/v1/reconciliation/transactions/{reception}/cancel"),
            json!({}),
        )
        .await;
    assert_eq!(s, 200, "annulation : {b}");
    let revue = ctx.revue().await;
    assert_eq!(proposition(&revue, po)["type"], "payout", "{revue}");
    assert_eq!(bleus(&revue), Vec::<Value>::new(), "{revue}");
}

/// AC6 — pas de bleu : autre montant, réception non rapprochée, fenêtre
/// dépassée (l'écriture contre-passée est couverte côté `kesh-db`,
/// `une_ecriture_contre_passee_ou_une_contre_passation_ne_compte_pas`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s110_4_pas_de_bleu_quand_la_reception_ne_correspond_pas(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0001").await;
    // Autre montant, bien comptabilisé.
    ctx.reception_passee(
        ctx.ba_banque,
        ctx.banque,
        None,
        "125.16",
        "125.16",
        "2020-02-04",
    )
    .await;
    // Bon montant, en attente (non rapprochée).
    ctx.reception(ctx.ba_banque, "125.15", "CHF", "2020-02-04")
        .await;
    // Bon montant, mais à six jours (le 3 février + 6).
    ctx.reception_passee(
        ctx.ba_banque,
        ctx.banque,
        None,
        "125.15",
        "125.15",
        "2020-02-09",
    )
    .await;
    let revue = ctx.revue().await;
    assert!(bleu_de(&revue, po).is_none(), "{revue}");
    assert_eq!(bleus(&revue), Vec::<Value>::new(), "{revue}");
}

// ============================================================
// Correctif #2302 — une écriture déjà passée à la main, pas encore rattachée,
// qui nomme la transaction : jamais de seconde écriture
// ============================================================

/// AC-12 et AC-22 — un versement (`po_…`) et des frais (`ch_…`) passés à la
/// main, non rattachés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_versement_et_frais_a_la_main_jamais_reecrits(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for (id, genre, libelle, debit, montant) in [
        (
            "po_TEST0001",
            "payout",
            "Versement po_TEST0001",
            ctx.banque,
            "125.15",
        ),
        (
            "txn_TEST0001:FEE",
            "fee",
            "Frais ch_TEST0001",
            ctx.frais_chf,
            "3.20",
        ),
    ] {
        let t = ctx.tx(id).await;
        let ancienne = proposition(&ctx.revue().await, t);
        assert_eq!(ancienne["type"], genre, "{ancienne}");
        let e = ctx
            .ecriture(
                "2020-02-03",
                libelle,
                (debit, None),
                (ctx.chf, None),
                montant,
            )
            .await;
        let motif = motif_de(&ctx.revue().await, t);
        assert_eq!(motif["code"], "already_posted", "{motif}");
        assert_eq!(motif["details"], json!({ "journalEntryId": e }));
        let avant = ctx.ecritures().await;
        let (s, b) = ctx.accepter(vec![ancienne]).await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(
            b["failed"],
            json!([{
                "bankTransactionId": t,
                "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
                "details": { "journalEntryId": e },
            }]),
            "{b}"
        );
        assert_eq!(ctx.ecritures().await, avant, "aucune seconde écriture");
        let (s, b) = ctx.rattacher(t, e).await;
        assert_eq!(s, 200, "{b}");
    }
}

/// AC-23 — l'écriture d'un frais rapproché, dont le libellé porte le `po_…` de
/// son versement, ne retient pas ce versement, du même montant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_l_ecriture_d_un_frais_ne_retient_pas_son_versement(pool: MySqlPool) {
    let ctx = monter_sans_import(&pool).await;
    let entete = std::str::from_utf8(FIXTURE)
        .unwrap()
        .lines()
        .next()
        .unwrap();
    let releve = format!(
        "{entete}\npo_TEST0010,2020-03-02 00:00:00,txn_TEST0100,2020-02-28 10:00:00,2020-03-02 00:00:00,chf,20.00,10.00,10.00,charge,Vente fictive Y,ch_TEST0100,ch_TEST0100\n"
    );
    let (s, b) = ctx.importer(releve.as_bytes()).await;
    assert_eq!(s, 201, "{b}");
    let frais = ctx.tx("txn_TEST0100:FEE").await;
    let po = ctx.tx("po_TEST0010").await;
    let v = proposition(&ctx.revue().await, frais);
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = ctx.etat(frais).await.1.unwrap();
    let libelle: String =
        sqlx::query_scalar("SELECT description FROM journal_entries WHERE id = ?")
            .bind(ecriture)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(libelle.contains("po_TEST0010"), "{libelle}");
    let v = proposition(&ctx.revue().await, po);
    assert_eq!(v["type"], "payout", "{v}");
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

// ============================================================
// #1541 — la destination du versement change pendant l'acceptation
// ============================================================

/// Le compte de versement devient un compte PayPal (`PUT /bank-accounts/{id}`)
/// pendant que l'acceptation, qui l'a déjà lu, attend l'exercice : le versement
/// n'est pas écrit vers ce compte. Un changement sans effet sur le versement
/// (le nom de la banque) ne le refuse pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1541_destination_changee_pendant_l_acceptation(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let po = ctx.tx("po_TEST0002").await;
    let avant = ctx.ecritures().await;
    for (corps, ecrit) in [
        (
            json!({
                "bankName": "Destination",
                "journalAccountId": ctx.wise_eur_ledger,
                "wise": null,
                "paypal": { "account": "PayPal fictif" },
            }),
            false,
        ),
        (
            json!({ "bankName": "Autre nom", "journalAccountId": ctx.wise_eur_ledger }),
            true,
        ),
    ] {
        if ecrit {
            // Revenue un compte Wise.
            sqlx::query("UPDATE bank_accounts SET provider = 'wise' WHERE id = ?")
                .bind(ctx.ba_wise)
                .execute(&pool)
                .await
                .unwrap();
        }
        let mut corps = corps;
        corps["version"] = json!(
            ctx.count(&format!(
                "SELECT CAST(version AS SIGNED) FROM bank_accounts WHERE id = {}",
                ctx.ba_wise
            ))
            .await
        );
        let mut tenue = pool.begin().await.unwrap();
        sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
            .bind(ctx.seeded.fiscal_year_id)
            .fetch_all(&mut *tenue)
            .await
            .unwrap();
        let app = ctx.app.clone();
        let jwt = ctx.jwt.clone();
        let route = tokio::spawn(async move {
            let resp = app
                .client
                .post(format!("{}/api/v1/stripe/accept", app.base_url))
                .bearer_auth(jwt)
                .json(&json!({ "account": STRIPE, "proposals": [{ "type": "payout", "bankTransactionId": po }] }))
                .send()
                .await
                .unwrap();
            let status = resp.status().as_u16();
            (status, resp.json::<Value>().await.unwrap_or(Value::Null))
        });
        assert!(
            attendre_une_requete_en_cours(&pool, &["fiscal_years", "FOR UPDATE"], || route
                .is_finished())
            .await,
            "l'acceptation devait attendre l'exercice"
        );
        let (s, b) = ctx
            .req(
                reqwest::Method::PUT,
                &format!("/api/v1/bank-accounts/{}", ctx.ba_wise),
                Some(corps),
                &ctx.jwt,
            )
            .await;
        assert_eq!(s, 200, "changement de la destination : {b}");
        tenue.commit().await.unwrap();
        let (s, b) = route.await.unwrap();
        assert_eq!(s, 200, "{b}");
        if ecrit {
            assert_eq!(b["failed"], json!([]), "{b}");
            assert_eq!(ctx.ecritures().await, avant + 1, "une seule écriture");
            assert_eq!(ctx.etat(po).await.0, "reconciled");
        } else {
            assert_eq!(
                b["accepted"],
                json!([]),
                "⛔ écrit vers un compte PayPal : {b}"
            );
            assert_eq!(
                b["failed"][0]["errorCode"], "STRIPE_PAYOUT_ACCOUNT_INVALID",
                "{b}"
            );
            assert_eq!(b["failed"][0]["details"]["reason"], "paypal", "{b}");
            assert_eq!(ctx.ecritures().await, avant, "rien d'écrit");
            assert_eq!(ctx.etat(po).await, ("pending".into(), None));
        }
    }
}
