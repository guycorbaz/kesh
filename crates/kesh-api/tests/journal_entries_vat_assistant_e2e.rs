//! Story 82-1a (AC-3, AC-4, AC-5) — l'assistant de TVA,
//! `POST /api/v1/journal-entries/vat-assistant`, **par HTTP** :
//!
//! - les refus de forme du corps (`400 VALIDATION_ERROR` nommant le champ, en
//!   JSON, jamais le `422` en texte), les bornes des montants sans panique ;
//! - l'isolation entre sociétés (`404 NOT_FOUND`, `400 VAT_CODE_NOT_FOUND`), les
//!   rôles (Consultation `403`, clé `read` `403 API_KEY_READ_ONLY`, clé
//!   `read-write` admise) ;
//! - chaque refus `VAT_ASSISTANT_*`, et les refus de 81-4b atteignables (rangs 2,
//!   3, 4, 7) sans rang de ligne dans le message ;
//! - le comportement par réglage (effective HT et TTC, TVA facturée et calculée,
//!   déductibilité partielle, TDFN, hors assujettissement, taux daté,
//!   équivalence, mode reçu, taux manquant, TVA facturée à 0.00) ; chaque
//!   réponse postée telle quelle par `POST /api/v1/journal-entries`.
//!
//! Montage : le jeu suisse (dépôt de 81-1a) et les réglages TVA (dépôt de
//! 81-3). Les codes du jeu sont retrouvés **par genre, catégorie et méthodes**,
//! jamais par leur nom ; ceux qu'il faut à part sont créés ici. Fixtures fictives.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta};
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{ReglageAnnee, VatConsideration, VatPeriodicity};
use kesh_db::entities::{ApiKeyScope, NewApiKey, NewUser, Role, VatRegistrationFields};
use kesh_db::repositories::{api_keys, users, vat_codes, vat_settings};
use kesh_db::test_fixtures::{SeededCompany, mark_onboarding_complete, seed_accounting_company};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";
const ROUTE: &str = "/api/v1/journal-entries/vat-assistant";

struct Ctx {
    seeded: SeededCompany,
    base_url: String,
    client: reqwest::Client,
    admin: String,
    /// Compte d'impôt préalable désigné (rôle `VatRecoverable`).
    impot_prealable: i64,
    /// Compte de TVA due désigné (rôle `VatPayable`).
    tva_due: i64,
    /// Un compte d'immobilisation (actif, sans rôle).
    immobilisation: i64,
}

