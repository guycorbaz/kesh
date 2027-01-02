//! « Quel geste pour quel paiement » : les gestes du manuel, joués — #2348, #2349, #2350.
//!
//! Chaque test est une ligne du tableau du manuel utilisateur (chapitre
//! « Réconciliation bancaire ») : il part d'une transaction du relevé, joue par
//! l'API le geste conseillé, et vérifie l'**état final** :
//! - la facture est soldée, ou reste due du montant exact attendu ;
//! - le compte de la banque porte ce que dit le relevé ;
//! - la transaction est rapprochée, ou ne l'est pas quand rien n'aboutit ;
//! - aucun second paiement n'est possible, par aucune des voies de Kesh.
//!
//! **Ces tests sont la preuve du manuel.** Un test qui rougit veut dire que le
//! tableau, ou un message de l'écran, conseille un geste qui n'aboutit plus :
//! le texte se corrige avec le code.
//!
//! Les gestes se jouent au rôle `Comptable` ; ceux que Kesh réserve à
//! l'administrateur le disent (`admin`). Pré-requis : MariaDB démarré.

mod common;
#[path = "../../kesh-db/tests/support/loyer.rs"]
mod loyer;

use std::net::SocketAddr;
use std::path::Path;
use std::str::FromStr;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{ReglageAnnee, VatConsideration, VatPeriodicity};
use kesh_db::entities::{
    BankImportSourceFormat, NewBankAccount, NewBankImport, NewBankTransaction,
    VatRegistrationFields,
};
use kesh_db::repositories::{bank_accounts, bank_imports, vat_settings};
use kesh_db::test_fixtures::{
    SeededCompany, disable_rounding_to_5_centimes, mark_onboarding_complete,
    seed_accounting_company,
};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const IBAN_BANQUE: &str = "CH9300762011623852957";
const IBAN_EPARGNE: &str = "CH4431999123000889012";
const IBAN_PAYPAL: &str = "CH5604835012345678009";
const IBAN_FOURNISSEUR: &str = "CH5604835012345678009";

/// Date des factures, puis des mouvements du relevé, sauf mention contraire.
const FACTURE_LE: &str = "2026-06-01";
const RELEVE_LE: &str = "2026-06-20";

// ============================================================
// Serveur, jetons, montage
// ============================================================

