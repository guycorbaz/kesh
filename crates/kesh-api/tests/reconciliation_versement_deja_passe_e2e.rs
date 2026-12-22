//! Tests E2E HTTP — la réception d'un versement de prestataire déjà
//! comptabilisée n'est pas écrite une seconde fois par la réconciliation
//! générique — Story 74-2 (#1596).
//!
//! Couvre les AC1 à AC7 et l'AC9 de la fiche
//! `74-2-versement-stripe-ecrit-une-fois.md` : le champ
//! `alreadyBooked.providerPostedCount`, le refus `409
//! RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` de `POST …/manual` et `…/split`,
//! le refus par proposition d'un lot `POST …/accept`, le remède
//! (`…/entry-candidates`, `…/link-entry`), les sondes positives (ce qui n'est
//! pas refusé), la course sous le verrou nommé du compte, et l'égalité de la
//! table du lot, de la lecture par page et de la lecture du dialogue.
//!
//! **Montage** : une banque ordinaire (1020), une épargne ordinaire (1030), un
//! compte Stripe (1026) et un compte PayPal (1025), créés ordinaires puis
//! convertis par SQL. Un **versement** : l'écriture *E* saisie au journal par
//! la route (débit de la banque, crédit du solde du prestataire), la
//! transaction du prestataire (montant opposé) rattachée à *E* par
//! `…/link-entry` — ouvert aux comptes de prestataire —, puis la réception *R*
//! de la banque, en attente. Les transactions sont posées par la fonction du
//! dépôt que la route d'import appelle.
//!
//! Pré-requis : MariaDB démarré.

use std::net::SocketAddr;
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::bank_transaction::BankTransactionStatus;
use kesh_db::entities::{
    BankImportSourceFormat, NewBankAccount, NewBankImport, NewBankTransaction,
};
use kesh_db::repositories::{bank_accounts, bank_imports, reconciliation, reconciliation_link};
use kesh_db::test_fixtures::{
    SeededCompany, disable_rounding_to_5_centimes, mark_onboarding_complete,
    seed_accounting_company,
};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

const IBAN_BANQUE: &str = "CH4431999123000889012";
const IBAN_PAYPAL: &str = "CH9300762011623852957";
const IBAN_STRIPE: &str = "CH5604835012345678009";
const IBAN_EPARGNE: &str = "CH3908704016075473007";

/// Le code du refus que la story pose.
const CODE: &str = "RECONCILIATION_ALREADY_POSTED_BY_PROVIDER";

// ============================================================
// Serveur et jetons (harnais recopié, choix C70)
// ============================================================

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

fn d(s: &str) -> NaiveDate {
    NaiveDate::from_str(s).unwrap()
}

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

/// L'empreinte de fichier d'un import (64 caractères hexadécimaux).
fn hash64(seed: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    seed.hash(&mut h);
    format!("{:0>64x}", h.finish())
}

