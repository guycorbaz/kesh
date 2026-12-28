//! Story 82-5a (AC-4 à AC-8) — le code TVA de la ligne de contrepartie à
//! l'acceptation, **par HTTP** :
//!
//! - la règle du rapprochement bancaire (`GET /api/v1/reconciliation/proposals`,
//!   `POST /api/v1/reconciliation/accept`) : méthodes et statuts, choix du corps
//!   (`vatCodeId` absent, `null`, nombre), refus par proposition, candidats qui
//!   montrent le code, audit ;
//! - les frais et règles PayPal (`GET /api/v1/paypal/review`,
//!   `POST /api/v1/paypal/accept`) : transaction en devise et contrepartie en
//!   CHF, contrepartie en devise, revue.
//!
//! Le paiement par carte Wise groupé a son test dans
//! `wise_reconciliation_e2e.rs` (montage de ce fichier-là).
//!
//! Montage : le jeu suisse et les réglages TVA (`common::tva_contrepartie`) ;
//! les codes sont retrouvés par genre, catégorie et méthodes, jamais par leur
//! nom. Fixtures fictives.
//!
//! ⚠️ Harnais recopié (`test_config`, `spawn_app`, `forge_jwt`), comme dans
//! chacun des fichiers E2E de ce répertoire (choix C70).

mod common;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta, Utc};
use common::tva_contrepartie::{
    ComptesTva, assujettir, code_du_jeu, code_propre, code_sans_impot_prealable,
    code_vente_trois_methodes, defaut_du_compte, derniere_trace, designer, installer,
    lignes_codees,
};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_db::entities::{BankImportSourceFormat, NewBankImport, NewBankTransaction};
use kesh_db::repositories::bank_imports;
use kesh_db::test_fixtures::{
    SeededCompany, disable_rounding_to_5_centimes, mark_onboarding_complete,
    seed_accounting_company,
};
use reqwest::multipart;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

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

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

async fn requete(
    app: &TestApp,
    jwt: &str,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    let mut r = app
        .client
        .request(methode, format!("{}{chemin}", app.base_url))
        .bearer_auth(jwt);
    if let Some(c) = corps {
        r = r.json(&c);
    }
    let resp = r.send().await.unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

// ============================================================
// Montage « banque » : règles du rapprochement bancaire, 2024 (8,1 %)
// ============================================================

struct Banque {
    pool: MySqlPool,
    app: TestApp,
    jwt: String,
    seeded: SeededCompany,
    tva: ComptesTva,
    banque: i64,
    produit: i64,
    charge: i64,
    ba: i64,
    regle_vente: i64,
    regle_achat: i64,
}

async fn monter_banque(pool: &MySqlPool) -> Banque {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    disable_rounding_to_5_centimes(pool, seeded.company_id)
        .await
        .expect("arrondi");
    let c = seeded.company_id;
    let tva = installer(pool, c).await;
    let banque = compte(pool, c, "1020", "Asset", None).await;
    let produit = compte(pool, c, "3400", "Revenue", None).await;
    let charge = compte(pool, c, "6500", "Expense", None).await;
    let ba: i64 = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Banque', 'CH9300762011623852957', TRUE, ?)",
    )
    .bind(c)
    .bind(banque)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let regle = |libelle: &'static str, valeur: &'static str, cp: i64| async move {
        sqlx::query(
            "INSERT INTO reconciliation_rules (company_id, label, match_type, match_value, \
             counterparty_account_id) VALUES (?, ?, 'counterparty_contains', ?, ?)",
        )
        .bind(c)
        .bind(libelle)
        .bind(valeur)
        .bind(cp)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
    };
    let regle_vente = regle("Vente", "Client Vente", produit).await;
    let regle_achat = regle("Achat", "Fournisseur Achat", charge).await;
    Banque {
        pool: pool.clone(),
        app: spawn_app(pool.clone()).await,
        jwt: forge_jwt(seeded.admin_user_id, "Admin", c),
        seeded,
        tva,
        banque,
        produit,
        charge,
        ba,
        regle_vente,
        regle_achat,
    }
}

impl Banque {
    fn cid(&self) -> i64 {
        self.seeded.company_id
    }

    /// Une transaction en attente sur le compte bancaire, datée `le`.
    async fn transaction(&self, montant: &str, nom: &str, le: NaiveDate) -> i64 {
        let cle = format!(
            "{montant}-{nom}-{le}-{}",
            Utc::now().timestamp_nanos_opt().unwrap()
        );
        let mut tx = self.pool.begin().await.unwrap();
        let (_, txs) = bank_imports::create_with_transactions(
            &mut tx,
            NewBankImport {
                company_id: self.cid(),
                bank_account_id: self.ba,
                filename: "releve.xml".into(),
                file_hash: format!("{:064x}", md5_like(&cle)),
                source_format: BankImportSourceFormat::Camt053V04,
                statement_id: Some(format!("R-{cle}")),
                period_from: le,
                period_to: le,
                opening_balance: None,
                closing_balance: None,
                transaction_count: 1,
                imported_by_user_id: self.seeded.admin_user_id,
            },
            vec![NewBankTransaction {
                company_id: self.cid(),
                bank_account_id: self.ba,
                booking_date: le,
                value_date: Some(le),
                amount: Decimal::from_str_exact(montant).unwrap(),
                currency: "CHF".into(),
                reference: None,
                details: "Mouvement".into(),
                end_to_end_id: None,
                transaction_id: None,
                counterparty_iban: None,
                counterparty_name: Some(nom.into()),
                counterparty_email: None,
                provider_type: None,
            }],
        )
        .await
        .expect("import");
        tx.commit().await.unwrap();
        txs[0].id
    }

    async fn vente(&self) -> i64 {
        self.transaction("108.10", "Client Vente SA", d(2024, 3, 10))
            .await
    }

    async fn achat(&self) -> i64 {
        self.transaction("-54.05", "Fournisseur Achat SA", d(2024, 3, 12))
            .await
    }

