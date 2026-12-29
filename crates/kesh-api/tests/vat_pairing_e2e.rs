//! Story 82-4a — l'appariement des lignes de TVA sans code, **par HTTP** :
//!
//! - `GET /api/v1/vat-recoding/pairings` (AC-2, AC-3) : rôles et clés, refus de
//!   forme, borne basse, société sans année, filtre et pagination, écritures
//!   absentes (sans ligne de TVA, ligne de TVA déjà codée), paire proposée
//!   (`newBaseLineIds`), groupe existant, factures et factures fournisseur
//!   validées, raisons d'écriture (reçu, TDFN, non assujettie, année non
//!   réglée), compte différé, `AMBIGUOUS`, gels, refus à blanc, paire
//!   contre-passée, multi-société ;
//! - `POST /api/v1/vat-recoding/pairings/apply` (AC-4) : lot `{ accepted,
//!   failed }`, exercice clos, société sans année, paire devenue fausse (défaut
//!   changé, taux modifié), version périmée, sélection partielle, groupe
//!   existant, facture validée appariée, paire contre-passée, période
//!   verrouillée (code figé, même accusé), gels, refus de forme et bornes, rôles et clés,
//!   audit, multi-société, rien d'écrit pour un élément refusé, interblocage
//!   rejoué.
//!
//! Les codes TVA sont créés par les tests (genre, catégorie, validité par
//! méthode, part déductible) : aucun code du jeu suisse n'est nommé. Fixtures
//! fictives.

mod common;

#[path = "../../kesh-db/tests/support/fournisseur_rapproche.rs"]
mod fournisseur_rapproche;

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
    ApiKeyScope, LineType, NewApiKey, NewInvoice, NewInvoiceLine, NewSupplierInvoice,
    NewSupplierInvoiceLine, NewUser, Role, VatRegistrationFields,
};
use kesh_db::repositories::{
    api_keys, invoices, journal_entries, supplier_invoices, users, vat_settings,
};
use kesh_db::test_fixtures::{
    SeededCompany, mark_onboarding_complete, seed_accounting_company, seed_contact_and_product,
};
use rust_decimal::Decimal;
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
    /// TVA due (rôle `VatPayable`), désignée aux réglages de facturation.
    tva_due: i64,
    /// Impôt préalable (rôle `VatRecoverable`), désigné de même.
    prealable: i64,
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

async fn compte_de(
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
    let tva_due = compte_de(pool, cid, "2200", "Liability", Some("VatPayable")).await;
    let prealable = compte_de(pool, cid, "1170", "Asset", Some("VatRecoverable")).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_vat_recoverable_account_id = ?, round_to_5_centimes = FALSE \
         WHERE company_id = ?",
    )
    .bind(tva_due)
    .bind(prealable)
    .bind(cid)
    .execute(pool)
    .await
    .expect("comptes de TVA désignés");
    // Le taux normal de 2018 à 2023 (7,7 %), à côté du semis 2024 (8,1 %).
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to) \
         VALUES (?, 'normal', 'product-vat-normal', 7.70, '2018-01-01', '2023-12-31')",
    )
    .bind(cid)
    .execute(pool)
    .await
    .expect("taux 2023");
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
        prealable,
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

async fn lire_avec(c: &Ctx, jeton: &str, requete: &str) -> (u16, Value) {
    envoyer(
        c,
        jeton,
        reqwest::Method::GET,
        &format!("/api/v1/vat-recoding/pairings?{requete}"),
        None,
    )
    .await
}

async fn lire(c: &Ctx, requete: &str) -> (u16, Value) {
    lire_avec(c, &c.admin, requete).await
}

/// La lecture d'une période, `200` exigé.
async fn page(c: &Ctx, from: &str, to: &str) -> Value {
    let (s, b) = lire(c, &format!("from={from}&to={to}")).await;
    assert_eq!(s, 200, "{b}");
    b
}

async fn page_2024(c: &Ctx) -> Value {
    page(c, "2024-01-01", "2024-12-31").await
}

async fn appliquer_avec(c: &Ctx, jeton: &str, corps: &Value) -> (u16, Value) {
    envoyer(
        c,
        jeton,
        reqwest::Method::POST,
        "/api/v1/vat-recoding/pairings/apply",
        Some(corps),
    )
    .await
}

async fn appliquer(c: &Ctx, corps: &Value) -> (u16, Value) {
    appliquer_avec(c, &c.admin, corps).await
}

fn code_erreur(b: &Value) -> &str {
    b["error"]["code"].as_str().unwrap_or("")
}

/// Un code TVA de la société : genre, catégorie, validité (effective, TDFN,
/// forfaitaire), part déductible.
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

