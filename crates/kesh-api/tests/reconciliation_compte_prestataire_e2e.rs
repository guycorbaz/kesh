//! Tests E2E HTTP — la réconciliation générique refuse un compte bancaire de
//! prestataire (PayPal, Stripe, Wise) — Story 74-1 (#1468).
//!
//! Couvre les AC1 à AC8 de la fiche `74-1-garde-compte-prestataire.md` : les six
//! familles de routes gardées (`GET …/proposals`, `POST …/accept`, `POST
//! …/manual`, `POST …/split`, `GET …/link-candidates` et `POST …/link`, `GET
//! …/group-candidates`), le remède resté ouvert (`…/entry-candidates`,
//! `…/link-entry`, `…/cancel`), et la course de #1476 : un compte converti en
//! compte de prestataire **pendant** l'écriture, rejugé sous verrou partagé.
//!
//! ⚠️ **Montage** (choix C-741-10) : un montage commun — un compte ordinaire
//! **témoin** et un compte PayPal, chacun en CHF et lié à son compte du plan,
//! qui reçoivent les mêmes transactions, factures et règlements ; plus un compte
//! Stripe en CHF et un compte Wise **en EUR** (compte du plan en EUR). Le compte
//! de prestataire est d'abord un compte ordinaire, mouvementé par les routes
//! (règlement depuis la fiche, rapprochement manuel), puis **converti par SQL**
//! — c'est précisément l'état que #1476 laisse atteindre par un `PUT`. Les
//! transactions sont posées par la fonction du dépôt que la route d'import
//! appelle. Chaque refus a son **témoin** (le même appel sur le compte ordinaire
//! passe), et « rien d'écrit » se mesure par une empreinte relevée avant et
//! après.
//!
//! Pré-requis : MariaDB démarré.
#![allow(clippy::too_many_arguments)]

mod common;

use std::net::SocketAddr;
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::contact::{ContactType, NewContact};
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    BankImportSourceFormat, NewBankAccount, NewBankImport, NewBankTransaction, NewJournalEntry,
    NewJournalEntryLine,
};
use kesh_db::repositories::{bank_accounts, bank_imports, contacts, journal_entries};
use kesh_db::test_fixtures::{
    SeededCompany, disable_rounding_to_5_centimes, mark_onboarding_complete,
    seed_accounting_company,
};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

const IBAN_TEMOIN: &str = "CH4431999123000889012";
const IBAN_PAYPAL: &str = "CH9300762011623852957";
const IBAN_STRIPE: &str = "CH5604835012345678009";
const IBAN_WISE: &str = "CH3908704016075473007";

/// Le code du refus que la story pose.
const CODE: &str = "BANK_ACCOUNT_IS_PROVIDER";

// ============================================================
// Serveur et jetons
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

fn assert_refus(status: u16, corps: &Value, attendu: u16, code: &str) {
    assert_eq!(status, attendu, "{corps}");
    assert_eq!(corps["error"]["code"], code, "{corps}");
}

/// Le refus de la story : `409 BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId`.
fn assert_prestataire(status: u16, corps: &Value, bank: i64) {
    assert_refus(status, corps, 409, CODE);
    assert_eq!(corps["error"]["details"]["bankAccountId"], bank, "{corps}");
}

/// Une requête HTTP, sous la forme `(statut, corps)`.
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

/// La société du seed (exercice 2020-2030 ouvert), onboarding terminé,
/// arrondi à 5 centimes désactivé ; quatre comptes bancaires non principaux,
/// chacun lié à son compte du plan : le **témoin** (1020, CHF), le futur compte
/// **PayPal** (1025, CHF), le futur **Stripe** (1026, CHF), le futur **Wise**
/// (1027, **EUR**) ; un compte de charge 6900 ; une règle active qui répond à
/// toutes les transactions du montage ; le serveur et un JWT `Admin`.
struct Ctx {
    pool: MySqlPool,
    app: TestApp,
    jwt: String,
    seeded: SeededCompany,
    temoin: i64,
    paypal: i64,
    stripe: i64,
    wise: i64,
    frais: i64,
    paypal_ledger: i64,
    regle: i64,
}

