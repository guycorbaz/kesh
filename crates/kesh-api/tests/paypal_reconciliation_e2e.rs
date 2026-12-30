//! Story 38-11c2 (Epic 38, phase 1) — la revue et l'acceptation PayPal, par les
//! routes `GET /api/v1/paypal/review` et `POST /api/v1/paypal/accept`, sur le
//! moteur commun des prestataires (`routes::provider_accept`).
//!
//! Montage : le fichier fictif de 38-11a importé par la route de 38-11b dans
//! trois soldes (EUR, USD, CHF) d'un compte « PayPal www » ; écritures de vente
//! posées par `POST /journal-entries` (comme le script des boutiques) ; cours
//! mensuels posés en base. Fixtures fictives seulement.
//!
//! ⚠️ Harnais recopié (`test_config`, `spawn_app`, `forge_jwt`), comme dans
//! chacun des fichiers E2E de ce répertoire (choix C70).

mod common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta, Utc};
use common::capture_rejeu::CaptureRejeu;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::routes::provider_accept::{self, EngineProposal};
use kesh_api::{AppState, build_router};
use kesh_db::entities::{BankImportSourceFormat, NewBankImport, NewBankTransaction};
use kesh_db::repositories::bank_imports;
use kesh_db::test_fixtures::{
    SeededCompany, attendre_une_requete_en_cours, disable_rounding_to_5_centimes,
    mark_onboarding_complete, seed_accounting_company,
};
use kesh_reconciliation::paypal;
use kesh_reconciliation::provider_review::{EntryKind, Proposal, ProviderKind, ProviderSpec};
use reqwest::multipart;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::{MySql, MySqlPool, Transaction};

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";
const FIXTURE: &[u8] =
    include_bytes!("../../kesh-import/tests/fixtures/paypal-balance-affecting-fictif.csv");
const PAYPAL: &str = "PayPal www";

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

/// Société multi-devises, trois soldes PayPal (EUR avec compte de frais EUR,
/// USD sans compte de frais, CHF avec compte de frais CHF), compte bancaire
/// principal, cours mensuels de janvier à mars 2020, une règle, et le fichier
/// de 38-11a importé.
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
    charge: i64,
    banque: i64,
    transit: i64,
    ba_eur: i64,
    ba_usd: i64,
    ba_chf: i64,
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

async fn monter(pool: &MySqlPool) -> Ctx {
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
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Banque', 'CH9300762011623852957', TRUE, ?)",
    )
    .bind(c)
    .bind(banque)
    .execute(pool)
    .await
    .unwrap();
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
        charge: compte(pool, c, "6500", "Expense", None).await,
        banque,
        transit,
        seeded,
        ba_eur: 0,
        ba_usd: 0,
        ba_chf: 0,
    };
    sqlx::query(
        "INSERT INTO reconciliation_rules (company_id, label, match_type, match_value, \
         counterparty_account_id) VALUES (?, 'Licence', 'counterparty_contains', \
         'Fournisseur Exemple', ?)",
    )
    .bind(c)
    .bind(ctx.charge)
    .execute(pool)
    .await
    .unwrap();
    ctx.ba_eur = ctx.solde(ctx.eur, Some(ctx.frais_eur)).await;
    ctx.ba_usd = ctx.solde(ctx.usd, None).await;
    ctx.ba_chf = ctx.solde(ctx.chf, Some(ctx.frais_chf)).await;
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

    async fn solde(&self, ledger: i64, fee: Option<i64>) -> i64 {
        let (s, b) = self
            .post(
                "/api/v1/bank-accounts",
                json!({
                    "bankName": "PayPal",
                    "journalAccountId": ledger,
                    "paypal": { "account": PAYPAL, "feeAccountId": fee },
                }),
            )
            .await;
        assert_eq!(s, 201, "solde PayPal : {b}");
        b["id"].as_i64().unwrap()
    }

    async fn importer(&self, fichier: &[u8]) -> (u16, Value) {
        let form = multipart::Form::new()
            .part(
                "file",
                multipart::Part::bytes(fichier.to_vec())
                    .file_name("Download.CSV")
                    .mime_str("text/csv")
                    .unwrap(),
            )
            .text("account", PAYPAL.to_string());
        let resp = self
            .app
            .client
            .post(format!("{}/api/v1/paypal-imports", self.app.base_url))
            .bearer_auth(&self.jwt)
            .multipart(form)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    /// Une écriture de vente de la boutique, par `POST /journal-entries` :
    /// débit du compte PayPal `ledger` (en devise si `devise` porte montant et
    /// cours), crédit du produit.
    async fn vente(
        &self,
        date: &str,
        libelle: &str,
        ledger: i64,
        chf: &str,
        devise: Option<(&str, &str)>,
    ) -> i64 {
        let mut ligne = json!({ "accountId": ledger, "debit": chf, "credit": "0" });
        if let Some((montant, cours)) = devise {
            ligne["foreign"] = json!({ "amount": montant, "rate": cours, "rateSource": "manual" });
        }
        let (s, b) = self
            .post(
                "/api/v1/journal-entries",
                json!({
                    "entryDate": date,
                    "journal": "Ventes",
                    "description": libelle,
                    "lines": [ligne, { "accountId": self.produit, "debit": "0", "credit": chf }],
                }),
            )
            .await;
        assert_eq!(s, 201, "vente : {b}");
        b["id"].as_i64().unwrap()
    }

    /// Les ventes des boutiques : trois concordantes (EUR, USD, CHF), une au
    /// mauvais montant (AK), une sans encaissement (ZZ).
    async fn ventes(&self) -> HashMap<&'static str, i64> {
        let mut v = HashMap::new();
        v.insert(
            "1A",
            self.vente(
                "2020-01-03",
                "Commande WWW-1001 · TXN 0TEST00000000001A",
                self.eur,
                "95.00",
                Some(("100", "0.95")),
            )
            .await,
        );
        v.insert(
            "2B",
            self.vente(
                "2020-01-15",
                "Abonnement TXN 0TEST00000000002B",
                self.usd,
                "18.00",
                Some(("20", "0.90")),
            )
            .await,
        );
        v.insert(
            "6F",
            self.vente(
                "2020-02-14",
                "Commande 1002 transaction: 0test00000000006f",
                self.chf,
                "1234.56",
                None,
            )
            .await,
        );
        v.insert(
            "AK",
            self.vente(
                "2020-03-25",
                "Commande 1003 TXN 0TEST0000000000AK",
                self.eur,
                "27.55",
                Some(("29", "0.95")),
            )
            .await,
        );
        v.insert(
            "ZZ",
            self.vente(
                "2020-03-26",
                "Commande 1009 TXN 0TEST0000000000ZZ",
                self.eur,
                "9.50",
                Some(("10", "0.95")),
            )
            .await,
        );
        v
    }

    async fn revue(&self) -> Value {
        let (s, b) = self
            .req(
                reqwest::Method::GET,
                &format!(
                    "/api/v1/paypal/review?account=PayPal%20www&fiscalYearId={}",
                    self.seeded.fiscal_year_id
                ),
                None,
                &self.jwt,
            )
            .await;
        assert_eq!(s, 200, "revue : {b}");
        b
    }

    async fn accepter(&self, propositions: Vec<Value>) -> (u16, Value) {
        self.post(
            "/api/v1/paypal/accept",
            json!({ "account": PAYPAL, "proposals": propositions }),
        )
        .await
    }

    /// La revue du compte PayPal de libellé `compte`.
    async fn revue_de(&self, compte: &str) -> Value {
        let (s, b) = self
            .req(
                reqwest::Method::GET,
                &format!(
                    "/api/v1/paypal/review?account={}&fiscalYearId={}",
                    compte.replace(' ', "%20"),
                    self.seeded.fiscal_year_id
                ),
                None,
                &self.jwt,
            )
            .await;
        assert_eq!(s, 200, "revue : {b}");
        b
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

    /// Mouvement CHF (débit − crédit) et en devise d'un compte du plan.
    async fn mouvement(&self, compte: i64) -> (Decimal, Decimal) {
        sqlx::query_as(
            "SELECT COALESCE(SUM(debit) - SUM(credit), 0), \
                    COALESCE(SUM(CASE WHEN debit > 0 THEN COALESCE(amount_currency, 0) \
                                      ELSE -COALESCE(amount_currency, 0) END), 0) \
             FROM journal_entry_lines WHERE account_id = ?",
        )
        .bind(compte)
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }

    async fn ecritures(&self) -> i64 {
        self.count("SELECT COUNT(*) FROM journal_entries").await
    }

    /// Une transaction insérée par le dépôt sur le compte bancaire `bank` (le
    /// mouvement de l'autre côté : la réception d'un retrait, le paiement reçu
    /// par une carte), datée `le`.
    async fn autre_cote(&self, bank: i64, montant: &str, le: &str) -> i64 {
        self.transaction_sur(bank, montant, le, None, None).await
    }

    /// Une transaction CHF insérée par le dépôt sur le compte bancaire `bank`,
    /// de type et d'identifiant de prestataire donnés s'il y a lieu.
    async fn transaction_sur(
        &self,
        bank: i64,
        montant: &str,
        le: &str,
        provider_type: Option<&str>,
        transaction_id: Option<&str>,
    ) -> i64 {
        self.transaction_en("CHF", bank, montant, le, provider_type, transaction_id)
            .await
    }

    /// [`Ctx::transaction_sur`], dans la devise `devise` (celle du solde).
    async fn transaction_en(
        &self,
        devise: &str,
        bank: i64,
        montant: &str,
        le: &str,
        provider_type: Option<&str>,
        transaction_id: Option<&str>,
    ) -> i64 {
        let jour = NaiveDate::parse_from_str(le, "%Y-%m-%d").unwrap();
        let cle = format!("{bank}-{montant}-{le}");
        let mut tx = self.pool.begin().await.unwrap();
        let (_, txs) = bank_imports::create_with_transactions(
            &mut tx,
            NewBankImport {
                company_id: self.seeded.company_id,
                bank_account_id: bank,
                filename: "autre-cote.xml".into(),
                file_hash: format!("{:0>64}", cle.replace(['-', '.'], "")),
                source_format: BankImportSourceFormat::Camt053V04,
                statement_id: Some(format!("AUTRE-COTE-{cle}")),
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
                amount: Decimal::from_str_exact(montant).unwrap(),
                currency: devise.into(),
                reference: None,
                details: "Virement PayPal".into(),
                end_to_end_id: None,
                transaction_id: transaction_id.map(str::to_string),
                counterparty_iban: None,
                counterparty_name: Some("PayPal".into()),
                counterparty_email: None,
                provider_type: provider_type.map(str::to_string),
            }],
        )
        .await
        .expect("import de l'autre côté");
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

    async fn annuler(&self, transaction: i64) -> (u16, Value) {
        self.post(
            &format!("/api/v1/reconciliation/transactions/{transaction}/cancel"),
            json!({}),
        )
        .await
    }

    /// Le compte bancaire ordinaire principal (« Banque »).
    async fn ba_banque(&self) -> i64 {
        self.count("SELECT id FROM bank_accounts WHERE bank_name = 'Banque'")
            .await
    }
}

/// Le scénario du défaut, pour la transaction `t` acceptée par `proposition`
/// (écriture `ecriture`) puis rattachée de l'autre côté : annuler le côté
/// PayPal ne retire que son lien ; la revue ne la propose plus, elle est à
/// examiner sous `already_posted` (l'écriture nommée) ; l'ancienne proposition,
/// renvoyée, est refusée `PROVIDER_TRANSACTION_ALREADY_POSTED` sans rien
/// écrire ; le rattachement à l'écriture, que le motif conseille, passe.
async fn detache_ni_propose_ni_ecrit_deux_fois(
    ctx: &Ctx,
    t: i64,
    proposition_acceptee: Value,
    ecriture: i64,
    autre: i64,
) {
    let (s, b) = ctx.annuler(t).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(t).await, ("pending".into(), None));
    assert_eq!(ctx.etat(autre).await, ("reconciled".into(), Some(ecriture)));
    assert_eq!(
        ctx.count(&format!(
            "SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = {ecriture}"
        ))
        .await,
        0,
        "l'écriture reste"
    );
    let revue = ctx.revue().await;
    assert!(
        !revue["proposals"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["transaction"]["id"] == t),
        "plus proposée : {revue}"
    );
    let motif = revue["toReview"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["transaction"]["id"] == t)
        .cloned()
        .unwrap_or_else(|| panic!("absente de « à examiner » : {revue}"));
    assert_eq!(motif["code"], "already_posted", "{motif}");
    assert_eq!(motif["details"], json!({ "journalEntryId": ecriture }));
    let avant = ctx.ecritures().await;
    let audit_avant = ctx.count("SELECT COUNT(*) FROM audit_log").await;
    let (s, b) = ctx.accepter(vec![proposition_acceptee]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(
        b["failed"],
        json!([{
            "bankTransactionId": t,
            "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
            "details": { "journalEntryId": ecriture },
        }]),
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant, "aucune seconde écriture");
    assert_eq!(
        ctx.count("SELECT COUNT(*) FROM audit_log").await,
        audit_avant,
        "aucune trace"
    );
    assert_eq!(ctx.etat(t).await, ("pending".into(), None));
    let (s, b) = ctx.rattacher(t, ecriture).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(t).await, ("reconciled".into(), Some(ecriture)));
}

/// Une ligne lue : compte, débit, crédit, montant en devise, provenance.
type LigneFx = (i64, Decimal, Decimal, Option<Decimal>, Option<String>);
/// Une ligne lue : compte, débit, crédit, montant en devise, cours, provenance.
type LigneTaux = (
    i64,
    Decimal,
    Decimal,
    Option<Decimal>,
    Option<Decimal>,
    Option<String>,
);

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