    /// L'acceptation d'une règle ; `vat` : `None` = champ absent, sinon la
    /// valeur de `vatCodeId` (`null` ou nombre).
    fn proposition(&self, t: i64, regle: i64, cp: i64, vat: Option<Value>) -> Value {
        let mut p = json!({
            "type": "rule", "bankTransactionId": t, "ruleId": regle, "counterpartyAccountId": cp,
        });
        if let Some(v) = vat {
            p["vatCodeId"] = v;
        }
        p
    }

    async fn accepter(&self, propositions: Vec<Value>) -> (u16, Value) {
        requete(
            &self.app,
            &self.jwt,
            reqwest::Method::POST,
            "/api/v1/reconciliation/accept",
            Some(json!({ "bankAccountId": self.ba, "proposals": propositions })),
        )
        .await
    }

    /// Accepte une seule proposition, qui doit passer ; rend l'écriture et la
    /// réponse.
    async fn accepter_un(&self, p: Value) -> (i64, Value) {
        let (s, b) = self.accepter(vec![p]).await;
        assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
        (b["accepted"][0]["journalEntryId"].as_i64().unwrap(), b)
    }

    async fn candidats(&self) -> Value {
        let (s, b) = requete(
            &self.app,
            &self.jwt,
            reqwest::Method::GET,
            &format!("/api/v1/reconciliation/proposals?bankAccountId={}", self.ba),
            None,
        )
        .await;
        assert_eq!(s, 200, "{b}");
        b
    }

    /// Le candidat de règle de la transaction `t`.
    async fn candidat(&self, t: i64) -> Value {
        let b = self.candidats().await;
        b["proposals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["bankTransactionId"] == t)
            .and_then(|p| {
                p["candidates"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|c| c["candidateType"] == "rule")
                    .cloned()
            })
            .unwrap_or_else(|| panic!("aucun candidat de règle pour {t} : {b}"))
    }

    async fn vente_code(&self) -> i64 {
        code_du_jeu(&self.pool, self.cid(), "sale", Some("normal"), true, false).await
    }

    async fn achat_code(&self) -> i64 {
        code_du_jeu(
            &self.pool,
            self.cid(),
            "purchase",
            Some("normal"),
            true,
            false,
        )
        .await
    }
}

/// Une empreinte hexadécimale de 64 caractères pour `file_hash` (unique par
/// transaction).
fn md5_like(s: &str) -> u128 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    let a = h.finish() as u128;
    a << 64 | (a ^ 0x5555_5555_5555_5555)
}

// ------------------------------------------------------------
// AC-4 — méthodes et statuts, règle bancaire
// ------------------------------------------------------------

/// Effective, vente par la proposition : base 100.00 au produit, TVA 8.10 au
/// compte de TVA due, même code, même groupe ; candidat montré avant ; audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_vente_effective_proposee_base_et_tva(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::Effective)]).await;
    let vente = b.vente_code().await;
    defaut_du_compte(&pool, b.produit, Some(vente)).await;
    let t = b.vente().await;

    let c = b.candidat(t).await;
    assert_eq!(c["vat"]["status"], "coded", "{c}");
    assert_eq!(c["vat"]["vatCodeId"], vente);
    assert_eq!(c["vat"]["source"], "account");
    assert_eq!(c["vat"]["method"], "effective");
    assert_eq!(c["vat"]["baseAmount"], "100.00");
    assert_eq!(
        c["vat"]["taxLine"],
        json!({ "accountId": b.tva.due, "amount": "8.10", "computed": true })
    );
    assert_eq!(c["vat"]["role"], "VatPayable");
    assert!(c["vat"].get("explicitChoiceRequired").is_none(), "{c}");

    let (e, rep) = b
        .accepter_un(b.proposition(t, b.regle_vente, b.produit, None))
        .await;
    assert!(rep["accepted"][0].get("warnings").is_none(), "{rep}");
    assert_eq!(
        lignes_codees(&pool, e).await,
        vec![
            (b.banque, dec!(108.10), dec!(0), None, None, None),
            (
                b.produit,
                dec!(0),
                dec!(100.00),
                Some(vente),
                Some("base".into()),
                Some(1)
            ),
            (
                b.tva.due,
                dec!(0),
                dec!(8.10),
                Some(vente),
                Some("tax".into()),
                Some(1)
            ),
        ]
    );
    let trace = derniere_trace(&pool, "reconciliation_rule.applied").await;
    assert_eq!(
        trace["vat"],
        json!({ "vat_code_id": vente, "source": "account", "tax_line": true })
    );
}

/// Effective, achat : sans `vatCodeId`, deux lignes sans code
/// (`input_tax_needs_confirmation`) et le candidat le montre avec
/// `explicitChoiceRequired` ; sur `vatCodeId` explicite, base 50.00 et impôt
/// préalable 4.05, audit `tax_line_computed`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_achat_impot_prealable_sur_choix_explicite_seulement(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::Effective)]).await;
    let achat = b.achat_code().await;
    defaut_du_compte(&pool, b.charge, Some(achat)).await;
    let t1 = b.achat().await;

    let c = b.candidat(t1).await;
    assert_eq!(c["vat"]["status"], "coded", "{c}");
    assert_eq!(c["vat"]["explicitChoiceRequired"], true, "{c}");
    assert_eq!(c["vat"]["taxLine"]["amount"], "4.05");
    assert_eq!(c["vat"]["taxLine"]["accountId"], b.tva.prealable);
    assert_eq!(c["vat"]["role"], "VatRecoverable");

    let (e1, _) = b
        .accepter_un(b.proposition(t1, b.regle_achat, b.charge, None))
        .await;
    assert_eq!(
        lignes_codees(&pool, e1).await,
        vec![
            (b.banque, dec!(0), dec!(54.05), None, None, None),
            (b.charge, dec!(54.05), dec!(0), None, None, None),
        ],
        "sans choix explicite : l'écriture d'avant"
    );
    let trace = derniere_trace(&pool, "reconciliation_rule.applied").await;
    assert!(trace.get("vat").is_none(), "{trace}");

    let t2 = b.achat().await;
    let (e2, _) = b
        .accepter_un(b.proposition(t2, b.regle_achat, b.charge, Some(json!(achat))))
        .await;
    assert_eq!(
        lignes_codees(&pool, e2).await,
        vec![
            (b.banque, dec!(0), dec!(54.05), None, None, None),
            (
                b.charge,
                dec!(50.00),
                dec!(0),
                Some(achat),
                Some("base".into()),
                Some(1)
            ),
            (
                b.tva.prealable,
                dec!(4.05),
                dec!(0),
                Some(achat),
                Some("tax".into()),
                Some(1)
            ),
        ]
    );
    let trace = derniere_trace(&pool, "reconciliation_rule.applied").await;
    assert_eq!(
        trace["vat"],
        json!({ "vat_code_id": achat, "source": "override", "tax_line": true, "tax_line_computed": true })
    );
}