async fn envoyer(
    client: &reqwest::Client,
    url: String,
    jeton: &str,
    methode: reqwest::Method,
    corps: Option<Value>,
) -> (u16, Value) {
    let mut r = client.request(methode, url).bearer_auth(jeton);
    if let Some(c) = corps {
        r = r.json(&c);
    }
    let resp = r.send().await.unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

// ============================================================
// Contexte et montage
// ============================================================

struct Ctx {
    pool: MySqlPool,
    app: TestApp,
    jwt: String,
    seeded: SeededCompany,
    banque: i64,
    banque_ledger: i64,
    epargne: i64,
    epargne_ledger: i64,
    stripe: i64,
    stripe_ledger: i64,
    paypal: i64,
    paypal_ledger: i64,
    frais: i64,
    regle: i64,
}

/// Un versement de prestataire : l'écriture, la transaction du prestataire
/// rapprochée d'elle, la réception de la banque en attente.
struct Versement {
    ecriture: i64,
    cote_prestataire: i64,
    reception: i64,
}

async fn compte_du_plan(
    pool: &MySqlPool,
    company: i64,
    numero: &str,
    nom: &str,
    genre: &str,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, ?, ?, ?, 1, 1) RETURNING id",
    )
    .bind(company)
    .bind(numero)
    .bind(nom)
    .bind(genre)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn monter(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    disable_rounding_to_5_centimes(pool, seeded.company_id)
        .await
        .expect("arrondi");
    let c = seeded.company_id;
    let banque_ledger = compte_du_plan(pool, c, "1020", "Banque", "Asset").await;
    let paypal_ledger = compte_du_plan(pool, c, "1025", "PayPal", "Asset").await;
    let stripe_ledger = compte_du_plan(pool, c, "1026", "Stripe", "Asset").await;
    let epargne_ledger = compte_du_plan(pool, c, "1030", "Épargne", "Asset").await;
    let frais = compte_du_plan(pool, c, "6900", "Frais divers", "Expense").await;
    let app = spawn_app(pool.clone()).await;
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", c);
    let mut ctx = Ctx {
        pool: pool.clone(),
        app,
        jwt,
        seeded,
        banque: 0,
        banque_ledger,
        epargne: 0,
        epargne_ledger,
        stripe: 0,
        stripe_ledger,
        paypal: 0,
        paypal_ledger,
        frais,
        regle: 0,
    };
    ctx.banque = ctx.compte_bancaire(IBAN_BANQUE, banque_ledger).await;
    ctx.epargne = ctx.compte_bancaire(IBAN_EPARGNE, epargne_ledger).await;
    ctx.stripe = ctx.compte_bancaire(IBAN_STRIPE, stripe_ledger).await;
    ctx.paypal = ctx.compte_bancaire(IBAN_PAYPAL, paypal_ledger).await;
    ctx.devenir_prestataire(ctx.stripe, "stripe").await;
    ctx.devenir_prestataire(ctx.paypal, "paypal").await;
    let (s, b) = ctx
        .post(
            "/api/v1/reconciliation/rules",
            json!({
                "label": "Payeuse",
                "matchType": "counterparty_contains",
                "matchValue": "payeuse",
                "counterpartyAccountId": ctx.seeded.accounts["4000"],
            }),
        )
        .await;
    assert_eq!(s, 201, "règle : {b}");
    ctx.regle = b["id"].as_i64().unwrap();
    ctx
}

impl Ctx {
    fn company_id(&self) -> i64 {
        self.seeded.company_id
    }

    fn url(&self, chemin: &str) -> String {
        format!("{}{}", self.app.base_url, chemin)
    }

    async fn post(&self, chemin: &str, corps: Value) -> (u16, Value) {
        envoyer(
            &self.app.client,
            self.url(chemin),
            &self.jwt,
            reqwest::Method::POST,
            Some(corps),
        )
        .await
    }

    async fn get(&self, chemin: &str) -> (u16, Value) {
        envoyer(
            &self.app.client,
            self.url(chemin),
            &self.jwt,
            reqwest::Method::GET,
            None,
        )
        .await
    }

    /// La requête lancée **en tâche** (la course de l'AC7).
    fn lancer(&self, chemin: &str, corps: Value) -> tokio::task::JoinHandle<(u16, Value)> {
        let client = self.app.client.clone();
        let url = self.url(chemin);
        let jeton = self.jwt.clone();
        tokio::spawn(async move {
            envoyer(&client, url, &jeton, reqwest::Method::POST, Some(corps)).await
        })
    }

    async fn compte_bancaire(&self, iban: &str, ledger: i64) -> i64 {
        let id = bank_accounts::create(
            &self.pool,
            NewBankAccount {
                company_id: self.company_id(),
                bank_name: "UBS".into(),
                iban: iban.into(),
                qr_iban: None,
                is_primary: false,
            },
        )
        .await
        .unwrap()
        .id;
        sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
            .bind(ledger)
            .bind(id)
            .execute(&self.pool)
            .await
            .unwrap();
        id
    }