fn codes(liste: &Value) -> Vec<(String, Option<String>)> {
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

// ============================================================
// AC-5, AC-6, AC-7, AC-8 — la revue, puis tout accepter
// ============================================================

/// La revue liste ce qu'il faut et n'écrit rien ; l'acceptation du tout écrit
/// au bon CHF, rapproche, trace ; la seconde revue ne propose plus rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn revue_puis_acceptation_du_tout(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let ecritures_avant = ctx.ecritures().await;
    let audit_avant = ctx.count("SELECT COUNT(*) FROM audit_log").await;

    let revue = ctx.revue().await;
    assert_eq!(revue["account"], PAYPAL);
    assert_eq!(revue["fiscalYearId"], ctx.seeded.fiscal_year_id);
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
    let genres: Vec<(String, i64)> = revue["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["type"].as_str().unwrap().to_string(),
                p["transaction"]["id"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(genres.len(), 11, "{revue}");
    assert_eq!(revue["counts"]["proposals"], 11);
    let t = |id: &'static str| ctx.tx(id);
    let attendu = [
        ("link_entry", t("0TEST00000000001A").await),
        ("fee", t("0TEST00000000001A:FEE").await),
        ("link_entry", t("0TEST00000000002B").await),
        ("rule", t("0TEST00000000003C").await),
        ("fee", t("0TEST00000000003C:FEE").await),
        ("conversion", t("0TEST00000000004D").await),
        ("link_entry", t("0TEST00000000006F").await),
        ("fee", t("0TEST00000000006F:FEE").await),
        ("withdrawal", t("0TEST00000000007G").await),
        ("fee", t("0TEST0000000000AK:FEE").await),
        ("fee", t("0TEST0000000000BL:FEE").await),
    ];
    for (genre, id) in attendu {
        assert!(
            genres.contains(&(genre.to_string(), id)),
            "{genre} {id} attendu : {revue}"
        );
    }
    // Rattachement à la vente de même identifiant ; aucun code TVA nulle part.
    let lien = proposition(&revue, t("0TEST00000000001A").await);
    assert_eq!(lien["journalEntryId"], ventes["1A"]);
    assert_eq!(lien["entry"]["ids"], json!(["0TEST00000000001A"]));
    assert!(!revue.to_string().contains("vat"), "aucun code TVA");
    // La conversion EUR → USD, nommée par sa moitié débitée.
    let conv = proposition(&revue, t("0TEST00000000004D").await);
    assert_eq!(conv["creditTransactionId"], t("0TEST00000000005E").await);
    assert_eq!(conv["otherTransaction"]["currency"], "USD");
    // Le retrait CHF, contrepartie préremplie au compte du plan du principal.
    let retrait = proposition(&revue, t("0TEST00000000007G").await);
    assert_eq!(retrait["counterpartyAccountId"], ctx.banque);
    // Montants en chaînes décimales.
    assert_eq!(lien["transaction"]["amount"], "100.00");
    // Écarts et lignes à examiner.
    assert_eq!(
        codes(&revue["gaps"]),
        vec![
            (
                "amount_or_currency_mismatch".to_string(),
                Some("0TEST0000000000AK".to_string())
            ),
            ("sale_without_receipt".to_string(), None),
        ]
    );
    let ecart = &revue["gaps"][0]["details"];
    assert_eq!(ecart["expectedAmount"], "30.00");
    assert_eq!(ecart["foundAmount"], "29.00");
    assert_eq!(
        revue["gaps"][1]["entries"][0]["journalEntryId"],
        ventes["ZZ"]
    );
    assert_eq!(
        codes(&revue["toReview"]),
        vec![
            (
                "fee_account_missing".to_string(),
                Some("0TEST00000000002B:FEE".to_string())
            ),
            ("no_rule".to_string(), Some("0TEST0000000000BL".to_string())),
        ]
    );
    // Story 38-11d (revue P1, M5) — la transaction d'une ligne « à examiner » porte
    // l'e-mail de la contrepartie (colonne importée), pour écrire une règle à filtre.
    let sans_regle = revue["toReview"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["code"] == "no_rule")
        .unwrap();
    assert_eq!(
        sans_regle["transaction"]["counterpartyEmail"], "daniel@example.invalid",
        "{sans_regle}"
    );
    assert!(
        revue["toReview"][0]["transaction"]
            .as_object()
            .unwrap()
            .contains_key("counterpartyEmail")
    );

    // Tout accepter.
    let propositions: Vec<Value> = revue["proposals"].as_array().unwrap().clone();
    let (s, b) = ctx.accepter(propositions).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"], json!([]), "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 11, "{b}");
    for (_, id) in &genres {
        assert_eq!(ctx.etat(*id).await.0, "reconciled", "transaction {id}");
    }
    // Le rattachement n'écrit rien : la transaction pointe la vente.
    assert_eq!(
        ctx.etat(t("0TEST00000000001A").await).await.1,
        Some(ventes["1A"])
    );
    // Frais EUR 3.20 au cours de janvier (0.95) : 3.04 CHF, des deux côtés en EUR.
    let frais = ctx.etat(t("0TEST00000000001A:FEE").await).await.1.unwrap();
    let lignes: Vec<LigneFx> = sqlx::query_as(
        "SELECT account_id, debit, credit, amount_currency, rate_source FROM journal_entry_lines \
         WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(frais)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        lignes,
        vec![
            (
                ctx.eur,
                dec!(0),
                dec!(3.04),
                Some(dec!(3.20)),
                Some("afc".into())
            ),
            (
                ctx.frais_eur,
                dec!(3.04),
                dec!(0),
                Some(dec!(3.20)),
                Some("afc".into())
            ),
        ]
    );
    let (journal, libelle): (String, String) =
        sqlx::query_as("SELECT journal, description FROM journal_entries WHERE id = ?")
            .bind(frais)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(journal, "Banque");
    assert_eq!(libelle, "Frais PayPal EUR · TXN 0TEST00000000001A");
    // Frais positifs (remboursement) : crédit des frais, débit du solde.
    let rendu = ctx.etat(t("0TEST0000000000BL:FEE").await).await.1.unwrap();
    let (debit_solde,): (Decimal,) = sqlx::query_as(
        "SELECT debit FROM journal_entry_lines WHERE entry_id = ? AND account_id = ?",
    )
    .bind(rendu)
    .bind(ctx.eur)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit_solde, dec!(0.91), "0.96 EUR × 0.95");
    // La conversion EUR → USD : deux écritures de même CHF (40 × 0.95 = 38.00),
    // compte de conversion soldé ; chaque transaction sur l'écriture de son compte.
    let e_src = ctx.etat(t("0TEST00000000004D").await).await.1.unwrap();
    let e_dst = ctx.etat(t("0TEST00000000005E").await).await.1.unwrap();
    assert_ne!(e_src, e_dst);
    assert_eq!(
        ctx.mouvement(ctx.transit).await.0,
        dec!(0),
        "conversion soldée"
    );
    let (chf_src,): (Decimal,) = sqlx::query_as(
        "SELECT credit FROM journal_entry_lines WHERE entry_id = ? AND account_id = ?",
    )
    .bind(e_src)
    .bind(ctx.eur)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (chf_dst,): (Decimal,) = sqlx::query_as(
        "SELECT debit FROM journal_entry_lines WHERE entry_id = ? AND account_id = ?",
    )
    .bind(e_dst)
    .bind(ctx.usd)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((chf_src, chf_dst), (dec!(38.00), dec!(38.00)));
    // Le retrait : débit de la banque, crédit du solde CHF.
    let r = ctx.etat(t("0TEST00000000007G").await).await.1.unwrap();
    let (banque_debit,): (Decimal,) = sqlx::query_as(
        "SELECT debit FROM journal_entry_lines WHERE entry_id = ? AND account_id = ?",
    )
    .bind(r)
    .bind(ctx.banque)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(banque_debit, dec!(1000.00));
    // La règle : compteur et trace.
    assert_eq!(
        ctx.count("SELECT applied_count FROM reconciliation_rules")
            .await,
        1
    );
    assert_eq!(
        ctx.count("SELECT COUNT(*) FROM audit_log WHERE action = 'reconciliation_rule.applied'")
            .await,
        1
    );
    // Solde USD en devise = somme des transactions USD rapprochées (vente 20,
    // conversion 44.12 ; les frais 2B:FEE, sans compte, restent en attente).
    assert_eq!(ctx.mouvement(ctx.usd).await.1, dec!(64.12));
    // Une trace par proposition acceptée, sous l'acteur.
    assert_eq!(
        ctx.count(
            "SELECT COUNT(*) FROM audit_log WHERE action = 'provider.proposal_accepted' \
             AND actor_type = 'user'"
        )
        .await,
        11
    );

    // Seconde revue : plus rien à proposer, écarts et lignes à examiner inchangés.
    let seconde = ctx.revue().await;
    assert_eq!(seconde["proposals"], json!([]), "{seconde}");
    assert_eq!(codes(&seconde["gaps"]), codes(&revue["gaps"]));
    assert_eq!(codes(&seconde["toReview"]), codes(&revue["toReview"]));
}

// ============================================================
// AC-8 — conversion CHF ↔ EUR en une écriture, annulation d'un côté
// ============================================================

/// Un relevé de plus : une conversion CHF → EUR (chaque moitié pointe l'autre).
fn fichier_conversion_chf() -> Vec<u8> {
    let entete = std::str::from_utf8(FIXTURE)
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .to_string();
    let ligne = |id: &str, devise: &str, montant: &str, reference: &str, sens: &str| {
        format!(
            "\"14/03/2020\",\"10:00:00\",\"CET\",\"\",\"User Initiated Currency Conversion\",\"Completed\",\"{devise}\",\"{montant}\",\"0.00\",\"{montant}\",\"\",\"\",\"{id}\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"{reference}\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"{sens}\"\r\n"
        )
    };
    let mut f = format!("{entete}\r\n");
    f.push_str(&ligne(
        "0TESTCONVCHF00001",
        "CHF",
        "-93.00",
        "0TESTCONVEUR00001",
        "Debit",
    ));
    f.push_str(&ligne(
        "0TESTCONVEUR00001",
        "EUR",
        "100.00",
        "0TESTCONVCHF00001",
        "Credit",
    ));
    f.into_bytes()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn conversion_chf_en_une_ecriture_puis_annulation_d_un_cote(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (s, b) = ctx.importer(&fichier_conversion_chf()).await;
    assert_eq!(s, 201, "{b}");
    let chf = ctx.tx("0TESTCONVCHF00001").await;
    let eur = ctx.tx("0TESTCONVEUR00001").await;

    let revue = ctx.revue().await;
    let conv = proposition(&revue, chf);
    assert_eq!(conv["type"], "conversion");
    assert_eq!(conv["creditTransactionId"], eur);
    let (s, b) = ctx.accepter(vec![conv]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"], json!([]), "{b}");
    assert_eq!(b["accepted"][0]["bankTransactionIds"], json!([chf, eur]));
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    assert_eq!(
        b["accepted"][0]["journalEntryIds"],
        json!([ecriture]),
        "une écriture"
    );
    assert_eq!(ctx.etat(chf).await, ("reconciled".into(), Some(ecriture)));
    assert_eq!(ctx.etat(eur).await, ("reconciled".into(), Some(ecriture)));
    // Le CHF réel fait foi : 93.00 des deux côtés, 100 EUR au cours déduit.
    let lignes: Vec<LigneTaux> = sqlx::query_as(
        "SELECT account_id, debit, credit, amount_currency, exchange_rate, rate_source \
             FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(ecriture)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        lignes,
        vec![
            (
                ctx.eur,
                dec!(93.00),
                dec!(0),
                Some(dec!(100.00)),
                Some(dec!(0.93)),
                Some("manual".into())
            ),
            (ctx.chf, dec!(0), dec!(93.00), None, None, None),
        ]
    );
    // Annuler un côté ne retire que son lien : l'écriture reste, l'autre côté
    // reste rapproché.
    let (s, b) = ctx
        .post(
            &format!("/api/v1/reconciliation/transactions/{eur}/cancel"),
            json!({}),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(eur).await, ("pending".into(), None));
    assert_eq!(ctx.etat(chf).await, ("reconciled".into(), Some(ecriture)));
    assert_eq!(
        ctx.count(&format!(
            "SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = {ecriture}"
        ))
        .await,
        0,
        "aucune contre-passation"
    );
    // La moitié détachée est déjà comptabilisée (l'écriture, rapprochée de la
    // moitié CHF) : à examiner, jamais une seconde conversion.
    let revue = ctx.revue().await;
    let motif = revue["toReview"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["transaction"]["id"] == eur)
        .cloned()
        .unwrap_or_else(|| panic!("{revue}"));
    assert_eq!(motif["code"], "already_posted", "{motif}");
    assert_eq!(motif["details"], json!({ "journalEntryId": ecriture }));
}

/// La moitié **débitée** d'une conversion en une écriture, détachée (la moitié
/// créditée reste rapprochée) : à examiner sous `already_posted`, et
/// l'ancienne proposition, renvoyée, est refusée sans rien écrire (#1575).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn moitie_debitee_detachee_jamais_reecrite(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (s, b) = ctx.importer(&fichier_conversion_chf()).await;
    assert_eq!(s, 201, "{b}");
    let chf = ctx.tx("0TESTCONVCHF00001").await;
    let eur = ctx.tx("0TESTCONVEUR00001").await;
    let conv = proposition(&ctx.revue().await, chf);
    assert_eq!(conv["type"], "conversion");
    let (s, b) = ctx.accepter(vec![conv.clone()]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let (s, b) = ctx.annuler(chf).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(chf).await, ("pending".into(), None));
    let revue = ctx.revue().await;
    assert_eq!(
        deja_comptabilisee(&revue, chf),
        Some(json!(ecriture)),
        "{revue}"
    );
    let avant = ctx.ecritures().await;
    let (s, b) = ctx.accepter(vec![conv]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(
        b["failed"],
        json!([{
            "bankTransactionId": chf,
            "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
            "details": { "journalEntryId": ecriture },
        }]),
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant, "aucune seconde écriture");
    assert_eq!(ctx.etat(eur).await, ("reconciled".into(), Some(ecriture)));
}

// ============================================================
// Une transaction de prestataire n'est écrite qu'une fois
// ============================================================

/// Le retrait CHF accepté, sa réception par la banque rattachée à son
/// écriture, puis le côté PayPal annulé seul : voir
/// [`detache_ni_propose_ni_ecrit_deux_fois`]. Avant l'acceptation, le retrait
/// jamais écrit est proposé (sonde positive).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn retrait_detache_ni_propose_ni_ecrit_deux_fois(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let v = proposition(&ctx.revue().await, retrait);
    assert_eq!(v["type"], "withdrawal", "{v}");
    let (s, b) = ctx.accepter(vec![v.clone()]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let reception = ctx
        .autre_cote(ctx.ba_banque().await, "1000.00", "2020-02-28")
        .await;
    let (s, b) = ctx.rattacher(reception, ecriture).await;
    assert_eq!(s, 200, "{b}");
    detache_ni_propose_ni_ecrit_deux_fois(&ctx, retrait, v, ecriture, reception).await;
}

/// Deux retraits du même montant : le premier écrit et rattaché **des deux
/// côtés**, le second, jamais écrit, reste proposé et s'accepte (revue P1,
/// M2 : l'écriture du premier est rapprochée de deux transactions, la
/// condition 4 l'écarte).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_retraits_de_meme_montant_le_second_reste_propose(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let premier = ctx.tx("0TEST00000000007G").await;
    let v = proposition(&ctx.revue().await, premier);
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let banque = ctx.ba_banque().await;
    let reception = ctx.autre_cote(banque, "1000.00", "2020-02-28").await;
    assert_eq!(ctx.rattacher(reception, ecriture).await.0, 200);
    let second = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-1000.00",
            "2020-03-02",
            Some("General Withdrawal"),
            Some("0TESTRETRAIT00002"),
        )
        .await;
    let v = proposition(&ctx.revue().await, second);
    assert_eq!(v["type"], "withdrawal", "{v}");
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

/// La transaction de la revue sous le motif `already_posted`, son écriture.
fn deja_comptabilisee(revue: &Value, t: i64) -> Option<Value> {
    revue["toReview"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["transaction"]["id"] == t && f["code"] == "already_posted")
        .map(|f| f["details"]["journalEntryId"].clone())
}

/// Le premier retrait écrit, sa réception rattachée, puis son côté PayPal
/// annulé seul ; un second retrait du **même montant**, jamais écrit, en
/// attente sur le même solde. Rend (premier, sa proposition, son écriture,
/// la réception, le second).
async fn deux_retraits_le_premier_detache(ctx: &Ctx) -> (i64, Value, i64, i64, i64) {
    let premier = ctx.tx("0TEST00000000007G").await;
    let v = proposition(&ctx.revue().await, premier);
    let (s, b) = ctx.accepter(vec![v.clone()]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let reception = ctx
        .autre_cote(ctx.ba_banque().await, "1000.00", "2020-02-28")
        .await;
    assert_eq!(ctx.rattacher(reception, ecriture).await.0, 200);
    let second = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-1000.00",
            "2020-03-02",
            Some("General Withdrawal"),
            Some("0TESTRETRAIT00002"),
        )
        .await;
    let (s, b) = ctx.annuler(premier).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(premier).await, ("pending".into(), None));
    (premier, v, ecriture, reception, second)
}

/// Correctif #1538 (revue P1 de la suite de la #1534, M1) : deux retraits du
/// même montant sur le même solde, le premier détaché, le second jamais écrit.
/// Seul le premier — que l'écriture **nomme** (« TXN <id> ») — est déjà
/// comptabilisé ; le second reste proposé et s'accepte. Sans la condition du
/// nom, l'écriture du premier retenait aussi le second, bloqué à tort.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_retraits_de_meme_montant_seul_le_detache_est_deja_comptabilise(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (premier, v_premier, ecriture, _, second) = deux_retraits_le_premier_detache(&ctx).await;
    let revue = ctx.revue().await;
    assert_eq!(
        deja_comptabilisee(&revue, premier),
        Some(json!(ecriture)),
        "{revue}"
    );
    assert_eq!(deja_comptabilisee(&revue, second), None, "{revue}");
    let v_second = proposition(&revue, second);
    assert_eq!(v_second["type"], "withdrawal", "{v_second}");
    let avant = ctx.ecritures().await;
    let (s, b) = ctx.accepter(vec![v_premier, v_second]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"],
        json!([{
            "bankTransactionId": premier,
            "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
            "details": { "journalEntryId": ecriture },
        }]),
        "{b}"
    );
    assert_eq!(
        b["accepted"][0]["bankTransactionIds"],
        json!([second]),
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant + 1, "le second seul est écrit");
    assert_eq!(ctx.etat(premier).await, ("pending".into(), None));
}

/// Correctif #1538 : le second retrait, de même montant, rattaché **par
/// erreur** à l'écriture du premier (ce que la fenêtre de rattachement
/// admet : l'écriture n'était rapprochée que de l'autre côté). Le premier,
/// que l'écriture nomme, reste déjà comptabilisé — jamais écrit une seconde
/// fois, son acceptation refusée — malgré ce lien de plus ; son rattachement
/// est refusé tant que le second y est rattaché. Annuler le rattachement du
/// second ne retire que son lien ; le second est alors proposé, et le premier
/// se rattache.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rattacher_l_autre_retrait_ne_permet_pas_de_seconde_ecriture(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (premier, v_premier, ecriture, reception, second) =
        deux_retraits_le_premier_detache(&ctx).await;
    let (s, b) = ctx.rattacher(second, ecriture).await;
    assert_eq!(s, 200, "le rattachement par erreur passe : {b}");
    let revue = ctx.revue().await;
    assert_eq!(
        deja_comptabilisee(&revue, premier),
        Some(json!(ecriture)),
        "{revue}"
    );
    assert!(
        !revue["proposals"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["transaction"]["id"] == premier),
        "{revue}"
    );
    let avant = ctx.ecritures().await;
    let audit_avant = ctx.count("SELECT COUNT(*) FROM audit_log").await;
    let (s, b) = ctx.accepter(vec![v_premier]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(
        b["failed"][0]["errorCode"], "PROVIDER_TRANSACTION_ALREADY_POSTED",
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant, "aucune seconde écriture");
    assert_eq!(
        ctx.count("SELECT COUNT(*) FROM audit_log").await,
        audit_avant
    );
    let (s, b) = ctx.rattacher(premier, ecriture).await;
    assert_ne!(s, 200, "l'écriture porte déjà deux liens : {b}");
    // Défaire le rattachement par erreur : le lien seul, l'écriture reste.
    let (s, b) = ctx.annuler(second).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(second).await, ("pending".into(), None));
    assert_eq!(
        ctx.etat(reception).await,
        ("reconciled".into(), Some(ecriture))
    );
    let revue = ctx.revue().await;
    assert_eq!(proposition(&revue, second)["type"], "withdrawal");
    assert_eq!(deja_comptabilisee(&revue, premier), Some(json!(ecriture)));
    let (s, b) = ctx.rattacher(premier, ecriture).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        ctx.etat(premier).await,
        ("reconciled".into(), Some(ecriture))
    );
}