struct Ctx {
    pool: MySqlPool,
    base_url: String,
    client: reqwest::Client,
    comptable: String,
    admin: String,
    seeded: SeededCompany,
    banque: i64,
    banque_gl: i64,
    epargne: i64,
    epargne_gl: i64,
    paypal: i64,
    paypal_gl: i64,
    /// 2030 *Acomptes de clients*.
    acomptes: i64,
    /// 1190 *Compte d'attente*.
    attente: i64,
    /// 6900 *Frais divers*, le compte des écarts et des dépenses.
    frais: i64,
    /// 3490 *Frais de rappel*, désigné aux réglages des rappels.
    produit_rappels: i64,
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "e2e-test-admin-password".to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

async fn spawn_app(pool: MySqlPool) -> String {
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
    let app = build_router(state, "nonexistent-static-dir".to_string());
    // Le socket écoute dès `bind` : une requête émise avant `serve` attend, sans échouer.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    format!("http://{addr}")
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

/// Un montant de la réponse, écrit en chaîne ou en nombre.
fn montant(v: &Value) -> Decimal {
    match v {
        Value::String(s) => dec(s),
        Value::Number(n) => dec(&n.to_string()),
        autre => panic!("montant attendu, reçu {autre}"),
    }
}

/// L'empreinte de fichier d'un import (64 caractères hexadécimaux).
fn hash64(seed: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    seed.hash(&mut h);
    format!("{:0>64x}", h.finish())
}

async fn compte(pool: &MySqlPool, company: i64, numero: &str, nom: &str, genre: &str) -> i64 {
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

/// Une société prête : banque (1020), épargne (1030) et solde PayPal en CHF (1025),
/// chacun relié à son compte du plan ; créanciers et produit des rappels désignés.
async fn monter(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    disable_rounding_to_5_centimes(pool, seeded.company_id)
        .await
        .expect("arrondi");
    let c = seeded.company_id;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(seeded.accounts["2000"])
    .bind(c)
    .execute(pool)
    .await
    .unwrap();
    let banque_gl = compte(pool, c, "1020", "Banque", "Asset").await;
    let paypal_gl = compte(pool, c, "1025", "PayPal", "Asset").await;
    let epargne_gl = compte(pool, c, "1030", "Épargne", "Asset").await;
    let attente = compte(pool, c, "1190", "Compte d'attente", "Asset").await;
    let acomptes = compte(pool, c, "2030", "Acomptes de clients", "Liability").await;
    let produit_rappels = compte(pool, c, "3490", "Frais de rappel", "Revenue").await;
    let frais = compte(pool, c, "6900", "Frais divers", "Expense").await;
    sqlx::query("INSERT IGNORE INTO company_dunning_settings (company_id) VALUES (?)")
        .bind(c)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_dunning_settings SET fee_income_account_id = ? WHERE company_id = ?",
    )
    .bind(produit_rappels)
    .bind(c)
    .execute(pool)
    .await
    .unwrap();
    let mut ctx = Ctx {
        base_url: spawn_app(pool.clone()).await,
        client: reqwest::Client::new(),
        comptable: forge_jwt(seeded.admin_user_id, "Comptable", c),
        admin: forge_jwt(seeded.admin_user_id, "Admin", c),
        pool: pool.clone(),
        seeded,
        banque: 0,
        banque_gl,
        epargne: 0,
        epargne_gl,
        paypal: 0,
        paypal_gl,
        acomptes,
        attente,
        frais,
        produit_rappels,
    };
    ctx.banque = ctx.compte_bancaire(IBAN_BANQUE, banque_gl).await;
    ctx.epargne = ctx.compte_bancaire(IBAN_EPARGNE, epargne_gl).await;
    ctx.paypal = ctx.compte_bancaire(IBAN_PAYPAL, paypal_gl).await;
    sqlx::query(
        "UPDATE bank_accounts SET provider = 'paypal', provider_account = 'p' WHERE id = ?",
    )
    .bind(ctx.paypal)
    .execute(pool)
    .await
    .unwrap();
    ctx
}

// ============================================================
// Les gestes
// ============================================================

impl Ctx {
    fn company_id(&self) -> i64 {
        self.seeded.company_id
    }

    async fn requete(
        &self,
        jeton: &str,
        methode: reqwest::Method,
        chemin: &str,
        corps: Option<Value>,
    ) -> (u16, Value) {
        let mut r = self
            .client
            .request(methode, format!("{}{chemin}", self.base_url))
            .bearer_auth(jeton);
        if let Some(c) = corps {
            r = r.json(&c);
        }
        let resp = r.send().await.unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    async fn post(&self, chemin: &str, corps: Value) -> (u16, Value) {
        self.requete(&self.comptable, reqwest::Method::POST, chemin, Some(corps))
            .await
    }

    /// `POST` qui doit aboutir ; rend le corps.
    async fn faire(&self, chemin: &str, corps: Value) -> Value {
        let (s, b) = self.post(chemin, corps).await;
        assert!((200..300).contains(&s), "{chemin} : {s} {b}");
        b
    }

    /// `GET` qui doit aboutir ; rend le corps.
    async fn lire(&self, chemin: &str) -> Value {
        let (s, b) = self
            .requete(&self.comptable, reqwest::Method::GET, chemin, None)
            .await;
        assert_eq!(s, 200, "{chemin} : {b}");
        b
    }

    async fn compte_bancaire(&self, iban: &str, ledger: i64) -> i64 {
        let id = bank_accounts::create(
            &self.pool,
            NewBankAccount {
                company_id: self.company_id(),
                bank_name: "Banque".into(),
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

    async fn contact(&self) -> i64 {
        self.contact_de("Exemple SA").await
    }

    async fn contact_de(&self, nom: &str) -> i64 {
        sqlx::query_scalar(
            "INSERT INTO contacts (company_id, contact_type, name, address, is_client, is_supplier) \
             VALUES (?, 'Entreprise', ?, 'Rue 2\n1000 Lausanne', TRUE, TRUE) RETURNING id",
        )
        .bind(self.company_id())
        .bind(nom)
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }

    /// Une facture client de `total`, datée `le`, saisie et validée.
    async fn facture_client(&self, total: &str, le: &str) -> i64 {
        let contact = self.contact().await;
        self.facture_de(contact, total, le).await
    }

    /// Un loyer sans TVA de `total`, établi depuis un bail de `locataire`, daté `le`.
    async fn loyer_de(&self, locataire: i64, total: &str, le: &str) -> i64 {
        let id = self.facture_de(locataire, total, le).await;
        loyer::en_loyer(&self.pool, id).await;
        id
    }

    async fn facture_de(&self, contact: i64, total: &str, le: &str) -> i64 {
        let b = self
            .faire(
                "/api/v1/invoices",
                json!({
                    "contactId": contact,
                    "date": le,
                    "dueDate": le,
                    "lines": [{ "description": "Conseil", "quantity": "1",
                                "unitPrice": total, "vatRate": "0.00" }]
                }),
            )
            .await;
        let id = b["id"].as_i64().unwrap();
        let (s, b) = self
            .requete(
                &self.comptable,
                reqwest::Method::POST,
                &format!("/api/v1/invoices/{id}/validate"),
                None,
            )
            .await;
        assert_eq!(s, 200, "validation : {b}");
        id
    }

    /// Une facture fournisseur de `total`, datée `le`, saisie et validée, payable par lot.
    async fn facture_fournisseur(&self, total: &str, le: &str) -> i64 {
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM supplier_invoices")
            .fetch_one(&self.pool)
            .await
            .unwrap();
        let b = self
            .faire(
                "/api/v1/supplier-invoices",
                json!({
                    "contactId": self.contact().await,
                    "supplierInvoiceNumber": format!("F-{n}"),
                    "invoiceDate": le,
                    "creditorIban": IBAN_FOURNISSEUR,
                    "lines": [{ "description": "Achat", "quantity": "1", "unitPrice": total,
                                "vatRate": "0", "expenseAccountId": self.seeded.accounts["4000"] }]
                }),
            )
            .await;
        let id = b["id"].as_i64().unwrap();
        self.faire(
            &format!("/api/v1/supplier-invoices/{id}/validate"),
            json!({ "version": b["version"] }),
        )
        .await;
        id
    }

    /// Une ligne du relevé de `bank`, importée, en attente.
    async fn mouvement(&self, bank: i64, montant: &str, le: &str) -> i64 {
        self.mouvement_de("Payeur inconnu", bank, montant, le).await
    }

    /// La même ligne, au nom de ce payeur.
    async fn mouvement_de(&self, payeur: &str, bank: i64, montant: &str, le: &str) -> i64 {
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
                statement_id: Some(format!("G-{cle}")),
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
                details: "Mouvement".into(),
                end_to_end_id: None,
                transaction_id: None,
                counterparty_iban: None,
                counterparty_name: Some(payeur.into()),
                counterparty_email: None,
                provider_type: None,
            }],
        )
        .await
        .expect("import");
        tx.commit().await.unwrap();
        txs[0].id
    }

    /// La ligne de `tx` sur la page de réconciliation de la banque.
    async fn ligne(&self, tx: i64) -> Value {
        let b = self
            .lire(&format!(
                "/api/v1/reconciliation/proposals?bankAccountId={}",
                self.banque
            ))
            .await;
        b["proposals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["bankTransactionId"] == tx)
            .cloned()
            .unwrap_or_else(|| panic!("ligne {tx} absente : {b}"))
    }

    /// Les factures proposées sur la ligne, sous `champ` (`invoiceId`, `supplierInvoiceId`).
    async fn proposees(&self, tx: i64, champ: &str) -> Vec<i64> {
        self.ligne(tx).await["candidates"]
            .as_array()
            .map(|v| v.iter().filter_map(|c| c[champ].as_i64()).collect())
            .unwrap_or_default()
    }

    /// *Accepter* une proposition ; rend `(acceptée, refusée)`, l'une des deux `Null`.
    ///
    /// Ne confirme rien : une écriture semblable (#2370) fait refuser la proposition, et un
    /// test qui n'en attend pas rougit ([`Self::accepter_en_confirmant`] sinon).
    async fn accepter(&self, proposition: Value) -> (Value, Value) {
        let (s, b) = self
            .post(
                "/api/v1/reconciliation/accept",
                json!({ "bankAccountId": self.banque, "proposals": [proposition] }),
            )
            .await;
        assert_eq!(s, 200, "{b}");
        (b["accepted"][0].clone(), b["failed"][0].clone())
    }

    /// #2370 — le même geste, quand une écriture semblable existe : refusé une première fois,
    /// avec les écritures que la ligne montre, puis confirmé. Rend l'issue du geste confirmé ;
    /// rougit si le premier envoi n'est pas refusé pour cette raison.
    async fn accepter_en_confirmant(&self, mut proposition: Value) -> (Value, Value) {
        let (ok, refus) = self.accepter(proposition.clone()).await;
        assert_refuse(
            (ok, refus.clone()),
            "RECONCILIATION_POSSIBLY_ALREADY_BOOKED",
        );
        let tx = proposition["bankTransactionId"].as_i64().unwrap();
        let montrees = self.ligne(tx).await["alreadyBooked"]["journalEntryIds"].clone();
        assert_eq!(refus["details"]["journalEntryIds"], montrees, "{refus}");
        assert!(!montrees.as_array().unwrap().is_empty(), "{refus}");
        proposition["acknowledgedEntryIds"] = montrees;
        self.accepter(proposition).await
    }

    async fn accepter_client(&self, tx: i64, facture: i64) -> (Value, Value) {
        self.accepter(une_client(tx, facture)).await
    }

    async fn accepter_fournisseur(&self, tx: i64, facture: i64) -> (Value, Value) {
        self.accepter(une_fournisseur(tx, facture)).await
    }

    /// *Régler des factures…* pour des factures clients.
    async fn grouper_clients(&self, tx: i64, ids: &[i64], ecart: Option<i64>) -> (Value, Value) {
        self.accepter(groupe_clients(tx, ids, ecart)).await
    }

    /// *Régler des factures…* pour des factures fournisseur.
    async fn grouper_fournisseurs(
        &self,
        tx: i64,
        ids: &[i64],
        ecart: Option<i64>,
    ) -> (Value, Value) {
        self.accepter(groupe_fournisseurs(tx, ids, ecart)).await
    }

    /// *Écriture manuelle* sur la ligne.
    async fn ecriture_manuelle(&self, bank: i64, tx: i64, contrepartie: i64) -> i64 {
        self.faire(
            "/api/v1/reconciliation/manual",
            json!({ "bankAccountId": bank, "bankTransactionId": tx,
                    "counterpartyAccountId": contrepartie }),
        )
        .await["journalEntryId"]
            .as_i64()
            .unwrap()
    }

    /// Une écriture saisie au journal.
    async fn journal(&self, debit: i64, credit: i64, montant: &str, le: &str) -> i64 {
        self.faire(
            "/api/v1/journal-entries",
            json!({
                "entryDate": le, "journal": "Banque", "description": "Saisie au journal",
                "lines": [{ "accountId": debit, "debit": montant, "credit": "0" },
                          { "accountId": credit, "debit": "0", "credit": montant }],
            }),
        )
        .await["id"]
            .as_i64()
            .unwrap()
    }

    /// *Modifier* une écriture saisie : ses deux lignes, à la même date.
    async fn modifier_ecriture(
        &self,
        ecriture: i64,
        debit: i64,
        credit: i64,
        montant: &str,
    ) -> (u16, Value) {
        let version: i32 = sqlx::query_scalar("SELECT version FROM journal_entries WHERE id = ?")
            .bind(ecriture)
            .fetch_one(&self.pool)
            .await
            .unwrap();
        self.requete(
            &self.comptable,
            reqwest::Method::PUT,
            &format!("/api/v1/journal-entries/{ecriture}"),
            Some(json!({
                "entryDate": RELEVE_LE, "journal": "Banque", "description": "Saisie corrigée",
                "version": version,
                "lines": [{ "accountId": debit, "debit": montant, "credit": "0" },
                          { "accountId": credit, "debit": "0", "credit": montant }],
            })),
        )
        .await
    }

    /// *Supprimer* une écriture saisie.
    async fn supprimer_ecriture(&self, ecriture: i64) -> (u16, Value) {
        self.requete(
            &self.comptable,
            reqwest::Method::DELETE,
            &format!("/api/v1/journal-entries/{ecriture}"),
            None,
        )
        .await
    }

    /// *Solder le reste* d'une facture client, en perte sur le compte des frais.
    async fn solder_le_reste(&self, facture: i64) {
        sqlx::query(
            "UPDATE company_invoice_settings SET default_bad_debt_account_id = ? \
             WHERE company_id = ?",
        )
        .bind(self.frais)
        .bind(self.company_id())
        .execute(&self.pool)
        .await
        .unwrap();
        let version = common::invoice_version(&self.pool, facture).await;
        self.faire(
            &format!("/api/v1/invoices/{facture}/write-off"),
            json!({ "nature": "bad_debt", "settledOn": RELEVE_LE, "version": version }),
        )
        .await;
    }

    /// *Enregistrer un règlement* sur la fiche d'une facture client.
    async fn enregistrer_reglement(
        &self,
        facture: i64,
        moyen: Value,
        montant: &str,
        le: &str,
    ) -> (u16, Value) {
        let mut corps = moyen;
        corps["amount"] = json!(montant);
        corps["settledOn"] = json!(le);
        corps["version"] = json!(common::invoice_version(&self.pool, facture).await);
        self.post(&format!("/api/v1/invoices/{facture}/settlements"), corps)
            .await
    }

    /// Le règlement, qui doit aboutir ; rend son écriture.
    async fn regler_client(&self, facture: i64, moyen: Value, montant: &str, le: &str) -> i64 {
        let (s, b) = self
            .enregistrer_reglement(facture, moyen, montant, le)
            .await;
        assert_eq!(s, 200, "règlement : {b}");
        b["journalEntryId"].as_i64().unwrap()
    }

    /// *Annuler le règlement* sur la fiche d'une facture client.
    async fn annuler_reglement_client(&self, facture: i64, ecriture: i64) {
        let id = self.reglement_de(ecriture).await;
        self.faire(
            &format!("/api/v1/invoices/{facture}/settlements/{id}/cancel"),
            json!({}),
        )
        .await;
    }

    async fn reglement_de(&self, ecriture: i64) -> i64 {
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
            .bind(ecriture)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    /// *Payer* sur la fiche d'une facture fournisseur ; rend l'écriture du paiement.
    async fn payer(&self, facture: i64, moyen: Value, le: &str) -> i64 {
        let mut corps = moyen;
        corps["paymentDate"] = json!(le);
        self.faire(&format!("/api/v1/supplier-invoices/{facture}/pay"), corps)
            .await["settlementJournalEntryId"]
            .as_i64()
            .unwrap()
    }

    async fn annuler_paiement(&self, facture: i64) -> (u16, Value) {
        self.post(
            &format!("/api/v1/supplier-invoices/{facture}/settlement/cancel"),
            json!({}),
        )
        .await
    }

    /// Les écritures offertes par *Rattacher à une écriture existante*.
    async fn ecritures_offertes(&self, tx: i64) -> Vec<i64> {
        self.lire(&format!(
            "/api/v1/reconciliation/transactions/{tx}/entry-candidates"
        ))
        .await["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["journalEntryId"].as_i64().unwrap())
            .collect()
    }

    /// Les règlements clients offerts par la même fenêtre.
    async fn reglements_offerts(&self, tx: i64) -> Vec<i64> {
        self.lire(&format!(
            "/api/v1/reconciliation/transactions/{tx}/link-candidates"
        ))
        .await["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["settlementId"].as_i64().unwrap())
            .collect()
    }

    /// *Rattacher à une écriture existante*, l'écriture étant offerte par la fenêtre.
    async fn rattacher(&self, tx: i64, ecriture: i64) {
        assert!(
            self.ecritures_offertes(tx).await.contains(&ecriture),
            "l'écriture {ecriture} doit être offerte"
        );
        self.faire(
            &format!("/api/v1/reconciliation/transactions/{tx}/link-entry"),
            json!({ "journalEntryId": ecriture }),
        )
        .await;
    }

    /// *Rattacher* à un règlement de facture client, offert par la fenêtre.
    async fn rattacher_reglement(&self, tx: i64, ecriture: i64) {
        let id = self.reglement_de(ecriture).await;
        assert!(
            self.reglements_offerts(tx).await.contains(&id),
            "le règlement doit être offert"
        );
        self.faire(
            &format!("/api/v1/reconciliation/transactions/{tx}/link"),
            json!({ "settlementId": id }),
        )
        .await;
    }

    /// *Annuler le rapprochement*, dans le détail de l'import.
    async fn annuler_rapprochement(&self, tx: i64) -> (u16, Value) {
        self.post(
            &format!("/api/v1/reconciliation/transactions/{tx}/cancel"),
            json!({}),
        )
        .await
    }

    async fn rejeter(&self, tx: i64) {
        let b = self
            .faire(
                "/api/v1/reconciliation/reject",
                json!({ "bankAccountId": self.banque, "bankTransactionIds": [tx] }),
            )
            .await;
        assert_eq!(b["rejected"].as_array().unwrap().len(), 1, "{b}");
    }

    /// *Créer un lot de virements* ; rend le corps (`batch`, `failed`).
    async fn creer_lot(&self, factures: &[i64]) -> Value {
        self.faire(
            "/api/v1/payment-batches",
            json!({ "bankAccountId": self.banque, "requestedExecutionDate": RELEVE_LE,
                    "supplierInvoiceIds": factures }),
        )
        .await
    }

    async fn lot(&self, factures: &[i64]) -> i64 {
        let b = self.creer_lot(factures).await;
        assert_eq!(b["failed"], json!([]), "{b}");
        b["batch"]["id"].as_i64().unwrap()
    }

    /// Un lot dont le fichier a été téléchargé, comme s'il partait à la banque.
    async fn lot_transmis(&self, factures: &[i64]) -> i64 {
        let lot = self.lot(factures).await;
        let r = self
            .client
            .get(format!(
                "{}/api/v1/payment-batches/{lot}/pain001",
                self.base_url
            ))
            .bearer_auth(&self.comptable)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 200);
        lot
    }

    async fn confirmer_lot(&self, lot: i64, le: &str) {
        self.faire(
            &format!("/api/v1/payment-batches/{lot}/confirm"),
            json!({ "paymentDate": le }),
        )
        .await;
    }

    /// Un administrateur annule le lot téléchargé, avec la déclaration `motif` :
    /// `debit_on_statement` (le débit du lot est au relevé) ou `payments_rejected`
    /// (aucun paiement du lot n'est parti). Le Comptable, lui, est refusé.
    async fn annuler_lot_transmis(&self, lot: i64, motif: &str) {
        let chemin = format!("/api/v1/payment-batches/{lot}/cancel-declared");
        let corps = json!({ "declaration": motif, "confirmed": true });
        assert_erreur(self.post(&chemin, corps.clone()).await, 403, "FORBIDDEN");
        let (s, b) = self
            .requete(&self.admin, reqwest::Method::POST, &chemin, Some(corps))
            .await;
        assert_eq!(s, 200, "{b}");
    }

    /// *Annuler le lot*, tant que son fichier n'a pas été téléchargé.
    async fn annuler_lot(&self, lot: i64) {
        self.faire(&format!("/api/v1/payment-batches/{lot}/cancel"), json!({}))
            .await;
    }

    /// Un administrateur libère une facture que la banque n'a pas payée. Le Comptable,
    /// lui, est refusé.
    async fn liberer(&self, lot: i64, facture: i64) {
        let chemin = format!("/api/v1/payment-batches/{lot}/items/{facture}/release");
        let corps = json!({ "confirmed": true });
        assert_erreur(self.post(&chemin, corps.clone()).await, 403, "FORBIDDEN");
        let (s, b) = self
            .requete(&self.admin, reqwest::Method::POST, &chemin, Some(corps))
            .await;
        assert_eq!(s, 200, "{b}");
    }

    /// Clôt l'exercice des mouvements au 30.06.2026 et en ouvre un second, qui porte la
    /// date du jour (en SQL : la clôture elle-même n'est pas le sujet).
    async fn clore_et_ouvrir_le_suivant(&self) {
        sqlx::query(
            "UPDATE fiscal_years SET status = 'Closed', end_date = '2026-06-30' WHERE id = ?",
        )
        .bind(self.seeded.fiscal_year_id)
        .execute(&self.pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
             VALUES (?, 'Suivant', '2026-07-01', '2099-12-31', 'Open')",
        )
        .bind(self.company_id())
        .execute(&self.pool)
        .await
        .unwrap();
    }

    /// Un rappel de `frais`, envoyé sur la facture.
    async fn rappel(&self, facture: i64, frais: &str) {
        sqlx::query(
            "INSERT INTO invoice_reminders \
             (company_id, invoice_id, level_number, fee_amount, sent_at, channel, subject, body) \
             VALUES (?, ?, 2, ?, '2026-06-10 09:00:00', 'manual', 'Rappel', 'Rappel')",
        )
        .bind(self.company_id())
        .bind(facture)
        .bind(dec(frais))
        .execute(&self.pool)
        .await
        .unwrap();
    }

    // --------------------------------------------------------
    // L'état final
    // --------------------------------------------------------

    /// Le solde d'un compte du plan (débits moins crédits), jusqu'à `le` compris.
    async fn solde_au(&self, compte: i64, le: &str) -> Decimal {
        sqlx::query_scalar::<_, Option<Decimal>>(
            "SELECT SUM(l.debit - l.credit) FROM journal_entry_lines l \
             JOIN journal_entries e ON e.id = l.entry_id \
             WHERE l.account_id = ? AND e.entry_date <= ?",
        )
        .bind(compte)
        .bind(d(le))
        .fetch_one(&self.pool)
        .await
        .unwrap()
        .unwrap_or_default()
    }

    async fn assert_solde(&self, compte: i64, attendu: &str) {
        assert_eq!(
            self.solde_au(compte, "2030-12-31").await,
            dec(attendu),
            "solde du compte {compte}"
        );
    }

    async fn assert_statut(&self, tx: i64, attendu: &str) {
        let (statut, rejetee): (String, bool) = sqlx::query_as(
            "SELECT status, auto_match_rejected_at IS NOT NULL FROM bank_transactions WHERE id = ?",
        )
        .bind(tx)
        .fetch_one(&self.pool)
        .await
        .unwrap();
        let lu = if rejetee { "rejetée" } else { statut.as_str() };
        assert_eq!(lu, attendu, "transaction {tx}");
    }

    async fn assert_reste_du(&self, facture: i64, attendu: &str) {
        let b = self.lire(&format!("/api/v1/invoices/{facture}")).await;
        assert_eq!(montant(&b["amountDue"]), dec(attendu), "{b}");
    }

    async fn statut_fournisseur(&self, facture: i64) -> String {
        self.lire(&format!("/api/v1/supplier-invoices/{facture}"))
            .await["status"]
            .as_str()
            .unwrap()
            .to_string()
    }

    /// La facture client est soldée, et aucune voie n'enregistre un second paiement :
    /// ni la fiche, ni une proposition, ni *Régler des factures…*
    async fn assert_client_solde(&self, facture: i64, total: &str) {
        self.juger_client_solde(facture, total, false).await;
    }

    /// [`Self::assert_client_solde`], quand l'écriture du paiement, au montant `total`, n'est
    /// pas rapprochée : elle ressemble au second paiement, que l'utilisateur confirme (#2370).
    async fn assert_client_solde_non_rapproche(&self, facture: i64, total: &str) {
        self.juger_client_solde(facture, total, true).await;
    }

    /// [`Self::accepter`], ou [`Self::accepter_en_confirmant`] si `semblable`.
    async fn accepter_selon(&self, semblable: bool, proposition: Value) -> (Value, Value) {
        if semblable {
            self.accepter_en_confirmant(proposition).await
        } else {
            self.accepter(proposition).await
        }
    }

    async fn juger_client_solde(&self, facture: i64, total: &str, semblable: bool) {
        self.assert_reste_du(facture, "0").await;
        let (s, b) = self
            .enregistrer_reglement(facture, virement(self.banque), "1.00", RELEVE_LE)
            .await;
        assert_erreur((s, b), 400, "INVALID_INPUT");
        let tx = self.mouvement(self.banque, total, RELEVE_LE).await;
        assert!(!self.proposees(tx, "invoiceId").await.contains(&facture));
        assert_motif(
            self.accepter_selon(semblable, une_client(tx, facture))
                .await,
            "invoice_already_paid",
        );
        assert_motif(
            self.accepter_selon(semblable, groupe_clients(tx, &[facture], Some(self.frais)))
                .await,
            "invoice_already_paid",
        );
    }

    /// La facture fournisseur est payée, et aucune voie ne la paie une seconde fois :
    /// ni la fiche, ni un lot, ni une proposition, ni *Régler des factures…*
    async fn assert_fournisseur_paye(&self, facture: i64, total: &str) {
        self.juger_fournisseur_paye(facture, total, false).await;
    }

    /// [`Self::assert_fournisseur_paye`], quand l'écriture du paiement, au montant `total`,
    /// n'est pas rapprochée (#2370).
    async fn assert_fournisseur_paye_non_rapproche(&self, facture: i64, total: &str) {
        self.juger_fournisseur_paye(facture, total, true).await;
    }

    async fn juger_fournisseur_paye(&self, facture: i64, total: &str, semblable: bool) {
        assert_eq!(self.statut_fournisseur(facture).await, "paid");
        let mut corps = virement(self.banque);
        corps["paymentDate"] = json!(RELEVE_LE);
        let (s, b) = self
            .post(&format!("/api/v1/supplier-invoices/{facture}/pay"), corps)
            .await;
        assert_erreur((s, b), 409, "ILLEGAL_STATE_TRANSITION");
        let b = self.creer_lot(&[facture]).await;
        assert!(b["batch"].is_null(), "aucun lot : {b}");
        let tx = self
            .mouvement(self.banque, &format!("-{total}"), RELEVE_LE)
            .await;
        assert!(
            !self
                .proposees(tx, "supplierInvoiceId")
                .await
                .contains(&facture)
        );
        assert_motif(
            self.accepter_selon(semblable, une_fournisseur(tx, facture))
                .await,
            "supplier_invoice_not_open",
        );
        assert_motif(
            self.accepter_selon(
                semblable,
                groupe_fournisseurs(tx, &[facture], Some(self.frais)),
            )
            .await,
            "supplier_invoice_not_open",
        );
    }
}

fn une_client(tx: i64, facture: i64) -> Value {
    json!({ "type": "invoice", "bankTransactionId": tx, "invoiceId": facture })
}

fn une_fournisseur(tx: i64, facture: i64) -> Value {
    json!({ "type": "supplier_invoice", "bankTransactionId": tx, "supplierInvoiceId": facture })
}

fn groupe_clients(tx: i64, ids: &[i64], ecart: Option<i64>) -> Value {
    json!({ "type": "invoice_group", "bankTransactionId": tx,
            "invoiceIds": ids, "differenceAccountId": ecart })
}

fn groupe_fournisseurs(tx: i64, ids: &[i64], ecart: Option<i64>) -> Value {
    json!({ "type": "supplier_invoice_group", "bankTransactionId": tx,
            "supplierInvoiceIds": ids, "differenceAccountId": ecart })
}

/// *Virement bancaire*, sur ce compte bancaire.
fn virement(bank: i64) -> Value {
    json!({ "settlementType": "bank_transfer", "bankAccountId": bank })
}

/// *Compte interne* (fournisseur), *Espèces ou autre compte* (client).
fn compte_interne(compte: i64) -> Value {
    json!({ "settlementType": "internal_account", "accountId": compte })
}

fn assert_accepte((ok, refus): (Value, Value)) {
    assert!(refus.is_null(), "refusé : {refus}");
    assert!(!ok.is_null(), "accepté attendu");
}

fn assert_refuse((ok, refus): (Value, Value), code: &str) {
    assert!(ok.is_null(), "refus attendu : {ok}");
    assert_eq!(refus["errorCode"], code, "{refus}");
}

/// Un refus de la requête entière : son statut **et** son code.
fn assert_erreur((statut, corps): (u16, Value), attendu: u16, code: &str) {
    assert_eq!(
        (statut, corps["error"]["code"].as_str()),
        (attendu, Some(code)),
        "{corps}"
    );
}

fn assert_motif((ok, refus): (Value, Value), motif: &str) {
    assert!(ok.is_null(), "refus attendu : {ok}");
    assert_eq!(refus["details"]["reason"], motif, "{refus}");
}

// ============================================================
// Un paiement de client
// ============================================================

/// Une facture, montant exact : la proposition s'accepte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_montant_exact_propose(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    assert_eq!(c.proposees(tx, "invoiceId").await, [f]);
    assert_accepte(c.accepter_client(tx, f).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "100.00").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Une facture et **tous** ses frais de rappel : *Régler des factures…*, ou *Accepter* si
/// Kesh la propose — même quand ni la référence ni le nom du payeur ne la désignent :
/// l'acceptation note le montant avec les frais, comme la proposition (Story 116-2b).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_facture_et_tous_les_frais_de_rappel(pool: MySqlPool) {
    let c = monter(&pool).await;
    for (accepter, banque, frais) in [(true, "120.00", "-20.00"), (false, "240.00", "-40.00")] {
        let f = c.facture_client("100.00", FACTURE_LE).await;
        c.rappel(f, "20.00").await;
        let tx = c.mouvement(c.banque, "120.00", RELEVE_LE).await;
        assert_eq!(c.proposees(tx, "invoiceId").await, [f]);
        assert_accepte(if accepter {
            c.accepter_client(tx, f).await
        } else {
            c.grouper_clients(tx, &[f], None).await
        });
        c.assert_statut(tx, "reconciled").await;
        c.assert_solde(c.banque_gl, banque).await;
        c.assert_solde(c.produit_rappels, frais).await;
        c.assert_client_solde(f, "100.00").await;
    }
}

/// La QR d'un rappel remplacé, à frais plus hauts : 110.00 reçus, 105.00 réclamés. La fiche
/// refuse les 110.00, et 105.00 réglés sur la fiche ne se rattachent pas à la ligne.
/// *Régler des factures…* solde la facture, ses frais compris, et l'écart.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_paye_la_qr_d_un_rappel_remplace(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    c.rappel(f, "5.00").await;
    let tx = c.mouvement(c.banque, "110.00", RELEVE_LE).await;
    assert_erreur(
        c.enregistrer_reglement(f, virement(c.banque), "110.00", RELEVE_LE)
            .await,
        400,
        "INVALID_INPUT",
    );
    let e = c
        .regler_client(f, virement(c.banque), "105.00", RELEVE_LE)
        .await;
    assert!(c.reglements_offerts(tx).await.is_empty());
    assert!(c.ecritures_offertes(tx).await.is_empty());
    c.annuler_reglement_client(f, e).await;

    assert_accepte(c.grouper_clients(tx, &[f], Some(c.frais)).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "110.00").await;
    c.assert_solde(c.produit_rappels, "-5.00").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Une facture, montant exact, payée si tard que Kesh ne la propose pas : le règlement
/// sur la fiche, puis le rattachement. *Régler des factures…* refuse, faute d'écart.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_montant_exact_non_propose(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", "2026-03-01").await;
    let tx = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    assert!(c.proposees(tx, "invoiceId").await.is_empty());
    assert!(c.reglements_offerts(tx).await.is_empty(), "fenêtre vide");
    assert!(c.ecritures_offertes(tx).await.is_empty(), "fenêtre vide");
    assert_motif(c.grouper_clients(tx, &[f], None).await, "too_few");

    let e = c
        .regler_client(f, virement(c.banque), "100.00", RELEVE_LE)
        .await;
    c.rattacher_reglement(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "100.00").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Une facture payée en deux fois : chaque montant reçu se règle sur la fiche, puis se
/// rattache. La facture reste due du reste, puis est soldée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_paiement_partiel(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    for (recu, reste) in [("40.00", "60.00"), ("60.00", "0")] {
        let tx = c.mouvement(c.banque, recu, RELEVE_LE).await;
        let e = c
            .regler_client(f, virement(c.banque), recu, RELEVE_LE)
            .await;
        c.rattacher_reglement(tx, e).await;
        c.assert_statut(tx, "reconciled").await;
        c.assert_reste_du(f, reste).await;
    }
    c.assert_solde(c.banque_gl, "100.00").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Une facture à un petit écart près, dans les deux sens : *Régler des factures…*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_petit_ecart(pool: MySqlPool) {
    let c = monter(&pool).await;
    for (recu, total) in [("99.97", "100.00"), ("203.00", "200.00")] {
        let f = c.facture_client(total, FACTURE_LE).await;
        let tx = c.mouvement(c.banque, recu, RELEVE_LE).await;
        assert_accepte(c.grouper_clients(tx, &[f], Some(c.frais)).await);
        c.assert_statut(tx, "reconciled").await;
        c.assert_client_solde(f, total).await;
    }
    c.assert_solde(c.banque_gl, "302.97").await;
}

/// Un client a payé 4.00 de moins, au-delà du seuil d'arrondi : la fenêtre *Régler des
/// factures…* enchaîne le règlement du montant reçu, le rattachement et le solde du
/// reste **en perte**. La facture est soldée : ce manque ne se réclame plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_manque_abandonne_au_dela_du_seuil(pool: MySqlPool) {
    let c = monter(&pool).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_bad_debt_account_id = ? WHERE company_id = ?",
    )
    .bind(c.frais)
    .bind(c.company_id())
    .execute(&pool)
    .await
    .unwrap();
    let f = c.facture_client("200.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "196.00", RELEVE_LE).await;
    let e = c
        .regler_client(f, virement(c.banque), "196.00", RELEVE_LE)
        .await;
    c.rattacher_reglement(tx, e).await;
    c.assert_reste_du(f, "4.00").await;
    let version = common::invoice_version(&pool, f).await;
    c.faire(
        &format!("/api/v1/invoices/{f}/write-off"),
        json!({ "nature": "bad_debt", "settledOn": RELEVE_LE, "version": version }),
    )
    .await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "196.00").await;
    c.assert_solde(c.frais, "4.00").await;
    c.assert_client_solde(f, "200.00").await;
}

/// Le reste d'une facture a été soldé sans paiement, puis le client l'a payé : *Annuler le
/// solde*, puis le tableau.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_paye_un_reste_deja_solde(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    c.solder_le_reste(f).await;
    let tx = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    let solde: i64 = sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE invoice_id = ?")
        .bind(f)
        .fetch_one(&pool)
        .await
        .unwrap();
    c.faire(
        &format!("/api/v1/invoices/{f}/settlements/{solde}/cancel"),
        json!({}),
    )
    .await;
    assert_accepte(c.accepter_client(tx, f).await);
    c.assert_solde(c.frais, "0").await;
    c.assert_solde(c.banque_gl, "100.00").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Le client a versé quelques centimes de trop et le règlement est déjà rattaché : l'écart
/// se passe au journal, entre la banque et le compte des différences d'arrondi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_centimes_de_trop_apres_rattachement(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("99.97", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    let e = c
        .regler_client(f, virement(c.banque), "99.97", RELEVE_LE)
        .await;
    c.rattacher_reglement(tx, e).await;
    c.assert_solde(c.banque_gl, "99.97").await;
    c.journal(c.banque_gl, c.frais, "0.03", RELEVE_LE).await;
    c.assert_solde(c.banque_gl, "100.00").await;
    c.assert_client_solde(f, "99.97").await;
}

/// Kesh ne compare pas un règlement par le 2030 à ce que le client y a versé : réglée pour
/// plus que le reçu, la facture passe « payée » et le 2030 montre une créance.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_regle_par_acompte_au_dela_du_recu(pool: MySqlPool) {
    let c = monter(&pool).await;
    let tx = c.mouvement(c.banque, "60.00", RELEVE_LE).await;
    c.ecriture_manuelle(c.banque, tx, c.acomptes).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    c.regler_client(f, compte_interne(c.acomptes), "100.00", RELEVE_LE)
        .await;
    c.assert_solde(c.acomptes, "40.00").await;
}