/// Achat déductible à 50 % : base 50.00, TVA 2.03, ligne ordinaire 2.02 ;
/// déductible à 0 % : base 50.00 codée, ligne ordinaire 4.05, aucune ligne de
/// TVA.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_achat_partiellement_et_non_deductible(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::Effective)]).await;
    let moitie = code_propre(
        &pool,
        b.cid(),
        "T50",
        "purchase",
        Some("normal"),
        "50",
        true,
    )
    .await;
    let rien = code_propre(&pool, b.cid(), "T00", "purchase", Some("normal"), "0", true).await;
    let t = b.achat().await;
    let (e, rep) = b
        .accepter_un(b.proposition(t, b.regle_achat, b.charge, Some(json!(moitie))))
        .await;
    assert!(rep["accepted"][0].get("warnings").is_none(), "{rep}");
    assert_eq!(
        lignes_codees(&pool, e).await,
        vec![
            (b.banque, dec!(0), dec!(54.05), None, None, None),
            (
                b.charge,
                dec!(50.00),
                dec!(0),
                Some(moitie),
                Some("base".into()),
                Some(1)
            ),
            (
                b.tva.prealable,
                dec!(2.03),
                dec!(0),
                Some(moitie),
                Some("tax".into()),
                Some(1)
            ),
            (b.charge, dec!(2.02), dec!(0), None, None, None),
        ]
    );
    let t = b.achat().await;
    let (e, _) = b
        .accepter_un(b.proposition(t, b.regle_achat, b.charge, Some(json!(rien))))
        .await;
    assert_eq!(
        lignes_codees(&pool, e).await,
        vec![
            (b.banque, dec!(0), dec!(54.05), None, None, None),
            (
                b.charge,
                dec!(50.00),
                dec!(0),
                Some(rien),
                Some("base".into()),
                Some(1)
            ),
            (b.charge, dec!(4.05), dec!(0), None, None, None),
        ]
    );
}

/// TDFN : le code de vente valide en TDFN, base seule 108.10, aucune ligne de
/// TVA ; l'achat effectif seul n'est pas proposé (aucun code, deux lignes).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_tdfn_base_seule(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::NetTaxRate)]).await;
    // Story 86-4c (AC-17) : le jeu suisse n'a plus de vente au taux normal valide
    // en TDFN (le code à option, que ce test lisait, est en méthode effective).
    let vente_tdfn = code_vente_trois_methodes(&pool, b.cid()).await;
    defaut_du_compte(&pool, b.produit, Some(vente_tdfn)).await;
    let achat = b.achat_code().await;
    defaut_du_compte(&pool, b.charge, Some(achat)).await;
    let t = b.vente().await;
    let c = b.candidat(t).await;
    assert_eq!(c["vat"]["method"], "net_tax_rate", "{c}");
    assert!(c["vat"].get("taxLine").is_none(), "{c}");
    let (e, _) = b
        .accepter_un(b.proposition(t, b.regle_vente, b.produit, None))
        .await;
    assert_eq!(
        lignes_codees(&pool, e).await,
        vec![
            (b.banque, dec!(108.10), dec!(0), None, None, None),
            (
                b.produit,
                dec!(0),
                dec!(108.10),
                Some(vente_tdfn),
                Some("base".into()),
                Some(1)
            ),
        ]
    );
    let t = b.achat().await;
    let (e, _) = b
        .accepter_un(b.proposition(t, b.regle_achat, b.charge, None))
        .await;
    assert!(
        lignes_codees(&pool, e).await.iter().all(|l| l.3.is_none()),
        "achat effectif seul : non proposé en TDFN"
    );
}

/// Non assujettie : un défaut imposable n'est pas proposé (aucun code) ; un
/// défaut hors champ l'est, en base seule.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_non_assujettie(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    let vente = b.vente_code().await;
    defaut_du_compte(&pool, b.produit, Some(vente)).await;
    let hors = code_du_jeu(&pool, b.cid(), "outside", None, true, true).await;
    defaut_du_compte(&pool, b.charge, Some(hors)).await;
    let t = b.vente().await;
    let c = b.candidat(t).await;
    assert!(c.get("vat").is_none(), "aucun code proposé : omis — {c}");
    let (e, _) = b
        .accepter_un(b.proposition(t, b.regle_vente, b.produit, None))
        .await;
    assert!(lignes_codees(&pool, e).await.iter().all(|l| l.3.is_none()));
    let t = b.achat().await;
    let (e, _) = b
        .accepter_un(b.proposition(t, b.regle_achat, b.charge, None))
        .await;
    assert_eq!(
        lignes_codees(&pool, e).await,
        vec![
            (b.banque, dec!(0), dec!(54.05), None, None, None),
            (
                b.charge,
                dec!(54.05),
                dec!(0),
                Some(hors),
                Some("base".into()),
                Some(1)
            ),
        ]
    );
}