    async fn devenir_prestataire(&self, bank: i64, prestataire: &str) {
        sqlx::query("UPDATE bank_accounts SET provider = ?, provider_account = ? WHERE id = ?")
            .bind(prestataire)
            .bind(format!("{prestataire} {bank}"))
            .bind(bank)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    /// Une transaction `pending` de `montant` CHF sur `bank`, datée `le`,
    /// contrepartie « Banque payeuse » (que la règle du montage reconnaît).
    async fn transaction(&self, bank: i64, montant: &str, le: &str) -> i64 {
        let jour = d(le);
        let cle = format!(
            "{bank}-{montant}-{le}-{}",
            Utc::now().timestamp_nanos_opt().unwrap()
        );
        let mut tx = self.pool.begin().await.unwrap();
        let (_, txs) = bank_imports::create_with_transactions(
            &mut tx,
            NewBankImport {
                company_id: self.company_id(),
                bank_account_id: bank,
                filename: "releve.xml".into(),
                file_hash: hash64(&cle),
                source_format: BankImportSourceFormat::Camt053V04,
                statement_id: Some(format!("V-{cle}")),
                period_from: jour,
                period_to: jour,
                opening_balance: None,
                closing_balance: None,
                transaction_count: 1,
                imported_by_user_id: self.seeded.admin_user_id,
            },
            vec![NewBankTransaction {
                company_id: self.company_id(),
                bank_account_id: bank,
                booking_date: jour,
                value_date: Some(jour),
                amount: dec(montant),
                currency: "CHF".into(),
                reference: None,
                details: "Virement".into(),
                end_to_end_id: None,
                transaction_id: None,
                counterparty_iban: None,
                counterparty_name: Some("Banque payeuse".into()),
                counterparty_email: None,
                provider_type: None,
            }],
        )
        .await
        .expect("import");
        tx.commit().await.unwrap();
        txs[0].id
    }

    /// Une écriture saisie au journal par la route : débit de `debit`, crédit
    /// de `credit`, `montant`, datée `le`.
    async fn ecriture(
        &self,
        libelle: &str,
        debit: i64,
        credit: i64,
        montant: &str,
        le: &str,
    ) -> i64 {
        let (s, b) = self
            .post(
                "/api/v1/journal-entries",
                json!({
                    "entryDate": le,
                    "journal": "Banque",
                    "description": libelle,
                    "lines": [
                        { "accountId": debit, "debit": montant, "credit": "0" },
                        { "accountId": credit, "debit": "0", "credit": montant },
                    ],
                }),
            )
            .await;
        assert_eq!(s, 201, "écriture : {b}");
        b["id"].as_i64().unwrap()
    }

    async fn rattacher(&self, tx: i64, entry: i64) -> (u16, Value) {
        self.post(
            &format!("/api/v1/reconciliation/transactions/{tx}/link-entry"),
            json!({ "journalEntryId": entry }),
        )
        .await
    }

    /// L'écriture d'un virement de `depuis` (compte bancaire, compte du plan)
    /// vers la banque, rapprochée de son côté `depuis` ; la réception de la
    /// banque en attente.
    async fn virement_vers_la_banque(
        &self,
        depuis: i64,
        depuis_ledger: i64,
        montant: &str,
        le: &str,
    ) -> Versement {
        let ecriture = self
            .ecriture(
                &format!("Versement {montant}"),
                self.banque_ledger,
                depuis_ledger,
                montant,
                le,
            )
            .await;
        let cote = self.transaction(depuis, &format!("-{montant}"), le).await;
        let (s, b) = self.rattacher(cote, ecriture).await;
        assert_eq!(s, 200, "rattachement du côté {depuis} : {b}");
        let reception = self.transaction(self.banque, montant, le).await;
        Versement {
            ecriture,
            cote_prestataire: cote,
            reception,
        }
    }

    async fn versement_stripe(&self, montant: &str) -> Versement {
        self.virement_vers_la_banque(self.stripe, self.stripe_ledger, montant, "2026-06-18")
            .await
    }

    /// La ligne de `tx` dans `GET …/proposals` de la banque.
    async fn proposition(&self, tx: i64) -> Option<Value> {
        let (s, b) = self
            .get(&format!(
                "/api/v1/reconciliation/proposals?bankAccountId={}",
                self.banque
            ))
            .await;
        assert_eq!(s, 200, "{b}");
        b["proposals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["bankTransactionId"] == tx)
            .cloned()
    }

    async fn deja(&self, tx: i64) -> Value {
        self.proposition(tx).await.expect("ligne absente")["alreadyBooked"].clone()
    }

    fn corps_manuel(&self, tx: i64) -> Value {
        json!({
            "bankAccountId": self.banque,
            "bankTransactionId": tx,
            "counterpartyAccountId": self.seeded.accounts["4000"],
            "description": "Encaissement",
        })
    }

    async fn manuel(&self, tx: i64) -> (u16, Value) {
        self.post("/api/v1/reconciliation/manual", self.corps_manuel(tx))
            .await
    }

    /// L'éclatement d'une transaction de 50.00.
    async fn eclater(&self, tx: i64) -> (u16, Value) {
        self.post(
            "/api/v1/reconciliation/split",
            json!({
                "bankAccountId": self.banque,
                "bankTransactionId": tx,
                "splits": self.lignes_eclatement(),
            }),
        )
        .await
    }

    fn lignes_eclatement(&self) -> Value {
        json!([
            { "counterpartyAccountId": self.frais, "amount": "20.00", "description": "Part A" },
            { "counterpartyAccountId": self.seeded.accounts["4000"], "amount": "30.00",
              "description": "Part B" }
        ])
    }

    fn regle_sur(&self, tx: i64) -> Value {
        json!({ "type": "rule", "bankTransactionId": tx, "ruleId": self.regle,
                "counterpartyAccountId": self.seeded.accounts["4000"] })
    }

    async fn accepter(&self, proposals: Value) -> (u16, Value) {
        self.post(
            "/api/v1/reconciliation/accept",
            json!({ "bankAccountId": self.banque, "proposals": proposals }),
        )
        .await
    }

    async fn etat(&self, tx: i64) -> (String, Option<i64>, i64) {
        sqlx::query_as(
            "SELECT status, matched_entry_id, version FROM bank_transactions WHERE id = ?",
        )
        .bind(tx)
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }

    /// « Rien d'écrit » : écritures, transactions rapprochées, traces d'audit.
    async fn empreinte(&self) -> Vec<i64> {
        let mut out = Vec::new();
        for sql in [
            "SELECT COUNT(*) FROM journal_entries",
            "SELECT COUNT(*) FROM bank_transactions WHERE status = 'reconciled'",
            "SELECT COUNT(*) FROM audit_log",
        ] {
            out.push(sqlx::query_scalar(sql).fetch_one(&self.pool).await.unwrap());
        }
        out
    }

    async fn ecritures(&self) -> i64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }
}

/// Le refus unitaire de la story, `details` compris.
fn assert_refus(status: u16, corps: &Value, tx: i64, ecriture: i64) {
    assert_eq!(status, 409, "{corps}");
    assert_eq!(corps["error"]["code"], CODE, "{corps}");
    assert_eq!(
        corps["error"]["details"],
        json!({ "bankTransactionId": tx, "journalEntryId": ecriture }),
        "{corps}"
    );
    assert!(
        corps["error"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("versement")),
        "message traduit : {corps}"
    );
}

/// Le refus d'une proposition d'un lot.
fn refus_du_lot(tx: i64, ecriture: i64) -> Value {
    json!({ "bankTransactionId": tx, "errorCode": CODE, "details": { "journalEntryId": ecriture } })
}

// ============================================================
// AC1, AC2, AC3, AC5 — le scénario, les deux routes unitaires, le remède
// ============================================================

/// AC1 — le champ ; AC2 — l'écriture manuelle refusée `409`, rien d'écrit, la
/// version de la réception inchangée ; AC3 — l'éclatement de même ; AC5 — le
/// remède : `…/entry-candidates` liste l'écriture du versement, `…/link-entry`
/// rattache la réception, qui quitte la page.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac1_ac2_ac3_ac5_reception_d_un_versement_stripe(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let v = ctx.versement_stripe("50.00").await;
    assert_eq!(
        ctx.deja(v.reception).await,
        json!({ "settlementCount": 0, "entryCount": 1, "matchedElsewhereCount": 1,
                "providerPostedCount": 1 })
    );
    let avant = ctx.empreinte().await;
    let etat = ctx.etat(v.reception).await;

