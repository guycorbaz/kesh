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
    SeededCompany, attendre_des_requetes_en_cours_depuis, attendre_une_requete_en_cours,
    disable_rounding_to_5_centimes, mark_onboarding_complete, seed_accounting_company,
};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

const IBAN_BANQUE: &str = "CH4431999123000889012";
const IBAN_PAYPAL: &str = "CH9300762011623852957";
const IBAN_STRIPE: &str = "CH5604835012345678009";
const IBAN_AUTRE: &str = "CH5800791123000889012";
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

/// D'où part un geste, et où il écrit : le compte bancaire de la transaction,
/// les comptes du plan des deux parts d'un éclatement — la **seconde** est la
/// contrepartie d'un geste qui n'en a qu'une —, et la règle vers cette seconde.
#[derive(Debug, Clone, Copy)]
struct Cote {
    compte: i64,
    parts: [i64; 2],
    regle: i64,
}

impl Cote {
    fn corps_manuel(&self, tx: i64) -> Value {
        json!({
            "bankAccountId": self.compte,
            "bankTransactionId": tx,
            "counterpartyAccountId": self.parts[1],
            "description": "Encaissement",
        })
    }

    /// Les lignes de l'éclatement d'une transaction de 50.00.
    fn lignes_eclatement(&self) -> Value {
        json!([
            { "counterpartyAccountId": self.parts[0], "amount": "20.00", "description": "Part A" },
            { "counterpartyAccountId": self.parts[1], "amount": "30.00", "description": "Part B" }
        ])
    }

    fn regle_sur(&self, tx: i64) -> Value {
        json!({ "type": "rule", "bankTransactionId": tx, "ruleId": self.regle,
                "counterpartyAccountId": self.parts[1] })
    }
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

    /// Le côté des gestes ordinaires : la banque, vers des comptes de charge et
    /// de produit.
    fn cote_ordinaire(&self) -> Cote {
        Cote {
            compte: self.banque,
            parts: [self.frais, self.seeded.accounts["4000"]],
            regle: self.regle,
        }
    }

    fn corps_manuel(&self, tx: i64) -> Value {
        self.cote_ordinaire().corps_manuel(tx)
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
        self.cote_ordinaire().lignes_eclatement()
    }

    fn regle_sur(&self, tx: i64) -> Value {
        self.cote_ordinaire().regle_sur(tx)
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
            out.push(
                sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
                    .fetch_one(&self.pool)
                    .await
                    .unwrap(),
            );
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
                "providerPostedCount": 1, "journalEntryIds": [v.ecriture] })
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
        // #2370 — en (a) et (b), une écriture semblable existe : le geste la nomme, comme l'écran
        // après confirmation. En (c), (d), (e), rien de semblable : le champ reste absent.
        let mut demande = ctx.corps_manuel(tx);
        if [a.reception, b_tx].contains(&tx) {
            assert_ne!(deja["journalEntryIds"], json!([]), "{tx} : {deja}");
            demande["acknowledgedEntryIds"] = deja["journalEntryIds"].clone();
        } else {
            assert_eq!(deja["journalEntryIds"], json!([]), "{tx} : {deja}");
        }
        let (s, corps) = ctx.post("/api/v1/reconciliation/manual", demande).await;
        assert_eq!(s, 200, "{tx} : {corps}");
    }
}

// ============================================================
// AC7 — la course, sous le verrou nommé du compte
// ============================================================

/// Prend sur `conn` le verrou nommé du compte bancaire `compte` et rend son
/// nom, recopié de `account_lock_name` (`kesh-reconciliation/src/mutex.rs`,
/// privée) : `reconcile:{base}:{société}:{compte}`.
async fn prendre_verrou(ctx: &Ctx, conn: &mut sqlx::MySqlConnection, compte: i64) -> String {
    let nom: String = sqlx::query_scalar("SELECT CONCAT('reconcile:', DATABASE(), ':', ?, ':', ?)")
        .bind(ctx.company_id())
        .bind(compte)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    let pris: i32 = sqlx::query_scalar("SELECT GET_LOCK(?, 5)")
        .bind(&nom)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    assert_eq!(pris, 1, "verrou du test");
    nom
}

async fn rendre_verrou(conn: &mut sqlx::MySqlConnection, nom: &str) {
    let rendu: i32 = sqlx::query_scalar("SELECT RELEASE_LOCK(?)")
        .bind(nom)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    assert_eq!(rendu, 1);
}