/// Défaut absent : écriture, réponse, candidat et trace d'audit comme avant
/// la story (aucune clé `vat` ni `warnings`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_defaut_absent_comme_avant(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::Effective)]).await;
    let t = b.vente().await;
    let c = b.candidat(t).await;
    assert!(c.get("vat").is_none(), "{c}");
    let (e, rep) = b
        .accepter_un(b.proposition(t, b.regle_vente, b.produit, None))
        .await;
    let accepte = rep["accepted"][0].as_object().unwrap();
    assert_eq!(
        accepte.keys().cloned().collect::<Vec<_>>(),
        vec![
            "bankTransactionId",
            "invoiceId",
            "journalEntryId",
            "score",
            "supplierInvoiceId"
        ],
        "{rep}"
    );
    assert_eq!(
        lignes_codees(&pool, e).await,
        vec![
            (b.banque, dec!(108.10), dec!(0), None, None, None),
            (b.produit, dec!(0), dec!(108.10), None, None, None),
        ]
    );
    let trace = derniere_trace(&pool, "reconciliation_rule.applied").await;
    assert!(trace.get("vat").is_none(), "{trace}");
}

/// `null` contre une proposition : l'écriture d'avant, et la trace
/// `override_none` ; un code choisi l'emporte sur le défaut.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_null_et_code_choisi(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::Effective)]).await;
    let vente = b.vente_code().await;
    defaut_du_compte(&pool, b.produit, Some(vente)).await;
    let t = b.vente().await;
    let (e, _) = b
        .accepter_un(b.proposition(t, b.regle_vente, b.produit, Some(Value::Null)))
        .await;
    assert!(lignes_codees(&pool, e).await.iter().all(|l| l.3.is_none()));
    let trace = derniere_trace(&pool, "reconciliation_rule.applied").await;
    assert_eq!(
        trace["vat"],
        json!({ "source": "override_none", "proposed_vat_code_id": vente })
    );
    let hors = code_du_jeu(&pool, b.cid(), "outside", None, true, true).await;
    let t = b.vente().await;
    let (e, _) = b
        .accepter_un(b.proposition(t, b.regle_vente, b.produit, Some(json!(hors))))
        .await;
    assert_eq!(
        lignes_codees(&pool, e).await[1],
        (
            b.produit,
            dec!(0),
            dec!(108.10),
            Some(hors),
            Some("base".into()),
            Some(1)
        )
    );
}

/// `null` contre une proposition **que l'écriture n'aurait pas appliquée**
/// (AC-8, L1 de la revue de code P1) : aucune trace `override_none`, comme
/// sans `null`. Un achat à impôt préalable proposé implicitement
/// (`input_tax_needs_confirmation`), un défaut de genre non automatisé, une
/// vente dont le taux manque à la date (la proposition aurait été refusée).
/// Contre-épreuve : une vente proposée l'aurait codée, la trace est écrite.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_null_contre_une_proposition_sans_effet(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::Effective)]).await;
    let achat = b.achat_code().await;
    defaut_du_compte(&pool, b.charge, Some(achat)).await;
    let t = b.achat().await;
    let (e, _) = b
        .accepter_un(b.proposition(t, b.regle_achat, b.charge, Some(Value::Null)))
        .await;
    assert!(lignes_codees(&pool, e).await.iter().all(|l| l.3.is_none()));
    let trace = derniere_trace(&pool, "reconciliation_rule.applied").await;
    assert!(
        trace.get("vat").is_none(),
        "impôt préalable proposé : {trace}"
    );

    let acquisition: i64 = sqlx::query_scalar(
        "SELECT id FROM vat_codes WHERE company_id = ? AND kind = 'acquisition' ORDER BY id LIMIT 1",
    )
    .bind(b.cid())
    .fetch_one(&pool)
    .await
    .expect("un code d'acquisition dans le jeu");
    let sans_taux = code_propre(
        &pool,
        b.cid(),
        "TZ",
        "sale",
        Some("zzz-absente"),
        "100",
        true,
    )
    .await;
    for (defaut, cas) in [(acquisition, "genre"), (sans_taux, "taux absent")] {
        defaut_du_compte(&pool, b.produit, Some(defaut)).await;
        let t = b.vente().await;
        let (e, _) = b
            .accepter_un(b.proposition(t, b.regle_vente, b.produit, Some(Value::Null)))
            .await;
        assert!(lignes_codees(&pool, e).await.iter().all(|l| l.3.is_none()));
        let trace = derniere_trace(&pool, "reconciliation_rule.applied").await;
        assert!(trace.get("vat").is_none(), "{cas} : {trace}");
    }

    let vente = b.vente_code().await;
    defaut_du_compte(&pool, b.produit, Some(vente)).await;
    let t = b.vente().await;
    b.accepter_un(b.proposition(t, b.regle_vente, b.produit, Some(Value::Null)))
        .await;
    let trace = derniere_trace(&pool, "reconciliation_rule.applied").await;
    assert_eq!(
        trace["vat"],
        json!({ "source": "override_none", "proposed_vat_code_id": vente })
    );
}

// ------------------------------------------------------------
// AC-5, AC-6 — refus par proposition, dans un lot de deux
// ------------------------------------------------------------