async fn monter(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    disable_rounding_to_5_centimes(pool, seeded.company_id)
        .await
        .expect("arrondi");
    let c = seeded.company_id;
    let banque = compte_du_plan(pool, c, "1020", "Banque", "Asset", None).await;
    let paypal_ledger = compte_du_plan(pool, c, "1025", "PayPal", "Asset", None).await;
    let stripe_ledger = compte_du_plan(pool, c, "1026", "Stripe", "Asset", None).await;
    let wise_ledger = compte_du_plan(pool, c, "1027", "Wise EUR", "Asset", Some("EUR")).await;
    let frais = compte_du_plan(pool, c, "6900", "Frais divers", "Expense", None).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", c);
    let mut ctx = Ctx {
        pool: pool.clone(),
        app,
        jwt,
        seeded,
        temoin: 0,
        paypal: 0,
        stripe: 0,
        wise: 0,
        frais,
        paypal_ledger,
        regle: 0,
    };
    ctx.temoin = ctx.compte_bancaire(IBAN_TEMOIN, banque).await;
    ctx.paypal = ctx.compte_bancaire(IBAN_PAYPAL, paypal_ledger).await;
    ctx.stripe = ctx.compte_bancaire(IBAN_STRIPE, stripe_ledger).await;
    ctx.wise = ctx.compte_bancaire(IBAN_WISE, wise_ledger).await;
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

async fn compte_du_plan(
    pool: &MySqlPool,
    company: i64,
    numero: &str,
    nom: &str,
    genre: &str,
    devise: Option<&str>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable, currency) \
         VALUES (?, ?, ?, ?, 1, 1, ?) RETURNING id",
    )
    .bind(company)
    .bind(numero)
    .bind(nom)
    .bind(genre)
    .bind(devise)
    .fetch_one(pool)
    .await
    .unwrap()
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

    /// La même requête, lancée **en tâche** (la course de l'AC8).
    fn lancer(
        &self,
        methode: reqwest::Method,
        chemin: &str,
        corps: Option<Value>,
    ) -> tokio::task::JoinHandle<(u16, Value)> {
        let client = self.app.client.clone();
        let url = self.url(chemin);
        let jeton = self.jwt.clone();
        tokio::spawn(async move { envoyer(&client, url, &jeton, methode, corps).await })
    }

    /// Un compte bancaire non principal, de type `bank`, lié à `ledger`.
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

    /// Convertit `bank` en compte de `prestataire` **par SQL** — l'état que
    /// #1476 laisse atteindre par un `PUT` sur un compte déjà mouvementé.
    /// `chk_bank_accounts_provider` exige un compte non principal, de type
    /// `bank` : ceux du montage le sont.
    async fn devenir_prestataire(&self, bank: i64, prestataire: &str) {
        sqlx::query("UPDATE bank_accounts SET provider = ?, provider_account = ? WHERE id = ?")
            .bind(prestataire)
            .bind(format!("{prestataire} {bank}"))
            .bind(bank)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    async fn clore_sql(&self, bank: i64) {
        sqlx::query("UPDATE bank_accounts SET closed_on = '2026-01-31' WHERE id = ?")
            .bind(bank)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    async fn archiver_sql(&self, bank: i64) {
        sqlx::query("UPDATE bank_accounts SET archived = TRUE WHERE id = ?")
            .bind(bank)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    async fn contact(&self, nom: &str) -> i64 {
        contacts::create(
            &self.pool,
            Acteur::utilisateur(self.seeded.admin_user_id),
            NewContact {
                vat_number: None,
                company_id: self.company_id(),
                contact_type: ContactType::Entreprise,
                name: nom.into(),
                first_name: None,
                last_name: None,
                is_client: true,
                is_supplier: true,
                address: Some("Rue 2\n1000 Lausanne".into()),
                address_street: None,
                address_building: None,
                address_postal_code: None,
                address_city: None,
                address_country: None,
                email: None,
                phone: None,
                ide_number: None,
                client_number: None,
                default_payment_terms: None,
                default_payment_terms_days: None,
                language: None,
                salutation: kesh_db::entities::contact::Salutation::Neutre,
            },
        )
        .await
        .unwrap()
        .id
    }

    /// Une facture client validée **par les routes** (100.00 HT, 8,1 % →
    /// 108.10), datée `date`.
    async fn facture(&self, date: &str) -> i64 {
        let client = self.contact("Dubarde SàRL").await;
        let (s, b) = self
            .post(
                "/api/v1/invoices",
                json!({
                    "contactId": client,
                    "date": date,
                    "lines": [
                        {"description": "Conseil", "quantity": "1", "unitPrice": "100.00", "vatRate": "8.10"}
                    ]
                }),
            )
            .await;
        assert_eq!(s, 201, "facture : {b}");
        let id = b["id"].as_i64().unwrap();
        let (s, b) = self
            .post(&format!("/api/v1/invoices/{id}/validate"), json!({}))
            .await;
        assert_eq!(s, 200, "validation : {b}");
        id
    }

    /// Règle `facture` par virement sur `bank` **depuis la fiche** : l'identifiant
    /// du règlement.
    async fn regler(&self, facture: i64, bank: i64, montant: &str, le: &str) -> i64 {
        let (s, b) = self
            .post(
                &format!("/api/v1/invoices/{facture}/settlements"),
                json!({
                    "settlementType": "bank_transfer",
                    "bankAccountId": bank,
                    "amount": montant,
                    "settledOn": le,
                    "version": common::invoice_version(&self.pool, facture).await,
                }),
            )
            .await;
        assert_eq!(s, 200, "règlement : {b}");
        let entry = b["journalEntryId"].as_i64().expect("journalEntryId");
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
            .bind(entry)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    /// Une facture fournisseur `open` avec son écriture d'achat
    /// `D 4000 / C 2000` (la dette lue par le règlement).
    async fn facture_achat(&self, interne: &str, montant: &str) -> i64 {
        let s = &self.seeded;
        let contact_id = self.contact(&format!("Fournisseur {interne}")).await;
        let amount = dec(montant);
        let date = d("2026-06-01");
        let je = journal_entries::create_with_policy(
            &self.pool,
            s.fiscal_year_id,
            Acteur::utilisateur(s.admin_user_id),
            NewJournalEntry {
                company_id: s.company_id,
                entry_date: date,
                journal: Journal::Achats,
                description: "Achat".into(),
                project_id: None,
                lines: vec![
                    NewJournalEntryLine {
                        account_id: s.accounts["4000"],
                        debit: amount,
                        credit: Decimal::ZERO,
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                    NewJournalEntryLine {
                        account_id: s.accounts["2000"],
                        debit: Decimal::ZERO,
                        credit: amount,
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                ],
            },
            // Story 94-6 (#1652) : relevé par exécution, la politique par défaut (`Refuse`)
            // fait rougir 1 test(s) de ce binaire :
            // `ac2_un_lot_sur_un_compte_de_prestataire_est_refuse_par_proposition`. Écritures
            // identiques à dessein (décor, ce que ces tests jugent n'est pas le doublon) : tous
            // les appels de cette fonction, collision ou non, restent `Confirmed`.
            kesh_db::repositories::duplicate_policy::DuplicatePolicy::Confirmed,
        )
        .await
        .expect("écriture d'achat");
        sqlx::query(
            "INSERT INTO supplier_invoices (company_id, contact_id, internal_number, status, \
             invoice_date, due_date, total_amount, purchase_journal_entry_id) \
             VALUES (?, ?, ?, 'open', ?, ?, ?, ?)",
        )
        .bind(s.company_id)
        .bind(contact_id)
        .bind(interne)
        .bind(date)
        .bind(date)
        .bind(amount)
        .bind(je.entry.id)
        .execute(&self.pool)
        .await
        .unwrap()
        .last_insert_id() as i64
    }

    /// Une transaction `pending` de `montant` en `devise` sur `bank`, datée `le`,
    /// contrepartie « Banque payeuse » (que la règle du montage reconnaît).
    async fn transaction_en(&self, bank: i64, montant: &str, devise: &str, le: &str) -> i64 {
        let jour = d(le);
        let cle = format!(
            "{bank}-{montant}-{devise}-{le}-{}",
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
                statement_id: Some(format!("PRE-{cle}")),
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
                currency: devise.into(),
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

    async fn transaction(&self, bank: i64, montant: &str) -> i64 {
        self.transaction_en(bank, montant, "CHF", "2026-06-18")
            .await
    }

    /// Une écriture saisie au journal **par la route**, journal Banque :
    /// `lignes` = `(compte, débit, crédit)`.
    async fn ecriture(&self, libelle: &str, lignes: &[(i64, &str, &str)]) -> i64 {
        let lines: Vec<Value> = lignes
            .iter()
            .map(|(a, d, c)| json!({ "accountId": a, "debit": d, "credit": c }))
            .collect();
        let (s, b) = self
            .post(
                "/api/v1/journal-entries",
                json!({
                    "entryDate": "2026-06-17",
                    "journal": "Banque",
                    "description": libelle,
                    "lines": lines,
                }),
            )
            .await;
        assert_eq!(s, 201, "écriture : {b}");
        b["id"].as_i64().unwrap()
    }

    // ---- les routes gardées ----

    async fn propositions(&self, bank: i64) -> (u16, Value) {
        self.get(&format!(
            "/api/v1/reconciliation/proposals?bankAccountId={bank}"
        ))
        .await
    }

    async fn accepter(&self, bank: i64, proposals: Value) -> (u16, Value) {
        self.post(
            "/api/v1/reconciliation/accept",
            json!({ "bankAccountId": bank, "proposals": proposals }),
        )
        .await
    }

    fn corps_manuel(&self, bank: i64, tx: i64) -> Value {
        json!({
            "bankAccountId": bank,
            "bankTransactionId": tx,
            "counterpartyAccountId": self.seeded.accounts["4000"],
            "description": "Frais",
        })
    }

    async fn manuel(&self, bank: i64, tx: i64) -> (u16, Value) {
        self.post("/api/v1/reconciliation/manual", self.corps_manuel(bank, tx))
            .await
    }

    /// Les deux lignes d'éclatement d'une transaction de ±50.00.
    fn lignes_eclatement(&self) -> Value {
        json!([
            { "counterpartyAccountId": self.frais, "amount": "20.00", "description": "Part A" },
            { "counterpartyAccountId": self.seeded.accounts["4000"], "amount": "30.00",
              "description": "Part B" }
        ])
    }

    fn corps_eclatement(&self, bank: i64, tx: i64) -> Value {
        json!({ "bankAccountId": bank, "bankTransactionId": tx, "splits": self.lignes_eclatement() })
    }

    async fn eclater(&self, bank: i64, tx: i64) -> (u16, Value) {
        self.post(
            "/api/v1/reconciliation/split",
            self.corps_eclatement(bank, tx),
        )
        .await
    }

    async fn candidats_reglement(&self, tx: i64) -> (u16, Value) {
        self.get(&format!(
            "/api/v1/reconciliation/transactions/{tx}/link-candidates"
        ))
        .await
    }

    async fn rattacher_reglement(&self, tx: i64, sid: i64) -> (u16, Value) {
        self.post(
            &format!("/api/v1/reconciliation/transactions/{tx}/link"),
            json!({ "settlementId": sid }),
        )
        .await
    }

    async fn candidats_groupe(&self, tx: i64) -> (u16, Value) {
        self.get(&format!(
            "/api/v1/reconciliation/transactions/{tx}/group-candidates"
        ))
        .await
    }

    async fn candidats_ecriture(&self, tx: i64) -> (u16, Value) {
        self.get(&format!(
            "/api/v1/reconciliation/transactions/{tx}/entry-candidates"
        ))
        .await
    }

    async fn rattacher_ecriture(&self, tx: i64, entry: i64) -> (u16, Value) {
        self.post(
            &format!("/api/v1/reconciliation/transactions/{tx}/link-entry"),
            json!({ "journalEntryId": entry }),
        )
        .await
    }

    async fn annuler(&self, tx: i64) -> (u16, Value) {
        self.post(
            &format!("/api/v1/reconciliation/transactions/{tx}/cancel"),
            json!({}),
        )
        .await
    }

    // ---- ce qui est écrit ----

    async fn etat(&self, tx: i64) -> String {
        sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
            .bind(tx)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    /// « Rien d'écrit » : écritures, règlements clients, transactions
    /// rapprochées, traces d'audit, factures fournisseur payées.
    async fn empreinte(&self) -> Vec<i64> {
        let mut out = Vec::new();
        for sql in [
            "SELECT COUNT(*) FROM journal_entries",
            "SELECT COUNT(*) FROM invoice_settlements",
            "SELECT COUNT(*) FROM bank_transactions WHERE status = 'reconciled'",
            "SELECT COUNT(*) FROM audit_log",
            "SELECT COUNT(*) FROM supplier_invoices WHERE status = 'paid'",
        ] {
            out.push(sqlx::query_scalar(sql).fetch_one(&self.pool).await.unwrap());
        }
        out
    }
}

/// Les `(bankTransactionId, errorCode)` d'un `failed[]`, dans l'ordre rendu.
fn refus_du_lot(corps: &Value) -> Vec<(i64, String)> {
    corps["failed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["bankTransactionId"].as_i64().unwrap(),
                f["errorCode"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

// ============================================================
// AC1 — GET /reconciliation/proposals
// ============================================================

/// AC1 — un compte de prestataire (PayPal, Stripe, Wise en EUR) rend `409
/// BANK_ACCOUNT_IS_PROVIDER` ; le témoin rend ses propositions ; un compte de
/// prestataire **archivé** rend toujours `404` (l'ordre) ; un compte de
/// prestataire **clos** rend `409 BANK_ACCOUNT_IS_PROVIDER` — la lecture des
/// propositions reste ouverte sur un compte clos, seul « archivé » la précède
/// (revue P2, P2-1). Aucune mutation de la
/// fiche ne vise D3 : rouge au code d'avant la story (`rouge-1.log`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac1_les_propositions_d_un_compte_de_prestataire_sont_refusees(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let t = ctx.transaction(ctx.temoin, "108.10").await;
    ctx.transaction(ctx.paypal, "108.10").await;
    ctx.transaction(ctx.stripe, "108.10").await;
    ctx.transaction_en(ctx.wise, "90.00", "EUR", "2026-06-18")
        .await;
    ctx.devenir_prestataire(ctx.paypal, "paypal").await;
    ctx.devenir_prestataire(ctx.stripe, "stripe").await;
    ctx.devenir_prestataire(ctx.wise, "wise").await;

    let (s, b) = ctx.propositions(ctx.temoin).await;
    assert_eq!(s, 200, "témoin : {b}");
    let ids: Vec<i64> = b["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["bankTransactionId"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![t], "{b}");

    for bank in [ctx.paypal, ctx.stripe, ctx.wise] {
        let (s, b) = ctx.propositions(bank).await;
        assert_prestataire(s, &b, bank);
    }

    ctx.clore_sql(ctx.stripe).await;
    let (s, b) = ctx.propositions(ctx.stripe).await;
    assert_prestataire(s, &b, ctx.stripe);

    ctx.archiver_sql(ctx.paypal).await;
    let (s, b) = ctx.propositions(ctx.paypal).await;
    assert_eq!(s, 404, "archivé avant prestataire : {b}");
}

// ============================================================
// AC2 — POST /reconciliation/accept
// ============================================================

/// Les six propositions, une de chaque type, sur `bank` — chacune acceptable
/// tant que le compte est ordinaire.
async fn six_propositions(ctx: &Ctx, bank: i64, tag: &str) -> Vec<Value> {
    let facture = ctx.facture("2026-06-01").await;
    let t_facture = ctx.transaction(bank, "108.10").await;
    let t_eclatement = ctx.transaction(bank, "-50.00").await;
    let t_regle = ctx.transaction(bank, "-12.00").await;
    let fournisseur = ctx.facture_achat(&format!("FF-{tag}-1"), "120.00").await;
    let t_fournisseur = ctx.transaction(bank, "-120.00").await;
    let f2 = ctx.facture("2026-06-02").await;
    let f3 = ctx.facture("2026-06-03").await;
    let t_groupe = ctx.transaction(bank, "216.20").await;
    let g1 = ctx.facture_achat(&format!("FF-{tag}-2"), "120.00").await;
    let g2 = ctx.facture_achat(&format!("FF-{tag}-3"), "80.00").await;
    let t_groupe_f = ctx.transaction(bank, "-200.00").await;
    vec![
        json!({ "type": "invoice", "bankTransactionId": t_facture, "invoiceId": facture }),
        json!({ "type": "split", "bankTransactionId": t_eclatement,
                "splits": ctx.lignes_eclatement() }),
        json!({ "type": "rule", "bankTransactionId": t_regle, "ruleId": ctx.regle,
                "counterpartyAccountId": ctx.seeded.accounts["4000"] }),
        json!({ "type": "supplier_invoice", "bankTransactionId": t_fournisseur,
                "supplierInvoiceId": fournisseur }),
        json!({ "type": "invoice_group", "bankTransactionId": t_groupe, "invoiceIds": [f2, f3] }),
        json!({ "type": "supplier_invoice_group", "bankTransactionId": t_groupe_f,
                "supplierInvoiceIds": [g1, g2] }),
    ]
}

/// AC2 — un lot des six types et d'une transaction inexistante, sur le compte
/// PayPal : `200`, `accepted: []`, sept refus `BANK_ACCOUNT_IS_PROVIDER` dans
/// l'ordre reçu (le refus du compte précède le classement des transactions),
/// rien d'écrit. Témoin : les six acceptées, l'inexistante refusée en
/// `BANK_TRANSACTION_NOT_FOUND`. Un compte de prestataire **clos** rend
/// `BANK_ACCOUNT_CLOSED` (l'ordre). Tuent M1 et M13.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac2_un_lot_sur_un_compte_de_prestataire_est_refuse_par_proposition(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let inexistante = json!({ "type": "invoice", "bankTransactionId": 999_999_999,
                              "invoiceId": 999_999_999 });
    let mut lot_temoin = six_propositions(&ctx, ctx.temoin, "T").await;
    lot_temoin.push(inexistante.clone());
    let mut lot_paypal = six_propositions(&ctx, ctx.paypal, "P").await;
    lot_paypal.push(inexistante);
    let ids_paypal: Vec<i64> = lot_paypal
        .iter()
        .map(|p| p["bankTransactionId"].as_i64().unwrap())
        .collect();
    ctx.devenir_prestataire(ctx.paypal, "paypal").await;

    let avant = ctx.empreinte().await;
    let (s, b) = ctx.accepter(ctx.paypal, json!(lot_paypal)).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(
        refus_du_lot(&b),
        ids_paypal
            .iter()
            .map(|&id| (id, CODE.to_string()))
            .collect::<Vec<_>>()
    );
    for f in b["failed"].as_array().unwrap() {
        assert_eq!(f["details"]["bankAccountId"], ctx.paypal, "{f}");
    }
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    for &id in &ids_paypal[..6] {
        assert_eq!(ctx.etat(id).await, "pending");
    }

    // Témoin : les six passent.
    let (s, b) = ctx.accepter(ctx.temoin, json!(lot_temoin)).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 6, "{b}");
    assert_eq!(
        refus_du_lot(&b),
        vec![(999_999_999, "BANK_TRANSACTION_NOT_FOUND".to_string())]
    );

    // Clos avant prestataire.
    ctx.clore_sql(ctx.paypal).await;
    let (s, b) = ctx.accepter(ctx.paypal, json!(lot_paypal)).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        refus_du_lot(&b),
        ids_paypal
            .iter()
            .map(|&id| (id, "BANK_ACCOUNT_CLOSED".to_string()))
            .collect::<Vec<_>>()
    );
}

// ============================================================
// AC3 — POST /reconciliation/manual
// ============================================================

/// AC3 — le rapprochement manuel d'un compte de prestataire (PayPal, Stripe,
/// Wise en EUR) : `409 BANK_ACCOUNT_IS_PROVIDER`, rien d'écrit ; témoin `200` ;
/// clos avant prestataire ; prestataire avant « déjà rapprochée » (le pré-vol
/// répond seul : sans lui, le rejugement sous verrou rendrait le même `409` sur
/// une transaction en attente — revue P1, A4). Tuent M2 et M13.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac3_le_rapprochement_manuel_d_un_compte_de_prestataire_est_refuse(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let t = ctx.transaction(ctx.temoin, "-50.00").await;
    let p = ctx.transaction(ctx.paypal, "-50.00").await;
    let mut rapprochees = Vec::new();
    for bank in [ctx.temoin, ctx.paypal] {
        let r = ctx.transaction(bank, "-40.00").await;
        let (s, b) = ctx.manuel(bank, r).await;
        assert_eq!(s, 200, "montage : {b}");
        rapprochees.push(r);
    }
    let st = ctx.transaction(ctx.stripe, "-50.00").await;
    let w = ctx
        .transaction_en(ctx.wise, "-50.00", "EUR", "2026-06-18")
        .await;
    ctx.devenir_prestataire(ctx.paypal, "paypal").await;
    ctx.devenir_prestataire(ctx.stripe, "stripe").await;
    ctx.devenir_prestataire(ctx.wise, "wise").await;

    let avant = ctx.empreinte().await;
    for (bank, tx) in [(ctx.paypal, p), (ctx.stripe, st), (ctx.wise, w)] {
        let (s, b) = ctx.manuel(bank, tx).await;
        assert_prestataire(s, &b, bank);
        assert_eq!(ctx.etat(tx).await, "pending");
    }
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");

    let (s, b) = ctx.manuel(ctx.temoin, t).await;
    assert_eq!(s, 200, "témoin : {b}");

    // L'ordre : prestataire avant « déjà rapprochée ».
    let (s, b) = ctx.manuel(ctx.paypal, rapprochees[1]).await;
    assert_prestataire(s, &b, ctx.paypal);
    let (s, b) = ctx.manuel(ctx.temoin, rapprochees[0]).await;
    assert_refus(s, &b, 404, "RECONCILIATION_TRANSACTION_NOT_PENDING");

    ctx.clore_sql(ctx.paypal).await;
    let (s, b) = ctx.manuel(ctx.paypal, p).await;
    assert_refus(s, &b, 409, "BANK_ACCOUNT_CLOSED");
}

// ============================================================
// AC4 — POST /reconciliation/split
// ============================================================

/// AC4 — l'éclatement d'une transaction d'un compte de prestataire : `409
/// BANK_ACCOUNT_IS_PROVIDER`, rien d'écrit ; témoin `200` ; prestataire avant
/// « déjà rapprochée » (le pré-vol répond seul — revue P1, A4). Tue M3.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac4_l_eclatement_d_un_compte_de_prestataire_est_refuse(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let t = ctx.transaction(ctx.temoin, "-50.00").await;
    let p = ctx.transaction(ctx.paypal, "-50.00").await;
    let mut rapprochees = Vec::new();
    for bank in [ctx.temoin, ctx.paypal] {
        let r = ctx.transaction(bank, "-50.00").await;
        let (s, b) = ctx.manuel(bank, r).await;
        assert_eq!(s, 200, "montage : {b}");
        rapprochees.push(r);
    }
    ctx.devenir_prestataire(ctx.paypal, "paypal").await;

    let avant = ctx.empreinte().await;
    let (s, b) = ctx.eclater(ctx.paypal, p).await;
    assert_prestataire(s, &b, ctx.paypal);
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    assert_eq!(ctx.etat(p).await, "pending");

    let (s, b) = ctx.eclater(ctx.temoin, t).await;
    assert_eq!(s, 200, "témoin : {b}");

    // L'ordre : prestataire avant « déjà rapprochée ».
    let (s, b) = ctx.eclater(ctx.paypal, rapprochees[1]).await;
    assert_prestataire(s, &b, ctx.paypal);
    let (s, b) = ctx.eclater(ctx.temoin, rapprochees[0]).await;
    assert_refus(s, &b, 404, "RECONCILIATION_TRANSACTION_NOT_PENDING");
}

// ============================================================
// AC5 — rattachement à un règlement
// ============================================================

/// AC5 — `GET …/link-candidates` rend une liste vide sur un compte de
/// prestataire (y compris pour une transaction déjà rapprochée : le refus du
/// compte précède « déjà rapprochée ») ; `POST …/link` rend `409`, rien
/// d'écrit. Témoins : le règlement listé, `404 NOT_PENDING`, `200`. Tuent M4,
/// M5 et M14.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac5_le_rattachement_a_un_reglement_est_refuse(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let mut cas = Vec::new();
    for bank in [ctx.temoin, ctx.paypal] {
        let facture = ctx.facture("2026-06-01").await;
        let sid = ctx.regler(facture, bank, "108.10", "2026-06-20").await;
        let tx = ctx.transaction(bank, "108.10").await;
        let rapprochee = ctx.transaction(bank, "-50.00").await;
        let (s, b) = ctx.manuel(bank, rapprochee).await;
        assert_eq!(s, 200, "montage : {b}");
        cas.push((sid, tx, rapprochee));
    }
    let (t_sid, t_tx, t_rapprochee) = cas[0];
    let (p_sid, p_tx, p_rapprochee) = cas[1];
    ctx.devenir_prestataire(ctx.paypal, "paypal").await;

    // Les candidats.
    let (s, b) = ctx.candidats_reglement(t_tx).await;
    assert_eq!(s, 200, "témoin : {b}");
    let ids: Vec<i64> = b["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["settlementId"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![t_sid], "{b}");
    let (s, b) = ctx.candidats_reglement(p_tx).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["bankTransactionId"], p_tx);
    assert_eq!(b["candidates"], json!([]), "{b}");

    // L'ordre : prestataire avant « déjà rapprochée ».
    let (s, b) = ctx.candidats_reglement(p_rapprochee).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["candidates"], json!([]), "{b}");
    let (s, b) = ctx.candidats_reglement(t_rapprochee).await;
    assert_refus(s, &b, 404, "RECONCILIATION_TRANSACTION_NOT_PENDING");
    // De même au `POST` : le pré-vol répond seul (sans lui, `link_in_tx`
    // rendrait « déjà rapprochée » et le rejugement ne serait pas atteint —
    // revue P1, A4).
    let (s, b) = ctx.rattacher_reglement(p_rapprochee, p_sid).await;
    assert_prestataire(s, &b, ctx.paypal);
    let (s, b) = ctx.rattacher_reglement(t_rapprochee, t_sid).await;
    assert_refus(s, &b, 404, "RECONCILIATION_TRANSACTION_NOT_PENDING");

    // Le rattachement.
    let avant = ctx.empreinte().await;
    let (s, b) = ctx.rattacher_reglement(p_tx, p_sid).await;
    assert_prestataire(s, &b, ctx.paypal);
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    assert_eq!(ctx.etat(p_tx).await, "pending");
    let (s, b) = ctx.rattacher_reglement(t_tx, t_sid).await;
    assert_eq!(s, 200, "témoin : {b}");
}

// ============================================================
// AC6 — GET …/group-candidates
// ============================================================

/// AC6 — `GET …/group-candidates` rend `409 BANK_ACCOUNT_IS_PROVIDER` sur un
/// compte de prestataire, y compris pour une transaction déjà rapprochée ;
/// témoins : `200` avec au moins une facture, `404 NOT_PENDING`. Tuent M6 et
/// M14.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac6_les_candidates_d_un_groupe_sont_refusees(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.facture("2026-06-01").await;
    let mut cas = Vec::new();
    for bank in [ctx.temoin, ctx.paypal] {
        let tx = ctx.transaction(bank, "216.20").await;
        let rapprochee = ctx.transaction(bank, "-50.00").await;
        let (s, b) = ctx.manuel(bank, rapprochee).await;
        assert_eq!(s, 200, "montage : {b}");
        cas.push((tx, rapprochee));
    }
    ctx.devenir_prestataire(ctx.paypal, "paypal").await;

    let (s, b) = ctx.candidats_groupe(cas[0].0).await;
    assert_eq!(s, 200, "témoin : {b}");
    assert!(!b["candidates"].as_array().unwrap().is_empty(), "{b}");
    let (s, b) = ctx.candidats_groupe(cas[1].0).await;
    assert_prestataire(s, &b, ctx.paypal);

    let (s, b) = ctx.candidats_groupe(cas[1].1).await;
    assert_prestataire(s, &b, ctx.paypal);
    let (s, b) = ctx.candidats_groupe(cas[0].1).await;
    assert_refus(s, &b, 404, "RECONCILIATION_TRANSACTION_NOT_PENDING");
}

// ============================================================
// AC7 — le remède reste ouvert
// ============================================================

/// AC7 — sur le compte PayPal, pour un crédit et un débit en CHF : l'écriture
/// passée à la main est candidate, le rattachement passe, l'annulation aussi.
/// Vert avant et après la story (non-régression). Tue M11.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_le_remede_reste_ouvert(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let credit = ctx.transaction(ctx.paypal, "75.00").await;
    let debit = ctx.transaction(ctx.paypal, "-40.00").await;
    ctx.devenir_prestataire(ctx.paypal, "paypal").await;
    let vente = ctx
        .ecriture(
            "Vente encaissée",
            &[
                (ctx.paypal_ledger, "75.00", "0.00"),
                (ctx.seeded.accounts["3000"], "0.00", "75.00"),
            ],
        )
        .await;
    let achat = ctx
        .ecriture(
            "Achat payé",
            &[
                (ctx.seeded.accounts["4000"], "40.00", "0.00"),
                (ctx.paypal_ledger, "0.00", "40.00"),
            ],
        )
        .await;

    for (tx, entry) in [(credit, vente), (debit, achat)] {
        let (s, b) = ctx.candidats_ecriture(tx).await;
        assert_eq!(s, 200, "{b}");
        let ids: Vec<i64> = b["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["journalEntryId"].as_i64().unwrap())
            .collect();
        assert!(ids.contains(&entry), "{b}");
        let (s, b) = ctx.rattacher_ecriture(tx, entry).await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(ctx.etat(tx).await, "reconciled");
        let (s, b) = ctx.annuler(tx).await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(ctx.etat(tx).await, "pending");
    }
}

// ============================================================
// AC8 — le rejugement sous verrou (la course de #1476)
// ============================================================

/// La lecture verrouillante du rejugement, vue en attente (`LIKE`).
const REJUGEMENT: &str = "%SELECT provider FROM bank_accounts%LOCK IN SHARE MODE%";

/// Attend (dix secondes au plus) qu'une autre connexion de la base de test
/// exécute une requête qui répond à `motif` — bloquée sur un verrou, pour une
/// requête qui finirait en microsecondes. Sonde `PROCESSLIST` (sans le
/// privilège `PROCESS`, `INNODB_TRX` est fermé ; patron de `credit_card_e2e.rs`).
/// Rend `false` si rien n'est vu : la contre-épreuve de chaque course.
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

/// Le `PUT` de #1476 **tenu ouvert** : la ligne du compte prise `FOR UPDATE`,
/// puis le compte converti en compte PayPal, sans commit. Le pré-vol d'une
/// route, sur le pool, y voit encore un compte ordinaire.
async fn conversion_tenue(pool: &MySqlPool, bank: i64) -> sqlx::Transaction<'static, sqlx::MySql> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM bank_accounts WHERE id = ? FOR UPDATE")
        .bind(bank)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE bank_accounts SET provider = 'paypal', provider_account = 'PayPal course' \
         WHERE id = ?",
    )
    .bind(bank)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx
}