/// Joue la course : (1) une connexion du test prend le verrou nommé de la
/// banque ([`prendre_verrou`]) ; (2) la requête est lancée et vue **en attente
/// du verrou** (son pré-vol a lu un état sans rapprochement) ; (3) si `rapprocher`, la même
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
    let nom = prendre_verrou(ctx, &mut conn, ctx.banque).await;
    let requete = ctx.lancer(chemin, corps);
    // Sonde partagée (#1580) : le motif passe tel quel (elle l'enrobe de
    // `%…%`) ; `vue` est `false` si la requête a fini sans attendre. Écart
    // résiduel avec la copie remplacée : ni vue ni finie au bout de dix
    // secondes, la sonde **panique** (message nommant le motif) au lieu de
    // rendre `false` — même verdict (échec), aucune assertion ne dépend de ce
    // chemin.
    let vue =
        attendre_une_requete_en_cours(&ctx.pool, &["%GET_LOCK%"], || requete.is_finished()).await;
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
    rendre_verrou(&mut conn, &nom).await;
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

    // Sonde : sans rapprochement, la même séquence écrit, l'écriture semblable confirmée (#2370).
    let (ecriture2, cote2, reception2) = versement_en_cours(&ctx, "51.00").await;
    let mut confirme = ctx.corps_manuel(reception2);
    confirme["acknowledgedEntryIds"] = json!([ecriture2]);
    let (vue, s, b) = course(
        &ctx,
        cote2,
        ecriture2,
        false,
        "/api/v1/reconciliation/manual",
        confirme,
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
    // #2370 — l'écriture semblable est confirmée.
    let mut proposition = ctx.regle_sur(reception2);
    proposition["acknowledgedEntryIds"] = json!([ecriture2]);
    let corps = json!({ "bankAccountId": ctx.banque, "proposals": [proposition] });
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
// Le rattachement verrouille aussi l'autre compte bancaire de l'écriture
// (fiche `fix-verrou-rattachement.md`)
// ============================================================

/// L'issue de [`banque_pendant_le_rattachement`].
struct PendantRattachement {
    ecriture: i64,
    reception: i64,
    /// Les écritures passées **par** le geste de la banque.
    ecritures_de_plus: i64,
    rattachement: (u16, Value),
    geste: (u16, Value),
    /// Le geste de la banque a été vu en attente d'un verrou nommé.
    geste_en_attente: bool,
}

/// AC-1 — le rattachement du côté Stripe est arrêté sur la ligne de
/// l'écriture (tenue par le test), ses verrous nommés pris, sans pouvoir
/// commiter ; le geste `chemin` sur la réception est lancé ; puis la ligne est
/// rendue. Rien n'est jugé ici : l'appelant juge d'abord les livres.
///
/// ⚠️ Une écriture **plus récente** du même exercice est passée d'abord : la
/// numérotation (`MAX(entry_number) … FOR UPDATE`) attendrait sinon la ligne
/// tenue, et la sonde paniquerait au lieu de laisser juger les livres.
///
/// ⚠️ Les 200 ms de la seconde sonde écartent un `GET_LOCK` servi aussitôt,
/// qui ferait rendre la ligne trop tôt.
async fn banque_pendant_le_rattachement(
    ctx: &Ctx,
    montant: &str,
    chemin: &str,
    corps: impl FnOnce(i64) -> Value,
) -> PendantRattachement {
    let (ecriture, cote, reception) = versement_en_cours(ctx, montant).await;
    ctx.ecriture(
        "Plus récente",
        ctx.frais,
        ctx.epargne_ledger,
        "999.00",
        "2026-06-19",
    )
    .await;
    let avant = ctx.ecritures().await;

    let mut tenue = ctx.pool.begin().await.unwrap();
    let prise: i64 = sqlx::query_scalar("SELECT id FROM journal_entries WHERE id = ? FOR UPDATE")
        .bind(ecriture)
        .fetch_one(&mut *tenue)
        .await
        .unwrap();
    assert_eq!(prise, ecriture);

    let rattachement = ctx.lancer(
        &format!("/api/v1/reconciliation/transactions/{cote}/link-entry"),
        json!({ "journalEntryId": ecriture }),
    );
    assert!(
        attendre_une_requete_en_cours(&ctx.pool, &["journal_entries", "FOR UPDATE"], || {
            rattachement.is_finished()
        })
        .await,
        "montage : le rattachement attend la ligne de l'écriture"
    );

    let geste = ctx.lancer(chemin, corps(reception));
    let geste_en_attente =
        attendre_des_requetes_en_cours_depuis(&ctx.pool, &["GET_LOCK"], 1, 200, || {
            geste.is_finished()
        })
        .await;
    tenue.commit().await.unwrap();

    let rattachement = rattachement.await.expect("tâche du rattachement");
    let geste = geste.await.expect("tâche du geste de la banque");
    PendantRattachement {
        ecriture,
        reception,
        ecritures_de_plus: ctx.ecritures().await - avant,
        rattachement,
        geste,
        geste_en_attente,
    }
}

/// AC-1, écriture manuelle — pendant le rattachement du versement, la
/// réception ne s'écrit pas : le geste attend, puis `409`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rattachement_en_cours_puis_ecriture_manuelle_de_la_reception(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let issue =
        banque_pendant_le_rattachement(&ctx, "50.00", "/api/v1/reconciliation/manual", |r| {
            ctx.corps_manuel(r)
        })
        .await;
    assert_eq!(
        issue.ecritures_de_plus, 0,
        "une écriture de trop dans les livres ; rattachement {:?}, geste {:?}",
        issue.rattachement, issue.geste
    );
    assert_eq!(issue.rattachement.0, 200, "{}", issue.rattachement.1);
    assert_refus(
        issue.geste.0,
        &issue.geste.1,
        issue.reception,
        issue.ecriture,
    );
    let (statut, lien, _) = ctx.etat(issue.reception).await;
    assert_eq!((statut.as_str(), lien), ("pending", None));
    assert!(issue.geste_en_attente, "le geste a attendu un verrou nommé");
}

/// AC-1, lot — de même pour `POST …/accept` : `200`, la réception dans
/// `failed[]`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rattachement_en_cours_puis_acceptation_de_la_reception(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let issue = banque_pendant_le_rattachement(
        &ctx,
        "50.00",
        "/api/v1/reconciliation/accept",
        |r| json!({ "bankAccountId": ctx.banque, "proposals": [ctx.regle_sur(r)] }),
    )
    .await;
    assert_eq!(
        issue.ecritures_de_plus, 0,
        "une écriture de trop dans les livres ; rattachement {:?}, geste {:?}",
        issue.rattachement, issue.geste
    );
    assert_eq!(issue.rattachement.0, 200, "{}", issue.rattachement.1);
    let (s, b) = &issue.geste;
    assert_eq!(*s, 200, "{b}");
    assert_eq!(
        b["failed"],
        json!([refus_du_lot(issue.reception, issue.ecriture)]),
        "{b}"
    );
    assert_eq!(b["accepted"], json!([]), "{b}");
    let (statut, lien, _) = ctx.etat(issue.reception).await;
    assert_eq!((statut.as_str(), lien), ("pending", None));
    assert!(issue.geste_en_attente, "le geste a attendu un verrou nommé");
}