/// Une facture et une partie de ses frais de rappel : *Régler des factures…*, sans
/// compte d'écart. La facture est soldée, le reste des frais demeure.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_frais_de_rappel_payes_en_partie(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    c.rappel(f, "20.00").await;
    let tx = c.mouvement(c.banque, "108.00", RELEVE_LE).await;
    assert_accepte(c.grouper_clients(tx, &[f], None).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "108.00").await;
    c.assert_solde(c.produit_rappels, "-8.00").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Une facture payée nettement en trop : le tout au 2030, puis la facture réglée par
/// ce compte. Le surplus reste au 2030.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_paye_nettement_en_trop(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "150.00", RELEVE_LE).await;
    assert_refuse(
        c.grouper_clients(tx, &[f], Some(c.frais)).await,
        "RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE",
    );
    c.ecriture_manuelle(c.banque, tx, c.acomptes).await;
    c.assert_reste_du(f, "100.00").await;
    c.regler_client(f, compte_interne(c.acomptes), "100.00", RELEVE_LE)
        .await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "150.00").await;
    c.assert_solde(c.acomptes, "-50.00").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Un paiement reçu avant la facture : le tout au 2030, puis, la facture validée, son
/// règlement par ce compte, à la date de la facture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_paye_avant_la_facture(pool: MySqlPool) {
    let c = monter(&pool).await;
    let tx = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    c.ecriture_manuelle(c.banque, tx, c.acomptes).await;
    let f = c.facture_client("100.00", "2026-07-10").await;
    // Pas avant la date de la facture.
    assert_erreur(
        c.enregistrer_reglement(f, compte_interne(c.acomptes), "100.00", RELEVE_LE)
            .await,
        400,
        "INVALID_INPUT",
    );
    c.regler_client(f, compte_interne(c.acomptes), "100.00", "2026-07-10")
        .await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "100.00").await;
    c.assert_solde(c.acomptes, "0").await;
    c.assert_reste_du(f, "0").await;
}

/// Un loyer payé en moins, au nom de son locataire : *Accepter*, et ce qui manque reste
/// dû. Son complément s'accepte de même, et solde le loyer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_paye_en_moins_reste_du(pool: MySqlPool) {
    let c = monter(&pool).await;
    let locataire = c.contact_de("Jeanne Duval").await;
    let l = c.loyer_de(locataire, "1500.00", FACTURE_LE).await;
    for (recu, reste) in [("1300.00", "200.00"), ("200.00", "0")] {
        let tx = c
            .mouvement_de("Jeanne Duval", c.banque, recu, RELEVE_LE)
            .await;
        assert_eq!(c.proposees(tx, "invoiceId").await, [l], "{recu}");
        assert_accepte(c.accepter_client(tx, l).await);
        c.assert_statut(tx, "reconciled").await;
        c.assert_reste_du(l, reste).await;
    }
    c.assert_solde(c.banque_gl, "1500.00").await;
    c.assert_client_solde(l, "1500.00").await;
}

/// Le même geste, sans raccourci : un vrai bail, saisi avec son immeuble et son objet, le
/// loyer du mois préparé puis validé par lot, et le virement accepté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_d_un_vrai_bail_paye_en_moins(pool: MySqlPool) {
    let c = monter(&pool).await;
    let locataire = c.contact_de("Jeanne Duval").await;
    let loyers = compte(&pool, c.company_id(), "3400", "Loyers", "Revenue").await;
    let immeuble = c
        .faire("/api/v1/buildings", json!({ "name": "Lac 4" }))
        .await["id"]
        .clone();
    let objet = c
        .faire(
            &format!("/api/v1/buildings/{immeuble}/units"),
            json!({ "label": "Appartement 1" }),
        )
        .await["id"]
        .clone();
    let bail = c
        .faire(
            "/api/v1/leases",
            json!({
                "contactId": locataire, "unitId": objet, "startDate": "2026-01-01",
                "rentAccountId": loyers,
                "amounts": [{ "validFrom": "2026-01-01", "rentAmount": "1500.00" }]
            }),
        )
        .await;
    let lot = c
        .faire(
            "/api/v1/leases/invoices/prepare",
            json!({ "month": "2026-06" }),
        )
        .await;
    assert_eq!(lot["failed"], json!([]), "{lot}");
    assert_eq!(lot["accepted"][0]["leaseId"], bail["id"], "{lot}");
    let l = lot["accepted"][0]["invoiceId"].as_i64().unwrap();
    let vue = c.lire(&format!("/api/v1/invoices/{l}")).await;
    let lot = c
        .faire(
            "/api/v1/leases/invoices/validate",
            json!({ "invoices": [{ "invoiceId": l, "version": vue["version"] }] }),
        )
        .await;
    assert_eq!(lot["failed"], json!([]), "{lot}");
    c.assert_reste_du(l, "1500.00").await;

    let tx = c
        .mouvement_de("Jeanne Duval", c.banque, "1300.00", RELEVE_LE)
        .await;
    assert_eq!(c.proposees(tx, "invoiceId").await, [l]);
    assert_accepte(c.accepter_client(tx, l).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "1300.00").await;
    c.assert_reste_du(l, "200.00").await;
}

/// Un loyer payé en moins que Kesh ne propose pas : *Régler des factures…*, avec cette
/// seule facture, enregistre le montant reçu puis le rattache (`settleKeepingRest`). Le
/// geste groupé du serveur, lui, solderait le loyer : la fenêtre ne l'envoie pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_paye_en_moins_non_propose(pool: MySqlPool) {
    let c = monter(&pool).await;
    let locataire = c.contact_de("Jeanne Duval").await;
    let l = c.loyer_de(locataire, "1500.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "1300.00", RELEVE_LE).await;
    assert!(c.proposees(tx, "invoiceId").await.is_empty());
    let e = c
        .regler_client(l, virement(c.banque), "1300.00", RELEVE_LE)
        .await;
    c.rattacher_reglement(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "1300.00").await;
    c.assert_reste_du(l, "200.00").await;
}

/// Un loyer déjà payé, sur un autre compte de la société, un autre mois étant ouvert : le
/// virement propose cet autre mois, qui s'accepte. Chaque banque porte ce qu'elle a reçu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_deja_paye_un_autre_mois_ouvert(pool: MySqlPool) {
    let c = monter(&pool).await;
    let locataire = c.contact_de("Jeanne Duval").await;
    let mai = c.loyer_de(locataire, "1500.00", "2026-05-01").await;
    let juin = c.loyer_de(locataire, "1500.00", FACTURE_LE).await;
    c.regler_client(mai, virement(c.epargne), "1500.00", RELEVE_LE)
        .await;
    let tx = c
        .mouvement_de("Jeanne Duval", c.banque, "1500.00", RELEVE_LE)
        .await;
    assert_eq!(c.proposees(tx, "invoiceId").await, [juin]);
    assert_accepte(c.accepter_client(tx, juin).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "1500.00").await;
    c.assert_solde(c.epargne_gl, "1500.00").await;
    c.assert_client_solde(mai, "1500.00").await;
    c.assert_client_solde(juin, "1500.00").await;
}

/// Un loyer payé par un autre client : la ligne propose le loyer et demande de confirmer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_paye_par_un_autre_client(pool: MySqlPool) {
    let c = monter(&pool).await;
    let locataire = c.contact_de("Jeanne Duval").await;
    c.contact_de("Paul Martin").await;
    let l = c.loyer_de(locataire, "1500.00", FACTURE_LE).await;
    let tx = c
        .mouvement_de("Paul Martin", c.banque, "1500.00", RELEVE_LE)
        .await;
    let ligne = c.ligne(tx).await;
    assert_eq!(
        ligne["review"],
        json!({ "kind": "confirm", "reason": "rent_other_customer" }),
        "{ligne}"
    );
    assert_eq!(c.proposees(tx, "invoiceId").await, [l]);
    assert_accepte(c.accepter_client(tx, l).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "1500.00").await;
    c.assert_client_solde(l, "1500.00").await;
}

