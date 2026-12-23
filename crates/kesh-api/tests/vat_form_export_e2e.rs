//! Story 83-2a — les exports du formulaire de décompte de la TVA, **par HTTP** :
//! `GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf|csv`.
//!
//! - AC-1 : ordre des contrôles (format, puis `year`, puis les refus du
//!   formulaire), `Content-Type`, `Content-Disposition`, export jamais refusé
//!   pour un avertissement bloquant, ligne `DE` absente du CSV ;
//! - AC-2 : nom du fichier (bornes calendaires, suffixe « provisoire » traduit),
//!   à horloge arrêtée ;
//! - AC-3 : trace `report.exported` (session, clé d'API), aucun refus tracé ;
//! - AC-5 : PDF dans la langue de la comptabilité (`de-CH`, `fr-CH`) ;
//! - AC-6 : le CSV sommé contre le JSON de `…/form` de la même période.
//!
//! Les codes se créent ici par genre, chiffre, catégorie et juridiction —
//! aucun nom du jeu suisse. Fixtures fictives.

mod common;

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{ReglageAnnee, VatConsideration, VatPeriodicity};
use kesh_db::entities::{NewUser, Role, VatRegistrationFields};
use kesh_db::repositories::{users, vat_settings};
use kesh_db::test_fixtures::{SeededCompany, mark_onboarding_complete, seed_accounting_company};
use kesh_report::texte_pdf::lignes;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";
/// Un instant après la fin de 2025 : les périodes de 2025 sont closes.
const APRES_2025: &str = "2026-01-15T10:00:00Z";
/// Un instant du deuxième trimestre 2025 : sa période est provisoire.
const PENDANT_T2_2025: &str = "2025-05-20T10:00:00Z";

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

struct Ctx {
    seeded: SeededCompany,
    base_url: String,
    client: reqwest::Client,
    admin: String,
    tva_due: i64,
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

fn instant(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Un serveur sur la base, horloge arrêtée sur `quand` ; rend son adresse.
async fn servir(pool: &MySqlPool, quand: &str) -> String {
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
    let state = common::horloge::avec_horloge(state, instant(quand));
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
    format!("http://{addr}")
}

async fn compte(pool: &MySqlPool, company_id: i64, numero: &str, typ: &str, role: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, role) \
         VALUES (?, ?, 'Compte fictif', ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .bind(typ)
    .bind(role)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// La société semée, un compte de TVA due, un serveur à l'horloge `quand`, et
/// le jeton de session de l'administrateur.
async fn setup(pool: &MySqlPool, quand: &str) -> Ctx {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    let tva_due = compte(pool, seeded.company_id, "2200", "Liability", "VatPayable").await;
    let base_url = servir(pool, quand).await;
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
        tva_due,
    }
}

/// Inscrit la société dès `du` et règle 2025 (effective, trimestrielle,
/// convenues).
async fn inscrire(pool: &MySqlPool, company_id: i64, du: NaiveDate) {
    let mut tx = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut tx,
        company_id,
        &VatRegistrationFields {
            registered_from: du,
            registered_to: None,
            vat_number: "CHE109322551".into(),
        },
    )
    .await
    .unwrap();
    vat_settings::create_year_in_tx(
        &mut tx,
        company_id,
        &ReglageAnnee {
            year: 2025,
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
    tx.commit().await.unwrap();
}

/// Un code TVA ; rend son identifiant.
async fn code(
    pool: &MySqlPool,
    company_id: i64,
    (code, juridiction): (&str, &str),
    kind: &str,
    form_box: Option<i16>,
    categorie: Option<&str>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
         rate_category, valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, ?, ?, 'Libellé fictif', ?, ?, ?, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(juridiction)
    .bind(code)
    .bind(kind)
    .bind(form_box)
    .bind(categorie)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn vat(code_id: i64, role: &str, group: i64) -> Value {
    json!({ "codeId": code_id, "role": role, "group": group })
}

/// Saisit une écriture par l'API ; rend son identifiant.
async fn saisir(c: &Ctx, corps: Value) -> i64 {
    let resp = c
        .client
        .post(format!("{}/api/v1/journal-entries", c.base_url))
        .bearer_auth(&c.admin)
        .json(&corps)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let body: Value = resp.json().await.unwrap();
    assert_eq!(status, 201, "saisie refusée : {body}");
    body["id"].as_i64().unwrap()
}

/// Une vente CH : débiteur 1100, produit 3000 (base), TVA due (tax).
fn vente(c: &Ctx, date: &str, x: i64, base: &str, tva: &str) -> Value {
    let a = &c.seeded.accounts;
    let total = base.parse::<Decimal>().unwrap() + tva.parse::<Decimal>().unwrap();
    json!({
        "entryDate": date,
        "journal": "OD",
        "description": format!("vente {date}"),
        "lines": [
            { "accountId": a["1100"], "debit": total.to_string(), "credit": "0" },
            { "accountId": a["3000"], "debit": "0", "credit": base, "vat": vat(x, "base", 1) },
            { "accountId": c.tva_due, "debit": "0", "credit": tva, "vat": vat(x, "tax", 1) },
        ],
    })
}

/// Une vente de 100 + 8.10 codée `x`, posée par **SQL direct** à `date` (montage
/// que les contrôles de fond refusent : jour non inscrit, impôt sur un code sans
/// impôt).
async fn vente_par_sql(pool: &MySqlPool, c: &Ctx, date: &str, x: i64) {
    let cid = c.seeded.company_id;
    let numero: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(entry_number), 0) + 1000 FROM journal_entries \
         WHERE company_id = ? AND fiscal_year_id = ?",
    )
    .bind(cid)
    .bind(c.seeded.fiscal_year_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let e: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, ?, 'OD', 'Écriture fictive') RETURNING id",
    )
    .bind(cid)
    .bind(c.seeded.fiscal_year_id)
    .bind(numero)
    .bind(date)
    .fetch_one(pool)
    .await
    .unwrap();
    let a = &c.seeded.accounts;
    for (rang, (compte, debit, credit, role)) in [
        (a["1100"], "108.10", "0", None),
        (a["3000"], "0", "100.00", Some("base")),
        (c.tva_due, "0", "8.10", Some("tax")),
    ]
    .into_iter()
    .enumerate()
    {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
             vat_code_id, vat_role, vat_group) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(e)
        .bind(compte)
        .bind(rang as i32 + 1)
        .bind(debit)
        .bind(credit)
        .bind(role.map(|_| x))
        .bind(role)
        .bind(role.map(|_| 1i16))
        .execute(pool)
        .await
        .unwrap();
    }
}

