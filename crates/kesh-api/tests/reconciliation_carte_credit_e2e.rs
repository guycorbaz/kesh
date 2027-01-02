//! Story 111-9 (#1033) — la réconciliation ne règle jamais une facture client
//! par une transaction de carte de crédit.
//!
//! - AC1 : `POST /reconciliation/accept` `{type: "invoice"}` sur une carte →
//!   `200`, `failed[0].errorCode = SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`, rien d'écrit ;
//! - AC2 : idem `{type: "invoice_group"}` ;
//! - AC3 : lot mixte (client refusé, fournisseur accepté) ;
//! - AC4 : `GET /reconciliation/proposals` d'une carte, aucune facture client ;
//! - AC5 : `GET …/group-candidates` d'un crédit de carte, liste vide ;
//! - AC6 : un compte bancaire ordinaire règle toujours une facture client.
//!
//! Montage du binaire `reconciliation_group_e2e` (factures validées à la main,
//! transactions posées par le dépôt) ; la carte se crée par la route. Décor
//! synthétique. Pré-requis : MariaDB.
#![allow(clippy::too_many_arguments)]
#![allow(dead_code)]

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
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    BankImportSourceFormat, NewBankAccount, NewBankImport, NewBankTransaction, NewInvoice,
    NewInvoiceLine, NewJournalEntry, NewJournalEntryLine, NewSupplierInvoice,
    NewSupplierInvoiceLine,
};
use kesh_db::repositories::{
    bank_accounts, bank_imports, invoices, journal_entries, supplier_invoices,
};
use kesh_db::test_fixtures::{SeededCompany, mark_onboarding_complete, seed_accounting_company};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

const IBAN_A: &str = "CH4431999123000889012";
const IBAN_B: &str = "CH9300762011623852957";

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

// ============================================================
// Contexte et montages
// ============================================================

/// La société du seed, onboarding terminé ; un compte 1020 *Banque* et un compte
/// bancaire ordinaire lié (`bank`) ; un passif 2030 et une carte liée (`carte`) ;
/// le serveur et un JWT `Admin`.
struct Ctx {
    pool: MySqlPool,
    app: TestApp,
    jwt: String,
    seeded: SeededCompany,
    bank: i64,
    carte: i64,
}

async fn monter(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    let ledger = compte(pool, seeded.company_id, "1020", "Banque", "Asset").await;
    let passif = compte(pool, seeded.company_id, "2030", "Carte Visa", "Liability").await;
    let app = spawn_app(pool.clone()).await;
    // Le compte de dettes fournisseurs, requis par la validation d'une facture
    // fournisseur (montage de `credit_card_e2e`).
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(seeded.accounts["2000"])
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .unwrap();
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);
    let mut ctx = Ctx {
        pool: pool.clone(),
        app,
        jwt,
        seeded,
        bank: 0,
        carte: 0,
    };
    ctx.bank = ctx.compte_bancaire(IBAN_A, ledger).await;
    ctx.carte = ctx.creer_carte(passif).await;
    ctx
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

impl Ctx {
    fn company_id(&self) -> i64 {
        self.seeded.company_id
    }

    fn url(&self, chemin: &str) -> String {
        format!("{}{}", self.app.base_url, chemin)
    }