/// AC-2 — la banque, déliée de son compte du grand livre, y est reliée pendant
/// que le rattachement attend le verrou de Stripe : son compte n'est pas
/// verrouillé, `409 OPTIMISTIC_LOCK_CONFLICT`, ni lien ni trace ; une seconde
/// demande aboutit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_relie_pendant_le_rattachement(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (ecriture, cote, _) = versement_en_cours(&ctx, "50.00").await;
    let relier = async |ledger: Option<i64>| {
        sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
            .bind(ledger)
            .bind(ctx.banque)
            .execute(&ctx.pool)
            .await
            .unwrap();
    };
    relier(None).await;
    let avant = ctx.empreinte().await;

    let mut conn = ctx.pool.acquire().await.unwrap();
    let nom = prendre_verrou(&ctx, &mut conn, ctx.stripe).await;
    let rattachement = ctx.lancer(
        &format!("/api/v1/reconciliation/transactions/{cote}/link-entry"),
        json!({ "journalEntryId": ecriture }),
    );
    assert!(
        attendre_une_requete_en_cours(&ctx.pool, &["GET_LOCK"], || rattachement.is_finished())
            .await,
        "montage : le rattachement attend le verrou de Stripe"
    );
    relier(Some(ctx.banque_ledger)).await;
    rendre_verrou(&mut conn, &nom).await;

    let (s, b) = rattachement.await.expect("tâche du rattachement");
    assert_eq!(s, 409, "{b}");
    assert_eq!(b["error"]["code"], "OPTIMISTIC_LOCK_CONFLICT", "{b}");
    assert_eq!(ctx.empreinte().await, avant, "ni lien ni trace");

    let (s, b) = ctx.rattacher(cote, ecriture).await;
    assert_eq!(s, 200, "{b}");
}

/// L'autre compte de l'écriture reste occupé : le rattachement du côté Stripe
/// est refusé au bout du délai, `409 RECONCILIATION_ACCOUNT_LOCKED`, qui nomme
/// la **banque** ; rien d'écrit. Libre, il aboutit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rattachement_refuse_si_l_autre_compte_est_occupe(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (ecriture, cote, _) = versement_en_cours(&ctx, "50.00").await;
    let avant = ctx.empreinte().await;

    let mut conn = ctx.pool.acquire().await.unwrap();
    let nom = prendre_verrou(&ctx, &mut conn, ctx.banque).await;
    let (s, b) = ctx.rattacher(cote, ecriture).await;
    assert_eq!(s, 409, "{b}");
    assert_eq!(b["error"]["code"], "RECONCILIATION_ACCOUNT_LOCKED", "{b}");
    assert_eq!(b["error"]["details"]["bankAccountId"], ctx.banque, "{b}");
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");

    rendre_verrou(&mut conn, &nom).await;
    let (s, b) = ctx.rattacher(cote, ecriture).await;
    assert_eq!(s, 200, "{b}");
}

/// AC-3 — les comptes à verrouiller : tous les comptes bancaires d'un compte du
/// grand livre de l'écriture, partagé, clos et archivé compris, et eux seuls ;
/// aucun pour l'écriture lue depuis une autre société ou pour une écriture
/// absente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn comptes_bancaires_d_une_ecriture(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let ecriture = ctx
        .ecriture(
            "Versement",
            ctx.banque_ledger,
            ctx.stripe_ledger,
            "50.00",
            "2026-06-17",
        )
        .await;
    // L'épargne et PayPal passent sur le compte de la banque : l'une close,
    // l'autre archivé.
    for (compte, etat) in [
        (ctx.epargne, "closed_on = '2026-06-30'"),
        (ctx.paypal, "archived = 1"),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE bank_accounts SET journal_account_id = ?, {etat} WHERE id = ?"
        )))
        .bind(ctx.banque_ledger)
        .bind(compte)
        .execute(&pool)
        .await
        .unwrap();
    }
    // Un compte étranger à l'écriture.
    let autre = ctx.compte_bancaire(IBAN_AUTRE, ctx.epargne_ledger).await;

    let mut conn = pool.acquire().await.unwrap();
    let mut attendus = vec![ctx.banque, ctx.epargne, ctx.paypal, ctx.stripe];
    attendus.sort_unstable();
    assert!(!attendus.contains(&autre));
    for (societe, id, attendu) in [
        (ctx.company_id(), ecriture, attendus),
        (ctx.company_id() + 1, ecriture, vec![]),
        (ctx.company_id(), ecriture + 1_000, vec![]),
    ] {
        assert_eq!(
            reconciliation_link::bank_accounts_of_entry(&mut conn, societe, id)
                .await
                .unwrap(),
            attendu,
            "société {societe}, écriture {id}"
        );
    }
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
        &mut conn,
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

// ============================================================
// #2370 — « déjà comptabilisée » se revérifie au moment d'écrire
// (fiche `fix-2370-deja-comptabilisee.md`)
// ============================================================

/// Le code du refus qui se confirme.
const CODE_SEMBLABLE: &str = "RECONCILIATION_POSSIBLY_ALREADY_BOOKED";

/// Une route d'écriture de la réconciliation. `Lot` porte une proposition
/// `rule`, `LotEclate` une proposition `split`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Geste {
    Manuel,
    Eclater,
    Lot,
    LotEclate,
}

const GESTES: [Geste; 4] = [Geste::Manuel, Geste::Eclater, Geste::Lot, Geste::LotEclate];

/// Ce que rend un geste, quelle que soit sa route.
#[derive(Debug, PartialEq)]
enum Issue {
    Ecrit,
    /// Refusé par une écriture semblable : la liste rendue.
    Semblables(Vec<i64>),
    Autre(u16, String),
}