    let (s, b) = ctx.manuel(v.reception).await;
    assert_refus(s, &b, v.reception, v.ecriture);
    let (s, b) = ctx.eclater(v.reception).await;
    assert_refus(s, &b, v.reception, v.ecriture);

    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    assert_eq!(
        ctx.etat(v.reception).await,
        etat,
        "réception intouchée, version comprise"
    );

    // AC5 — le remède.
    let (s, b) = ctx
        .get(&format!(
            "/api/v1/reconciliation/transactions/{}/entry-candidates",
            v.reception
        ))
        .await;
    assert_eq!(s, 200, "{b}");
    assert!(
        b.to_string()
            .contains(&format!("\"journalEntryId\":{}", v.ecriture)),
        "{b}"
    );
    let (s, b) = ctx.rattacher(v.reception, v.ecriture).await;
    assert_eq!(s, 200, "{b}");
    let (statut, lien, _) = ctx.etat(v.reception).await;
    assert_eq!((statut.as_str(), lien), ("reconciled", Some(v.ecriture)));
    assert!(
        ctx.proposition(v.reception).await.is_none(),
        "la ligne quitte la page"
    );
}

// ============================================================
// AC4 — le lot
// ============================================================

/// AC4 — un lot `rule` sur la réception et `rule` sur une autre transaction :
/// `200`, la seconde acceptée, la réception refusée par proposition ; une seule
/// écriture neuve. Puis `split`, `invoice` d'une facture **introuvable** (la
/// sonde de l'ordre : le code neuf, non `INVOICE_NOT_FOUND`) et un groupe de
/// factures : même refus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac4_lot_refus_par_proposition(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let v = ctx.versement_stripe("50.00").await;
    let autre = ctx.transaction(ctx.banque, "77.00", "2026-06-18").await;
    let avant = ctx.ecritures().await;
    let (s, b) = ctx
        .accepter(json!([ctx.regle_sur(v.reception), ctx.regle_sur(autre)]))
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"],
        json!([refus_du_lot(v.reception, v.ecriture)]),
        "{b}"
    );
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    assert_eq!(b["accepted"][0]["bankTransactionId"], autre, "{b}");
    assert_eq!(ctx.ecritures().await, avant + 1, "une seule écriture neuve");

    let avant = ctx.empreinte().await;
    for proposition in [
        json!({ "type": "split", "bankTransactionId": v.reception,
                "splits": ctx.lignes_eclatement() }),
        json!({ "type": "invoice", "bankTransactionId": v.reception, "invoiceId": 999_999_999 }),
        json!({ "type": "invoice_group", "bankTransactionId": v.reception,
                "invoiceIds": [999_999_998, 999_999_999] }),
    ] {
        let (s, b) = ctx.accepter(json!([proposition])).await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(b["accepted"], json!([]), "{b}");
        assert_eq!(
            b["failed"],
            json!([refus_du_lot(v.reception, v.ecriture)]),
            "{b}"
        );
    }
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
}