/// Correctif #1538 : des frais **du même montant** que le retrait, sous le
/// même identifiant (`<id>:FEE`). L'écriture du retrait, rapprochée de la
/// réception, nomme « TXN <id> » — qu'elle partage avec les frais —, mais ne
/// retient que le retrait : les frais détachés (leur écriture contre-passée)
/// restent proposés et s'acceptent ; l'écriture des frais, qui nomme aussi
/// « TXN <id> », n'est jamais l'écriture déjà passée du retrait (elle n'est
/// pas rapprochée de l'autre côté).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn frais_du_meme_montant_que_le_retrait_jamais_confondus(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-50.00",
            "2020-03-05",
            Some("General Withdrawal"),
            Some("0TESTRETRAIT00003"),
        )
        .await;
    let frais = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-50.00",
            "2020-03-06",
            Some("General Withdrawal"),
            Some("0TESTRETRAIT00003:FEE"),
        )
        .await;
    let revue = ctx.revue().await;
    let v_retrait = proposition(&revue, retrait);
    let v_frais = proposition(&revue, frais);
    assert_eq!(
        (v_retrait["type"].clone(), v_frais["type"].clone()),
        (json!("withdrawal"), json!("fee"))
    );
    let (s, b) = ctx.accepter(vec![v_retrait.clone(), v_frais]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = ctx.etat(retrait).await.1.unwrap();
    let ecriture_frais = ctx.etat(frais).await.1.unwrap();
    assert_ne!(ecriture, ecriture_frais);
    let reception = ctx
        .autre_cote(ctx.ba_banque().await, "50.00", "2020-03-05")
        .await;
    assert_eq!(ctx.rattacher(reception, ecriture).await.0, 200);
    // Le retrait détaché : son écriture, jamais celle des frais.
    assert_eq!(ctx.annuler(retrait).await.0, 200);
    let revue = ctx.revue().await;
    assert_eq!(
        deja_comptabilisee(&revue, retrait),
        Some(json!(ecriture)),
        "{revue}"
    );
    // Les frais détachés : leur écriture, sans autre côté, est contre-passée.
    assert_eq!(ctx.annuler(frais).await.0, 200);
    assert_eq!(
        ctx.count(&format!(
            "SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = {ecriture_frais}"
        ))
        .await,
        1
    );
    let revue = ctx.revue().await;
    assert_eq!(deja_comptabilisee(&revue, frais), None, "{revue}");
    let v_frais = proposition(&revue, frais);
    assert_eq!(v_frais["type"], "fee", "{v_frais}");
    let (s, b) = ctx.accepter(vec![v_retrait, v_frais]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["accepted"][0]["bankTransactionIds"],
        json!([frais]),
        "{b}"
    );
    assert_eq!(
        b["failed"],
        json!([{
            "bankTransactionId": retrait,
            "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
            "details": { "journalEntryId": ecriture },
        }]),
        "{b}"
    );
}

/// Correctif #1538 (revue P1 de la #1560, M1) : l'écriture du retrait
/// **saisie à la main** (libellé libre, sans identifiant), rattachée des deux
/// côtés, puis le côté PayPal annulé seul. L'écriture ne nomme aucune
/// transaction : par prudence, elle vaut pour le retrait — à examiner, jamais
/// écrit une seconde fois ; voir [`detache_ni_propose_ni_ecrit_deux_fois`].
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_saisie_a_la_main_rattachee_puis_detachee_jamais_reecrite(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let v = proposition(&ctx.revue().await, retrait);
    assert_eq!(v["type"], "withdrawal", "{v}");
    let (s, b) = ctx
        .post(
            "/api/v1/journal-entries",
            json!({
                "entryDate": "2020-02-28",
                "journal": "Banque",
                "description": "Retrait PayPal vers la banque",
                "lines": [
                    { "accountId": ctx.banque, "debit": "1000.00", "credit": "0" },
                    { "accountId": ctx.chf, "debit": "0", "credit": "1000.00" },
                ],
            }),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let ecriture = b["id"].as_i64().unwrap();
    assert_eq!(ctx.rattacher(retrait, ecriture).await.0, 200);
    let reception = ctx
        .autre_cote(ctx.ba_banque().await, "1000.00", "2020-02-28")
        .await;
    let (s, b) = ctx.rattacher(reception, ecriture).await;
    assert_eq!(s, 200, "{b}");
    detache_ni_propose_ni_ecrit_deux_fois(&ctx, retrait, v, ecriture, reception).await;
}

/// Le retrait, rattaché des deux côtés à une écriture saisie à la main de
/// libellé `libelle`. Rend (transaction, sa proposition, écriture, réception).
async fn retrait_saisi_a_la_main_rattache(ctx: &Ctx, libelle: &str) -> (i64, Value, i64, i64) {
    let retrait = ctx.tx("0TEST00000000007G").await;
    let v = proposition(&ctx.revue().await, retrait);
    assert_eq!(v["type"], "withdrawal", "{v}");
    let (s, b) = ctx
        .post(
            "/api/v1/journal-entries",
            json!({
                "entryDate": "2020-02-28",
                "journal": "Banque",
                "description": libelle,
                "lines": [
                    { "accountId": ctx.banque, "debit": "1000.00", "credit": "0" },
                    { "accountId": ctx.chf, "debit": "0", "credit": "1000.00" },
                ],
            }),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let ecriture = b["id"].as_i64().unwrap();
    assert_eq!(ctx.rattacher(retrait, ecriture).await.0, 200);
    let reception = ctx
        .autre_cote(ctx.ba_banque().await, "1000.00", "2020-02-28")
        .await;
    let (s, b) = ctx.rattacher(reception, ecriture).await;
    assert_eq!(s, 200, "{b}");
    (retrait, v, ecriture, reception)
}

/// Un jeton qui n'a pas la forme d'un identifiant PayPal (six chiffres après
/// « TXN ») ne nomme rien : l'écriture vaut « sans identifiant », et le repli
/// prudent s'applique (#1576).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn identifiant_de_format_non_reconnu_vaut_aucun(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (retrait, v, ecriture, reception) =
        retrait_saisi_a_la_main_rattache(&ctx, "Retrait TXN 123456").await;
    detache_ni_propose_ni_ecrit_deux_fois(&ctx, retrait, v, ecriture, reception).await;
}

/// L'écriture qui nomme **une autre** transaction n'est pas celle du retrait :
/// détaché, il reste proposé (règle écrite au manuel, « ne mettez jamais
/// l'identifiant d'une autre transaction » — la proposition n'est pas acceptée
/// ici).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_qui_nomme_une_autre_transaction_n_est_pas_retenue(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (retrait, _, _, _) =
        retrait_saisi_a_la_main_rattache(&ctx, "Retrait TXN 0TESTAUTRE000001").await;
    let (s, b) = ctx.annuler(retrait).await;
    assert_eq!(s, 200, "{b}");
    let revue = ctx.revue().await;
    assert_eq!(deja_comptabilisee(&revue, retrait), None, "{revue}");
    assert_eq!(proposition(&revue, retrait)["type"], "withdrawal");
}

/// Le chemin « banque d'abord » (#1577) : la réception d'un retrait, imputée
/// par la réconciliation bancaire au compte du plan du prestataire **avant**
/// que le prestataire l'ait écrit. Son libellé ne nomme aucune transaction : le
/// retrait est déjà comptabilisé, et jamais écrit une seconde fois.
///
/// L'issue décrit une réception imputée par une règle **avant l'import** ; le
/// test importe d'abord et impute à la main. La décision lit le même état (une
/// écriture de la banque au compte du plan du solde) : la preuve vaut.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reception_imputee_par_la_banque_d_abord_jamais_reecrite(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let v = proposition(&ctx.revue().await, retrait);
    assert_eq!(v["type"], "withdrawal", "{v}");
    let banque = ctx.ba_banque().await;
    let reception = ctx.autre_cote(banque, "1000.00", "2020-02-28").await;
    let (s, b) = ctx
        .post(
            "/api/v1/reconciliation/manual",
            json!({
                "bankAccountId": banque,
                "bankTransactionId": reception,
                "counterpartyAccountId": ctx.chf,
                "description": "Versement reçu",
            }),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    let ecriture = b["journalEntryId"].as_i64().unwrap();
    let revue = ctx.revue().await;
    assert_eq!(
        deja_comptabilisee(&revue, retrait),
        Some(json!(ecriture)),
        "{revue}"
    );
    let avant = ctx.ecritures().await;
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"][0]["errorCode"], "PROVIDER_TRANSACTION_ALREADY_POSTED",
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant, "aucune écriture de plus");
}

/// Correctif #1538 (revue P2 de la #1560, M1) : une écriture saisie à la
/// main (sans identifiant) **encore rapprochée des deux côtés** — le retrait
/// d'un mois passé — ne bloque pas un nouveau retrait du même montant, jamais
/// écrit : son côté PayPal n'est pas libre, elle n'est l'écriture d'aucune
/// transaction en attente. Le nouveau retrait reste proposé et s'accepte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_a_la_main_encore_rapprochee_ne_bloque_pas_un_nouveau_retrait(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ancien = ctx.tx("0TEST00000000007G").await;
    let (s, b) = ctx
        .post(
            "/api/v1/journal-entries",
            json!({
                "entryDate": "2020-02-28",
                "journal": "Banque",
                "description": "Retrait PayPal vers la banque",
                "lines": [
                    { "accountId": ctx.banque, "debit": "1000.00", "credit": "0" },
                    { "accountId": ctx.chf, "debit": "0", "credit": "1000.00" },
                ],
            }),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let ecriture = b["id"].as_i64().unwrap();
    assert_eq!(ctx.rattacher(ancien, ecriture).await.0, 200);
    let reception = ctx
        .autre_cote(ctx.ba_banque().await, "1000.00", "2020-02-28")
        .await;
    assert_eq!(ctx.rattacher(reception, ecriture).await.0, 200);
    let nouveau = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-1000.00",
            "2020-03-02",
            Some("General Withdrawal"),
            Some("0TESTRETRAIT00005"),
        )
        .await;
    let revue = ctx.revue().await;
    assert_eq!(deja_comptabilisee(&revue, nouveau), None, "{revue}");
    let v = proposition(&revue, nouveau);
    assert_eq!(v["type"], "withdrawal", "{v}");
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

/// L'ordre inverse : annuler d'abord le **côté banque** ne retire que son
/// lien (l'écriture reste rapprochée du retrait, qui n'est pas pending, donc
/// pas proposé) ; annuler ensuite le côté PayPal **contre-passe** l'écriture,
/// et le retrait redevient proposable — jamais `already_posted`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ordre_inverse_banque_d_abord_puis_contre_passation_et_reproposition(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let v = proposition(&ctx.revue().await, retrait);
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let reception = ctx
        .autre_cote(ctx.ba_banque().await, "1000.00", "2020-02-28")
        .await;
    assert_eq!(ctx.rattacher(reception, ecriture).await.0, 200);
    let contre =
        |e: i64| format!("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = {e}");
    // Le côté banque d'abord : son lien seul.
    let (s, b) = ctx.annuler(reception).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(reception).await, ("pending".into(), None));
    assert_eq!(
        ctx.etat(retrait).await,
        ("reconciled".into(), Some(ecriture))
    );
    assert_eq!(ctx.count(&contre(ecriture)).await, 0);
    let revue = ctx.revue().await;
    assert!(
        !revue["proposals"]
            .as_array()
            .unwrap()
            .iter()
            .chain(revue["toReview"].as_array().unwrap())
            .any(|p| p["transaction"]["id"] == retrait),
        "retrait rapproché, absent de la revue : {revue}"
    );
    // Puis le côté PayPal : plus d'autre côté, l'écriture est contre-passée.
    let (s, b) = ctx.annuler(retrait).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(ctx.etat(retrait).await, ("pending".into(), None));
    assert_eq!(ctx.count(&contre(ecriture)).await, 1, "contre-passée");
    let v = proposition(&ctx.revue().await, retrait);
    assert_eq!(v["type"], "withdrawal", "de nouveau proposé : {v}");
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

/// Deux comptes PayPal (deux prestataires au sens du moteur : deux libellés,
/// deux comptes du plan) portent le **même identifiant** de transaction. Le
/// retrait du premier est déjà comptabilisé (côté PayPal détaché, réception
/// rattachée) ; celui du second, jamais écrit, reste proposé et s'accepte :
/// la règle est bornée au compte du plan du solde, jamais au libellé « TXN
/// <id> » qu'elles partagent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn meme_identifiant_sur_deux_comptes_regle_bornee_au_compte_du_plan(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let c = ctx.seeded.company_id;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let v = proposition(&ctx.revue().await, retrait);
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let reception = ctx
        .autre_cote(ctx.ba_banque().await, "1000.00", "2020-02-28")
        .await;
    assert_eq!(ctx.rattacher(reception, ecriture).await.0, 200);
    assert_eq!(ctx.annuler(retrait).await.0, 200);
    // Déjà comptabilisé sur le premier compte.
    let revue = ctx.revue().await;
    assert!(
        revue["toReview"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["transaction"]["id"] == retrait && f["code"] == "already_posted"),
        "{revue}"
    );
    // Le second compte PayPal, CHF, et le même identifiant, même montant, même jour.
    let plan2 = compte(&pool, c, "1033", "Asset", None).await;
    let (s, b) = ctx
        .post(
            "/api/v1/bank-accounts",
            json!({
                "bankName": "PayPal boutique",
                "journalAccountId": plan2,
                "paypal": { "account": "PayPal boutique", "feeAccountId": ctx.frais_chf },
            }),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let ba2 = b["id"].as_i64().unwrap();
    let jumeau = ctx
        .transaction_sur(
            ba2,
            "-1000.00",
            "2020-02-28",
            Some("General Withdrawal"),
            Some("0TEST00000000007G"),
        )
        .await;
    let revue2 = ctx.revue_de("PayPal boutique").await;
    let v = proposition(&revue2, jumeau);
    assert_eq!(v["type"], "withdrawal", "{revue2}");
    let (s, b) = ctx
        .post(
            "/api/v1/paypal/accept",
            json!({ "account": "PayPal boutique", "proposals": [v] }),
        )
        .await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

/// Un relevé de plus : un paiement CHF vers une carte de crédit (« Carte
/// Exemple »), qu'une règle impute au compte du plan de la carte.
fn fichier_paiement_carte() -> Vec<u8> {
    let entete = std::str::from_utf8(FIXTURE)
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .to_string();
    format!(
        "{entete}\r\n\"14/03/2020\",\"09:00:00\",\"CET\",\"Carte Exemple\",\"General Payment\",\"Completed\",\"CHF\",\"-200.00\",\"0.00\",\"-200.00\",\"compte@example.invalid\",\"\",\"0TESTCARTE0000001\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"Debit\"\r\n"
    )
    .into_bytes()
}

/// La règle dont la contrepartie est une **carte** : paiement accepté par la
/// règle, paiement reçu par la carte rattaché à son écriture, puis le côté
/// PayPal annulé seul : voir [`detache_ni_propose_ni_ecrit_deux_fois`]. Avant
/// l'acceptation, la règle est proposée (sonde positive).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regle_vers_une_carte_detachee_ni_proposee_ni_ecrite_deux_fois(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let c = ctx.seeded.company_id;
    let carte_plan = compte(&pool, c, "2040", "Liability", None).await;
    let carte = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, account_kind, card_last4, \
         journal_account_id, is_primary) VALUES (?, 'Carte', 'credit_card', '1234', ?, FALSE)",
    )
    .bind(c)
    .bind(carte_plan)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO reconciliation_rules (company_id, label, match_type, match_value, \
         counterparty_account_id) VALUES (?, 'Carte', 'counterparty_contains', \
         'Carte Exemple', ?)",
    )
    .bind(c)
    .bind(carte_plan)
    .execute(&pool)
    .await
    .unwrap();
    let (s, b) = ctx.importer(&fichier_paiement_carte()).await;
    assert_eq!(s, 201, "{b}");
    let paiement = ctx.tx("0TESTCARTE0000001").await;
    let v = proposition(&ctx.revue().await, paiement);
    assert_eq!(v["type"], "rule", "{v}");
    assert_eq!(v["counterpartyAccountId"], carte_plan, "{v}");
    let (s, b) = ctx.accepter(vec![v.clone()]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let recu = ctx.autre_cote(carte, "200.00", "2020-03-14").await;
    let (s, b) = ctx.rattacher(recu, ecriture).await;
    assert_eq!(s, 200, "{b}");
    detache_ni_propose_ni_ecrit_deux_fois(&ctx, paiement, v, ecriture, recu).await;
}