fn liste(v: &Value) -> Vec<i64> {
    v.as_array()
        .unwrap_or_else(|| panic!("liste attendue : {v}"))
        .iter()
        .map(|i| i.as_i64().unwrap())
        .collect()
}

impl Ctx {
    /// [`Ctx::requete_de`] du côté ordinaire.
    fn requete(&self, geste: Geste, tx: i64, vus: Option<Value>) -> (&'static str, Value) {
        self.requete_de(&self.cote_ordinaire(), geste, tx, vus)
    }

    /// Le chemin et le corps du geste de `cote` sur `tx` (50.00 pour un
    /// éclatement), `acknowledgedEntryIds` valant `vus` (`None` : champ absent).
    fn requete_de(
        &self,
        cote: &Cote,
        geste: Geste,
        tx: i64,
        vus: Option<Value>,
    ) -> (&'static str, Value) {
        let avec = |mut corps: Value| {
            if let Some(v) = &vus {
                corps["acknowledgedEntryIds"] = v.clone();
            }
            corps
        };
        let lot = |p: Value| json!({ "bankAccountId": cote.compte, "proposals": [avec(p)] });
        match geste {
            Geste::Manuel => ("/api/v1/reconciliation/manual", avec(cote.corps_manuel(tx))),
            Geste::Eclater => (
                "/api/v1/reconciliation/split",
                avec(
                    json!({ "bankAccountId": cote.compte, "bankTransactionId": tx,
                             "splits": cote.lignes_eclatement() }),
                ),
            ),
            Geste::Lot => ("/api/v1/reconciliation/accept", lot(cote.regle_sur(tx))),
            Geste::LotEclate => (
                "/api/v1/reconciliation/accept",
                lot(json!({ "type": "split", "bankTransactionId": tx,
                            "splits": cote.lignes_eclatement() })),
            ),
        }
    }

    async fn geste(&self, geste: Geste, tx: i64, vus: Option<Value>) -> Issue {
        self.geste_de(&self.cote_ordinaire(), geste, tx, vus).await
    }

    async fn geste_de(&self, cote: &Cote, geste: Geste, tx: i64, vus: Option<Value>) -> Issue {
        let (chemin, corps) = self.requete_de(cote, geste, tx, vus);
        let (s, b) = self.post(chemin, corps).await;
        issue(geste, tx, s, &b)
    }

    /// Une écriture de `montant` au débit de la banque, saisie au journal.
    async fn recette(&self, montant: &str, le: &str) -> i64 {
        self.ecriture("Recette", self.banque_ledger, self.frais, montant, le)
            .await
    }

    /// `alreadyBooked.journalEntryIds` de la ligne de `tx`.
    async fn vues(&self, tx: i64) -> Vec<i64> {
        liste(&self.deja(tx).await["journalEntryIds"])
    }

    /// `similarEntryIds` de `…/link-candidates`.
    async fn semblables(&self, tx: i64) -> Vec<i64> {
        let (s, b) = self
            .get(&format!(
                "/api/v1/reconciliation/transactions/{tx}/link-candidates"
            ))
            .await;
        assert_eq!(s, 200, "{b}");
        liste(&b["similarEntryIds"])
    }
}

/// Lit la réponse d'un geste ; la forme du refus (`409` et `details`, ou
/// `200` et `failed[]`) est jugée ici, une fois pour toutes les routes.
fn issue(geste: Geste, tx: i64, s: u16, b: &Value) -> Issue {
    match geste {
        Geste::Manuel | Geste::Eclater => {
            if s == 200 {
                return Issue::Ecrit;
            }
            let code = b["error"]["code"].as_str().unwrap_or("").to_string();
            if code != CODE_SEMBLABLE {
                return Issue::Autre(s, code);
            }
            assert_eq!(s, 409, "{b}");
            assert_eq!(b["error"]["details"]["bankTransactionId"], tx, "{b}");
            assert!(
                b["error"]["message"]
                    .as_str()
                    .is_some_and(|m| m.starts_with("Rien n’a été enregistré")),
                "message traduit : {b}"
            );
            Issue::Semblables(liste(&b["error"]["details"]["journalEntryIds"]))
        }
        Geste::Lot | Geste::LotEclate => {
            let Some(echec) = b["failed"].get(0) else {
                return if s == 200 {
                    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
                    Issue::Ecrit
                } else {
                    let code = b["error"]["code"].as_str().unwrap_or("").to_string();
                    Issue::Autre(s, code)
                };
            };
            assert_eq!((s, &b["accepted"]), (200, &json!([])), "{b}");
            let code = echec["errorCode"].as_str().unwrap().to_string();
            if code != CODE_SEMBLABLE {
                return Issue::Autre(s, code);
            }
            assert_eq!(echec["bankTransactionId"], tx, "{b}");
            Issue::Semblables(liste(&echec["details"]["journalEntryIds"]))
        }
    }
}