/// Joue la course sur le compte **témoin** (ordinaire, non principal, de type
/// `bank`) : la conversion est tenue, la requête lancée en tâche ; elle doit
/// être vue en attente du rejugement, puis la conversion est commitée et la
/// requête rend sa réponse. Rend `(vue en attente, statut, corps)`.
async fn course(
    ctx: &Ctx,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (bool, u16, Value) {
    course_vue_sur(ctx, REJUGEMENT, methode, chemin, corps).await
}

/// [`course`], la requête attendue en attente sur `motif` (motif `LIKE`).
async fn course_vue_sur(
    ctx: &Ctx,
    motif: &str,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (bool, u16, Value) {
    let tenue = conversion_tenue(&ctx.pool, ctx.temoin).await;
    let requete = ctx.lancer(methode, chemin, corps);
    let vue = requete_vue_en_attente(&ctx.pool, motif).await;
    tenue.commit().await.unwrap();
    let (s, b) = requete.await.expect("tâche de la requête");
    (vue, s, b)
}

/// Le témoin d'une course d'acceptation (revue P1, B5) : le compte rendu
/// ordinaire, le **même** lot passe — « rien d'écrit » après la course ne vient
/// donc pas d'un lot qui n'aurait rien écrit pour une autre cause.
async fn le_meme_lot_passe_sur_un_compte_ordinaire(ctx: &Ctx, lot: Value, attendues: usize) {
    sqlx::query("UPDATE bank_accounts SET provider = NULL, provider_account = NULL WHERE id = ?")
        .bind(ctx.temoin)
        .execute(&ctx.pool)
        .await
        .unwrap();
    let (s, b) = ctx.accepter(ctx.temoin, lot).await;
    assert_eq!(s, 200, "témoin : {b}");
    assert_eq!(b["failed"], json!([]), "témoin : {b}");
    assert_eq!(
        b["accepted"].as_array().map(Vec::len),
        Some(attendues),
        "témoin : {b}"
    );
}

/// AC8, acceptation — un lot `rule` + `split` sur un compte converti pendant
/// l'acceptation : vue en attente du rejugement de fin de lot, puis `200`,
/// chaque proposition en `failed[]` `BANK_ACCOUNT_IS_PROVIDER`, rien d'écrit.
/// Tue M7.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_une_acceptation_rejuge_le_compte_sous_verrou(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let t_regle = ctx.transaction(ctx.temoin, "-12.00").await;
    let t_eclatement = ctx.transaction(ctx.temoin, "-50.00").await;
    let avant = ctx.empreinte().await;
    let lot = json!([
        { "type": "rule", "bankTransactionId": t_regle, "ruleId": ctx.regle,
          "counterpartyAccountId": ctx.seeded.accounts["4000"] },
        { "type": "split", "bankTransactionId": t_eclatement,
          "splits": ctx.lignes_eclatement() },
    ]);
    let (vue, s, b) = course(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/reconciliation/accept",
        Some(json!({ "bankAccountId": ctx.temoin, "proposals": lot.clone() })),
    )
    .await;
    assert!(vue, "le rejugement n'a pas été vu en attente : {s} {b}");
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(
        refus_du_lot(&b),
        vec![
            (t_regle, CODE.to_string()),
            (t_eclatement, CODE.to_string())
        ]
    );
    assert_eq!(b["failed"][0]["details"]["bankAccountId"], ctx.temoin);
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    assert_eq!(ctx.etat(t_regle).await, "pending");
    assert_eq!(ctx.etat(t_eclatement).await, "pending");
    le_meme_lot_passe_sur_un_compte_ordinaire(&ctx, lot, 2).await;
}

/// AC8, course **mixte** (revue P1, E3 ; l'angle mort de D2) — un lot `rule`
/// puis `supplier_invoice` sur un compte converti pendant l'acceptation : la
/// proposition `rule` écrit, la proposition fournisseur attend la ligne du
/// compte (`FOR UPDATE` de `pay_in_tx_as`), la voit convertie et est refusée par
/// proposition (son point de sauvegarde défait) ; le rejugement de fin de lot
/// voit le compte converti, défait tout le lot et rend **chaque** proposition en
/// `failed[]` `BANK_ACCOUNT_IS_PROVIDER` : rien d'écrit, pas même la règle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_une_course_mixte_defait_tout_le_lot(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let t_regle = ctx.transaction(ctx.temoin, "-12.00").await;
    let fournisseur = ctx.facture_achat("FF-MIXTE-1", "120.00").await;
    let t_fournisseur = ctx.transaction(ctx.temoin, "-120.00").await;
    let avant = ctx.empreinte().await;
    let lot = json!([
        { "type": "rule", "bankTransactionId": t_regle, "ruleId": ctx.regle,
          "counterpartyAccountId": ctx.seeded.accounts["4000"] },
        { "type": "supplier_invoice", "bankTransactionId": t_fournisseur,
          "supplierInvoiceId": fournisseur },
    ]);
    let motif = format!(
        "%{}%",
        kesh_db::repositories::supplier_invoices::BANK_SETTLEMENT_ACCOUNT_LOCK_MARKER
    );
    let (vue, s, b) = course_vue_sur(
        &ctx,
        &motif,
        reqwest::Method::POST,
        "/api/v1/reconciliation/accept",
        Some(json!({ "bankAccountId": ctx.temoin, "proposals": lot.clone() })),
    )
    .await;
    assert!(
        vue,
        "le paiement fournisseur n'a pas été vu en attente : {s} {b}"
    );
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(
        refus_du_lot(&b),
        vec![
            (t_regle, CODE.to_string()),
            (t_fournisseur, CODE.to_string())
        ]
    );
    assert_eq!(
        ctx.empreinte().await,
        avant,
        "rien d'écrit, pas même la règle"
    );
    assert_eq!(ctx.etat(t_regle).await, "pending");
    assert_eq!(ctx.etat(t_fournisseur).await, "pending");
    le_meme_lot_passe_sur_un_compte_ordinaire(&ctx, lot, 2).await;
}