impl Ctx {
    fn cid(&self) -> i64 {
        self.seeded.company_id
    }
    fn compte(&self, numero: &str) -> i64 {
        self.seeded.accounts[numero]
    }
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

async fn compte(
    pool: &MySqlPool,
    company_id: i64,
    numero: &str,
    typ: &str,
    role: Option<&str>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, role) \
         VALUES (?, ?, 'Compte', ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .bind(typ)
    .bind(role)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn setup(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    let cid = seeded.company_id;
    // Le jeu suisse : ses codes et les taux 2018-2023 (7,7 % en catégorie
    // `normal`).
    let mut tx = pool.begin().await.unwrap();
    vat_codes::install_swiss_set_in_tx(&mut tx, cid)
        .await
        .expect("jeu suisse");
    tx.commit().await.unwrap();
    // Le semis pose le taux normal 8,1 (dès 2024) en catégorie `custom` : il
    // reçoit la catégorie `normal`, celle des codes du jeu.
    sqlx::query(
        "UPDATE vat_rates SET category = 'normal' \
         WHERE company_id = ? AND label = 'product-vat-normal'",
    )
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    let impot_prealable = compte(pool, cid, "1170", "Asset", Some("VatRecoverable")).await;
    let tva_due = compte(pool, cid, "2200", "Liability", Some("VatPayable")).await;
    let immobilisation = compte(pool, cid, "1500", "Asset", None).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ?, \
         default_vat_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(impot_prealable)
    .bind(tva_due)
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();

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
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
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
    let base_url = format!("http://{addr}");
    let client = reqwest::Client::new();
    let body: Value = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let admin = body["accessToken"].as_str().expect("jeton").to_string();
    Ctx {
        seeded,
        base_url,
        client,
        admin,
        impot_prealable,
        tva_due,
        immobilisation,
    }
}

/// `POST` d'un corps JSON (ou d'un texte brut) avec un jeton ; rend le statut et
/// le corps (JSON, sinon la chaîne reçue).
async fn post_avec(c: &Ctx, jeton: &str, chemin: &str, corps: Value) -> (u16, Value) {
    let resp = c
        .client
        .post(format!("{}{chemin}", c.base_url))
        .bearer_auth(jeton)
        .json(&corps)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    let body = serde_json::from_str(&text).unwrap_or(Value::String(text));
    (status, body)
}

async fn assister(c: &Ctx, corps: Value) -> (u16, Value) {
    post_avec(c, &c.admin, ROUTE, corps).await
}

/// L'assistant doit répondre `200` ; rend la réponse.
async fn propose(c: &Ctx, corps: Value) -> Value {
    let (s, b) = assister(c, corps).await;
    assert_eq!(s, 200, "{b}");
    b
}

fn code_erreur(b: &Value) -> &str {
    b["error"]["code"].as_str().unwrap_or("")
}

fn message(b: &Value) -> &str {
    b["error"]["message"].as_str().unwrap_or("")
}

/// Refus attendu : statut `400`, code, et, s'il est donné, `details`.
fn refus(s: u16, b: &Value, code: &str) {
    assert_eq!((s, code_erreur(b)), (400, code), "{b}");
}

/// Refus de forme nommant `champ`.
fn refus_de_forme(s: u16, b: &Value, champ: &str) {
    refus(s, b, "VALIDATION_ERROR");
    assert!(message(b).contains(champ), "le message nomme {champ} : {b}");
}

/// Un message sans rang de ligne (C-82-1a-7).
fn sans_rang(b: &Value) {
    let m = message(b);
    assert!(
        !m.contains("Ligne") && !m.contains("ligne 1") && !m.contains("ligne 2"),
        "le message ne nomme pas de ligne : {b}"
    );
}

/// Poste les lignes proposées **telles quelles**, après avoir constaté leur
/// équilibre ; rend l'écriture créée.
async fn poster(c: &Ctx, date: &str, proposition: &Value, libelle: &str) -> Value {
    equilibree(proposition);
    let (s, e) = post_avec(
        c,
        &c.admin,
        "/api/v1/journal-entries",
        json!({
            "entryDate": date,
            "journal": "OD",
            "description": libelle,
            "lines": proposition["lines"],
        }),
    )
    .await;
    assert_eq!(s, 201, "posté tel quel : {e}");
    e
}

fn equilibree(p: &Value) {
    let somme = |cle: &str| -> rust_decimal::Decimal {
        p["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| {
                l[cle]
                    .as_str()
                    .unwrap()
                    .parse::<rust_decimal::Decimal>()
                    .unwrap()
            })
            .sum()
    };
    assert_eq!(somme("debit"), somme("credit"), "équilibre : {p}");
}

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Une année réglée : méthode, convention de prix, mode.
#[derive(Clone, Copy)]
struct Annee {
    year: i32,
    method: VatMethod,
    prix_ttc: bool,
    recu: bool,
}

fn annee(year: i32, method: VatMethod, prix_ttc: bool) -> Annee {
    Annee {
        year,
        method,
        prix_ttc,
        recu: false,
    }
}

/// Inscrit la société dès 2021, sans fin, et règle les années données (dépôt de
/// 81-3). 2020 reste hors inscription ; une année inscrite non donnée reste non
/// réglée.
async fn assujettir(pool: &MySqlPool, company_id: i64, annees: &[Annee]) {
    let mut tx = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut tx,
        company_id,
        &VatRegistrationFields {
            registered_from: d(2021, 1, 1),
            registered_to: None,
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    for a in annees {
        let effective = a.method == VatMethod::Effective;
        vat_settings::create_year_in_tx(
            &mut tx,
            company_id,
            &ReglageAnnee {
                year: a.year,
                method: a.method,
                periodicity: if effective {
                    VatPeriodicity::Quarterly
                } else {
                    VatPeriodicity::HalfYearly
                },
                consideration: if a.recu {
                    VatConsideration::Received
                } else {
                    VatConsideration::Agreed
                },
                received_authorized_on: a.recu.then(|| d(2021, 1, 1)),
                afc_reference: a.recu.then(|| "Décision fictive".to_string()),
                prices_include_vat: a.prix_ttc,
                round_payable_to_5ct: false,
            },
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
}

/// Un code du jeu suisse, retrouvé par son genre, sa catégorie de taux et ses
/// méthodes de validité (jamais par son nom).
async fn code_du_jeu(
    pool: &MySqlPool,
    company_id: i64,
    kind: &str,
    categorie: Option<&str>,
    effective: bool,
    tdfn: bool,
) -> i64 {
    sqlx::query_scalar(
        "SELECT id FROM vat_codes WHERE company_id = ? AND kind = ? \
         AND rate_category <=> ? AND valid_effective = ? AND valid_net_tax_rate = ? \
         ORDER BY id LIMIT 1",
    )
    .bind(company_id)
    .bind(kind)
    .bind(categorie)
    .bind(effective)
    .bind(tdfn)
    .fetch_optional(pool)
    .await
    .unwrap()
    .unwrap_or_else(|| panic!("aucun code {kind} {categorie:?} {effective} {tdfn} dans le jeu"))
}

/// Achat au taux normal, méthode effective seule.
async fn code_achat(pool: &MySqlPool, cid: i64) -> i64 {
    code_du_jeu(pool, cid, "purchase", Some("normal"), true, false).await
}

/// Vente au taux normal, méthode effective seule.
async fn code_vente(pool: &MySqlPool, cid: i64) -> i64 {
    code_du_jeu(pool, cid, "sale", Some("normal"), true, false).await
}

/// Vente au taux normal, valide en TDFN aussi. Story 86-4c (AC-17) : le jeu
/// suisse n'en porte plus (son code à option, que ce montage lisait, ne vaut plus
/// qu'en méthode effective) ; le code se crée ici, vente imposable sans chiffre
/// valide pour les trois méthodes — l'état d'un code d'avant l'Epic 86, que
/// l'écriture manuelle et l'assistant admettent (le refus de 86-4c ne vise que
/// la validation d'une facture, C-4c-2).
///
/// Story 86-3 (AC-3b) : en TDFN, une vente imposable sans activité n'est plus
/// proposée ; le code porte donc une **activité** (posée par SQL, comme le code :
/// TDFN et taux forfaitaire seulement, un code d'activité excluant l'effective).
async fn code_vente_tdfn(pool: &MySqlPool, cid: i64) -> i64 {
    let activite: i64 = sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '12345', 'Conseil') RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, activity_id) \
         VALUES (?, 'VTDFN', 'Libellé', 'sale', 'normal', FALSE, TRUE, TRUE, ?) RETURNING id",
    )
    .bind(cid)
    .bind(activite)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Story 86-3 (AC-6) — l'activité d'un code.
async fn activite_du_code(pool: &MySqlPool, code: i64) -> i64 {
    sqlx::query_scalar("SELECT activity_id FROM vat_codes WHERE id = ?")
        .bind(code)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Vente sans catégorie de taux (exonérée, exportée…).
async fn code_vente_exoneree(pool: &MySqlPool, cid: i64) -> i64 {
    code_du_jeu(pool, cid, "sale", None, true, true).await
}

/// Un code créé ici : genre, catégorie, part déductible, actif.
async fn code_propre(
    pool: &MySqlPool,
    cid: i64,
    code: &str,
    kind: &str,
    categorie: Option<&str>,
    deductible: &str,
    active: bool,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, deductible_pct, active) \
         VALUES (?, ?, 'Libellé', ?, ?, TRUE, FALSE, FALSE, ?, ?) RETURNING id",
    )
    .bind(cid)
    .bind(code)
    .bind(kind)
    .bind(categorie)
    .bind(deductible)
    .bind(active)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn defaut_du_compte(pool: &MySqlPool, compte: i64, code: Option<i64>) {
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(code)
        .bind(compte)
        .execute(pool)
        .await
        .unwrap();
}

/// Un achat sur le compte de charges contre la caisse.
fn achat(c: &Ctx, date: &str, amount: &str) -> Value {
    json!({ "kind": "purchase", "date": date, "accountId": c.compte("4000"),
            "counterpartyAccountId": c.compte("1000"), "amount": amount })
}

/// Une vente sur le compte de produits contre la banque.
fn vente(c: &Ctx, date: &str, amount: &str) -> Value {
    json!({ "kind": "sale", "date": date, "accountId": c.compte("3000"),
            "counterpartyAccountId": c.compte("1100"), "amount": amount })
}

fn avec(mut corps: Value, cle: &str, v: Value) -> Value {
    corps[cle] = v;
    corps
}

fn lignes(p: &Value) -> Vec<(i64, String, String, Value, String)> {
    p["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["accountId"].as_i64().unwrap(),
                l["debit"].as_str().unwrap().to_string(),
                l["credit"].as_str().unwrap().to_string(),
                l.get("vat").cloned().unwrap_or(Value::Null),
                l["part"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn ligne(
    compte: i64,
    debit: &str,
    credit: &str,
    vat: Value,
    part: &str,
) -> (i64, String, String, Value, String) {
    (compte, debit.into(), credit.into(), vat, part.into())
}

fn base(code: i64) -> Value {
    json!({ "codeId": code, "role": "base", "group": 1 })
}

fn tax(code: i64) -> Value {
    json!({ "codeId": code, "role": "tax", "group": 1 })
}

// ---------------------------------------------------------------------------
// AC-4 — forme du corps
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_de_forme_nomment_le_champ_en_json(pool: MySqlPool) {
    let c = setup(&pool).await;
    let ok = achat(&c, "2020-03-10", "100");
    let sans = |cle: &str| {
        let mut b = ok.clone();
        b.as_object_mut().unwrap().remove(cle);
        b
    };
    for (corps, champ) in [
        (sans("kind"), "kind"),
        (avec(ok.clone(), "kind", json!("refund")), "kind"),
        (sans("date"), "date"),
        (avec(ok.clone(), "date", json!("2026-13-01")), "date"),
        (avec(ok.clone(), "date", json!("0999-01-01")), "date"),
        (avec(ok.clone(), "date", json!("10000-01-01")), "date"),
        (sans("accountId"), "accountId"),
        (sans("counterpartyAccountId"), "counterpartyAccountId"),
        (
            avec(ok.clone(), "counterpartyAccountId", json!(c.compte("4000"))),
            "counterpartyAccountId",
        ),
        (sans("amount"), "amount"),
        (avec(ok.clone(), "amount", json!("abc")), "amount"),
        (avec(ok.clone(), "amount", json!("1.00001")), "amount"),
        (avec(ok.clone(), "amount", json!("0.004")), "amount"),
        (avec(ok.clone(), "amount", json!("-5")), "amount"),
        (
            avec(ok.clone(), "amount", json!("1000000000000.01")),
            "amount",
        ),
        (avec(ok.clone(), "invoicedVat", json!("-1")), "invoicedVat"),
        // Revue de code P1, L2 : le signe se juge avant l'arrondi au centime.
        (
            avec(ok.clone(), "invoicedVat", json!("-0.004")),
            "invoicedVat",
        ),
        (avec(ok.clone(), "invoicedVat", json!("x")), "invoicedVat"),
        (
            avec(ok.clone(), "invoicedVat", json!("1.00001")),
            "invoicedVat",
        ),
    ] {
        let (s, b) = assister(&c, corps.clone()).await;
        assert!(b.is_object(), "réponse JSON, non du texte : {corps} → {b}");
        refus_de_forme(s, &b, champ);
    }
    // Un identifiant qui n'est pas un entier JSON : le 422 d'axum (comme
    // `codeId` au POST).
    let (s, _) = assister(&c, avec(ok.clone(), "vatCodeId", json!("12"))).await;
    assert_eq!(s, 422);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_montants_sont_bornes_sans_panique(pool: MySqlPool) {
    let c = setup(&pool).await;
    let ok = achat(&c, "2020-03-10", "100");
    let enorme = "1000000000000000000000000000"; // 10²⁷
    let (s, b) = assister(&c, avec(ok.clone(), "amount", json!(enorme))).await;
    refus_de_forme(s, &b, "amount");
    let (s, b) = assister(&c, avec(ok.clone(), "invoicedVat", json!(enorme))).await;
    refus_de_forme(s, &b, "invoicedVat");
    // Le serveur répond encore, et MAX_LINE_TOTAL est admis.
    let p = propose(&c, avec(ok, "amount", json!("1000000000000"))).await;
    assert_eq!(p["lines"][0]["debit"], "1000000000000.00", "{p}");
}

/// Revue de code P1, L3 : au plafond de `amount`, la contrepartie HT + TVA
/// dépasse 10¹² ; `POST /journal-entries` la prend telle quelle (ses montants
/// ne sont bornés que par la colonne, quinze chiffres entiers).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn au_plafond_la_contrepartie_ttc_se_poste(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::Effective, false)]).await;
    let a = code_achat(&pool, c.cid()).await;
    defaut_du_compte(&pool, c.compte("4000"), Some(a)).await;
    let p = propose(&c, achat(&c, "2026-03-10", "1000000000000")).await;
    assert_eq!(
        lignes(&p),
        vec![
            ligne(
                c.compte("4000"),
                "1000000000000.00",
                "0.00",
                base(a),
                "base"
            ),
            ligne(c.impot_prealable, "81000000000.00", "0.00", tax(a), "tax"),
            ligne(
                c.compte("1000"),
                "0.00",
                "1081000000000.00",
                Value::Null,
                "counterparty"
            ),
        ]
    );
    poster(&c, "2026-03-10", &p, "achat au plafond").await;
}

// ---------------------------------------------------------------------------
// AC-4 — isolation et droits
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_isolation_entre_societes(pool: MySqlPool) {
    let c = setup(&pool).await;
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let etranger = compte(&pool, autre, "4000", "Expense", None).await;
    let code_etranger = code_propre(&pool, autre, "X", "outside", None, "100", true).await;

    let (s, b) = assister(
        &c,
        avec(achat(&c, "2020-03-10", "10"), "accountId", json!(etranger)),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (404, "NOT_FOUND"), "{b}");
    let (s, b) = assister(
        &c,
        avec(
            achat(&c, "2020-03-10", "10"),
            "counterpartyAccountId",
            json!(etranger),
        ),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (404, "NOT_FOUND"), "{b}");
    let (s, b) = assister(
        &c,
        avec(
            achat(&c, "2020-03-10", "10"),
            "vatCodeId",
            json!(code_etranger),
        ),
    )
    .await;
    refus(s, &b, "VAT_CODE_NOT_FOUND");
    assert_eq!(
        b["error"]["details"],
        json!({ "field": "vatCodeId" }),
        "{b}"
    );
    assert!(b["error"]["details"].get("line").is_none());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_roles_et_les_cles_d_api(pool: MySqlPool) {
    let c = setup(&pool).await;
    users::create(
        &pool,
        NewUser {
            username: "lecteur".into(),
            password_hash: hash_password("lecteur-mot-de-passe").unwrap(),
            role: Role::Consultation,
            active: true,
            company_id: c.cid(),
            email: None,
        },
    )
    .await
    .unwrap();
    let corps: Value = c
        .client
        .post(format!("{}/api/v1/auth/login", c.base_url))
        .json(&json!({ "username": "lecteur", "password": "lecteur-mot-de-passe" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let lecteur = corps["accessToken"].as_str().unwrap().to_string();
    let mut cles = Vec::new();
    for scope in [ApiKeyScope::Read, ApiKeyScope::ReadWrite] {
        let (cle, key_hash) = kesh_api::auth::api_key::generate_pat();
        let mut tx = pool.begin().await.unwrap();
        api_keys::create_in_tx(
            &mut tx,
            NewApiKey {
                company_id: c.cid(),
                created_by_user_id: c.seeded.admin_user_id,
                name: format!("clé {}", scope.as_str()),
                key_hash,
                scope,
                expires_at: None,
            },
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
        cles.push(cle);
    }
    let corps = achat(&c, "2020-03-10", "10");
    let (s, b) = post_avec(&c, &lecteur, ROUTE, corps.clone()).await;
    assert_eq!(s, 403, "Consultation : {b}");
    let (s, b) = post_avec(&c, &cles[0], ROUTE, corps.clone()).await;
    assert_eq!((s, code_erreur(&b)), (403, "API_KEY_READ_ONLY"), "{b}");
    let (s, b) = post_avec(&c, &cles[1], ROUTE, corps).await;
    assert_eq!(s, 200, "clé read-write : {b}");
}

// ---------------------------------------------------------------------------
// AC-5 — méthode effective
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn achat_effective_ht_tva_calculee(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::Effective, false)]).await;
    let a = code_achat(&pool, c.cid()).await;
    defaut_du_compte(&pool, c.compte("4000"), Some(a)).await;
    let p = propose(&c, achat(&c, "2026-03-10", "100")).await;
    assert_eq!(p["kind"], "purchase");
    assert_eq!(p["date"], "2026-03-10");
    assert_eq!(p["subject"], true);
    assert_eq!(p["reason"], Value::Null);
    assert_eq!(p["method"], "effective");
    assert_eq!(p["consideration"], "agreed");
    assert_eq!(p["amountMode"], "net");
    assert_eq!(p["pricesIncludeVat"], false);
    assert_eq!(p["vatCodeId"], a);
    assert_eq!(p["codeSource"], "account");
    assert_eq!(p["rate"], "8.10");
    assert_eq!(p["vatSource"], "computed");
    assert!(p.get("warnings").is_none(), "{p}");
    assert_eq!(
        lignes(&p),
        vec![
            ligne(c.compte("4000"), "100.00", "0.00", base(a), "base"),
            ligne(c.impot_prealable, "8.10", "0.00", tax(a), "tax"),
            ligne(
                c.compte("1000"),
                "0.00",
                "108.10",
                Value::Null,
                "counterparty"
            ),
        ]
    );
    let e = poster(&c, "2026-03-10", &p, "achat HT").await;
    assert!(e.get("warnings").is_none(), "aucun avertissement : {e}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn achat_effective_ttc_tva_facturee(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::Effective, true)]).await;
    let a = code_achat(&pool, c.cid()).await;
    // Code saisi : `codeSource` `entered`.
    let corps = avec(achat(&c, "2026-03-10", "108.10"), "vatCodeId", json!(a));
    // TVA facturée égale au calcul : aucun avertissement.
    let p = propose(&c, avec(corps.clone(), "invoicedVat", json!("8.10"))).await;
    assert_eq!(p["amountMode"], "gross");
    assert_eq!(p["pricesIncludeVat"], true);
    assert_eq!(p["codeSource"], "entered");
    assert_eq!(p["vatSource"], "invoiced");
    assert!(p.get("warnings").is_none(), "{p}");
    poster(&c, "2026-03-10", &p, "achat TTC égal").await;

    // #396 c : TTC 108.15, TVA facturée 8.15 — la ligne de TVA vaut 8.15 ; un
    // avertissement, jamais une correction.
    let p = propose(
        &c,
        avec(
            avec(corps.clone(), "amount", json!("108.15")),
            "invoicedVat",
            json!("8.15"),
        ),
    )
    .await;
    assert_eq!(
        lignes(&p),
        vec![
            ligne(c.compte("4000"), "100.00", "0.00", base(a), "base"),
            ligne(c.impot_prealable, "8.15", "0.00", tax(a), "tax"),
            ligne(
                c.compte("1000"),
                "0.00",
                "108.15",
                Value::Null,
                "counterparty"
            ),
        ]
    );
    assert_eq!(
        p["warnings"],
        json!([{ "code": "VAT_AMOUNT_DEVIATION", "line": 2, "group": 1,
                 "expected": "8.10", "found": "8.15" }]),
        "{p}"
    );
    let e = poster(&c, "2026-03-10", &p, "achat TTC écart").await;
    assert_eq!(e["warnings"], p["warnings"], "{e}");

    // TVA calculée sur un TTC.
    let p = propose(&c, avec(corps, "amount", json!("100"))).await;
    assert_eq!(p["vatSource"], "computed");
    assert_eq!(p["lines"][0]["debit"], "92.51");
    assert_eq!(p["lines"][1]["debit"], "7.49");
    let e = poster(&c, "2026-03-11", &p, "achat TTC calculé").await;
    assert!(e.get("warnings").is_none(), "{e}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn achat_deductible_a_moitie(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::Effective, false)]).await;
    let a = code_propre(
        &pool,
        c.cid(),
        "ACH50",
        "purchase",
        Some("normal"),
        "50",
        true,
    )
    .await;
    let p = propose(
        &c,
        avec(achat(&c, "2026-03-10", "100"), "vatCodeId", json!(a)),
    )
    .await;
    assert_eq!(
        lignes(&p),
        vec![
            ligne(c.compte("4000"), "100.00", "0.00", base(a), "base"),
            ligne(c.impot_prealable, "4.05", "0.00", tax(a), "tax"),
            ligne(
                c.compte("4000"),
                "4.05",
                "0.00",
                Value::Null,
                "nonDeductible"
            ),
            ligne(
                c.compte("1000"),
                "0.00",
                "108.10",
                Value::Null,
                "counterparty"
            ),
        ]
    );
    let e = poster(&c, "2026-03-10", &p, "achat 50 %").await;
    assert!(e.get("warnings").is_none(), "{e}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn vente_effective_ht_ttc_et_exoneree(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(
        &pool,
        c.cid(),
        &[
            annee(2025, VatMethod::Effective, false),
            annee(2026, VatMethod::Effective, true),
        ],
    )
    .await;
    let v = code_vente(&pool, c.cid()).await;
    let corps = |date: &str, montant: &str| avec(vente(&c, date, montant), "vatCodeId", json!(v));
    let p = propose(&c, corps("2025-05-02", "100")).await;
    assert_eq!(p["amountMode"], "net");
    assert_eq!(
        lignes(&p),
        vec![
            ligne(
                c.compte("1100"),
                "108.10",
                "0.00",
                Value::Null,
                "counterparty"
            ),
            ligne(c.compte("3000"), "0.00", "100.00", base(v), "base"),
            ligne(c.tva_due, "0.00", "8.10", tax(v), "tax"),
        ]
    );
    poster(&c, "2025-05-02", &p, "vente HT").await;
    let p = propose(&c, corps("2026-05-02", "108.10")).await;
    assert_eq!(p["amountMode"], "gross");
    assert_eq!(p["lines"][1]["credit"], "100.00");
    assert_eq!(p["lines"][2]["credit"], "8.10");
    poster(&c, "2026-05-02", &p, "vente TTC").await;

    // Vente exonérée : deux lignes, la base codée, aucun taux.
    let x = code_vente_exoneree(&pool, c.cid()).await;
    let p = propose(
        &c,
        avec(vente(&c, "2026-05-03", "250"), "vatCodeId", json!(x)),
    )
    .await;
    assert_eq!(p["rate"], Value::Null);
    assert_eq!(p["vatSource"], Value::Null);
    assert_eq!(
        lignes(&p),
        vec![
            ligne(
                c.compte("1100"),
                "250.00",
                "0.00",
                Value::Null,
                "counterparty"
            ),
            ligne(c.compte("3000"), "0.00", "250.00", base(x), "base"),
        ]
    );
    poster(&c, "2026-05-03", &p, "vente exonérée").await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_taux_de_la_date_2023_et_2024(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(
        &pool,
        c.cid(),
        &[
            annee(2023, VatMethod::Effective, false),
            annee(2024, VatMethod::Effective, false),
        ],
    )
    .await;
    let v = code_vente(&pool, c.cid()).await;
    for (date, taux, tva) in [
        ("2023-06-30", "7.70", "7.70"),
        ("2024-01-01", "8.10", "8.10"),
    ] {
        let p = propose(&c, avec(vente(&c, date, "100"), "vatCodeId", json!(v))).await;
        assert_eq!(p["rate"], taux, "{p}");
        assert_eq!(p["lines"][2]["credit"], tva, "{p}");
        let e = poster(&c, date, &p, &format!("vente {date}")).await;
        assert!(e.get("warnings").is_none(), "{e}");
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_mode_recu_rend_les_memes_lignes(pool: MySqlPool) {
    let c = setup(&pool).await;
    let mut a = annee(2026, VatMethod::Effective, false);
    a.recu = true;
    assujettir(&pool, c.cid(), &[a]).await;
    let v = code_vente(&pool, c.cid()).await;
    let p = propose(
        &c,
        avec(vente(&c, "2026-05-02", "100"), "vatCodeId", json!(v)),
    )
    .await;
    assert_eq!(p["consideration"], "received");
    assert_eq!(p["lines"][1]["vat"]["role"], "base");
    assert_eq!(p["lines"][2]["vat"]["role"], "tax");
    poster(&c, "2026-05-02", &p, "vente reçue").await;
}

// ---------------------------------------------------------------------------
// AC-5 — TDFN, hors assujettissement, équivalence
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn tdfn_sans_ligne_de_tva(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::NetTaxRate, false)]).await;
    let v = code_vente_tdfn(&pool, c.cid()).await;
    let p = propose(
        &c,
        avec(vente(&c, "2026-04-01", "108.10"), "vatCodeId", json!(v)),
    )
    .await;
    assert_eq!(p["method"], "net_tax_rate");
    assert_eq!(
        p["amountMode"], "gross",
        "brut quelle que soit la convention"
    );
    assert_eq!(
        lignes(&p),
        vec![
            ligne(
                c.compte("1100"),
                "108.10",
                "0.00",
                Value::Null,
                "counterparty"
            ),
            ligne(c.compte("3000"), "0.00", "108.10", base(v), "base"),
        ]
    );
    poster(&c, "2026-04-01", &p, "vente TDFN").await;

    // Un achat : le défaut du compte (code d'achat, méthode effective seule)
    // n'est pas proposé ; deux lignes sans code.
    let a = code_achat(&pool, c.cid()).await;
    defaut_du_compte(&pool, c.compte("4000"), Some(a)).await;
    let p = propose(&c, achat(&c, "2026-04-01", "54")).await;
    assert_eq!(p["vatCodeId"], Value::Null);
    assert_eq!(p["codeSource"], Value::Null);
    assert!(
        p["lines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l.get("vat").is_none())
    );
    poster(&c, "2026-04-01", &p, "achat TDFN").await;

    // Le code d'achat saisi : refus de 81-4b (rang 4), sans rang dans le message.
    let (s, b) = assister(
        &c,
        avec(achat(&c, "2026-04-01", "54"), "vatCodeId", json!(a)),
    )
    .await;
    refus(s, &b, "VAT_CODE_NOT_VALID_FOR_METHOD");
    assert_eq!(b["error"]["details"]["line"], 1, "{b}");
    assert_eq!(b["error"]["details"]["part"], "base", "{b}");
    sans_rang(&b);

    // TVA facturée en TDFN : refusée, sauf 0.00.
    let (s, b) = assister(
        &c,
        avec(
            vente(&c, "2026-04-01", "108.10"),
            "invoicedVat",
            json!("8.10"),
        ),
    )
    .await;
    refus(s, &b, "VAT_ASSISTANT_NO_TAX_LINE");
    assert_eq!(b["error"]["details"], json!({ "reason": "method" }));
    let p = propose(
        &c,
        avec(
            avec(vente(&c, "2026-04-02", "50"), "vatCodeId", json!(v)),
            "invoicedVat",
            json!("0.00"),
        ),
    )
    .await;
    assert_eq!(p["lines"].as_array().unwrap().len(), 2);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_code_de_vente_sur_un_achat_est_refuse_partout(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::NetTaxRate, false)]).await;
    let v = code_vente_tdfn(&pool, c.cid()).await;
    for (date, compte) in [
        // TDFN, compte d'immobilisation, puis compte de charges : jamais
        // VAT_SALE_CODE_ON_EXPENSE_DEBIT (règle 0).
        ("2026-04-01", c.immobilisation),
        ("2026-04-01", c.compte("4000")),
        // Hors assujettissement.
        ("2020-04-01", c.immobilisation),
    ] {
        let corps = avec(
            avec(achat(&c, date, "1000"), "accountId", json!(compte)),
            "vatCodeId",
            json!(v),
        );
        let (s, b) = assister(&c, corps).await;
        refus(s, &b, "VAT_ASSISTANT_CODE_KIND_MISMATCH");
        assert_eq!(
            b["error"]["details"],
            json!({ "expected": "purchase" }),
            "{b}"
        );
    }
    // Et un code d'achat sur une vente.
    let a = code_achat(&pool, c.cid()).await;
    let (s, b) = assister(
        &c,
        avec(vente(&c, "2026-04-01", "10"), "vatCodeId", json!(a)),
    )
    .await;
    refus(s, &b, "VAT_ASSISTANT_CODE_KIND_MISMATCH");
    assert_eq!(b["error"]["details"], json!({ "expected": "sale" }), "{b}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn hors_assujettissement(pool: MySqlPool) {
    let c = setup(&pool).await;
    // Inscrite dès 2021, 2026 non réglée ; 2020 hors inscription.
    assujettir(&pool, c.cid(), &[]).await;
    let x = code_vente_exoneree(&pool, c.cid()).await;
    for (date, reason) in [
        ("2020-04-01", "not_registered"),
        ("2026-04-01", "year_not_set"),
    ] {
        let p = propose(&c, achat(&c, date, "54.20")).await;
        assert_eq!(p["subject"], false);
        assert_eq!(p["reason"], reason);
        for cle in ["method", "consideration", "amountMode", "pricesIncludeVat"] {
            assert_eq!(p[cle], Value::Null, "{cle} : {p}");
        }
        assert_eq!(
            lignes(&p),
            vec![
                ligne(c.compte("4000"), "54.20", "0.00", Value::Null, "base"),
                ligne(
                    c.compte("1000"),
                    "0.00",
                    "54.20",
                    Value::Null,
                    "counterparty"
                ),
            ]
        );
        poster(&c, date, &p, &format!("hors assujettissement {date}")).await;
        // TVA facturée non nulle : refusée, avec son motif.
        let (s, b) = assister(
            &c,
            avec(achat(&c, date, "54.20"), "invoicedVat", json!("4")),
        )
        .await;
        refus(s, &b, "VAT_ASSISTANT_NO_TAX_LINE");
        assert_eq!(b["error"]["details"], json!({ "reason": reason }));
        // TVA facturée 0.00 sur une vente exonérée : sans refus.
        let corps = avec(
            avec(vente(&c, date, "20"), "vatCodeId", json!(x)),
            "invoicedVat",
            json!("0.00"),
        );
        let p = propose(&c, corps).await;
        assert_eq!(p["vatSource"], Value::Null);
    }
    // Un code imposable saisi hors assujettissement : refus de 81-4b (rang 3),
    // sans rang dans le message.
    let a = code_achat(&pool, c.cid()).await;
    let (s, b) = assister(
        &c,
        avec(achat(&c, "2020-04-01", "10"), "vatCodeId", json!(a)),
    )
    .await;
    refus(s, &b, "VAT_CODE_NOT_REGISTERED");
    assert_eq!(b["error"]["details"]["reason"], "not_registered", "{b}");
    assert_eq!(b["error"]["details"]["part"], "base", "{b}");
    sans_rang(&b);
    let (s, b) = assister(
        &c,
        avec(achat(&c, "2026-04-01", "10"), "vatCodeId", json!(a)),
    )
    .await;
    refus(s, &b, "VAT_CODE_NOT_REGISTERED");
    assert_eq!(b["error"]["details"]["reason"], "year_not_set", "{b}");
    sans_rang(&b);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_code_propose_par_equivalence(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::NetTaxRate, false)]).await;
    let v = code_vente(&pool, c.cid()).await;
    let t = code_vente_tdfn(&pool, c.cid()).await;
    assert_ne!(v, t);
    defaut_du_compte(&pool, c.compte("3000"), Some(v)).await;
    let mut tx = pool.begin().await.unwrap();
    vat_codes::replace_equivalences_in_tx(&mut tx, v, &[(VatMethod::NetTaxRate, t)])
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let p = propose(&c, vente(&c, "2026-04-01", "108.10")).await;
    assert_eq!(p["vatCodeId"], t, "{p}");
    assert_eq!(p["codeSource"], "equivalence");
    assert_eq!(p["lines"][1]["vat"], base(t));
    poster(&c, "2026-04-01", &p, "vente par équivalence").await;
}

// ---------------------------------------------------------------------------
// AC-5 — taux manquant, TVA facturée à zéro
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_code_sans_taux_a_la_date(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::Effective, false)]).await;
    let r = code_propre(
        &pool,
        c.cid(),
        "RARE",
        "purchase",
        Some("rare"),
        "100",
        true,
    )
    .await;
    let corps = avec(achat(&c, "2026-03-10", "100"), "vatCodeId", json!(r));
    let (s, b) = assister(&c, corps.clone()).await;
    refus(s, &b, "VAT_ASSISTANT_RATE_MISSING");
    assert_eq!(b["error"]["details"], json!({ "category": "rare" }));
    assert!(message(&b).contains("rare"), "{b}");
    // TVA facturée : lignes rendues, avertissement du taux manquant.
    let p = propose(&c, avec(corps, "invoicedVat", json!("8.00"))).await;
    assert_eq!(p["rate"], Value::Null);
    assert_eq!(p["warnings"][0]["code"], "VAT_RATE_MISSING_AT_DATE", "{p}");
    assert_eq!(p["warnings"][0]["category"], "rare", "{p}");
    poster(&c, "2026-03-10", &p, "achat sans taux").await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_tva_facturee_a_zero_en_methode_effective(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::Effective, false)]).await;
    // Un taux zéro dans une catégorie propre.
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to) \
         VALUES (?, 'zero', 'Zéro', 0.00, '2020-01-01', NULL)",
    )
    .bind(c.cid())
    .execute(&pool)
    .await
    .unwrap();
    let v = code_vente(&pool, c.cid()).await;
    let a = code_achat(&pool, c.cid()).await;
    for (corps, base_ligne) in [
        (
            avec(vente(&c, "2026-03-10", "100"), "vatCodeId", json!(v)),
            2,
        ),
        (
            avec(achat(&c, "2026-03-10", "100"), "vatCodeId", json!(a)),
            1,
        ),
    ] {
        let p = propose(&c, avec(corps, "invoicedVat", json!("0.00"))).await;
        assert_eq!(
            p["lines"].as_array().unwrap().len(),
            2,
            "aucune ligne de TVA : {p}"
        );
        assert_eq!(p["vatSource"], "invoiced");
        // Un seul avertissement, celui de 81-4b, sur la ligne de base.
        assert_eq!(
            p["warnings"],
            json!([{ "code": "VAT_AMOUNT_DEVIATION", "line": base_ligne, "group": 1,
                     "expected": "8.10", "found": "0.00" }]),
            "{p}"
        );
    }
    // Un code à taux 0 : aucun avertissement.
    let z = code_propre(&pool, c.cid(), "Z0", "sale", Some("zero"), "100", true).await;
    let p = propose(
        &c,
        avec(
            avec(vente(&c, "2026-03-11", "100"), "vatCodeId", json!(z)),
            "invoicedVat",
            json!("0.00"),
        ),
    )
    .await;
    assert!(p.get("warnings").is_none(), "{p}");
    let e = poster(&c, "2026-03-11", &p, "vente taux zéro").await;
    assert!(e.get("warnings").is_none(), "{e}");
}