/// Sonde positive : le retrait, jamais écrit par Kesh, reste proposé et
/// s'accepte, à côté de deux écritures du même montant qui ne sont pas
/// « déjà comptabilisées » au sens de la règle :
/// - rapprochée d'une transaction de la banque de montant opposé, mais **sans
///   ligne sur le compte du plan du solde PayPal** ;
/// - au compte du plan du solde PayPal, rapprochée de rien, et **sans
///   identifiant** : une saisie manuelle que rien ne relie au retrait (avec
///   son identifiant, elle le retiendrait, #2302).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn retrait_jamais_ecrit_reste_propose(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let depot = ctx
        .autre_cote(ctx.ba_banque().await, "1000.00", "2020-02-28")
        .await;
    let (s, b) = ctx
        .post(
            "/api/v1/journal-entries",
            json!({
                "entryDate": "2020-02-28",
                "journal": "Banque",
                "description": "Dépôt sans rapport",
                "lines": [
                    { "accountId": ctx.banque, "debit": "1000.00", "credit": "0" },
                    { "accountId": ctx.produit, "debit": "0", "credit": "1000.00" },
                ],
            }),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let sans_rapport = b["id"].as_i64().unwrap();
    let (s, b) = ctx.rattacher(depot, sans_rapport).await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = ctx
        .post(
            "/api/v1/journal-entries",
            json!({
                "entryDate": "2020-02-28",
                "journal": "Banque",
                "description": "Saisie manuelle non rattachée",
                "lines": [
                    { "accountId": ctx.charge, "debit": "1000.00", "credit": "0" },
                    { "accountId": ctx.chf, "debit": "0", "credit": "1000.00" },
                ],
            }),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let v = proposition(&ctx.revue().await, retrait);
    assert_eq!(v["type"], "withdrawal", "{v}");
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

// ============================================================
// AC-7 — rejugement, refus par proposition
// ============================================================

/// Une proposition acceptée deux fois : la seconde est périmée, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn acceptee_deux_fois_la_seconde_perimee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let revue = ctx.revue().await;
    let frais = proposition(&revue, ctx.tx("0TEST00000000001A:FEE").await);
    let (s, b) = ctx.accepter(vec![frais.clone()]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let avant = ctx.ecritures().await;
    let (s, b) = ctx.accepter(vec![frais]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]));
    assert_eq!(
        b["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE",
        "{b}"
    );
    assert_eq!(
        b["failed"][0]["details"]["reason"],
        "transaction_not_pending"
    );
    assert_eq!(ctx.ecritures().await, avant, "rien d'écrit");
}

/// La vente rattachée entre la revue et l'acceptation : le rattachement est
/// périmé ; le reste du lot est accepté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn vente_rattachee_entre_la_revue_et_l_acceptation(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let revue = ctx.revue().await;
    let tx_1a = ctx.tx("0TEST00000000001A").await;
    let lien = proposition(&revue, tx_1a);
    let frais = proposition(&revue, ctx.tx("0TEST00000000001A:FEE").await);
    // Une autre transaction pointe la vente entre-temps.
    sqlx::query(
        "UPDATE bank_transactions SET matched_entry_id = ?, status = 'reconciled' WHERE id = ?",
    )
    .bind(ventes["1A"])
    .bind(ctx.tx("0TEST00000000007G").await)
    .execute(&pool)
    .await
    .unwrap();
    let (s, b) = ctx.accepter(vec![lien, frais]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    assert_eq!(b["accepted"][0]["type"], "fee");
    assert_eq!(b["failed"][0]["bankTransactionId"], tx_1a);
    assert_eq!(b["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE");
    assert_eq!(b["failed"][0]["details"]["reason"], "entry_linked");
    assert_eq!(ctx.etat(tx_1a).await, ("pending".into(), None));
}

/// L1 (revue P2) — un rattachement à une écriture **absente** (ou d'une autre
/// société) n'est pas pré-verrouillé (aucun verrou d'intervalle) : il est
/// refusé par proposition (`PROVIDER_PROPOSAL_STALE`, raison `entry_changed` :
/// l'écriture n'existe plus, la relecture ne retrouve pas la clé), et le reste
/// du lot est accepté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rattachement_a_une_ecriture_absente_refuse_le_reste_accepte(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let revue = ctx.revue().await;
    let tx_1a = ctx.tx("0TEST00000000001A").await;
    let frais = proposition(&revue, ctx.tx("0TEST00000000001A:FEE").await);
    let absente = json!({
        "type": "link_entry", "bankTransactionId": tx_1a, "journalEntryId": 99_999_999
    });
    let (s, b) = ctx.accepter(vec![absente, frais]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    assert_eq!(b["failed"][0]["bankTransactionId"], tx_1a, "{b}");
    assert_eq!(
        b["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE",
        "{b}"
    );
    assert_eq!(b["failed"][0]["details"]["reason"], "entry_changed", "{b}");
    assert_eq!(ctx.etat(tx_1a).await, ("pending".into(), None));
}

/// H1 (revue P1) — **entrelacement forcé**, patron T-race-3
/// (`reconciliation_link_entry_e2e.rs`) : une connexion `tenue` prend
/// l'écriture de vente `FOR UPDATE` ; le lot qui la rattache est **vu en
/// attente** sur ce verrou (sonde `PROCESSLIST`) ; `tenue` change l'écriture
/// (`changer`) et **commite**. Le lot doit voir le changement : sa vue naît
/// après l'attente (pré-verrou de l'écriture avant toute lecture ordinaire).
/// Rend le corps de la réponse ; la transaction reste pending, sans lien.
///
/// Sans le pré-verrou, la vue du lot naît à sa première lecture ordinaire
/// (réglages du prestataire), **avant** l'attente : le changement commité
/// est invisible, le rattachement se pose (`accepted`), et le test rougit.
async fn rattacher_pendant_que_l_ecriture_change(
    ctx: &Ctx,
    transaction: i64,
    ecriture: i64,
    changer: &[(&str, &[i64])],
) -> Value {
    let mut tenue = ctx.pool.begin().await.unwrap();
    let pris: Option<i64> =
        sqlx::query_scalar("SELECT id FROM journal_entries WHERE id = ? FOR UPDATE")
            .bind(ecriture)
            .fetch_optional(&mut *tenue)
            .await
            .unwrap();
    assert_eq!(pris, Some(ecriture));
    let app = ctx.app.clone();
    let jwt = ctx.jwt.clone();
    let corps = json!({ "account": PAYPAL, "proposals": [
        { "type": "link_entry", "bankTransactionId": transaction, "journalEntryId": ecriture }
    ] });
    let route = tokio::spawn(async move {
        let resp = app
            .client
            .post(format!("{}/api/v1/paypal/accept", app.base_url))
            .bearer_auth(jwt)
            .json(&corps)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json::<Value>().await.unwrap_or(Value::Null))
    });
    let vu = attendre_une_requete_en_cours(&ctx.pool, &["journal_entries", "FOR UPDATE"], || {
        route.is_finished()
    })
    .await;
    if !vu {
        let (st, b) = route.await.unwrap();
        panic!("le lot n'a jamais attendu le verrou de l'écriture : rendu {st} {b}");
    }
    for (sql, ids) in changer {
        let mut q = sqlx::query(sqlx::AssertSqlSafe(*sql));
        for id in *ids {
            q = q.bind(id);
        }
        q.execute(&mut *tenue).await.unwrap();
    }
    tenue.commit().await.unwrap();
    let (status, corps) = route.await.unwrap();
    assert_eq!(status, 200, "{corps}");
    assert_eq!(
        corps["accepted"],
        json!([]),
        "⛔ rattachement posé sur une vue périmée : {corps}"
    );
    assert_eq!(
        corps["failed"][0]["bankTransactionId"], transaction,
        "{corps}"
    );
    corps
}

/// H1 — la vente est **contre-passée** pendant que le lot attend : refus
/// `RECONCILIATION_ENTRY_NOT_LINKABLE` (étape 4.4 : condition 5), aucun lien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rattachement_d_une_vente_contre_passee_pendant_l_attente(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let tx_1a = ctx.tx("0TEST00000000001A").await;
    let corps = rattacher_pendant_que_l_ecriture_change(
        &ctx,
        tx_1a,
        ventes["1A"],
        &[(
            "INSERT INTO journal_entries \
             (company_id, fiscal_year_id, entry_number, entry_date, journal, description, \
              reverses_entry_id) \
             SELECT company_id, fiscal_year_id, 999999, entry_date, journal, \
                    'Contre-passation', id FROM journal_entries WHERE id = ?",
            &[ventes["1A"]],
        )],
    )
    .await;
    assert_eq!(
        corps["failed"][0]["errorCode"], "RECONCILIATION_ENTRY_NOT_LINKABLE",
        "{corps}"
    );
    assert_eq!(ctx.etat(tx_1a).await, ("pending".into(), None));
    assert_eq!(
        ctx.count(&format!(
            "SELECT COUNT(*) FROM bank_transactions WHERE matched_entry_id = {}",
            ventes["1A"]
        ))
        .await,
        0
    );
}

/// H1 — la vente est **modifiée** pendant que le lot attend (l'identifiant
/// quitte son libellé) : périmée `entry_changed`, aucun lien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rattachement_d_une_vente_modifiee_pendant_l_attente(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let tx_1a = ctx.tx("0TEST00000000001A").await;
    let corps = rattacher_pendant_que_l_ecriture_change(
        &ctx,
        tx_1a,
        ventes["1A"],
        &[(
            "UPDATE journal_entries SET description = 'Commande WWW-1001', \
             version = version + 1 WHERE id = ?",
            &[ventes["1A"]],
        )],
    )
    .await;
    assert_eq!(corps["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE");
    assert_eq!(
        corps["failed"][0]["details"]["reason"], "entry_changed",
        "{corps}"
    );
    assert_eq!(ctx.etat(tx_1a).await, ("pending".into(), None));
}

/// H1 et M1 — la vente est **rattachée** depuis une autre transaction pendant
/// que le lot attend : périmée `entry_linked` (lecture ordinaire, vue née
/// après l'attente), un seul lien. Remplace la lecture verrouillante
/// `other_links_locked` et son motif `entry_linked_elsewhere`, retirés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rattachement_d_une_vente_rattachee_pendant_l_attente(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let tx_1a = ctx.tx("0TEST00000000001A").await;
    let autre = ctx.tx("0TEST00000000007G").await;
    let corps = rattacher_pendant_que_l_ecriture_change(
        &ctx,
        tx_1a,
        ventes["1A"],
        &[(
            "UPDATE bank_transactions SET status = 'reconciled', matched_entry_id = ? \
             WHERE id = ?",
            &[ventes["1A"], autre],
        )],
    )
    .await;
    assert_eq!(corps["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE");
    assert_eq!(
        corps["failed"][0]["details"]["reason"], "entry_linked",
        "{corps}"
    );
    assert_eq!(ctx.etat(tx_1a).await, ("pending".into(), None));
    assert_eq!(
        ctx.etat(autre).await,
        ("reconciled".into(), Some(ventes["1A"]))
    );
    assert_eq!(
        ctx.count(&format!(
            "SELECT COUNT(*) FROM bank_transactions WHERE matched_entry_id = {}",
            ventes["1A"]
        ))
        .await,
        1,
        "un seul lien"
    );
}

/// Cours absent pour le mois : `RATE_UNAVAILABLE` dans `failed[]`, le reste
/// accepté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cours_absent_dans_failed_le_reste_accepte(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    sqlx::query("DELETE FROM exchange_rates WHERE currency = 'EUR' AND rate_date = '2020-03-01'")
        .execute(&pool)
        .await
        .unwrap();
    let revue = ctx.revue().await;
    let mars = ctx.tx("0TEST0000000000AK:FEE").await;
    let janvier = ctx.tx("0TEST00000000001A:FEE").await;
    let (s, b) = ctx
        .accepter(vec![
            proposition(&revue, mars),
            proposition(&revue, janvier),
        ])
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["accepted"][0]["bankTransactionIds"],
        json!([janvier]),
        "{b}"
    );
    assert_eq!(
        b["failed"],
        json!([{
            "bankTransactionId": mars,
            "errorCode": "RATE_UNAVAILABLE",
            "details": { "currency": "EUR", "month": "2020-03-01" },
        }])
    );
    assert_eq!(ctx.etat(mars).await.0, "pending");
}

/// Refus de contrepartie et de forme : un retrait vers un compte de charge,
/// une règle dont la contrepartie a changé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contrepartie_controlee_et_regle_perimee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let regle_tx = ctx.tx("0TEST00000000003C").await;
    let rule_id = ctx.count("SELECT id FROM reconciliation_rules").await;
    let (s, b) = ctx
        .accepter(vec![
            json!({ "type": "withdrawal", "bankTransactionId": retrait, "counterpartyAccountId": ctx.charge }),
            json!({ "type": "rule", "bankTransactionId": regle_tx, "ruleId": rule_id, "counterpartyAccountId": ctx.produit }),
        ])
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"][0]["errorCode"], "VALIDATION_ERROR", "{b}");
    assert_eq!(
        b["failed"][0]["details"]["reason"],
        "counterparty_wrong_type"
    );
    assert_eq!(b["failed"][1]["errorCode"], "PROVIDER_PROPOSAL_STALE");
    assert_eq!(
        b["failed"][1]["details"]["reason"],
        "rule_no_longer_matches"
    );
    // La contrepartie ne peut pas être le compte du solde lui-même.
    let (_, b) = ctx
        .accepter(vec![json!({ "type": "withdrawal", "bankTransactionId": retrait, "counterpartyAccountId": ctx.chf })])
        .await;
    assert_eq!(
        b["failed"][0]["details"]["reason"], "counterparty_equals_bank_ledger",
        "{b}"
    );
}

// ============================================================
// AC-6, AC-7 — refus globaux, transaction inconnue, droits
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_globaux_et_par_proposition(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let fy = ctx.seeded.fiscal_year_id;
    // Compte inconnu, exercice inconnu.
    let (s, b) = ctx
        .req(
            reqwest::Method::GET,
            &format!("/api/v1/paypal/review?account=Inconnu&fiscalYearId={fy}"),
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
            "/api/v1/paypal/review?account=PayPal%20www&fiscalYearId=999999",
            None,
            &ctx.jwt,
        )
        .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (404, Some("FISCAL_YEAR_NOT_FOUND"))
    );
    let frais = ctx.tx("0TEST00000000001A:FEE").await;
    let corps = |p: Value| json!({ "account": PAYPAL, "proposals": p });
    // Corps vide, doublon (les deux moitiés d'une conversion comptent),
    // retrait sans contrepartie, JSON mal formé : 400.
    for p in [
        json!([]),
        json!([
            { "type": "fee", "bankTransactionId": frais, "feeAccountId": ctx.frais_eur },
            { "type": "conversion", "debitTransactionId": 1, "creditTransactionId": frais },
        ]),
        json!([{ "type": "withdrawal", "bankTransactionId": frais }]),
        json!([{ "type": "inconnu", "bankTransactionId": frais }]),
    ] {
        let (s, b) = ctx.post("/api/v1/paypal/accept", corps(p.clone())).await;
        assert_eq!(s, 400, "{p} : {b}");
        assert_eq!(b["error"]["code"], "VALIDATION_ERROR");
    }
    let (s, b) = ctx
        .post(
            "/api/v1/paypal/accept",
            json!({ "account": "Inconnu", "proposals": [{ "type": "fee", "bankTransactionId": frais, "feeAccountId": 1 }] }),
        )
        .await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (404, Some("PROVIDER_ACCOUNT_NOT_FOUND"))
    );
    // Transaction inconnue, ou d'un autre compte : par proposition.
    let (s, b) = ctx
        .accepter(vec![
            json!({ "type": "fee", "bankTransactionId": 99999999, "feeAccountId": ctx.frais_eur }),
        ])
        .await;
    assert_eq!(s, 200);
    assert_eq!(
        b["failed"][0]["errorCode"], "BANK_TRANSACTION_NOT_FOUND",
        "{b}"
    );
}

/// Clé d'API `read` : admise à la revue, refusée à l'acceptation (403).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_read_admise_en_lecture_refusee_a_l_acceptation(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (s, b) = ctx
        .post(
            "/api/v1/settings/api-keys",
            json!({ "name": "lecture", "scope": "read" }),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let cle = b["key"].as_str().unwrap().to_string();
    let (s, _) = ctx
        .req(
            reqwest::Method::GET,
            &format!(
                "/api/v1/paypal/review?account=PayPal%20www&fiscalYearId={}",
                ctx.seeded.fiscal_year_id
            ),
            None,
            &cle,
        )
        .await;
    assert_eq!(s, 200);
    let frais = ctx.tx("0TEST00000000001A:FEE").await;
    let (s, _) = ctx
        .req(
            reqwest::Method::POST,
            "/api/v1/paypal/accept",
            Some(json!({ "account": PAYPAL, "proposals": [{ "type": "fee", "bankTransactionId": frais, "feeAccountId": ctx.frais_eur }] })),
            &cle,
        )
        .await;
    assert_eq!(s, 403);
    assert_eq!(ctx.etat(frais).await.0, "pending");
}