/// Chaque refus de TVA va dans `failed[]` (HTTP 200), l'autre proposition du
/// lot passe, rien n'est écrit pour la refusée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_refus_par_proposition(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::Effective)]).await;
    let vente = b.vente_code().await;
    let acquisition: i64 = sqlx::query_scalar(
        "SELECT id FROM vat_codes WHERE company_id = ? AND kind = 'acquisition' ORDER BY id LIMIT 1",
    )
    .bind(b.cid())
    .fetch_one(&pool)
    .await
    .expect("un code d'acquisition dans le jeu");
    let sans_taux = code_propre(
        &pool,
        b.cid(),
        "TZ",
        "sale",
        Some("zzz-absente"),
        "100",
        true,
    )
    .await;
    let inactif = code_propre(&pool, b.cid(), "TI", "sale", Some("normal"), "100", false).await;
    // Un code d'une autre société.
    common::create_test_company(&pool).await;
    let autre: i64 = sqlx::query_scalar("SELECT MAX(id) FROM companies")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_ne!(autre, b.cid());
    let etranger = code_propre(&pool, autre, "TE", "sale", Some("normal"), "100", true).await;

    let cas: Vec<(Value, &str)> = vec![
        (json!(999_999), "VAT_CODE_NOT_FOUND"),
        (json!(etranger), "VAT_CODE_NOT_FOUND"),
        (json!(acquisition), "VAT_CODE_KIND_NOT_AUTOMATED"),
        (json!(sans_taux), "VAT_RATE_MISSING_AT_DATE"),
        (json!(inactif), "VAT_CODE_INACTIVE"),
    ];
    for (choix, attendu) in cas {
        let refusee = b.vente().await;
        let passee = b.vente().await;
        let ecritures: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
            .fetch_one(&pool)
            .await
            .unwrap();
        let (s, rep) = b
            .accepter(vec![
                b.proposition(refusee, b.regle_vente, b.produit, Some(choix.clone())),
                b.proposition(passee, b.regle_vente, b.produit, Some(json!(vente))),
            ])
            .await;
        assert_eq!(s, 200, "{rep}");
        assert_eq!(rep["failed"][0]["bankTransactionId"], refusee, "{rep}");
        assert_eq!(rep["failed"][0]["errorCode"], attendu, "{choix} : {rep}");
        assert_eq!(rep["accepted"][0]["bankTransactionId"], passee, "{rep}");
        let apres: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(apres, ecritures + 1, "une seule écriture : {rep}");
    }
    let (s, rep) = b
        .accepter(vec![b.proposition(
            b.vente().await,
            b.regle_vente,
            b.produit,
            Some(json!(acquisition)),
        )])
        .await;
    assert_eq!(s, 200);
    assert_eq!(
        rep["failed"][0]["details"],
        json!({ "vatCodeId": acquisition, "kind": "acquisition" })
    );
    // Un `vatCodeId` non positif : 400 global nommant le champ.
    let (s, rep) = b
        .accepter(vec![b.proposition(
            b.vente().await,
            b.regle_vente,
            b.produit,
            Some(json!(0)),
        )])
        .await;
    assert_eq!(s, 400, "{rep}");
    assert_eq!(rep["error"]["code"], "VALIDATION_ERROR");
    assert!(
        rep["error"]["message"]
            .as_str()
            .unwrap()
            .contains("vatCodeId"),
        "{rep}"
    );
}

/// Le compte de TVA : non désigné, de mauvais rôle, archivé → refus
/// `CONFIGURATION_REQUIRED` par proposition ; aucune ligne de réglages créée
/// quand elle manque ; le candidat montre `vat_account_missing`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_compte_de_tva_requis(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::Effective)]).await;
    let vente = b.vente_code().await;
    defaut_du_compte(&pool, b.produit, Some(vente)).await;

    let refus = |rep: &Value| -> (String, Value) {
        (
            rep["failed"][0]["errorCode"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            rep["failed"][0]["details"].clone(),
        )
    };
    // Non désigné.
    designer(&pool, b.cid(), None, Some(b.tva.prealable)).await;
    let t = b.vente().await;
    let c = b.candidat(t).await;
    assert_eq!(c["vat"]["status"], "vat_account_missing", "{c}");
    assert_eq!(c["vat"]["role"], "VatPayable");
    assert!(c["vat"].get("taxLine").is_none());
    let (_, rep) = b
        .accepter(vec![b.proposition(t, b.regle_vente, b.produit, None)])
        .await;
    assert_eq!(
        refus(&rep),
        (
            "CONFIGURATION_REQUIRED".into(),
            json!({ "role": "VatPayable", "reason": "not_configured" })
        )
    );
    // Mauvais rôle.
    designer(&pool, b.cid(), Some(b.tva.prealable), Some(b.tva.prealable)).await;
    let (_, rep) = b
        .accepter(vec![b.proposition(t, b.regle_vente, b.produit, None)])
        .await;
    assert_eq!(refus(&rep).1["reason"], "wrong_role");
    // Archivé.
    designer(&pool, b.cid(), Some(b.tva.due), Some(b.tva.prealable)).await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(b.tva.due)
        .execute(&pool)
        .await
        .unwrap();
    let (_, rep) = b
        .accepter(vec![b.proposition(t, b.regle_vente, b.produit, None)])
        .await;
    assert_eq!(refus(&rep).1["reason"], "account_unusable");
    // Ligne de réglages absente : refus, aucune ligne créée.
    sqlx::query("DELETE FROM company_invoice_settings WHERE company_id = ?")
        .bind(b.cid())
        .execute(&pool)
        .await
        .unwrap();
    let (_, rep) = b
        .accepter(vec![b.proposition(t, b.regle_vente, b.produit, None)])
        .await;
    assert_eq!(refus(&rep).1["reason"], "not_configured");
    let _ = b.candidats().await;
    let lignes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM company_invoice_settings WHERE company_id = ?")
            .bind(b.cid())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(lignes, 0, "aucune ligne de réglages créée");
}

// ============================================================
// Montage « PayPal » : le fichier fictif de 38-11a, 2020 (7,7 %)
// ============================================================

const FIXTURE: &[u8] =
    include_bytes!("../../kesh-import/tests/fixtures/paypal-balance-affecting-fictif.csv");
const PAYPAL: &str = "PayPal www";

struct Paypal {
    pool: MySqlPool,
    app: TestApp,
    jwt: String,
    seeded: SeededCompany,
    tva: ComptesTva,
    frais_chf: i64,
    frais_eur: i64,
    charge: i64,
    eur: i64,
    regle: i64,
}