/// Une réponse : statut, en-têtes utiles, corps brut.
struct Reponse {
    status: u16,
    content_type: String,
    disposition: String,
    corps: Vec<u8>,
}

async fn get_brut(c: &Ctx, bearer: &str, chemin: &str) -> Reponse {
    let resp = c
        .client
        .get(format!("{}{chemin}", c.base_url))
        .bearer_auth(bearer)
        .send()
        .await
        .unwrap();
    let entete = |n: &str| {
        resp.headers()
            .get(n)
            .map(|v| v.to_str().unwrap().to_string())
            .unwrap_or_default()
    };
    let (content_type, disposition) = (entete("content-type"), entete("content-disposition"));
    Reponse {
        status: resp.status().as_u16(),
        content_type,
        disposition,
        corps: resp.bytes().await.unwrap().to_vec(),
    }
}

async fn export(c: &Ctx, chemin: &str) -> Reponse {
    get_brut(c, &c.admin, chemin).await
}

fn json_de(r: &Reponse) -> Value {
    serde_json::from_slice(&r.corps).unwrap_or(Value::Null)
}

async fn nombre_de_traces(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// La dernière trace : `(action, actor_type, actor_api_key_id, details)`.
async fn derniere_trace(pool: &MySqlPool) -> (String, String, Option<i64>, Value) {
    let (action, actor_type, cle, details): (String, String, Option<i64>, Vec<u8>) =
        sqlx::query_as(
            "SELECT action, actor_type, actor_api_key_id, details_json FROM audit_log \
             ORDER BY id DESC LIMIT 1",
        )
        .fetch_one(pool)
        .await
        .unwrap();
    (
        action,
        actor_type,
        cle,
        serde_json::from_slice(&details).unwrap(),
    )
}

/// Les enregistrements du CSV (BOM retiré), en-tête compris.
fn enregistrements(corps: &[u8]) -> Vec<Vec<String>> {
    assert_eq!(&corps[..3], b"\xEF\xBB\xBF", "BOM");
    let mut r = csv::ReaderBuilder::new()
        .delimiter(b';')
        .has_headers(false)
        .from_reader(&corps[3..]);
    r.records()
        .map(|r| r.unwrap().iter().map(str::to_string).collect())
        .collect()
}

fn dec_de(v: &Value) -> Decimal {
    v.as_str()
        .map(|s| s.parse().unwrap())
        .unwrap_or_else(|| v.to_string().parse().unwrap())
}

const CHEMIN_T2: &str = "/api/v1/vat-periods/2025/2/form/export";

/// Un texte tel que l'extracteur le relit : il décode chaque octet WinAnsi en
/// Latin-1, si bien que les signes de 0x80 à 0x9F (tiret cadratin,
/// apostrophe typographique, guillemets, `„`, `Œ`…) se relisent comme le
/// caractère de même code. La table est celle de cp1252 en entier ; seule
/// l'ellipse (0x85) n'y figure pas : l'extracteur la normalise déjà en `…`.
fn comme_relu(s: &str) -> String {
    const SPECIAUX: [(char, u8); 26] = [
        ('€', 0x80),
        ('‚', 0x82),
        ('ƒ', 0x83),
        ('„', 0x84),
        ('†', 0x86),
        ('‡', 0x87),
        ('ˆ', 0x88),
        ('‰', 0x89),
        ('Š', 0x8A),
        ('‹', 0x8B),
        ('Œ', 0x8C),
        ('Ž', 0x8E),
        ('‘', 0x91),
        ('’', 0x92),
        ('“', 0x93),
        ('”', 0x94),
        ('•', 0x95),
        ('–', 0x96),
        ('—', 0x97),
        ('˜', 0x98),
        ('™', 0x99),
        ('š', 0x9A),
        ('›', 0x9B),
        ('œ', 0x9C),
        ('ž', 0x9E),
        ('Ÿ', 0x9F),
    ];
    s.chars()
        .map(|c| {
            SPECIAUX
                .iter()
                .find(|(x, _)| *x == c)
                .map_or(c, |(_, b)| char::from(*b))
        })
        .collect()
}

// ---------------------------------------------------------------------------
// AC-1 — ordre des contrôles
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_format_passe_d_abord(pool: MySqlPool) {
    let c = setup(&pool, APRES_2025).await;
    // Année non réglée : le format invalide passe avant le refus 409.
    for q in ["", "?format=xlsx", "?format=PDF", "?format="] {
        let r = export(&c, &format!("{CHEMIN_T2}{q}")).await;
        assert_eq!(r.status, 400, "{q}");
        assert_eq!(json_de(&r)["error"]["code"], "VALIDATION_ERROR", "{q}");
        assert!(
            json_de(&r)["error"]["message"]
                .as_str()
                .unwrap()
                .contains("format"),
            "{q} : le refus nomme le format"
        );
    }
    // `year` illisible avec un format invalide : le format d'abord.
    let r = export(&c, "/api/v1/vat-periods/abc/2/form/export?format=xlsx").await;
    assert_eq!(r.status, 400);
    assert!(
        json_de(&r)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("format")
    );
    // `year` illisible ou hors bornes avec un format valide : 400 qui nomme `year`.
    for annee in ["abc", "999", "10000", "-2025"] {
        let r = export(
            &c,
            &format!("/api/v1/vat-periods/{annee}/2/form/export?format=pdf"),
        )
        .await;
        assert_eq!(r.status, 400, "{annee}");
        assert!(
            json_de(&r)["error"]["message"]
                .as_str()
                .unwrap()
                .contains("year"),
            "{annee} : {}",
            json_de(&r)
        );
    }
    // Année non réglée, format valide : le refus 409 n'est pas masqué.
    for f in ["pdf", "csv"] {
        let r = export(&c, &format!("{CHEMIN_T2}?format={f}")).await;
        assert_eq!(r.status, 409, "{f}");
        let b = json_de(&r);
        assert_eq!(b["error"]["code"], "VAT_FORM_UNAVAILABLE");
        assert_eq!(b["error"]["details"]["reason"], "year_not_set");
    }
    // Période inexistante : 404.
    inscrire(&pool, c.seeded.company_id, d(2020, 1, 1)).await;
    let r = export(&c, "/api/v1/vat-periods/2025/9/form/export?format=pdf").await;
    assert_eq!(r.status, 404);
    assert_eq!(json_de(&r)["error"]["code"], "VAT_PERIOD_NOT_FOUND");
}

// ---------------------------------------------------------------------------
// AC-1, AC-2, AC-3 — réponse, nom, trace
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn pdf_et_csv_leurs_en_tetes_leur_nom_et_leur_trace(pool: MySqlPool) {
    let c = setup(&pool, APRES_2025).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1)).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    saisir(&c, vente(&c, "2025-05-02", normal, "1000.00", "81.00")).await;

    for (f, ct) in [
        ("pdf", "application/pdf"),
        ("csv", "text/csv; charset=utf-8"),
    ] {
        let avant = nombre_de_traces(&pool).await;
        let r = export(&c, &format!("{CHEMIN_T2}?format={f}")).await;
        assert_eq!(r.status, 200, "{f}");
        assert_eq!(r.content_type, ct);
        assert!(
            r.disposition
                .contains("filename*=UTF-8'fr-CH'kesh-decompte-tva-")
                && r.disposition
                    .contains(&format!("-2025-04-01_2025-06-30.{f}")),
            "{}",
            r.disposition
        );
        assert!(!r.disposition.contains("provisoire"), "{}", r.disposition);
        assert_eq!(nombre_de_traces(&pool).await, avant + 1, "{f}");
        let (action, actor, cle, details) = derniere_trace(&pool).await;
        assert_eq!(
            (action.as_str(), actor.as_str(), cle),
            ("report.exported", "user", None)
        );
        assert_eq!(
            details,
            json!({ "report_type": "vat-form", "format": f, "year": 2025, "period": 2,
                "period_start": "2025-04-01", "period_end": "2025-06-30" })
        );
    }
    let pdf = export(&c, &format!("{CHEMIN_T2}?format=pdf")).await;
    assert!(pdf.corps.starts_with(b"%PDF-1."));

    // Clé d'API : la trace est attribuée à la clé.
    let (cle_id, jeton) =
        common::create_key_via_http(&c.client, &c.base_url, &c.admin, "lecture", "read").await;
    for f in ["pdf", "csv"] {
        let r = get_brut(&c, &jeton, &format!("{CHEMIN_T2}?format={f}")).await;
        assert_eq!(r.status, 200, "{f}");
        let (action, actor, cle, details) = derniere_trace(&pool).await;
        assert_eq!(
            (action.as_str(), actor.as_str(), cle),
            ("report.exported", "api_key", Some(cle_id))
        );
        assert_eq!(details["format"], f);
    }

    // Aucun refus n'écrit de trace.
    let avant = nombre_de_traces(&pool).await;
    for chemin in [
        format!("{CHEMIN_T2}?format=xlsx"),
        "/api/v1/vat-periods/abc/2/form/export?format=pdf".to_string(),
        "/api/v1/vat-periods/2025/9/form/export?format=csv".to_string(),
        "/api/v1/vat-periods/2019/1/form/export?format=pdf".to_string(),
    ] {
        let r = export(&c, &chemin).await;
        assert!(
            [400, 404, 409].contains(&r.status),
            "{chemin} : {}",
            r.status
        );
    }
    assert_eq!(
        nombre_de_traces(&pool).await,
        avant,
        "aucune trace attendue"
    );
}