// ============================================================
// AC6 — ce qui n'est pas refusé
// ============================================================

/// AC6 — l'écriture manuelle passe, `providerPostedCount = 0`, quand : (a) le
/// virement vient d'un compte **ordinaire** (décision 34-4 inchangée) ; (b)
/// l'écriture est non rapprochée ; (c) l'écriture du versement est rapprochée
/// de ses deux côtés ; (d) elle est contre-passée ; (e) la réception diffère de
/// montant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac6_sondes_positives(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    // (a) virement depuis l'épargne.
    let a = ctx
        .virement_vers_la_banque(ctx.epargne, ctx.epargne_ledger, "61.00", "2026-06-18")
        .await;
    // (b) écriture non rapprochée.
    ctx.ecriture(
        "Recette",
        ctx.banque_ledger,
        ctx.frais,
        "62.00",
        "2026-06-17",
    )
    .await;
    let b_tx = ctx.transaction(ctx.banque, "62.00", "2026-06-18").await;
    // (c) rapprochée de ses deux côtés.
    let c = ctx.versement_stripe("63.00").await;
    let (s, corps) = ctx.rattacher(c.reception, c.ecriture).await;
    assert_eq!(s, 200, "{corps}");
    let c_tx = ctx.transaction(ctx.banque, "63.00", "2026-06-18").await;
    // (d) contre-passée : écriture, contre-passation, puis côté Stripe lié par SQL.
    let d_entry = ctx
        .ecriture(
            "Versement annulé",
            ctx.banque_ledger,
            ctx.stripe_ledger,
            "64.00",
            "2026-06-17",
        )
        .await;
    let (s, corps) = ctx
        .post(
            &format!("/api/v1/journal-entries/{d_entry}/reverse"),
            json!({}),
        )
        .await;
    assert_eq!(s, 201, "contre-passation : {corps}");
    let d_cote = ctx.transaction(ctx.stripe, "-64.00", "2026-06-18").await;
    sqlx::query(
        "UPDATE bank_transactions SET status = 'reconciled', matched_entry_id = ? WHERE id = ?",
    )
    .bind(d_entry)
    .bind(d_cote)
    .execute(&ctx.pool)
    .await
    .unwrap();
    let d_tx = ctx.transaction(ctx.banque, "64.00", "2026-06-18").await;
    // (e) autre montant.
    ctx.versement_stripe("65.00").await;
    let e_tx = ctx.transaction(ctx.banque, "66.00", "2026-06-18").await;

    // La sonde du montage : (a) est bien vue comme l'autre côté d'un virement.
    assert_eq!(ctx.deja(a.reception).await["matchedElsewhereCount"], 1);
    for tx in [a.reception, b_tx, c_tx, d_tx, e_tx] {
        let deja = ctx.deja(tx).await;
        assert_eq!(deja["providerPostedCount"], 0, "{tx} : {deja}");
        let (s, corps) = ctx.manuel(tx).await;
        assert_eq!(s, 200, "{tx} : {corps}");
    }
}