    async fn req(
        &self,
        methode: reqwest::Method,
        chemin: &str,
        corps: Option<Value>,
    ) -> (u16, Value) {
        let mut r = self
            .app
            .client
            .request(methode, self.url(chemin))
            .bearer_auth(&self.jwt);
        if let Some(c) = corps {
            r = r.json(&c);
        }
        let resp = r.send().await.unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    async fn post(&self, chemin: &str, corps: Value) -> (u16, Value) {
        self.req(reqwest::Method::POST, chemin, Some(corps)).await
    }

    async fn get(&self, chemin: &str) -> (u16, Value) {
        self.req(reqwest::Method::GET, chemin, None).await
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

    /// Une carte de crédit liée à `ledger` (passif), créée par la route.
    async fn creer_carte(&self, ledger: i64) -> i64 {
        let (s, b) = self
            .post(
                "/api/v1/bank-accounts",
                json!({
                    "accountKind": "credit_card",
                    "bankName": "Visa",
                    "description": "Personnel",
                    "cardLast4": "4821",
                    "journalAccountId": ledger,
                }),
            )
            .await;
        assert_eq!(s, 201, "carte : {b}");
        b["id"].as_i64().unwrap()
    }

    async fn contact(&self, nom: &str) -> i64 {
        sqlx::query_scalar(
            "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
             VALUES (?, 'Entreprise', ?, TRUE, TRUE) RETURNING id",
        )
        .bind(self.company_id())
        .bind(nom)
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }

    /// Une facture client validée de `montant` (quatre décimales admises),
    /// datée `date`, du client `client` : écriture de vente `D 1100 / C 3000`.
    async fn facture_de(&self, client: &str, numero: &str, montant: &str, date: &str) -> i64 {
        self.facture_projet(client, numero, montant, date, None)
            .await
    }

    async fn facture(&self, numero: &str, montant: &str, date: &str) -> i64 {
        self.facture_de(&format!("Client {numero}"), numero, montant, date)
            .await
    }

    async fn facture_projet(
        &self,
        client: &str,
        numero: &str,
        montant: &str,
        date: &str,
        project_id: Option<i64>,
    ) -> i64 {
        self.facture_sur(
            client,
            numero,
            montant,
            date,
            project_id,
            self.seeded.accounts["1100"],
        )
        .await
    }

    /// Une facture validée dont l'écriture de vente débite `receivable`.
    async fn facture_sur(
        &self,
        client: &str,
        numero: &str,
        montant: &str,
        date: &str,
        project_id: Option<i64>,
        receivable: i64,
    ) -> i64 {
        self.facture_lignes(
            client,
            numero,
            &[(dec(montant), Decimal::ZERO)],
            date,
            project_id,
            receivable,
        )
        .await
    }

    /// Story 101-9b — une facture validée portant `lignes` (HT, taux) : écriture de
    /// vente `D créance TTC / C 3000 HT / C TVA due (2000) par taux`. Au taux 0,
    /// c'est l'écriture de [`Ctx::facture_sur`].
    async fn facture_lignes(
        &self,
        client: &str,
        numero: &str,
        lignes: &[(Decimal, Decimal)],
        date: &str,
        project_id: Option<i64>,
        receivable: i64,
    ) -> i64 {
        let s = &self.seeded;
        let contact_id = self.contact(client).await;
        let inv = invoices::create(
            &self.pool,
            Acteur::utilisateur(s.admin_user_id),
            NewInvoice {
                company_id: s.company_id,
                contact_id,
                date: d(date),
                due_date: Some(d(date)),
                payment_terms: None,
                project_id,
                vat_rounding: Default::default(),
                reverse_charge: None,
                lines: lignes
                    .iter()
                    .map(|(ht, taux)| NewInvoiceLine {
                        vat_code_id: None,
                        price_type: Default::default(),
                        description: "Prestation".into(),
                        quantity: Decimal::ONE,
                        unit_price: *ht,
                        vat_rate: *taux,
                        revenue_account_id: Some(s.accounts["3000"]),
                        line_type: kesh_db::entities::LineType::Priced,
                    })
                    .collect(),
            },
        )
        .await
        .expect("facture")
        .0;
        // Fusion de la release 0.29.0 : le pied de l'Epic 85 (règle `per_line`, sans
        // arrondi) remplace `vat::invoice_total_ttc` et `vat::vat_breakdown_by_rate`.
        let pied = {
            use kesh_core::accounting::pied::{ArrondiPied, LignePied, pied};
            pied(
                &lignes
                    .iter()
                    .map(|(m, t)| LignePied::net(*m, *t))
                    .collect::<Vec<_>>(),
                kesh_core::accounting::VatRounding::PerLine,
                ArrondiPied::Fige(Decimal::ZERO),
            )
            .expect("pied")
        };
        let ttc = pied.total;
        let ht: Decimal = lignes.iter().map(|(h, _)| *h).sum();
        let mut lines = vec![
            NewJournalEntryLine {
                account_id: receivable,
                debit: ttc,
                credit: Decimal::ZERO,
                project_id: None,
                foreign: None,
                vat: None,
            },
            NewJournalEntryLine {
                account_id: s.accounts["3000"],
                debit: Decimal::ZERO,
                credit: ht,
                project_id: None,
                foreign: None,
                vat: None,
            },
        ];
        for taux in pied.par_taux.iter().filter(|t| t.taux > Decimal::ZERO) {
            lines.push(NewJournalEntryLine {
                account_id: s.accounts["2000"],
                debit: Decimal::ZERO,
                credit: taux.tva,
                project_id: None,
                foreign: None,
                vat: None,
            });
        }
        let je = journal_entries::create_with_policy(
            &self.pool,
            s.fiscal_year_id,
            Acteur::utilisateur(s.admin_user_id),
            NewJournalEntry {
                company_id: s.company_id,
                entry_date: d(date),
                journal: Journal::Ventes,
                description: "Vente".into(),
                project_id: None,
                lines,
            },
            // Story 94-6 (#1652) : relevé par exécution, la politique par défaut (`Refuse`)
            // fait rougir 8 test(s) de ce binaire : `le_tableau_de_la_decision`,
            // `les_controles_du_compte_choisi`, `projet_archive_et_paiement_anterieur`,
            // `la_vue_selon_l_ecart_et_la_facture_qui_bloque`,
            // `deux_lots_concurrents_ne_reglent_pas_deux_fois`,
            // `cinquante_factures_sont_admises`, `l_ecart_dans_les_deux_sens`,
            // `l_ordre_des_controles_de_la_difference`. Écritures identiques à dessein (décor,
            // ce que ces tests jugent n'est pas le doublon) : tous les appels de cette
            // fonction, collision ou non, restent `Confirmed`.
            kesh_db::repositories::duplicate_policy::DuplicatePolicy::Confirmed,
        )
        .await
        .expect("écriture de vente");
        sqlx::query(
            "UPDATE invoices SET status = 'validated', journal_entry_id = ?, invoice_number = ? \
             WHERE id = ?",
        )
        .bind(je.entry.id)
        .bind(numero)
        .bind(inv.id)
        .execute(&self.pool)
        .await
        .unwrap();
        inv.id
    }

    /// Une facture fournisseur `open` (posée en SQL : la recherche ne lit que
    async fn transaction_sur(&self, bank: i64, montant: &str, devise: &str, le: &str) -> i64 {
        self.transaction_referencee(bank, montant, devise, le, None)
            .await
    }

    /// Story 101-9c — comme [`Ctx::transaction_sur`], avec la référence du relevé
    /// (le numéro de la facture fait une proposition réelle : score de référence).
    async fn transaction_referencee(
        &self,
        bank: i64,
        montant: &str,
        devise: &str,
        le: &str,
        reference: Option<&str>,
    ) -> i64 {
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
                statement_id: Some(format!("GRP-{cle}")),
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
                reference: reference.map(Into::into),
                details: "Virement groupé".into(),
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

    async fn transaction(&self, montant: &str, le: &str) -> i64 {
        self.transaction_sur(self.bank, montant, "CHF", le).await
    }

    /// `POST /reconciliation/accept` sur le compte `bank`.
    async fn accepter_sur(&self, bank: i64, proposals: Value) -> (u16, Value) {
        self.post(
            "/api/v1/reconciliation/accept",
            json!({ "bankAccountId": bank, "proposals": proposals }),
        )
        .await
    }

    async fn candidats(&self, tx: i64, query: &str) -> (u16, Value) {
        self.get(&format!(
            "/api/v1/reconciliation/transactions/{tx}/group-candidates{query}"
        ))
        .await
    }

    async fn ids_candidats(&self, tx: i64, query: &str) -> Vec<i64> {
        let (s, b) = self.candidats(tx, query).await;
        assert_eq!(s, 200, "candidats : {b}");
        b["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_i64().unwrap())
            .collect()
    }

    async fn scalaire(&self, sql: &str, id: i64) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .unwrap_or_else(|e| panic!("{sql} : {e}"))
    }

    /// Une empreinte de ce que le geste écrit.
    async fn empreinte(&self) -> Vec<i64> {
        let mut out = Vec::new();
        for sql in [
            "SELECT COUNT(*) FROM journal_entries",
            "SELECT COUNT(*) FROM journal_entry_lines",
            "SELECT COUNT(*) FROM invoice_settlements",
            "SELECT COUNT(*) FROM audit_log",
            "SELECT CAST(COALESCE(SUM(version), 0) AS SIGNED) FROM invoices",
            "SELECT COUNT(*) FROM bank_transactions WHERE status = 'reconciled'",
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

    /// Les montants écrits sur `account` dans l'écriture `entry` :
    /// `crédit − débit`.
    async fn solde_ligne(&self, entry: i64, account: i64) -> Option<Decimal> {
        sqlx::query_scalar::<_, Option<Decimal>>(
            "SELECT SUM(credit - debit) FROM journal_entry_lines \
             WHERE entry_id = ? AND account_id = ?",
        )
        .bind(entry)
        .bind(account)
        .fetch_one(&self.pool)
        .await
        .unwrap()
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

// ============================================================
// AC5 — la recherche
// ============================================================

impl Ctx {
    /// Une facture fournisseur validée (écriture d'achat comprise) de `montant` CHF.
    async fn facture_fournisseur_validee(&self, montant: rust_decimal::Decimal) -> i64 {
        let fournisseur = self.contact("Fournisseur SA").await;
        supplier_invoices::create_validated(
            &self.pool,
            NewSupplierInvoice {
                company_id: self.company_id(),
                contact_id: fournisseur,
                supplier_invoice_number: Some("FF-1".into()),
                invoice_date: d("2026-06-15"),
                due_date: None,
                creditor_iban: None,
                creditor_qr_iban: None,
                payment_reference: None,
                expected_payment_amount: None,
                project_id: None,
                prices_include_vat: false,
                lines: vec![NewSupplierInvoiceLine {
                    vat_code_id: None,
                    vat_amount: None,
                    declared_base_amount: None,
                    description: "Prestation".into(),
                    quantity: Decimal::ONE,
                    unit_price: montant,
                    vat_rate: Decimal::ZERO,
                    expense_account_id: self.seeded.accounts["4000"],
                }],
            },
            Acteur::utilisateur(self.seeded.admin_user_id),
        )
        .await
        .expect("facture fournisseur")
        .invoice
        .id
    }

    /// Les lignes `failed` d'une réponse d'acceptation d'une proposition seule :
    /// `(accepted, failed)`, après les contrôles communs (200).
    async fn accepter_une(&self, bank: i64, proposition: Value) -> (Vec<Value>, Vec<Value>) {
        let (s, b) = self.accepter_sur(bank, json!([proposition])).await;
        assert_eq!(s, 200, "{b}");
        (
            b["accepted"].as_array().unwrap().clone(),
            b["failed"].as_array().unwrap().clone(),
        )
    }

    async fn statut(&self, tx: i64) -> String {
        sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
            .bind(tx)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn proposals(&self, bank: i64) -> Vec<Value> {
        let (s, b) = self
            .get(&format!(
                "/api/v1/reconciliation/proposals?bankAccountId={bank}"
            ))
            .await;
        assert_eq!(s, 200, "{b}");
        b["proposals"].as_array().unwrap().clone()
    }
}

const CARTE: &str = "SETTLEMENT_ACCOUNT_IS_CREDIT_CARD";

// ============================================================
// AC1, AC2 — l'acceptation d'une facture client, seule ou groupée
// ============================================================

/// AC1 — `type: "invoice"` sur une transaction de carte : `200`, refusée par
/// proposition, rien d'écrit, transaction toujours `pending`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_client_n_est_pas_reglee_par_une_carte(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let f = ctx.facture("F-1", "100.00", "2026-06-01").await;
    let tx = ctx
        .transaction_sur(ctx.carte, "100.00", "CHF", "2026-06-20")
        .await;
    let avant = ctx.empreinte().await;
    let (acceptees, refusees) = ctx
        .accepter_une(
            ctx.carte,
            json!({ "type": "invoice", "bankTransactionId": tx, "invoiceId": f }),
        )
        .await;
    assert!(acceptees.is_empty(), "{acceptees:?}");
    assert_eq!(refusees.len(), 1);
    assert_eq!(refusees[0]["bankTransactionId"], tx);
    assert_eq!(refusees[0]["errorCode"], CARTE);
    assert_eq!(refusees[0]["details"]["bankAccountId"], ctx.carte);
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    assert_eq!(ctx.statut(tx).await, "pending");
}

/// AC2 — `type: "invoice_group"` : même refus, même code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_groupe_de_factures_client_n_est_pas_regle_par_une_carte(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let a = ctx.facture("F-1", "500.00", "2026-06-01").await;
    let b = ctx.facture("F-2", "300.00", "2026-06-02").await;
    let tx = ctx
        .transaction_sur(ctx.carte, "800.00", "CHF", "2026-06-20")
        .await;
    let avant = ctx.empreinte().await;
    let (acceptees, refusees) = ctx
        .accepter_une(
            ctx.carte,
            json!({ "type": "invoice_group", "bankTransactionId": tx, "invoiceIds": [a, b] }),
        )
        .await;
    assert!(acceptees.is_empty(), "{acceptees:?}");
    assert_eq!(refusees.len(), 1);
    assert_eq!(refusees[0]["bankTransactionId"], tx);
    assert_eq!(refusees[0]["errorCode"], CARTE);
    assert_eq!(refusees[0]["details"]["bankAccountId"], ctx.carte);
    assert_eq!(ctx.empreinte().await, avant, "rien d'écrit");
    assert_eq!(ctx.statut(tx).await, "pending");
}

/// AC6 — témoin : un compte bancaire ordinaire règle toujours une facture
/// client, seule ou groupée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_compte_bancaire_ordinaire_regle_toujours_une_facture_client(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let f = ctx.facture("F-1", "100.00", "2026-06-01").await;
    let a = ctx.facture("F-2", "500.00", "2026-06-01").await;
    let b = ctx.facture("F-3", "300.00", "2026-06-02").await;
    let t1 = ctx.transaction("100.00", "2026-06-20").await;
    let t2 = ctx.transaction("800.00", "2026-06-20").await;
    let (acceptees, refusees) = ctx
        .accepter_une(
            ctx.bank,
            json!({ "type": "invoice", "bankTransactionId": t1, "invoiceId": f }),
        )
        .await;
    assert_eq!((acceptees.len(), refusees.len()), (1, 0), "{refusees:?}");
    let (acceptees, refusees) = ctx
        .accepter_une(
            ctx.bank,
            json!({ "type": "invoice_group", "bankTransactionId": t2, "invoiceIds": [a, b] }),
        )
        .await;
    assert_eq!((acceptees.len(), refusees.len()), (1, 0), "{refusees:?}");
}

// ============================================================
// AC3 — lot mixte : le fournisseur d'une carte reste légitime
// ============================================================

/// AC3 — sur une carte, la proposition client est refusée, la proposition
/// fournisseur du même lot est acceptée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_lot_mixte_sur_une_carte_accepte_le_fournisseur(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let f = ctx.facture("F-1", "100.00", "2026-06-01").await;
    let ff = ctx.facture_fournisseur_validee(Decimal::from(100)).await;
    let t_client = ctx
        .transaction_sur(ctx.carte, "100.00", "CHF", "2026-06-20")
        .await;
    let t_fournisseur = ctx
        .transaction_sur(ctx.carte, "-100.00", "CHF", "2026-06-20")
        .await;
    let (s, b) = ctx
        .accepter_sur(
            ctx.carte,
            json!([
                { "type": "invoice", "bankTransactionId": t_client, "invoiceId": f },
                { "type": "supplier_invoice", "bankTransactionId": t_fournisseur,
                  "supplierInvoiceId": ff }
            ]),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    let acceptees = b["accepted"].as_array().unwrap();
    let refusees = b["failed"].as_array().unwrap();
    assert_eq!(acceptees.len(), 1, "{b}");
    assert_eq!(acceptees[0]["bankTransactionId"], t_fournisseur);
    assert_eq!(refusees.len(), 1, "{b}");
    assert_eq!(refusees[0]["bankTransactionId"], t_client);
    assert_eq!(refusees[0]["errorCode"], CARTE);
    assert_eq!(ctx.statut(t_client).await, "pending");
}

// ============================================================
// AC4, AC5 — les propositions et les candidates
// ============================================================

/// AC4 — `GET /reconciliation/proposals` : un crédit de carte n'a aucune
/// candidate facture client, un débit garde ses candidates fournisseur ; le
/// compte bancaire ordinaire est inchangé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_propositions_d_une_carte_ne_portent_aucune_facture_client(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    ctx.facture("F-1", "100.00", "2026-06-01").await;
    ctx.facture_fournisseur_validee(Decimal::from(100)).await;
    let t_credit = ctx
        .transaction_sur(ctx.carte, "100.00", "CHF", "2026-06-20")
        .await;
    let t_debit = ctx
        .transaction_sur(ctx.carte, "-100.00", "CHF", "2026-06-20")
        .await;
    let t_banque = ctx.transaction("100.00", "2026-06-20").await;

    let carte = ctx.proposals(ctx.carte).await;
    let du = |ps: &[Value], tx: i64| {
        ps.iter()
            .find(|p| p["bankTransactionId"] == tx)
            .unwrap_or_else(|| panic!("transaction {tx} absente"))["candidates"]
            .as_array()
            .unwrap()
            .clone()
    };
    assert!(
        du(&carte, t_credit).is_empty(),
        "crédit de carte : aucune facture client"
    );
    let debit = du(&carte, t_debit);
    assert_eq!(debit.len(), 1, "{debit:?}");
    assert_eq!(debit[0]["candidateType"], "supplier_invoice");

    let banque = ctx.proposals(ctx.bank).await;
    assert_eq!(du(&banque, t_banque).len(), 1, "compte ordinaire inchangé");
}

/// AC5 — `GET …/group-candidates` : crédit de carte → liste vide ; débit de
/// carte → ses factures fournisseur ; crédit d'un compte ordinaire → inchangé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_recherche_de_groupe_d_une_carte_ne_rend_aucune_facture_client(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let f = ctx.facture("F-1", "100.00", "2026-06-01").await;
    ctx.facture("F-2", "200.00", "2026-06-01").await;
    let ff = ctx.facture_fournisseur_validee(Decimal::from(100)).await;
    let t_credit = ctx
        .transaction_sur(ctx.carte, "300.00", "CHF", "2026-06-20")
        .await;
    let t_debit = ctx
        .transaction_sur(ctx.carte, "-100.00", "CHF", "2026-06-20")
        .await;
    let t_banque = ctx.transaction("300.00", "2026-06-20").await;

    let (s, b) = ctx.candidats(t_credit, "").await;
    assert_eq!(s, 200, "{b}");
    assert!(b["candidates"].as_array().unwrap().is_empty(), "{b}");
    assert!(ctx.ids_candidats(t_debit, "").await.contains(&ff));
    assert!(ctx.ids_candidats(t_banque, "").await.contains(&f));
}

// ============================================================
// Ordre des refus (chemin A) — carte non liée au plan
// ============================================================

/// Une carte non liée au plan est refusée comme « non configurée », avant
/// « carte » (chemin A, bras `Some((None,))`). L'état ne se fabrique pas par
/// l'API (`bank_accounts` refuse une carte sans compte lié, aucun CHECK SQL ne
/// l'impose) : on le pose par un `UPDATE` direct sur une carte créée normalement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_carte_non_liee_est_refusee_comme_non_configuree(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let f = ctx.facture("F-1", "100.00", "2026-06-01").await;
    let tx = ctx
        .transaction_sur(ctx.carte, "100.00", "CHF", "2026-06-20")
        .await;
    sqlx::query("UPDATE bank_accounts SET journal_account_id = NULL WHERE id = ?")
        .bind(ctx.carte)
        .execute(&pool)
        .await
        .unwrap();
    let (_, refusees) = ctx
        .accepter_une(
            ctx.carte,
            json!({ "type": "invoice", "bankTransactionId": tx, "invoiceId": f }),
        )
        .await;
    assert_eq!(refusees.len(), 1);
    assert_eq!(refusees[0]["errorCode"], "BANK_ACCOUNT_NOT_CONFIGURED");
}

// ============================================================
// R1 (revue P1) — le masquage d'une règle sur un crédit de carte
// ============================================================

/// Une règle d'affectation sur le contrepartiste « payeuse », contrepartie 4000.
async fn creer_regle(ctx: &Ctx) -> i64 {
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
    b["id"].as_i64().unwrap()
}

/// R1 — une facture client légèrement trop payée (100.03 pour 100.00, référence
/// = son numéro) masque une règle sur un compte bancaire ordinaire
/// (`RECONCILIATION_RULE_MASKED`, témoin : le décor masque bien), mais **pas**
/// sur une carte de crédit : la facture n'y peut pas être réglée (E4), le geste
/// que le refus conseille est impossible, la règle s'accepte. La proposition
/// (`get_proposals`) et l'acceptation sont d'accord.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_regle_d_une_carte_n_est_pas_masquee_par_une_facture_trop_payee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let regle = creer_regle(&ctx).await;
    ctx.facture("F-1", "100.00", "2026-06-01").await;
    let proposition = |tx: i64| {
        json!({ "type": "rule", "bankTransactionId": tx, "ruleId": regle,
                "counterpartyAccountId": ctx.seeded.accounts["4000"] })
    };

    // Témoin : compte bancaire ordinaire, la règle est masquée.
    let t_banque = ctx
        .transaction_referencee(ctx.bank, "100.03", "CHF", "2026-06-20", Some("F-1"))
        .await;
    let (acceptees, refusees) = ctx.accepter_une(ctx.bank, proposition(t_banque)).await;
    assert!(acceptees.is_empty(), "{acceptees:?}");
    assert_eq!(refusees[0]["errorCode"], "RECONCILIATION_RULE_MASKED");
    let a_une_regle = |propositions: &[Value], tx: i64| {
        propositions
            .iter()
            .filter(|p| p["bankTransactionId"] == tx)
            .flat_map(|p| p["candidates"].as_array().unwrap().iter())
            .any(|c| c["candidateType"] == "rule")
    };
    assert!(
        !a_une_regle(&ctx.proposals(ctx.bank).await, t_banque),
        "témoin : la proposition d'un compte ordinaire ne porte pas la règle"
    );
    assert_eq!(
        refusees[0]["details"]["reason"],
        "invoice_slightly_overpaid"
    );

    // Carte : la proposition porte la règle, et l'acceptation l'admet.
    let t_carte = ctx
        .transaction_referencee(ctx.carte, "100.03", "CHF", "2026-06-20", Some("F-1"))
        .await;
    assert!(
        a_une_regle(&ctx.proposals(ctx.carte).await, t_carte),
        "la proposition d'une carte porte la règle (la facture trop payée ne la masque pas)"
    );
    let (acceptees, refusees) = ctx.accepter_une(ctx.carte, proposition(t_carte)).await;
    assert!(refusees.is_empty(), "{refusees:?}");
    assert_eq!(acceptees.len(), 1);
    assert_eq!(ctx.statut(t_carte).await, "reconciled");
}

/// Story 120-1 (#2092) — la référence QR d'une facture client écarte la règle sur
/// un compte bancaire ordinaire (témoin), jamais sur une carte de crédit : aucune
/// facture client ne s'y règle. Ni avis ni refus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_regle_d_une_carte_n_est_pas_ecartee_par_une_reference_qr(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let regle = creer_regle(&ctx).await;
    let f = ctx.facture("F-1", "100.00", "2026-06-01").await;
    let qrr = kesh_qrbill::validation::build_qrr(ctx.company_id() as u64, f as u64).unwrap();
    let proposition = |tx: i64| {
        json!({ "type": "rule", "bankTransactionId": tx, "ruleId": regle,
                "counterpartyAccountId": ctx.seeded.accounts["4000"] })
    };
    let ligne = |propositions: Vec<Value>, tx: i64| {
        propositions
            .into_iter()
            .find(|p| p["bankTransactionId"] == tx)
            .expect("ligne")
    };

