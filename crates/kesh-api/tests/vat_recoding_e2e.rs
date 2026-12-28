//! Story 82-3b — le recodage des lignes sans code TVA, **par HTTP** :
//!
//! - `GET /api/v1/vat-recoding/lines` (AC-2, AC-3) : rôles et clés, paramètres
//!   et refus de forme, borne basse, filtre (période, comptes, comptes par
//!   défaut, compte de TVA, lignes déjà codées), pagination, propositions (défaut,
//!   équivalence, date non assujettie) et raisons sans proposition (reçu, TDFN avec
//!   ligne de TVA, écriture partiellement codée, ligne de TVA à apparier), facture
//!   validée, paire contre-passée, verdicts des gels (exercice clos, postérieur
//!   clos, gel complet, verrou, gel des montants), réévaluation, contrôles à blanc
//!   (refus, avertissements, taux absent), multi-société ;
//! - `POST /api/v1/vat-recoding/apply` (AC-4) : lot `{ accepted, failed }`, refus
//!   d'élément (exercice clos, version, ligne déjà codée, ligne étrangère, borne,
//!   société sans année, verrou (code figé même accusé), gel complet, contrôles de 81-4b, reçu, TDFN),
//!   corrections, groupes, facture validée recodée, paire contre-passée, bornes du
//!   lot, rôles et clés, audit par écriture (acteur de la clé), rien d'écrit pour
//!   un élément refusé, interblocage rejoué.
//!
//! Les codes TVA sont créés par les tests (genre, catégorie, validité par
//! méthode) : aucun code du jeu suisse n'est nommé. Fixtures fictives.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{NaiveDate, TimeDelta};
use common::capture_rejeu::CaptureRejeu;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{ReglageAnnee, VatConsideration, VatPeriodicity};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::{
    ApiKeyScope, LineType, NewApiKey, NewInvoice, NewInvoiceLine, NewUser, Role,
    VatRegistrationFields,
};
use kesh_db::repositories::{api_keys, invoices, journal_entries, users, vat_settings};
use kesh_db::test_fixtures::{
    SeededCompany, mark_onboarding_complete, seed_accounting_company, seed_contact_and_product,
};
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::{MySql, MySqlPool, Transaction};

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";

struct Ctx {
    seeded: SeededCompany,
    base_url: String,
    client: reqwest::Client,
    admin: String,
    /// Compte de TVA due (rôle `VatPayable`).
    tva_due: i64,
}

impl Ctx {
    fn compte(&self, numero: &str) -> i64 {
        self.seeded.accounts[numero]
    }
    fn cid(&self) -> i64 {
        self.seeded.company_id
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

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

async fn compte_tva(pool: &MySqlPool, company_id: i64, numero: &str, typ: &str, role: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, role) \
         VALUES (?, ?, 'Compte de TVA', ?, ?) RETURNING id",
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
    sqlx::query(
        "UPDATE vat_rates SET category = 'normal' \
         WHERE company_id = ? AND label = 'product-vat-normal'",
    )
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .expect("catégorie du taux normal");
    let tva_due = compte_tva(pool, seeded.company_id, "2200", "Liability", "VatPayable").await;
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
    let admin = login(&client, &base_url, "admin", TEST_ADMIN_PASSWORD).await;
    Ctx {
        seeded,
        base_url,
        client,
        admin,
        tva_due,
    }
}

async fn login(client: &reqwest::Client, base_url: &str, user: &str, password: &str) -> String {
    let body: Value = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": user, "password": password }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    body["accessToken"]
        .as_str()
        .unwrap_or_else(|| panic!("jeton de {user} : {body}"))
        .to_string()
}

/// Un utilisateur du rôle donné, connecté par l'API ; rend son jeton.
async fn utilisateur(pool: &MySqlPool, c: &Ctx, nom: &str, role: Role) -> (i64, String) {
    let mdp = format!("{nom}-mot-de-passe");
    let u = users::create(
        pool,
        NewUser {
            username: nom.into(),
            password_hash: hash_password(&mdp).unwrap(),
            role,
            active: true,
            company_id: c.cid(),
            email: None,
        },
    )
    .await
    .unwrap();
    (u.id, login(&c.client, &c.base_url, nom, &mdp).await)
}

/// Une clé d'API de l'utilisateur `user_id`, de la portée donnée ; rend `(id, clé)`.
async fn cle(pool: &MySqlPool, c: &Ctx, user_id: i64, scope: ApiKeyScope) -> (i64, String) {
    let (cle, key_hash) = kesh_api::auth::api_key::generate_pat();
    let mut tx = pool.begin().await.unwrap();
    let id = api_keys::create_in_tx(
        &mut tx,
        NewApiKey {
            company_id: c.cid(),
            created_by_user_id: user_id,
            name: format!("clé {}", scope.as_str()),
            key_hash,
            scope,
            expires_at: None,
        },
    )
    .await
    .unwrap()
    .id;
    tx.commit().await.unwrap();
    (id, cle)
}

async fn envoyer(
    c: &Ctx,
    jeton: &str,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<&Value>,
) -> (u16, Value) {
    let mut req = c
        .client
        .request(methode, format!("{}{chemin}", c.base_url))
        .bearer_auth(jeton);
    if let Some(b) = corps {
        req = req.json(b);
    }
    let resp = req.send().await.unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    let body = if text.is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&text).unwrap_or(Value::String(text))
    };
    (status, body)
}

/// `GET /api/v1/vat-recoding/lines?<requete>` par l'Administrateur.
async fn lire(c: &Ctx, requete: &str) -> (u16, Value) {
    lire_avec(c, &c.admin, requete).await
}

async fn lire_avec(c: &Ctx, jeton: &str, requete: &str) -> (u16, Value) {
    envoyer(
        c,
        jeton,
        reqwest::Method::GET,
        &format!("/api/v1/vat-recoding/lines?{requete}"),
        None,
    )
    .await
}

/// La lecture de l'année 2024 entière, comptes par défaut, `200` exigé.
async fn lire_2024(c: &Ctx) -> Value {
    let (s, b) = lire(c, "from=2024-01-01&to=2024-12-31").await;
    assert_eq!(s, 200, "{b}");
    b
}

async fn appliquer(c: &Ctx, corps: &Value) -> (u16, Value) {
    appliquer_avec(c, &c.admin, corps).await
}

async fn appliquer_avec(c: &Ctx, jeton: &str, corps: &Value) -> (u16, Value) {
    envoyer(
        c,
        jeton,
        reqwest::Method::POST,
        "/api/v1/vat-recoding/apply",
        Some(corps),
    )
    .await
}

fn code_erreur(b: &Value) -> &str {
    b["error"]["code"].as_str().unwrap_or("")
}

/// Un code TVA de la société : genre, catégorie, validité (effective, TDFN,
/// forfaitaire) ; rend son identifiant.
async fn code(
    pool: &MySqlPool,
    c: &Ctx,
    nom: &str,
    kind: &str,
    categorie: Option<&str>,
    (eff, tdfn, forfait): (bool, bool, bool),
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, deductible_pct) \
         VALUES (?, ?, 'Libellé', ?, ?, ?, ?, ?, 100) RETURNING id",
    )
    .bind(c.cid())
    .bind(nom)
    .bind(kind)
    .bind(categorie)
    .bind(eff)
    .bind(tdfn)
    .bind(forfait)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Un code de vente imposable, valide en effective seulement.
async fn vente_effective(pool: &MySqlPool, c: &Ctx) -> i64 {
    code(pool, c, "VE", "sale", Some("normal"), (true, false, false)).await
}

/// Un code hors champ, valide pour les trois méthodes.
async fn hors_champ(pool: &MySqlPool, c: &Ctx) -> i64 {
    code(pool, c, "HC", "outside", None, (true, true, true)).await
}