// ---------------------------------------------------------------------------
// AC-4 — refus de l'assistant
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_de_l_assistant(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(
        &pool,
        c.cid(),
        &[
            annee(2025, VatMethod::Effective, false),
            annee(2026, VatMethod::Effective, true),
        ],
    )
    .await;
    let a = code_achat(&pool, c.cid()).await;
    let v = code_vente(&pool, c.cid()).await;

    // Méthode effective, aucun code saisi ni proposé.
    let (s, b) = assister(&c, achat(&c, "2025-03-10", "100")).await;
    refus(s, &b, "VAT_ASSISTANT_CODE_REQUIRED");

    // Genre du code.
    let (s, b) = assister(
        &c,
        avec(achat(&c, "2025-03-10", "100"), "vatCodeId", json!(v)),
    )
    .await;
    refus(s, &b, "VAT_ASSISTANT_CODE_KIND_MISMATCH");
    assert!(message(&b).contains("achat"), "{b}");

    // Code sans catégorie et TVA facturée.
    let x = code_vente_exoneree(&pool, c.cid()).await;
    let (s, b) = assister(
        &c,
        avec(
            avec(vente(&c, "2025-03-10", "100"), "vatCodeId", json!(x)),
            "invoicedVat",
            json!("1"),
        ),
    )
    .await;
    refus(s, &b, "VAT_ASSISTANT_NO_TAX_LINE");
    assert_eq!(
        b["error"]["details"],
        json!({ "reason": "no_rate_category" })
    );

    // Mode brut, TVA ≥ TTC.
    let (s, b) = assister(
        &c,
        avec(
            avec(achat(&c, "2026-03-10", "10"), "vatCodeId", json!(a)),
            "invoicedVat",
            json!("10"),
        ),
    )
    .await;
    refus(s, &b, "VAT_ASSISTANT_VAT_NOT_BELOW_GROSS");

    // Compte de TVA désigné de mauvais rôle, puis non désigné.
    let corps = avec(achat(&c, "2025-03-10", "100"), "vatCodeId", json!(a));
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(c.immobilisation)
    .bind(c.cid())
    .execute(&pool)
    .await
    .unwrap();
    let (s, b) = assister(&c, corps.clone()).await;
    refus(s, &b, "VAT_ASSISTANT_TAX_ACCOUNT_MISSING");
    assert_eq!(b["error"]["details"], json!({ "reason": "wrong_role" }));
    assert!(message(&b).contains("impôt préalable"), "{b}");
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = NULL, \
         default_vat_recoverable_account_id = NULL WHERE company_id = ?",
    )
    .bind(c.cid())
    .execute(&pool)
    .await
    .unwrap();
    let (s, b) = assister(&c, corps).await;
    refus(s, &b, "VAT_ASSISTANT_TAX_ACCOUNT_MISSING");
    assert_eq!(b["error"]["details"], json!({ "reason": "not_configured" }));
    let (s, b) = assister(
        &c,
        avec(vente(&c, "2025-03-10", "100"), "vatCodeId", json!(v)),
    )
    .await;
    refus(s, &b, "VAT_ASSISTANT_TAX_ACCOUNT_MISSING");
    assert!(message(&b).contains("TVA due"), "{b}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_compte_de_tva_pris_pour_une_ligne(pool: MySqlPool) {
    let c = setup(&pool).await;
    // Quel que soit le statut de la date (ici, hors inscription).
    for (cle, champ) in [
        ("accountId", "accountId"),
        ("counterpartyAccountId", "counterpartyAccountId"),
    ] {
        let corps = avec(
            achat(&c, "2020-03-10", "100"),
            cle,
            json!(c.impot_prealable),
        );
        let (s, b) = assister(&c, corps).await;
        refus(s, &b, "VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE");
        assert_eq!(b["error"]["details"], json!({ "field": champ }), "{b}");
    }
    // Désigné de mauvais rôle : refusé de même.
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(c.immobilisation)
    .bind(c.cid())
    .execute(&pool)
    .await
    .unwrap();
    let corps = avec(
        achat(&c, "2020-03-10", "100"),
        "accountId",
        json!(c.immobilisation),
    );
    let (s, b) = assister(&c, corps).await;
    refus(s, &b, "VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_de_81_4b_atteignables_sans_rang(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::Effective, false)]).await;
    // Rang 2 : un code saisi inactif.
    let inactif = code_propre(
        &pool,
        c.cid(),
        "OFF",
        "purchase",
        Some("normal"),
        "100",
        false,
    )
    .await;
    let (s, b) = assister(
        &c,
        avec(achat(&c, "2026-03-10", "100"), "vatCodeId", json!(inactif)),
    )
    .await;
    refus(s, &b, "VAT_CODE_INACTIVE");
    assert_eq!(
        b["error"]["details"],
        json!({ "line": 1, "part": "base" }),
        "{b}"
    );
    sans_rang(&b);
    // Rang 7 : le compte principal d'un achat est un compte de TVA due.
    let a = code_achat(&pool, c.cid()).await;
    let corps = avec(
        avec(
            achat(&c, "2026-03-10", "100"),
            "accountId",
            json!(c.tva_due),
        ),
        "vatCodeId",
        json!(a),
    );
    let (s, b) = assister(&c, corps).await;
    refus(s, &b, "VAT_BASE_LINE_ON_VAT_ACCOUNT");
    assert_eq!(b["error"]["details"]["part"], "base", "{b}");
    sans_rang(&b);
    // (Les rangs 3 et 4 : `hors_assujettissement` et `tdfn_sans_ligne_de_tva`.)
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_societe_sans_reglages_de_facturation(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::Effective, false)]).await;
    sqlx::query("DELETE FROM company_invoice_settings WHERE company_id = ?")
        .bind(c.cid())
        .execute(&pool)
        .await
        .unwrap();
    let n = || async {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM company_invoice_settings")
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    let avant = n().await;
    let a = code_achat(&pool, c.cid()).await;
    let (s, b) = assister(
        &c,
        avec(achat(&c, "2026-03-10", "100"), "vatCodeId", json!(a)),
    )
    .await;
    refus(s, &b, "VAT_ASSISTANT_TAX_ACCOUNT_MISSING");
    assert_eq!(b["error"]["details"], json!({ "reason": "not_configured" }));
    // Une vente exonérée passe : le compte de TVA n'est pas jugé.
    let x = code_vente_exoneree(&pool, c.cid()).await;
    propose(
        &c,
        avec(vente(&c, "2026-03-10", "100"), "vatCodeId", json!(x)),
    )
    .await;
    assert_eq!(n().await, avant, "aucune ligne de réglages créée");
}

