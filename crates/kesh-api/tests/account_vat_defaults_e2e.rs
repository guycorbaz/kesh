//! Story 82-3a — les codes TVA par défaut proposés pour les comptes, à travers
//! la frontière HTTP :
//!
//! - `GET /api/v1/accounts/vat-defaults/proposals` (AC-3) : la règle par type,
//!   l'indication du plan livré reconnue sur un compte intact, le code retrouvé
//!   par ses attributs (jamais par son nom), les comptes exclus et comptés, les
//!   rôles, les clés d'API, l'isolation entre sociétés ;
//! - `POST /api/v1/accounts/vat-defaults` (AC-4) : le lot `{ accepted, failed }`,
//!   un refus par élément sans annuler les autres, l'audit, la fermeture aux
//!   clés, les refus de forme, le rejeu sur interblocage, et aucune ligne
//!   d'écriture touchée.
//!
//! Les codes attendus se retrouvent par `DefautPropose::criteres()` dans la
//! liste des codes de la société : **aucun nom de code n'est écrit ici**.
//! Harnais repris de `account_groups_e2e.rs`. Fixtures fictives.

mod common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{Datelike, NaiveDate, TimeDelta, Utc};
use common::capture_rejeu::CaptureRejeu;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_defaults::DefautPropose;
use kesh_core::accounting::vat_settings::{ReglageAnnee, VatConsideration, VatPeriodicity};
use kesh_core::chart_of_accounts::load_chart;
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    AccountType, Language, NewAccount, NewCompany, NewFiscalYear, NewJournalEntry,
    NewJournalEntryLine, NewUser, OrgType, Role, VatRegistrationFields,
};
use kesh_db::repositories::{
    accounts, companies, fiscal_years, journal_entries, users, vat_codes, vat_settings,
};
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::{MySql, MySqlPool, Transaction};

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const PROPOSALS: &str = "/api/v1/accounts/vat-defaults/proposals";
const APPLY: &str = "/api/v1/accounts/vat-defaults";

#[derive(Clone)]
struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test".into(),
        "admin".into(),
        "e2e-test-password".into(),
        std::str::from_utf8(TEST_JWT_SECRET).unwrap().to_string(),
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
        &EncodingKey::from_secret(TEST_JWT_SECRET),
    )
    .unwrap()
}

/// Une société créée depuis le plan livré de `org` (comptes aux noms français),
/// avec ou sans le jeu suisse.
struct Societe {
    id: i64,
    admin_id: i64,
    jwt: String,
    comptes: HashMap<String, i64>,
}

impl Societe {
    fn compte(&self, numero: &str) -> i64 {
        self.comptes[numero]
    }
}