/// Une clé `read-write` accepte ; la trace porte la clé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_read_write_acceptee_et_tracee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (s, b) = ctx
        .post(
            "/api/v1/settings/api-keys",
            json!({ "name": "écriture", "scope": "read-write" }),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let cle = b["key"].as_str().unwrap().to_string();
    let frais = ctx.tx("0TEST00000000001A:FEE").await;
    let (s, b) = ctx
        .req(
            reqwest::Method::POST,
            "/api/v1/paypal/accept",
            Some(json!({ "account": PAYPAL, "proposals": [{ "type": "fee", "bankTransactionId": frais, "feeAccountId": ctx.frais_eur }] })),
            &cle,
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
// AC-7 — interblocage dans une proposition : rejeu, jamais dans failed[]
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
/// tient `tenue` (requête et identifiant), l'acceptation de `proposition` est
/// vue en attente sur `motifs`, la transaction de test demande `fermeture` que
/// l'acceptation tient déjà → InnoDB annule l'acceptation, qui doit être
/// **rejouée** (témoin `paypal::accept`) et réussir, sans ligne dans `failed[]`.
async fn rejeu(
    ctx: &Ctx,
    proposition: Value,
    tenue: (&str, i64),
    motifs: &[&str],
    fermeture: (&str, i64),
) -> Value {
    let capture = CaptureRejeu::installer();
    let mut lourde = transaction_lourde(&ctx.pool).await;
    sqlx::query(sqlx::AssertSqlSafe(tenue.0))
        .bind(tenue.1)
        .fetch_all(&mut *lourde)
        .await
        .unwrap();
    let app = ctx.app.clone();
    let jwt = ctx.jwt.clone();
    let route = tokio::spawn(async move {
        let resp = app
            .client
            .post(format!("{}/api/v1/paypal/accept", app.base_url))
            .bearer_auth(jwt)
            .json(&json!({ "account": PAYPAL, "proposals": [proposition] }))
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json::<Value>().await.unwrap_or(Value::Null))
    });
    assert!(
        attendre_une_requete_en_cours(&ctx.pool, motifs, || route.is_finished()).await,
        "l'acceptation devait attendre sur {motifs:?}"
    );
    sqlx::query(sqlx::AssertSqlSafe(fermeture.0))
        .bind(fermeture.1)
        .fetch_all(&mut *lourde)
        .await
        .expect("la transaction de test doit survivre à l'interblocage");
    lourde.rollback().await.unwrap();
    let (status, corps) = route.await.unwrap();
    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(
        corps["failed"],
        json!([]),
        "jamais un interblocage dans failed[] : {corps}"
    );
    assert_eq!(corps["accepted"].as_array().unwrap().len(), 1, "{corps}");
    capture.exiger_un_rejeu("paypal::accept");
    corps
}

/// Écrire une écriture, puis rapprocher : l'acceptation tient l'exercice
/// (`FOR UPDATE`) et attend la ligne de la transaction que tient le test.
async fn rejeu_d_une_ecriture(ctx: &Ctx, proposition: Value, transaction: i64) {
    let corps = rejeu(
        ctx,
        proposition,
        (
            "SELECT id FROM bank_transactions WHERE id = ? FOR UPDATE",
            transaction,
        ),
        &["UPDATE bank_transactions"],
        (
            "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE",
            ctx.seeded.fiscal_year_id,
        ),
    )
    .await;
    let ecriture = corps["accepted"][0]["journalEntryIds"][0].as_i64();
    assert_eq!(ctx.etat(transaction).await, ("reconciled".into(), ecriture));
    assert!(
        ctx.count(&format!(
            "SELECT COUNT(*) FROM bank_transactions WHERE matched_entry_id = {}",
            ecriture.unwrap()
        ))
        .await
            >= 1
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue_frais(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let id = ctx.tx("0TEST00000000001A:FEE").await;
    let avant = ctx.ecritures().await;
    rejeu_d_une_ecriture(
        &ctx,
        json!({ "type": "fee", "bankTransactionId": id, "feeAccountId": ctx.frais_eur }),
        id,
    )
    .await;
    assert_eq!(ctx.ecritures().await, avant + 1, "une seule écriture");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue_regle(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let id = ctx.tx("0TEST00000000003C").await;
    let rule_id = ctx.count("SELECT id FROM reconciliation_rules").await;
    rejeu_d_une_ecriture(
        &ctx,
        json!({ "type": "rule", "bankTransactionId": id, "ruleId": rule_id, "counterpartyAccountId": ctx.charge }),
        id,
    )
    .await;
    assert_eq!(
        ctx.count("SELECT applied_count FROM reconciliation_rules")
            .await,
        1,
        "compteur incrémenté une fois"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue_retrait(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let id = ctx.tx("0TEST00000000007G").await;
    rejeu_d_une_ecriture(
        &ctx,
        json!({ "type": "withdrawal", "bankTransactionId": id, "counterpartyAccountId": ctx.banque }),
        id,
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue_conversion_a_deux_ecritures(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let debit = ctx.tx("0TEST00000000004D").await;
    let credit = ctx.tx("0TEST00000000005E").await;
    let avant = ctx.ecritures().await;
    rejeu_d_une_ecriture(
        &ctx,
        json!({ "type": "conversion", "debitTransactionId": debit, "creditTransactionId": credit }),
        debit,
    )
    .await;
    assert_eq!(ctx.ecritures().await, avant + 2, "deux écritures, une fois");
    assert_eq!(ctx.etat(credit).await.0, "reconciled");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue_conversion_a_une_ecriture(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (s, b) = ctx.importer(&fichier_conversion_chf()).await;
    assert_eq!(s, 201, "{b}");
    let debit = ctx.tx("0TESTCONVCHF00001").await;
    let credit = ctx.tx("0TESTCONVEUR00001").await;
    let avant = ctx.ecritures().await;
    rejeu_d_une_ecriture(
        &ctx,
        json!({ "type": "conversion", "debitTransactionId": debit, "creditTransactionId": credit }),
        debit,
    )
    .await;
    assert_eq!(ctx.ecritures().await, avant + 1, "une écriture, une fois");
}

/// Le rattachement : le lot tient l'écriture de vente (`FOR UPDATE`, prise en
/// premier acte, H1) et attend, à l'étape 4.1 de `link_entry_in_tx`, la
/// transaction que tient le test. *(Revue P1, H1 : avant le pré-verrou de
/// l'écriture, le cycle se formait dans l'autre sens — le lot tenait la
/// transaction et attendait l'écriture.)*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue_rattachement(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let id = ctx.tx("0TEST00000000001A").await;
    rejeu(
        &ctx,
        json!({ "type": "link_entry", "bankTransactionId": id, "journalEntryId": ventes["1A"] }),
        (
            "SELECT id FROM bank_transactions WHERE id = ? FOR UPDATE",
            id,
        ),
        &["bank_transactions", "FOR UPDATE"],
        (
            "SELECT id FROM journal_entries WHERE id = ? FOR UPDATE",
            ventes["1A"],
        ),
    )
    .await;
    assert_eq!(
        ctx.etat(id).await,
        ("reconciled".into(), Some(ventes["1A"]))
    );
}

// ============================================================
// Revue P1 — M2, M4, L3, L7 : le moteur au paramétrage d'un autre prestataire
// ============================================================

/// L'utilisateur du lot, pour appeler le moteur sans route (paramétrage
/// d'essai d'un autre prestataire).
fn utilisateur(ctx: &Ctx) -> kesh_api::middleware::auth::CurrentUser {
    kesh_api::middleware::auth::CurrentUser {
        user_id: ctx.seeded.admin_user_id,
        role: kesh_db::entities::Role::Admin,
        company_id: ctx.seeded.company_id,
        exp: i64::MAX,
        api_key_id: None,
        idle_exp: None,
        remember: false,
    }
}

/// Le lot `propositions`, accepté par le moteur commun sous le paramétrage
/// `spec` (pré-vol, une tentative, réponse).
async fn accepter_par_le_moteur(
    ctx: &Ctx,
    spec: &ProviderSpec,
    propositions: Vec<Proposal>,
) -> Value {
    let prepared = provider_accept::prepare_accept(
        &ctx.pool,
        &utilisateur(ctx),
        spec,
        provider_accept::AcceptBody {
            account: PAYPAL.to_string(),
            proposals: propositions,
        },
        &[],
    )
    .await
    .expect("pré-vol");
    let outcome = provider_accept::accept_once(&ctx.pool, spec, &prepared)
        .await
        .expect("tentative");
    serde_json::to_value(prepared.finish(outcome)).unwrap()
}

fn tout_autre(_: &kesh_db::entities::BankTransaction) -> ProviderKind {
    ProviderKind::Other
}
fn tout_propre(_: &kesh_db::entities::BankTransaction) -> ProviderKind {
    ProviderKind::Specific("propre")
}
fn autre_ou_propre(k: ProviderKind) -> bool {
    matches!(k, ProviderKind::Other | ProviderKind::Specific(_))
}

/// M2 — un genre `Other` (Wise : `TRANSFER`, 39-11c AC-4) se rattache à une
/// écriture quand le prestataire le déclare (`linkable`) ; sous le
/// paramétrage de PayPal, la même proposition est périmée (`kind_changed`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn moteur_rattache_un_autre_genre_si_le_prestataire_le_declare(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let id = ctx.tx("0TEST00000000001A").await;
    let lien = Proposal::LinkEntry {
        bank_transaction_id: id,
        journal_entry_id: ventes["1A"],
    };
    let sans = ProviderSpec {
        classify: tout_autre,
        ..paypal::SPEC
    };
    let b = accepter_par_le_moteur(&ctx, &sans, vec![lien.clone()]).await;
    assert_eq!(b["failed"][0]["details"]["reason"], "kind_changed", "{b}");
    assert_eq!(ctx.etat(id).await, ("pending".into(), None));
    let avec = ProviderSpec {
        linkable: autre_ou_propre,
        ..sans
    };
    let b = accepter_par_le_moteur(&ctx, &avec, vec![lien]).await;
    assert_eq!(b["failed"], json!([]), "{b}");
    assert_eq!(b["accepted"][0]["type"], "link_entry");
    assert_eq!(
        ctx.etat(id).await,
        ("reconciled".into(), Some(ventes["1A"]))
    );
}

/// M2 — un genre propre au prestataire se règle par une règle quand il le
/// déclare (`ruleable`), et se rattache (`linkable`) ; sinon périmé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn moteur_regle_ou_rattache_un_genre_propre_si_le_prestataire_le_declare(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let achat = ctx.tx("0TEST00000000003C").await;
    let rule_id = ctx.count("SELECT id FROM reconciliation_rules").await;
    let regle = Proposal::Rule {
        bank_transaction_id: achat,
        rule_id,
        counterparty_account_id: ctx.charge,
        vat_code_id: None,
    };
    let encaissement = ctx.tx("0TEST00000000001A").await;
    let lien = Proposal::LinkEntry {
        bank_transaction_id: encaissement,
        journal_entry_id: ventes["1A"],
    };
    let sans = ProviderSpec {
        classify: tout_propre,
        ..paypal::SPEC
    };
    let b = accepter_par_le_moteur(&ctx, &sans, vec![regle.clone(), lien.clone()]).await;
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(b["failed"][0]["details"]["reason"], "kind_changed", "{b}");
    assert_eq!(b["failed"][1]["details"]["reason"], "kind_changed", "{b}");
    let avec = ProviderSpec {
        linkable: autre_ou_propre,
        ruleable: autre_ou_propre,
        ..sans
    };
    let b = accepter_par_le_moteur(&ctx, &avec, vec![regle, lien]).await;
    assert_eq!(b["failed"], json!([]), "{b}");
    assert_eq!(b["accepted"][0]["type"], "rule");
    assert_eq!(b["accepted"][1]["type"], "link_entry");
    assert_eq!(ctx.etat(achat).await.0, "reconciled");
    assert_eq!(
        ctx.etat(encaissement).await,
        ("reconciled".into(), Some(ventes["1A"]))
    );
}

/// M2 — une proposition propre qui délègue un rattachement sans déclarer son
/// écriture (`entries_to_lock`) est refusée, jamais posée sur une vue née
/// trop tôt (garde du moteur).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rattachement_sans_ecriture_declaree_refuse(pool: MySqlPool) {
    #[derive(Debug, Clone)]
    struct Oublieuse(Proposal);
    impl EngineProposal for Oublieuse {
        fn transaction_ids(&self) -> Vec<i64> {
            self.0.transaction_ids()
        }
        fn primary_transaction_id(&self) -> i64 {
            self.0.primary_transaction_id()
        }
        fn entries_to_lock(&self) -> Vec<i64> {
            Vec::new()
        }
        fn counterparty_ledgers(&self) -> Vec<i64> {
            Vec::new()
        }
        fn check_shape(&self) -> Result<(), String> {
            EngineProposal::check_shape(&self.0)
        }
        fn accept<'a, 't>(
            &'a self,
            tx: &'a mut Transaction<'t, MySql>,
            ctx: &'a provider_accept::AcceptContext<'a>,
        ) -> std::pin::Pin<
            Box<
                dyn std::future::Future<
                        Output = Result<
                            provider_accept::ProviderAccepted,
                            provider_accept::Refusal,
                        >,
                    > + Send
                    + 'a,
            >,
        >
        where
            't: 'a,
        {
            Box::pin(provider_accept::accept_common(tx, ctx, &self.0))
        }
    }
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let id = ctx.tx("0TEST00000000001A").await;
    let prepared = provider_accept::prepare_accept(
        &ctx.pool,
        &utilisateur(&ctx),
        &paypal::SPEC,
        provider_accept::AcceptBody {
            account: PAYPAL.to_string(),
            proposals: vec![Oublieuse(Proposal::LinkEntry {
                bank_transaction_id: id,
                journal_entry_id: ventes["1A"],
            })],
        },
        &[],
    )
    .await
    .unwrap();
    let outcome = provider_accept::accept_once(&ctx.pool, &paypal::SPEC, &prepared)
        .await
        .unwrap();
    let b = serde_json::to_value(prepared.finish(outcome)).unwrap();
    // Story 108-1 (#936, AC2) : `db_refusal` ne recopie pas le texte de
    // l'erreur — ici l'invariant « écriture non verrouillée » — dans la
    // réponse ; `details.message` est fixe.
    common::panne_de_base::assert_panne_sans_fuite(&b.to_string(), "écriture non verrouillée", id);
    assert_eq!(b["failed"].as_array().unwrap().len(), 1, "{b}");
    assert_eq!(ctx.etat(id).await, ("pending".into(), None));
}

/// M4 — la conversion à **deux** écritures passe, comme celle à une écriture,
/// la garde de postabilité désactivée (flux de rapprochement, D-A0) : des
/// comptes PayPal en devise devenus non imputables ne la refusent pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn conversion_a_deux_ecritures_sur_comptes_non_imputables(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let debit = ctx.tx("0TEST00000000004D").await;
    let credit = ctx.tx("0TEST00000000005E").await;
    sqlx::query("UPDATE accounts SET postable = FALSE WHERE id IN (?, ?)")
        .bind(ctx.eur)
        .bind(ctx.usd)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = ctx
        .accepter(vec![json!({ "type": "conversion", "debitTransactionId": debit, "creditTransactionId": credit })])
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"], json!([]), "{b}");
    assert_eq!(
        b["accepted"][0]["journalEntryIds"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "{b}"
    );
    assert_eq!(ctx.etat(debit).await.0, "reconciled");
    assert_eq!(ctx.etat(credit).await.0, "reconciled");
}

/// Décision du responsable de l'epic (2026-11-21) — la contrepartie d'une règle est en CHF **ou
/// dans la devise de la transaction** : tout autre compte en devise est refusé
/// à l'acceptation, `COUNTERPARTY_CURRENCY_MISMATCH` (`accountCurrency`,
/// `transactionCurrency`). La règle de la revue : `rule_account_ids`.
async fn accepter_la_regle(ctx: &Ctx, achat: i64, contrepartie: i64) -> (u16, Value) {
    sqlx::query("UPDATE reconciliation_rules SET counterparty_account_id = ?")
        .bind(contrepartie)
        .execute(&ctx.pool)
        .await
        .unwrap();
    let rule_id = ctx.count("SELECT id FROM reconciliation_rules").await;
    ctx.accepter(vec![json!({ "type": "rule", "bankTransactionId": achat, "ruleId": rule_id, "counterpartyAccountId": contrepartie })])
        .await
}

/// Fait passer la transaction `achat` (EUR) au solde USD du prestataire.
async fn passer_en_usd(ctx: &Ctx, achat: i64) {
    sqlx::query("UPDATE bank_transactions SET bank_account_id = ?, currency = 'USD' WHERE id = ?")
        .bind(ctx.ba_usd)
        .bind(achat)
        .execute(&ctx.pool)
        .await
        .unwrap();
}

/// Contrepartie EUR sur une transaction EUR : acceptée, rapprochée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regle_contrepartie_dans_la_devise_de_la_transaction_acceptee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let achat = ctx.tx("0TEST00000000003C").await;
    let (s, b) = accepter_la_regle(&ctx, achat, ctx.frais_eur).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    assert_eq!(ctx.etat(achat).await.0, "reconciled");
}

/// Contrepartie USD sur une transaction USD : acceptée, rapprochée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regle_contrepartie_usd_sur_transaction_usd_acceptee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let achat = ctx.tx("0TEST00000000003C").await;
    passer_en_usd(&ctx, achat).await;
    let usd = compte(&pool, ctx.seeded.company_id, "6942", "Expense", Some("USD")).await;
    let (s, b) = accepter_la_regle(&ctx, achat, usd).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    let (etat, ecriture) = ctx.etat(achat).await;
    assert_eq!(etat, "reconciled");
    // Les deux lignes portent le même montant en devise, le même cours et le
    // même CHF ; une sortie débite la contrepartie et crédite le prestataire.
    let lignes: Vec<LigneTaux> = sqlx::query_as(
        "SELECT account_id, debit, credit, amount_currency, exchange_rate, rate_source \
         FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(ecriture.unwrap())
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(lignes.len(), 2, "{lignes:?}");
    // L'ordre des lignes n'est pas contractuel : on les prend par compte.
    let par_compte = |c: i64| lignes.iter().find(|l| l.0 == c);
    let (contrepartie, prestataire) = (
        par_compte(usd).expect("ligne de la contrepartie"),
        par_compte(ctx.usd).expect("ligne du prestataire"),
    );
    assert!(
        contrepartie.1 > dec!(0) && contrepartie.2 == dec!(0),
        "{lignes:?}"
    );
    assert!(
        prestataire.2 > dec!(0) && prestataire.1 == dec!(0),
        "{lignes:?}"
    );
    assert_eq!(contrepartie.1, prestataire.2, "même CHF des deux côtés");
    assert!(
        contrepartie.3.is_some() && contrepartie.4.is_some(),
        "{lignes:?}"
    );
    assert_eq!(contrepartie.3, prestataire.3, "même montant en devise");
    assert_eq!(contrepartie.4, prestataire.4, "même cours");
    assert_eq!(contrepartie.5, prestataire.5, "même provenance");
}

/// Contrepartie EUR sur une transaction USD : refusée, rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regle_contrepartie_dans_une_autre_devise_refusee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let achat = ctx.tx("0TEST00000000003C").await;
    passer_en_usd(&ctx, achat).await;
    let (s, b) = accepter_la_regle(&ctx, achat, ctx.frais_eur).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 0, "{b}");
    assert_eq!(
        b["failed"][0]["errorCode"], "COUNTERPARTY_CURRENCY_MISMATCH",
        "{b}"
    );
    assert_eq!(b["failed"][0]["details"]["accountCurrency"], "EUR");
    assert_eq!(b["failed"][0]["details"]["transactionCurrency"], "USD");
    assert_eq!(ctx.etat(achat).await.0, "pending");
}

/// L7 — le point d'entrée d'un **CHF connu** de `write_provider_entry` (Wise :
/// carte payée en devise, montant CHF du marchand, 39-11c) : la ligne du
/// solde EUR porte ce CHF, au cours déduit `rate_from_chf`, provenance
/// `manual` ; la contrepartie CHF porte le même CHF.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_au_chf_connu(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let achat = ctx.tx("0TEST00000000003C").await;
    let c = ctx.seeded.company_id;
    let mut tx = pool.begin().await.unwrap();
    let t = kesh_db::repositories::provider_review::transactions_by_ids(&mut *tx, c, &[achat])
        .await
        .unwrap()
        .remove(&achat)
        .unwrap();
    let balances = kesh_db::repositories::bank_accounts::list_provider_balances(
        &mut *tx,
        c,
        paypal::SPEC.provider,
        PAYPAL,
    )
    .await
    .unwrap();
    let contexte = provider_accept::AcceptContext {
        spec: &paypal::SPEC,
        company_id: c,
        acteur: kesh_db::entities::audit_log::Acteur {
            user_id: ctx.seeded.admin_user_id,
            api_key_id: None,
        },
        account: PAYPAL,
        balances: balances.into_iter().map(|b| (b.account.id, b)).collect(),
        locked_entries: Default::default(),
        ambiguous_sales: Default::default(),
        locked_accounts: &[],
    };
    let entry = provider_accept::write_provider_entry(
        &mut tx,
        &contexte,
        provider_accept::ProviderEntry {
            transaction: &t,
            ledger_account_id: ctx.eur,
            ledger_currency: "EUR",
            counterparty_account_id: ctx.charge,
            counterparty_currency: None,
            kind: EntryKind::Rule,
            project_id: None,
            known_chf: Some(dec!(47.00)),
            codage: None,
        },
    )
    .await
    .expect("écriture");
    let lignes: Vec<LigneTaux> = sqlx::query_as(
        "SELECT account_id, debit, credit, amount_currency, exchange_rate, rate_source \
         FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(entry)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(
        lignes,
        vec![
            (
                ctx.eur,
                dec!(0.00),
                dec!(47.00),
                Some(dec!(50.00)),
                Some(dec!(0.94)),
                Some("manual".to_string())
            ),
            (ctx.charge, dec!(47.00), dec!(0.00), None, None, None),
        ]
    );
}

// ============================================================
// AC-5 — coût de la revue (mesure)
// ============================================================

/// 600 transactions et 600 écritures de vente : la revue tient en une
/// seconde ou deux (mesure au Change Log, `--nocapture`).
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
        let id = format!("0PERF{i:012}");
        sqlx::query(
            "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, \
             amount, currency, details, transaction_id, provider_type) \
             VALUES (?, ?, ?, '2020-06-01', 10.00, 'EUR', '', ?, 'Website Payment')",
        )
        .bind(c)
        .bind(import)
        .bind(ctx.ba_eur)
        .bind(&id)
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
        .bind(format!("Vente TXN {id}"))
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
    eprintln!("revue de 600 transactions et 600 écritures : {duree:?}");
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
// Story 110-4 (#1850) — la revue signale d'une ligne à pastille bleue un montant
// identique déjà comptabilisé sur un autre compte bancaire (retrait PayPal,
// voie A : la contrepartie **préremplie**)
// ============================================================

/// La table `sameAmountReceived` de la revue : une liste d'objets (vide quand
/// rien), jamais absente.
fn bleus(revue: &Value) -> Vec<Value> {
    revue["sameAmountReceived"]
        .as_array()
        .unwrap_or_else(|| panic!("`sameAmountReceived` doit être une liste : {revue}"))
        .clone()
}

impl Ctx {
    /// Une réception `+montant` CHF sur le compte bancaire `bank`, datée `le`,
    /// comptabilisée `D ledger / C produit` et rapprochée de son écriture :
    /// (transaction, écriture).
    async fn reception_passee(
        &self,
        bank: i64,
        ledger: i64,
        montant: &str,
        le: &str,
    ) -> (i64, i64) {
        let t = self.autre_cote(bank, montant, le).await;
        let (s, b) = self
            .post(
                "/api/v1/journal-entries",
                json!({
                    "entryDate": le,
                    "journal": "Banque",
                    "description": "Encaissement",
                    "lines": [
                        { "accountId": ledger, "debit": montant, "credit": "0" },
                        { "accountId": self.produit, "debit": "0", "credit": montant },
                    ],
                }),
            )
            .await;
        assert_eq!(s, 201, "écriture : {b}");
        let e = b["id"].as_i64().unwrap();
        let (s, b) = self.rattacher(t, e).await;
        assert_eq!(s, 200, "rattachement de la réception : {b}");
        (t, e)
    }
}

/// AC4 (voie A), AC2 — le retrait de 1000.00 CHF (28 février) : sa contrepartie
/// préremplie est la banque principale ; la réception de 1000.00 comptabilisée
/// sur ce compte le 1er mars donne le bleu, et l'acceptation passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s110_4_bleu_retrait_sur_la_contrepartie_prerempli(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let revue = ctx.revue().await;
    assert_eq!(bleus(&revue), Vec::<Value>::new(), "rien avant : {revue}");
    let v = proposition(&revue, retrait);
    assert_eq!(v["type"], "withdrawal", "{v}");
    assert_eq!(v["counterpartyAccountId"], ctx.banque, "prérempli : {v}");

    let ba = ctx.ba_banque().await;
    let (reception, ecriture) = ctx
        .reception_passee(ba, ctx.banque, "1000.00", "2020-03-01")
        .await;
    let revue = ctx.revue().await;
    let tous = bleus(&revue);
    assert_eq!(tous.len(), 1, "{revue}");
    let b = &tous[0];
    assert_eq!(b["proposedTransactionId"], retrait, "{b}");
    assert_eq!(b["bankTransactionId"], reception, "{b}");
    assert_eq!(b["journalEntryId"], ecriture, "{b}");
    assert_eq!(b["bookingDate"], "2020-03-01", "{b}");
    assert_eq!(b["bankAccountId"], ba, "{b}");
    assert_eq!(b["bankAccountLabel"], "Banque", "{b}");
    assert_eq!(b["amount"], "1000.00", "{b}");
    // Non bloquant : l'acceptation passe comme avant.
    let (s, b) = ctx.accepter(vec![proposition(&revue, retrait)]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

/// AC4 (voie A) — sans compte bancaire principal, la contrepartie préremplie est
/// vide : pas de bleu, même avec la réception.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s110_4_pas_de_bleu_sans_contrepartie_prerempli(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let ba = ctx.ba_banque().await;
    ctx.reception_passee(ba, ctx.banque, "1000.00", "2020-03-01")
        .await;
    sqlx::query("UPDATE bank_accounts SET is_primary = FALSE WHERE id = ?")
        .bind(ba)
        .execute(&pool)
        .await
        .unwrap();
    let revue = ctx.revue().await;
    let v = proposition(&revue, retrait);
    assert!(
        v.get("counterpartyAccountId").is_none_or(|c| c.is_null()),
        "{v}"
    );
    assert_eq!(bleus(&revue), Vec::<Value>::new(), "{revue}");
}

/// AC4 (voie A) — la réception est sur un **autre** compte du plan que la
/// contrepartie préremplie : pas de bleu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s110_4_pas_de_bleu_sur_un_autre_compte_du_plan(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let c = ctx.seeded.company_id;
    let autre_ledger = compte(&pool, c, "1040", "Asset", None).await;
    let autre_ba: i64 = sqlx::query_scalar(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Poste', 'CH3908704016075473007', FALSE, ?) RETURNING id",
    )
    .bind(c)
    .bind(autre_ledger)
    .fetch_one(&pool)
    .await
    .unwrap();
    ctx.reception_passee(autre_ba, autre_ledger, "1000.00", "2020-03-01")
        .await;
    let revue = ctx.revue().await;
    assert_eq!(bleus(&revue), Vec::<Value>::new(), "{revue}");
}