async fn monter_paypal(pool: &MySqlPool) -> Paypal {
    monter_paypal_a(pool, VatMethod::Effective).await
}

/// [`monter_paypal`], l'année 2020 réglée à la méthode `methode` (Story 85-8a2).
async fn monter_paypal_a(pool: &MySqlPool, methode: VatMethod) -> Paypal {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    disable_rounding_to_5_centimes(pool, seeded.company_id)
        .await
        .expect("arrondi");
    let c = seeded.company_id;
    let tva = installer(pool, c).await;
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
        for (devise, valeur) in [("EUR", "0.95"), ("USD", "0.90")] {
            sqlx::query(
                "INSERT INTO exchange_rates (company_id, currency, kind, rate_date, rate, source) \
                 VALUES (?, ?, 'month', ?, ?, 'afc')",
            )
            .bind(c)
            .bind(devise)
            .bind(mois)
            .bind(valeur)
            .execute(pool)
            .await
            .unwrap();
        }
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
    let chf = compte(pool, c, "1030", "Asset", None).await;
    let eur = compte(pool, c, "1031", "Asset", Some("EUR")).await;
    let usd = compte(pool, c, "1032", "Asset", Some("USD")).await;
    let frais_chf = compte(pool, c, "6940", "Expense", None).await;
    let frais_eur = compte(pool, c, "6941", "Expense", Some("EUR")).await;
    let charge = compte(pool, c, "6500", "Expense", None).await;
    let regle = sqlx::query(
        "INSERT INTO reconciliation_rules (company_id, label, match_type, match_value, \
         counterparty_account_id) VALUES (?, 'Licence', 'counterparty_contains', \
         'Fournisseur Exemple', ?)",
    )
    .bind(c)
    .bind(charge)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let p = Paypal {
        pool: pool.clone(),
        app: spawn_app(pool.clone()).await,
        jwt: forge_jwt(seeded.admin_user_id, "Admin", c),
        seeded,
        tva,
        frais_chf,
        frais_eur,
        charge,
        eur,
        regle,
    };
    for (ledger, fee) in [(eur, Some(frais_eur)), (usd, None), (chf, Some(frais_chf))] {
        let (s, b) = p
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
    }
    let form = multipart::Form::new()
        .part(
            "file",
            multipart::Part::bytes(FIXTURE.to_vec())
                .file_name("Download.CSV")
                .mime_str("text/csv")
                .unwrap(),
        )
        .text("account", PAYPAL.to_string());
    let resp = p
        .app
        .client
        .post(format!("{}/api/v1/paypal-imports", p.app.base_url))
        .bearer_auth(&p.jwt)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 201, "import");
    assujettir(pool, c, 2020, &[(2020, methode)]).await;
    p
}

impl Paypal {
    fn cid(&self) -> i64 {
        self.seeded.company_id
    }