/// Les messages `-line-*` de l'assistant ne portent pas de rang, dans les quatre
/// locales (C-82-1a-7).
#[test]
fn les_messages_de_ligne_de_l_assistant_n_ont_pas_de_rang() {
    let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("kesh-i18n/locales");
    for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
        let texte = std::fs::read_to_string(racine.join(locale).join("messages.ftl")).unwrap();
        let lignes: Vec<&str> = texte
            .lines()
            .filter(|l| l.starts_with("error-vat-assistant-"))
            .collect();
        assert_eq!(lignes.len(), 20, "{locale} : vingt clés");
        for l in lignes
            .iter()
            .filter(|l| l.starts_with("error-vat-assistant-line-"))
        {
            assert!(!l.contains("$line"), "{locale} : {l}");
        }
    }
}

/// Story 85-8a2 (AC-6, AC-7 (c)) — l'assistant TVA de l'écriture, sans `vatCodeId` :
/// dans une année en TDFN, le défaut « sans impôt préalable » du compte de charge (code du
/// jeu suisse retrouvé par ses attributs : genre `purchase`, suisse, ni catégorie ni
/// chiffre) n'est pas proposé — code et source nuls, lignes sans code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn tdfn_le_code_sans_impot_prealable_n_est_pas_propose(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::NetTaxRate, false)]).await;
    let sansip: i64 = sqlx::query_scalar(
        "SELECT id FROM vat_codes WHERE company_id = ? AND kind = 'purchase' \
         AND rate_category IS NULL AND form_box IS NULL AND jurisdiction = 'CH' \
         ORDER BY id LIMIT 1",
    )
    .bind(c.cid())
    .fetch_one(&pool)
    .await
    .unwrap();
    defaut_du_compte(&pool, c.compte("4000"), Some(sansip)).await;
    let p = propose(&c, achat(&c, "2026-04-01", "54")).await;
    assert_eq!(p["vatCodeId"], Value::Null, "{p}");
    assert_eq!(p["codeSource"], Value::Null, "{p}");
    assert!(
        p["lines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l.get("vat").is_none()),
        "{p}"
    );
}