// ============================================================
// Correctif #2302 — une écriture déjà passée à la main, pas encore rattachée,
// qui nomme la transaction : jamais de seconde écriture
// ============================================================

impl Ctx {
    /// Une règle qui reconnaît la contrepartie que pose [`Ctx::transaction_sur`].
    async fn regle_2302(&self, contrepartie: i64) -> i64 {
        sqlx::query(
            "INSERT INTO reconciliation_rules (company_id, label, match_type, match_value, \
             counterparty_account_id) VALUES (?, 'PayPal', 'counterparty_contains', 'PayPal', ?)",
        )
        .bind(self.seeded.company_id)
        .bind(contrepartie)
        .execute(&self.pool)
        .await
        .unwrap()
        .last_insert_id() as i64
    }

    /// Une écriture en CHF saisie à la main : débit `debit`, crédit `credit`.
    async fn a_la_main(&self, le: &str, libelle: &str, debit: i64, credit: i64, chf: &str) -> i64 {
        let (s, b) = self
            .post(
                "/api/v1/journal-entries",
                json!({
                    "entryDate": le,
                    "journal": "Banque",
                    "description": libelle,
                    "lines": [
                        { "accountId": debit, "debit": chf, "credit": "0" },
                        { "accountId": credit, "debit": "0", "credit": chf },
                    ],
                }),
            )
            .await;
        assert_eq!(s, 201, "écriture : {b}");
        b["id"].as_i64().unwrap()
    }

    /// `t` est « à examiner », déjà comptabilisée par `ecriture`, et sa
    /// proposition `ancienne` est refusée sans rien écrire ni tracer.
    async fn retenue_par(&self, t: i64, ecriture: i64, ancienne: Value) {
        let revue = self.revue().await;
        assert_eq!(
            deja_comptabilisee(&revue, t),
            Some(json!(ecriture)),
            "{revue}"
        );
        assert!(!proposee(&revue, t), "{revue}");
        let avant = self.ecritures().await;
        let audit = self.count("SELECT COUNT(*) FROM audit_log").await;
        let (s, b) = self.accepter(vec![ancienne]).await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(b["accepted"], json!([]), "{b}");
        assert_eq!(
            b["failed"],
            json!([{
                "bankTransactionId": t,
                "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
                "details": { "journalEntryId": ecriture },
            }]),
            "{b}"
        );
        assert_eq!(self.ecritures().await, avant, "aucune seconde écriture");
        assert_eq!(self.count("SELECT COUNT(*) FROM audit_log").await, audit);
        assert_eq!(self.etat(t).await, ("pending".into(), None));
    }

    /// Accepte la proposition courante de `t`, de genre `genre`.
    async fn proposee_et_acceptee(&self, t: i64, genre: &str) -> i64 {
        let v = proposition(&self.revue().await, t);
        assert_eq!(v["type"], genre, "{v}");
        let (s, b) = self.accepter(vec![v]).await;
        assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
        self.etat(t).await.1.unwrap()
    }

    async fn rattachee(&self, t: i64, ecriture: i64) {
        let (s, b) = self.rattacher(t, ecriture).await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(self.etat(t).await, ("reconciled".into(), Some(ecriture)));
    }
}

fn proposee(revue: &Value, t: i64) -> bool {
    revue["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["transaction"]["id"] == t)
}

const GENERAL: Option<&str> = Some("General Payment");

/// AC-1 — le cas de l'issue : une vente à la main nomme un `General Payment`
/// qu'une règle reconnaît.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_vente_non_rattachee_jamais_reecrite_par_la_regle(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.regle_2302(ctx.produit).await;
    let id = "0TESTVENTE230201";
    let t = ctx
        .transaction_sur(ctx.ba_chf, "100.00", "2020-03-10", GENERAL, Some(id))
        .await;
    let ancienne = proposition(&ctx.revue().await, t);
    assert_eq!(ancienne["type"], "rule", "{ancienne}");
    let produit = ctx.mouvement(ctx.produit).await.0;
    let vente = ctx
        .vente(
            "2020-03-08",
            &format!("Commande 1 · TXN {id}"),
            ctx.chf,
            "100.00",
            None,
        )
        .await;
    ctx.retenue_par(t, vente, ancienne).await;
    ctx.rattachee(t, vente).await;
    assert_eq!(
        ctx.mouvement(ctx.produit).await.0 - produit,
        dec!(-100.00),
        "le produit compté une seule fois"
    );
}

/// AC-2 — la même vente, sur le solde en EUR.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_vente_en_devise(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.regle_2302(ctx.produit).await;
    let id = "0TESTVENTE230202";
    let t = ctx
        .transaction_en("EUR", ctx.ba_eur, "100.00", "2020-03-10", GENERAL, Some(id))
        .await;
    let ancienne = proposition(&ctx.revue().await, t);
    assert_eq!(ancienne["type"], "rule", "{ancienne}");
    let vente = ctx
        .vente(
            "2020-03-08",
            &format!("Commande 2 · TXN {id}"),
            ctx.eur,
            "95.00",
            Some(("100", "0.95")),
        )
        .await;
    ctx.retenue_par(t, vente, ancienne).await;
    ctx.rattachee(t, vente).await;
}

/// AC-4 — un retrait passé à la main avec son identifiant, rattaché d'aucun
/// côté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_retrait_a_la_main_jamais_reecrit(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let t = ctx.tx("0TEST00000000007G").await;
    let ancienne = proposition(&ctx.revue().await, t);
    assert_eq!(ancienne["type"], "withdrawal", "{ancienne}");
    let e = ctx
        .a_la_main(
            "2020-02-28",
            "Retrait, TXN 0TEST00000000007G",
            ctx.banque,
            ctx.chf,
            "1000.00",
        )
        .await;
    ctx.retenue_par(t, e, ancienne).await;
    ctx.rattachee(t, e).await;
}

/// AC-5 (a) à (f) — la règle reste proposée et s'accepte quand l'écriture
/// diffère d'un seul point de celle de l'AC-1.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_un_seul_ecart_et_la_regle_reste_proposee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.regle_2302(ctx.charge).await;
    let mut attendues = Vec::new();
    for (rang, cas) in ["a", "b", "c", "d", "e", "f"].into_iter().enumerate() {
        let id = format!("0TESTECART23020{rang}");
        let t = ctx
            .transaction_sur(
                ctx.ba_chf,
                "100.00",
                &format!("2020-03-1{rang}"),
                GENERAL,
                Some(&id),
            )
            .await;
        let nomme = format!("Commande · TXN {id}");
        let (libelle, debit, credit, montant) = match cas {
            "a" => (
                "Commande sans identifiant".to_string(),
                ctx.chf,
                ctx.produit,
                "100.00",
            ),
            "b" => (
                "Commande · TXN 0TESTAUTRE230200".to_string(),
                ctx.chf,
                ctx.produit,
                "100.00",
            ),
            "c" => (nomme, ctx.chf, ctx.produit, "96.80"),
            "d" => (nomme, ctx.produit, ctx.chf, "100.00"),
            "e" => (nomme, ctx.banque, ctx.produit, "100.00"),
            _ => (nomme, ctx.chf, ctx.produit, "100.00"),
        };
        let e = ctx
            .a_la_main("2020-03-10", &libelle, debit, credit, montant)
            .await;
        if cas == "f" {
            let (s, b) = ctx
                .post(&format!("/api/v1/journal-entries/{e}/reverse"), json!({}))
                .await;
            assert_eq!(s, 201, "contre-passation : {b}");
        }
        attendues.push((cas, t));
    }
    let revue = ctx.revue().await;
    let mut lot = Vec::new();
    for (cas, t) in &attendues {
        assert_eq!(deja_comptabilisee(&revue, *t), None, "cas {cas} : {revue}");
        let v = proposition(&revue, *t);
        assert_eq!(v["type"], "rule", "cas {cas} : {v}");
        lot.push(v);
    }
    let (s, b) = ctx.accepter(lot).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 6, "{b}");
}

/// AC-5 (g) — des frais du même montant que le retrait, sous le même
/// identifiant, acceptés **seuls** d'abord : leur écriture, rapprochée d'eux
/// sur le même compte bancaire, ne retient pas le retrait.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_l_ecriture_des_frais_rapproches_ne_retient_pas_le_retrait(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-50.00",
            "2020-03-05",
            Some("General Withdrawal"),
            Some("0TESTRETRAIT2302"),
        )
        .await;
    let frais = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-50.00",
            "2020-03-06",
            Some("General Withdrawal"),
            Some("0TESTRETRAIT2302:FEE"),
        )
        .await;
    let ef = ctx.proposee_et_acceptee(frais, "fee").await;
    let er = ctx.proposee_et_acceptee(retrait, "withdrawal").await;
    assert_ne!(ef, er);
}