/// Plusieurs loyers d'un seul virement, au montant exact : *Régler des factures…*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyers_plusieurs_au_montant_exact(pool: MySqlPool) {
    let c = monter(&pool).await;
    let locataire = c.contact_de("Jeanne Duval").await;
    let mai = c.loyer_de(locataire, "1500.00", "2026-05-01").await;
    let juin = c.loyer_de(locataire, "1500.00", FACTURE_LE).await;
    let tx = c
        .mouvement_de("Jeanne Duval", c.banque, "3000.00", RELEVE_LE)
        .await;
    assert_accepte(c.grouper_clients(tx, &[mai, juin], None).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "3000.00").await;
    c.assert_client_solde(mai, "1500.00").await;
    c.assert_client_solde(juin, "1500.00").await;
}

/// Plusieurs loyers payés en moins par un seul virement, le reste étant dû : *Régler des
/// factures…* les solderait tous ; le tout passe par le 2030, puis chaque loyer se règle
/// par ce compte, le dernier pour ce qui y reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyers_plusieurs_payes_en_moins(pool: MySqlPool) {
    let c = monter(&pool).await;
    let locataire = c.contact_de("Jeanne Duval").await;
    // Le geste déconseillé : cinq francs manquent, et plus rien n'est dû.
    let mai = c.loyer_de(locataire, "1500.00", "2026-05-01").await;
    let juin = c.loyer_de(locataire, "1500.00", FACTURE_LE).await;
    let tx = c
        .mouvement_de("Jeanne Duval", c.banque, "2995.00", RELEVE_LE)
        .await;
    assert_accepte(c.grouper_clients(tx, &[mai, juin], Some(c.frais)).await);
    c.assert_reste_du(mai, "0").await;
    c.assert_reste_du(juin, "0").await;
    // Le geste du manuel : les cinq francs restent dus.
    let mai = c.loyer_de(locataire, "1500.00", "2026-05-01").await;
    let juin = c.loyer_de(locataire, "1500.00", FACTURE_LE).await;
    let tx = c
        .mouvement_de("Jeanne Duval", c.banque, "2995.00", RELEVE_LE)
        .await;
    c.ecriture_manuelle(c.banque, tx, c.acomptes).await;
    c.regler_client(mai, compte_interne(c.acomptes), "1500.00", RELEVE_LE)
        .await;
    c.regler_client(juin, compte_interne(c.acomptes), "1495.00", RELEVE_LE)
        .await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "5990.00").await;
    c.assert_solde(c.acomptes, "0").await;
    c.assert_reste_du(mai, "0").await;
    c.assert_reste_du(juin, "5.00").await;
}

/// Plusieurs factures d'un seul virement : *Régler des factures…*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_plusieurs_factures_d_un_virement(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_client("100.00", FACTURE_LE).await;
    let b = c.facture_client("50.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "150.00", RELEVE_LE).await;
    assert_accepte(c.grouper_clients(tx, &[a, b], None).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "150.00").await;
    c.assert_client_solde(a, "100.00").await;
    c.assert_client_solde(b, "50.00").await;
}

/// Plusieurs factures, un écart au-delà du plafond : *Régler des factures…* refuse ; le
/// tout passe par le 2030, puis chaque facture se règle par ce compte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_plusieurs_factures_ecart_au_dela_du_plafond(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_client("100.00", FACTURE_LE).await;
    let b = c.facture_client("50.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "130.00", RELEVE_LE).await;
    assert_refuse(
        c.grouper_clients(tx, &[a, b], Some(c.frais)).await,
        "RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE",
    );
    c.ecriture_manuelle(c.banque, tx, c.acomptes).await;
    c.regler_client(a, compte_interne(c.acomptes), "100.00", RELEVE_LE)
        .await;
    c.regler_client(b, compte_interne(c.acomptes), "30.00", RELEVE_LE)
        .await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "130.00").await;
    c.assert_solde(c.acomptes, "0").await;
    c.assert_client_solde(a, "100.00").await;
    c.assert_reste_du(b, "20.00").await;
}

/// Plusieurs factures déjà réglées une à une pour un seul virement : rien ne se
/// rattache ; les règlements s'annulent, puis *Régler des factures…*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_factures_deja_reglees_une_a_une(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_client("100.00", FACTURE_LE).await;
    let b = c.facture_client("50.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "150.00", RELEVE_LE).await;
    let ea = c
        .regler_client(a, virement(c.banque), "100.00", RELEVE_LE)
        .await;
    let eb = c
        .regler_client(b, virement(c.banque), "50.00", RELEVE_LE)
        .await;
    assert!(c.reglements_offerts(tx).await.is_empty());
    assert!(c.ecritures_offertes(tx).await.is_empty());
    c.annuler_reglement_client(a, ea).await;
    c.annuler_reglement_client(b, eb).await;
    assert_accepte(c.grouper_clients(tx, &[a, b], None).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "150.00").await;
    c.assert_client_solde(a, "100.00").await;
    c.assert_client_solde(b, "50.00").await;
}

/// Une seule facture réglée en deux fois sur sa fiche, pour un seul virement : aucun des
/// deux règlements n'est offert ; on les annule, puis la facture s'accepte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_facture_deja_reglee_en_deux_fois(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    let e1 = c
        .regler_client(f, virement(c.banque), "40.00", RELEVE_LE)
        .await;
    let e2 = c
        .regler_client(f, virement(c.banque), "60.00", RELEVE_LE)
        .await;
    assert!(c.reglements_offerts(tx).await.is_empty());
    assert!(c.ecritures_offertes(tx).await.is_empty());
    c.annuler_reglement_client(f, e1).await;
    c.annuler_reglement_client(f, e2).await;
    c.assert_reste_du(f, "100.00").await;
    assert_accepte(c.accepter_client(tx, f).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "100.00").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Une facture payée deux fois : le second paiement va au 2030. Une autre facture du
/// même montant peut être proposée sur la ligne : l'accepter la solderait à tort.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_second_paiement_d_une_facture_payee(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    let premier = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    assert_accepte(c.accepter_client(premier, f).await);
    let autre = c.facture_client("100.00", "2026-06-02").await;
    let second = c.mouvement(c.banque, "100.00", "2026-06-22").await;
    assert_eq!(
        c.proposees(second, "invoiceId").await,
        [autre],
        "le piège : une autre facture du même montant est proposée"
    );
    c.ecriture_manuelle(c.banque, second, c.acomptes).await;
    c.assert_statut(second, "reconciled").await;
    c.assert_solde(c.banque_gl, "200.00").await;
    c.assert_solde(c.acomptes, "-100.00").await;
    c.assert_reste_du(autre, "100.00").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Un paiement reçu pour une facture annulée par un avoir : la fiche refuse le
/// règlement ; le paiement va au 2030.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_paiement_d_une_facture_annulee(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    c.faire(
        "/api/v1/credit-notes",
        json!({ "invoiceId": f, "date": "2026-06-10" }),
    )
    .await;
    let tx = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    assert!(c.proposees(tx, "invoiceId").await.is_empty());
    assert_erreur(
        c.enregistrer_reglement(f, virement(c.banque), "100.00", RELEVE_LE)
            .await,
        409,
        "ILLEGAL_STATE_TRANSITION",
    );
    c.ecriture_manuelle(c.banque, tx, c.acomptes).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "100.00").await;
    c.assert_solde(c.acomptes, "-100.00").await;
}

/// Le trop-payé rendu au client : *Écriture manuelle* vers le 2030, qui revient à zéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn remboursement_rendu_a_un_client(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    let recu = c.mouvement(c.banque, "150.00", RELEVE_LE).await;
    c.ecriture_manuelle(c.banque, recu, c.acomptes).await;
    c.regler_client(f, compte_interne(c.acomptes), "100.00", RELEVE_LE)
        .await;
    let rendu = c.mouvement(c.banque, "-50.00", "2026-06-25").await;
    c.ecriture_manuelle(c.banque, rendu, c.acomptes).await;
    c.assert_statut(rendu, "reconciled").await;
    c.assert_solde(c.banque_gl, "100.00").await;
    c.assert_solde(c.acomptes, "0").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Les seuls frais de rappel d'une facture déjà payée : *Écriture manuelle* vers le
/// produit des frais de rappel. La fiche les montre toujours impayés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_frais_de_rappel_seuls(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    c.rappel(f, "20.00").await;
    let tx = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    assert_accepte(c.accepter_client(tx, f).await);
    let frais = c.mouvement(c.banque, "20.00", "2026-06-25").await;
    assert_motif(
        c.grouper_clients(frais, &[f], None).await,
        "invoice_already_paid",
    );
    c.ecriture_manuelle(c.banque, frais, c.produit_rappels)
        .await;
    c.assert_statut(frais, "reconciled").await;
    c.assert_solde(c.banque_gl, "120.00").await;
    c.assert_solde(c.produit_rappels, "-20.00").await;
    let fiche = c.lire(&format!("/api/v1/invoices/{f}")).await;
    assert_eq!(montant(&fiche["unpaidReminderFees"]), dec("20.00"));
    c.assert_client_solde(f, "100.00").await;
}

/// Une facture client encaissée par un prestataire : la facture se règle par un compte
/// de passage, l'écriture du solde le remet à zéro, et la ligne s'y rattache.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_paye_par_un_prestataire(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    let tx = c.mouvement(c.paypal, "100.00", RELEVE_LE).await;
    assert!(c.reglements_offerts(tx).await.is_empty(), "fenêtre vide");
    assert!(c.ecritures_offertes(tx).await.is_empty(), "fenêtre vide");
    c.regler_client(f, compte_interne(c.attente), "100.00", RELEVE_LE)
        .await;
    let e = c.journal(c.paypal_gl, c.attente, "100.00", RELEVE_LE).await;
    c.rattacher(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.paypal_gl, "100.00").await;
    c.assert_solde(c.attente, "0").await;
    c.assert_client_solde(f, "100.00").await;
}

// ============================================================
// Un paiement à un fournisseur
// ============================================================

/// Une facture au montant exact : la proposition s'accepte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_montant_exact_propose(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    assert_eq!(c.proposees(tx, "supplierInvoiceId").await, [f]);
    assert_accepte(c.accepter_fournisseur(tx, f).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-100.00").await;
    c.assert_fournisseur_paye(f, "100.00").await;
}

/// Une facture au montant exact que Kesh ne propose pas (datée bien avant le débit) :
/// *Payer* sur la fiche, puis le rattachement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_montant_exact_non_propose(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("100.00", "2025-01-10").await;
    let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    assert!(c.proposees(tx, "supplierInvoiceId").await.is_empty());
    assert!(c.ecritures_offertes(tx).await.is_empty(), "fenêtre vide");
    let e = c.payer(f, virement(c.banque), RELEVE_LE).await;
    c.rattacher(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-100.00").await;
    c.assert_fournisseur_paye(f, "100.00").await;
}

/// Une facture à un petit écart près, dans les deux sens : *Régler des factures…*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_petit_ecart(pool: MySqlPool) {
    let c = monter(&pool).await;
    for (paye, total) in [("-98.00", "100.00"), ("-203.00", "200.00")] {
        let f = c.facture_fournisseur(total, FACTURE_LE).await;
        let tx = c.mouvement(c.banque, paye, RELEVE_LE).await;
        assert_accepte(c.grouper_fournisseurs(tx, &[f], Some(c.frais)).await);
        c.assert_statut(tx, "reconciled").await;
        c.assert_fournisseur_paye(f, total).await;
    }
    c.assert_solde(c.banque_gl, "-301.00").await;
}

/// Le piège du petit écart : *Payer* sur la fiche passe toujours le total. La banque
/// est fausse, et rien ne se rattache. Le paiement s'annule, puis *Régler des factures…*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_payer_sur_la_fiche_malgre_un_ecart(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "-98.00", RELEVE_LE).await;
    c.payer(f, virement(c.banque), RELEVE_LE).await;
    c.assert_solde(c.banque_gl, "-100.00").await;
    assert!(
        c.ecritures_offertes(tx).await.is_empty(),
        "rien à rattacher"
    );
    assert_motif(
        c.grouper_fournisseurs(tx, &[f], Some(c.frais)).await,
        "supplier_invoice_not_open",
    );

    let (s, b) = c.annuler_paiement(f).await;
    assert_eq!(s, 200, "{b}");
    assert_accepte(c.grouper_fournisseurs(tx, &[f], Some(c.frais)).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-98.00").await;
    c.assert_fournisseur_paye(f, "100.00").await;
}

/// Un écart au-delà du plafond de la société, mais d'au plus 100.00 : refusé, puis
/// accepté une fois le plafond relevé par un administrateur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_ecart_au_dela_du_plafond(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("1000.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "-980.00", RELEVE_LE).await;
    assert_refuse(
        c.grouper_fournisseurs(tx, &[f], Some(c.frais)).await,
        "RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE",
    );

    let (s, mut reglages) = c
        .requete(
            &c.admin,
            reqwest::Method::GET,
            "/api/v1/company/invoice-settings",
            None,
        )
        .await;
    assert_eq!(s, 200, "{reglages}");
    reglages["groupSettlementMaxDifference"] = json!("100.00");
    let (s, b) = c
        .requete(
            &c.comptable,
            reqwest::Method::PUT,
            "/api/v1/company/invoice-settings",
            Some(reglages.clone()),
        )
        .await;
    assert_erreur((s, b), 403, "FORBIDDEN");
    let (s, b) = c
        .requete(
            &c.admin,
            reqwest::Method::PUT,
            "/api/v1/company/invoice-settings",
            Some(reglages),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    assert_accepte(c.grouper_fournisseurs(tx, &[f], Some(c.frais)).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-980.00").await;
    c.assert_fournisseur_paye(f, "1000.00").await;
}

/// Un écart que le plafond le plus haut n'admet pas : le débit va au compte d'attente, la
/// facture se paie par ce compte, et une écriture au journal le remet à zéro. Payé moins :
/// le compte d'attente **au débit** ; payé plus : **au crédit**.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_grand_ecart(pool: MySqlPool) {
    let c = monter(&pool).await;
    for (paye, reste, banque, frais) in [
        ("850.00", "-150.00", "-850.00", "-150.00"),
        ("1150.00", "150.00", "-2000.00", "0"),
    ] {
        let f = c.facture_fournisseur("1000.00", FACTURE_LE).await;
        let tx = c.mouvement(c.banque, &format!("-{paye}"), RELEVE_LE).await;
        c.ecriture_manuelle(c.banque, tx, c.attente).await;
        c.payer(f, compte_interne(c.attente), RELEVE_LE).await;
        c.assert_solde(c.attente, reste).await;
        let (debit, credit) = if reste.starts_with('-') {
            (c.attente, c.frais)
        } else {
            (c.frais, c.attente)
        };
        c.journal(debit, credit, "150.00", RELEVE_LE).await;
        c.assert_statut(tx, "reconciled").await;
        c.assert_solde(c.banque_gl, banque).await;
        c.assert_solde(c.attente, "0").await;
        c.assert_solde(c.frais, frais).await;
        c.assert_fournisseur_paye(f, "1000.00").await;
    }
}

/// Une facture déjà payée, débitée une seconde fois : une autre facture du même montant
/// est proposée, et l'accepter la solderait à tort. Le débit va au compte d'attente,
/// que le remboursement remet à zéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_second_debit_d_une_facture_payee(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let premier = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    assert_accepte(c.accepter_fournisseur(premier, f).await);
    let autre = c.facture_fournisseur("100.00", "2026-06-02").await;
    let second = c.mouvement(c.banque, "-100.00", "2026-06-22").await;
    assert_eq!(
        c.proposees(second, "supplierInvoiceId").await,
        [autre],
        "le piège : une autre facture du même montant est proposée"
    );
    c.ecriture_manuelle(c.banque, second, c.attente).await;
    c.assert_statut(second, "reconciled").await;
    c.assert_solde(c.banque_gl, "-200.00").await;
    c.assert_solde(c.attente, "100.00").await;
    assert_eq!(c.statut_fournisseur(autre).await, "open");
    c.assert_fournisseur_paye(f, "100.00").await;

    let rembourse = c.mouvement(c.banque, "100.00", "2026-06-29").await;
    c.ecriture_manuelle(c.banque, rembourse, c.attente).await;
    c.assert_statut(rembourse, "reconciled").await;
    c.assert_solde(c.banque_gl, "-100.00").await;
    c.assert_solde(c.attente, "0").await;
}