/// Story 85-8a1 (AC-4, AC-7 b) — l'assistant avec un code d'achat sur un
/// compte de produit : l'aperçu porte `VAT_PURCHASE_CODE_ON_REVENUE` (la ligne
/// de base), l'écriture postée aussi ; jamais un refus. Le même achat sur une
/// charge n'avertit pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s8a1_un_code_d_achat_sur_un_produit_est_signale(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::Effective, false)]).await;
    let a = code_achat(&pool, c.cid()).await;
    let sur_produit = avec(
        avec(
            achat(&c, "2026-03-10", "100"),
            "accountId",
            json!(c.compte("3000")),
        ),
        "vatCodeId",
        json!(a),
    );
    let p = propose(&c, sur_produit).await;
    assert_eq!(
        p["warnings"],
        json!([{ "code": "VAT_PURCHASE_CODE_ON_REVENUE", "line": 1, "group": 1 }]),
        "{p}"
    );
    let e = poster(&c, "2026-03-10", &p, "achat sur un produit").await;
    assert_eq!(e["warnings"], p["warnings"], "{e}");
    let p = propose(
        &c,
        avec(achat(&c, "2026-03-10", "100"), "vatCodeId", json!(a)),
    )
    .await;
    assert!(p.get("warnings").is_none(), "charge : {p}");
}