    async fn post(&self, chemin: &str, corps: Value) -> (u16, Value) {
        requete(
            &self.app,
            &self.jwt,
            reqwest::Method::POST,
            chemin,
            Some(corps),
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

    async fn revue(&self) -> Value {
        let (s, b) = requete(
            &self.app,
            &self.jwt,
            reqwest::Method::GET,
            &format!(
                "/api/v1/paypal/review?account=PayPal%20www&fiscalYearId={}",
                self.seeded.fiscal_year_id
            ),
            None,
        )
        .await;
        assert_eq!(s, 200, "revue : {b}");
        b
    }

    fn de_la_revue(revue: &Value, t: i64) -> Value {
        revue["proposals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["transaction"]["id"] == t)
            .cloned()
            .unwrap_or_else(|| panic!("aucune proposition pour {t} : {revue}"))
    }

    async fn accepter(&self, propositions: Vec<Value>) -> (u16, Value) {
        self.post(
            "/api/v1/paypal/accept",
            json!({ "account": PAYPAL, "proposals": propositions }),
        )
        .await
    }
}

/// Transaction en EUR, contrepartie en CHF (règle « Licence », 50.00 EUR au
/// cours 0.95 = 47.50 CHF) : la ligne de la charge, au CHF du cours mensuel,
/// est codée sur `vatCodeId` explicite (base 44.10 + impôt préalable 3.40 à
/// 7,7 %) ; la ligne du compte PayPal reste en devise. La revue montre le plan
/// au CHF du cours mensuel ; la trace `provider.proposal_accepted` porte `vat`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paypal_regle_en_devise_contrepartie_chf_codee(pool: MySqlPool) {
    let p = monter_paypal(&pool).await;
    let achat = code_du_jeu(&pool, p.cid(), "purchase", Some("normal"), true, false).await;
    defaut_du_compte(&pool, p.charge, Some(achat)).await;
    let t = p.tx("0TEST00000000003C").await;
    let revue = p.revue().await;
    let prop = Paypal::de_la_revue(&revue, t);
    assert_eq!(prop["type"], "rule");
    assert!(prop.get("vatCodeId").is_none(), "{prop}");
    assert_eq!(prop["vat"]["status"], "coded", "{prop}");
    assert_eq!(prop["vat"]["baseAmount"], "44.10");
    assert_eq!(prop["vat"]["taxLine"]["amount"], "3.40");
    assert_eq!(prop["vat"]["explicitChoiceRequired"], true);

    let (s, b) = p
        .accepter(vec![json!({
            "type": "rule", "bankTransactionId": t, "ruleId": p.regle,
            "counterpartyAccountId": p.charge, "vatCodeId": achat,
        })])
        .await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let e = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let lignes = lignes_codees(&pool, e).await;
    assert_eq!(lignes.len(), 3, "{lignes:?}");
    assert_eq!(lignes[0].0, p.eur);
    assert_eq!(
        (lignes[0].1, lignes[0].2),
        (dec!(0), dec!(47.50)),
        "la ligne du compte PayPal"
    );
    assert_eq!(
        &lignes[1..],
        &[
            (
                p.charge,
                dec!(44.10),
                dec!(0),
                Some(achat),
                Some("base".into()),
                Some(1)
            ),
            (
                p.tva.prealable,
                dec!(3.40),
                dec!(0),
                Some(achat),
                Some("tax".into()),
                Some(1)
            ),
        ]
    );
    let devise: Option<Decimal> = sqlx::query_scalar(
        "SELECT amount_currency FROM journal_entry_lines WHERE entry_id = ? AND account_id = ?",
    )
    .bind(e)
    .bind(p.eur)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(devise, Some(dec!(50)), "en devise");
    let trace = derniere_trace(&pool, "provider.proposal_accepted").await;
    assert_eq!(
        trace["vat"],
        json!({ "vat_code_id": achat, "source": "override", "tax_line": true, "tax_line_computed": true })
    );
    let regle = derniere_trace(&pool, "reconciliation_rule.applied").await;
    assert_eq!(regle["vat"], trace["vat"]);
}

/// Frais en CHF : codé sur le défaut hors champ (base seule) ; frais en EUR au
/// compte de frais en EUR (contrepartie en devise) : jamais codé, la revue le
/// dit `foreign_counterparty`, un code choisi est refusé
/// `vat_code_on_foreign_counterparty`, `null` passe sans code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paypal_frais_chf_et_frais_en_devise(pool: MySqlPool) {
    let p = monter_paypal(&pool).await;
    let hors = code_du_jeu(&pool, p.cid(), "outside", None, true, true).await;
    defaut_du_compte(&pool, p.frais_chf, Some(hors)).await;
    defaut_du_compte(&pool, p.frais_eur, Some(hors)).await;
    let f_chf = p.tx("0TEST00000000006F:FEE").await;
    let f_eur = p.tx("0TEST00000000001A:FEE").await;
    let revue = p.revue().await;
    assert_eq!(Paypal::de_la_revue(&revue, f_chf)["vat"]["status"], "coded");
    assert_eq!(
        Paypal::de_la_revue(&revue, f_eur)["vat"]["status"],
        "foreign_counterparty",
        "{revue}"
    );

    let (s, b) = p
        .accepter(vec![
            json!({ "type": "fee", "bankTransactionId": f_chf, "feeAccountId": p.frais_chf }),
            json!({ "type": "fee", "bankTransactionId": f_eur, "feeAccountId": p.frais_eur, "vatCodeId": hors }),
        ])
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"][0]["bankTransactionId"], f_eur, "{b}");
    assert_eq!(b["failed"][0]["errorCode"], "VALIDATION_ERROR");
    assert_eq!(
        b["failed"][0]["details"],
        json!({ "reason": "vat_code_on_foreign_counterparty", "vatCodeId": hors })
    );
    let e = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    let lignes = lignes_codees(&pool, e).await;
    assert_eq!(
        lignes[1],
        (
            p.frais_chf,
            dec!(40.00),
            dec!(0),
            Some(hors),
            Some("base".into()),
            Some(1)
        ),
        "{lignes:?}"
    );

    let (s, b) = p
        .accepter(vec![json!({
            "type": "fee", "bankTransactionId": f_eur, "feeAccountId": p.frais_eur, "vatCodeId": null,
        })])
        .await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let e = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    assert!(lignes_codees(&pool, e).await.iter().all(|l| l.3.is_none()));
    let trace = derniere_trace(&pool, "provider.proposal_accepted").await;
    assert!(
        trace.get("vat").is_none(),
        "devise : aucun override_none — {trace}"
    );
}

/// Défaut posé, corps sans `vatCodeId` (client d'API d'avant) : la vente — ici
/// un frais hors champ en base seule, plan sans ligne d'impôt préalable — est
/// codée selon la proposition. **C'est le changement de contrat** de l'AC-9
/// (C-82-5-10, Q-82-5-21).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paypal_changement_de_contrat_client_d_api_d_avant(pool: MySqlPool) {
    let p = monter_paypal(&pool).await;
    let hors = code_du_jeu(&pool, p.cid(), "outside", None, true, true).await;
    defaut_du_compte(&pool, p.frais_chf, Some(hors)).await;
    let f = p.tx("0TEST00000000006F:FEE").await;
    let (s, b) = p
        .accepter(vec![
            json!({ "type": "fee", "bankTransactionId": f, "feeAccountId": p.frais_chf }),
        ])
        .await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let e = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    assert_eq!(lignes_codees(&pool, e).await[1].3, Some(hors));
    let trace = derniere_trace(&pool, "provider.proposal_accepted").await;
    assert_eq!(
        trace["vat"],
        json!({ "vat_code_id": hors, "source": "account", "tax_line": false })
    );
}

// ------------------------------------------------------------
// Story 85-8a2 (AC-6, AC-7 (d), (d′), (e), AC-12) — le code d'achat « sans impôt
// préalable » n'est proposé par aucun chemin hors méthode effective
// ------------------------------------------------------------

/// TDFN, défaut « sans impôt préalable » (retrouvé par ses attributs) sur le compte de
/// charge : le candidat de règle des propositions de rapprochement
/// (`GET /reconciliation/proposals`) n'affiche plus ce code (`vat` omis) ; l'acceptation
/// sans `vatCodeId` écrit une ligne de contrepartie sans code ; avec `null`, la trace ne
/// porte plus de proposition écartée (`override_none`) — AC-12.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_tdfn_sans_impot_prealable_non_propose(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::NetTaxRate)]).await;
    let sansip = code_sans_impot_prealable(&pool, b.cid()).await;
    defaut_du_compte(&pool, b.charge, Some(sansip)).await;
    let t = b.achat().await;
    let c = b.candidat(t).await;
    assert!(c.get("vat").is_none(), "aucun code proposé en TDFN : {c}");
    let (e, _) = b
        .accepter_un(b.proposition(t, b.regle_achat, b.charge, None))
        .await;
    assert!(
        lignes_codees(&pool, e).await.iter().all(|l| l.3.is_none()),
        "ligne de contrepartie sans code"
    );
    let t = b.achat().await;
    b.accepter_un(b.proposition(t, b.regle_achat, b.charge, Some(Value::Null)))
        .await;
    let trace = derniere_trace(&pool, "reconciliation_rule.applied").await;
    assert!(
        trace.get("vat").is_none(),
        "aucune proposition écartée : {trace}"
    );
}