/// Une facture annulée dans Kesh, débitée quand même : elle ne se paie plus ; le débit va
/// au compte d'attente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_debit_d_une_facture_annulee(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    c.faire(&format!("/api/v1/supplier-invoices/{f}/cancel"), json!({}))
        .await;
    let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    assert!(c.proposees(tx, "supplierInvoiceId").await.is_empty());
    assert_motif(
        c.accepter_fournisseur(tx, f).await,
        "supplier_invoice_not_open",
    );
    c.ecriture_manuelle(c.banque, tx, c.attente).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-100.00").await;
    c.assert_solde(c.attente, "100.00").await;
}

/// Une facture payée, puis annulée ; le fournisseur rend l'argent : *Écriture manuelle* vers
/// les créanciers. Le remboursement se lettre avec l'ancien paiement, et tout est soldé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn remboursement_d_une_facture_fournisseur_payee_puis_annulee(pool: MySqlPool) {
    let c = monter(&pool).await;
    let creanciers = c.seeded.accounts["2000"];
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let paye = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    assert_accepte(c.accepter_fournisseur(paye, f).await);
    c.faire(&format!("/api/v1/supplier-invoices/{f}/cancel"), json!({}))
        .await;
    c.assert_solde(creanciers, "100.00").await;
    let rendu = c.mouvement(c.banque, "100.00", "2026-06-29").await;
    let e = c.ecriture_manuelle(c.banque, rendu, creanciers).await;
    c.assert_statut(rendu, "reconciled").await;
    c.assert_solde(c.banque_gl, "0").await;
    c.assert_solde(creanciers, "0").await;

    let lignes: Vec<i64> = sqlx::query_scalar(
        "SELECT l.id FROM journal_entry_lines l \
         JOIN bank_transactions t ON t.matched_entry_id = l.entry_id \
         WHERE l.account_id = ? AND t.id IN (?, ?) ORDER BY l.id",
    )
    .bind(creanciers)
    .bind(paye)
    .bind(rendu)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(lignes.len(), 2, "le paiement et le remboursement ({e})");
    c.faire("/api/v1/letterings", json!({ "lineIds": lignes }))
        .await;
}

/// La facture annulée par erreur a été ressaisie, pour un client comme pour un fournisseur :
/// le mouvement paie la nouvelle. En compte d'attente, elle resterait due, et un lot la
/// paierait une seconde fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mouvement_d_une_facture_annulee_puis_refaite(pool: MySqlPool) {
    let c = monter(&pool).await;
    let annulee = c.facture_fournisseur("100.00", FACTURE_LE).await;
    c.faire(
        &format!("/api/v1/supplier-invoices/{annulee}/cancel"),
        json!({}),
    )
    .await;
    let nouvelle = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    assert_accepte(c.accepter_fournisseur(tx, nouvelle).await);
    c.assert_fournisseur_paye(nouvelle, "100.00").await;

    let annulee = c.facture_client("40.00", FACTURE_LE).await;
    c.faire(
        "/api/v1/credit-notes",
        json!({ "invoiceId": annulee, "date": "2026-06-10" }),
    )
    .await;
    let nouvelle = c.facture_client("40.00", "2026-06-10").await;
    let tx = c.mouvement(c.banque, "40.00", RELEVE_LE).await;
    assert_accepte(c.accepter_client(tx, nouvelle).await);
    c.assert_client_solde(nouvelle, "40.00").await;
    c.assert_solde(c.banque_gl, "-60.00").await;
    c.assert_solde(c.attente, "0").await;
}

/// Une facture datée après le débit : Kesh ne la propose pas ; *Payer* sur la fiche, à la
/// date du débit, puis le rattachement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_paye_avant_la_facture(pool: MySqlPool) {
    let c = monter(&pool).await;
    let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    let f = c.facture_fournisseur("100.00", "2026-07-10").await;
    assert!(c.proposees(tx, "supplierInvoiceId").await.is_empty());
    let e = c.payer(f, virement(c.banque), RELEVE_LE).await;
    c.rattacher(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-100.00").await;
    c.assert_fournisseur_paye(f, "100.00").await;
}

/// Plusieurs factures d'un seul débit : *Régler des factures…*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_plusieurs_factures_d_un_debit(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let b = c.facture_fournisseur("50.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "-150.00", RELEVE_LE).await;
    assert_accepte(c.grouper_fournisseurs(tx, &[a, b], None).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-150.00").await;
    c.assert_fournisseur_paye(a, "100.00").await;
    c.assert_fournisseur_paye(b, "50.00").await;
}

/// Plusieurs factures déjà payées une à une sur leurs fiches, pour un seul débit : rien
/// ne se rattache ; les paiements s'annulent, puis *Régler des factures…*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_factures_deja_payees_une_a_une(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let b = c.facture_fournisseur("50.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "-150.00", RELEVE_LE).await;
    for f in [a, b] {
        c.payer(f, virement(c.banque), RELEVE_LE).await;
    }
    assert!(c.ecritures_offertes(tx).await.is_empty());
    for f in [a, b] {
        let (s, corps) = c.annuler_paiement(f).await;
        assert_eq!(s, 200, "{corps}");
    }
    assert_accepte(c.grouper_fournisseurs(tx, &[a, b], None).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-150.00").await;
    c.assert_fournisseur_paye(a, "100.00").await;
    c.assert_fournisseur_paye(b, "50.00").await;
}

/// Une facture payée en plusieurs fois : chaque débit va à un compte d'attente. La
/// facture reste à payer, **et un lot l'accepterait encore** ; une fois tout versé,
/// *Payer* sur la fiche, par *Compte interne* et ce compte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_paiement_partiel(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let premier = c.mouvement(c.banque, "-40.00", RELEVE_LE).await;
    c.ecriture_manuelle(c.banque, premier, c.attente).await;
    c.assert_statut(premier, "reconciled").await;
    assert_eq!(c.statut_fournisseur(f).await, "open");
    let lot = c.lot(&[f]).await;
    c.annuler_lot(lot).await;

    let second = c.mouvement(c.banque, "-60.00", "2026-07-20").await;
    c.ecriture_manuelle(c.banque, second, c.attente).await;
    c.payer(f, compte_interne(c.attente), "2026-07-20").await;
    c.assert_statut(second, "reconciled").await;
    c.assert_solde(c.banque_gl, "-100.00").await;
    c.assert_solde(c.attente, "0").await;
    c.assert_fournisseur_paye(f, "100.00").await;
}

/// Une facture payée par un prestataire : *Payer* sur la fiche, par *Compte interne* et
/// le compte du solde, puis le rattachement. Une écriture seule la laisserait à payer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_paye_par_un_prestataire(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("40.00", FACTURE_LE).await;
    let tx = c.mouvement(c.paypal, "-40.00", RELEVE_LE).await;
    assert!(c.ecritures_offertes(tx).await.is_empty(), "fenêtre vide");
    let e = c.payer(f, compte_interne(c.paypal_gl), RELEVE_LE).await;
    c.rattacher(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.paypal_gl, "-40.00").await;
    c.assert_fournisseur_paye(f, "40.00").await;
}

/// Le conseil que l'écran donnait : une écriture seule. Tout paraît réglé, la facture
/// reste à payer, et un lot l'accepte : c'est le second paiement de #2348.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ecriture_seule_laisse_la_facture_a_payer(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_fournisseur("40.00", FACTURE_LE).await;
    let tx = c.mouvement(c.paypal, "-40.00", RELEVE_LE).await;
    let e = c
        .journal(c.seeded.accounts["2000"], c.paypal_gl, "40.00", RELEVE_LE)
        .await;
    c.rattacher(tx, e).await;

    let b = c.facture_fournisseur("70.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "-70.00", RELEVE_LE).await;
    c.ecriture_manuelle(c.banque, tx, c.seeded.accounts["2000"])
        .await;

    for f in [a, b] {
        assert_eq!(c.statut_fournisseur(f).await, "open");
    }
    c.lot(&[a, b]).await;
}

/// La réparation de ce cas, l'écriture étant au journal ou déjà rapprochée : *Rattacher*
/// si elle ne l'est pas, puis *Annuler le rapprochement*. Kesh la contre-passe **à sa
/// date** (depuis la fiche de l'écriture, ce serait à la date du jour, dans un autre
/// exercice peut-être) ; la ligne revient, et la facture s'accepte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_passee_a_la_place_du_reglement(pool: MySqlPool) {
    let c = monter(&pool).await;
    for rapprochee in [false, true] {
        let f = c.facture_fournisseur("40.00", FACTURE_LE).await;
        let tx = c.mouvement(c.banque, "-40.00", RELEVE_LE).await;
        if rapprochee {
            c.ecriture_manuelle(c.banque, tx, c.attente).await;
        } else {
            let e = c.journal(c.attente, c.banque_gl, "40.00", RELEVE_LE).await;
            c.rattacher(tx, e).await;
        }
        let (s, b) = c.annuler_rapprochement(tx).await;
        assert_eq!(s, 200, "{b}");
        c.assert_statut(tx, "pending").await;
        assert_eq!(c.solde_au(c.attente, RELEVE_LE).await, dec("0"));
        assert_accepte(c.accepter_fournisseur(tx, f).await);
        c.assert_statut(tx, "reconciled").await;
        c.assert_fournisseur_paye(f, "40.00").await;
    }
    assert_eq!(c.solde_au(c.banque_gl, RELEVE_LE).await, dec("-80.00"));

    let f = c.facture_client("100.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    c.ecriture_manuelle(c.banque, tx, c.attente).await;
    let (s, b) = c.annuler_rapprochement(tx).await;
    assert_eq!(s, 200, "{b}");
    assert_accepte(c.accepter_client(tx, f).await);
    c.assert_client_solde(f, "100.00").await;
    assert_eq!(c.solde_au(c.banque_gl, RELEVE_LE).await, dec("20.00"));
    assert_eq!(c.solde_au(c.attente, RELEVE_LE).await, dec("0"));
}

/// Le même cas, l'écriture n'étant pas rapprochée : elle se **supprime**, qu'elle soit juste,
/// d'un autre montant ou sur un autre compte bancaire. La facture s'accepte ensuite, chez un
/// client comme chez un fournisseur, et rien n'est compté deux fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_passee_a_la_place_du_reglement_supprimee(pool: MySqlPool) {
    let c = monter(&pool).await;
    for (banque, saisi) in [
        (c.banque_gl, "40.00"),
        (c.banque_gl, "41.00"),
        (c.epargne_gl, "40.00"),
    ] {
        let f = c.facture_fournisseur("40.00", FACTURE_LE).await;
        let paye = c.mouvement(c.banque, "-40.00", RELEVE_LE).await;
        let e = c.journal(c.frais, banque, saisi, RELEVE_LE).await;
        let (s, b) = c.supprimer_ecriture(e).await;
        assert_eq!(s, 204, "{b}");
        assert_accepte(c.accepter_fournisseur(paye, f).await);
        c.assert_fournisseur_paye(f, "40.00").await;

        let f = c.facture_client("100.00", FACTURE_LE).await;
        let recu = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
        let e = c.journal(banque, c.attente, saisi, RELEVE_LE).await;
        let (s, b) = c.supprimer_ecriture(e).await;
        assert_eq!(s, 204, "{b}");
        assert_accepte(c.accepter_client(recu, f).await);
        c.assert_client_solde(f, "100.00").await;
    }
    c.assert_solde(c.banque_gl, "180.00").await;
    for compte in [c.epargne_gl, c.attente, c.frais] {
        c.assert_solde(compte, "0").await;
    }
}

/// Le même cas, l'exercice de l'écriture étant clos : ni la suppression ni l'annulation du
/// rapprochement ne passent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_non_rapprochee_exercice_clos_ne_se_supprime_pas(pool: MySqlPool) {
    let c = monter(&pool).await;
    let e = c.journal(c.frais, c.banque_gl, "40.00", RELEVE_LE).await;
    c.clore_et_ouvrir_le_suivant().await;
    let (s, b) = c.supprimer_ecriture(e).await;
    assert_erreur((s, b), 400, "FISCAL_YEAR_CLOSED");
    c.assert_solde(c.frais, "40.00").await;
}

/// Le même cas, l'exercice de l'écriture étant clos : l'annulation est refusée et rien ne
/// change. La facture reste à payer : c'est au comptable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_passee_a_la_place_du_reglement_exercice_clos(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("40.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "-40.00", RELEVE_LE).await;
    c.ecriture_manuelle(c.banque, tx, c.attente).await;
    c.clore_et_ouvrir_le_suivant().await;
    assert_erreur(c.annuler_rapprochement(tx).await, 409, "FISCAL_YEAR_CLOSED");
    c.assert_statut(tx, "reconciled").await;
    assert_eq!(c.statut_fournisseur(f).await, "open");
    c.assert_solde(c.banque_gl, "-40.00").await;
}

// ============================================================
// Les lots de paiement
// ============================================================

/// Un lot en cours, exécuté en entier, débité facture par facture : le lot se confirme
/// **à la date du débit**, puis chaque débit se rattache.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_en_cours_debite_facture_par_facture(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let b = c.facture_fournisseur("50.00", FACTURE_LE).await;
    let lot = c.lot_transmis(&[a, b]).await;
    let ta = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    let tb = c.mouvement(c.banque, "-50.00", RELEVE_LE).await;
    let ligne = c.ligne(ta).await;
    assert_eq!(ligne["candidates"], json!([]), "{ligne}");
    assert!(!ligne["notice"].is_null(), "l'avis nomme le lot : {ligne}");

    c.confirmer_lot(lot, RELEVE_LE).await;
    for tx in [ta, tb] {
        let offertes = c.ecritures_offertes(tx).await;
        assert_eq!(offertes.len(), 1);
        c.rattacher(tx, offertes[0]).await;
        c.assert_statut(tx, "reconciled").await;
    }
    assert_eq!(
        c.solde_au(c.banque_gl, RELEVE_LE).await,
        dec("-150.00"),
        "la banque est juste au jour du débit"
    );
    c.assert_fournisseur_paye(a, "100.00").await;
    c.assert_fournisseur_paye(b, "50.00").await;
}

/// Le même lot, confirmé à une autre date que celle du débit : le rattachement aboutit
/// quand même, et la banque est fausse entre les deux dates.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_confirme_a_une_autre_date_que_le_debit(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let lot = c.lot_transmis(&[f]).await;
    let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    c.confirmer_lot(lot, "2026-07-15").await;
    let offertes = c.ecritures_offertes(tx).await;
    c.rattacher(tx, offertes[0]).await;
    c.assert_statut(tx, "reconciled").await;
    assert_eq!(c.solde_au(c.banque_gl, "2026-06-30").await, dec("0"));
    c.assert_solde(c.banque_gl, "-100.00").await;
}

/// Un lot en cours dont la banque a refusé un paiement : un administrateur libère cette
/// facture, le lot se confirme à la date du débit, l'autre débit se rattache. La
/// facture libérée peut repartir dans un nouveau lot.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_en_cours_un_paiement_refuse(pool: MySqlPool) {
    let c = monter(&pool).await;
    let paye = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let refuse = c.facture_fournisseur("50.00", FACTURE_LE).await;
    let lot = c.lot_transmis(&[paye, refuse]).await;
    let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    c.liberer(lot, refuse).await;
    c.confirmer_lot(lot, RELEVE_LE).await;
    let offertes = c.ecritures_offertes(tx).await;
    assert_eq!(offertes.len(), 1);
    c.rattacher(tx, offertes[0]).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-100.00").await;
    c.assert_fournisseur_paye(paye, "100.00").await;
    assert_eq!(c.statut_fournisseur(refuse).await, "open");
    c.lot(&[refuse]).await;
}