// ---------------------------------------------------------------------------
// Story 86-3 (AC-6) — les avertissements de taux net à l'assistant
// ---------------------------------------------------------------------------

/// En TDFN, sans taux net de l'activité du code : `warnings` porte
/// `VAT_NET_RATE_MISSING` ; avec le taux : aucun ; en effective : aucun.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s86_3_taux_net_manquant_a_l_assistant(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(
        &pool,
        c.cid(),
        &[
            annee(2025, VatMethod::Effective, false),
            annee(2026, VatMethod::NetTaxRate, false),
        ],
    )
    .await;
    let v = code_vente_tdfn(&pool, c.cid()).await;
    let a = activite_du_code(&pool, v).await;
    let corps = avec(vente(&c, "2026-04-01", "108.10"), "vatCodeId", json!(v));
    let p = propose(&c, corps.clone()).await;
    assert_eq!(
        p["warnings"],
        json!([{ "code": "VAT_NET_RATE_MISSING", "line": 2, "group": 1,
                 "activityId": a, "year": 2026 }]),
        "{p}"
    );
    sqlx::query(
        "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate, own_rate) \
         VALUES (?, ?, 2026, 'net_tax_rate', 6.20, TRUE)",
    )
    .bind(c.cid())
    .bind(a)
    .execute(&pool)
    .await
    .unwrap();
    let p = propose(&c, corps).await;
    assert!(p.get("warnings").is_none(), "{p}");
    // En effective : un code d'achat valide, aucun avertissement de taux net.
    let ach = code_achat(&pool, c.cid()).await;
    let p = propose(
        &c,
        avec(achat(&c, "2025-04-01", "108.10"), "vatCodeId", json!(ach)),
    )
    .await;
    assert!(!p.to_string().contains("VAT_NET_RATE"), "effective : {p}");
}