/// L'exception (85-7a, C-0-17 ; C-8a2-3) : société **non inscrite** à la date, même
/// défaut — le code reste proposé (il n'exige pas l'assujettissement) et la ligne de
/// contrepartie s'écrit en base seule, comme avant la story.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_non_inscrite_sans_impot_prealable_propose(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    let sansip = code_sans_impot_prealable(&pool, b.cid()).await;
    defaut_du_compte(&pool, b.charge, Some(sansip)).await;
    let t = b.achat().await;
    let c = b.candidat(t).await;
    assert_eq!(c["vat"]["vatCodeId"], sansip, "{c}");
    assert_eq!(c["vat"]["source"], "account", "{c}");
    let (e, _) = b
        .accepter_un(b.proposition(t, b.regle_achat, b.charge, None))
        .await;
    assert_eq!(
        lignes_codees(&pool, e).await,
        vec![
            (b.banque, dec!(0), dec!(54.05), None, None, None),
            (
                b.charge,
                dec!(54.05),
                dec!(0),
                Some(sansip),
                Some("base".into()),
                Some(1)
            ),
        ]
    );
}

/// Frais de prestataire en CHF, année en TDFN, défaut « sans impôt préalable » : la revue
/// PayPal (`GET /paypal/review`, `remplir_vat_revue`, la même fonction pour Stripe et Wise)
/// n'affiche plus ce code (`vat` omis), et l'acceptation des frais écrit une ligne sans
/// code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paypal_frais_tdfn_sans_impot_prealable_non_propose(pool: MySqlPool) {
    let p = monter_paypal_a(&pool, VatMethod::NetTaxRate).await;
    let sansip = code_sans_impot_prealable(&pool, p.cid()).await;
    defaut_du_compte(&pool, p.frais_chf, Some(sansip)).await;
    let f = p.tx("0TEST00000000006F:FEE").await;
    let revue = p.revue().await;
    let prop = Paypal::de_la_revue(&revue, f);
    assert!(
        prop.get("vat").is_none(),
        "aucun code proposé en TDFN : {prop}"
    );
    let (s, b) = p
        .accepter(vec![json!({
            "type": "fee", "bankTransactionId": f, "feeAccountId": p.frais_chf,
        })])
        .await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    let e = b["accepted"][0]["journalEntryIds"][0].as_i64().unwrap();
    assert!(
        lignes_codees(&pool, e).await.iter().all(|l| l.3.is_none()),
        "frais sans code"
    );
}

/// Une vente au chiffre fixe 235, valide en TDFN, sans activité (Story 86-9,
/// R-10) : le formulaire de la période ne la compte pas.
async fn code_au_235_sans_activite(pool: &MySqlPool, company_id: i64) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, 'DIMX', 'Libellé', 'sale', 235, 'normal', TRUE, TRUE, FALSE) RETURNING id",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Story 86-9 (R-10, revue P1 M1) — rapprochement bancaire, année en TDFN : un
/// code au 235 sans activité choisi à l'acceptation passe, et la réponse porte
/// `VAT_LINE_NOT_SERVED_BY_METHOD` sur la ligne de contrepartie.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn banque_tdfn_code_au_235_sans_activite_averti(pool: MySqlPool) {
    let b = monter_banque(&pool).await;
    assujettir(&pool, b.cid(), 2021, &[(2024, VatMethod::NetTaxRate)]).await;
    let dim = code_au_235_sans_activite(&pool, b.cid()).await;
    let t = b.vente().await;
    let (_, r) = b
        .accepter_un(b.proposition(t, b.regle_vente, b.produit, Some(json!(dim))))
        .await;
    assert_eq!(
        r["accepted"][0]["warnings"],
        json!([{ "code": "VAT_LINE_NOT_SERVED_BY_METHOD", "line": 2, "group": 1, "year": 2024,
                 "method": "net_tax_rate", "reason": "sale_without_activity",
                 "variant": "reduction" }]),
        "{r}"
    );
}

/// Story 86-9 (R-10, revue P1 M1) — acceptation d'un prestataire (PayPal ;
/// Stripe passe par la même fonction), année en TDFN : le même avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paypal_tdfn_code_au_235_sans_activite_averti(pool: MySqlPool) {
    let p = monter_paypal_a(&pool, VatMethod::NetTaxRate).await;
    let dim = code_au_235_sans_activite(&pool, p.cid()).await;
    // Par la règle, non par les frais : un frais exige une charge, où un code de
    // vente au débit est refusé (rang 8). La contrepartie de la règle est ici un
    // compte de produit.
    sqlx::query("UPDATE accounts SET account_type = 'Revenue' WHERE id = ?")
        .bind(p.charge)
        .execute(&pool)
        .await
        .unwrap();
    let t = p.tx("0TEST00000000003C").await;
    let (s, b) = p
        .accepter(vec![json!({
            "type": "rule", "bankTransactionId": t, "ruleId": p.regle,
            "counterpartyAccountId": p.charge, "vatCodeId": dim,
        })])
        .await;
    assert_eq!((s, b["failed"].clone()), (200, json!([])), "{b}");
    assert_eq!(
        b["accepted"][0]["warnings"],
        json!([{ "code": "VAT_LINE_NOT_SERVED_BY_METHOD", "line": 2, "group": 1, "year": 2020,
                 "method": "net_tax_rate", "reason": "sale_without_activity",
                 "variant": "reduction" }]),
        "{b}"
    );
}