/// Période provisoire (horloge arrêtée dans le trimestre) : suffixe
/// `-provisoire` au nom, mention au PDF.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_periode_provisoire_le_dit(pool: MySqlPool) {
    let c = setup(&pool, PENDANT_T2_2025).await;
    inscrire(&pool, c.seeded.company_id, d(2020, 1, 1)).await;
    let r = export(&c, &format!("{CHEMIN_T2}?format=csv")).await;
    assert_eq!(r.status, 200);
    assert!(
        r.disposition
            .contains("-2025-04-01_2025-06-30-provisoire.csv"),
        "{}",
        r.disposition
    );
    let r = export(&c, &format!("{CHEMIN_T2}?format=pdf")).await;
    let texte = lignes(&r.corps).join("\n");
    assert!(texte.contains("Provisoire"), "{texte}");
}

/// Un avertissement **bloquant** (ligne `tax` datée d'avant l'inscription) :
/// l'export rend quand même 200, en PDF (qui le dit) et en CSV (qui porte le
/// code sur la ligne).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_avertissement_bloquant_n_empeche_pas_l_export(pool: MySqlPool) {
    let c = setup(&pool, APRES_2025).await;
    let cid = c.seeded.company_id;
    // Inscrite dès le 1er mai : une vente du 10 avril tombe avant l'inscription.
    inscrire(&pool, cid, d(2025, 5, 1)).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    // Une ligne de TVA d'un jour non inscrit ne se saisit pas par l'API : SQL direct.
    vente_par_sql(&pool, &c, "2025-04-10", normal).await;
    let (s, f) = {
        let r = export(&c, "/api/v1/vat-periods/2025/2/form").await;
        (r.status, json_de(&r))
    };
    assert_eq!(s, 200);
    assert!(
        f["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w["code"] == "VAT_FORM_LINE_OUTSIDE_REGISTRATION" && w["blocking"] == true),
        "montage : avertissement bloquant attendu : {f}"
    );
    let pdf = export(&c, &format!("{CHEMIN_T2}?format=pdf")).await;
    assert_eq!(pdf.status, 200);
    let texte = lignes(&pdf.corps).join("\n");
    assert!(texte.contains("avant le dépôt"), "{texte}");
    let csv = export(&c, &format!("{CHEMIN_T2}?format=csv")).await;
    assert_eq!(csv.status, 200);
    let recs = enregistrements(&csv.corps);
    assert!(
        recs.iter()
            .any(|r| r[16].contains("VAT_FORM_LINE_OUTSIDE_REGISTRATION")),
        "{recs:?}"
    );
}