/// AC-1 à AC-4 — l'écriture naît après la lecture de la page : refusé, rien
/// d'écrit ; une seconde naît entre le refus et le renvoi : refusé, la liste des
/// deux ; renvoyé avec la liste du refus : écrit. Par les trois routes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac1_a_ac4_refus_puis_confirmation(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for geste in GESTES {
        let tx = ctx.transaction(ctx.banque, "50.00", "2026-06-18").await;
        // La page est lue : rien ne ressemble encore à la transaction.
        assert_eq!(ctx.deja(tx).await["entryCount"], 0, "{geste:?}");
        let premiere = ctx.recette("50.00", "2026-06-17").await;
        let avant = ctx.empreinte().await;
        let etat = ctx.etat(tx).await;

        let refus = ctx.geste(geste, tx, None).await;
        assert_eq!(ctx.empreinte().await, avant, "{geste:?} : rien d'écrit");
        assert_eq!(ctx.etat(tx).await, etat, "{geste:?} : en attente");
        let mut attendue = vec![premiere];
        assert_eq!(refus, Issue::Semblables(attendue.clone()), "{geste:?}");
        assert_eq!(
            ctx.vues(tx).await,
            attendue,
            "la page relue dit la même liste"
        );

        // AC-4 — une seconde écriture entre le refus et le renvoi.
        let seconde = ctx.recette("50.00", "2026-06-16").await;
        let avant = ctx.empreinte().await;
        let refus = ctx.geste(geste, tx, Some(json!(attendue))).await;
        assert_eq!(ctx.empreinte().await, avant, "{geste:?} : rien d'écrit");
        attendue.insert(0, seconde);
        assert_eq!(refus, Issue::Semblables(attendue.clone()), "{geste:?}");

        // AC-3 — la liste du refus, renvoyée, aboutit ; une écriture de plus.
        let ecritures = ctx.ecritures().await;
        assert_eq!(
            ctx.geste(geste, tx, Some(json!(attendue))).await,
            Issue::Ecrit,
            "{geste:?}"
        );
        assert_eq!(ctx.ecritures().await, ecritures + 1);
        assert_eq!(ctx.etat(tx).await.0, "reconciled");
        // Les deux recettes sont contre-passées : le tour suivant repart à neuf.
        for e in [premiere, seconde] {
            let (s, b) = ctx
                .post(&format!("/api/v1/journal-entries/{e}/reverse"), json!({}))
                .await;
            assert_eq!(s, 201, "{b}");
        }
        assert_eq!(
            ctx.vues(ctx.transaction(ctx.banque, "50.00", "2026-06-18").await)
                .await,
            Vec::<i64>::new(),
            "ni les contre-passées, ni l'écriture du geste"
        );
    }
}

/// AC-1 — dans un lot, le refus ne vaut que pour sa proposition.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac1_les_autres_propositions_suivent_leur_cours(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let visee = ctx.transaction(ctx.banque, "81.00", "2026-06-18").await;
    let autre = ctx.transaction(ctx.banque, "77.00", "2026-06-18").await;
    let semblable = ctx.recette("81.00", "2026-06-17").await;
    let avant = ctx.ecritures().await;
    let (s, b) = ctx
        .accepter(json!([ctx.regle_sur(visee), ctx.regle_sur(autre)]))
        .await;
    assert_eq!(ctx.ecritures().await, avant + 1, "une seule écriture : {b}");
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["failed"],
        json!([{ "bankTransactionId": visee, "errorCode": CODE_SEMBLABLE,
                 "details": { "journalEntryIds": [semblable] } }])
    );
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    assert_eq!(b["accepted"][0]["bankTransactionId"], autre, "{b}");
}

/// AC-1, lecture unique du lot — deux transactions du même montant dans un lot,
/// sans écriture semblable avant lui : l'écriture de la première ne fait pas
/// refuser la seconde (elle est rapprochée de ce compte).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_deux_montants_egaux_dans_un_lot(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let a = ctx.transaction(ctx.banque, "81.00", "2026-06-18").await;
    let b = ctx.transaction(ctx.banque, "81.00", "2026-06-19").await;
    let (s, corps) = ctx
        .accepter(json!([ctx.regle_sur(a), ctx.regle_sur(b)]))
        .await;
    assert_eq!((s, &corps["failed"]), (200, &json!([])), "{corps}");
    let c = ctx.transaction(ctx.banque, "81.00", "2026-06-20").await;
    assert_eq!(ctx.geste(Geste::Lot, c, None).await, Issue::Ecrit);
}

/// AC-4, variante — l'écriture vue est contre-passée et une autre naît : même
/// nombre, autre écriture ; refusé, la seule seconde.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac4_une_autre_ecriture_au_meme_nombre(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for (geste, montant) in [
        (Geste::Manuel, "82.00"),
        (Geste::Eclater, "50.00"),
        (Geste::Lot, "83.00"),
    ] {
        let vue = ctx.recette(montant, "2026-06-17").await;
        let tx = ctx.transaction(ctx.banque, montant, "2026-06-18").await;
        assert_eq!(ctx.deja(tx).await["entryCount"], 1, "{geste:?}");
        let (s, b) = ctx
            .post(&format!("/api/v1/journal-entries/{vue}/reverse"), json!({}))
            .await;
        assert_eq!(s, 201, "{b}");
        let neuve = ctx.recette(montant, "2026-06-16").await;
        let avant = ctx.empreinte().await;
        let refus = ctx.geste(geste, tx, Some(json!([vue]))).await;
        assert_eq!(ctx.empreinte().await, avant, "{geste:?} : rien d'écrit");
        assert_eq!(refus, Issue::Semblables(vec![neuve]), "{geste:?}");
    }
}

/// AC-5 — l'écriture d'un virement entre comptes ordinaires, déjà rapprochée de
/// l'autre côté, est semblable (le règlement d'une fiche :
/// `reconciliation_group_e2e.rs`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac5_virement_rapproche_de_l_autre_cote(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for (geste, montant) in [(Geste::Manuel, "84.00"), (Geste::Lot, "85.00")] {
        let v = ctx
            .virement_vers_la_banque(ctx.epargne, ctx.epargne_ledger, montant, "2026-06-18")
            .await;
        let avant = ctx.empreinte().await;
        let refus = ctx.geste(geste, v.reception, None).await;
        assert_eq!(ctx.empreinte().await, avant, "{geste:?} : rien d'écrit");
        assert_eq!(refus, Issue::Semblables(vec![v.ecriture]), "{geste:?}");
        assert_eq!(
            ctx.geste(geste, v.reception, Some(json!([v.ecriture])))
                .await,
            Issue::Ecrit
        );
    }
}