/// Un lot en cours débité en une seule ligne : un administrateur annule le lot (« Le
/// débit de ce lot figure sur mon relevé »), puis *Régler des factures…*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_en_cours_debite_en_une_ligne(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let b = c.facture_fournisseur("50.00", FACTURE_LE).await;
    let lot = c.lot_transmis(&[a, b]).await;
    let tx = c.mouvement(c.banque, "-150.00", RELEVE_LE).await;
    assert_motif(
        c.grouper_fournisseurs(tx, &[a, b], None).await,
        "supplier_invoice_in_payment_batch",
    );
    c.annuler_lot_transmis(lot, "debit_on_statement").await;
    assert_accepte(c.grouper_fournisseurs(tx, &[a, b], None).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-150.00").await;
    c.assert_fournisseur_paye(a, "100.00").await;
    c.assert_fournisseur_paye(b, "50.00").await;
}

/// Le même lot, dont la banque a refusé un paiement : cette facture se libère d'abord,
/// puis le lot s'annule et les factures payées se règlent ensemble. La facture libérée
/// peut repartir dans un nouveau lot.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_en_cours_debite_en_une_ligne_un_paiement_refuse(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let b = c.facture_fournisseur("50.00", FACTURE_LE).await;
    let refuse = c.facture_fournisseur("25.00", FACTURE_LE).await;
    let lot = c.lot_transmis(&[a, b, refuse]).await;
    let tx = c.mouvement(c.banque, "-150.00", RELEVE_LE).await;
    c.liberer(lot, refuse).await;
    c.annuler_lot_transmis(lot, "debit_on_statement").await;
    assert_accepte(c.grouper_fournisseurs(tx, &[a, b], None).await);
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-150.00").await;
    c.assert_fournisseur_paye(a, "100.00").await;
    c.assert_fournisseur_paye(b, "50.00").await;
    c.lot(&[refuse]).await;
}

/// Un seul débit, et **une seule** facture payée (lot d'une facture, ou l'autre refusée) :
/// *Régler des factures…* refuse une facture seule au montant exact. Le lot se confirme à
/// la date du débit, puis le débit se rattache.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_en_cours_une_seule_facture_payee(pool: MySqlPool) {
    let c = monter(&pool).await;
    // Le lot annulé : *Régler des factures…* refuse, la proposition s'accepte.
    let seule = c.facture_fournisseur("70.00", FACTURE_LE).await;
    let lot = c.lot_transmis(&[seule]).await;
    let tx = c.mouvement(c.banque, "-70.00", RELEVE_LE).await;
    c.annuler_lot_transmis(lot, "debit_on_statement").await;
    assert_motif(c.grouper_fournisseurs(tx, &[seule], None).await, "too_few");
    assert_eq!(c.proposees(tx, "supplierInvoiceId").await, [seule]);
    assert_accepte(c.accepter_fournisseur(tx, seule).await);
    c.assert_fournisseur_paye(seule, "70.00").await;
    // Le geste du manuel : confirmer, puis rattacher.
    let payee = c.facture_fournisseur("80.00", FACTURE_LE).await;
    let refusee = c.facture_fournisseur("25.00", FACTURE_LE).await;
    let lot = c.lot_transmis(&[payee, refusee]).await;
    let tx = c.mouvement(c.banque, "-80.00", RELEVE_LE).await;
    c.liberer(lot, refusee).await;
    c.confirmer_lot(lot, RELEVE_LE).await;
    let offertes = c.ecritures_offertes(tx).await;
    assert_eq!(offertes.len(), 1);
    c.rattacher(tx, offertes[0]).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-150.00").await;
    c.assert_fournisseur_paye(payee, "80.00").await;
    c.lot(&[refusee]).await;
}

/// Un lot **confirmé** débité en une seule ligne : aucun geste ne rapproche la
/// transaction. Les factures sont payées et la banque est juste ; la ligne se rejette.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_confirme_debite_en_une_ligne_n_aboutit_pas(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let b = c.facture_fournisseur("50.00", FACTURE_LE).await;
    let lot = c.lot_transmis(&[a, b]).await;
    c.confirmer_lot(lot, RELEVE_LE).await;
    let tx = c.mouvement(c.banque, "-150.00", RELEVE_LE).await;
    assert!(c.ecritures_offertes(tx).await.is_empty());
    assert_motif(
        c.grouper_fournisseurs(tx, &[a, b], None).await,
        "supplier_invoice_not_open",
    );
    c.rejeter(tx).await;
    c.assert_statut(tx, "rejetée").await;
    c.assert_solde(c.banque_gl, "-150.00").await;
    c.assert_fournisseur_paye_non_rapproche(a, "100.00").await;
    c.assert_fournisseur_paye_non_rapproche(b, "50.00").await;
}

/// Le même lot confirmé, dont la banque avait refusé une facture : le règlement de cette
/// facture seule s'annule sur sa fiche, puis la ligne se rejette. La banque égale le débit,
/// et la facture refusée, libérée du lot, peut repartir dans un nouveau.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_confirme_debite_en_une_ligne_un_paiement_refuse(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let b = c.facture_fournisseur("50.00", FACTURE_LE).await;
    let refusee = c.facture_fournisseur("25.00", FACTURE_LE).await;
    let lot = c.lot_transmis(&[a, b, refusee]).await;
    c.confirmer_lot(lot, RELEVE_LE).await;
    let tx = c.mouvement(c.banque, "-150.00", RELEVE_LE).await;
    c.assert_solde(c.banque_gl, "-175.00").await;
    let (s, corps) = c.annuler_paiement(refusee).await;
    assert_eq!(s, 200, "{corps}");
    c.rejeter(tx).await;
    c.assert_statut(tx, "rejetée").await;
    c.assert_solde(c.banque_gl, "-150.00").await;
    c.assert_fournisseur_paye_non_rapproche(a, "100.00").await;
    c.assert_fournisseur_paye_non_rapproche(b, "50.00").await;
    assert_eq!(c.statut_fournisseur(refusee).await, "open");

    // Le lot la retient encore : un administrateur la libère, puis elle repart.
    c.liberer(lot, refusee).await;
    c.lot(&[refusee]).await;
}

/// Une autre facture, du même montant qu'une facture d'un lot en cours : la ligne et
/// l'acceptation la refusent ; *Payer* sur sa fiche, puis le rattachement. Le lot ne
/// change pas, et sa facture reste à payer par lui.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn autre_facture_du_montant_d_un_lot_en_cours(pool: MySqlPool) {
    let c = monter(&pool).await;
    let du_lot = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let autre = c.facture_fournisseur("100.00", "2026-06-02").await;
    let lot = c.lot_transmis(&[du_lot]).await;
    let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    assert_refuse(
        c.accepter_fournisseur(tx, autre).await,
        "RECONCILIATION_SUPPLIER_PAYMENT_HOLD",
    );
    let e = c.payer(autre, virement(c.banque), RELEVE_LE).await;
    c.rattacher(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-100.00").await;
    c.assert_fournisseur_paye(autre, "100.00").await;

    // Le lot se confirme ensuite pour sa propre facture, débitée plus tard.
    c.confirmer_lot(lot, "2026-06-30").await;
    let suivant = c.mouvement(c.banque, "-100.00", "2026-06-30").await;
    let offertes = c.ecritures_offertes(suivant).await;
    assert_eq!(offertes.len(), 1, "celle du lot, l'autre est rapprochée");
    c.rattacher(suivant, offertes[0]).await;
    c.assert_solde(c.banque_gl, "-200.00").await;
    c.assert_fournisseur_paye(du_lot, "100.00").await;
}

/// Plusieurs autres factures, dont le **total** égale une facture d'un lot en cours :
/// *Régler des factures…* refuse tant que le lot est en cours, et des paiements séparés
/// ne se rattachent pas. Le lot confirmé, *Régler des factures…* aboutit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn autres_factures_du_montant_d_un_lot_en_cours(pool: MySqlPool) {
    let c = monter(&pool).await;
    let du_lot = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let a = c.facture_fournisseur("60.00", FACTURE_LE).await;
    let b = c.facture_fournisseur("40.00", FACTURE_LE).await;
    let lot = c.lot_transmis(&[du_lot]).await;
    let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    assert_refuse(
        c.grouper_fournisseurs(tx, &[a, b], None).await,
        "RECONCILIATION_SUPPLIER_PAYMENT_HOLD",
    );
    c.confirmer_lot(lot, "2026-06-30").await;
    // Le paiement du lot, 100.00 non rapproché, ressemble au débit (#2370).
    assert_accepte(
        c.accepter_en_confirmant(groupe_fournisseurs(tx, &[a, b], None))
            .await,
    );
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-200.00").await;
    c.assert_fournisseur_paye(a, "60.00").await;
    c.assert_fournisseur_paye(b, "40.00").await;
}

/// Une facture encore à payer, retenue par un lot **confirmé** (son règlement a été annulé) ou
/// **annulé** « débit au relevé », et que la banque a payée : la proposition s'accepte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_retenue_par_un_lot_confirme_ou_annule_payee(pool: MySqlPool) {
    let c = monter(&pool).await;
    for confirme in [true, false] {
        let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
        let lot = c.lot_transmis(&[f]).await;
        if confirme {
            c.confirmer_lot(lot, RELEVE_LE).await;
            let (s, b) = c.annuler_paiement(f).await;
            assert_eq!(s, 200, "{b}");
        } else {
            c.annuler_lot_transmis(lot, "debit_on_statement").await;
        }
        assert_eq!(c.statut_fournisseur(f).await, "open");
        let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
        assert_accepte(c.accepter_fournisseur(tx, f).await);
        c.assert_statut(tx, "reconciled").await;
        c.assert_fournisseur_paye(f, "100.00").await;
    }
    c.assert_solde(c.banque_gl, "-200.00").await;
}

/// Un lot que la banque n'a jamais reçu bloque un débit du montant d'une de ses factures,
/// bien après sa date. Il s'annule (par un administrateur si son fichier a été téléchargé),
/// le débit se règle, et la facture du lot peut repartir : elle n'est pas passée « payée ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_jamais_depose_a_la_banque(pool: MySqlPool) {
    let c = monter(&pool).await;
    for telecharge in [false, true] {
        let du_lot = c.facture_fournisseur("100.00", FACTURE_LE).await;
        let a = c.facture_fournisseur("60.00", FACTURE_LE).await;
        let b = c.facture_fournisseur("40.00", FACTURE_LE).await;
        let lot = if telecharge {
            c.lot_transmis(&[du_lot]).await
        } else {
            c.lot(&[du_lot]).await
        };
        let tx = c.mouvement(c.banque, "-100.00", "2026-11-20").await;
        // Au second tour, le lot refait du premier (100.00, confirmé, non rapproché)
        // ressemble au débit (#2370).
        let semblable = telecharge;
        assert_refuse(
            c.accepter_selon(semblable, groupe_fournisseurs(tx, &[a, b], None))
                .await,
            "RECONCILIATION_SUPPLIER_PAYMENT_HOLD",
        );
        if telecharge {
            c.annuler_lot_transmis(lot, "payments_rejected").await;
        } else {
            c.annuler_lot(lot).await;
        }
        assert_accepte(
            c.accepter_selon(semblable, groupe_fournisseurs(tx, &[a, b], None))
                .await,
        );
        c.assert_statut(tx, "reconciled").await;
        c.assert_fournisseur_paye(a, "60.00").await;
        assert_eq!(c.statut_fournisseur(du_lot).await, "open");
        let refait = c.lot(&[du_lot]).await;
        c.confirmer_lot(refait, "2026-11-25").await;
    }
    c.assert_solde(c.banque_gl, "-400.00").await;
}

/// Une facture déjà débitée, puis mise dans un lot après l'ouverture de la page :
/// *Accepter* est refusé. Le lot, jamais transmis, s'annule (par un administrateur si son
/// fichier a été téléchargé) ; la facture s'accepte et ne part plus. Les autres factures
/// du lot peuvent repartir dans un nouveau.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_deja_debitee_puis_mise_dans_un_lot(pool: MySqlPool) {
    let c = monter(&pool).await;
    for telecharge in [false, true] {
        let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
        let voisine = c.facture_fournisseur("33.00", FACTURE_LE).await;
        let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
        assert_eq!(c.proposees(tx, "supplierInvoiceId").await, [f]);
        let lot = if telecharge {
            c.lot_transmis(&[f, voisine]).await
        } else {
            c.lot(&[f, voisine]).await
        };
        assert_motif(
            c.accepter_fournisseur(tx, f).await,
            "supplier_invoice_in_payment_batch",
        );
        if telecharge {
            c.annuler_lot_transmis(lot, "payments_rejected").await;
        } else {
            c.annuler_lot(lot).await;
        }
        assert_eq!(c.proposees(tx, "supplierInvoiceId").await, [f]);
        assert_accepte(c.accepter_fournisseur(tx, f).await);
        c.assert_statut(tx, "reconciled").await;
        c.assert_fournisseur_paye(f, "100.00").await;
        c.lot(&[voisine]).await;
    }
    c.assert_solde(c.banque_gl, "-200.00").await;
}

/// Une facture payée à part, dont l'ordre seul a pu être supprimé à la banque : un
/// administrateur la libère, la proposition s'accepte, et le lot suit son cours sans elle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_payee_a_part_ordre_seul_supprime(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let voisine = c.facture_fournisseur("33.00", FACTURE_LE).await;
    let a_part = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    let lot = c.lot_transmis(&[f, voisine]).await;
    c.liberer(lot, f).await;
    assert_accepte(c.accepter_fournisseur(a_part, f).await);
    c.confirmer_lot(lot, RELEVE_LE).await;
    let du_lot = c.mouvement(c.banque, "-33.00", RELEVE_LE).await;
    let offertes = c.ecritures_offertes(du_lot).await;
    assert_eq!(offertes.len(), 1);
    c.rattacher(du_lot, offertes[0]).await;
    c.assert_solde(c.banque_gl, "-133.00").await;
    c.assert_fournisseur_paye(f, "100.00").await;
    c.assert_fournisseur_paye(voisine, "33.00").await;
}

/// Une facture payée à part **et** par un lot que la banque exécute : rien ne s'annule ni
/// ne se libère. Le débit fait à part va au compte d'attente, le lot se confirme à la date
/// du sien et s'y rattache, et le remboursement remet le compte d'attente à zéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_payee_a_part_et_par_un_lot_execute(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let voisine = c.facture_fournisseur("33.00", FACTURE_LE).await;
    let a_part = c.mouvement(c.banque, "-100.00", "2026-06-15").await;
    let lot = c.lot_transmis(&[f, voisine]).await;
    let du_lot = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    let de_la_voisine = c.mouvement(c.banque, "-33.00", RELEVE_LE).await;

    c.ecriture_manuelle(c.banque, a_part, c.attente).await;
    c.confirmer_lot(lot, RELEVE_LE).await;
    for tx in [du_lot, de_la_voisine] {
        let offertes = c.ecritures_offertes(tx).await;
        assert_eq!(offertes.len(), 1);
        c.rattacher(tx, offertes[0]).await;
    }
    for tx in [a_part, du_lot, de_la_voisine] {
        c.assert_statut(tx, "reconciled").await;
    }
    c.assert_solde(c.banque_gl, "-233.00").await;
    c.assert_solde(c.attente, "100.00").await;
    c.assert_fournisseur_paye(f, "100.00").await;
    c.assert_fournisseur_paye(voisine, "33.00").await;

    let rembourse = c.mouvement(c.banque, "100.00", "2026-06-29").await;
    c.ecriture_manuelle(c.banque, rembourse, c.attente).await;
    c.assert_solde(c.banque_gl, "-133.00").await;
    c.assert_solde(c.attente, "0").await;
}