/// AC-6 — deux ventes nomment la transaction : la plus proche par date ; à
/// égalité, la plus ancienne. La même à la revue et à l'acceptation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_deux_ventes_la_plus_proche_puis_la_plus_ancienne(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.regle_2302(ctx.produit).await;
    let id = "0TESTVENTE230206";
    let t = ctx
        .transaction_sur(ctx.ba_chf, "100.00", "2020-03-10", GENERAL, Some(id))
        .await;
    let ancienne = proposition(&ctx.revue().await, t);
    let libelle = format!("Commande 6 · TXN {id}");
    ctx.vente("2020-03-01", &libelle, ctx.chf, "100.00", None)
        .await;
    let proche = ctx
        .vente("2020-03-12", &libelle, ctx.chf, "100.00", None)
        .await;
    ctx.vente("2020-03-08", &libelle, ctx.chf, "100.00", None)
        .await;
    ctx.retenue_par(t, proche, ancienne).await;
}

/// AC-8 — la vente de décembre, le paiement de janvier, deux exercices.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_vente_de_l_exercice_precedent(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice 2019', '2019-01-01', '2019-12-31', 'Open')",
    )
    .bind(ctx.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    ctx.regle_2302(ctx.produit).await;
    let id = "0TESTVENTE230208";
    let t = ctx
        .transaction_sur(ctx.ba_chf, "100.00", "2020-01-02", GENERAL, Some(id))
        .await;
    let ancienne = proposition(&ctx.revue().await, t);
    let vente = ctx
        .vente(
            "2019-12-30",
            &format!("Commande 8 · TXN {id}"),
            ctx.chf,
            "100.00",
            None,
        )
        .await;
    ctx.retenue_par(t, vente, ancienne).await;
    ctx.rattachee(t, vente).await;
}

/// AC-15 — l'écriture d'une autre société ne retient rien. Elle porte ici le
/// compte du plan de la nôtre, ce qu'aucune saisie n'admet : seul le filtre
/// par société l'écarte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_ecriture_d_une_autre_societe(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.regle_2302(ctx.produit).await;
    let id = "0TESTVENTE230215";
    let t = ctx
        .transaction_sur(ctx.ba_chf, "100.00", "2020-03-10", GENERAL, Some(id))
        .await;
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let fy: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'B', '2020-01-01', '2030-12-31', 'Open') RETURNING id",
    )
    .bind(autre)
    .fetch_one(&pool)
    .await
    .unwrap();
    let e: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 1, '2020-03-10', 'Ventes', ?) RETURNING id",
    )
    .bind(autre)
    .bind(fy)
    .bind(format!("Commande · TXN {id}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
         VALUES (?, ?, 1, 100.00, 0), (?, ?, 2, 0, 100.00)",
    )
    .bind(e)
    .bind(ctx.chf)
    .bind(e)
    .bind(ctx.produit)
    .execute(&pool)
    .await
    .unwrap();
    ctx.proposee_et_acceptee(t, "rule").await;
}

/// AC-18 — des frais passés à la main avec l'identifiant du paiement ne sont
/// pas réécrits, compte de frais réglé ou non.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_frais_a_la_main_jamais_reecrits(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let t = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-3.20",
            "2020-03-10",
            GENERAL,
            Some("0TESTVENTE230218:FEE"),
        )
        .await;
    let ancienne = proposition(&ctx.revue().await, t);
    assert_eq!(ancienne["type"], "fee", "{ancienne}");
    let e = ctx
        .a_la_main(
            "2020-03-10",
            "Frais · TXN 0TESTVENTE230218",
            ctx.frais_chf,
            ctx.chf,
            "3.20",
        )
        .await;
    ctx.retenue_par(t, e, ancienne).await;
    let reglages = "UPDATE bank_accounts SET fee_account_id = ? WHERE id = ?";
    for compte in [None, Some(ctx.frais_chf)] {
        sqlx::query(reglages)
            .bind(compte)
            .bind(ctx.ba_chf)
            .execute(&pool)
            .await
            .unwrap();
        let revue = ctx.revue().await;
        assert_eq!(deja_comptabilisee(&revue, t), Some(json!(e)), "{revue}");
    }
    ctx.rattachee(t, e).await;
    assert_eq!(ctx.mouvement(ctx.frais_chf).await.0, dec!(3.20));
}

/// AC-19 — la vente et ses frais ne se bloquent jamais, même à valeur égale :
/// (a) l'écriture de la vente seule ; (b) celle des frais seule ; (c) les deux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_la_vente_et_ses_frais_ne_se_bloquent_pas(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.regle_2302(ctx.produit).await;
    let mut rang = 0;
    for (brut, frais) in [("100.00", "3.20"), ("5.00", "5.00")] {
        for (cas, vente_passee, frais_passes) in
            [("a", true, false), ("b", false, true), ("c", true, true)]
        {
            rang += 1;
            let id = format!("0TESTPAIRE23020{rang}");
            let v = ctx
                .transaction_sur(
                    ctx.ba_chf,
                    brut,
                    &format!("2020-03-0{rang}"),
                    GENERAL,
                    Some(&id),
                )
                .await;
            let f = ctx
                .transaction_sur(
                    ctx.ba_chf,
                    &format!("-{frais}"),
                    &format!("2020-03-1{rang}"),
                    GENERAL,
                    Some(&format!("{id}:FEE")),
                )
                .await;
            let mut ecriture_vente = None;
            let mut ecriture_frais = None;
            if vente_passee {
                ecriture_vente = Some(
                    ctx.vente(
                        "2020-03-10",
                        &format!("Commande · TXN {id}"),
                        ctx.chf,
                        brut,
                        None,
                    )
                    .await,
                );
            }
            if frais_passes {
                ecriture_frais = Some(
                    ctx.a_la_main(
                        "2020-03-10",
                        &format!("Frais · TXN {id}"),
                        ctx.frais_chf,
                        ctx.chf,
                        frais,
                    )
                    .await,
                );
            }
            let revue = ctx.revue().await;
            for (t, e, genre) in [(v, ecriture_vente, "rule"), (f, ecriture_frais, "fee")] {
                let lu = deja_comptabilisee(&revue, t);
                assert_eq!(lu, e.map(|e| json!(e)), "{brut}/{frais} cas {cas} {genre}");
                match e {
                    Some(e) => ctx.rattachee(t, e).await,
                    None => {
                        ctx.proposee_et_acceptee(t, genre).await;
                    }
                }
            }
        }
    }
}

/// AC-20 — un paiement **sortant** et ses frais de même montant et de même
/// signe : l'écriture du paiement retient les deux lignes jusqu'à son
/// rattachement ; les frais se proposent ensuite.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_paiement_sortant_et_frais_du_meme_montant(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.regle_2302(ctx.charge).await;
    let id = "0TESTACHAT230220";
    let paiement = ctx
        .transaction_sur(ctx.ba_chf, "-50.00", "2020-03-05", GENERAL, Some(id))
        .await;
    let frais = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-50.00",
            "2020-03-06",
            GENERAL,
            Some(&format!("{id}:FEE")),
        )
        .await;
    let e = ctx
        .a_la_main(
            "2020-03-05",
            &format!("Achat · TXN {id}"),
            ctx.charge,
            ctx.chf,
            "50.00",
        )
        .await;
    let revue = ctx.revue().await;
    assert_eq!(
        deja_comptabilisee(&revue, paiement),
        Some(json!(e)),
        "{revue}"
    );
    assert_eq!(deja_comptabilisee(&revue, frais), Some(json!(e)), "{revue}");
    ctx.rattachee(paiement, e).await;
    ctx.proposee_et_acceptee(frais, "fee").await;
}

/// `n` paiements de 10 EUR, et 600 ventes de 10 EUR non rattachées : la vente
/// `i` nomme `<prefixe><i>`.
async fn semer_2302(ctx: &Ctx, n: usize, prefixe: &str) -> Vec<i64> {
    let c = ctx.seeded.company_id;
    let import = ctx
        .count(&format!(
            "SELECT MIN(id) FROM bank_imports WHERE bank_account_id = {}",
            ctx.ba_eur
        ))
        .await;
    let mut ids = Vec::new();
    let mut tx = ctx.pool.begin().await.unwrap();
    for i in 0..600 {
        if i < n {
            ids.push(
                sqlx::query(
                    "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, \
                     booking_date, amount, currency, details, transaction_id, provider_type, \
                     counterparty_name) VALUES (?, ?, ?, '2020-03-01', 10.00, 'EUR', '', ?, \
                     'General Payment', 'PayPal')",
                )
                .bind(c)
                .bind(import)
                .bind(ctx.ba_eur)
                .bind(format!("0PERF{i:012}"))
                .execute(&mut *tx)
                .await
                .unwrap()
                .last_insert_id() as i64,
            );
        }
        let e = sqlx::query(
            "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
             journal, description) VALUES (?, ?, ?, '2020-03-01', 'Ventes', ?)",
        )
        .bind(c)
        .bind(ctx.seeded.fiscal_year_id)
        .bind(100_000 + i as i64)
        .bind(format!("Vente TXN {prefixe}{i:012}"))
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
    ids
}

/// AC-14 — la revue de 600 paiements que nomment 600 ventes non rattachées, du
/// même montant : pas de produit cartésien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_cout_de_la_revue_600_ventes_non_rattachees(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.regle_2302(ctx.produit).await;
    let ids = semer_2302(&ctx, 600, "0PERF").await;
    let debut = std::time::Instant::now();
    let revue = ctx.revue().await;
    let duree = debut.elapsed();
    eprintln!("#2302, revue de 600 paiements et 600 ventes non rattachées : {duree:?}");
    for t in ids {
        assert!(deja_comptabilisee(&revue, t).is_some(), "{t}");
    }
    assert!(duree < std::time::Duration::from_secs(10), "{duree:?}");
}

/// AC-14 — l'acceptation d'un lot de 500 règles du même montant, face à 600
/// ventes non rattachées qui nomment d'autres transactions.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2302_cout_de_l_acceptation_de_500_regles(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let regle = ctx.regle_2302(ctx.produit).await;
    let ids = semer_2302(&ctx, 500, "0AUTR").await;
    let lot: Vec<Value> = ids
        .iter()
        .map(|t| {
            json!({
                "type": "rule",
                "bankTransactionId": t,
                "ruleId": regle,
                "counterpartyAccountId": ctx.produit,
            })
        })
        .collect();
    let debut = std::time::Instant::now();
    let (s, b) = ctx.accepter(lot).await;
    let duree = debut.elapsed();
    eprintln!("#2302, acceptation de 500 règles face à 600 ventes : {duree:?}");
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 500);
    // Mesuré : 5 à 6 s sur un poste rapide, 29 à 42 s sur un processeur de
    // serveur ancien. 60 s laissent passer le second, et arrêtent une lecture dix
    // fois plus lente (66 s sur le poste rapide, sans le filtre SQL).
    assert!(duree < std::time::Duration::from_secs(60), "{duree:?}");
}

// ============================================================
// Verrous de l'acceptation : la contrepartie bancaire (#1851), l'unicité de la
// vente et du partenaire (#1477)
// ============================================================

impl Ctx {
    /// Lance `POST /paypal/accept` dans une tâche à part.
    fn lancer(&self, propositions: Vec<Value>) -> tokio::task::JoinHandle<(u16, Value)> {
        let app = self.app.clone();
        let jwt = self.jwt.clone();
        tokio::spawn(async move {
            let resp = app
                .client
                .post(format!("{}/api/v1/paypal/accept", app.base_url))
                .bearer_auth(jwt)
                .json(&json!({ "account": PAYPAL, "proposals": propositions }))
                .send()
                .await
                .unwrap();
            let status = resp.status().as_u16();
            (status, resp.json::<Value>().await.unwrap_or(Value::Null))
        })
    }

    /// `POST /reconciliation/manual` de la transaction `tx` du compte bancaire
    /// `ba`, en tâche.
    fn lancer_manuel(
        &self,
        ba: i64,
        tx: i64,
        contrepartie: i64,
    ) -> tokio::task::JoinHandle<(u16, Value)> {
        let (app, jwt) = (self.app.clone(), self.jwt.clone());
        let corps = json!({
            "bankAccountId": ba,
            "bankTransactionId": tx,
            "counterpartyAccountId": contrepartie,
        });
        tokio::spawn(async move {
            let resp = app
                .client
                .post(format!("{}/api/v1/reconciliation/manual", app.base_url))
                .bearer_auth(jwt)
                .json(&corps)
                .send()
                .await
                .unwrap();
            let status = resp.status().as_u16();
            (status, resp.json::<Value>().await.unwrap_or(Value::Null))
        })
    }

    /// Un geste générique sur la réception de la banque pendant que l'acceptation
    /// de `v` (transaction `t`) attend : il tient le verrou nommé du compte de la
    /// banque, rattache la réception `depot` à `ecriture`, **commite**, puis rend
    /// le verrou. L'acceptation, vue en attente sur ce verrou, doit voir
    /// l'écriture et refuser. Sans le verrou de la contrepartie, elle n'attend
    /// pas et passe une seconde écriture.
    async fn reception_pendant_l_acceptation(&self, v: Value, t: i64, depot: i64, ecriture: i64) {
        let ba = self.ba_banque().await;
        let avant = self.ecritures().await;
        let mut tenue = self.pool.acquire().await.unwrap();
        let base: String = sqlx::query_scalar("SELECT DATABASE()")
            .fetch_one(&mut *tenue)
            .await
            .unwrap();
        let verrou = format!("reconcile:{base}:{}:{ba}", self.seeded.company_id);
        let pris: Option<i32> = sqlx::query_scalar("SELECT GET_LOCK(?, 0)")
            .bind(&verrou)
            .fetch_one(&mut *tenue)
            .await
            .unwrap();
        assert_eq!(pris, Some(1));
        let route = self.lancer(vec![v]);
        let vu =
            attendre_une_requete_en_cours(&self.pool, &["GET_LOCK"], || route.is_finished()).await;
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "START TRANSACTION; \
             UPDATE bank_transactions SET status = 'reconciled', matched_entry_id = {ecriture} \
             WHERE id = {depot}; \
             COMMIT; DO RELEASE_LOCK('{verrou}')"
        )))
        .execute(&mut *tenue)
        .await
        .unwrap();
        let (s, b) = route.await.unwrap();
        assert!(
            vu,
            "⛔ l'acceptation n'a pas attendu le compte de la contrepartie : {s} {b}"
        );
        assert_eq!(s, 200, "{b}");
        assert_eq!(b["accepted"], json!([]), "⛔ seconde écriture : {b}");
        assert_eq!(
            b["failed"],
            json!([{
                "bankTransactionId": t,
                "errorCode": "PROVIDER_TRANSACTION_ALREADY_POSTED",
                "details": { "journalEntryId": ecriture },
            }]),
            "{b}"
        );
        assert_eq!(self.ecritures().await, avant);
        assert_eq!(self.etat(t).await, ("pending".into(), None));
    }
}

/// #1851 — un retrait et la réception de la banque écrite au même moment : une
/// seule écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1851_retrait_et_reception_en_meme_temps_une_seule_ecriture(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let v = proposition(&ctx.revue().await, retrait);
    assert_eq!(v["counterpartyAccountId"], ctx.banque, "{v}");
    let depot = ctx
        .autre_cote(ctx.ba_banque().await, "1000.00", "2020-02-28")
        .await;
    let ecriture = ctx
        .a_la_main(
            "2020-02-28",
            "Virement reçu",
            ctx.banque,
            ctx.chf,
            "1000.00",
        )
        .await;
    ctx.reception_pendant_l_acceptation(v, retrait, depot, ecriture)
        .await;
}

/// #1851 — de même pour une règle dont la contrepartie est le compte du plan
/// d'une banque.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1851_regle_vers_une_banque_et_reception_en_meme_temps(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.regle_2302(ctx.banque).await;
    let t = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-321.00",
            "2020-03-05",
            Some("General Payment"),
            Some("0TEST0000000185100"),
        )
        .await;
    let v = proposition(&ctx.revue().await, t);
    assert_eq!(v["type"], "rule", "{v}");
    assert_eq!(v["counterpartyAccountId"], ctx.banque, "{v}");
    let depot = ctx
        .autre_cote(ctx.ba_banque().await, "321.00", "2020-03-05")
        .await;
    let ecriture = ctx
        .a_la_main("2020-03-05", "Virement reçu", ctx.banque, ctx.chf, "321.00")
        .await;
    ctx.reception_pendant_l_acceptation(v, t, depot, ecriture)
        .await;
}

/// #1851 — un compte bancaire lié à la contrepartie **après** le pré-vol n'est
/// pas verrouillé : la proposition est périmée, rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1851_banque_liee_a_la_contrepartie_apres_le_prevol(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let prepared = provider_accept::prepare_accept(
        &ctx.pool,
        &utilisateur(&ctx),
        &paypal::SPEC,
        provider_accept::AcceptBody {
            account: PAYPAL.to_string(),
            proposals: vec![Proposal::Withdrawal {
                bank_transaction_id: retrait,
                counterparty_account_id: Some(ctx.banque),
            }],
        },
        &[],
    )
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Banque B', 'CH5604835012345678009', FALSE, ?)",
    )
    .bind(ctx.seeded.company_id)
    .bind(ctx.banque)
    .execute(&pool)
    .await
    .unwrap();
    let avant = ctx.ecritures().await;
    let outcome = provider_accept::accept_once(&ctx.pool, &paypal::SPEC, &prepared)
        .await
        .unwrap();
    let b = serde_json::to_value(prepared.finish(outcome)).unwrap();
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(
        b["failed"][0]["details"]["reason"], "provider_settings_changed",
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant);
}