async fn poser_defaut(pool: &MySqlPool, account_id: i64, code: Option<i64>) {
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(code)
        .bind(account_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Les codes d'essai, valides pour les trois méthodes, posés en défaut : vente
/// normale sur 3000, achat normal sur 4000 ; rend `(vente, achat)`.
async fn codes_par_defaut(pool: &MySqlPool, c: &Ctx) -> (i64, i64) {
    let vente = code(pool, c, "VN1", "sale", Some("normal"), (true, true, true)).await;
    let achat = code(
        pool,
        c,
        "AN1",
        "purchase",
        Some("normal"),
        (true, true, true),
    )
    .await;
    poser_defaut(pool, c.compte("3000"), Some(vente)).await;
    poser_defaut(pool, c.compte("4000"), Some(achat)).await;
    (vente, achat)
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
    tx.commit().await.unwrap();
    regler(pool, c, annees).await;
}

/// Règle des années de plus.
async fn regler(pool: &MySqlPool, c: &Ctx, annees: &[(i32, VatMethod, VatConsideration)]) {
    let mut tx = pool.begin().await.unwrap();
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

/// Assujettie dès 2021, 2024 réglée en effective (convenu).
async fn assujettie_2024(pool: &MySqlPool, c: &Ctx) {
    inscrire(
        pool,
        c,
        d(2021, 1, 1),
        &[(2024, VatMethod::Effective, VatConsideration::Agreed)],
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
            "entryDate": date, "journal": "OD", "description": "Écriture à apparier",
            "lines": lignes.iter().map(|(a, dt, ct)| json!({
                "accountId": a, "debit": dt, "credit": ct
            })).collect::<Vec<_>>(),
        })),
    )
    .await;
    assert_eq!(s, 201, "{e}");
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

/// Un achat : charge (4000) `ht` au débit, impôt préalable `tva` au débit,
/// banque au crédit.
async fn achat(c: &Ctx, date: &str, ht: &str, tva: &str) -> (i64, i64, Vec<i64>) {
    let total = (ht.parse::<Decimal>().unwrap() + tva.parse::<Decimal>().unwrap()).to_string();
    ecrire(
        c,
        date,
        &[
            (c.compte("4000"), ht, "0"),
            (c.prealable, tva, "0"),
            (c.compte("1100"), "0", &total),
        ],
    )
    .await
}

/// Une vente : banque au débit, produit (3000) `ht` et TVA due `tva` au crédit.
async fn vente(c: &Ctx, date: &str, ht: &str, tva: &str) -> (i64, i64, Vec<i64>) {
    let total = (ht.parse::<Decimal>().unwrap() + tva.parse::<Decimal>().unwrap()).to_string();
    ecrire(
        c,
        date,
        &[
            (c.compte("1100"), &total, "0"),
            (c.compte("3000"), "0", ht),
            (c.tva_due, "0", tva),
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

fn listees(page: &Value) -> Vec<i64> {
    page["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["entryId"].as_i64().unwrap())
        .collect()
}

/// Un élément du lot : `(taxLineId, vatCodeId, [baseLineIds])` par paire.
fn element(id: i64, version: i64, paires: &[(i64, i64, &[i64])]) -> Value {
    json!({
        "entryId": id, "version": version,
        "pairs": paires.iter().map(|(t, c, b)| json!({
            "taxLineId": t, "vatCodeId": c, "baseLineIds": b
        })).collect::<Vec<_>>(),
    })
}

/// L'élément qui confirme **toutes** les paires proposées d'une écriture lue.
fn tout_confirmer(e: &Value) -> Value {
    json!({
        "entryId": e["entryId"], "version": e["version"],
        "pairs": e["pairing"]["pairs"].as_array().unwrap().iter().map(|p| json!({
            "taxLineId": p["taxLineId"], "vatCodeId": p["vatCodeId"],
            "baseLineIds": p["baseLineIds"],
        })).collect::<Vec<_>>(),
    })
}

/// L'état d'une écriture : version, `updated_at`, colonnes de TVA des lignes.
type EtatLigne = (i64, Option<i64>, Option<String>, Option<i16>);
async fn etat(pool: &MySqlPool, id: i64) -> (i32, String, Vec<EtatLigne>) {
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

/// Code la ligne `line` en base (groupe `group`) par le geste de 82-2a.
async fn coder_par_le_geste(c: &Ctx, id: i64, version: i64, lignes: &[Value]) {
    let (s, b) = envoyer(
        c,
        &c.admin,
        reqwest::Method::PATCH,
        &format!("/api/v1/journal-entries/{id}/line-attributes"),
        Some(&json!({ "version": version, "lines": lignes })),
    )
    .await;
    assert_eq!(s, 200, "{b}");
}

/// Une autre société, un compte de TVA due et une vente sur lui (ligne sans
/// code) ; rend `(écriture, ligne de TVA, ligne de produit)`.
async fn vente_d_une_autre_societe(pool: &MySqlPool) -> (i64, i64, i64) {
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
    let banque = compte_de(pool, autre, "1000", "Asset", None).await;
    let produit = compte_de(pool, autre, "3000", "Revenue", None).await;
    let tva = compte_de(pool, autre, "2200", "Liability", Some("VatPayable")).await;
    let admin: i64 = sqlx::query_scalar("SELECT id FROM users ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    let ligne =
        |account_id: i64, debit: Decimal, credit: Decimal| kesh_db::entities::NewJournalEntryLine {
            account_id,
            debit,
            credit,
            project_id: None,
            foreign: None,
            vat: None,
        };
    let e = journal_entries::create(
        pool,
        exercice,
        Acteur::utilisateur(admin),
        kesh_db::entities::NewJournalEntry {
            company_id: autre,
            entry_date: d(2024, 3, 2),
            journal: kesh_db::entities::journal_entry::Journal::OD,
            description: "Étrangère".into(),
            project_id: None,
            lines: vec![
                ligne(banque, dec!(108.10), Decimal::ZERO),
                ligne(produit, Decimal::ZERO, dec!(100)),
                ligne(tva, Decimal::ZERO, dec!(8.10)),
            ],
        },
    )
    .await
    .expect("écriture d'une autre société");
    let id_de = |compte: i64| e.lines.iter().find(|l| l.account_id == compte).unwrap().id;
    (e.entry.id, id_de(tva), id_de(produit))
}

// ===========================================================================
// AC-2 — la lecture
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn roles_et_cles_de_la_lecture(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (comptable, jeton_c) = utilisateur(&pool, &c, "comptable", Role::Comptable).await;
    let (_, jeton_v) = utilisateur(&pool, &c, "consultation", Role::Consultation).await;
    let (_, cle_read) = cle(&pool, &c, comptable, ApiKeyScope::Read).await;
    let q = "from=2024-01-01&to=2024-12-31";
    assert_eq!(lire_avec(&c, &jeton_c, q).await.0, 200);
    assert_eq!(lire_avec(&c, &cle_read, q).await.0, 200, "clé `read`");
    assert_eq!(lire_avec(&c, &jeton_v, q).await.0, 403, "Consultation");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_de_forme_de_la_lecture(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    for (q, nomme) in [
        ("to=2024-12-31", "from"),
        ("from=2024-01-01", "to"),
        ("from=2024-06-01&to=2024-01-01", "to"),
        ("from=2024-01-01&to=2024-12-31&limit=0", "limit"),
        ("from=2024-01-01&to=2024-12-31&limit=201", "limit"),
        ("from=2024-01-01&to=2024-12-31&cursor=zz", "cursor"),
    ] {
        let (s, b) = lire(&c, q).await;
        assert_eq!(s, 400, "{q} : {b}");
        assert_eq!(code_erreur(&b), "VALIDATION_ERROR", "{q}");
        assert!(
            b["error"]["message"].as_str().unwrap().contains(nomme),
            "{q} : {b}"
        );
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn borne_basse_et_societe_sans_annee(pool: MySqlPool) {
    let c = setup(&pool).await;
    let (s, b) = lire(&c, "from=2010-01-01&to=2024-12-31").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b,
        json!({ "firstAssessedYear": null, "totals": { "vatLinesToPair": 0 },
                "entries": [], "nextCursor": null })
    );
    assujettie_2024(&pool, &c).await;
    let (s, b) = lire(&c, "from=2023-12-31&to=2024-12-31").await;
    assert_eq!(s, 400, "{b}");
    assert_eq!(code_erreur(&b), "VAT_RECODING_BEFORE_FIRST_YEAR");
    assert_eq!(b["error"]["details"], json!({ "firstAssessedYear": 2024 }));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn filtre_pagination_et_ecritures_absentes(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (vente_code, _) = codes_par_defaut(&pool, &c).await;
    let (mars, _, _) = achat(&c, "2024-03-04", "100.00", "8.10").await;
    let (juin, _, _) = vente(&c, "2024-06-10", "200.00", "16.20").await;
    // Sans ligne de TVA : absente.
    ecrire(
        &c,
        "2024-04-01",
        &[
            (c.compte("1100"), "50.00", "0"),
            (c.compte("3000"), "0", "50.00"),
        ],
    )
    .await;
    // Ligne de TVA déjà codée (avec sa base) : absente.
    let (codee, cv, lc) = vente(&c, "2024-05-01", "300.00", "24.30").await;
    coder_par_le_geste(
        &c,
        codee,
        cv,
        &[
            json!({ "lineId": lc[1], "vat": { "codeId": vente_code, "role": "base", "group": 1 } }),
            json!({ "lineId": lc[2], "vat": { "codeId": vente_code, "role": "tax", "group": 1 } }),
        ],
    )
    .await;
    let p = page_2024(&c).await;
    assert_eq!(listees(&p), vec![mars, juin]);
    assert_eq!(p["firstAssessedYear"], 2024);
    assert_eq!(p["totals"]["vatLinesToPair"], 2);
    // Pagination.
    let (s, p1) = lire(&c, "from=2024-01-01&to=2024-12-31&limit=1").await;
    assert_eq!(s, 200);
    assert_eq!(listees(&p1), vec![mars]);
    assert_eq!(p1["totals"]["vatLinesToPair"], 2, "le filtre entier");
    let curseur = p1["nextCursor"].as_str().unwrap();
    let (_, p2) = lire(
        &c,
        &format!("from=2024-01-01&to=2024-12-31&limit=1&cursor={curseur}"),
    )
    .await;
    assert_eq!(listees(&p2), vec![juin]);
    assert!(p2["nextCursor"].is_null());
    // Période.
    let p = page(&c, "2024-06-01", "2024-06-30").await;
    assert_eq!(listees(&p), vec![juin]);
    assert_eq!(p["totals"]["vatLinesToPair"], 1);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn achat_sans_code_paire_proposee(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (_, achat_code) = codes_par_defaut(&pool, &c).await;
    let (id, version, l) = achat(&c, "2024-03-04", "100.00", "8.10").await;
    let p = page_2024(&c).await;
    let e = ecriture(&p, id);
    assert_eq!(e["version"], version);
    assert_eq!(
        e["pairing"],
        json!({
            "reason": null,
            "pairs": [{ "taxLineId": l[1], "vatCodeId": achat_code, "group": 1,
                        "baseLineIds": [l[0]], "newBaseLineIds": [l[0]] }],
            "toAttach": []
        })
    );
    assert_eq!(e["check"], json!({ "warnings": [] }));
    let charge = &e["lines"][0];
    assert!(
        charge.get("candidate").is_none() && charge.get("proposal").is_none(),
        "ni candidate ni proposal : {charge}"
    );
    assert_eq!(charge["accountNumber"], "4000");
    assert_eq!(e["vatAttributes"]["verdict"], "allowed");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn groupe_existant_repris_puis_seule_la_tva_posee(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (_, achat_code) = codes_par_defaut(&pool, &c).await;
    let (id, v, l) = achat(&c, "2024-03-04", "100.00", "8.10").await;
    coder_par_le_geste(
        &c,
        id,
        v,
        &[json!({ "lineId": l[0], "vat": { "codeId": achat_code, "role": "base", "group": 4 } })],
    )
    .await;
    // Le défaut du compte retiré : le groupe existant suffit.
    poser_defaut(&pool, c.compte("4000"), None).await;
    let p = page_2024(&c).await;
    let e = ecriture(&p, id);
    assert_eq!(
        e["pairing"]["pairs"],
        json!([{ "taxLineId": l[1], "vatCodeId": achat_code, "group": 4,
                 "baseLineIds": [l[0]], "newBaseLineIds": [] }])
    );
    let (s, r) = appliquer(&c, &json!({ "entries": [tout_confirmer(e)] })).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["accepted"],
        json!([{ "entryId": id, "version": v + 2,
                 "pairs": [{ "taxLineId": l[1], "vatCodeId": achat_code, "group": 4,
                             "baseLineIds": [l[0]] }] }])
    );
    let (_, _, lignes) = etat(&pool, id).await;
    assert_eq!(
        lignes[1],
        (l[1], Some(achat_code), Some("tax".to_string()), Some(4))
    );
    assert_eq!(lignes[2].1, None, "banque intacte");
}

/// Une facture client validée de `lignes` `(prix, taux)` au produit par défaut ;
/// rend l'identifiant de son écriture.
async fn facture_validee(
    pool: &MySqlPool,
    c: &Ctx,
    contact: i64,
    lignes: &[(Decimal, Decimal)],
) -> i64 {
    let (inv, _) = invoices::create(
        pool,
        Acteur::utilisateur(c.seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: c.cid(),
            contact_id: contact,
            date: d(2024, 6, 15),
            due_date: None,
            payment_terms: None,
            project_id: None,
            lines: lignes
                .iter()
                .map(|(prix, taux)| NewInvoiceLine {
                    vat_code_id: None,
                    price_type: Default::default(),
                    revenue_account_id: None,
                    line_type: LineType::Priced,
                    description: "Prestation".into(),
                    quantity: dec!(1),
                    unit_price: *prix,
                    vat_rate: *taux,
                })
                .collect(),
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
async fn factures_validees_un_taux_paire_deux_taux_a_rattacher(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    codes_par_defaut(&pool, &c).await;
    let (contact, _) = seed_contact_and_product(&pool, c.cid()).await.unwrap();
    let un = facture_validee(&pool, &c, contact, &[(dec!(250.00), dec!(8.1))]).await;
    let deux = facture_validee(
        &pool,
        &c,
        contact,
        &[(dec!(100.00), dec!(8.1)), (dec!(100.00), dec!(2.6))],
    )
    .await;
    let p = page_2024(&c).await;
    let e = ecriture(&p, un);
    assert_eq!(e["pairing"]["pairs"].as_array().unwrap().len(), 1, "{e}");
    let e2 = ecriture(&p, deux);
    assert!(
        e2["pairing"]["pairs"].as_array().unwrap().is_empty(),
        "{e2}"
    );
    let raisons: Vec<&str> = e2["pairing"]["toAttach"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["reason"].as_str().unwrap())
        .collect();
    assert_eq!(raisons, vec!["NO_MATCH", "NO_MATCH"], "{e2}");
    // La facture à un taux s'apparie : montants, lettrage, identifiants inchangés.
    let montants = |pool: MySqlPool| async move {
        sqlx::query_as::<_, (i64, String, String, Option<i64>)>(
            "SELECT id, CAST(debit AS CHAR), CAST(credit AS CHAR), lettering_key \
             FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
        )
        .bind(un)
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    let avant = montants(pool.clone()).await;
    let (s, r) = appliquer(&c, &json!({ "entries": [tout_confirmer(e)] })).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["failed"], json!([]), "{r}");
    assert_eq!(montants(pool.clone()).await, avant);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn factures_fournisseur_validees_un_taux_et_deux_taux(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    codes_par_defaut(&pool, &c).await;
    let f = fournisseur_rapproche::preparer(&pool, &c.seeded).await;
    let facture = |numero: &'static str, lignes: Vec<(Decimal, Decimal)>| {
        let pool = pool.clone();
        let seeded = &c.seeded;
        async move {
            // Story 85-7a : une facture fournisseur **non codée**, comme avant
            // l'Epic 85 (patron de `common::tva::valider_sans_codes`) — l'année
            // passe en TDFN **et** en contre-prestations reçues le temps de la
            // validation (seule année non servie : écriture sans ligne codée),
            // puis reprend sa méthode et son mode.
            let methode = |mode: &'static str| {
                let recu = mode == "received";
                sqlx::query(
                    "UPDATE vat_years SET method = ?, consideration = ?, received_authorized_on = ?, \
                     afc_reference = ? WHERE company_id = ? AND year = 2024",
                )
                .bind(if recu { "net_tax_rate" } else { "effective" })
                .bind(mode)
                .bind(recu.then(|| d(2023, 12, 1)))
                .bind(recu.then_some("Décision fictive"))
                .bind(seeded.company_id)
            };
            methode("received").execute(&pool).await.unwrap();
            let validee = supplier_invoices::create_validated(
                &pool,
                NewSupplierInvoice {
                    prices_include_vat: false,
                    company_id: seeded.company_id,
                    contact_id: f.supplier_id,
                    supplier_invoice_number: Some(numero.into()),
                    invoice_date: d(2024, 5, 2),
                    due_date: None,
                    creditor_iban: Some(fournisseur_rapproche::IBAN_CREANCIER.into()),
                    creditor_qr_iban: None,
                    payment_reference: None,
                    expected_payment_amount: None,
                    project_id: None,
                    lines: lignes
                        .into_iter()
                        .map(|(prix, taux)| NewSupplierInvoiceLine {
                            vat_code_id: None,
                            vat_amount: None,
                            declared_base_amount: None,
                            description: "Fourniture".into(),
                            quantity: dec!(1),
                            unit_price: prix,
                            vat_rate: taux,
                            expense_account_id: seeded.accounts["4000"],
                        })
                        .collect(),
                },
                Acteur::utilisateur(seeded.admin_user_id),
            )
            .await
            .expect("facture fournisseur")
            .invoice
            .purchase_journal_entry_id
            .expect("écriture d'achat");
            methode("agreed").execute(&pool).await.unwrap();
            validee
        }
    };
    let un = facture(
        "F-1",
        vec![
            (dec!(10.05), dec!(8.1)),
            (dec!(10.05), dec!(8.1)),
            (dec!(10.05), dec!(8.1)),
        ],
    )
    .await;
    let deux = facture("F-2", vec![(dec!(100), dec!(8.1)), (dec!(100), dec!(2.6))]).await;
    let p = page_2024(&c).await;
    let e = ecriture(&p, un);
    let paires = e["pairing"]["pairs"].as_array().unwrap();
    assert_eq!(paires.len(), 1, "un taux, trois charges : {e}");
    assert_eq!(paires[0]["baseLineIds"].as_array().unwrap().len(), 3);
    let e2 = ecriture(&p, deux);
    assert!(e2["pairing"]["pairs"].as_array().unwrap().is_empty());
    let raison = e2["pairing"]["toAttach"][0]["reason"].as_str().unwrap();
    assert!(
        ["SEVERAL_CODES", "NO_MATCH"].contains(&raison),
        "deux taux, une ligne d'impôt préalable : {e2}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn raisons_d_ecriture_et_annee_non_reglee(pool: MySqlPool) {
    let c = setup(&pool).await;
    // 2022 en reçu, 2023 en TDFN, 2024 **non réglée**, 2025 effective.
    inscrire(
        &pool,
        &c,
        d(2021, 1, 1),
        &[
            (2022, VatMethod::Effective, VatConsideration::Received),
            (2023, VatMethod::NetTaxRate, VatConsideration::Agreed),
            (2025, VatMethod::Effective, VatConsideration::Agreed),
        ],
    )
    .await;
    codes_par_defaut(&pool, &c).await;
    let (recu, _, lr) = vente(&c, "2022-03-01", "100.00", "7.70").await;
    let (tdfn, _, lt) = vente(&c, "2023-03-01", "100.00", "7.70").await;
    let (sautee, _, ls) = vente(&c, "2024-03-01", "100.00", "8.10").await;
    let differe = compte_de(
        &pool,
        c.cid(),
        "2201",
        "Liability",
        Some("VatPayableDeferred"),
    )
    .await;
    let (dif, _, ld) = ecrire(
        &c,
        "2025-03-01",
        &[
            (c.compte("1100"), "108.10", "0"),
            (c.compte("3000"), "0", "100.00"),
            (differe, "0", "8.10"),
        ],
    )
    .await;
    let p = page(&c, "2022-01-01", "2025-12-31").await;
    let raison = |id: i64, line: i64, r: &str| {
        assert_eq!(
            ecriture(&p, id)["pairing"],
            json!({ "reason": r, "pairs": [], "toAttach": [{ "lineId": line, "reason": r }] }),
            "{id}"
        );
    };
    raison(recu, lr[2], "RECEIVED_MODE");
    raison(tdfn, lt[2], "NET_RATE_VAT_LINE");
    raison(sautee, ls[2], "NOT_ASSESSED");
    let e = ecriture(&p, dif);
    assert_eq!(e["pairing"]["reason"], Value::Null);
    assert_eq!(
        e["pairing"]["toAttach"],
        json!([{ "lineId": ld[2], "reason": "DEFERRED_VAT_ACCOUNT" }])
    );
    // L'année 2024 réglée : l'écriture devient appariable.
    regler(
        &pool,
        &c,
        &[(2024, VatMethod::Effective, VatConsideration::Agreed)],
    )
    .await;
    let p = page(&c, "2024-01-01", "2024-12-31").await;
    assert_eq!(
        ecriture(&p, sautee)["pairing"]["pairs"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_codes_au_meme_taux_ambigu(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    codes_par_defaut(&pool, &c).await;
    let autre_code = code(&pool, &c, "VN2", "sale", Some("normal"), (true, true, true)).await;
    let autre_produit = compte_de(&pool, c.cid(), "3200", "Revenue", None).await;
    poser_defaut(&pool, autre_produit, Some(autre_code)).await;
    let (id, _, l) = ecrire(
        &c,
        "2024-03-01",
        &[
            (c.compte("1100"), "208.10", "0"),
            (c.compte("3000"), "0", "100.00"),
            (autre_produit, "0", "100.00"),
            (c.tva_due, "0", "8.10"),
        ],
    )
    .await;
    let p = page_2024(&c).await;
    assert_eq!(
        ecriture(&p, id)["pairing"],
        json!({ "reason": null, "pairs": [],
                "toAttach": [{ "lineId": l[3], "reason": "AMBIGUOUS" }] })
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn gels_et_refus_a_blanc(pool: MySqlPool) {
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
    codes_par_defaut(&pool, &c).await;
    let (clos, _, _) = vente(&c, "2023-06-01", "100.00", "7.70").await;
    statut_exercice(&pool, fy23, "Closed").await;
    let (verrou, _, _) = vente(&c, "2024-01-10", "100.00", "8.10").await;
    verrou_des_livres(&pool, &c, d(2024, 1, 31)).await;
    // Un code de vente en défaut d'un compte de charge : la paire concorde
    // (vente ↔ TVA due, même sens), le contrôle à blanc la refuse.
    let vente_sur_charge = code(&pool, &c, "VN3", "sale", Some("normal"), (true, true, true)).await;
    let charge = compte_de(&pool, c.cid(), "4400", "Expense", None).await;
    poser_defaut(&pool, charge, Some(vente_sur_charge)).await;
    let (refus, _, _) = ecrire(
        &c,
        "2024-03-01",
        &[
            (charge, "100.00", "0"),
            (c.tva_due, "8.10", "0"),
            (c.compte("1100"), "0", "108.10"),
        ],
    )
    .await;
    let p = page(&c, "2023-01-01", "2024-12-31").await;
    let e = ecriture(&p, clos);
    assert_eq!(e["vatAttributes"]["verdict"], "refused");
    assert_eq!(e["vatAttributes"]["cause"]["code"], "FISCAL_YEAR_CLOSED");
    assert_eq!(
        e["check"],
        json!({ "warnings": [] }),
        "refusée : pas d'aperçu"
    );
    assert_eq!(e["pairing"]["pairs"].as_array().unwrap().len(), 1);
    // Verrou de période : le code TVA est figé (décision du mainteneur,
    // Epic 84), refusé et non acquittable.
    assert_eq!(ecriture(&p, verrou)["vatAttributes"]["verdict"], "refused");
    assert_eq!(
        ecriture(&p, verrou)["vatAttributes"]["cause"]["code"],
        "PERIOD_LOCKED"
    );
    assert_eq!(
        ecriture(&p, refus)["check"],
        json!({ "refusal": { "code": "VAT_SALE_CODE_ON_EXPENSE_DEBIT", "line": 1, "group": null } })
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avertissement_d_un_groupe_existant_reste_sans_tva(pool: MySqlPool) {
    // C-82-4a-13 : l'aperçu rend tous les avertissements de 81-4b après pose,
    // dont celui d'un groupe existant resté sans ligne `tax`.
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (vente_code, achat_code) = codes_par_defaut(&pool, &c).await;
    let (id, v, l) = ecrire(
        &c,
        "2024-03-01",
        &[
            (c.compte("4000"), "100.00", "0"),
            (c.prealable, "8.10", "0"),
            (c.compte("3000"), "0", "50.00"),
            (c.compte("1100"), "0", "58.10"),
        ],
    )
    .await;
    coder_par_le_geste(
        &c,
        id,
        v,
        &[
            json!({ "lineId": l[0], "vat": { "codeId": achat_code, "role": "base", "group": 1 } }),
            json!({ "lineId": l[2], "vat": { "codeId": vente_code, "role": "base", "group": 2 } }),
        ],
    )
    .await;
    let p = page_2024(&c).await;
    let e = ecriture(&p, id);
    assert_eq!(e["pairing"]["pairs"].as_array().unwrap().len(), 1, "{e}");
    let avertissements = e["check"]["warnings"].as_array().unwrap();
    assert_eq!(avertissements.len(), 1, "{e}");
    assert_eq!(avertissements[0]["code"], "VAT_AMOUNT_DEVIATION");
    assert_eq!(avertissements[0]["group"], 2);
    assert_eq!(avertissements[0]["found"], "0.00");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paire_contre_passee_nommee_et_appariee_ensemble(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    codes_par_defaut(&pool, &c).await;
    let (id, _, _) = vente(&c, "2024-03-02", "100.00", "8.10").await;
    let inverse = journal_entries::reverse(
        &pool,
        c.cid(),
        id,
        Acteur::utilisateur(c.seeded.admin_user_id),
        d(2024, 3, 5),
    )
    .await
    .expect("contre-passation");
    let p = page_2024(&c).await;
    let e = ecriture(&p, id);
    let r = ecriture(&p, inverse.entry.id);
    assert_eq!(e["reversedByEntryId"], inverse.entry.id);
    assert_eq!(r["reversesEntryId"], id);
    assert_eq!(
        e["pairing"]["pairs"][0]["vatCodeId"], r["pairing"]["pairs"][0]["vatCodeId"],
        "même proposition des deux côtés"
    );
    let (s, b) = appliquer(
        &c,
        &json!({ "entries": [tout_confirmer(e), tout_confirmer(r)] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 2, "{b}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn multi_societe_en_lecture(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    codes_par_defaut(&pool, &c).await;
    vente_d_une_autre_societe(&pool).await;
    let p = page_2024(&c).await;
    assert!(listees(&p).is_empty());
    assert_eq!(p["totals"]["vatLinesToPair"], 0);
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
    let (vente_code, achat_code) = codes_par_defaut(&pool, &c).await;
    let (a, av, la) = achat(&c, "2024-02-01", "100.00", "8.10").await;
    let (b, bv, lb) = vente(&c, "2023-06-01", "100.00", "7.70").await;
    let (x, xv, lx) = vente(&c, "2024-03-01", "200.00", "16.20").await;
    statut_exercice(&pool, fy23, "Closed").await;
    let avant_b = etat(&pool, b).await;
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [
            element(x, xv, &[(lx[2], vente_code, &[lx[1]])]),
            element(b, bv, &[(lb[2], vente_code, &[lb[1]])]),
            element(a, av, &[(la[1], achat_code, &[la[0]])]),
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
    let acceptee_a = r["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["entryId"] == a)
        .unwrap();
    assert_eq!(
        acceptee_a,
        &json!({ "entryId": a, "version": av + 1,
                 "pairs": [{ "taxLineId": la[1], "vatCodeId": achat_code, "group": 1,
                             "baseLineIds": [la[0]] }] })
    );
    assert_eq!(
        r["failed"],
        json!([{ "entryId": b, "errorCode": "FISCAL_YEAR_CLOSED", "details": null }])
    );
    assert_eq!(etat(&pool, b).await, avant_b, "rien d'écrit");
    assert!(audits(&pool, b).await.is_empty());
    assert_eq!(audits(&pool, a).await, vec![("user".to_string(), None)]);
    let (_, _, lignes) = etat(&pool, a).await;
    assert_eq!(
        lignes[0],
        (la[0], Some(achat_code), Some("base".to_string()), Some(1))
    );
    assert_eq!(
        lignes[1],
        (la[1], Some(achat_code), Some("tax".to_string()), Some(1))
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn societe_sans_annee_refuse_chaque_ecriture(pool: MySqlPool) {
    let c = setup(&pool).await;
    let (_, achat_code) = codes_par_defaut(&pool, &c).await;
    let (a, av, la) = achat(&c, "2024-02-01", "100.00", "8.10").await;
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [element(a, av, &[(la[1], achat_code, &[la[0]])])] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["failed"],
        json!([{ "entryId": a, "errorCode": "VAT_RECODING_BEFORE_FIRST_YEAR",
                 "details": { "firstAssessedYear": null } }])
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paire_devenue_fausse_defaut_ou_taux_changes(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (_, achat_code) = codes_par_defaut(&pool, &c).await;
    let (a, av, la) = achat(&c, "2024-02-01", "100.00", "8.10").await;
    let (b, bv, lb) = achat(&c, "2024-02-02", "200.00", "16.20").await;
    let p = page_2024(&c).await;
    let corps_a = json!({ "entries": [tout_confirmer(ecriture(&p, a))] });
    let corps_b = json!({ "entries": [tout_confirmer(ecriture(&p, b))] });
    // Défaut du compte changé entre la lecture et l'envoi.
    let autre = code(
        &pool,
        &c,
        "AN2",
        "purchase",
        Some("reduced"),
        (true, true, true),
    )
    .await;
    poser_defaut(&pool, c.compte("4000"), Some(autre)).await;
    let avant = etat(&pool, a).await;
    let (s, r) = appliquer(&c, &corps_a).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["failed"],
        json!([{ "entryId": a, "errorCode": "VAT_PAIRING_NO_LONGER_MATCHES",
                 "details": { "taxLineId": la[1] } }])
    );
    assert_eq!(etat(&pool, a).await, avant, "rien d'écrit");
    assert!(audits(&pool, a).await.is_empty());
    // Le défaut rétabli, le taux de la catégorie modifié.
    poser_defaut(&pool, c.compte("4000"), Some(achat_code)).await;
    sqlx::query(
        "UPDATE vat_rates SET rate = 7.70 WHERE company_id = ? AND category = 'normal' \
         AND valid_from = '2024-01-01'",
    )
    .bind(c.cid())
    .execute(&pool)
    .await
    .unwrap();
    let (_, r) = appliquer(&c, &corps_b).await;
    assert_eq!(r["failed"][0]["errorCode"], "VAT_PAIRING_NO_LONGER_MATCHES");
    assert_eq!(r["failed"][0]["details"], json!({ "taxLineId": lb[1] }));
    let _ = (av, bv);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn version_perimee_avant_le_recalcul(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (_, achat_code) = codes_par_defaut(&pool, &c).await;
    let (a, av, la) = achat(&c, "2024-02-01", "100.00", "8.10").await;
    // La modification change aussi la proposition (défaut retiré).
    poser_defaut(&pool, c.compte("4000"), None).await;
    let (_, r) = appliquer(
        &c,
        &json!({ "entries": [element(a, av + 3, &[(la[1], achat_code, &[la[0]])])] }),
    )
    .await;
    assert_eq!(
        r["failed"],
        json!([{ "entryId": a, "errorCode": "OPTIMISTIC_LOCK_CONFLICT", "details": null }])
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn selection_partielle(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    codes_par_defaut(&pool, &c).await;
    let reduit = code(
        &pool,
        &c,
        "VR1",
        "sale",
        Some("reduced"),
        (true, true, true),
    )
    .await;
    let produit_reduit = compte_de(&pool, c.cid(), "3400", "Revenue", None).await;
    poser_defaut(&pool, produit_reduit, Some(reduit)).await;
    let (id, v, l) = ecrire(
        &c,
        "2024-03-01",
        &[
            (c.compte("1100"), "210.70", "0"),
            (c.compte("3000"), "0", "100.00"),
            (produit_reduit, "0", "100.00"),
            (c.tva_due, "0", "8.10"),
            (c.tva_due, "0", "2.60"),
        ],
    )
    .await;
    let p = page_2024(&c).await;
    let paires = ecriture(&p, id)["pairing"]["pairs"].clone();
    assert_eq!(paires.as_array().unwrap().len(), 2, "{p}");
    assert_eq!(paires[1]["group"], 2, "aperçu : groupe 2");
    // Seule la seconde paire confirmée : elle prend le groupe 1.
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [element(id, v, &[(l[4], reduit, &[l[2]])])] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["accepted"][0]["pairs"][0]["group"], 1, "{r}");
    // Relue : l'écriture, codée en partie, n'offre plus la première paire.
    let p = page_2024(&c).await;
    let e = ecriture(&p, id);
    assert!(e["pairing"]["pairs"].as_array().unwrap().is_empty(), "{e}");
    assert_eq!(
        e["pairing"]["toAttach"],
        json!([{ "lineId": l[3], "reason": "NO_BASE" }])
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_de_forme_et_bornes_du_lot(pool: MySqlPool) {
    let c = setup(&pool).await;
    let el = |i: i64| element(i, 1, &[(i * 10, 1, &[i * 10 + 1])]);
    let deux_cent_un: Vec<Value> = (1..=201).map(el).collect();
    // 1001 lignes citées : 500 paires d'une base (1000) + une paire de plus.
    let mille_un: Vec<Value> = (1..=2)
        .map(|i| {
            let n = if i == 2 { 251 } else { 250 };
            let paires: Vec<Value> = (0..n)
                .map(|k| {
                    let t = i * 100_000 + k * 2;
                    json!({ "taxLineId": t, "vatCodeId": 1, "baseLineIds": [t + 1] })
                })
                .collect();
            json!({ "entryId": i, "version": 1, "pairs": paires })
        })
        .collect();
    // Les bases d'un groupe existant, citées, comptent aussi (1001 citées).
    let bases: Vec<i64> = (1..=1000).collect();
    let groupe = json!({ "entries": [{ "entryId": 1, "version": 1,
        "pairs": [{ "taxLineId": 5000, "vatCodeId": 1, "baseLineIds": bases }] }] });
    for corps in [
        json!({}),
        json!({ "entries": [] }),
        json!({ "entries": deux_cent_un }),
        json!({ "entries": mille_un }),
        groupe,
        json!({ "entries": [el(1), el(1)] }),
        json!({ "entries": [element(1, 1, &[(5, 1, &[6])]), element(2, 1, &[(7, 1, &[5])])] }),
        json!({ "entries": [element(1, 1, &[(5, 1, &[5])])] }),
        json!({ "entries": [element(1, 1, &[])] }),
        json!({ "entries": [element(1, 1, &[(5, 1, &[])])] }),
        json!({ "entries": [element(0, 1, &[(5, 1, &[6])])] }),
        json!({ "entries": [element(1, 1, &[(5, 0, &[6])])] }),
        json!({ "entries": [{ "entryId": 1, "version": 1, "pairs": [{ "taxLineId": 2 }] }] }),
        json!({ "entries": [{ "entryId": "x", "version": 1, "pairs": [] }] }),
    ] {
        let (s, b) = appliquer(&c, &corps).await;
        assert_eq!(s, 400, "{corps} : {b}");
        assert_eq!(code_erreur(&b), "VALIDATION_ERROR");
    }
}

/// Verrou de période (décision du mainteneur, Epic 84) : le code TVA est figé
/// — `PERIOD_LOCKED` pour tout auteur, avec ou sans accusé ; rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn periode_verrouillee_fige_le_code_meme_accuse(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (_, achat_code) = codes_par_defaut(&pool, &c).await;
    let (a, av, la) = achat(&c, "2024-01-10", "100.00", "8.10").await;
    verrou_des_livres(&pool, &c, d(2024, 1, 31)).await;
    let avant = etat(&pool, a).await;
    let corps = |ack: bool| {
        json!({ "entries": [element(a, av, &[(la[1], achat_code, &[la[0]])])],
                "acknowledgeClosedPeriods": ack })
    };
    let attendu = json!([{ "entryId": a, "errorCode": "PERIOD_LOCKED",
        "details": { "lockedThrough": "2024-01-31", "attempted": "2024-01-10" } }]);
    let (_, jeton_c) = utilisateur(&pool, &c, "comptable", Role::Comptable).await;
    let (_, cle_admin) = cle(&pool, &c, c.seeded.admin_user_id, ApiKeyScope::ReadWrite).await;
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
    assujettie_2024(&pool, &c).await;
    let (vente_code, achat_code) = codes_par_defaut(&pool, &c).await;
    let (a, av, la) = achat(&c, "2024-02-01", "100.00", "8.10").await;
    let (b, bv, lb) = ecrire(
        &c,
        "2024-02-02",
        &[
            (c.compte("1000"), "108.10", "0"),
            (c.compte("3000"), "0", "100.00"),
            (c.tva_due, "0", "8.10"),
        ],
    )
    .await;
    geler(&pool, c.compte("1000"), Some(d(2024, 3, 31)), None).await;
    geler(&pool, c.compte("1100"), None, Some(d(2024, 3, 31))).await;
    let avant = etat(&pool, b).await;
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [
            element(a, av, &[(la[1], achat_code, &[la[0]])]),
            element(b, bv, &[(lb[2], vente_code, &[lb[1]])]),
        ]}),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["accepted"][0]["entryId"], a,
        "gel des montants : appariée"
    );
    assert_eq!(r["failed"][0]["entryId"], b);
    assert_eq!(r["failed"][0]["errorCode"], "ACCOUNT_FROZEN");
    assert_eq!(etat(&pool, b).await, avant, "rien d'écrit");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn roles_et_cles_du_lot_et_audit_par_cle(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (_, achat_code) = codes_par_defaut(&pool, &c).await;
    let (comptable, _) = utilisateur(&pool, &c, "comptable", Role::Comptable).await;
    let (_, jeton_v) = utilisateur(&pool, &c, "consultation", Role::Consultation).await;
    let (_, cle_read) = cle(&pool, &c, comptable, ApiKeyScope::Read).await;
    let (cle_id, cle_rw) = cle(&pool, &c, comptable, ApiKeyScope::ReadWrite).await;
    let (a, av, la) = achat(&c, "2024-02-01", "100.00", "8.10").await;
    let corps = json!({ "entries": [element(a, av, &[(la[1], achat_code, &[la[0]])])] });
    assert_eq!(appliquer_avec(&c, &jeton_v, &corps).await.0, 403);
    let (s, b) = appliquer_avec(&c, &cle_read, &corps).await;
    assert_eq!(s, 403, "clé read : {b}");
    assert_eq!(code_erreur(&b), "API_KEY_READ_ONLY");
    let (s, r) = appliquer_avec(&c, &cle_rw, &corps).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["accepted"][0]["entryId"], a);
    assert_eq!(
        audits(&pool, a).await,
        vec![("api_key".to_string(), Some(cle_id))]
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn multi_societe_et_ligne_etrangere(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (vente_code, achat_code) = codes_par_defaut(&pool, &c).await;
    let (etrangere, tva_etr, produit_etr) = vente_d_une_autre_societe(&pool).await;
    let (a, av, la) = achat(&c, "2024-02-01", "100.00", "8.10").await;
    let avant = etat(&pool, a).await;
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [element(etrangere, 1, &[(tva_etr, vente_code, &[produit_etr])])] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["failed"],
        json!([{ "entryId": etrangere, "errorCode": "NOT_FOUND", "details": null }]),
        "aucune fuite"
    );
    // Une base étrangère citée dans une écriture de la société.
    let (s, r) = appliquer(
        &c,
        &json!({ "entries": [element(a, av, &[(la[1], achat_code, &[produit_etr])])] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["failed"],
        json!([{ "entryId": a, "errorCode": "VAT_PAIRING_NO_LONGER_MATCHES",
                 "details": { "taxLineId": la[1] } }])
    );
    assert_eq!(etat(&pool, a).await, avant);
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

/// AC-4, AC-5 (volet c) — un interblocage provoqué sur la **deuxième**
/// écriture : le lot est rejoué en entier, aucun `500`, rien dans `failed`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn interblocage_rejoue(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2024(&pool, &c).await;
    let (_, achat_code) = codes_par_defaut(&pool, &c).await;
    let (a, av, la) = achat(&c, "2024-02-01", "100.00", "8.10").await;
    let (b, bv, lb) = achat(&c, "2024-02-02", "200.00", "16.20").await;
    let (premiere, seconde) = (a.min(b), a.max(b));
    let corps = json!({ "entries": [
        element(a, av, &[(la[1], achat_code, &[la[0]])]),
        element(b, bv, &[(lb[1], achat_code, &[lb[0]])]),
    ]});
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
            .post(format!("{url}/api/v1/vat-recoding/pairings/apply"))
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
    capture.exiger_un_rejeu("vat_recoding::apply_pairings");
}

/// Story 85-8a2 (AC-7 (f′)) — l'appariement, chemin distinct du recodage : une écriture
/// d'achat d'une année en TDFN ou au forfait, dont le compte de charge a pour défaut le code
/// d'achat « sans impôt préalable » et qui porte une ligne d'impôt préalable sans code, est
/// rendue « à rattacher » pour la méthode (`NET_RATE_VAT_LINE`), sans paire. **Effet
/// observable relu à l'étape 0 et figé ici** : `apparier` écarte toute écriture à ligne de
/// TVA en TDFN ou au forfait **avant** de lire les propositions des bases
/// (`raison_d_ecriture`, `kesh-core/src/accounting/vat_recoding.rs`), si bien que la
/// proposition de ce code n'y a aucun effet visible, avant comme après la story.
///
/// Ce test **ne rougit pas** sans le correctif de la story : il garde l'**ordre du retour
/// anticipé** `NET_RATE_VAT_LINE`, rendu avant toute proposition (renommé à la revue de code
/// P1, LOW-2 ; ancien nom `le_code_sans_impot_prealable_hors_effective_reste_a_rattacher`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_appariement_ecarte_toute_ecriture_tdfn_avant_la_proposition(pool: MySqlPool) {
    let c = setup(&pool).await;
    inscrire(
        &pool,
        &c,
        d(2021, 1, 1),
        &[
            (2024, VatMethod::NetTaxRate, VatConsideration::Agreed),
            (2025, VatMethod::FlatRate, VatConsideration::Agreed),
        ],
    )
    .await;
    let sansip = code(&pool, &c, "SIP", "purchase", None, (true, true, true)).await;
    poser_defaut(&pool, c.compte("4000"), Some(sansip)).await;
    for date in ["2024-03-04", "2025-03-04"] {
        let (id, _, l) = achat(&c, date, "100.00", "8.10").await;
        let p = page(&c, date, date).await;
        assert_eq!(
            ecriture(&p, id)["pairing"],
            json!({
                "reason": "NET_RATE_VAT_LINE",
                "pairs": [],
                "toAttach": [{ "lineId": l[1], "reason": "NET_RATE_VAT_LINE" }]
            }),
            "{date}"
        );
    }
}