    let t_banque = ctx
        .transaction_referencee(ctx.bank, "40.00", "CHF", "2026-06-20", Some(&qrr))
        .await;
    let p = ligne(ctx.proposals(ctx.bank).await, t_banque);
    assert_eq!(p["candidates"], json!([]), "témoin : {p}");
    assert_eq!(p["notice"]["code"], "invoice_designated_by_reference");
    let (acceptees, refusees) = ctx.accepter_une(ctx.bank, proposition(t_banque)).await;
    assert!(acceptees.is_empty(), "{acceptees:?}");
    assert_eq!(
        refusees[0]["details"]["reason"],
        "invoice_designated_by_reference"
    );

    let t_carte = ctx
        .transaction_referencee(ctx.carte, "40.00", "CHF", "2026-06-20", Some(&qrr))
        .await;
    let p = ligne(ctx.proposals(ctx.carte).await, t_carte);
    assert_eq!(p["notice"], Value::Null, "{p}");
    assert_eq!(p["candidates"][0]["candidateType"], "rule", "{p}");
    let (acceptees, refusees) = ctx.accepter_une(ctx.carte, proposition(t_carte)).await;
    assert!(refusees.is_empty(), "{refusees:?}");
    assert_eq!(acceptees.len(), 1);
    assert_eq!(ctx.statut(t_carte).await, "reconciled");
}