// ============================================================
// AC7 — la course, sous le verrou nommé du compte
// ============================================================

/// Attend (dix secondes au plus) qu'une autre connexion de la base exécute une
/// requête qui répond à `motif` (sonde `PROCESSLIST`, patron de la 74-1).
async fn requete_vue_en_attente(pool: &MySqlPool, motif: &str) -> bool {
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
            return true;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    false
}

/// Joue la course : (1) une connexion du test prend le verrou nommé de la
/// banque — nom recopié de `account_lock_name`
/// (`kesh-reconciliation/src/mutex.rs`, privée) : `reconcile:{base}:{société}:
/// {compte}` ; (2) la requête est lancée et vue **en attente du verrou** (son
/// pré-vol a lu un état sans rapprochement) ; (3) si `rapprocher`, la même
/// connexion rapproche le côté Stripe de l'écriture (autocommit) ; (4) elle
/// rend le verrou. Rend `(vue en attente, statut, corps)`.
async fn course(
    ctx: &Ctx,
    cote: i64,
    ecriture: i64,
    rapprocher: bool,
    chemin: &str,
    corps: Value,
) -> (bool, u16, Value) {
    let mut conn = ctx.pool.acquire().await.unwrap();
    let nom: String = sqlx::query_scalar("SELECT CONCAT('reconcile:', DATABASE(), ':', ?, ':', ?)")
        .bind(ctx.company_id())
        .bind(ctx.banque)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    let pris: i32 = sqlx::query_scalar("SELECT GET_LOCK(?, 5)")
        .bind(&nom)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    assert_eq!(pris, 1, "verrou du test");
    let requete = ctx.lancer(chemin, corps);
    let vue = requete_vue_en_attente(&ctx.pool, "%GET_LOCK%").await;
    if rapprocher {
        sqlx::query(
            "UPDATE bank_transactions SET status = 'reconciled', matched_entry_id = ?, \
             version = version + 1 WHERE id = ?",
        )
        .bind(ecriture)
        .bind(cote)
        .execute(&mut *conn)
        .await
        .unwrap();
    }
    let rendu: i32 = sqlx::query_scalar("SELECT RELEASE_LOCK(?)")
        .bind(&nom)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    assert_eq!(rendu, 1);
    let (s, b) = requete.await.expect("tâche de la requête");
    (vue, s, b)
}