async fn societe(pool: &MySqlPool, nom: &str, org: OrgType, jeu: bool) -> Societe {
    let id = companies::create(
        pool,
        NewCompany {
            name: nom.into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: org,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap()
    .id;
    let plan = load_chart(org.as_str()).unwrap();
    let comptes = accounts::bulk_create_from_chart(pool, id, &plan, "fr")
        .await
        .unwrap()
        .into_iter()
        .map(|a| (a.number, a.id))
        .collect();
    if jeu {
        installer_le_jeu(pool, id).await;
    }
    let admin_id = users::create(
        pool,
        NewUser {
            username: format!("admin-{id}"),
            password_hash: hash_password("password123").unwrap(),
            role: Role::Admin,
            active: true,
            company_id: id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    Societe {
        id,
        admin_id,
        jwt: forge_jwt(admin_id, "Admin", id),
        comptes,
    }
}

async fn installer_le_jeu(pool: &MySqlPool, company_id: i64) {
    let mut tx = pool.begin().await.unwrap();
    vat_codes::install_swiss_set_in_tx(&mut tx, company_id)
        .await
        .expect("jeu suisse");
    tx.commit().await.unwrap();
}

/// Le code de la société qui réalise `regle` : retrouvé par ses attributs
/// (`DefautPropose::criteres`), actif, plus petit `id` — jamais par son nom.
async fn code_de(pool: &MySqlPool, company_id: i64, regle: DefautPropose) -> i64 {
    let cr = regle.criteres().expect("une règle qui a un code");
    vat_codes::list_by_company(pool, company_id, false)
        .await
        .unwrap()
        .into_iter()
        .filter(|c| {
            cr.satisfait_par(
                c.kind().unwrap(),
                c.form_box_u16(),
                c.rate_category.as_deref(),
            ) && c.jurisdiction == "CH"
                && c.valid_effective
        })
        .map(|c| c.id)
        .min()
        .unwrap_or_else(|| panic!("aucun code pour {regle:?}"))
}

/// Un code créé par SQL, aux attributs de la vente au taux normal.
async fn code_de_vente_propre(
    pool: &MySqlPool,
    company_id: i64,
    code: &str,
    effective: bool,
    tdfn: bool,
    jurisdiction: &str,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate, deductible_pct, active, jurisdiction) \
         VALUES (?, ?, 'Libellé', 'sale', NULL, 'normal', ?, ?, FALSE, 100, TRUE, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(code)
    .bind(effective)
    .bind(tdfn)
    .bind(jurisdiction)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn get(app: &TestApp, auth: &str) -> (u16, Value) {
    let resp = app
        .client
        .get(format!("{}{PROPOSALS}", app.base_url))
        .bearer_auth(auth)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

async fn post(app: &TestApp, auth: &str, body: &Value) -> (u16, Value) {
    let resp = app
        .client
        .post(format!("{}{APPLY}", app.base_url))
        .bearer_auth(auth)
        .json(body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

async fn post_brut(app: &TestApp, auth: &str, body: &str) -> (u16, Value) {
    let resp = app
        .client
        .post(format!("{}{APPLY}", app.base_url))
        .bearer_auth(auth)
        .header("content-type", "application/json")
        .body(body.to_string())
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

/// La proposition d'un compte par son identifiant (`None` s'il n'est pas listé).
fn proposition(corps: &Value, account_id: i64) -> Option<&Value> {
    corps["accounts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["accountId"] == account_id)
        .map(|a| &a["proposal"])
}

async fn version(pool: &MySqlPool, id: i64) -> i32 {
    accounts::find_by_id(pool, id)
        .await
        .unwrap()
        .unwrap()
        .version
}

async fn defaut(pool: &MySqlPool, id: i64) -> Option<i64> {
    accounts::find_by_id(pool, id)
        .await
        .unwrap()
        .unwrap()
        .default_vat_code_id
}

async fn traces(pool: &MySqlPool, id: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'account.updated' AND entity_id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn cle(app: &TestApp, jwt: &str, scope: &str) -> String {
    let resp = app
        .client
        .post(format!("{}/api/v1/settings/api-keys", app.base_url))
        .bearer_auth(jwt)
        .json(&json!({ "name": format!("cle-{scope}"), "scope": scope }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "montage : clé {scope}");
    resp.json::<Value>().await.unwrap()["key"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn assujettir(pool: &MySqlPool, company_id: i64, method: VatMethod) {
    let mut tx = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut tx,
        company_id,
        &VatRegistrationFields {
            registered_from: NaiveDate::from_ymd_opt(2021, 1, 1).unwrap(),
            registered_to: None,
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    let year = common::jour::aujourd_hui_test().year();
    vat_settings::create_year_in_tx(
        &mut tx,
        company_id,
        &ReglageAnnee {
            year,
            method,
            periodicity: VatPeriodicity::HalfYearly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

// ============================================================
// AC-3 — la proposition
// ============================================================

/// Association neuve, jeu installé : les cotisations en prestations exclues,
/// les dons et les subventions hors champ, d'après le plan ; un actif indiqué
/// en investissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn association_neuve_les_indications_du_plan(pool: MySqlPool) {
    let s = societe(&pool, "Association test", OrgType::Association, true).await;
    let app = spawn_app(pool.clone()).await;
    let (status, corps) = get(&app, &s.jwt).await;
    assert_eq!(status, 200, "{corps}");
    for (numero, regle, rule) in [
        ("3000", DefautPropose::Exclue, "excluded"),
        ("3100", DefautPropose::HorsChampDon, "outsideDonation"),
        ("3200", DefautPropose::HorsChampSubvention, "outsideSubsidy"),
        ("1500", DefautPropose::Investissement, "investment"),
    ] {
        let p = proposition(&corps, s.compte(numero)).expect(numero);
        assert_eq!(
            p,
            &json!({ "rule": rule, "source": "plan",
                     "vatCodeId": code_de(&pool, s.id, regle).await }),
            "{numero}"
        );
    }
}

/// PME neuve, jeu installé : chaque compte indiqué du plan, un produit et une
/// charge sans indication, un compte de bilan ; les comptes exclus comptés,
/// une catégorie par compte, et la somme juste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn pme_neuve_propositions_et_exclus(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let (status, corps) = get(&app, &s.jwt).await;
    assert_eq!(status, 200, "{corps}");

    let investissement = code_de(&pool, s.id, DefautPropose::Investissement).await;
    for n in ["1500", "1510", "1520"] {
        assert_eq!(
            proposition(&corps, s.compte(n)).unwrap(),
            &json!({ "rule": "investment", "source": "plan", "vatCodeId": investissement }),
            "{n}"
        );
    }
    for n in [
        "3900", "5000", "5700", "5800", "6000", "6300", "6800", "6900", "6940", "6950", "8000",
        "8010", "8900",
    ] {
        assert_eq!(
            proposition(&corps, s.compte(n)).unwrap(),
            &json!({ "rule": "none", "source": "plan", "vatCodeId": null, "reason": "PLAN" }),
            "{n}"
        );
    }
    assert_eq!(
        proposition(&corps, s.compte("3200")).unwrap(),
        &json!({ "rule": "sale", "source": "type",
                 "vatCodeId": code_de(&pool, s.id, DefautPropose::Vente).await })
    );
    assert_eq!(
        proposition(&corps, s.compte("4000")).unwrap(),
        &json!({ "rule": "material", "source": "type",
                 "vatCodeId": code_de(&pool, s.id, DefautPropose::Materiel).await })
    );
    assert_eq!(
        proposition(&corps, s.compte("1000")).unwrap(),
        &json!({ "rule": "none", "source": "type", "vatCodeId": null, "reason": "BALANCE_SHEET" })
    );

    // Triés par numéro.
    let numeros: Vec<&str> = corps["accounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["number"].as_str().unwrap())
        .collect();
    let mut tries = numeros.clone();
    tries.sort();
    assert_eq!(numeros, tries);

    // Exclus : une catégorie par compte, la somme juste.
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM accounts WHERE company_id = ?")
        .bind(s.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let e = &corps["excluded"];
    let exclus: i64 = ["withDefault", "vatAccounts", "notPostable", "archived"]
        .iter()
        .map(|k| e[k].as_i64().unwrap())
        .sum();
    assert_eq!(exclus + numeros.len() as i64, total, "{e}");
    assert!(e["vatAccounts"].as_i64().unwrap() >= 2, "{e}");
    assert!(e["notPostable"].as_i64().unwrap() > 0, "{e}");
    assert_eq!(e["archived"], 0);
    assert_eq!(e["withDefault"], 0);
}

/// Un compte renommé perd l'indication du plan et reçoit la règle du type ; un
/// compte qui porte un défaut est compté, non listé ; un compte archivé de même.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn renomme_avec_defaut_et_archive(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    sqlx::query("UPDATE accounts SET name = 'Salaires du personnel' WHERE id = ?")
        .bind(s.compte("5000"))
        .execute(&pool)
        .await
        .unwrap();
    let vente = code_de(&pool, s.id, DefautPropose::Vente).await;
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(vente)
        .bind(s.compte("3000"))
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(s.compte("3200"))
        .execute(&pool)
        .await
        .unwrap();
    let (_, corps) = get(&app, &s.jwt).await;
    assert_eq!(
        proposition(&corps, s.compte("5000")).unwrap(),
        &json!({ "rule": "material", "source": "type",
                 "vatCodeId": code_de(&pool, s.id, DefautPropose::Materiel).await })
    );
    assert!(proposition(&corps, s.compte("3000")).is_none());
    assert!(proposition(&corps, s.compte("3200")).is_none());
    assert_eq!(corps["excluded"]["withDefault"], 1);
    assert_eq!(corps["excluded"]["archived"], 1);
}

/// Jeu non installé : `NO_MATCHING_CODE` là où la règle voudrait un code ;
/// `PLAN` et `BALANCE_SHEET` restent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn jeu_non_installe(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, false).await;
    let app = spawn_app(pool.clone()).await;
    let (status, corps) = get(&app, &s.jwt).await;
    assert_eq!(status, 200, "{corps}");
    assert_eq!(
        proposition(&corps, s.compte("3200")).unwrap(),
        &json!({ "rule": "sale", "source": "type", "vatCodeId": null, "reason": "NO_MATCHING_CODE" })
    );
    assert_eq!(
        proposition(&corps, s.compte("1500")).unwrap()["reason"],
        "NO_MATCHING_CODE"
    );
    assert_eq!(
        proposition(&corps, s.compte("5000")).unwrap()["reason"],
        "PLAN"
    );
}

/// Le code de vente du jeu désactivé et un second code de mêmes attributs
/// créé : celui-ci est proposé. Un code de mêmes attributs valide en TDFN seule
/// et un code d'une autre juridiction, créés **avant** le jeu (plus petits
/// `id`), sont écartés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_code_se_choisit_par_ses_attributs(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, false).await;
    let app = spawn_app(pool.clone()).await;
    let tdfn = code_de_vente_propre(&pool, s.id, "VTDFN", false, true, "CH").await;
    let etranger = code_de_vente_propre(&pool, s.id, "VDE", true, false, "DE").await;
    installer_le_jeu(&pool, s.id).await;
    let du_jeu = code_de(&pool, s.id, DefautPropose::Vente).await;
    assert!(tdfn < du_jeu && etranger < du_jeu);
    let (_, corps) = get(&app, &s.jwt).await;
    assert_eq!(
        proposition(&corps, s.compte("3200")).unwrap()["vatCodeId"],
        du_jeu
    );

    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(du_jeu)
        .execute(&pool)
        .await
        .unwrap();
    let second = code_de_vente_propre(&pool, s.id, "VENTE2", true, false, "CH").await;
    let (_, corps) = get(&app, &s.jwt).await;
    assert_eq!(
        proposition(&corps, s.compte("3200")).unwrap()["vatCodeId"],
        second
    );
}

/// Ni l'inscription ni la méthode ne changent les propositions : société non
/// inscrite, puis inscrite et réglée en TDFN, mêmes réponses.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ni_l_inscription_ni_la_methode(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let (_, non_inscrite) = get(&app, &s.jwt).await;
    assujettir(&pool, s.id, VatMethod::NetTaxRate).await;
    let (status, tdfn) = get(&app, &s.jwt).await;
    assert_eq!(status, 200);
    assert_eq!(non_inscrite, tdfn);
}

/// Rôles et clés : clé `read` → `200` (la lecture est ouverte aux clés) ;
/// Consultation → `403` ; Comptable → `200`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn roles_et_cles_de_lecture(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let key = cle(&app, &s.jwt, "read").await;
    let (status, corps) = get(&app, &key).await;
    assert_eq!(status, 200, "{corps}");
    let lecteur = users::create(
        &pool,
        NewUser {
            username: "lecteur".into(),
            password_hash: hash_password("password123").unwrap(),
            role: Role::Consultation,
            active: true,
            company_id: s.id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let (status, _) = get(&app, &forge_jwt(lecteur, "Consultation", s.id)).await;
    assert_eq!(status, 403);
    let comptable = users::create(
        &pool,
        NewUser {
            username: "compta".into(),
            password_hash: hash_password("password123").unwrap(),
            role: Role::Comptable,
            active: true,
            company_id: s.id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let (status, _) = get(&app, &forge_jwt(comptable, "Comptable", s.id)).await;
    assert_eq!(status, 200);
}

/// Isolation : les comptes et les codes d'une autre société n'apparaissent
/// jamais.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn isolation_entre_societes(pool: MySqlPool) {
    let a = societe(&pool, "A SA", OrgType::Pme, false).await;
    let b = societe(&pool, "B SA", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let (_, corps) = get(&app, &a.jwt).await;
    let ids_b: Vec<i64> = b.comptes.values().copied().collect();
    for p in corps["accounts"].as_array().unwrap() {
        assert!(!ids_b.contains(&p["accountId"].as_i64().unwrap()));
        assert_eq!(
            p["proposal"]["vatCodeId"],
            Value::Null,
            "A n'a aucun code : {p}"
        );
    }
}

// ============================================================
// AC-4 — le lot
// ============================================================

fn element(account_id: i64, version: i32, code: i64) -> Value {
    json!({ "accountId": account_id, "version": version, "vatCodeId": code })
}

/// Lot de trois dont un refusé par version : deux acceptés, `version` + 1,
/// audit pour eux seuls ; le refusé n'est pas touché.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_de_trois_un_refuse_par_version(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let vente = code_de(&pool, s.id, DefautPropose::Vente).await;
    let materiel = code_de(&pool, s.id, DefautPropose::Materiel).await;
    let (c1, c2, c3) = (s.compte("3000"), s.compte("3200"), s.compte("4000"));
    let (v1, v2, v3) = (
        version(&pool, c1).await,
        version(&pool, c2).await,
        version(&pool, c3).await,
    );
    let (t1, t2, t3) = (
        traces(&pool, c1).await,
        traces(&pool, c2).await,
        traces(&pool, c3).await,
    );
    let (status, corps) = post(
        &app,
        &s.jwt,
        &json!({ "accounts": [
            element(c3, v3, materiel), element(c1, v1, vente), element(c2, v2 + 7, vente)
        ]}),
    )
    .await;
    assert_eq!(status, 200, "{corps}");
    let mut accepted = vec![
        json!({ "accountId": c1, "version": v1 + 1, "defaultVatCodeId": vente }),
        json!({ "accountId": c3, "version": v3 + 1, "defaultVatCodeId": materiel }),
    ];
    accepted.sort_by_key(|a| a["accountId"].as_i64());
    assert_eq!(corps["accepted"], json!(accepted));
    assert_eq!(
        corps["failed"],
        json!([{ "accountId": c2, "errorCode": "OPTIMISTIC_LOCK_CONFLICT", "details": null }])
    );
    assert_eq!(defaut(&pool, c1).await, Some(vente));
    assert_eq!(defaut(&pool, c3).await, Some(materiel));
    assert_eq!(defaut(&pool, c2).await, None);
    assert_eq!(traces(&pool, c1).await, t1 + 1);
    assert_eq!(traces(&pool, c3).await, t3 + 1);
    assert_eq!(traces(&pool, c2).await, t2, "un refus n'écrit rien");
    let details: Value = serde_json::from_str(
        &sqlx::query_scalar::<_, String>(
            "SELECT CAST(details_json AS CHAR) FROM audit_log WHERE action = 'account.updated' \
             AND entity_id = ? ORDER BY id DESC LIMIT 1",
        )
        .bind(c1)
        .fetch_one(&pool)
        .await
        .unwrap(),
    )
    .unwrap();
    assert!(
        details.to_string().contains("defaultVatCodeId"),
        "instantané avec le défaut : {details}"
    );
}

/// Les refus par élément : défaut déjà posé, code inactif, code d'une autre
/// société, compte de TVA, compte d'une autre société — chacun dans `failed[]`,
/// sans annuler l'élément accepté du même lot.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_par_element(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let autre = societe(&pool, "Autre SA", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let vente = code_de(&pool, s.id, DefautPropose::Vente).await;
    let materiel = code_de(&pool, s.id, DefautPropose::Materiel).await;
    let code_autre = code_de(&pool, autre.id, DefautPropose::Vente).await;
    let inactif = code_de(&pool, s.id, DefautPropose::Investissement).await;
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(inactif)
        .execute(&pool)
        .await
        .unwrap();
    let deja = s.compte("3000");
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(vente)
        .bind(deja)
        .execute(&pool)
        .await
        .unwrap();
    let compte_tva: i64 =
        sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND role = 'VatPayable'")
            .bind(s.id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let etranger = autre.compte("3200");
    let ok = s.compte("4000");
    let (a, b, c) = (s.compte("1500"), s.compte("1510"), s.compte("3200"));

    let mut corps_lot = vec![
        element(deja, version(&pool, deja).await, materiel),
        element(a, version(&pool, a).await, inactif),
        element(b, version(&pool, b).await, code_autre),
        element(compte_tva, version(&pool, compte_tva).await, vente),
        element(etranger, version(&pool, etranger).await, vente),
        element(ok, version(&pool, ok).await, materiel),
        element(c, version(&pool, c).await, 999_999_999),
    ];
    corps_lot.reverse();
    let (status, corps) = post(&app, &s.jwt, &json!({ "accounts": corps_lot })).await;
    assert_eq!(status, 200, "{corps}");
    assert_eq!(
        corps["accepted"],
        json!([{ "accountId": ok, "version": version(&pool, ok).await, "defaultVatCodeId": materiel }])
    );
    let failed: HashMap<i64, Value> = corps["failed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["accountId"].as_i64().unwrap(), f.clone()))
        .collect();
    let attendu = |id: i64, code: &str, details: Value| json!({ "accountId": id, "errorCode": code, "details": details });
    assert_eq!(
        failed[&deja],
        attendu(
            deja,
            "VAT_DEFAULT_ALREADY_SET",
            json!({ "defaultVatCodeId": vente })
        )
    );
    assert_eq!(
        failed[&a],
        attendu(a, "VALIDATION_ERROR", json!({ "reason": "inactive" }))
    );
    assert_eq!(
        failed[&b],
        attendu(b, "VALIDATION_ERROR", json!({ "reason": "unknown" }))
    );
    assert_eq!(
        failed[&c],
        attendu(c, "VALIDATION_ERROR", json!({ "reason": "unknown" }))
    );
    assert_eq!(
        failed[&compte_tva],
        attendu(
            compte_tva,
            "VAT_DEFAULT_ON_VAT_ACCOUNT",
            json!({ "accountId": compte_tva })
        )
    );
    assert_eq!(
        failed[&etranger],
        attendu(etranger, "NOT_FOUND", Value::Null),
        "aucune fuite"
    );
    assert_eq!(failed.len(), 6);
    assert_eq!(defaut(&pool, deja).await, Some(vente), "inchangé");
    assert_eq!(defaut(&pool, etranger).await, None);
    // L'ordre de `failed[]` suit l'ordre des verrous (accountId croissant).
    let ordre: Vec<i64> = corps["failed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["accountId"].as_i64().unwrap())
        .collect();
    let mut trie = ordre.clone();
    trie.sort();
    assert_eq!(ordre, trie);
}

/// Refus de forme par la session : vide, 501 éléments, doublon, `accountId`
/// nul ou négatif → `400` (revue de code P1, M-1 : un `accountId` négatif
/// faisait échouer tout le lot en `500` sur le nom de son point de
/// sauvegarde) ; champ absent ou chaîne au lieu d'un entier →
/// `400 VALIDATION_ERROR` (jamais `422`). Rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_de_forme(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let vente = code_de(&pool, s.id, DefautPropose::Vente).await;
    let c = s.compte("3200");
    let v = version(&pool, c).await;
    let trop: Vec<Value> = (0..501).map(|i| element(c + i, v, vente)).collect();
    for corps in [
        json!({ "accounts": [] }),
        json!({ "accounts": trop }),
        json!({ "accounts": [element(c, v, vente), element(c, v, vente)] }),
        json!({ "accounts": [element(-1, v, vente), element(c, v, vente)] }),
        json!({ "accounts": [element(0, v, vente)] }),
        json!({ "accounts": [{ "accountId": c, "version": v }] }),
        json!({ "accounts": [{ "accountId": c, "version": v, "vatCodeId": "7" }] }),
        json!({}),
    ] {
        let (status, reponse) = post(&app, &s.jwt, &corps).await;
        assert_eq!(status, 400, "{corps} → {reponse}");
        assert_eq!(reponse["error"]["code"], "VALIDATION_ERROR", "{reponse}");
    }
    let (status, reponse) = post_brut(&app, &s.jwt, "{ pas du json").await;
    assert_eq!(
        (status, &reponse["error"]["code"]),
        (400, &json!("VALIDATION_ERROR"))
    );
    assert_eq!(defaut(&pool, c).await, None);
    assert_eq!(version(&pool, c).await, v);
}

/// Fermée à toute clé d'API : `read-write` → `403 API_KEY_OPERATION_FORBIDDEN`,
/// **avant** les refus de forme du handler (lot vide, 501, doublon,
/// `accountId` négatif) ; un JSON
/// illisible rend `400` (l'extracteur passe avant le handler) ; `read` →
/// `403 API_KEY_READ_ONLY`. Consultation → `403`. Rien n'est posé ni tracé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cles_et_roles(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let vente = code_de(&pool, s.id, DefautPropose::Vente).await;
    let c = s.compte("3200");
    let v = version(&pool, c).await;
    let t = traces(&pool, c).await;
    let valide = json!({ "accounts": [element(c, v, vente)] });
    let trop: Vec<Value> = (0..501).map(|i| element(c + i, v, vente)).collect();

    let rw = cle(&app, &s.jwt, "read-write").await;
    for corps in [
        valide.clone(),
        json!({ "accounts": [] }),
        json!({ "accounts": trop }),
        json!({ "accounts": [element(c, v, vente), element(c, v, vente)] }),
        json!({ "accounts": [element(-1, v, vente)] }),
    ] {
        let (status, reponse) = post(&app, &rw, &corps).await;
        assert_eq!(status, 403, "{reponse}");
        assert_eq!(reponse["error"]["code"], "API_KEY_OPERATION_FORBIDDEN");
    }
    let (status, _) = post_brut(&app, &rw, "{ pas du json").await;
    assert_eq!(status, 400);

    let ro = cle(&app, &s.jwt, "read").await;
    let (status, reponse) = post(&app, &ro, &valide).await;
    assert_eq!(status, 403);
    assert_eq!(reponse["error"]["code"], "API_KEY_READ_ONLY");

    let lecteur = users::create(
        &pool,
        NewUser {
            username: "lecteur".into(),
            password_hash: hash_password("password123").unwrap(),
            role: Role::Consultation,
            active: true,
            company_id: s.id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let (status, _) = post(&app, &forge_jwt(lecteur, "Consultation", s.id), &valide).await;
    assert_eq!(status, 403);

    assert_eq!(defaut(&pool, c).await, None, "rien n'est posé");
    assert_eq!(traces(&pool, c).await, t, "rien n'est tracé");

    let (status, reponse) = post(&app, &s.jwt, &valide).await;
    assert_eq!(status, 200, "la session passe : {reponse}");
    assert_eq!(reponse["accepted"][0]["accountId"], c);
}

/// Un compte archivé entre la lecture et l'envoi : `ILLEGAL_STATE_TRANSITION`
/// par élément (le refus d'`update_in_tx`), les autres passent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_archive_entre_temps(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let vente = code_de(&pool, s.id, DefautPropose::Vente).await;
    let (c, ok) = (s.compte("3200"), s.compte("3000"));
    let v = version(&pool, c).await;
    accounts::archive(&pool, c, v, s.admin_id).await.unwrap();
    let (status, corps) = post(
        &app,
        &s.jwt,
        &json!({ "accounts": [
            element(c, version(&pool, c).await, vente),
            element(ok, version(&pool, ok).await, vente),
        ]}),
    )
    .await;
    assert_eq!(status, 200, "{corps}");
    assert_eq!(
        corps["failed"],
        json!([{ "accountId": c, "errorCode": "ILLEGAL_STATE_TRANSITION", "details": null }])
    );
    assert_eq!(corps["accepted"][0]["accountId"], ok);
}

/// Changer un défaut ne touche aucune ligne : une ligne sans code reste sans
/// code, une ligne codée garde son code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aucune_ligne_touchee(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let vente = code_de(&pool, s.id, DefautPropose::Vente).await;
    let exclue = code_de(&pool, s.id, DefautPropose::Exclue).await;
    let (produit, banque) = (s.compte("3200"), s.compte("1020"));
    let jour: NaiveDate = common::jour::aujourd_hui_test();
    let year = jour.year();
    let fy = fiscal_years::create(
        &pool,
        s.admin_id,
        NewFiscalYear {
            company_id: s.id,
            name: format!("Exercice {year}"),
            start_date: NaiveDate::from_ymd_opt(year, 1, 1).unwrap(),
            end_date: NaiveDate::from_ymd_opt(year, 12, 31).unwrap(),
        },
    )
    .await
    .unwrap()
    .id;
    // Deux montants distincts : deux écritures identiques seraient refusées en doublon probable.
    for montant in [dec!(100), dec!(150)] {
        journal_entries::create(
            &pool,
            fy,
            kesh_db::entities::audit_log::Acteur::utilisateur(s.admin_id),
            NewJournalEntry {
                company_id: s.id,
                entry_date: jour,
                journal: Journal::OD,
                description: "Écriture de test 82-3a".into(),
                project_id: None,
                lines: vec![
                    NewJournalEntryLine {
                        account_id: banque,
                        debit: montant,
                        credit: dec!(0),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                    NewJournalEntryLine {
                        account_id: produit,
                        debit: dec!(0),
                        credit: montant,
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                ],
            },
        )
        .await
        .unwrap();
    }
    let ids: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM journal_entry_lines WHERE account_id = ? ORDER BY id")
            .bind(produit)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(ids.len(), 2);
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = 'base', vat_group = 1 \
         WHERE id = ?",
    )
    .bind(exclue)
    .bind(ids[1])
    .execute(&pool)
    .await
    .unwrap();
    let lire = || async {
        sqlx::query_as::<_, (i64, Option<i64>, Option<String>, Option<i16>)>(
            "SELECT id, vat_code_id, vat_role, vat_group FROM journal_entry_lines \
             WHERE account_id = ? ORDER BY id",
        )
        .bind(produit)
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    let avant = lire().await;
    let (status, corps) = post(
        &app,
        &s.jwt,
        &json!({ "accounts": [element(produit, version(&pool, produit).await, vente)] }),
    )
    .await;
    assert_eq!(status, 200, "{corps}");
    assert_eq!(corps["failed"], json!([]));
    assert_eq!(lire().await, avant);
    assert_eq!(avant[0].1, None);
    assert_eq!(avant[1].1, Some(exclue));
}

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

/// Interblocage dans un élément : le lot est **rejoué** en entier, jamais un
/// `failed[]`. Le test tient le second compte `FOR UPDATE` ; le lot pose le
/// premier, puis attend le second ; le test demande le premier → InnoDB annule
/// le lot (plus léger), qui est rejoué et réussit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let vente = code_de(&pool, s.id, DefautPropose::Vente).await;
    let (premier, second) = {
        let (x, y) = (s.compte("3000"), s.compte("3200"));
        (x.min(y), x.max(y))
    };
    let corps = json!({ "accounts": [
        element(premier, version(&pool, premier).await, vente),
        element(second, version(&pool, second).await, vente),
    ]});
    let capture = CaptureRejeu::installer();
    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM accounts WHERE id = ? FOR UPDATE")
        .bind(second)
        .fetch_all(&mut *lourde)
        .await
        .unwrap();
    let (app2, jwt) = (app.clone(), s.jwt.clone());
    let route = tokio::spawn(async move { post(&app2, &jwt, &corps).await });
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["FROM accounts", "FOR UPDATE"],
            || route.is_finished()
        )
        .await,
        "le lot devait attendre le second compte"
    );
    sqlx::query("SELECT id FROM accounts WHERE id = ? FOR UPDATE")
        .bind(premier)
        .fetch_all(&mut *lourde)
        .await
        .expect("la transaction de test doit survivre à l'interblocage");
    lourde.rollback().await.unwrap();
    let (status, reponse) = route.await.unwrap();
    assert_eq!(
        status, 200,
        "⛔ l'interblocage doit être rejoué : {reponse}"
    );
    assert_eq!(reponse["failed"], json!([]), "{reponse}");
    assert_eq!(reponse["accepted"].as_array().unwrap().len(), 2);
    capture.exiger_un_rejeu("accounts::apply_vat_defaults");
    assert_eq!(defaut(&pool, premier).await, Some(vente));
    assert_eq!(defaut(&pool, second).await, Some(vente));
}

/// Revue de code P1, M-2 : un sous-compte créé pendant le lot. La création
/// (non validée) tient le parent ; le lot lit le parent sans verrou — sous
/// `REPEATABLE READ`, cette première lecture figeait l'instantané de toute la
/// transaction —, puis l'attend sous `FOR UPDATE`. La création validée (elle
/// passe le parent non imputable **sans** changer sa version), le lot pose le
/// défaut : le parent doit rester **non imputable**. Avant le correctif, la
/// normalisation d'`update_in_tx` lisait l'instantané (aucun sous-compte) et
/// la `postable` d'avant, et réécrivait `postable = TRUE` sur un compte de
/// regroupement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sous_compte_cree_pendant_le_lot(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let materiel = code_de(&pool, s.id, DefautPropose::Materiel).await;
    let parent = s.compte("6500");
    let postable = || async {
        sqlx::query_scalar::<_, bool>("SELECT postable FROM accounts WHERE id = ?")
            .bind(parent)
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    assert!(postable().await, "montage : le parent est imputable");
    let corps = json!({ "accounts": [element(parent, version(&pool, parent).await, materiel)] });

    let mut creation = pool.begin().await.unwrap();
    accounts::create_in_tx(
        &mut creation,
        s.admin_id,
        NewAccount::new(
            s.id,
            "6501",
            "Sous-compte créé pendant le lot",
            AccountType::Expense,
            Some(parent),
        ),
    )
    .await
    .unwrap();

    let (app2, jwt) = (app.clone(), s.jwt.clone());
    let route = tokio::spawn(async move { post(&app2, &jwt, &corps).await });
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["FROM accounts", "FOR UPDATE"],
            || route.is_finished()
        )
        .await,
        "le lot devait attendre le parent, tenu par la création"
    );
    creation.commit().await.unwrap();

    let (status, reponse) = route.await.unwrap();
    assert_eq!(status, 200, "{reponse}");
    assert_eq!(reponse["failed"], json!([]), "{reponse}");
    assert_eq!(defaut(&pool, parent).await, Some(materiel));
    assert!(
        !postable().await,
        "⛔ un compte qui a un sous-compte actif ne redevient pas imputable"
    );
}

/// Revue de code P2, L-3 : un sous-compte créé **puis archivé** pendant le lot.
/// La transaction de test crée le sous-compte (le parent passe non imputable,
/// sans changer de version) et l'archive, sans valider ; le lot lit le parent
/// sans verrou (imputable, dernier état validé), puis l'attend sous
/// `FOR UPDATE`. Validée, la transaction laisse un parent non imputable sans
/// sous-compte actif : la normalisation n'a rien à forcer, et le défaut du code
/// seul ne doit pas toucher `postable`. Avant le correctif, le changement se
/// construisait d'après la lecture sans verrou et réécrivait `postable = TRUE`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sous_compte_cree_puis_archive_pendant_le_lot(pool: MySqlPool) {
    let s = societe(&pool, "PME test", OrgType::Pme, true).await;
    let app = spawn_app(pool.clone()).await;
    let materiel = code_de(&pool, s.id, DefautPropose::Materiel).await;
    let parent = s.compte("6500");
    let postable = || async {
        sqlx::query_scalar::<_, bool>("SELECT postable FROM accounts WHERE id = ?")
            .bind(parent)
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    assert!(postable().await, "montage : le parent est imputable");
    let version_avant = version(&pool, parent).await;
    let corps = json!({ "accounts": [element(parent, version_avant, materiel)] });

    let mut creation = pool.begin().await.unwrap();
    let enfant = accounts::create_in_tx(
        &mut creation,
        s.admin_id,
        NewAccount::new(
            s.id,
            "6501",
            "Sous-compte créé puis archivé pendant le lot",
            AccountType::Expense,
            Some(parent),
        ),
    )
    .await
    .unwrap();
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(enfant.id)
        .execute(&mut *creation)
        .await
        .unwrap();
    let (version_tenue, postable_tenue): (i32, bool) =
        sqlx::query_as("SELECT version, postable FROM accounts WHERE id = ?")
            .bind(parent)
            .fetch_one(&mut *creation)
            .await
            .unwrap();
    assert_eq!(
        (version_tenue, postable_tenue),
        (version_avant, false),
        "montage : le parent passe non imputable sans changer de version"
    );

    let (app2, jwt) = (app.clone(), s.jwt.clone());
    let route = tokio::spawn(async move { post(&app2, &jwt, &corps).await });
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["FROM accounts", "FOR UPDATE"],
            || route.is_finished()
        )
        .await,
        "le lot devait attendre le parent, tenu par la création"
    );
    creation.commit().await.unwrap();

    let (status, reponse) = route.await.unwrap();
    assert_eq!(status, 200, "{reponse}");
    assert_eq!(reponse["failed"], json!([]), "{reponse}");
    assert_eq!(defaut(&pool, parent).await, Some(materiel));
    assert!(
        !postable().await,
        "⛔ le défaut du code seul ne rend pas imputable un compte qui ne l'était pas"
    );
}