/// AC-6 — cinquante écritures au plus, les plus récentes ; `similarEntryIds`
/// rend la même liste ; la 51ᵉ, née après la lecture, est refusée, puis la
/// confirmation aboutit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac6_les_cinquante_plus_recentes(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let mut toutes = Vec::new();
    for k in 0..50 {
        let le = format!("2026-{:02}-{:02}", 1 + k / 25, 1 + k % 25);
        toutes.insert(0, ctx.recette("86.00", &le).await);
    }
    let tx = ctx.transaction(ctx.banque, "86.00", "2026-06-18").await;
    let vues = ctx.vues(tx).await;
    assert_eq!(vues, toutes, "décroissantes");
    assert_eq!(ctx.semblables(tx).await, vues);

    let neuve = ctx.recette("86.00", "2026-06-17").await;
    toutes.insert(0, neuve);
    toutes.truncate(50);
    let avant = ctx.empreinte().await;
    let refus = ctx.geste(Geste::Manuel, tx, Some(json!(vues))).await;
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    assert_eq!(refus, Issue::Semblables(toutes.clone()));
    assert_eq!(ctx.vues(tx).await, toutes);
    assert_eq!(ctx.semblables(tx).await, toutes);
    assert_eq!(
        ctx.geste(Geste::Manuel, tx, Some(json!(toutes))).await,
        Issue::Ecrit
    );
}

/// AC-6, `similarEntryIds` — un débit n'a aucun règlement à quoi se rattacher,
/// mais une écriture peut lui ressembler ; un compte de prestataire rend une
/// liste vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac6_debit_et_compte_de_prestataire(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let depense = ctx
        .ecriture("Achat", ctx.frais, ctx.banque_ledger, "87.00", "2026-06-17")
        .await;
    let debit = ctx.transaction(ctx.banque, "-87.00", "2026-06-18").await;
    assert_eq!(ctx.vues(debit).await, vec![depense]);
    assert_eq!(ctx.semblables(debit).await, vec![depense]);
    let stripe = ctx
        .ecriture("Vente", ctx.stripe_ledger, ctx.frais, "88.00", "2026-06-17")
        .await;
    assert!(stripe > 0);
    let tx = ctx.transaction(ctx.stripe, "88.00", "2026-06-18").await;
    assert_eq!(ctx.semblables(tx).await, Vec::<i64>::new());
}

/// AC-7 — le versement de prestataire déjà passé garde son code, qui ne se
/// confirme pas : sans le champ, puis avec le champ nommant son écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac7_le_versement_de_prestataire_prime(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let v = ctx.versement_stripe("50.00").await;
    let avant = ctx.empreinte().await;
    for geste in GESTES {
        for vus in [None, Some(json!([v.ecriture]))] {
            let attendu = match geste {
                Geste::Manuel | Geste::Eclater => 409,
                Geste::Lot | Geste::LotEclate => 200,
            };
            assert_eq!(
                ctx.geste(geste, v.reception, vus).await,
                Issue::Autre(attendu, CODE.to_string()),
                "{geste:?}"
            );
        }
    }
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
}

/// AC-8 — le geste attend le verrou du compte ; une écriture semblable est
/// commitée entre-temps ; le verrou rendu, le geste est refusé. Tue la garde
/// placée avant le verrou.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac8_ecriture_nee_pendant_l_attente_du_verrou(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for (geste, montant) in [
        (Geste::Manuel, "89.00"),
        (Geste::Eclater, "50.00"),
        (Geste::Lot, "90.00"),
    ] {
        let tx = ctx.transaction(ctx.banque, montant, "2026-06-18").await;
        assert_eq!(ctx.deja(tx).await["entryCount"], 0, "rien avant");
        let mut conn = ctx.pool.acquire().await.unwrap();
        let nom = prendre_verrou(&ctx, &mut conn, ctx.banque).await;
        let (chemin, corps) = ctx.requete(geste, tx, None);
        let requete = ctx.lancer(chemin, corps);
        let vue =
            attendre_une_requete_en_cours(&ctx.pool, &["%GET_LOCK%"], || requete.is_finished())
                .await;
        let neuve = ctx.recette(montant, "2026-06-17").await;
        let avant = ctx.empreinte().await;
        rendre_verrou(&mut conn, &nom).await;
        let (s, b) = requete.await.expect("tâche de la requête");
        assert!(vue, "{geste:?} : la requête a attendu le verrou");
        assert_eq!(ctx.empreinte().await, avant, "{geste:?} : rien d'écrit");
        assert_eq!(
            issue(geste, tx, s, &b),
            Issue::Semblables(vec![neuve]),
            "{geste:?}"
        );
    }
}

/// AC-9 — sans écriture semblable, rien ne change : champ absent, `null`, vide,
/// ou nommant une écriture qui ne ressemble pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac9_sans_ecriture_semblable(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let etrangere = ctx.recette("12.00", "2026-06-17").await;
    for geste in GESTES {
        for vus in [
            None,
            Some(Value::Null),
            Some(json!([])),
            Some(json!([etrangere, 999_999_999])),
        ] {
            let tx = ctx.transaction(ctx.banque, "50.00", "2026-06-18").await;
            assert_eq!(
                ctx.geste(geste, tx, vus.clone()).await,
                Issue::Ecrit,
                "{geste:?} {vus:?}"
            );
        }
    }
}