/// Le même cas, la banque débitant le lot en une seule ligne : le lot s'annule parce que son
/// débit est au relevé, puis *Régler des factures…* règle les deux. Aucune n'est libérée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_payee_a_part_et_par_un_lot_debite_en_une_ligne(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let voisine = c.facture_fournisseur("33.00", FACTURE_LE).await;
    let a_part = c.mouvement(c.banque, "-100.00", "2026-06-15").await;
    let lot = c.lot_transmis(&[f, voisine]).await;
    let du_lot = c.mouvement(c.banque, "-133.00", RELEVE_LE).await;

    c.ecriture_manuelle(c.banque, a_part, c.attente).await;
    c.annuler_lot_transmis(lot, "debit_on_statement").await;
    assert_accepte(c.grouper_fournisseurs(du_lot, &[f, voisine], None).await);
    for tx in [a_part, du_lot] {
        c.assert_statut(tx, "reconciled").await;
    }
    c.assert_solde(c.banque_gl, "-233.00").await;
    c.assert_solde(c.attente, "100.00").await;
    c.assert_fournisseur_paye(f, "100.00").await;
    c.assert_fournisseur_paye(voisine, "33.00").await;
}

/// Une règle proposée, puis une facture du même montant mise dans un lot : la règle est
/// refusée, et la page rechargée dit pourquoi, en nommant la facture et le lot.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regle_refusee_par_un_lot_en_cours(pool: MySqlPool) {
    let c = monter(&pool).await;
    let regle = c
        .faire(
            "/api/v1/reconciliation/rules",
            json!({ "label": "Payeur", "matchType": "counterparty_contains",
                    "matchValue": "payeur", "counterpartyAccountId": c.frais }),
        )
        .await["id"]
        .as_i64()
        .unwrap();
    let tx = c.mouvement(c.banque, "-100.00", RELEVE_LE).await;
    assert_eq!(c.proposees(tx, "ruleId").await, [regle]);
    let f = c.facture_fournisseur("100.00", FACTURE_LE).await;
    c.lot(&[f]).await;
    assert_refuse(
        c.accepter(
            json!({ "type": "rule", "bankTransactionId": tx, "ruleId": regle,
                           "counterpartyAccountId": c.frais }),
        )
        .await,
        "RECONCILIATION_RULE_MASKED",
    );
    let ligne = c.ligne(tx).await;
    assert_eq!(ligne["candidates"], json!([]), "{ligne}");
    assert!(!ligne["notice"].is_null(), "{ligne}");
}

// ============================================================
// Dans les deux sens
// ============================================================

/// Un mouvement déjà saisi au journal, sur ce compte : le rattachement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mouvement_deja_au_journal(pool: MySqlPool) {
    let c = monter(&pool).await;
    let e = c.journal(c.frais, c.banque_gl, "30.00", RELEVE_LE).await;
    let tx = c.mouvement(c.banque, "-30.00", RELEVE_LE).await;
    c.rattacher(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-30.00").await;
    c.assert_solde(c.frais, "30.00").await;
}

/// Un virement entre deux comptes : une écriture d'un côté (*Écriture manuelle* ou
/// journal), et le rattachement de l'autre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn virement_entre_deux_comptes(pool: MySqlPool) {
    let c = monter(&pool).await;
    let sortie = c.mouvement(c.banque, "-500.00", RELEVE_LE).await;
    let entree = c.mouvement(c.epargne, "500.00", RELEVE_LE).await;
    let e = c.ecriture_manuelle(c.banque, sortie, c.epargne_gl).await;
    c.rattacher(entree, e).await;

    let e = c
        .journal(c.epargne_gl, c.banque_gl, "200.00", RELEVE_LE)
        .await;
    let sortie2 = c.mouvement(c.banque, "-200.00", RELEVE_LE).await;
    let entree2 = c.mouvement(c.epargne, "200.00", RELEVE_LE).await;
    c.rattacher(sortie2, e).await;
    c.rattacher(entree2, e).await;

    for tx in [sortie, entree, sortie2, entree2] {
        c.assert_statut(tx, "reconciled").await;
    }
    c.assert_solde(c.banque_gl, "-700.00").await;
    c.assert_solde(c.epargne_gl, "700.00").await;
}

/// Un versement d'un prestataire à la banque, dans les deux ordres : une écriture du
/// premier côté traité, et le rattachement du second.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn versement_d_un_prestataire(pool: MySqlPool) {
    let c = monter(&pool).await;
    // Le prestataire d'abord.
    let e = c
        .journal(c.banque_gl, c.paypal_gl, "50.00", RELEVE_LE)
        .await;
    let depart = c.mouvement(c.paypal, "-50.00", RELEVE_LE).await;
    c.rattacher(depart, e).await;
    let arrivee = c.mouvement(c.banque, "50.00", RELEVE_LE).await;
    c.rattacher(arrivee, e).await;
    // La banque d'abord.
    let arrivee2 = c.mouvement(c.banque, "80.00", RELEVE_LE).await;
    let e = c.ecriture_manuelle(c.banque, arrivee2, c.paypal_gl).await;
    let depart2 = c.mouvement(c.paypal, "-80.00", RELEVE_LE).await;
    c.rattacher(depart2, e).await;

    for tx in [depart, arrivee, depart2, arrivee2] {
        c.assert_statut(tx, "reconciled").await;
    }
    c.assert_solde(c.banque_gl, "130.00").await;
    c.assert_solde(c.paypal_gl, "-130.00").await;
}

/// Un paiement enregistré par erreur sur un autre compte bancaire : il s'annule sur la
/// fiche, se repasse sur le bon compte, puis se rattache.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paiement_enregistre_sur_le_mauvais_compte(pool: MySqlPool) {
    let c = monter(&pool).await;
    let client = c.facture_client("100.00", FACTURE_LE).await;
    let recu = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    let e = c
        .regler_client(client, virement(c.epargne), "100.00", RELEVE_LE)
        .await;
    assert!(c.reglements_offerts(recu).await.is_empty());
    c.annuler_reglement_client(client, e).await;
    let e = c
        .regler_client(client, virement(c.banque), "100.00", RELEVE_LE)
        .await;
    c.rattacher_reglement(recu, e).await;

    let fournisseur = c.facture_fournisseur("40.00", FACTURE_LE).await;
    let paye = c.mouvement(c.banque, "-40.00", RELEVE_LE).await;
    c.payer(fournisseur, virement(c.epargne), RELEVE_LE).await;
    assert!(c.ecritures_offertes(paye).await.is_empty());
    let (s, b) = c.annuler_paiement(fournisseur).await;
    assert_eq!(s, 200, "{b}");
    let e = c.payer(fournisseur, virement(c.banque), RELEVE_LE).await;
    c.rattacher(paye, e).await;

    for tx in [recu, paye] {
        c.assert_statut(tx, "reconciled").await;
    }
    c.assert_solde(c.banque_gl, "60.00").await;
    c.assert_solde(c.epargne_gl, "0").await;
    c.assert_client_solde(client, "100.00").await;
    c.assert_fournisseur_paye(fournisseur, "40.00").await;
}

/// Le même cas, le paiement étant saisi par erreur en espèces : il s'annule, se refait sur la
/// banque et se rattache ; la caisse revient à zéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paiement_saisi_en_especes_par_erreur(pool: MySqlPool) {
    let c = monter(&pool).await;
    let caisse = c.attente;
    let client = c.facture_client("100.00", FACTURE_LE).await;
    let recu = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    let e = c
        .regler_client(client, compte_interne(caisse), "100.00", RELEVE_LE)
        .await;
    assert!(c.reglements_offerts(recu).await.is_empty());
    c.annuler_reglement_client(client, e).await;
    let e = c
        .regler_client(client, virement(c.banque), "100.00", RELEVE_LE)
        .await;
    c.rattacher_reglement(recu, e).await;

    let fournisseur = c.facture_fournisseur("40.00", FACTURE_LE).await;
    let paye = c.mouvement(c.banque, "-40.00", RELEVE_LE).await;
    c.payer(fournisseur, compte_interne(caisse), RELEVE_LE)
        .await;
    assert!(c.ecritures_offertes(paye).await.is_empty());
    let (s, b) = c.annuler_paiement(fournisseur).await;
    assert_eq!(s, 200, "{b}");
    let e = c.payer(fournisseur, virement(c.banque), RELEVE_LE).await;
    c.rattacher(paye, e).await;

    c.assert_solde(c.banque_gl, "60.00").await;
    c.assert_solde(caisse, "0").await;
    c.assert_client_solde(client, "100.00").await;
    c.assert_fournisseur_paye(fournisseur, "40.00").await;
}

/// Une écriture saisie d'un autre montant, ou sur un autre compte bancaire, sans facture en
/// cause : *Modifier*, puis le rattachement. La dépense n'est comptée qu'une fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_fausse_modifiee_puis_rattachee(pool: MySqlPool) {
    let c = monter(&pool).await;
    for (banque, saisi) in [(c.banque_gl, "30.00"), (c.epargne_gl, "32.00")] {
        let tx = c.mouvement(c.banque, "-32.00", RELEVE_LE).await;
        let e = c.journal(c.frais, banque, saisi, RELEVE_LE).await;
        assert!(c.ecritures_offertes(tx).await.is_empty());
        let (s, b) = c.modifier_ecriture(e, c.frais, c.banque_gl, "32.00").await;
        assert_eq!(s, 200, "{b}");
        c.rattacher(tx, e).await;
        c.assert_statut(tx, "reconciled").await;
    }
    c.assert_solde(c.banque_gl, "-64.00").await;
    c.assert_solde(c.epargne_gl, "0").await;
    c.assert_solde(c.frais, "64.00").await;
}

/// Le même cas, l'écriture ne se modifiant plus : exercice clos, ou écriture déjà
/// rapprochée. Kesh le refuse et rien ne change ; pour un montant faux, c'est au comptable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_fausse_qui_ne_se_modifie_plus(pool: MySqlPool) {
    let c = monter(&pool).await;
    let rapprochee = c.journal(c.frais, c.banque_gl, "30.00", RELEVE_LE).await;
    let tx = c.mouvement(c.banque, "-30.00", RELEVE_LE).await;
    c.rattacher(tx, rapprochee).await;
    let (s, b) = c
        .modifier_ecriture(rapprochee, c.frais, c.banque_gl, "32.00")
        .await;
    assert_eq!(s, 409, "{b}");

    let e = c.journal(c.frais, c.banque_gl, "31.00", RELEVE_LE).await;
    c.clore_et_ouvrir_le_suivant().await;
    let r = c.modifier_ecriture(e, c.frais, c.banque_gl, "32.00").await;
    assert_erreur(r, 400, "FISCAL_YEAR_CLOSED");
    c.assert_solde(c.frais, "61.00").await;
}

/// Une écriture saisie par erreur sur un autre compte bancaire : elle reste telle quelle.
/// Une écriture entre les deux comptes, à la date du mouvement, remet les soldes justes, et
/// le débit s'y rattache. La charge n'est comptée qu'une fois, à sa date.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_saisie_sur_le_mauvais_compte(pool: MySqlPool) {
    let c = monter(&pool).await;
    let tx = c.mouvement(c.banque, "-30.00", RELEVE_LE).await;
    c.journal(c.frais, c.epargne_gl, "30.00", RELEVE_LE).await;
    assert!(c.ecritures_offertes(tx).await.is_empty());
    let e = c
        .journal(c.epargne_gl, c.banque_gl, "30.00", RELEVE_LE)
        .await;
    c.rattacher(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    for (compte, solde) in [
        (c.banque_gl, "-30.00"),
        (c.epargne_gl, "0"),
        (c.frais, "30.00"),
    ] {
        assert_eq!(c.solde_au(compte, RELEVE_LE).await, dec(solde));
        c.assert_solde(compte, solde).await;
    }
}

/// Le même cas, l'exercice du mouvement étant clos : l'écriture entre les deux comptes est
/// refusée à la date du mouvement, et passe à la date du jour. La charge reste entière
/// dans l'exercice clos, et l'exercice ouvert n'en porte rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_sur_le_mauvais_compte_exercice_clos(pool: MySqlPool) {
    let c = monter(&pool).await;
    let tx = c.mouvement(c.banque, "-30.00", RELEVE_LE).await;
    c.journal(c.frais, c.epargne_gl, "30.00", RELEVE_LE).await;
    c.clore_et_ouvrir_le_suivant().await;
    assert_erreur(
        c.post(
            "/api/v1/journal-entries",
            json!({
                "entryDate": RELEVE_LE, "journal": "Banque", "description": "Correction",
                "lines": [{ "accountId": c.epargne_gl, "debit": "30.00", "credit": "0" },
                          { "accountId": c.banque_gl, "debit": "0", "credit": "30.00" }],
            }),
        )
        .await,
        400,
        "FISCAL_YEAR_CLOSED",
    );
    let jour = common::jour::aujourd_hui_test().to_string();
    let e = c.journal(c.epargne_gl, c.banque_gl, "30.00", &jour).await;
    c.rattacher(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "-30.00").await;
    c.assert_solde(c.epargne_gl, "0").await;
    assert_eq!(c.solde_au(c.frais, RELEVE_LE).await, dec("30.00"));
    c.assert_solde(c.frais, "30.00").await;
    assert_eq!(
        c.solde_au(c.banque_gl, "2026-06-30").await,
        dec("0"),
        "la banque reste fausse à la clôture de l'exercice clos"
    );
}

/// Deux factures réglées une à une pour un seul mouvement ; le reste de la seconde a été
/// soldé. Le premier règlement s'annule, le second est refusé : le premier se refait, à la
/// même date et sur le même compte, et aucune facture payée ne reste ouverte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn factures_reglees_une_a_une_seconde_annulation_refusee(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_client("100.00", FACTURE_LE).await;
    let b = c.facture_client("52.00", FACTURE_LE).await;
    let ea = c
        .regler_client(a, virement(c.banque), "100.00", RELEVE_LE)
        .await;
    let eb = c
        .regler_client(b, virement(c.banque), "50.00", RELEVE_LE)
        .await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_bad_debt_account_id = ? WHERE company_id = ?",
    )
    .bind(c.frais)
    .bind(c.company_id())
    .execute(&pool)
    .await
    .unwrap();
    let version = common::invoice_version(&pool, b).await;
    c.faire(
        &format!("/api/v1/invoices/{b}/write-off"),
        json!({ "nature": "bad_debt", "settledOn": RELEVE_LE, "version": version }),
    )
    .await;
    c.annuler_reglement_client(a, ea).await;
    let id = c.reglement_de(eb).await;
    let (s, corps) = c
        .post(
            &format!("/api/v1/invoices/{b}/settlements/{id}/cancel"),
            json!({}),
        )
        .await;
    assert_erreur((s, corps), 409, "INVOICE_WRITTEN_OFF");
    c.assert_reste_du(a, "100.00").await;

    c.regler_client(a, virement(c.banque), "100.00", RELEVE_LE)
        .await;
    c.assert_client_solde_non_rapproche(a, "100.00").await;
    assert_eq!(c.solde_au(c.banque_gl, RELEVE_LE).await, dec("150.00"));
}

/// Un **paiement et un règlement** de facture sur le mauvais compte, dans un exercice
/// clos : ils ne s'annulent plus. Une écriture du jour, d'un compte bancaire à l'autre,
/// remet les deux soldes justes, et le mouvement du relevé s'y rattache.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paiement_sur_le_mauvais_compte_exercice_clos(pool: MySqlPool) {
    let c = monter(&pool).await;
    let fournisseur = c.facture_fournisseur("40.00", FACTURE_LE).await;
    let paye = c.mouvement(c.banque, "-40.00", RELEVE_LE).await;
    c.payer(fournisseur, virement(c.epargne), RELEVE_LE).await;
    let client = c.facture_client("100.00", FACTURE_LE).await;
    let recu = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    let e = c
        .regler_client(client, virement(c.epargne), "100.00", RELEVE_LE)
        .await;
    c.clore_et_ouvrir_le_suivant().await;
    assert_erreur(
        c.annuler_paiement(fournisseur).await,
        409,
        "FISCAL_YEAR_CLOSED",
    );
    let reglement = c.reglement_de(e).await;
    assert_erreur(
        c.post(
            &format!("/api/v1/invoices/{client}/settlements/{reglement}/cancel"),
            json!({}),
        )
        .await,
        409,
        "FISCAL_YEAR_CLOSED",
    );

    let jour = common::jour::aujourd_hui_test().to_string();
    let e = c.journal(c.epargne_gl, c.banque_gl, "40.00", &jour).await;
    c.rattacher(paye, e).await;
    let e = c.journal(c.banque_gl, c.epargne_gl, "100.00", &jour).await;
    c.rattacher(recu, e).await;
    for tx in [paye, recu] {
        c.assert_statut(tx, "reconciled").await;
    }
    c.assert_solde(c.banque_gl, "60.00").await;
    c.assert_solde(c.epargne_gl, "0").await;
    assert_eq!(
        c.solde_au(c.banque_gl, "2026-06-30").await,
        dec("0"),
        "la banque reste fausse à la clôture de l'exercice clos"
    );
    assert_eq!(c.statut_fournisseur(fournisseur).await, "paid");
    c.assert_reste_du(client, "0").await;
}