/// AC8, rapprochement manuel — vu en attente du rejugement, puis `409`, rien
/// d'écrit. Tue M8.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_un_rapprochement_manuel_rejuge_le_compte_sous_verrou(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let t = ctx.transaction(ctx.temoin, "-50.00").await;
    let avant = ctx.empreinte().await;
    let (vue, s, b) = course(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/reconciliation/manual",
        Some(ctx.corps_manuel(ctx.temoin, t)),
    )
    .await;
    assert!(vue, "le rejugement n'a pas été vu en attente : {s} {b}");
    assert_prestataire(s, &b, ctx.temoin);
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    assert_eq!(ctx.etat(t).await, "pending");
}

/// AC8, éclatement — vu en attente du rejugement, puis `409`, rien d'écrit.
/// Tue M9.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_un_eclatement_rejuge_le_compte_sous_verrou(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let t = ctx.transaction(ctx.temoin, "-50.00").await;
    let avant = ctx.empreinte().await;
    let (vue, s, b) = course(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/reconciliation/split",
        Some(ctx.corps_eclatement(ctx.temoin, t)),
    )
    .await;
    assert!(vue, "le rejugement n'a pas été vu en attente : {s} {b}");
    assert_prestataire(s, &b, ctx.temoin);
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    assert_eq!(ctx.etat(t).await, "pending");
}

/// AC8, rattachement à un règlement — vu en attente du rejugement (après
/// `link_in_tx` réussi), puis `409`, rien d'écrit, transaction en attente.
/// Tue M10.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_un_rattachement_rejuge_le_compte_sous_verrou(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let facture = ctx.facture("2026-06-01").await;
    let sid = ctx
        .regler(facture, ctx.temoin, "108.10", "2026-06-20")
        .await;
    let t = ctx.transaction(ctx.temoin, "108.10").await;
    let avant = ctx.empreinte().await;
    let (vue, s, b) = course(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/reconciliation/transactions/{t}/link"),
        Some(json!({ "settlementId": sid })),
    )
    .await;
    assert!(vue, "le rejugement n'a pas été vu en attente : {s} {b}");
    assert_prestataire(s, &b, ctx.temoin);
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    assert_eq!(ctx.etat(t).await, "pending");
}