/// Story 86-9 (R-10, revue P1 M1) — en TDFN, l'assistant accepte un code de vente
/// saisi au chiffre fixe 235, sans activité (règle 2 de `proposer_lignes`) ; son
/// aperçu porte, comme la saisie, `VAT_LINE_NOT_SERVED_BY_METHOD` sur la ligne de
/// base (le formulaire ne la compte pas), jamais un refus ; l'écriture postée le
/// porte de même. Une vente d'activité n'en reçoit aucun.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn tdfn_un_code_au_235_sans_activite_est_averti_a_l_apercu(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettir(&pool, c.cid(), &[annee(2026, VatMethod::NetTaxRate, false)]).await;
    let dim: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, 'DIMX', 'Diminutions fictives', 'sale', 235, 'normal', TRUE, TRUE, FALSE) \
         RETURNING id",
    )
    .bind(c.cid())
    .fetch_one(&pool)
    .await
    .unwrap();
    let p = propose(
        &c,
        avec(vente(&c, "2026-04-01", "108.10"), "vatCodeId", json!(dim)),
    )
    .await;
    let rang = lignes(&p)
        .iter()
        .position(|l| l.4 == "base")
        .map(|i| i + 1)
        .unwrap_or_else(|| panic!("aucune ligne de base : {p}"));
    assert_eq!(
        p["warnings"],
        json!([{ "code": "VAT_LINE_NOT_SERVED_BY_METHOD", "line": rang, "group": 1,
                 "year": 2026,
                 "method": "net_tax_rate", "reason": "sale_without_activity",
                 "variant": "reduction" }]),
        "{p}"
    );
    let e = poster(&c, "2026-04-01", &p, "diminution TDFN").await;
    assert_eq!(e["warnings"], p["warnings"], "{e}");
    // Sonde : la vente d'activité de la même année, sans cet avertissement.
    let v = code_vente_tdfn(&pool, c.cid()).await;
    let p = propose(
        &c,
        avec(vente(&c, "2026-04-01", "108.10"), "vatCodeId", json!(v)),
    )
    .await;
    assert!(
        !p.to_string().contains("VAT_LINE_NOT_SERVED_BY_METHOD"),
        "{p}"
    );
}