/// AC-9 — les bornes du champ, au pré-vol : cinquante identifiants au plus, tous
/// strictement positifs ; et un identifiant étranger ne confirme rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac9_bornes_du_champ(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let tx = ctx.transaction(ctx.banque, "50.00", "2026-06-18").await;
    let semblable = ctx.recette("50.00", "2026-06-17").await;
    let avant = ctx.empreinte().await;
    let cinquante_et_un: Vec<i64> = (1..=51).collect();
    for geste in GESTES {
        for vus in [json!(cinquante_et_un), json!([0]), json!([semblable, -1])] {
            assert_eq!(
                ctx.geste(geste, tx, Some(vus.clone())).await,
                Issue::Autre(400, "VALIDATION_ERROR".into()),
                "{geste:?} {vus}"
            );
        }
        let cinquante: Vec<i64> = (900_000_001..=900_000_050).collect();
        assert_eq!(
            ctx.geste(geste, tx, Some(json!(cinquante))).await,
            Issue::Semblables(vec![semblable]),
            "{geste:?}"
        );
    }
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
}

/// AC-9 — un compte clos est refusé au pré-vol, avant cette garde, même s'il
/// existe une écriture semblable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac9_compte_clos(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let tx = ctx.transaction(ctx.banque, "50.00", "2026-06-18").await;
    ctx.recette("50.00", "2026-06-17").await;
    sqlx::query("UPDATE bank_accounts SET closed_on = '2026-06-30' WHERE id = ?")
        .bind(ctx.banque)
        .execute(&pool)
        .await
        .unwrap();
    let avant = ctx.empreinte().await;
    for geste in GESTES {
        let attendu = match geste {
            Geste::Manuel | Geste::Eclater => 409,
            Geste::Lot | Geste::LotEclate => 200,
        };
        assert_eq!(
            ctx.geste(geste, tx, None).await,
            Issue::Autre(attendu, "BANK_ACCOUNT_CLOSED".into()),
            "{geste:?}"
        );
    }
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
}

// ============================================================
// #2378 — les deux côtés d'un virement ne s'écrivent plus en même temps
// (fiche `fix-2378-virement-deux-cotes.md`)
// ============================================================

/// Un virement de 50.00 de l'épargne vers la banque, ses deux côtés en attente,
/// et le geste de chaque côté dont **toute** la contrepartie est l'autre banque.
struct Virement {
    depart: i64,
    arrivee: i64,
    cote_epargne: Cote,
    cote_banque: Cote,
}

impl Ctx {
    /// Une règle vers `compte`, qui reconnaît « Banque payeuse » par `valeur`
    /// (autre que « payeuse », prise par le montage : une valeur active est
    /// unique).
    async fn regle_vers(&self, valeur: &str, compte: i64) -> i64 {
        let (s, b) = self
            .post(
                "/api/v1/reconciliation/rules",
                json!({
                    "label": format!("Vers {compte}"),
                    "matchType": "counterparty_contains",
                    "matchValue": valeur,
                    "counterpartyAccountId": compte,
                }),
            )
            .await;
        assert_eq!(s, 201, "règle : {b}");
        b["id"].as_i64().unwrap()
    }

    async fn virement(&self) -> Virement {
        Virement {
            depart: self.transaction(self.epargne, "-50.00", "2026-06-18").await,
            arrivee: self.transaction(self.banque, "50.00", "2026-06-18").await,
            cote_epargne: Cote {
                compte: self.epargne,
                parts: [self.banque_ledger; 2],
                regle: self.regle_vers("banque", self.banque_ledger).await,
            },
            cote_banque: Cote {
                compte: self.banque,
                parts: [self.epargne_ledger; 2],
                regle: self.regle_vers("que pay", self.epargne_ledger).await,
            },
        }
    }
}

/// AC-1 à AC-3 — le geste de l'épargne a écrit sans avoir commité ; celui de la
/// banque, de `cote_banque`, est lancé ; puis le premier commite. Les livres
/// d'abord : **une** écriture ; le second est refusé en la nommant, sa
/// transaction en attente ; renvoyé avec la liste du refus, il écrit.
///
/// Le premier est arrêté sur la ligne `bank_accounts` de l'épargne, tenue par
/// le test : le rejugement du compte, sa **dernière** prise de verrou.
///
/// ⚠️ La seconde sonde compte deux `SELECT` en cours depuis 200 ms, le premier
/// geste compris, sans nommer `GET_LOCK` : avant le correctif, le second
/// attendait l'exercice et non un verrou nommé, et la sonde aurait paniqué au
/// lieu de laisser juger les livres.
async fn deux_cotes_ensemble(ctx: &Ctx, geste: Geste, v: &Virement, cote_banque: &Cote) {
    let avant = ctx.ecritures().await;

    let mut tenue = ctx.pool.begin().await.unwrap();
    let prise: i64 = sqlx::query_scalar("SELECT id FROM bank_accounts WHERE id = ? FOR UPDATE")
        .bind(ctx.epargne)
        .fetch_one(&mut *tenue)
        .await
        .unwrap();
    assert_eq!(prise, ctx.epargne);

    let (chemin, corps) = ctx.requete_de(&v.cote_epargne, geste, v.depart, None);
    let premier = ctx.lancer(chemin, corps);
    assert!(
        attendre_une_requete_en_cours(&ctx.pool, &["bank_accounts", "LOCK IN SHARE MODE"], || {
            premier.is_finished()
        })
        .await,
        "montage : le premier geste attend la ligne de l'épargne"
    );

    let (chemin, corps) = ctx.requete_de(cote_banque, geste, v.arrivee, None);
    let second = ctx.lancer(chemin, corps);
    let en_attente = attendre_des_requetes_en_cours_depuis(&ctx.pool, &["SELECT"], 2, 200, || {
        second.is_finished()
    })
    .await;
    tenue.commit().await.unwrap();

    let (s1, b1) = premier.await.expect("tâche du premier geste");
    let (s2, b2) = second.await.expect("tâche du second geste");
    assert_eq!(
        ctx.ecritures().await - avant,
        1,
        "{geste:?} : le virement est compté deux fois ; premier {s1} {b1}, second {s2} {b2}"
    );
    assert_eq!(issue(geste, v.depart, s1, &b1), Issue::Ecrit, "{geste:?}");
    let (statut, ecriture, _) = ctx.etat(v.depart).await;
    assert_eq!(statut, "reconciled", "{geste:?}");
    let ecriture = ecriture.expect("écriture du premier geste");
    assert_eq!(
        issue(geste, v.arrivee, s2, &b2),
        Issue::Semblables(vec![ecriture]),
        "{geste:?}"
    );
    let (statut, lien, _) = ctx.etat(v.arrivee).await;
    assert_eq!((statut.as_str(), lien), ("pending", None), "{geste:?}");
    assert!(en_attente, "{geste:?} : le second geste a attendu");

    // AC-2 — la confirmation reste possible.
    assert_eq!(
        ctx.geste_de(cote_banque, geste, v.arrivee, Some(json!([ecriture])))
            .await,
        Issue::Ecrit,
        "{geste:?}"
    );
}