/// Un versement dont l'écriture n'est **pas encore** rapprochée du côté
/// Stripe : `(écriture, côté Stripe, réception)`.
async fn versement_en_cours(ctx: &Ctx, montant: &str) -> (i64, i64, i64) {
    let ecriture = ctx
        .ecriture(
            "Versement",
            ctx.banque_ledger,
            ctx.stripe_ledger,
            montant,
            "2026-06-17",
        )
        .await;
    let cote = ctx
        .transaction(ctx.stripe, &format!("-{montant}"), "2026-06-18")
        .await;
    let reception = ctx.transaction(ctx.banque, montant, "2026-06-18").await;
    (ecriture, cote, reception)
}

/// AC7, écriture manuelle — le versement rapproché pendant que la requête
/// attend le verrou : refus `409`, rien d'écrit. Sonde : sans le rapprochement,
/// la même séquence écrit. Tue la garde déplacée au pré-vol.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_course_ecriture_manuelle(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (ecriture, cote, reception) = versement_en_cours(&ctx, "50.00").await;
    let avant = ctx.ecritures().await;
    let (vue, s, b) = course(
        &ctx,
        cote,
        ecriture,
        true,
        "/api/v1/reconciliation/manual",
        ctx.corps_manuel(reception),
    )
    .await;
    assert!(vue, "la requête a attendu le verrou");
    assert_refus(s, &b, reception, ecriture);
    assert_eq!(ctx.ecritures().await, avant, "rien d'écrit");

    // Sonde : sans rapprochement, la même séquence écrit.
    let (ecriture2, cote2, reception2) = versement_en_cours(&ctx, "51.00").await;
    let (vue, s, b) = course(
        &ctx,
        cote2,
        ecriture2,
        false,
        "/api/v1/reconciliation/manual",
        ctx.corps_manuel(reception2),
    )
    .await;
    assert!(vue);
    assert_eq!(s, 200, "{b}");
}

/// AC7, lot — même course pour `POST …/accept` (une proposition `rule`) : la
/// réception refusée dans `failed[]`. Tue la table du lot lue au pré-vol.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_course_lot(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (ecriture, cote, reception) = versement_en_cours(&ctx, "50.00").await;
    let corps = json!({ "bankAccountId": ctx.banque, "proposals": [ctx.regle_sur(reception)] });
    let (vue, s, b) = course(
        &ctx,
        cote,
        ecriture,
        true,
        "/api/v1/reconciliation/accept",
        corps,
    )
    .await;
    assert!(vue, "la requête a attendu le verrou");
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"],
        json!([refus_du_lot(reception, ecriture)]),
        "{b}"
    );
    assert_eq!(b["accepted"], json!([]), "{b}");

    let (ecriture2, cote2, reception2) = versement_en_cours(&ctx, "51.00").await;
    let corps = json!({ "bankAccountId": ctx.banque, "proposals": [ctx.regle_sur(reception2)] });
    let (vue, s, b) = course(
        &ctx,
        cote2,
        ecriture2,
        false,
        "/api/v1/reconciliation/accept",
        corps,
    )
    .await;
    assert!(vue);
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
}

// ============================================================
// AC9 — PayPal
// ============================================================