/// #1477 — une seconde vente de même identifiant, passée après la revue, périme
/// le rattachement (la revue la dirait `ambiguous_sale`) ; une vente qui ne
/// compte pas (contre-passée) ne le périme pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1477_seconde_vente_apres_la_revue_perime_le_rattachement(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ventes = ctx.ventes().await;
    let tx_6f = ctx.tx("0TEST00000000006F").await;
    let v = proposition(&ctx.revue().await, tx_6f);
    assert_eq!(v["type"], "link_entry", "{v}");
    let seconde = ctx
        .vente(
            "2020-02-15",
            "Commande 1002 bis TXN 0TEST00000000006F",
            ctx.chf,
            "10.00",
            None,
        )
        .await;
    let (s, b) = ctx.accepter(vec![v.clone()]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "⛔ vente ambiguë : {b}");
    assert_eq!(
        b["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE",
        "{b}"
    );
    assert_eq!(b["failed"][0]["details"]["reason"], "entry_changed", "{b}");
    assert_eq!(ctx.etat(tx_6f).await, ("pending".into(), None));

    // La seconde contre-passée : une seule vente porte l'identifiant.
    sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description, reverses_entry_id) \
         SELECT company_id, fiscal_year_id, 999998, entry_date, journal, description, id \
         FROM journal_entries WHERE id = ?",
    )
    .bind(seconde)
    .execute(&pool)
    .await
    .unwrap();
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    assert_eq!(
        ctx.etat(tx_6f).await,
        ("reconciled".into(), Some(ventes["6F"]))
    );
}

/// #1477 — un second partenaire possible, arrivé après la revue, périme la
/// conversion ; hors de l'exercice revu, il ne compte pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1477_second_partenaire_apres_la_revue_perime_la_conversion(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (s, b) = ctx.importer(&fichier_conversion_chf()).await;
    assert_eq!(s, 201, "{b}");
    let chf = ctx.tx("0TESTCONVCHF00001").await;
    let v = proposition(&ctx.revue().await, chf);
    assert_eq!(v["type"], "conversion", "{v}");
    let intrus = ctx
        .transaction_en(
            "EUR",
            ctx.ba_eur,
            "50.00",
            "2020-03-14",
            Some("User Initiated Currency Conversion"),
            Some("0TESTCONVEUR00002"),
        )
        .await;
    sqlx::query("UPDATE bank_transactions SET end_to_end_id = '0TESTCONVEUR00001' WHERE id = ?")
        .bind(intrus)
        .execute(&pool)
        .await
        .unwrap();
    let avant = ctx.ecritures().await;
    let (s, b) = ctx.accepter(vec![v.clone()]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "⛔ paire ambiguë : {b}");
    assert_eq!(
        b["failed"][0]["errorCode"], "PROVIDER_PROPOSAL_STALE",
        "{b}"
    );
    assert_eq!(
        b["failed"][0]["details"]["reason"], "conversion_pair_changed",
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant);

    // Hors de l'exercice revu, l'intrus ne compte pas : la revue propose la
    // paire, l'acceptation l'écrit.
    sqlx::query("UPDATE bank_transactions SET booking_date = '1999-03-14' WHERE id = ?")
        .bind(intrus)
        .execute(&pool)
        .await
        .unwrap();
    assert!(proposee(&ctx.revue().await, chf));
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

/// #1570 — compte de 120 caractères et type de 64 : l'identifiant survit entier
/// au plafond du libellé, et l'écriture passée est toujours reconnue après
/// l'annulation du rapprochement (jamais de seconde écriture).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1570_libelle_au_plafond_l_ecriture_reste_reconnue(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.regle_2302(ctx.banque).await;
    let long = "c".repeat(120);
    sqlx::query("UPDATE bank_accounts SET provider_account = ? WHERE provider = 'paypal'")
        .bind(&long)
        .execute(&pool)
        .await
        .unwrap();
    let id = "0TEST000000001570A";
    let t = ctx
        .transaction_sur(
            ctx.ba_chf,
            "-157.00",
            "2020-03-05",
            Some(&"T".repeat(64)),
            Some(id),
        )
        .await;
    let v = proposition(&ctx.revue_de(&long).await, t);
    assert_eq!(v["type"], "rule", "{v}");
    let corps = json!({ "account": long, "proposals": [v] });
    let (s, b) = ctx.post("/api/v1/paypal/accept", corps.clone()).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let ecriture = ctx.etat(t).await.1.unwrap();
    let libelle: String =
        sqlx::query_scalar("SELECT description FROM journal_entries WHERE id = ?")
            .bind(ecriture)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(libelle.chars().count(), 200, "{libelle}");
    assert!(libelle.ends_with(&format!("… · TXN {id}")), "{libelle}");

    // L'autre côté tient l'écriture ; le côté PayPal est détaché.
    let depot = ctx
        .autre_cote(ctx.ba_banque().await, "157.00", "2020-03-05")
        .await;
    ctx.rattachee(depot, ecriture).await;
    let (s, b) = ctx.annuler(t).await;
    assert_eq!(s, 200, "{b}");
    let avant = ctx.ecritures().await;
    let (s, b) = ctx.post("/api/v1/paypal/accept", corps).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"][0]["errorCode"], "PROVIDER_TRANSACTION_ALREADY_POSTED",
        "⛔ seconde écriture : {b}"
    );
    assert_eq!(b["failed"][0]["details"]["journalEntryId"], ecriture, "{b}");
    assert_eq!(ctx.ecritures().await, avant);
}

// ============================================================
// Verrous rendus après le commit, rejeu et coût (relecture du lot)
// ============================================================

/// L'acceptation d'une règle vers une banque passe **la première** ; `POST
/// /reconciliation/manual` sur la réception, vu en attente du verrou du compte
/// de la banque avant le commit, doit voir l'écriture commitée et refuser. Un
/// verrou rendu avant le commit réveille l'autre route trop tôt : elle lit une
/// base sans l'écriture et en passe une seconde. Plusieurs manches : sans le
/// correctif, l'issue de chacune dépend de l'ordonnancement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn m1_acceptation_d_abord_le_rapprochement_manuel_voit_l_ecriture(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    // Une banque d'identifiant plus grand que les soldes PayPal : son verrou est
    // rendu le premier.
    let ledger = compte(&pool, ctx.seeded.company_id, "1029", "Asset", None).await;
    let banque = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Banque B', 'CH5604835012345678009', FALSE, ?)",
    )
    .bind(ctx.seeded.company_id)
    .bind(ledger)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    ctx.regle_2302(ledger).await;
    let mut secondes = Vec::new();
    for i in 0..6 {
        let montant = format!("{}.00", 400 + i);
        let t = ctx
            .transaction_sur(
                ctx.ba_chf,
                &format!("-{montant}"),
                "2020-03-05",
                GENERAL,
                Some(&format!("0TESTMANCHE00000{i}")),
            )
            .await;
        let v = proposition(&ctx.revue().await, t);
        assert_eq!(v["counterpartyAccountId"], ledger, "{v}");
        let depot = ctx.autre_cote(banque, &montant, "2020-03-05").await;

        // L'acceptation écrit, puis attend la ligne de la banque : dernier acte
        // avant son commit.
        let mut tenue = pool.begin().await.unwrap();
        sqlx::query("SELECT id FROM bank_accounts WHERE id = ? FOR UPDATE")
            .bind(banque)
            .fetch_all(&mut *tenue)
            .await
            .unwrap();
        let acceptation = ctx.lancer(vec![v]);
        assert!(
            attendre_une_requete_en_cours(&pool, &["bank_accounts", "LOCK IN SHARE MODE"], || {
                acceptation.is_finished()
            })
            .await,
            "l'acceptation devait attendre la ligne de la banque"
        );
        let manuel = ctx.lancer_manuel(banque, depot, ctx.produit);
        assert!(
            attendre_une_requete_en_cours(&pool, &["GET_LOCK"], || manuel.is_finished()).await,
            "le rapprochement manuel devait attendre le verrou du compte"
        );
        tenue.commit().await.unwrap();
        let (sa, a) = acceptation.await.unwrap();
        assert_eq!((sa, a["failed"].clone()), (200, json!([])), "{a}");
        let (sm, m) = manuel.await.unwrap();
        if sm == 200 {
            secondes.push((i, a, m));
        } else {
            assert_eq!(
                (sm, m["error"]["code"].as_str()),
                (409, Some("RECONCILIATION_ALREADY_POSTED_BY_PROVIDER")),
                "{m}"
            );
        }
    }
    assert!(
        secondes.is_empty(),
        "⛔ {} seconde(s) écriture(s) sur 6 : {secondes:?}",
        secondes.len()
    );
}

/// L'autre sens : `POST /reconciliation/manual` sur la réception passe **le
/// premier** ; l'acceptation, vue en attente du verrou du compte de la banque,
/// doit voir l'écriture commitée et refuser. Le geste manuel est retenu par la
/// ligne de l'exercice, qu'il demande en écrivant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn m1_rapprochement_manuel_d_abord_l_acceptation_voit_l_ecriture(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let banque = ctx.ba_banque().await;
    ctx.regle_2302(ctx.banque).await;
    let mut secondes = Vec::new();
    for i in 0..6 {
        let montant = format!("{}.00", 500 + i);
        let t = ctx
            .transaction_sur(
                ctx.ba_chf,
                &format!("-{montant}"),
                "2020-03-05",
                GENERAL,
                Some(&format!("0TESTINVERSE0000{i}")),
            )
            .await;
        let v = proposition(&ctx.revue().await, t);
        assert_eq!(v["counterpartyAccountId"], ctx.banque, "{v}");
        let depot = ctx.autre_cote(banque, &montant, "2020-03-05").await;

        let mut tenue = pool.begin().await.unwrap();
        sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
            .bind(ctx.seeded.fiscal_year_id)
            .fetch_all(&mut *tenue)
            .await
            .unwrap();
        let manuel = ctx.lancer_manuel(banque, depot, ctx.chf);
        assert!(
            attendre_une_requete_en_cours(&pool, &["fiscal_years"], || manuel.is_finished()).await,
            "le rapprochement manuel devait attendre l'exercice"
        );
        let acceptation = ctx.lancer(vec![v]);
        assert!(
            attendre_une_requete_en_cours(&pool, &["GET_LOCK"], || acceptation.is_finished()).await,
            "l'acceptation devait attendre le verrou du compte"
        );
        tenue.commit().await.unwrap();
        let (sm, m) = manuel.await.unwrap();
        assert_eq!(sm, 200, "{m}");
        let (sa, a) = acceptation.await.unwrap();
        assert_eq!(sa, 200, "{a}");
        if a["accepted"] != json!([]) {
            secondes.push((i, a, m));
        } else {
            assert_eq!(
                a["failed"][0]["errorCode"], "PROVIDER_TRANSACTION_ALREADY_POSTED",
                "{a}"
            );
        }
    }
    assert!(
        secondes.is_empty(),
        "⛔ {} seconde(s) écriture(s) sur 6 : {secondes:?}",
        secondes.len()
    );
}

/// L'acceptation, qui tient l'exercice, demande en dernier la ligne de la
/// banque ; un règlement la tient et demande l'exercice : interblocage, rejoué.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue_ligne_de_la_banque(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let id = ctx.tx("0TEST00000000007G").await;
    let avant = ctx.ecritures().await;
    rejeu(
        &ctx,
        json!({ "type": "withdrawal", "bankTransactionId": id, "counterpartyAccountId": ctx.banque }),
        (
            "SELECT id FROM bank_accounts WHERE id = ? FOR UPDATE",
            ctx.ba_banque().await,
        ),
        &["bank_accounts", "LOCK IN SHARE MODE"],
        (
            "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE",
            ctx.seeded.fiscal_year_id,
        ),
    )
    .await;
    assert_eq!(ctx.ecritures().await, avant + 1, "une seule écriture");
}

/// #1541 — un compte du lot change pendant **chacune** des trois tentatives :
/// `409 OPTIMISTIC_LOCK_CONFLICT` pour toute la requête, rien d'écrit, et les
/// verrous nommés sont rendus (la même proposition passe ensuite).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1541_trois_tentatives_epuisees(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let retrait = ctx.tx("0TEST00000000007G").await;
    let seconde = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Banque B', 'CH5604835012345678009', FALSE, ?)",
    )
    .bind(ctx.seeded.company_id)
    .bind(ctx.banque)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let v = json!({ "type": "withdrawal", "bankTransactionId": retrait, "counterpartyAccountId": ctx.banque });
    let avant = ctx.ecritures().await;
    let barriere = |n: u8| {
        let pool = pool.clone();
        let exercice = ctx.seeded.fiscal_year_id;
        async move {
            let mut tx = pool.begin().await.unwrap();
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "SELECT /* barriere-{n} */ id FROM fiscal_years WHERE id = ? FOR UPDATE"
            )))
            .bind(exercice)
            .fetch_all(&mut *tx)
            .await
            .unwrap();
            tx
        }
    };
    let mut tenue = barriere(1).await;
    let route = ctx.lancer(vec![v.clone()]);
    for tentative in 1..=3u8 {
        // La tentative a lu les comptes et attend l'exercice.
        assert!(
            attendre_une_requete_en_cours(&pool, &["fiscal_years", "FOR UPDATE"], || route
                .is_finished())
            .await,
            "tentative {tentative} : l'acceptation devait attendre l'exercice"
        );
        sqlx::query("UPDATE bank_accounts SET archived = NOT archived WHERE id = ?")
            .bind(seconde)
            .execute(&pool)
            .await
            .unwrap();
        if tentative == 3 {
            tenue.commit().await.unwrap();
            break;
        }
        // La barrière suivante prend la file derrière la tentative en cours.
        let motif = format!("barriere-{}", tentative + 1);
        let suivante = tokio::spawn(barriere(tentative + 1));
        assert!(
            attendre_une_requete_en_cours(&pool, &[&motif], || suivante.is_finished()).await,
            "{motif} devait attendre"
        );
        tenue.commit().await.unwrap();
        tenue = suivante.await.unwrap();
    }
    let (s, b) = route.await.unwrap();
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (409, Some("OPTIMISTIC_LOCK_CONFLICT")),
        "{b}"
    );
    assert_eq!(ctx.ecritures().await, avant, "rien d'écrit");
    assert_eq!(ctx.etat(retrait).await, ("pending".into(), None));
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

/// #1477 — un partenaire possible **déjà comptabilisé** (une écriture le nomme)
/// ne rend pas la paire ambiguë : la revue l'écarte, l'acceptation aussi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1477_partenaire_deja_comptabilise_ne_compte_pas(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (s, b) = ctx.importer(&fichier_conversion_chf()).await;
    assert_eq!(s, 201, "{b}");
    let chf = ctx.tx("0TESTCONVCHF00001").await;
    let intrus = ctx
        .transaction_en(
            "EUR",
            ctx.ba_eur,
            "50.00",
            "2020-03-14",
            Some("User Initiated Currency Conversion"),
            Some("0TESTCONVEUR00002"),
        )
        .await;
    sqlx::query("UPDATE bank_transactions SET end_to_end_id = '0TESTCONVEUR00001' WHERE id = ?")
        .bind(intrus)
        .execute(&pool)
        .await
        .unwrap();
    assert!(!proposee(&ctx.revue().await, chf), "paire ambiguë");
    ctx.vente(
        "2020-03-14",
        "Conversion TXN 0TESTCONVEUR00002",
        ctx.eur,
        "47.50",
        Some(("50.00", "0.95")),
    )
    .await;
    let v = proposition(&ctx.revue().await, chf);
    assert_eq!(v["type"], "conversion", "{v}");
    let (s, b) = ctx.accepter(vec![v]).await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

/// #1477 — le coût du recompte des ventes : 500 rattachements dans un exercice
/// de 5 600 ventes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1477_cout_de_500_rattachements(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ids = semer_2302(&ctx, 500, "0PERF").await;
    sqlx::query(
        "UPDATE bank_transactions SET provider_type = 'Website Payment' \
         WHERE transaction_id LIKE '0PERF%'",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) SELECT ?, ?, 200000 + seq, '2020-03-01', 'Ventes', \
         CONCAT('Vente TXN 0GROS', LPAD(seq, 12, '0')) FROM seq_1_to_5000",
    )
    .bind(ctx.seeded.company_id)
    .bind(ctx.seeded.fiscal_year_id)
    .execute(&pool)
    .await
    .unwrap();
    for (compte, rang, debit, credit) in [(ctx.eur, 1, "9.50", "0"), (ctx.produit, 2, "0", "9.50")]
    {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
             amount_currency, exchange_rate, rate_source) \
             SELECT id, ?, {rang}, {debit}, {credit}, {} FROM journal_entries \
             WHERE entry_number > 200000",
            if rang == 1 {
                "10.00, 0.95, 'manual'"
            } else {
                "NULL, NULL, NULL"
            }
        )))
        .bind(compte)
        .execute(&pool)
        .await
        .unwrap();
    }
    let mut lot = Vec::new();
    for (i, t) in ids.iter().enumerate() {
        let e = ctx
            .count(&format!(
                "SELECT id FROM journal_entries WHERE entry_number = {}",
                100_000 + i
            ))
            .await;
        lot.push(json!({ "type": "link_entry", "bankTransactionId": t, "journalEntryId": e }));
    }
    let debut = std::time::Instant::now();
    let (s, b) = ctx.accepter(lot).await;
    let duree = debut.elapsed();
    eprintln!("#1477, 500 rattachements, 5 600 ventes : {duree:?}");
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    // Mesuré : 19 s avec une lecture des ventes par rattachement, 14 s avec une
    // seule pour le lot ; le reste est le coût, antérieur, du rattachement.
    assert!(duree < std::time::Duration::from_secs(40), "{duree:?}");
}