// ---------------------------------------------------------------------------
// AC-6 — le CSV contre le JSON, le filtre `CH`
// ---------------------------------------------------------------------------

/// Les sommes du CSV par (`Chiffre`, `Taux`, `Partie`) sont celles du
/// formulaire JSON de la même période ; une écriture d'un code `DE` n'a aucun
/// enregistrement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_csv_redonne_le_formulaire_sans_les_lignes_etrangeres(pool: MySqlPool) {
    let c = setup(&pool, APRES_2025).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1)).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let reduit = code(&pool, cid, ("VR", "CH"), "sale", None, Some("reduced")).await;
    let export_ch = code(&pool, cid, ("EX", "CH"), "sale", Some(220), None).await;
    let achat = code(
        &pool,
        cid,
        ("IP", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let impot_prealable = compte(&pool, cid, "1170", "Asset", "VatRecoverable").await;
    saisir(&c, vente(&c, "2025-04-03", normal, "1000.00", "81.00")).await;
    saisir(&c, vente(&c, "2025-05-03", reduit, "200.00", "5.20")).await;
    let a = &c.seeded.accounts;
    saisir(
        &c,
        json!({ "entryDate": "2025-05-04", "journal": "OD", "description": "exportation",
            "lines": [
                { "accountId": a["1100"], "debit": "300.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "300.00", "vat": vat(export_ch, "base", 1) } ] }),
    )
    .await;
    saisir(
        &c,
        json!({ "entryDate": "2025-05-05", "journal": "Achats", "description": "achat",
            "lines": [
                { "accountId": a["4000"], "debit": "200.00", "credit": "0", "vat": vat(achat, "base", 1) },
                { "accountId": impot_prealable, "debit": "16.20", "credit": "0", "vat": vat(achat, "tax", 1) },
                { "accountId": a["2000"], "debit": "0", "credit": "216.20" } ] }),
    )
    .await;
    // L'écriture d'un code `DE` (patron du test `DE` de 83-1b).
    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Normal DE', 19.00, '2020-01-01')",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let vente_de = code(&pool, cid, ("VDE", "DE"), "sale", None, Some("normal")).await;
    let due_de = compte(&pool, cid, "2210", "Liability", "ForeignVatPayable").await;
    let entree_de = saisir(
        &c,
        json!({ "entryDate": "2025-05-06", "journal": "OD", "description": "vente DE",
            "lines": [
                { "accountId": a["1100"], "debit": "119.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00", "vat": vat(vente_de, "base", 1) },
                { "accountId": due_de, "debit": "0", "credit": "19.00", "vat": vat(vente_de, "tax", 1) } ] }),
    )
    .await;

    let f = json_de(&export(&c, "/api/v1/vat-periods/2025/2/form").await);
    let r = export(&c, &format!("{CHEMIN_T2}?format=csv")).await;
    assert_eq!(r.status, 200);
    let recs = enregistrements(&r.corps);
    assert_eq!(recs[0][0], "Chiffre");
    let corps = &recs[1..];
    assert!(
        !corps.iter().any(|r| r[18] == entree_de.to_string()),
        "aucun enregistrement de l'écriture DE"
    );
    let mut sommes: BTreeMap<(u16, Option<Decimal>, String), Decimal> = BTreeMap::new();
    for r in corps.iter().filter(|r| !r[0].is_empty()) {
        let taux = (!r[1].is_empty()).then(|| r[1].parse::<Decimal>().unwrap());
        *sommes
            .entry((r[0].parse().unwrap(), taux, r[2].clone()))
            .or_default() += r[3].parse::<Decimal>().unwrap();
    }
    assert!(sommes.len() >= 6, "{sommes:?}");
    for ((chiffre, taux, partie), somme) in &sommes {
        let attendu = match taux {
            None => f["figures"]
                .as_array()
                .unwrap()
                .iter()
                .find(|x| x["box"] == *chiffre)
                .map(|x| dec_de(&x["amount"]))
                .expect("chiffre de figures"),
            Some(t) => {
                let l = f["suppliesPerRate"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .chain(f["acquisitions"].as_array().unwrap())
                    .find(|l| l["box"] == *chiffre && dec_de(&l["rate"]) == *t)
                    .expect("ligne par taux");
                dec_de(&l[if partie == "base" { "base" } else { "tax" }])
            }
        };
        assert_eq!(*somme, attendu, "{chiffre} {taux:?} {partie}");
    }
    // Sens inverse : chaque montant non nul du formulaire (hors totaux calculés
    // du CSV : 289, 299, 500, 510) a ses enregistrements au CSV.
    for x in f["figures"].as_array().unwrap() {
        let chiffre = x["box"].as_u64().unwrap() as u16;
        if [289, 299, 500, 510].contains(&chiffre) || dec_de(&x["amount"]).is_zero() {
            continue;
        }
        assert!(
            sommes.keys().any(|(c, t, _)| *c == chiffre && t.is_none()),
            "le chiffre {chiffre} du formulaire n'a aucun enregistrement : {sommes:?}"
        );
    }
    for l in f["suppliesPerRate"]
        .as_array()
        .unwrap()
        .iter()
        .chain(f["acquisitions"].as_array().unwrap())
    {
        let chiffre = l["box"].as_u64().unwrap() as u16;
        let taux = dec_de(&l["rate"]);
        for (partie, cle) in [("base", "base"), ("tax", "tax")] {
            if dec_de(&l[cle]).is_zero() {
                continue;
            }
            assert!(
                sommes.contains_key(&(chiffre, Some(taux), partie.to_string())),
                "{chiffre} {taux} {partie} du formulaire sans enregistrement : {sommes:?}"
            );
        }
    }
    // Les lignes listées par le CSV sont celles du formulaire.
    let du_json: std::collections::BTreeSet<String> = f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["lineId"].to_string())
        .collect();
    let du_csv: std::collections::BTreeSet<String> = corps.iter().map(|r| r[17].clone()).collect();
    assert_eq!(du_csv, du_json);
}

// ---------------------------------------------------------------------------
// Isolement par société et rôle Consultation
// ---------------------------------------------------------------------------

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

/// L'export de la société A ne porte ni le numéro TVA, ni l'écriture, ni la
/// ligne d'une société B (inscrite, avec une écriture sur la même période) ; un
/// utilisateur en `Consultation` exporte les deux formats.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_export_ignore_une_autre_societe_et_la_consultation_exporte(pool: MySqlPool) {
    let c = setup(&pool, APRES_2025).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1)).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let entree_a = saisir(&c, vente(&c, "2025-05-02", normal, "1000.00", "81.00")).await;

    // La société B : numéro TVA propre, un code, une écriture au T2 2025.
    let b: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut tx,
        b,
        &VatRegistrationFields {
            registered_from: d(2020, 1, 1),
            registered_to: None,
            vat_number: "CHE222333444".into(),
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let exercice_b: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice B 2025', '2025-01-01', '2025-12-31', 'Open') RETURNING id",
    )
    .bind(b)
    .fetch_one(&pool)
    .await
    .unwrap();
    let code_b = code(&pool, b, ("V", "CH"), "sale", None, Some("normal")).await;
    let mut comptes_b = Vec::new();
    for (numero, typ) in [("1100", "Asset"), ("3000", "Revenue")] {
        comptes_b.push(
            sqlx::query_scalar::<_, i64>(
                "INSERT INTO accounts (company_id, number, name, account_type) \
                 VALUES (?, ?, 'Compte fictif de B', ?) RETURNING id",
            )
            .bind(b)
            .bind(numero)
            .bind(typ)
            .fetch_one(&pool)
            .await
            .unwrap(),
        );
    }
    let (creance_b, produit_b) = (comptes_b[0], comptes_b[1]);
    let entree_b: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 1, '2025-05-03', 'OD', 'Écriture de B') RETURNING id",
    )
    .bind(b)
    .bind(exercice_b)
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut lignes_b: Vec<i64> = Vec::new();
    for (rang, (compte, debit, credit, role)) in [
        (creance_b, "500.00", "0", None),
        (produit_b, "0", "500.00", Some("base")),
    ]
    .into_iter()
    .enumerate()
    {
        lignes_b.push(
            sqlx::query_scalar(
                "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, \
                 credit, vat_code_id, vat_role, vat_group) VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
                 RETURNING id",
            )
            .bind(entree_b)
            .bind(compte)
            .bind(rang as i32 + 1)
            .bind(debit)
            .bind(credit)
            .bind(role.map(|_| code_b))
            .bind(role)
            .bind(role.map(|_| 1i16))
            .fetch_one(&pool)
            .await
            .unwrap(),
        );
    }

    let consultation = users::create(
        &pool,
        NewUser {
            username: "consultation".into(),
            password_hash: kesh_api::auth::password::hash_password("password123").unwrap(),
            role: Role::Consultation,
            active: true,
            company_id: cid,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let jwt = forge_jwt(consultation, "Consultation", cid);
    for f in ["pdf", "csv"] {
        for (jeton, qui) in [(&c.admin, "admin"), (&jwt, "consultation")] {
            let r = get_brut(&c, jeton, &format!("{CHEMIN_T2}?format={f}")).await;
            assert_eq!(r.status, 200, "{qui} {f}");
            if f == "csv" {
                let recs = enregistrements(&r.corps);
                let corps = &recs[1..];
                assert!(
                    corps.iter().any(|r| r[18] == entree_a.to_string()),
                    "{qui} : l'écriture de A manque"
                );
                for r in corps {
                    assert_ne!(r[18], entree_b.to_string(), "{qui} : écriture de B");
                    assert!(
                        !lignes_b.iter().any(|l| r[17] == l.to_string()),
                        "{qui} : ligne de B"
                    );
                }
            } else {
                let texte = lignes(&r.corps).join("\n");
                assert!(texte.contains("CHE-109.322.551"), "{qui} : {texte}");
                assert!(!texte.contains("222.333.444"), "{qui} : {texte}");
                assert!(!texte.contains("222333444"), "{qui} : {texte}");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// AC-5 — la langue de la comptabilité
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_pdf_est_dans_la_langue_de_la_comptabilite(pool: MySqlPool) {
    let c = setup(&pool, APRES_2025).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1)).await;
    let i18n = kesh_i18n::I18nBundle::load(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("kesh-i18n/locales")
            .as_path(),
    )
    .unwrap();
    for (langue, locale, slug) in [
        ("DE", "de-CH", "mwst-abrechnung"),
        ("FR", "fr-CH", "decompte-tva"),
        ("EN", "en-CH", "vat-settlement"),
    ] {
        sqlx::query("UPDATE companies SET accounting_language = ? WHERE id = ?")
            .bind(langue)
            .bind(cid)
            .execute(&pool)
            .await
            .unwrap();
        let r = export(&c, &format!("{CHEMIN_T2}?format=pdf")).await;
        assert_eq!(r.status, 200, "{langue}");
        assert!(
            r.disposition
                .contains(&format!("filename*=UTF-8'{locale}'kesh-{slug}-")),
            "{langue} : {}",
            r.disposition
        );
        let texte = lignes(&r.corps).join("\n");
        let loc = kesh_i18n::Locale::from(locale);
        for cle in ["vat-form-pdf-title", "vat-codes-box-220"] {
            let attendu = comme_relu(&i18n.format(&loc, cle, None));
            assert!(
                texte.contains(&attendu),
                "{langue} : « {attendu} » absent : {texte}"
            );
        }
    }
    // Le titre allemand n'est pas le titre français.
    assert_ne!(
        i18n.format(
            &kesh_i18n::Locale::from("de-CH"),
            "vat-form-pdf-title",
            None
        ),
        i18n.format(
            &kesh_i18n::Locale::from("fr-CH"),
            "vat-form-pdf-title",
            None
        )
    );
}

// ---------------------------------------------------------------------------
// Recette visuelle (T6) — hors CI
// ---------------------------------------------------------------------------

/// **Ignoré** : écrit, sous `KESH_CAPTURES_DIR` (répertoire hors dépôt), les PDF
/// de la recette visuelle — période close à deux taux de vente et acquisition à
/// deux taux (`fr-CH`, puis `de-CH`), période provisoire à avertissement
/// bloquant. Lancé à la main (`--run-ignored only`) ; ne contrôle que les statuts.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
#[ignore = "recette visuelle : écrit des PDF sous KESH_CAPTURES_DIR"]
async fn captures_de_la_recette_visuelle(pool: MySqlPool) {
    let Ok(dossier) = std::env::var("KESH_CAPTURES_DIR") else {
        return;
    };
    let dossier = std::path::PathBuf::from(dossier);
    let c = setup(&pool, APRES_2025).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1)).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let reduit = code(&pool, cid, ("VR", "CH"), "sale", None, Some("reduced")).await;
    saisir(&c, vente(&c, "2025-04-03", normal, "12500.00", "1012.50")).await;
    saisir(&c, vente(&c, "2025-05-03", reduit, "800.00", "20.80")).await;
    let a = &c.seeded.accounts;
    let impot_prealable = compte(&pool, cid, "1170", "Asset", "VatRecoverable").await;
    for (nom, cat, tva) in [("AQN", "normal", "8.10"), ("AQR", "reduced", "2.60")] {
        let x = code(&pool, cid, (nom, "CH"), "acquisition", None, Some(cat)).await;
        saisir(
            &c,
            json!({ "entryDate": "2025-05-10", "journal": "OD", "description": "acquisition",
                "lines": [
                    { "accountId": a["4000"], "debit": "100.00", "credit": "0", "vat": vat(x, "base", 1) },
                    { "accountId": impot_prealable, "debit": tva, "credit": "0", "vat": vat(x, "tax", 1) },
                    { "accountId": c.tva_due, "debit": "0", "credit": tva, "vat": vat(x, "tax", 1) },
                    { "accountId": a["2000"], "debit": "0", "credit": "100.00" } ] }),
        )
        .await;
    }
    for (langue, fichier) in [("FR", "close-fr.pdf"), ("DE", "close-de.pdf")] {
        sqlx::query("UPDATE companies SET accounting_language = ? WHERE id = ?")
            .bind(langue)
            .bind(cid)
            .execute(&pool)
            .await
            .unwrap();
        let r = export(&c, &format!("{CHEMIN_T2}?format=pdf")).await;
        assert_eq!(r.status, 200);
        std::fs::write(dossier.join(fichier), &r.corps).unwrap();
    }
    sqlx::query("UPDATE companies SET accounting_language = 'FR' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    // Période provisoire : un second serveur, horloge dans le trimestre ; une
    // ligne de TVA sur un code sans impôt (exportation), avertie, bloquante.
    let exportation = code(&pool, cid, ("EX", "CH"), "sale", Some(220), None).await;
    vente_par_sql(&pool, &c, "2025-05-12", exportation).await;
    let provisoire = Ctx {
        base_url: servir(&pool, PENDANT_T2_2025).await,
        ..c
    };
    let r = export(&provisoire, &format!("{CHEMIN_T2}?format=pdf")).await;
    assert_eq!(r.status, 200);
    std::fs::write(dossier.join("provisoire-avertie-fr.pdf"), &r.corps).unwrap();
}

/// Story 85-8a1 (AC-6, M-C4) — une vente codée d'un code d'achat sur un compte
/// de produit : le formulaire JSON la signale par ligne
/// (`VAT_FORM_PURCHASE_CODE_ON_REVENUE`, non bloquant), le PDF en porte le titre
/// et le CSV le code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s8a1_un_code_d_achat_sur_un_produit_est_signale_au_decompte(pool: MySqlPool) {
    let c = setup(&pool, APRES_2025).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1)).await;
    let achat = code(&pool, cid, ("AF", "CH"), "purchase", None, None).await;
    let a = &c.seeded.accounts;
    let id = saisir(
        &c,
        json!({ "entryDate": "2025-05-02", "journal": "OD", "description": "vente codée d'achat",
            "lines": [
                { "accountId": a["1100"], "debit": "40.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "40.00", "vat": vat(achat, "base", 1) } ] }),
    )
    .await;
    let f = json_de(&export(&c, "/api/v1/vat-periods/2025/2/form").await);
    let ligne: i64 = sqlx::query_scalar(
        "SELECT id FROM journal_entry_lines WHERE entry_id = ? AND vat_code_id IS NOT NULL",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        f["warnings"],
        json!([{ "code": "VAT_FORM_PURCHASE_CODE_ON_REVENUE", "lineId": ligne,
            "blocking": false }]),
        "{f}"
    );
    let pdf = export(&c, &format!("{CHEMIN_T2}?format=pdf")).await;
    assert_eq!(pdf.status, 200);
    let texte = lignes(&pdf.corps).join(" ");
    let texte = texte.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        texte.contains("Une ligne de produit porte un code"),
        "titre au PDF : {texte}"
    );
    let csv = export(&c, &format!("{CHEMIN_T2}?format=csv")).await;
    assert_eq!(csv.status, 200);
    assert!(
        enregistrements(&csv.corps)
            .iter()
            .any(|r| r[16].contains("VAT_FORM_PURCHASE_CODE_ON_REVENUE")),
        "CSV"
    );
}