/// Un règlement saisi en espèces par erreur, qui ne s'annule plus dans un exercice ouvert (le
/// reste de la facture a été soldé) : une écriture entre la caisse et la banque, à la date du
/// mouvement, puis le rattachement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglement_en_especes_par_erreur_annulation_refusee(pool: MySqlPool) {
    let c = monter(&pool).await;
    let caisse = c.attente;
    let f = c.facture_client("52.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "50.00", RELEVE_LE).await;
    let e = c
        .regler_client(f, compte_interne(caisse), "50.00", RELEVE_LE)
        .await;
    c.solder_le_reste(f).await;
    let id = c.reglement_de(e).await;
    let r = c
        .post(
            &format!("/api/v1/invoices/{f}/settlements/{id}/cancel"),
            json!({}),
        )
        .await;
    assert_erreur(r, 409, "INVOICE_WRITTEN_OFF");
    let e = c.journal(c.banque_gl, caisse, "50.00", RELEVE_LE).await;
    c.rattacher(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    assert_eq!(c.solde_au(c.banque_gl, RELEVE_LE).await, dec("50.00"));
    assert_eq!(c.solde_au(caisse, RELEVE_LE).await, dec("0"));
    c.assert_client_solde(f, "52.00").await;
}

/// Plusieurs factures réglées une à une pour un seul mouvement, dans un exercice clos :
/// l'annulation est refusée, rien ne se rattache, chez un client comme chez un
/// fournisseur. Les factures restent réglées et la banque est juste : on n'y touche plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn factures_reglees_une_a_une_exercice_clos_n_aboutit_pas(pool: MySqlPool) {
    let c = monter(&pool).await;
    let a = c.facture_fournisseur("100.00", FACTURE_LE).await;
    let b = c.facture_fournisseur("50.00", FACTURE_LE).await;
    let debit = c.mouvement(c.banque, "-150.00", RELEVE_LE).await;
    for f in [a, b] {
        c.payer(f, virement(c.banque), RELEVE_LE).await;
    }
    let x = c.facture_client("30.00", FACTURE_LE).await;
    let y = c.facture_client("40.00", FACTURE_LE).await;
    let credit = c.mouvement(c.banque, "70.00", RELEVE_LE).await;
    let e = c
        .regler_client(x, virement(c.banque), "30.00", RELEVE_LE)
        .await;
    c.regler_client(y, virement(c.banque), "40.00", RELEVE_LE)
        .await;
    c.clore_et_ouvrir_le_suivant().await;
    assert_erreur(c.annuler_paiement(a).await, 409, "FISCAL_YEAR_CLOSED");
    let reglement = c.reglement_de(e).await;
    assert_erreur(
        c.post(
            &format!("/api/v1/invoices/{x}/settlements/{reglement}/cancel"),
            json!({}),
        )
        .await,
        409,
        "FISCAL_YEAR_CLOSED",
    );
    for tx in [debit, credit] {
        assert!(c.ecritures_offertes(tx).await.is_empty());
        c.assert_statut(tx, "pending").await;
    }
    assert!(c.reglements_offerts(credit).await.is_empty());
    c.assert_solde(c.banque_gl, "-80.00").await;
    for f in [a, b] {
        assert_eq!(c.statut_fournisseur(f).await, "paid");
    }
    for f in [x, y] {
        c.assert_reste_du(f, "0").await;
    }
}

/// La même transaction importée deux fois : la seconde se rejette.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transaction_importee_deux_fois(pool: MySqlPool) {
    let c = monter(&pool).await;
    let f = c.facture_client("100.00", FACTURE_LE).await;
    let tx = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    let double = c.mouvement(c.banque, "100.00", RELEVE_LE).await;
    assert_accepte(c.accepter_client(tx, f).await);
    c.rejeter(double).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_statut(double, "rejetée").await;
    c.assert_solde(c.banque_gl, "100.00").await;
    c.assert_client_solde(f, "100.00").await;
}

/// Une recette avec TVA et sans facture : l'écriture se passe au journal, avec son code, puis
/// la transaction s'y rattache. *Écriture manuelle* n'aurait pas de code TVA.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mouvement_avec_tva_sans_facture(pool: MySqlPool) {
    let c = monter(&pool).await;
    let company = c.company_id();
    let tva_due = compte(&pool, company, "2200", "TVA due", "Liability").await;
    sqlx::query("UPDATE accounts SET role = 'VatPayable' WHERE id = ?")
        .bind(tva_due)
        .execute(&pool)
        .await
        .unwrap();
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, deductible_pct) \
         VALUES (?, 'V81', 'Libellé', 'sale', 'normal', 1, 0, '100') RETURNING id",
    )
    .bind(company)
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut db = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut db,
        company,
        &VatRegistrationFields {
            registered_from: "2021-01-01".parse().unwrap(),
            registered_to: None,
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    vat_settings::create_year_in_tx(
        &mut db,
        company,
        &ReglageAnnee {
            year: 2026,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    db.commit().await.unwrap();

    let tx = c.mouvement(c.banque, "108.10", RELEVE_LE).await;
    let e = c
        .faire(
            "/api/v1/journal-entries",
            json!({
                "entryDate": RELEVE_LE, "journal": "Banque", "description": "Vente au comptant",
                "lines": [
                    { "accountId": c.banque_gl, "debit": "108.10", "credit": "0" },
                    { "accountId": c.seeded.accounts["3000"], "debit": "0", "credit": "100.00",
                      "vat": { "codeId": code, "role": "base", "group": 1 } },
                    { "accountId": tva_due, "debit": "0", "credit": "8.10",
                      "vat": { "codeId": code, "role": "tax", "group": 1 } }],
            }),
        )
        .await["id"]
        .as_i64()
        .unwrap();
    c.rattacher(tx, e).await;
    c.assert_statut(tx, "reconciled").await;
    c.assert_solde(c.banque_gl, "108.10").await;
    c.assert_solde(tva_due, "-8.10").await;
}

/// Une dépense et une recette sans facture : *Écriture manuelle*.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mouvement_sans_facture(pool: MySqlPool) {
    let c = monter(&pool).await;
    let depense = c.mouvement(c.banque, "-12.00", RELEVE_LE).await;
    let recette = c.mouvement(c.banque, "7.00", RELEVE_LE).await;
    c.ecriture_manuelle(c.banque, depense, c.frais).await;
    c.ecriture_manuelle(c.banque, recette, c.seeded.accounts["3000"])
        .await;
    for tx in [depense, recette] {
        c.assert_statut(tx, "reconciled").await;
    }
    c.assert_solde(c.banque_gl, "-5.00").await;

    // Un prêt reçu, un apport, un dépôt de la caisse : le compte change, non le geste.
    let c_id = c.company_id();
    for (numero, nom, genre, montant) in [
        ("2400", "Prêt", "Liability", "500.00"),
        ("2800", "Capital", "Liability", "300.00"),
        ("1000", "Caisse", "Asset", "200.00"),
    ] {
        let existant: Option<i64> =
            sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = ?")
                .bind(c_id)
                .bind(numero)
                .fetch_optional(&pool)
                .await
                .unwrap();
        let contrepartie = match existant {
            Some(id) => id,
            None => compte(&pool, c_id, numero, nom, genre).await,
        };
        let tx = c.mouvement(c.banque, montant, RELEVE_LE).await;
        c.ecriture_manuelle(c.banque, tx, contrepartie).await;
        c.assert_statut(tx, "reconciled").await;
        c.assert_solde(contrepartie, &format!("-{montant}")).await;
    }
    c.assert_solde(c.banque_gl, "995.00").await;
}

// ============================================================
// Relevé CSV : les gestes conseillés après coup (#2371, #2372)
// ============================================================

/// Date, libellé, montant, frais, état.
const RELEVE_CSV: &str = "Date,Description,Amount,Fee,State\n\
    2026-06-20,Cash withdrawal,-50.00,1.50,COMPLETED\n\
    2026-06-21,Shop,-20.00,0.00,REVERTED\n";

impl Ctx {
    /// Un profil qui lit [`RELEVE_CSV`], avec les colonnes facultatives `de_plus` :
    /// créé, ou complété si `id` le donne. Rend son id.
    async fn profil_csv(&self, id: Option<i64>, de_plus: Value) -> i64 {
        let mut colonnes = json!({ "date": 0, "details": 1, "amount": 2 });
        colonnes
            .as_object_mut()
            .unwrap()
            .extend(de_plus.as_object().unwrap().clone());
        let corps = json!({
            "bankName": "Relevé CSV", "filenamePattern": null, "columnMapping": colonnes,
            "dateFormat": "%Y-%m-%d", "decimalSeparator": ".", "fieldSeparator": ",",
            "encoding": null, "headerRowCount": 1, "debitSign": "positive",
        });
        let (methode, chemin) = match id {
            None => (reqwest::Method::POST, "/api/v1/bank-profiles".to_string()),
            Some(id) => (reqwest::Method::PUT, format!("/api/v1/bank-profiles/{id}")),
        };
        let (s, b) = self
            .requete(&self.comptable, methode, &chemin, Some(corps))
            .await;
        assert!(s == 200 || s == 201, "profil : {s} {b}");
        b["id"].as_i64().unwrap()
    }

    /// Dépose `csv` sur la banque ; `malgre` confirme un fichier déjà importé.
    async fn deposer_csv(&self, profil: i64, csv: &str, malgre: bool) -> Value {
        use reqwest::multipart::{Form, Part};
        let fichier = Part::bytes(csv.as_bytes().to_vec())
            .file_name("releve.csv")
            .mime_str("text/csv")
            .unwrap();
        let mut form = Form::new()
            .part("file", fichier)
            .text("bankAccountId", self.banque.to_string())
            .text("bankProfileId", profil.to_string());
        if malgre {
            form = form.text("confirmDuplicateFile", "true");
        }
        let resp = self
            .client
            .post(format!("{}/api/v1/bank-imports", self.base_url))
            .bearer_auth(&self.comptable)
            .multipart(form)
            .send()
            .await
            .unwrap();
        let s = resp.status().as_u16();
        let b: Value = resp.json().await.unwrap();
        assert_eq!(s, 201, "dépôt : {b}");
        b
    }

    /// Les transactions en base : id et montant, dans l'ordre d'import.
    async fn transactions(&self) -> Vec<(i64, Decimal)> {
        sqlx::query_as("SELECT id, amount FROM bank_transactions ORDER BY id")
            .fetch_all(&self.pool)
            .await
            .unwrap()
    }

    async fn supprimer_import(&self, import: i64) -> (u16, Value) {
        let chemin = format!("/api/v1/bank-imports/{import}");
        self.requete(&self.comptable, reqwest::Method::DELETE, &chemin, None)
            .await
    }
}

/// « Vous aviez déjà ajouté ces frais vous-même », par une écriture : le fichier se
/// redépose, les frais seuls entrent, et leur transaction se rattache à l'écriture.
/// Rien n'est compté deux fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn frais_d_un_csv_rattaches_a_l_ecriture_deja_passee(pool: MySqlPool) {
    let c = monter(&pool).await;
    let profil = c.profil_csv(None, json!({})).await;
    c.deposer_csv(profil, RELEVE_CSV, false).await;
    let e = c.journal(c.frais, c.banque_gl, "1.50", RELEVE_LE).await;

    c.profil_csv(Some(profil), json!({ "fee": 3 })).await;
    c.deposer_csv(profil, RELEVE_CSV, true).await;
    let lues = c.transactions().await;
    let montants: Vec<Decimal> = lues.iter().map(|t| t.1).collect();
    assert_eq!(montants, [dec("-50.00"), dec("-20.00"), dec("-1.50")]);

    c.rattacher(lues[2].0, e).await;
    c.assert_statut(lues[2].0, "reconciled").await;
    c.assert_solde(c.frais, "1.50").await;
    c.assert_solde(c.banque_gl, "-1.50").await;
}

/// « Une opération annulée semble déjà dans Kesh », import CSV : le rapprochement
/// s'annule, l'import se supprime, et le même fichier se redépose avec la colonne
/// d'état. L'opération annulée n'y est plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_csv_supprime_puis_redepose_avec_l_etat(pool: MySqlPool) {
    let c = monter(&pool).await;
    let profil = c.profil_csv(None, json!({})).await;
    let import = c.deposer_csv(profil, RELEVE_CSV, false).await["id"]
        .as_i64()
        .unwrap();
    for (tx, _) in c.transactions().await {
        c.ecriture_manuelle(c.banque, tx, c.frais).await;
    }
    c.assert_solde(c.banque_gl, "-70.00").await;

    let (s, b) = c.supprimer_import(import).await;
    assert!(s >= 400, "rapproché, il ne se supprime pas : {s} {b}");
    for (tx, _) in c.transactions().await {
        let (s, b) = c.annuler_rapprochement(tx).await;
        assert_eq!(s, 200, "{b}");
    }
    let (s, b) = c.supprimer_import(import).await;
    assert!((200..300).contains(&s), "{s} {b}");
    c.assert_solde(c.banque_gl, "0").await;

    c.profil_csv(Some(profil), json!({ "state": 4 })).await;
    let b = c.deposer_csv(profil, RELEVE_CSV, false).await;
    assert_eq!(b["setAsideCount"], 1, "{b}");
    let lues = c.transactions().await;
    assert_eq!(lues.len(), 1);
    assert_eq!(lues[0].1, dec("-50.00"));
    c.ecriture_manuelle(c.banque, lues[0].0, c.frais).await;
    c.assert_solde(c.banque_gl, "-50.00").await;
}

/// « Tous les frais du fichier sont négatifs », alors qu'ils sont payés : la colonne
/// se vide au profil, le fichier s'importe sans ses frais, et un relevé saisi à la
/// main les ajoute. Le solde rejoint celui de la banque.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn frais_negatifs_d_un_csv_saisis_a_la_main(pool: MySqlPool) {
    let c = monter(&pool).await;
    let csv = "Date,Description,Amount,Fee,State\n\
        2026-06-20,Top-up,100.00,-3.20,COMPLETED\n\
        2026-06-21,Cash withdrawal,-50.00,-1.50,COMPLETED\n";
    let profil = c.profil_csv(None, json!({ "fee": 3 })).await;
    c.profil_csv(Some(profil), json!({})).await;
    c.deposer_csv(profil, csv, false).await;

    let frais = |le: &str, montant: &str| json!({ "bookingDate": le, "details": "Frais", "amount": montant, "direction": "debit" });
    let saisi = c
        .faire(
            "/api/v1/bank-imports/manual",
            json!({
                "bankAccountId": c.banque, "periodFrom": "2026-06-20", "periodTo": "2026-06-21",
                "lines": [frais("2026-06-20", "3.20"), frais("2026-06-21", "1.50")],
            }),
        )
        .await;
    assert_eq!(saisi["transactionCount"], 2, "{saisi}");

    let lues = c.transactions().await;
    let montants: Vec<Decimal> = lues.iter().map(|t| t.1).collect();
    assert_eq!(
        montants,
        [dec("100.00"), dec("-50.00"), dec("-3.20"), dec("-1.50")]
    );
    for (tx, _) in lues {
        c.ecriture_manuelle(c.banque, tx, c.frais).await;
        c.assert_statut(tx, "reconciled").await;
    }
    c.assert_solde(c.banque_gl, "45.30").await;
}