async fn poser_defaut(pool: &MySqlPool, account_id: i64, code: i64) {
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(code)
        .bind(account_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Un code de vente imposable valide en effective, **créé par l'API des codes
/// TVA** (`POST /api/v1/vat-codes`, 81-1a) avec son équivalence `method` →
/// `equivalent` (revue de code P1, L-2 : la proposition lit l'équivalence que
/// l'API écrit) ; rend son identifiant.
async fn vente_effective_avec_equivalence(c: &Ctx, method: &str, equivalent: i64) -> i64 {
    let corps = json!({
        "code": "VE",
        "label": "Vente imposable",
        "kind": "sale",
        "formBox": null,
        "rateCategory": "normal",
        "methods": ["effective"],
        "equivalences": [{ "method": method, "equivalentCodeId": equivalent }],
    });
    let (s, b) = envoyer(
        c,
        &c.admin,
        reqwest::Method::POST,
        "/api/v1/vat-codes",
        Some(&corps),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(
        b["equivalences"],
        json!([{ "method": method, "equivalentCodeId": equivalent }])
    );
    b["id"].as_i64().unwrap()
}

/// Inscrit la société de `du` (en cours) et règle les années données.
async fn inscrire(
    pool: &MySqlPool,
    c: &Ctx,
    du: NaiveDate,
    annees: &[(i32, VatMethod, VatConsideration)],
) {
    let mut tx = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut tx,
        c.cid(),
        &VatRegistrationFields {
            registered_from: du,
            registered_to: None,
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    for (year, method, consideration) in annees {
        let periodicity = if *method == VatMethod::Effective {
            VatPeriodicity::Quarterly
        } else {
            VatPeriodicity::HalfYearly
        };
        vat_settings::create_year_in_tx(
            &mut tx,
            c.cid(),
            &ReglageAnnee {
                year: *year,
                method: *method,
                periodicity,
                consideration: *consideration,
                received_authorized_on: (*consideration == VatConsideration::Received)
                    .then(|| d(2020, 12, 1)),
                afc_reference: (*consideration == VatConsideration::Received)
                    .then(|| "AFC-1".to_string()),
                prices_include_vat: false,
                round_payable_to_5ct: false,
            },
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
}

/// Assujettie dès 2021, 2024 réglée à la méthode donnée (convenu).
async fn assujettie_2024(pool: &MySqlPool, c: &Ctx, methode: VatMethod) {
    inscrire(
        pool,
        c,
        d(2021, 1, 1),
        &[(2024, methode, VatConsideration::Agreed)],
    )
    .await;
}

/// Une écriture saisie par l'API ; rend `(id, version, [ids des lignes])`.
async fn ecrire(c: &Ctx, date: &str, lignes: &[(i64, &str, &str)]) -> (i64, i64, Vec<i64>) {
    let (s, e) = envoyer(
        c,
        &c.admin,
        reqwest::Method::POST,
        "/api/v1/journal-entries",
        Some(&json!({
            "entryDate": date, "journal": "OD", "description": "Écriture à recoder",
            "lines": lignes.iter().map(|(a, dt, ct)| json!({
                "accountId": a, "debit": dt, "credit": ct
            })).collect::<Vec<_>>(),
        })),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    ids(&e)
}

fn ids(e: &Value) -> (i64, i64, Vec<i64>) {
    (
        e["id"].as_i64().unwrap(),
        e["version"].as_i64().unwrap(),
        e["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["id"].as_i64().unwrap())
            .collect(),
    )
}

/// Une vente sans TVA : banque au débit, produit (3000) au crédit.
async fn vente_simple(c: &Ctx, date: &str) -> (i64, i64, Vec<i64>) {
    ecrire(
        c,
        date,
        &[
            (c.compte("1100"), "100.00", "0"),
            (c.compte("3000"), "0", "100.00"),
        ],
    )
    .await
}

/// Une vente avec une ligne de TVA due **sans code** : 108.10 = 100 + 8.10.
async fn vente_avec_tva(c: &Ctx, date: &str) -> (i64, i64, Vec<i64>) {
    ecrire(
        c,
        date,
        &[
            (c.compte("1100"), "108.10", "0"),
            (c.compte("3000"), "0", "100.00"),
            (c.tva_due, "0", "8.10"),
        ],
    )
    .await
}

fn ecriture(page: &Value, id: i64) -> &Value {
    page["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["entryId"] == id)
        .unwrap_or_else(|| panic!("écriture {id} absente : {page}"))
}

fn ligne(e: &Value, line_id: i64) -> &Value {
    e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["lineId"] == line_id)
        .unwrap()
}

fn listees(page: &Value) -> Vec<i64> {
    page["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["entryId"].as_i64().unwrap())
        .collect()
}

fn element(id: i64, version: i64, lignes: &[(i64, i64)]) -> Value {
    json!({
        "entryId": id, "version": version,
        "lines": lignes.iter().map(|(l, c)| json!({ "lineId": l, "vatCodeId": c })).collect::<Vec<_>>(),
    })
}

/// L'état d'une écriture : version, `updated_at`, colonnes de TVA de ses lignes.
async fn etat(
    pool: &MySqlPool,
    id: i64,
) -> (
    i32,
    String,
    Vec<(i64, Option<i64>, Option<String>, Option<i16>)>,
) {
    let (version, maj): (i32, String) = sqlx::query_as(
        "SELECT version, CAST(updated_at AS CHAR) FROM journal_entries WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();
    let lignes = sqlx::query_as(
        "SELECT id, vat_code_id, vat_role, vat_group FROM journal_entry_lines \
         WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap();
    (version, maj, lignes)
}

async fn audits(pool: &MySqlPool, id: i64) -> Vec<(String, Option<i64>)> {
    sqlx::query_as(
        "SELECT actor_type, actor_api_key_id FROM audit_log \
         WHERE action = 'journal_entry.line_attributes_changed' AND entity_id = ? ORDER BY id",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// L'exercice seedé ramené à 2024, et un exercice `annee` au statut voulu.
async fn exercices_annuels(pool: &MySqlPool, c: &Ctx) {
    sqlx::query(
        "UPDATE fiscal_years SET name = 'Exercice 2024', start_date = ?, end_date = ? WHERE id = ?",
    )
    .bind(d(2024, 1, 1))
    .bind(d(2024, 12, 31))
    .bind(c.seeded.fiscal_year_id)
    .execute(pool)
    .await
    .unwrap();
}

async fn exercice(pool: &MySqlPool, c: &Ctx, annee: i32, status: &str) -> i64 {
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(c.cid())
    .bind(format!("Exercice {annee}"))
    .bind(d(annee, 1, 1))
    .bind(d(annee, 12, 31))
    .bind(status)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

async fn statut_exercice(pool: &MySqlPool, fy: i64, status: &str) {
    sqlx::query("UPDATE fiscal_years SET status = ? WHERE id = ?")
        .bind(status)
        .bind(fy)
        .execute(pool)
        .await
        .unwrap();
}

async fn verrou_des_livres(pool: &MySqlPool, c: &Ctx, borne: NaiveDate) {
    sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
        .bind(borne)
        .bind(c.cid())
        .execute(pool)
        .await
        .unwrap();
}

async fn geler(
    pool: &MySqlPool,
    account_id: i64,
    full: Option<NaiveDate>,
    amounts: Option<NaiveDate>,
) {
    sqlx::query(
        "UPDATE accounts SET frozen_full_through = ?, frozen_amounts_through = ? WHERE id = ?",
    )
    .bind(full)
    .bind(amounts)
    .bind(account_id)
    .execute(pool)
    .await
    .unwrap();
}

// ===========================================================================
// AC-2 — la lecture
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn roles_et_cles_de_la_lecture(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let (comptable, jeton_c) = utilisateur(&pool, &c, "comptable", Role::Comptable).await;
    let (consultation, jeton_v) = utilisateur(&pool, &c, "consultation", Role::Consultation).await;
    let (_, cle_read) = cle(&pool, &c, comptable, ApiKeyScope::Read).await;
    let (_, cle_v) = cle(&pool, &c, consultation, ApiKeyScope::Read).await;
    let q = "from=2024-01-01&to=2024-12-31";
    assert_eq!(lire_avec(&c, &jeton_c, q).await.0, 200);
    assert_eq!(
        lire_avec(&c, &cle_read, q).await.0,
        200,
        "clé `read` d'un Comptable"
    );
    assert_eq!(lire_avec(&c, &jeton_v, q).await.0, 403, "Consultation");
    // Revue de code P1, L-3 : la clé d'un utilisateur Consultation porte son
    // rôle, refusé comme lui.
    assert_eq!(
        lire_avec(&c, &cle_v, q).await.0,
        403,
        "clé `read` d'un utilisateur Consultation"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_de_forme_de_la_lecture(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let deux_cent_un = (1..=201)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",");
    for (q, nomme) in [
        ("to=2024-12-31".to_string(), "from"),
        ("from=2024-01-01".to_string(), "to"),
        ("from=2024-06-01&to=2024-01-01".to_string(), "to"),
        ("from=2024-01-01&to=2024-12-31&limit=0".to_string(), "limit"),
        (
            "from=2024-01-01&to=2024-12-31&limit=201".to_string(),
            "limit",
        ),
        (
            format!("from=2024-01-01&to=2024-12-31&accountIds={deux_cent_un}"),
            "accountIds",
        ),
        (
            "from=2024-01-01&to=2024-12-31&accountIds=1,x".to_string(),
            "accountIds",
        ),
        (
            "from=2024-01-01&to=2024-12-31&cursor=zz".to_string(),
            "cursor",
        ),
    ] {
        let (s, b) = lire(&c, &q).await;
        assert_eq!(s, 400, "{q} : {b}");
        assert_eq!(code_erreur(&b), "VALIDATION_ERROR", "{q}");
        assert!(
            b["error"]["message"].as_str().unwrap().contains(nomme),
            "{q} : {b}"
        );
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn filtre_par_periode_et_par_comptes(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let v = vente_effective(&pool, &c).await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    let (mars, _, lm) = vente_simple(&c, "2024-03-04").await;
    let (juin, _, _) = vente_simple(&c, "2024-06-10").await;
    let (charge, _, lc) = ecrire(
        &c,
        "2024-03-05",
        &[
            (c.compte("4000"), "40.00", "0"),
            (c.compte("1000"), "0", "40.00"),
        ],
    )
    .await;

    // Comptes par défaut (3000 seul porte un défaut) : la charge n'est pas listée.
    let page = lire_2024(&c).await;
    assert_eq!(listees(&page), vec![mars, juin]);
    assert_eq!(page["firstAssessedYear"], 2024);
    assert_eq!(page["totals"]["linesWithoutCode"], 2);
    let e = ecriture(&page, mars);
    assert_eq!(e["lines"].as_array().unwrap().len(), 2, "toutes les lignes");
    assert_eq!(ligne(e, lm[0])["candidate"], false, "banque hors filtre");
    assert!(ligne(e, lm[0]).get("proposal").is_none());
    let produit = ligne(e, lm[1]);
    assert_eq!(produit["candidate"], true);
    assert_eq!(produit["accountNumber"], "3000");
    assert_eq!(
        produit["proposal"],
        json!({ "vatCodeId": v, "source": "account", "group": 1 })
    );
    assert!(produit.get("vat").is_none(), "omis sans TVA");
    assert_eq!(e["check"]["warnings"][0]["code"], "VAT_AMOUNT_DEVIATION");
    assert_eq!(e["vatAttributes"]["verdict"], "allowed");
    assert_eq!(e["fxRevaluation"], false);

    // Période : mars seul.
    let (s, page) = lire(&c, "from=2024-03-01&to=2024-03-31").await;
    assert_eq!(s, 200);
    assert_eq!(listees(&page), vec![mars]);
    assert_eq!(page["totals"]["linesWithoutCode"], 1);

    // Compte cité sans défaut : listé, sans proposition.
    let (s, page) = lire(
        &c,
        &format!(
            "from=2024-01-01&to=2024-12-31&accountIds={}",
            c.compte("4000")
        ),
    )
    .await;
    assert_eq!(s, 200, "{page}");
    assert_eq!(listees(&page), vec![charge]);
    assert_eq!(
        ligne(ecriture(&page, charge), lc[0])["proposal"],
        json!({ "vatCodeId": null, "reason": "NO_DEFAULT" })
    );
    assert_eq!(ecriture(&page, charge)["check"], json!({ "warnings": [] }));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_de_tva_ou_etranger_refuse_et_lignes_codees_absentes(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let v = vente_effective(&pool, &c).await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    let (s, b) = lire(
        &c,
        &format!("from=2024-01-01&to=2024-12-31&accountIds={}", c.tva_due),
    )
    .await;
    assert_eq!(s, 400, "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("accountIds")
    );
    let autre = ecriture_d_une_autre_societe(&pool).await;
    let (s, b) = lire(
        &c,
        &format!("from=2024-01-01&to=2024-12-31&accountIds={}", autre.1),
    )
    .await;
    assert_eq!(s, 400, "{b}");

    // Une écriture entièrement codée n'est pas listée ; la ligne de TVA
    // n'est jamais candidate.
    let (id, version, l) = vente_simple(&c, "2024-04-01").await;
    let (s, b) = appliquer(
        &c,
        &json!({ "entries": [element(id, version, &[(l[1], v)])] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    let page = lire_2024(&c).await;
    assert!(listees(&page).is_empty(), "{page}");
    let (tva, _, lt) = vente_avec_tva(&c, "2024-04-02").await;
    let page = lire_2024(&c).await;
    let e = ecriture(&page, tva);
    assert_eq!(
        ligne(e, lt[2])["candidate"],
        false,
        "compte de TVA jamais candidat"
    );
    assert_eq!(page["totals"]["linesWithoutCode"], 1);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn pagination_par_curseur(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let v = vente_effective(&pool, &c).await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    let a = vente_simple(&c, "2024-02-01").await.0;
    // Même date : des montants différents (le doublon probable serait refusé).
    let b = ecrire(
        &c,
        "2024-02-01",
        &[
            (c.compte("1100"), "50.00", "0"),
            (c.compte("3000"), "0", "50.00"),
        ],
    )
    .await
    .0;
    let x = vente_simple(&c, "2024-01-15").await.0;
    let (s, p1) = lire(&c, "from=2024-01-01&to=2024-12-31&limit=2").await;
    assert_eq!(s, 200);
    assert_eq!(listees(&p1), vec![x, a], "par date puis id");
    assert_eq!(p1["totals"]["linesWithoutCode"], 3, "le filtre entier");
    let curseur = p1["nextCursor"].as_str().unwrap();
    let (s, p2) = lire(
        &c,
        &format!("from=2024-01-01&to=2024-12-31&limit=2&cursor={curseur}"),
    )
    .await;
    assert_eq!(s, 200);
    assert_eq!(listees(&p2), vec![b]);
    assert!(p2["nextCursor"].is_null(), "dernière page");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn borne_basse_et_societe_sans_annee(pool: MySqlPool) {
    let c = setup(&pool).await;
    // Sans année réglée : 200 vide.
    let (s, b) = lire(&c, "from=2010-01-01&to=2024-12-31").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b,
        json!({ "firstAssessedYear": null, "totals": { "linesWithoutCode": 0 },
                "entries": [], "nextCursor": null })
    );
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let (s, b) = lire(&c, "from=2023-12-31&to=2024-12-31").await;
    assert_eq!(s, 400, "{b}");
    assert_eq!(code_erreur(&b), "VAT_RECODING_BEFORE_FIRST_YEAR");
    assert_eq!(b["error"]["details"], json!({ "firstAssessedYear": 2024 }));
    assert!(
        b["error"]["message"].as_str().unwrap().contains("2024"),
        "{b}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposition_par_equivalence_en_tdfn(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::NetTaxRate).await;
    let tdfn = code(
        &pool,
        &c,
        "VT",
        "sale",
        Some("normal"),
        (false, true, false),
    )
    .await;
    // Story 86-3 (AC-3b) : en TDFN, seule une vente portant une activité est proposée.
    doter_d_une_activite(&pool, &c, tdfn).await;
    let v = vente_effective_avec_equivalence(&c, "net_tax_rate", tdfn).await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    let (id, _, l) = vente_simple(&c, "2024-05-01").await;
    let page = lire_2024(&c).await;
    let e = ecriture(&page, id);
    assert_eq!(
        ligne(e, l[1])["proposal"],
        json!({ "vatCodeId": tdfn, "source": "equivalence", "group": 1 })
    );
    assert_eq!(
        e["check"],
        json!({ "warnings": [] }),
        "TDFN : aucune ligne de TVA attendue"
    );
    // La même année en TDFN, écriture à ligne de TVA : aucune proposition.
    let (t, _, lt) = vente_avec_tva(&c, "2024-05-02").await;
    let page = lire_2024(&c).await;
    assert_eq!(
        ligne(ecriture(&page, t), lt[1])["proposal"],
        json!({ "vatCodeId": null, "reason": "NET_RATE_VAT_LINE" })
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn date_non_assujettie_et_annee_en_recu(pool: MySqlPool) {
    let c = setup(&pool).await;
    inscrire(
        &pool,
        &c,
        d(2024, 7, 1),
        &[
            (2024, VatMethod::Effective, VatConsideration::Agreed),
            (2025, VatMethod::Effective, VatConsideration::Received),
        ],
    )
    .await;
    let v = vente_effective(&pool, &c).await;
    let hc = hors_champ(&pool, &c).await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    poser_defaut(&pool, c.compte("4000"), hc).await;
    let (mars, _, lm) = vente_simple(&c, "2024-03-01").await;
    let (charge, _, lc) = ecrire(
        &c,
        "2024-03-02",
        &[
            (c.compte("4000"), "10.00", "0"),
            (c.compte("1000"), "0", "10.00"),
        ],
    )
    .await;
    let page = lire_2024(&c).await;
    assert_eq!(
        ligne(ecriture(&page, mars), lm[1])["proposal"],
        json!({ "vatCodeId": null, "reason": "NOT_ASSESSED" })
    );
    assert_eq!(
        ligne(ecriture(&page, charge), lc[0])["proposal"]["vatCodeId"],
        hc,
        "hors champ proposé hors assujettissement"
    );
    // 2025 en reçu : listée, aucune proposition.
    let (recu, _, lr) = vente_simple(&c, "2025-02-01").await;
    let (s, page) = lire(&c, "from=2025-01-01&to=2025-12-31").await;
    assert_eq!(s, 200, "{page}");
    assert_eq!(
        ligne(ecriture(&page, recu), lr[1])["proposal"],
        json!({ "vatCodeId": null, "reason": "RECEIVED_MODE" })
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_partiellement_codee_et_ligne_de_tva_a_apparier(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let v = vente_effective(&pool, &c).await;
    let charge = code(
        &pool,
        &c,
        "AC",
        "purchase",
        Some("normal"),
        (true, true, true),
    )
    .await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    poser_defaut(&pool, c.compte("4000"), charge).await;
    // Partiellement codée : la ligne 4000 codée, la ligne 3000 non.
    let (p, pv, lp) = ecrire(
        &c,
        "2024-03-01",
        &[
            (c.compte("4000"), "60.00", "0"),
            (c.compte("3000"), "0", "40.00"),
            (c.compte("1000"), "0", "20.00"),
        ],
    )
    .await;
    let (s, b) = appliquer(
        &c,
        &json!({ "entries": [element(p, pv, &[(lp[0], charge)])] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let page = lire_2024(&c).await;
    assert_eq!(
        ligne(ecriture(&page, p), lp[1])["proposal"],
        json!({ "vatCodeId": null, "reason": "ENTRY_PARTLY_CODED" })
    );
    let codee = ligne(ecriture(&page, p), lp[0]);
    assert_eq!(
        codee["vat"]["codeId"], charge,
        "forme de JournalEntryLineResponse"
    );
    assert_eq!(codee["candidate"], false);
    // Ligne de TVA sans code.
    let (t, _, lt) = vente_avec_tva(&c, "2024-03-02").await;
    let page = lire_2024(&c).await;
    assert_eq!(
        ligne(ecriture(&page, t), lt[1])["proposal"],
        json!({ "vatCodeId": null, "reason": "VAT_LINE_TO_PAIR" })
    );
}

/// Une facture client validée (taux 0, sans ligne de TVA) ; rend l'identifiant
/// de son écriture.
async fn facture_validee(pool: &MySqlPool, c: &Ctx, date: NaiveDate) -> i64 {
    let (contact, _) = seed_contact_and_product(pool, c.cid()).await.unwrap();
    let (inv, _) = invoices::create(
        pool,
        Acteur::utilisateur(c.seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: c.cid(),
            contact_id: contact,
            date,
            due_date: None,
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: LineType::Priced,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: dec!(250.00),
                vat_rate: dec!(0),
            }],
        },
    )
    .await
    .expect("facture");
    // Story 85-4a : la vente non codée d'avant l'Epic 85, validée sans codes.
    common::tva::valider_sans_codes(pool, c.cid(), inv.id, c.seeded.admin_user_id)
        .await
        .journal_entry
        .entry
        .id
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_validee_listee_puis_recodee(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let v = vente_effective(&pool, &c).await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    let id = facture_validee(&pool, &c, d(2024, 6, 15)).await;
    let page = lire_2024(&c).await;
    let e = ecriture(&page, id);
    let produit = e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["accountNumber"] == "3000")
        .unwrap();
    assert_eq!(produit["candidate"], true);
    assert_eq!(produit["proposal"]["vatCodeId"], v);
    let line_id = produit["lineId"].as_i64().unwrap();
    let montants = |pool: MySqlPool| async move {
        sqlx::query_as::<_, (i64, String, String, Option<i64>)>(
            "SELECT id, CAST(debit AS CHAR), CAST(credit AS CHAR), lettering_key \
             FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
        )
        .bind(id)
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    let avant = montants(pool.clone()).await;
    let (s, b) = appliquer(
        &c,
        &json!({ "entries": [element(id, e["version"].as_i64().unwrap(), &[(line_id, v)])] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"], json!([]), "{b}");
    assert_eq!(
        montants(pool.clone()).await,
        avant,
        "montants, lettrage, identifiants inchangés"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paire_contre_passee_nommee_et_recodee_ensemble(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let v = vente_effective(&pool, &c).await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    let (id, _, _) = vente_simple(&c, "2024-03-02").await;
    let inverse = journal_entries::reverse(
        &pool,
        c.cid(),
        id,
        Acteur::utilisateur(c.seeded.admin_user_id),
        d(2024, 3, 5),
    )
    .await
    .expect("contre-passation");
    let page = lire_2024(&c).await;
    let e = ecriture(&page, id);
    let r = ecriture(&page, inverse.entry.id);
    assert_eq!(e["reversedByEntryId"], inverse.entry.id);
    assert_eq!(e["reversedByEntryNumber"], inverse.entry.entry_number);
    assert_eq!(r["reversesEntryId"], id);
    assert!(r["reversesEntryNumber"].as_i64().is_some());
    let el = |x: &Value| {
        let l = x["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["candidate"] == true)
            .unwrap()["lineId"]
            .as_i64()
            .unwrap();
        element(
            x["entryId"].as_i64().unwrap(),
            x["version"].as_i64().unwrap(),
            &[(l, v)],
        )
    };
    let (s, b) = appliquer(&c, &json!({ "entries": [el(e), el(r)] })).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 2, "{b}");
}

/// Une autre société, son compte 3000 et une écriture de 2024 sur lui (ligne
/// sans code) ; rend `(société, compte 3000, écriture)`.
async fn ecriture_d_une_autre_societe(pool: &MySqlPool) -> (i64, i64, i64) {
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let exercice: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice', '2024-01-01', '2024-12-31', 'Open') RETURNING id",
    )
    .bind(autre)
    .fetch_one(pool)
    .await
    .unwrap();
    let mut comptes = Vec::new();
    for (numero, typ) in [("1000", "Asset"), ("3000", "Revenue")] {
        comptes.push(
            sqlx::query_scalar::<_, i64>(
                "INSERT INTO accounts (company_id, number, name, account_type) \
                 VALUES (?, ?, 'Compte', ?) RETURNING id",
            )
            .bind(autre)
            .bind(numero)
            .bind(typ)
            .fetch_one(pool)
            .await
            .unwrap(),
        );
    }
    let admin: i64 = sqlx::query_scalar("SELECT id FROM users ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    let ligne =
        |account_id: i64, debit: &str, credit: &str| kesh_db::entities::NewJournalEntryLine {
            account_id,
            debit: debit.parse().unwrap(),
            credit: credit.parse().unwrap(),
            project_id: None,
            foreign: None,
            vat: None,
        };
    let id = journal_entries::create(
        pool,
        exercice,
        Acteur::utilisateur(admin),
        kesh_db::entities::NewJournalEntry {
            company_id: autre,
            entry_date: d(2024, 3, 2),
            journal: kesh_db::entities::journal_entry::Journal::OD,
            description: "Étrangère".into(),
            project_id: None,
            lines: vec![ligne(comptes[0], "10", "0"), ligne(comptes[1], "0", "10")],
        },
    )
    .await
    .expect("écriture d'une autre société")
    .entry
    .id;
    (autre, comptes[1], id)
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn verdicts_des_gels_et_reevaluation(pool: MySqlPool) {
    let c = setup(&pool).await;
    inscrire(
        &pool,
        &c,
        d(2021, 1, 1),
        &[
            (2023, VatMethod::Effective, VatConsideration::Agreed),
            (2024, VatMethod::Effective, VatConsideration::Agreed),
        ],
    )
    .await;
    exercices_annuels(&pool, &c).await;
    let fy23 = exercice(&pool, &c, 2023, "Open").await;
    let hc = hors_champ(&pool, &c).await;
    poser_defaut(&pool, c.compte("3000"), hc).await;
    let (clos, _, _) = vente_simple(&c, "2023-06-01").await;
    statut_exercice(&pool, fy23, "Closed").await;
    let (verrou, _, _) = vente_simple(&c, "2024-01-10").await;
    let (gel_complet, _, _) = ecrire(
        &c,
        "2024-02-10",
        &[
            (c.compte("1000"), "5.00", "0"),
            (c.compte("3000"), "0", "5.00"),
        ],
    )
    .await;
    let (montants, _, _) = vente_simple(&c, "2024-05-10").await;
    let (reeval, _, lr) = vente_simple(&c, "2024-06-10").await;
    sqlx::query(
        "UPDATE journal_entry_lines SET amount_currency = 0, exchange_rate = 1, \
         rate_source = 'revaluation' WHERE id = ?",
    )
    .bind(lr[0])
    .execute(&pool)
    .await
    .unwrap();
    verrou_des_livres(&pool, &c, d(2024, 1, 31)).await;
    geler(&pool, c.compte("1000"), Some(d(2024, 3, 31)), None).await;
    geler(&pool, c.compte("1100"), None, Some(d(2024, 5, 31))).await;
    let (s, page) = lire(&c, "from=2023-01-01&to=2024-12-31").await;
    assert_eq!(s, 200, "{page}");
    let verdict = |id| ecriture(&page, id)["vatAttributes"].clone();
    assert_eq!(verdict(clos)["verdict"], "refused");
    assert_eq!(verdict(clos)["cause"]["code"], "FISCAL_YEAR_CLOSED");
    assert_eq!(ecriture(&page, clos)["check"], json!({ "warnings": [] }));
    // Verrou de période : le code TVA est figé (décision du mainteneur,
    // Epic 84), refusé et non acquittable.
    assert_eq!(verdict(verrou)["verdict"], "refused");
    assert_eq!(verdict(verrou)["cause"]["code"], "PERIOD_LOCKED");
    assert_eq!(verdict(gel_complet)["verdict"], "refused");
    assert_eq!(verdict(montants)["verdict"], "allowed", "gel des montants");
    let r = ecriture(&page, reeval);
    assert_eq!(r["fxRevaluation"], true);
    assert_eq!(r["check"], json!({ "warnings": [] }));

    // Exercice postérieur clos.
    let fy25 = exercice(&pool, &c, 2025, "Closed").await;
    let (s, page) = lire(&c, "from=2024-01-01&to=2024-12-31").await;
    assert_eq!(s, 200, "{page}");
    assert_eq!(
        ecriture(&page, montants)["vatAttributes"]["cause"]["code"],
        "LATER_FISCAL_YEAR_CLOSED"
    );
    statut_exercice(&pool, fy25, "Open").await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn controles_a_blanc(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    // Un défaut de vente sur un compte de charge : refus à blanc au débit.
    let v = vente_effective(&pool, &c).await;
    poser_defaut(&pool, c.compte("4000"), v).await;
    let (charge, _, _) = ecrire(
        &c,
        "2024-03-01",
        &[
            (c.compte("4000"), "10.00", "0"),
            (c.compte("1000"), "0", "10.00"),
        ],
    )
    .await;
    // Une catégorie sans taux à la date.
    let sans_taux = code(
        &pool,
        &c,
        "ST",
        "sale",
        Some("inexistante"),
        (true, true, true),
    )
    .await;
    poser_defaut(&pool, c.compte("3000"), sans_taux).await;
    let (vente, _, _) = vente_simple(&c, "2024-03-02").await;
    let page = lire_2024(&c).await;
    assert_eq!(
        ecriture(&page, charge)["check"],
        json!({ "refusal": { "code": "VAT_SALE_CODE_ON_EXPENSE_DEBIT", "line": 1, "group": null } })
    );
    assert_eq!(
        ecriture(&page, vente)["check"]["warnings"][0]["code"],
        "VAT_RATE_MISSING_AT_DATE"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn multi_societe_en_lecture(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let v = vente_effective(&pool, &c).await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    let (_, compte_autre, _) = ecriture_d_une_autre_societe(&pool).await;
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(v)
        .bind(compte_autre)
        .execute(&pool)
        .await
        .unwrap();
    let page = lire_2024(&c).await;
    assert!(listees(&page).is_empty());
    assert_eq!(page["totals"]["linesWithoutCode"], 0);
}

// ===========================================================================
// AC-4 — l'application
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_de_trois_dont_un_exercice_clos(pool: MySqlPool) {
    let c = setup(&pool).await;
    inscrire(
        &pool,
        &c,
        d(2021, 1, 1),
        &[
            (2023, VatMethod::Effective, VatConsideration::Agreed),
            (2024, VatMethod::Effective, VatConsideration::Agreed),
        ],
    )
    .await;
    exercices_annuels(&pool, &c).await;
    let fy23 = exercice(&pool, &c, 2023, "Open").await;
    let hc = hors_champ(&pool, &c).await;
    let (a, av, la) = vente_simple(&c, "2024-02-01").await;
    let (b, bv, lb) = vente_simple(&c, "2023-06-01").await;
    let (x, xv, lx) = vente_simple(&c, "2024-03-01").await;
    statut_exercice(&pool, fy23, "Closed").await;
    let avant_b = etat(&pool, b).await;
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [
            element(x, xv, &[(lx[1], hc)]),
            element(b, bv, &[(lb[1], hc)]),
            element(a, av, &[(la[1], hc)]),
        ]}),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    let acceptees: Vec<i64> = r["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["entryId"].as_i64().unwrap())
        .collect();
    let mut attendues = vec![a, x];
    attendues.sort_unstable();
    assert_eq!(acceptees, attendues, "par entryId croissant");
    assert_eq!(
        r["accepted"][0]["lines"],
        json!([{ "lineId": la[1], "vatCodeId": hc, "group": 1 }])
    );
    assert_eq!(r["accepted"][0]["version"], av + 1);
    assert!(
        r["accepted"][0].get("warnings").is_none(),
        "omis quand vide"
    );
    assert_eq!(
        r["failed"],
        json!([{ "entryId": b, "errorCode": "FISCAL_YEAR_CLOSED", "details": null }])
    );
    assert_eq!(
        etat(&pool, b).await,
        avant_b,
        "rien d'écrit pour l'élément refusé"
    );
    assert!(audits(&pool, b).await.is_empty());
    assert_eq!(audits(&pool, a).await, vec![("user".to_string(), None)]);
    let (_, _, lignes) = etat(&pool, a).await;
    assert_eq!(lignes[1].1, Some(hc));
    assert_eq!(lignes[1].2.as_deref(), Some("base"));
    assert_eq!(lignes[1].3, Some(1));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_d_element_du_lot(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let hc = hors_champ(&pool, &c).await;
    let v = vente_effective(&pool, &c).await;
    // Version périmée.
    let (p, pv, lp) = vente_simple(&c, "2024-02-01").await;
    // Ligne déjà codée.
    let (q, qv, lq) = vente_simple(&c, "2024-02-02").await;
    let (_, b) = appliquer(&c, &json!({ "entries": [element(q, qv, &[(lq[1], hc)])] })).await;
    assert_eq!(b["failed"], json!([]), "{b}");
    // Ligne d'une autre écriture.
    let (r, rv, _) = vente_simple(&c, "2024-02-03").await;
    // Avant la borne.
    let (t, tv, lt) = vente_simple(&c, "2023-06-01").await;
    // Code d'une autre société.
    let (u, uv, lu) = vente_simple(&c, "2024-02-04").await;
    let (autre, _, etrangere) = ecriture_d_une_autre_societe(&pool).await;
    let ligne_etrangere: i64 =
        sqlx::query_scalar("SELECT id FROM journal_entry_lines WHERE entry_id = ? LIMIT 1")
            .bind(etrangere)
            .fetch_one(&pool)
            .await
            .unwrap();
    let etranger: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, valid_effective, valid_net_tax_rate, \
         valid_flat_rate, deductible_pct) VALUES (?, 'X', 'Autre', 'outside', TRUE, TRUE, TRUE, 100) \
         RETURNING id",
    )
    .bind(autre)
    .fetch_one(&pool)
    .await
    .unwrap();
    // Code de vente au débit d'une charge.
    let (w, wv, lw) = ecrire(
        &c,
        "2024-02-05",
        &[
            (c.compte("4000"), "10.00", "0"),
            (c.compte("1000"), "0", "10.00"),
        ],
    )
    .await;
    let (s, rep) = appliquer(
        &c,
        &json!({ "entries": [
            element(p, pv + 7, &[(lp[1], hc)]),
            element(q, qv, &[(lq[1], hc)]),
            element(r, rv, &[(lp[0], hc)]),
            element(t, tv, &[(lt[1], hc)]),
            element(u, uv, &[(lu[1], etranger)]),
            element(w, wv, &[(lw[0], v)]),
            element(999_999, 1, &[(888_888, hc)]),
            element(etrangere, 1, &[(ligne_etrangere, hc)]),
        ]}),
    )
    .await;
    assert_eq!(s, 200, "{rep}");
    assert_eq!(rep["accepted"], json!([]), "{rep}");
    let par = |id: i64| {
        rep["failed"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["entryId"] == id)
            .cloned()
            .unwrap_or_else(|| panic!("{id} absent de failed : {rep}"))
    };
    assert_eq!(par(p)["errorCode"], "OPTIMISTIC_LOCK_CONFLICT");
    assert_eq!(par(q)["errorCode"], "VAT_RECODING_LINE_ALREADY_CODED");
    assert_eq!(par(q)["details"], json!({ "lineId": lq[1] }));
    assert_eq!(par(r)["errorCode"], "LINE_ATTRIBUTES_UNKNOWN_LINE");
    assert_eq!(par(r)["details"], json!({ "line": 1 }));
    assert_eq!(par(t)["errorCode"], "VAT_RECODING_BEFORE_FIRST_YEAR");
    assert_eq!(par(t)["details"], json!({ "firstAssessedYear": 2024 }));
    assert_eq!(par(u)["errorCode"], "VAT_CODE_NOT_FOUND");
    assert_eq!(par(w)["errorCode"], "VAT_SALE_CODE_ON_EXPENSE_DEBIT");
    assert_eq!(par(w)["details"]["line"], 1);
    assert_eq!(par(999_999)["errorCode"], "NOT_FOUND");
    assert!(par(999_999)["details"].is_null());
    assert_eq!(
        par(etrangere),
        json!({ "entryId": etrangere, "errorCode": "NOT_FOUND", "details": null }),
        "écriture d'une autre société : aucune fuite"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn societe_sans_annee_refuse_chaque_ecriture(pool: MySqlPool) {
    let c = setup(&pool).await;
    let hc = hors_champ(&pool, &c).await;
    let (a, av, la) = vente_simple(&c, "2024-02-01").await;
    let (s, r) = appliquer(&c, &json!({ "entries": [element(a, av, &[(la[1], hc)])] })).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["failed"],
        json!([{ "entryId": a, "errorCode": "VAT_RECODING_BEFORE_FIRST_YEAR",
                 "details": { "firstAssessedYear": null } }])
    );
}

/// Verrou de période (décision du mainteneur, Epic 84) : le code TVA est figé
/// — `PERIOD_LOCKED` pour tout auteur, avec ou sans accusé ; rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn periode_verrouillee_fige_le_code_meme_accuse(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let hc = hors_champ(&pool, &c).await;
    let (a, av, la) = vente_simple(&c, "2024-01-10").await;
    verrou_des_livres(&pool, &c, d(2024, 1, 31)).await;
    let avant = etat(&pool, a).await;
    let corps = |ack: bool| json!({ "entries": [element(a, av, &[(la[1], hc)])], "acknowledgeClosedPeriods": ack });
    let (_, jeton_c) = utilisateur(&pool, &c, "comptable", Role::Comptable).await;
    let (_, cle_admin) = cle(&pool, &c, c.seeded.admin_user_id, ApiKeyScope::ReadWrite).await;
    let attendu = json!([{ "entryId": a, "errorCode": "PERIOD_LOCKED",
        "details": { "lockedThrough": "2024-01-31", "attempted": "2024-01-10" } }]);
    for jeton in [&jeton_c, &cle_admin] {
        let (_, r) = appliquer_avec(&c, jeton, &corps(true)).await;
        assert_eq!(r["failed"], attendu, "{r}");
    }
    for ack in [false, true] {
        let (_, r) = appliquer(&c, &corps(ack)).await;
        assert_eq!(r["failed"], attendu, "accusé {ack} : {r}");
        assert_eq!(r["accepted"], json!([]), "{r}");
    }
    assert_eq!(etat(&pool, a).await, avant, "rien d'écrit");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn gels_de_compte(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let hc = hors_champ(&pool, &c).await;
    let (a, av, la) = vente_simple(&c, "2024-02-01").await;
    let (b, bv, lb) = ecrire(
        &c,
        "2024-02-02",
        &[
            (c.compte("1000"), "5.00", "0"),
            (c.compte("3000"), "0", "5.00"),
        ],
    )
    .await;
    geler(&pool, c.compte("1000"), Some(d(2024, 3, 31)), None).await;
    geler(&pool, c.compte("1100"), None, Some(d(2024, 3, 31))).await;
    let avant = etat(&pool, b).await;
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [element(a, av, &[(la[1], hc)]), element(b, bv, &[(lb[1], hc)])] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["accepted"][0]["entryId"], a, "gel des montants : recodée");
    assert_eq!(r["failed"][0]["entryId"], b);
    assert_eq!(r["failed"][0]["errorCode"], "ACCOUNT_FROZEN");
    assert_eq!(r["failed"][0]["details"]["accountNumber"], "1000");
    assert_eq!(etat(&pool, b).await, avant, "rien d'écrit");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn correction_groupes_et_avertissements(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let v = vente_effective(&pool, &c).await;
    let hc = hors_champ(&pool, &c).await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    // Correction : un autre code que la proposition ; méthode effective,
    // code imposable sur une écriture sans ligne de TVA → avertissement.
    let (a, av, la) = vente_simple(&c, "2024-02-01").await;
    let (_, r) = appliquer(&c, &json!({ "entries": [element(a, av, &[(la[1], v)])] })).await;
    assert_eq!(
        r["accepted"][0]["warnings"][0]["code"], "VAT_AMOUNT_DEVIATION",
        "{r}"
    );
    assert_eq!(r["accepted"][0]["warnings"][0]["found"], "0.00");
    let (b, bv, lb) = vente_simple(&c, "2024-02-02").await;
    let (_, r) = appliquer(&c, &json!({ "entries": [element(b, bv, &[(lb[1], hc)])] })).await;
    assert_eq!(r["accepted"][0]["lines"][0]["vatCodeId"], hc, "{r}");

    // Groupe repris d'une base déjà codée du même code.
    let (x, xv, lx) = ecrire(
        &c,
        "2024-02-03",
        &[
            (c.compte("1100"), "300.00", "0"),
            (c.compte("3000"), "0", "100.00"),
            (c.compte("3000"), "0", "200.00"),
        ],
    )
    .await;
    let (_, r) = appliquer(&c, &json!({ "entries": [element(x, xv, &[(lx[1], hc)])] })).await;
    assert_eq!(r["accepted"][0]["lines"][0]["group"], 1, "{r}");
    let (_, r) = appliquer(
        &c,
        &json!({ "entries": [element(x, xv + 1, &[(lx[2], hc)])] }),
    )
    .await;
    assert_eq!(
        r["accepted"][0]["lines"][0]["group"], 1,
        "groupe de la base repris : {r}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ligne_de_tva_seule_non_rejointe(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let v = vente_effective(&pool, &c).await;
    let (t, tv, lt) = vente_avec_tva(&c, "2024-03-01").await;
    // La ligne de TVA codée seule (base déclarée), par le geste de 82-2a.
    let (s, b) = envoyer(
        &c,
        &c.admin,
        reqwest::Method::PATCH,
        &format!("/api/v1/journal-entries/{t}/line-attributes"),
        Some(&json!({ "version": tv, "lines": [
            { "lineId": lt[2], "vat": { "codeId": v, "role": "tax", "group": 1, "baseAmount": "100.00" } }
        ]})),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [element(t, tv + 1, &[(lt[1], v)])] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["accepted"][0]["lines"][0]["group"], 2,
        "numéro libre, jamais le groupe d'une ligne tax seule : {r}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annee_en_recu_et_tdfn_avec_ligne_de_tva_refusees(pool: MySqlPool) {
    let c = setup(&pool).await;
    inscrire(
        &pool,
        &c,
        d(2021, 1, 1),
        &[
            (2024, VatMethod::Effective, VatConsideration::Received),
            (2025, VatMethod::NetTaxRate, VatConsideration::Agreed),
        ],
    )
    .await;
    let hc = hors_champ(&pool, &c).await;
    let (a, av, la) = vente_simple(&c, "2024-02-01").await;
    let (b, bv, lb) = vente_avec_tva(&c, "2025-02-01").await;
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [element(a, av, &[(la[1], hc)]), element(b, bv, &[(lb[1], hc)])] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["failed"],
        json!([
            { "entryId": a, "errorCode": "VAT_RECODING_RECEIVED_MODE", "details": {} },
            { "entryId": b, "errorCode": "VAT_RECODING_NET_RATE_VAT_LINE",
              "details": { "method": "net_tax_rate" } },
        ])
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_de_forme_du_lot(pool: MySqlPool) {
    let c = setup(&pool).await;
    let el = |i: i64| element(i, 1, &[(i * 10, 1)]);
    let deux_cent_un: Vec<Value> = (1..=201).map(el).collect();
    let mille_un: Vec<Value> = (1..=3)
        .map(|i| {
            let lignes: Vec<(i64, i64)> = (0..if i == 3 { 335 } else { 333 })
                .map(|k| (i * 10_000 + k, 1))
                .collect();
            element(i, 1, &lignes)
        })
        .collect();
    for corps in [
        json!({}),
        json!({ "entries": [] }),
        json!({ "entries": deux_cent_un }),
        json!({ "entries": mille_un }),
        json!({ "entries": [el(1), el(1)] }),
        json!({ "entries": [element(1, 1, &[(5, 1)]), element(2, 1, &[(5, 1)])] }),
        json!({ "entries": [element(1, 1, &[])] }),
        json!({ "entries": [element(0, 1, &[(5, 1)])] }),
        json!({ "entries": [element(-1, 1, &[(5, 1)])] }),
        json!({ "entries": [{ "entryId": 1, "version": 1, "lines": [{ "lineId": 2 }] }] }),
        json!({ "entries": [{ "entryId": "x", "version": 1, "lines": [] }] }),
    ] {
        let (s, b) = appliquer(&c, &corps).await;
        assert_eq!(s, 400, "{corps} : {b}");
        assert_eq!(code_erreur(&b), "VALIDATION_ERROR");
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn roles_et_cles_du_lot_et_audit_par_cle(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let hc = hors_champ(&pool, &c).await;
    let (comptable, _) = utilisateur(&pool, &c, "comptable", Role::Comptable).await;
    let (_, jeton_v) = utilisateur(&pool, &c, "consultation", Role::Consultation).await;
    let (_, cle_read) = cle(&pool, &c, comptable, ApiKeyScope::Read).await;
    let (cle_id, cle_rw) = cle(&pool, &c, comptable, ApiKeyScope::ReadWrite).await;
    let (a, av, la) = vente_simple(&c, "2024-02-01").await;
    let corps = json!({ "entries": [element(a, av, &[(la[1], hc)])] });
    assert_eq!(
        appliquer_avec(&c, &jeton_v, &corps).await.0,
        403,
        "Consultation"
    );
    assert_eq!(
        appliquer_avec(&c, &cle_read, &corps).await.0,
        403,
        "clé read"
    );
    let (s, r) = appliquer_avec(&c, &cle_rw, &corps).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["accepted"][0]["entryId"], a);
    assert_eq!(
        audits(&pool, a).await,
        vec![("api_key".to_string(), Some(cle_id))]
    );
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

/// AC-4 — un interblocage provoqué sur la **deuxième** écriture : le lot est
/// rejoué en entier, aucun `500`, aucune écriture dans `failed`. Le test tient
/// la seconde écriture `FOR UPDATE` ; le lot pose la première, puis l'attend ;
/// le test demande la première → InnoDB annule le lot (plus léger).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let hc = hors_champ(&pool, &c).await;
    let (a, av, la) = vente_simple(&c, "2024-02-01").await;
    let (b, bv, lb) = vente_simple(&c, "2024-02-02").await;
    let (premiere, seconde) = (a.min(b), a.max(b));
    let corps =
        json!({ "entries": [element(a, av, &[(la[1], hc)]), element(b, bv, &[(lb[1], hc)])] });
    let capture = CaptureRejeu::installer();
    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM journal_entries WHERE id = ? FOR UPDATE")
        .bind(seconde)
        .fetch_all(&mut *lourde)
        .await
        .unwrap();
    let (url, admin) = (c.base_url.clone(), c.admin.clone());
    let route = tokio::spawn(async move {
        let resp = reqwest::Client::new()
            .post(format!("{url}/api/v1/vat-recoding/apply"))
            .bearer_auth(admin)
            .json(&corps)
            .send()
            .await
            .unwrap();
        (resp.status().as_u16(), resp.json::<Value>().await.unwrap())
    });
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["FROM journal_entries", "FOR UPDATE"],
            || route.is_finished()
        )
        .await,
        "le lot devait attendre la seconde écriture"
    );
    sqlx::query("SELECT id FROM journal_entries WHERE id = ? FOR UPDATE")
        .bind(premiere)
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
    capture.exiger_un_rejeu("vat_recoding::apply");
}

/// AC-4, T4 — **mesure** de la durée d'un lot plein (200 écritures, 1000 lignes,
/// dont 20 refus de version) contre `innodb_lock_wait_timeout` : la durée et le
/// délai sont écrits sur la sortie, et le lot doit tenir sous le quart du délai.
/// Ignoré par défaut (montage long) ; lancé une fois au développement, chiffre au
/// Dev Agent Record.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
#[ignore = "mesure de T4, lancée à la main"]
async fn mesure_d_un_lot_plein(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let hc = hors_champ(&pool, &c).await;
    let mut entries = Vec::new();
    for i in 0..200u32 {
        let date = format!("2024-{:02}-{:02}", 1 + i % 12, 1 + i % 28);
        let montant = format!("{}.00", 100 + i);
        let (id, version, l) = ecrire(
            &c,
            &date,
            &[
                (c.compte("1100"), &format!("{}.00", 5 * (100 + i)), "0"),
                (c.compte("3000"), "0", &montant),
                (c.compte("3000"), "0", &montant),
                (c.compte("3000"), "0", &montant),
                (c.compte("3000"), "0", &montant),
                (c.compte("3000"), "0", &montant),
            ],
        )
        .await;
        let version = if i % 10 == 0 { version + 1 } else { version };
        let lignes: Vec<(i64, i64)> = l[1..].iter().map(|x| (*x, hc)).collect();
        entries.push(element(id, version, &lignes));
    }
    let delai: (String, String) = sqlx::query_as("SHOW VARIABLES LIKE 'innodb_lock_wait_timeout'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let debut = std::time::Instant::now();
    let (s, r) = appliquer(&c, &json!({ "entries": entries })).await;
    let duree = debut.elapsed();
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["accepted"].as_array().unwrap().len(), 180);
    assert_eq!(r["failed"].as_array().unwrap().len(), 20);
    let delai_s: f64 = delai.1.parse().unwrap();
    eprintln!(
        "MESURE|lot plein 200 écritures / 1000 lignes (20 refus)|{:.3} s|innodb_lock_wait_timeout={} s",
        duree.as_secs_f64(),
        delai.1
    );
    assert!(
        duree.as_secs_f64() < delai_s / 4.0,
        "{duree:?} contre {delai_s} s"
    );
}

/// Story 85-8a2 (AC-6, AC-7 (f), C-8a2-5) — le recodage suit la règle de méthode : une
/// ligne de charge d'une année en TDFN dont le compte a pour défaut le code d'achat « sans
/// impôt préalable » (genre `purchase`, ni catégorie ni chiffre, valable en toutes
/// méthodes) n'est plus proposée à ce code (`DEFAULT_NOT_VALID`) ; dans une année en
/// méthode effective, elle l'est.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_code_sans_impot_prealable_n_est_propose_qu_en_methode_effective(pool: MySqlPool) {
    let c = setup(&pool).await;
    inscrire(
        &pool,
        &c,
        d(2021, 1, 1),
        &[
            (2024, VatMethod::NetTaxRate, VatConsideration::Agreed),
            (2025, VatMethod::Effective, VatConsideration::Agreed),
        ],
    )
    .await;
    let sansip = code(&pool, &c, "SIP", "purchase", None, (true, true, true)).await;
    poser_defaut(&pool, c.compte("4000"), sansip).await;
    let lignes = [
        (c.compte("4000"), "10.00", "0"),
        (c.compte("1000"), "0", "10.00"),
    ];
    let (tdfn, _, lt) = ecrire(&c, "2024-03-02", &lignes).await;
    let page = lire_2024(&c).await;
    assert_eq!(
        ligne(ecriture(&page, tdfn), lt[0])["proposal"],
        json!({ "vatCodeId": null, "reason": "DEFAULT_NOT_VALID" })
    );
    let (eff, _, le) = ecrire(&c, "2025-03-02", &lignes).await;
    let (s, page) = lire(&c, "from=2025-01-01&to=2025-12-31").await;
    assert_eq!(s, 200, "{page}");
    assert_eq!(
        ligne(ecriture(&page, eff), le[0])["proposal"]["vatCodeId"],
        sansip
    );
}

/// Story 85-8a1 (AC-4, AC-7 c) — un code d'achat proposé (défaut du compte) ou
/// choisi pour la ligne d'un produit : la vérification à blanc (`check`) et
/// l'application rendent `VAT_PURCHASE_CODE_ON_REVENUE`, l'audit du geste le
/// retient ; jamais un refus (à côté du rang 8, `controles_a_blanc`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s8a1_un_code_d_achat_sur_un_produit_est_signale(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::Effective).await;
    let achat = code(&pool, &c, "AF", "purchase", None, (true, true, true)).await;
    poser_defaut(&pool, c.compte("3000"), achat).await;
    let (a, av, la) = vente_simple(&c, "2024-03-02").await;
    let page = lire_2024(&c).await;
    let attendu = json!([{ "code": "VAT_PURCHASE_CODE_ON_REVENUE", "line": 2, "group": 1 }]);
    assert_eq!(
        ecriture(&page, a)["check"],
        json!({ "warnings": attendu }),
        "{page}"
    );
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [element(a, av, &[(la[1], achat)])] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["accepted"][0]["warnings"], attendu, "{r}");
    let details: String = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log \
         WHERE action = 'journal_entry.line_attributes_changed' AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(a)
    .fetch_one(&pool)
    .await
    .unwrap();
    let details: Value = serde_json::from_str(&details).unwrap();
    assert_eq!(details["vatWarnings"], attendu, "{details}");
}

// ---------------------------------------------------------------------------
// Story 86-3 (AC-3b, AC-8) — le code d'activité en TDFN
// ---------------------------------------------------------------------------

/// Story 86-3 (AC-3b) — pose une activité (créée par SQL) sur un code monté par
/// SQL : l'état d'un code d'activité, que la route de 86-1b crée de même.
async fn doter_d_une_activite(pool: &MySqlPool, c: &Ctx, code: i64) {
    let a: i64 = sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '12345', 'Conseil') RETURNING id",
    )
    .bind(c.cid())
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query("UPDATE vat_codes SET activity_id = ? WHERE id = ?")
        .bind(a)
        .bind(code)
        .execute(pool)
        .await
        .unwrap();
}

/// AC-8 — en TDFN, le recodage propose le code d'activité, équivalent du défaut
/// du compte (activité et code créés par les routes de 86-1b), et l'application
/// le pose en rôle `base`, sans ligne de TVA. Aucun code de production neuf.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recodage_propose_le_code_d_activite_en_tdfn(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::NetTaxRate).await;
    let (s, b) = envoyer(
        &c,
        &c.admin,
        reqwest::Method::POST,
        "/api/v1/vat-activities",
        Some(&json!({ "activityNumber": "12345", "label": "Conseil" })),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let activite = b["activity"]["id"].as_i64().unwrap();
    let (s, b) = envoyer(
        &c,
        &c.admin,
        reqwest::Method::POST,
        "/api/v1/vat-codes",
        Some(&json!({ "code": "ACT1", "label": "Ventes", "kind": "sale",
                      "rateCategory": "normal", "methods": ["net_tax_rate"],
                      "activityId": activite })),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let act = b["id"].as_i64().unwrap();
    let v = vente_effective_avec_equivalence(&c, "net_tax_rate", act).await;
    poser_defaut(&pool, c.compte("3000"), v).await;
    let (id, version, l) = vente_simple(&c, "2024-05-01").await;
    let page = lire_2024(&c).await;
    let e = ecriture(&page, id);
    assert_eq!(
        ligne(e, l[1])["proposal"],
        json!({ "vatCodeId": act, "source": "equivalence", "group": 1 })
    );
    let (s, b) = appliquer(
        &c,
        &json!({ "entries": [element(id, version, &[(l[1], act)])] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"], json!([]), "{b}");
    let (_, _, lignes) = etat(&pool, id).await;
    let posee = lignes.iter().find(|x| x.0 == l[1]).unwrap();
    assert_eq!(
        (posee.1, posee.2.as_deref(), posee.3),
        (Some(act), Some("base"), Some(1))
    );
    assert_eq!(
        lignes
            .iter()
            .filter(|x| x.2.as_deref() == Some("tax"))
            .count(),
        0,
        "aucune ligne de TVA"
    );
}

/// Story 86-9 (R-10, revue P1 M1) — en TDFN, le défaut du compte est un code de
/// vente au chiffre fixe 235, sans activité : l'aperçu du recodage le propose,
/// et ses contrôles à blanc (`check`) portent `VAT_LINE_NOT_SERVED_BY_METHOD`
/// sur la ligne de base, comme le dira l'écriture recodée (jamais un refus).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn apercu_tdfn_d_un_code_au_235_sans_activite_averti(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c, VatMethod::NetTaxRate).await;
    let dim: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate, deductible_pct) \
         VALUES (?, 'DIMX', 'Libellé', 'sale', 235, 'normal', TRUE, TRUE, FALSE, 100) RETURNING id",
    )
    .bind(c.cid())
    .fetch_one(&pool)
    .await
    .unwrap();
    poser_defaut(&pool, c.compte("3000"), dim).await;
    let (id, _, l) = vente_simple(&c, "2024-05-01").await;
    let page = lire_2024(&c).await;
    let e = ecriture(&page, id);
    assert_eq!(
        ligne(e, l[1])["proposal"],
        json!({ "vatCodeId": dim, "source": "account", "group": 1 }),
        "{e}"
    );
    assert_eq!(
        e["check"],
        json!({ "warnings": [{ "code": "VAT_LINE_NOT_SERVED_BY_METHOD", "line": 2,
                               "group": 1, "year": 2024,
                 "method": "net_tax_rate", "reason": "sale_without_activity",
                 "variant": "reduction" }] }),
        "{e}"
    );
}