/// AC-1, AC-2, écriture manuelle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2378_ac1_deux_cotes_ecriture_manuelle(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let v = ctx.virement().await;
    deux_cotes_ensemble(&ctx, Geste::Manuel, &v, &v.cote_banque).await;
}

/// AC-1, AC-2, éclatement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2378_ac1_deux_cotes_eclatement(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let v = ctx.virement().await;
    deux_cotes_ensemble(&ctx, Geste::Eclater, &v, &v.cote_banque).await;
}

/// AC-1, AC-2, lot d'une règle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2378_ac1_deux_cotes_lot_regle(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let v = ctx.virement().await;
    deux_cotes_ensemble(&ctx, Geste::Lot, &v, &v.cote_banque).await;
}

/// AC-1, AC-2, lot d'un éclatement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2378_ac1_deux_cotes_lot_eclatement(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let v = ctx.virement().await;
    deux_cotes_ensemble(&ctx, Geste::LotEclate, &v, &v.cote_banque).await;
}

/// AC-3 — le second geste écrit vers un compte de produit : seul le **premier**
/// tient un verrou commun, et cela suffit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2378_ac3_le_second_geste_ecrit_ailleurs(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let v = ctx.virement().await;
    deux_cotes_ensemble(&ctx, Geste::Manuel, &v, &ctx.cote_ordinaire()).await;
}

/// AC-4 — le compte bancaire de la contrepartie reste occupé : `409
/// RECONCILIATION_ACCOUNT_LOCKED` pour toute la requête, qui nomme **ce**
/// compte ; rien d'écrit. Un geste vers un autre compte n'attend pas. Libre, le
/// geste refusé aboutit.
///
/// ⚠️ Des deux parts d'un éclatement, la **seconde** seule va à l'épargne : une
/// lecture de la seule première ligne ne verrouillerait rien. De même, le lot
/// porte **en tête** une proposition vers `4000` : la sienne ne touche pas
/// l'épargne, et le lot entier est refusé.
async fn contrepartie_occupee(ctx: &Ctx, geste: Geste) {
    let v = ctx.virement().await;
    let cote = Cote {
        parts: [ctx.frais, ctx.epargne_ledger],
        ..v.cote_banque
    };
    let tete = ctx.transaction(ctx.banque, "30.00", "2026-06-18").await;
    let avant = ctx.empreinte().await;
    let mut conn = ctx.pool.acquire().await.unwrap();
    let nom = prendre_verrou(ctx, &mut conn, ctx.epargne).await;

    let (chemin, mut corps) = ctx.requete_de(&cote, geste, v.arrivee, None);
    if matches!(geste, Geste::Lot | Geste::LotEclate) {
        let lot = corps["proposals"].as_array_mut().expect("lot");
        lot.insert(0, ctx.regle_sur(tete));
    }
    let (s, b) = ctx.post(chemin, corps).await;
    assert_eq!(
        ctx.empreinte().await,
        avant,
        "{geste:?} : rien d'écrit ; {b}"
    );
    assert_eq!(s, 409, "{geste:?} : {b}");
    assert_eq!(b["error"]["code"], "RECONCILIATION_ACCOUNT_LOCKED", "{b}");
    assert_eq!(b["error"]["details"]["bankAccountId"], ctx.epargne, "{b}");

    let autre = ctx.transaction(ctx.banque, "50.00", "2026-06-19").await;
    assert_eq!(
        ctx.geste(geste, autre, None).await,
        Issue::Ecrit,
        "{geste:?} : la contrepartie ne touche pas le compte occupé"
    );

    rendre_verrou(&mut conn, &nom).await;
    assert_eq!(
        ctx.geste_de(&cote, geste, v.arrivee, None).await,
        Issue::Ecrit,
        "{geste:?}"
    );
}

/// AC-4, écriture manuelle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2378_ac4_contrepartie_occupee_ecriture_manuelle(pool: MySqlPool) {
    contrepartie_occupee(&monter(&pool).await, Geste::Manuel).await;
}

/// AC-4, éclatement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2378_ac4_contrepartie_occupee_eclatement(pool: MySqlPool) {
    contrepartie_occupee(&monter(&pool).await, Geste::Eclater).await;
}

/// AC-4, lot d'une règle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2378_ac4_contrepartie_occupee_lot_regle(pool: MySqlPool) {
    contrepartie_occupee(&monter(&pool).await, Geste::Lot).await;
}

/// AC-4, lot d'un éclatement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2378_ac4_contrepartie_occupee_lot_eclatement(pool: MySqlPool) {
    contrepartie_occupee(&monter(&pool).await, Geste::LotEclate).await;
}