/// AC9 — la réception d'un retrait PayPal, dont l'écriture est rapprochée du
/// côté PayPal, est refusée de même : la règle est commune aux prestataires.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac9_retrait_paypal(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let v = ctx
        .virement_vers_la_banque(ctx.paypal, ctx.paypal_ledger, "50.00", "2026-06-18")
        .await;
    assert_eq!(ctx.deja(v.reception).await["providerPostedCount"], 1);
    let (s, b) = ctx.manuel(v.reception).await;
    assert_refus(s, &b, v.reception, v.ecriture);
    let (s, b) = ctx.accepter(json!([ctx.regle_sur(v.reception)])).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"],
        json!([refus_du_lot(v.reception, v.ecriture)]),
        "{b}"
    );
    assert_eq!(ctx.etat(v.cote_prestataire).await.1, Some(v.ecriture));
}

// ============================================================
// AC1, AC4 — les trois lectures disent la même chose
// ============================================================

/// AC1 et AC4 — pour chaque transaction d'un historique à 0, 1 et 2 écritures
/// de versement : la lecture par page (`provider_posted_count`) égale la
/// longueur de `find_posted_by_provider`, et la table du lot nomme sa
/// **première** écriture (la plus proche par date), absente quand il n'y en a
/// aucune.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac1_ac4_la_page_le_lot_et_le_dialogue_disent_la_meme_chose(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    // Deux versements de 70.00, écritures du 10 et du 20 juin.
    let mut ecritures = Vec::new();
    for le in ["2026-06-10", "2026-06-20"] {
        let e = ctx
            .ecriture(
                "Versement",
                ctx.banque_ledger,
                ctx.stripe_ledger,
                "70.00",
                le,
            )
            .await;
        let cote = ctx.transaction(ctx.stripe, "-70.00", le).await;
        let (s, b) = ctx.rattacher(cote, e).await;
        assert_eq!(s, 200, "{b}");
        ecritures.push(e);
    }
    let deux = ctx.transaction(ctx.banque, "70.00", "2026-06-18").await;
    let un = ctx.versement_stripe("71.00").await.reception;
    let aucun = ctx
        .virement_vers_la_banque(ctx.epargne, ctx.epargne_ledger, "72.00", "2026-06-18")
        .await
        .reception;
    let rien = ctx.transaction(ctx.banque, "73.00", "2026-06-18").await;

    let ids = [deux, un, aucun, rien];
    let relues = reconciliation::find_by_ids_for_account(&pool, ctx.company_id(), ctx.banque, &ids)
        .await
        .unwrap();
    let txs: Vec<_> = ids.iter().map(|id| relues[id].clone()).collect();
    assert!(
        txs.iter()
            .all(|t| t.status == BankTransactionStatus::Pending)
    );
    let mut conn = pool.acquire().await.unwrap();
    let lot = reconciliation_link::find_posted_by_provider_for_lot(
        &mut conn,
        ctx.company_id(),
        ctx.banque,
        &txs,
    )
    .await
    .unwrap();
    let page = reconciliation_link::count_already_booked_for_page(
        &pool,
        ctx.company_id(),
        ctx.banque,
        ctx.banque_ledger,
        "CHF",
        &txs,
        dec("0.05"),
    )
    .await
    .unwrap();
    let mut longueurs = Vec::new();
    for t in &txs {
        let dialogue = reconciliation_link::find_posted_by_provider(
            &pool,
            ctx.company_id(),
            t,
            ctx.banque_ledger,
            "CHF",
        )
        .await
        .unwrap();
        let n = page.get(&t.id).map_or(0, |c| c.provider_posted_count);
        assert_eq!(n, dialogue.len(), "page = dialogue pour {}", t.id);
        assert_eq!(
            lot.get(&t.id).copied(),
            dialogue.first().map(|e| e.journal_entry_id),
            "lot = première du dialogue pour {}",
            t.id
        );
        longueurs.push(dialogue.len());
    }
    assert_eq!(longueurs, [2, 1, 0, 0]);
    assert_eq!(
        lot.get(&deux),
        Some(&ecritures[1]),
        "la plus proche : le 20 juin"
    );
    // Le dialogue, lui, propose bien l'écriture du virement de l'épargne.
    assert_eq!(page[&aucun].matched_elsewhere_count, 1);
}
