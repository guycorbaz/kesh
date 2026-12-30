//! Story 84-5 — la concordance annuelle de la TVA, **par HTTP** :
//! `GET /api/v1/vat-returns/annual-reconciliation?year=`, `POST
//! /api/v1/vat-returns` avec `kind = annual`, le dépôt (accusé
//! d'irréversibilité, périmé, regel des périodes rouvertes), le XML de type 3,
//! le gel après le dépôt et la réouverture qui avertit.
//!
//! - AC-10 : la lecture et ses cas ; AC-11 : la création et ses refus ;
//! - AC-12 : le dépôt, le périmé, la regel ; AC-13, AC-14 : lecture, XML ;
//! - AC-15 : après la concordance ; AC-16 : concurrence ; AC-17 : gel et
//!   cohérence ; AC-18 : sociétés et rôles.
//!
//! Montage : `common::tva` et `common::xml_tva`. Codes créés par genre,
//! chiffre, catégorie et juridiction — aucun nom du jeu suisse. Horloge
//! arrêtée (l'année 2025 terminée) ; une réouverture après le dépôt se fait par
//! un second serveur à une horloge postérieure. Fixtures fictives. Pré-requis :
//! MariaDB démarré.

mod common;

use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

use common::audit_traces::create_key_via_http;
use common::tva::*;
use common::xml_tva::valeur;

/// L'année 2025 est terminée ; le dépôt de ses périodes est possible.
const INSTANT: &str = "2026-03-15T10:00:00Z";
/// Une horloge postérieure, pour rouvrir après le dépôt de la concordance.
const PLUS_TARD: &str = "2026-03-16T10:00:00Z";

const CONCORDANCE: &str = "/api/v1/vat-returns/annual-reconciliation?year=2025";

struct Codes {
    normal: i64,
}

async fn monter_a(pool: &MySqlPool, a: &str) -> (Ctx, Codes) {
    let c = setup_a(pool, Some(instant(a))).await;
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    common::xml_tva::uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    (c, Codes { normal })
}

async fn monter(pool: &MySqlPool) -> (Ctx, Codes) {
    monter_a(pool, INSTANT).await
}

async fn req(
    c: &Ctx,
    base: &str,
    jeton: &str,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    let mut r = c
        .client
        .request(methode, format!("{base}{chemin}"))
        .bearer_auth(jeton);
    if let Some(b) = corps {
        r = r.json(&b);
    }
    let resp = r.send().await.unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    (
        status,
        serde_json::from_str(&text).unwrap_or(Value::String(text)),
    )
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    req(
        c,
        &c.base_url,
        &c.admin,
        reqwest::Method::POST,
        chemin,
        Some(corps),
    )
    .await
}

async fn lire(c: &Ctx) -> Value {
    let (s, b) = get(c, CONCORDANCE).await;
    assert_eq!(s, 200, "{b}");
    b
}

/// Le décompte initial d'une période de 2025, déposé ; rend `(id, version)`.
async fn deposer_initial(c: &Ctx, period: u32) -> (i64, i64) {
    let (s, b) = post(
        c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": period }),
    )
    .await;
    assert_eq!(s, 201, "création : {b}");
    let id = b["id"].as_i64().unwrap();
    let (s, b) = post(
        c,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "dépôt : {b}");
    (id, b["vatReturn"]["version"].as_i64().unwrap())
}

async fn rouvrir_a(c: &Ctx, base: &str, id: i64, version: i64) -> (u16, Value) {
    req(
        c,
        base,
        &c.admin,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{id}/reopen"),
        Some(json!({ "version": version, "motif": "Erreur trouvée à la clôture" })),
    )
    .await
}

async fn creer_concordance(c: &Ctx) -> (u16, Value) {
    post(
        c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 0, "kind": "annual" }),
    )
    .await
}

async fn deposer_concordance(c: &Ctx, id: i64, version: i64, corps: Value) -> (u16, Value) {
    let mut b = corps;
    b["version"] = json!(version);
    post(c, &format!("/api/v1/vat-returns/{id}/file"), b).await
}

async fn traces(pool: &MySqlPool, action: &str) -> Vec<(String, Value)> {
    let lignes: Vec<(String, Vec<u8>)> = sqlx::query_as(
        "SELECT actor_type, details_json FROM audit_log WHERE action = ? ORDER BY id",
    )
    .bind(action)
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .into_iter()
        .map(|(t, d)| (t, serde_json::from_slice(&d).unwrap()))
        .collect()
}

async fn statut(pool: &MySqlPool, id: i64) -> (String, i32) {
    sqlx::query_as("SELECT status, version FROM vat_returns WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// La ligne `vat_returns` en texte, colonne par colonne, hors `status`,
/// `version`, `updated_at`, et ses `vat_return_lines` (comparaison avant/après).
async fn ligne_et_lignes(pool: &MySqlPool, id: i64) -> (Vec<(String, String)>, Vec<String>) {
    let colonnes: Vec<(String,)> = sqlx::query_as(
        "SELECT COLUMN_NAME FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
         AND TABLE_NAME = 'vat_returns' ORDER BY ORDINAL_POSITION",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let mut ligne = Vec::new();
    for (col,) in colonnes {
        if ["status", "version", "updated_at"].contains(&col.as_str()) {
            continue;
        }
        let val: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT CAST(`{col}` AS CHAR) FROM vat_returns WHERE id = ?"
        )))
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();
        ligne.push((col, val.unwrap_or_else(|| "NULL".into())));
    }
    let lignes: Vec<(String,)> = sqlx::query_as(
        "SELECT CONCAT_WS('|', id, journal_entry_id, journal_entry_line_id, form_box, rate, \
         amount, base_amount) FROM vat_return_lines WHERE vat_return_id = ? ORDER BY id",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap();
    assert!(!lignes.is_empty(), "montage : des lignes comptées");
    (ligne, lignes.into_iter().map(|(l,)| l).collect())
}

async fn nombre_de_versions(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM vat_returns")
        .fetch_one(pool)
        .await
        .unwrap()
}

fn codes_des_notices(b: &Value) -> Vec<String> {
    b["notices"]
        .as_array()
        .unwrap_or_else(|| panic!("notices attendues : {b}"))
        .iter()
        .map(|n| n["code"].as_str().unwrap().to_string())
        .collect()
}

fn chiffre(b: &Value, boite: u64) -> &Value {
    b["figures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["box"] == boite)
        .unwrap_or_else(|| panic!("chiffre {boite} absent : {b}"))
}

fn sha256(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

async fn xml(c: &Ctx, id: i64) -> (u16, String, String) {
    let resp = c
        .client
        .get(format!("{}/api/v1/vat-returns/{id}/xml", c.base_url))
        .bearer_auth(&c.admin)
        .send()
        .await
        .unwrap();
    let s = resp.status().as_u16();
    let cd = resp
        .headers()
        .get("content-disposition")
        .map(|h| h.to_str().unwrap().to_string())
        .unwrap_or_default();
    (s, resp.text().await.unwrap(), cd)
}

async fn un_utilisateur(pool: &MySqlPool, company_id: i64, nom: &str, role: Role) -> i64 {
    users::create(
        pool,
        NewUser {
            username: nom.into(),
            password_hash: kesh_api::auth::password::hash_password("password123").unwrap(),
            role,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id
}

/// Les quatre trimestres de 2025 déposés avec une vente chacun ; rend les
/// `(id, version)` des versions déposées.
async fn annee_deposee(c: &Ctx, k: &Codes) -> Vec<(i64, i64)> {
    for date in ["2025-02-03", "2025-05-03", "2025-08-03", "2025-11-03"] {
        saisir(c, vente(c, date, k.normal, "1000.00", "81.00")).await;
    }
    let mut v = Vec::new();
    for p in 1..=4 {
        v.push(deposer_initial(c, p).await);
    }
    v
}

/// L'année déposée, le T2 rouvert et une vente ajoutée dans le T2 ; rend les
/// versions déposées (celle du T2 rouverte).
async fn annee_avec_t2_corrige(c: &Ctx, k: &Codes) -> Vec<(i64, i64)> {
    let mut v = annee_deposee(c, k).await;
    let (t2, ver) = v[1];
    let (s, b) = rouvrir_a(c, &c.base_url, t2, ver).await;
    assert_eq!(s, 200, "{b}");
    v[1] = (t2, b["version"].as_i64().unwrap());
    saisir(c, vente(c, "2025-05-20", k.normal, "500.00", "40.50")).await;
    v
}

// ---------------------------------------------------------------------------
// AC-10 — la lecture
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_lecture_sans_ecart_puis_avec_un_t2_corrige(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_deposee(&c, &k).await;
    let b = lire(&c).await;
    assert_eq!(b["year"], 2025);
    assert_eq!(
        (b["from"].as_str(), b["till"].as_str()),
        (Some("2025-01-01"), Some("2025-12-31"))
    );
    assert!(
        codes_des_notices(&b).contains(&"NO_DIFFERENCE".to_string()),
        "{b}"
    );
    assert!(codes_des_notices(&b).contains(&"PORTAL_IMPORT_UNCONFIRMED".to_string()));
    assert_eq!(b["ready"], false);
    assert_eq!(b["provisional"], false);
    assert_eq!(b["blocking"], json!([]));
    assert_eq!(b["annual"], Value::Null);
    assert_eq!(chiffre(&b, 200)["delta"], "0.0000");
    assert_eq!(chiffre(&b, 200)["declared"], Value::Null);
    assert!(b["deadlines"].as_array().is_some_and(|d| !d.is_empty()));
    assert_eq!(b["periods"].as_array().unwrap().len(), 4);
    assert_eq!(b["periods"][1]["filing"]["status"], "filed");
    assert_eq!(b["periods"][1]["filing"]["currentReturnId"], json!(v[1].0));

    // Une vente ajoutée dans un T2 rouvert.
    let (s, r) = rouvrir_a(&c, &c.base_url, v[1].0, v[1].1).await;
    assert_eq!(s, 200, "{r}");
    saisir(&c, vente(&c, "2025-05-20", k.normal, "500.00", "40.50")).await;
    let b = lire(&c).await;
    assert_eq!(dec_de(&chiffre(&b, 200)["delta"]), "500".parse().unwrap());
    assert_eq!(dec_de(&chiffre(&b, 500)["delta"]), "40.50".parse().unwrap());
    assert_eq!(
        dec_de(&b["totals"]["taxDue"]["delta"]),
        "40.50".parse().unwrap()
    );
    assert_eq!(b["ready"], true, "{b}");
    let n = codes_des_notices(&b);
    assert_eq!(n[0], "PERIOD_REOPENED");
    assert_eq!(b["notices"][0]["params"]["periods"][0]["period"], 2);
    assert!(
        !b["notices"][0]["params"]["periods"][0]["declaredDelta"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(!n.contains(&"NO_DIFFERENCE".to_string()));
    assert_eq!(
        b["lines"].as_array().unwrap().len(),
        3,
        "base au chiffre fixe, base et TVA à la ligne par taux : {b}"
    );
    assert_eq!(b["periods"][1]["filing"]["status"], "reopened");
    assert_eq!(b["periods"][1]["linesDelta"], 3);
    assert!(b["periods"][0]["figures"].as_array().unwrap().is_empty());
    let par_taux = b["suppliesPerRate"].as_array().unwrap();
    assert!(
        par_taux
            .iter()
            .any(|p| dec_de(&p["deltaBase"]) == "500".parse().unwrap())
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_lecture_signale_ce_qui_manque(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    for date in ["2025-02-03", "2025-05-03", "2025-08-03", "2025-11-03"] {
        saisir(&c, vente(&c, date, k.normal, "1000.00", "81.00")).await;
    }
    deposer_initial(&c, 1).await;
    deposer_initial(&c, 2).await;
    let (t4, v4) = deposer_initial(&c, 4).await;
    // T3 absent ; T4 avec un brouillon rectificatif.
    let (s, r) = rouvrir_a(&c, &c.base_url, t4, v4).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = post(
        &c,
        &format!("/api/v1/vat-returns/{t4}/corrections"),
        json!({ "version": r["version"] }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    let brouillon = r["id"].as_i64().unwrap();
    let b = lire(&c).await;
    assert_eq!(b["provisional"], true);
    assert_eq!(b["ready"], false);
    let blocking = b["blocking"].as_array().unwrap();
    assert_eq!(blocking[0]["code"], "period_not_filed");
    assert_eq!(blocking[0]["params"]["periods"], json!([3]));
    assert_eq!(blocking[1]["code"], "period_draft_pending");
    assert_eq!(
        blocking[1]["params"]["periods"],
        json!([{ "period": 4, "returnId": brouillon }])
    );
    assert_eq!(b["periods"][3]["filing"]["draftId"], json!(brouillon));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_lecture_et_ses_refus(pool: MySqlPool) {
    // Année en cours : `year_not_ended`.
    let (c, _) = monter_a(&pool, "2025-11-15T10:00:00Z").await;
    let b = lire(&c).await;
    assert!(
        b["blocking"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["code"] == "year_not_ended" && x["params"]["till"] == "2025-12-31"),
        "{b}"
    );
    assert_eq!(b["provisional"], true);
    // Année non réglée : 409 year_not_set.
    let (s, e) = get(&c, "/api/v1/vat-returns/annual-reconciliation?year=2024").await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_FORM_UNAVAILABLE"), "{e}");
    assert_eq!(e["error"]["details"]["reason"], "year_not_set");
    // `year` absent, illisible ou répété : 400.
    for q in ["", "?year=abc", "?year=2025&year=2025"] {
        let (s, e) = get(&c, &format!("/api/v1/vat-returns/annual-reconciliation{q}")).await;
        assert_eq!(s, 400, "{q} : {e}");
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_lecture_d_une_annee_tdfn_est_servie(pool: MySqlPool) {
    let c = setup_a(&pool, Some(instant(INSTANT))).await;
    let cid = c.seeded.company_id;
    inscrire(
        &pool,
        cid,
        d(2020, 1, 1),
        &[(
            2025,
            kesh_core::accounting::vat_codes::VatMethod::NetTaxRate,
            kesh_core::accounting::vat_settings::VatPeriodicity::HalfYearly,
            kesh_core::accounting::vat_settings::VatConsideration::Agreed,
        )],
    )
    .await;
    // Story 86-5a1 (AC-26) : la TDFN n'est plus un motif — la concordance
    // annuelle et le formulaire d'une période sont servis (le contenu par
    // activité de la concordance annuelle est à 86-5a2).
    let (s, e) = get(&c, CONCORDANCE).await;
    assert_eq!(s, 200, "{e}");
    let (s2, e2) = get(&c, "/api/v1/vat-periods/2025/1/form").await;
    assert_eq!(s2, 200, "{e2}");
    assert_eq!(e2["method"], "net_tax_rate");
}

// ---------------------------------------------------------------------------
// AC-11 — la création
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_creation_et_ses_refus_dans_l_ordre(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    // 1. Forme.
    for corps in [
        json!({ "year": 2025, "period": 1, "kind": "annual" }),
        json!({ "year": 2025, "period": 0 }),
        json!({ "year": 2025, "period": 0, "kind": "initial" }),
    ] {
        let (s, e) = post(&c, "/api/v1/vat-returns", corps.clone()).await;
        assert_eq!(
            (s, code_erreur(&e)),
            (400, "VALIDATION_ERROR"),
            "{corps} : {e}"
        );
        assert!(
            e["error"]["message"].as_str().unwrap().contains("period"),
            "{e}"
        );
    }
    for date in ["2025-02-03", "2025-05-03", "2025-08-03", "2025-11-03"] {
        saisir(&c, vente(&c, date, k.normal, "1000.00", "81.00")).await;
    }
    // 6. Période non déposée.
    deposer_initial(&c, 1).await;
    let (s, e) = creer_concordance(&c).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (409, "VAT_ANNUAL_RECONCILIATION_NOT_READY"),
        "{e}"
    );
    assert_eq!(e["error"]["details"]["reason"], "period_not_filed");
    assert_eq!(
        e["error"]["details"]["periods"].as_array().unwrap().len(),
        3
    );
    let (t2, v2) = deposer_initial(&c, 2).await;
    deposer_initial(&c, 3).await;
    deposer_initial(&c, 4).await;
    // 7. Aucune différence.
    let (s, e) = creer_concordance(&c).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (409, "VAT_ANNUAL_RECONCILIATION_NOT_READY"),
        "{e}"
    );
    assert_eq!(e["error"]["details"]["reason"], "no_difference");
    // 6 (bis). Un brouillon rectificatif en attente.
    let (_, r) = rouvrir_a(&c, &c.base_url, t2, v2).await;
    let (s, brouillon) = post(
        &c,
        &format!("/api/v1/vat-returns/{t2}/corrections"),
        json!({ "version": r["version"] }),
    )
    .await;
    assert_eq!(s, 201, "{brouillon}");
    saisir(&c, vente(&c, "2025-05-20", k.normal, "500.00", "40.50")).await;
    let (s, e) = creer_concordance(&c).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (409, "VAT_ANNUAL_RECONCILIATION_NOT_READY"),
        "{e}"
    );
    assert_eq!(e["error"]["details"]["reason"], "period_draft_pending");
    assert_eq!(
        e["error"]["details"]["periods"][0]["returnId"],
        brouillon["id"]
    );
    // Aucun refus n'écrit ni trace ni ligne.
    let avant = nombre_de_versions(&pool).await;
    let creations = traces(&pool, "vat_return.created").await.len();
    let (s, _) = req(
        &c,
        &c.base_url,
        &c.admin,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-returns/{}", brouillon["id"]),
        Some(json!({ "version": brouillon["version"] })),
    )
    .await;
    assert_eq!(s, 204);
    assert_eq!(nombre_de_versions(&pool).await, avant - 1);
    let _ = creations;
    // Création nominale.
    let (s, a) = creer_concordance(&c).await;
    assert_eq!(s, 201, "{a}");
    assert_eq!(
        (a["kind"].as_str(), a["period"].as_i64()),
        (Some("annual"), Some(0))
    );
    assert_eq!(
        (a["periodStart"].as_str(), a["periodEnd"].as_str()),
        (Some("2025-01-01"), Some("2025-12-31"))
    );
    assert_eq!(a["revision"], 1);
    assert_eq!(dec_de(&chiffre(&a, 200)["amount"]), "500".parse().unwrap());
    assert_eq!(a["annual"]["basis"].as_array().unwrap().len(), 4);
    assert_eq!(a["annual"]["reopenedPeriods"], json!([2]));
    assert_eq!(codes_des_notices(&a)[0], "PERIOD_REOPENED");
    let id = a["id"].as_i64().unwrap();
    let (s, lignes) = get(&c, &format!("/api/v1/vat-returns/{id}/lines")).await;
    assert_eq!(s, 200);
    assert!(!lignes.as_array().unwrap().is_empty());
    let t = traces(&pool, "vat_return.created").await;
    let (_, d) = t.last().unwrap();
    assert_eq!(d["kind"], "annual");
    assert_eq!(d["period"], 0);
    assert_eq!(d["basis"].as_array().unwrap().len(), 4);
    assert_eq!(d["basis"][1]["status"], "reopened");
    assert!(
        d["notices"]
            .as_array()
            .unwrap()
            .contains(&json!("PERIOD_REOPENED"))
    );
    // 5. Brouillon de concordance existant.
    let (s, e) = creer_concordance(&c).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (409, "VAT_RETURN_DRAFT_EXISTS"),
        "{e}"
    );
    assert_eq!(e["error"]["details"]["existingId"], json!(id));
    // La liste de l'année porte la concordance dans `returns`.
    let (_, l) = get(&c, "/api/v1/vat-returns?year=2025").await;
    assert!(
        l["returns"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == json!(id) && r["period"] == 0)
    );
    assert!(
        l["periods"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["number"] != 0)
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_annee_non_finie_refuse_la_creation(pool: MySqlPool) {
    let (c, _) = monter_a(&pool, "2025-11-15T10:00:00Z").await;
    let (s, e) = creer_concordance(&c).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (409, "VAT_RETURN_PERIOD_NOT_ENDED"),
        "{e}"
    );
    assert_eq!(
        e["error"]["details"],
        json!({ "year": 2025, "period": 0, "till": "2025-12-31" })
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_creations_simultanees(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    annee_avec_t2_corrige(&c, &k).await;
    let lancer = || {
        let (url, jeton) = (c.base_url.clone(), c.admin.clone());
        tokio::spawn(async move {
            let r = reqwest::Client::new()
                .post(format!("{url}/api/v1/vat-returns"))
                .bearer_auth(jeton)
                .json(&json!({ "year": 2025, "period": 0, "kind": "annual" }))
                .send()
                .await
                .unwrap();
            (r.status().as_u16(), r.json::<Value>().await.unwrap())
        })
    };
    let (a, b) = (lancer(), lancer());
    let (a, b) = (a.await.unwrap(), b.await.unwrap());
    let mut statuts = [a.0, b.0];
    statuts.sort_unstable();
    assert_eq!(statuts, [201, 409], "{a:?} {b:?}");
    let refus = if a.0 == 409 { &a.1 } else { &b.1 };
    assert_eq!(code_erreur(refus), "VAT_RETURN_DRAFT_EXISTS");
}

// ---------------------------------------------------------------------------
// AC-12 à AC-14 — le dépôt, la regel, le XML de type 3
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_depot_exige_l_accuse_puis_regele_le_t2(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let t2 = v[1].0;
    // Revue de code P1 (L4) : la ligne entière, colonne par colonne, hors
    // `status`, `version`, `updated_at`, et ses lignes comptées.
    let avant_t2 = ligne_et_lignes(&pool, t2).await;
    let (reopened_at_t2, reopen_reason_t2): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT CAST(reopened_at AS CHAR), reopen_reason FROM vat_returns WHERE id = ?",
    )
    .bind(t2)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (s, a) = creer_concordance(&c).await;
    assert_eq!(s, 201, "{a}");
    let (id, version) = (a["id"].as_i64().unwrap(), a["version"].as_i64().unwrap());
    // XML de type 3 avant le dépôt.
    let (s, corps, cd) = xml(&c, id).await;
    assert_eq!(s, 200, "{corps}");
    assert_eq!(valeur(&corps, "typeOfSubmission").as_deref(), Some("3"));
    assert_eq!(
        valeur(&corps, "reportingPeriodFrom").as_deref(),
        Some("2025-01-01")
    );
    assert_eq!(
        valeur(&corps, "reportingPeriodTill").as_deref(),
        Some("2025-12-31")
    );
    assert!(cd.contains("concordance"), "{cd}");
    // Sans accusé : refusé, rien d'écrit.
    for corps in [json!({}), json!({ "acknowledgeIrreversible": false })] {
        let (s, e) = deposer_concordance(&c, id, version, corps).await;
        assert_eq!(
            (s, code_erreur(&e)),
            (409, "VAT_ANNUAL_IRREVERSIBLE"),
            "{e}"
        );
        assert_eq!(e["error"]["details"], json!({ "year": 2025 }));
    }
    assert_eq!(statut(&pool, id).await.0, "draft");
    assert_eq!(statut(&pool, t2).await.0, "reopened");
    // Avec accusé : déposée, le T2 regelé.
    let (s, r) =
        deposer_concordance(&c, id, version, json!({ "acknowledgeIrreversible": true })).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["vatReturn"]["status"], "filed");
    assert_eq!(r["staleAcknowledged"], false);
    assert_eq!(r["booksLock"]["proposedThrough"], "2025-12-31");
    assert_eq!(codes_des_notices(&r)[0], "PERIOD_REOPENED");
    let p = &r["notices"][0]["params"]["periods"][0];
    assert_eq!(p["period"], 2);
    assert!(!p["declaredDelta"].as_array().unwrap().is_empty());
    assert_eq!(
        p["declaredDelta"],
        a["annual"]["basis"][1]["figures"]
            .as_array()
            .map(|f| json!(
                f.iter()
                    .map(|x| json!({ "box": x["box"], "amount": x["delta"] }))
                    .collect::<Vec<_>>()
            ))
            .unwrap()
    );
    let (st, ver) = statut(&pool, t2).await;
    assert_eq!(st, "filed");
    assert_eq!(i64::from(ver), v[1].1 + 1);
    assert_eq!(
        avant_t2,
        ligne_et_lignes(&pool, t2).await,
        "un décompte déposé ne se réécrit jamais"
    );
    // L'audit du dépôt liste la version regelée.
    let t = traces(&pool, "vat_return.filed").await;
    let (_, d) = t.last().unwrap();
    assert_eq!(d["kind"], "annual");
    assert_eq!(d["irreversible_acknowledged"], true);
    // Story 84-7 (AC-9) : aucun brouillon rectificatif en attente, tableau vide.
    assert_eq!(d["orphaned_correction_drafts"], json!([]));
    assert_eq!(d["refiled_return_ids"].as_array().unwrap().len(), 1);
    assert_eq!(d["refiled_return_ids"][0]["return_id"], json!(t2));
    assert_eq!(d["refiled_return_ids"][0]["period"], 2);
    assert_eq!(
        d["refiled_return_ids"][0]["reopen_reason"],
        json!(reopen_reason_t2)
    );
    let audit_reopened_at = d["refiled_return_ids"][0]["reopened_at"].as_str().unwrap();
    assert_eq!(
        audit_reopened_at.replace('T', " ").get(..19),
        reopened_at_t2.as_deref().and_then(|r| r.get(..19)),
        "{audit_reopened_at}"
    );
    // Le XML déposé est celui de l'empreinte.
    let (_, corps2, _) = xml(&c, id).await;
    assert_eq!(
        sha256(&corps2),
        r["vatReturn"]["xmlSha256"].as_str().unwrap()
    );
    assert_eq!(corps, corps2);
    // Un seul dépôt : le second rend 409.
    let (s, e) =
        deposer_concordance(&c, id, version, json!({ "acknowledgeIrreversible": true })).await;
    assert_eq!(s, 409, "{e}");
    // Une concordance déposée ne se supprime pas.
    let (s, e) = req(
        &c,
        &c.base_url,
        &c.admin,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-returns/{id}"),
        Some(json!({ "version": r["vatReturn"]["version"] })),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_RETURN_IMMUTABLE"), "{e}");
    // Ni rouverte (annual_not_correctable).
    let (s, e) = rouvrir_a(
        &c,
        &c.base_url,
        id,
        r["vatReturn"]["version"].as_i64().unwrap(),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&e)),
        (409, "VAT_RETURN_NOT_REOPENABLE"),
        "{e}"
    );
    assert_eq!(e["error"]["details"]["reason"], "annual_not_correctable");
    // Ni recréée.
    let (s, e) = creer_concordance(&c).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (409, "VAT_RETURN_ALREADY_FILED"),
        "{e}"
    );
    // Le détail porte `annual`, `delta: null`.
    let (_, det) = get(&c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(det["delta"], Value::Null);
    assert_eq!(det["annual"]["reopenedPeriods"], json!([2]));
    // La lecture : `declared` et `changedSinceAnnual`.
    let b = lire(&c).await;
    assert_eq!(b["annual"]["filedId"], json!(id));
    assert_eq!(
        dec_de(&chiffre(&b, 200)["declared"]),
        "500".parse().unwrap()
    );
    assert_eq!(
        b["periods"][1]["changedSinceAnnual"], false,
        "T2 regelée : {b}"
    );
    assert!(
        !b["periods"][1]["declaredDelta"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn apres_la_concordance_le_gel_puis_la_reouverture_qui_avertit(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let t1_ecriture: i64 =
        sqlx::query_scalar("SELECT id FROM journal_entries WHERE entry_date = '2025-02-03'")
            .fetch_one(&pool)
            .await
            .unwrap();
    let (_, a) = creer_concordance(&c).await;
    let id = a["id"].as_i64().unwrap();
    let (s, r) = deposer_concordance(
        &c,
        id,
        a["version"].as_i64().unwrap(),
        json!({ "acknowledgeIrreversible": true }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    // AC-17 (a) : T1 (non rouvert) gelé par dates.
    let (s, e) = post(
        &c,
        "/api/v1/journal-entries",
        vente(&c, "2025-03-01", k.normal, "10.00", "0.81"),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
    // T2, rouvert avant le dépôt, est regelé et gelé.
    let (s, e) = post(
        &c,
        "/api/v1/journal-entries",
        vente(&c, "2025-05-25", k.normal, "10.00", "0.81"),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
    let _ = t1_ecriture;
    // Réouverture de T2 de nouveau, à une horloge postérieure : passe, avertit.
    let plus_tard = servir(etat(&pool, Some(instant(PLUS_TARD)))).await;
    let (_, ver) = statut(&pool, v[1].0).await;
    let (s, r) = rouvrir_a(&c, &plus_tard, v[1].0, i64::from(ver)).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(codes_des_notices(&r), ["ANNUAL_RECONCILIATION_FILED"]);
    let n = &r["notices"][0]["params"];
    assert_eq!(n["annualReturnId"], json!(id));
    assert!(n.get("reopenedBeforeFiling").is_none());
    let declare = n["declaredDelta"].as_array().unwrap();
    assert!(
        declare
            .iter()
            .any(|x| x["box"] == 200 && dec_de(&x["amount"]) == "500".parse().unwrap()),
        "{n}"
    );
    let t = traces(&pool, "vat_return.reopened").await;
    assert_eq!(t.last().unwrap().1["declared_delta"], n["declaredDelta"]);
    // T2 accepte de nouveau une ligne codée (la concordance ne la gèle plus).
    let (s, e) = req(
        &c,
        &plus_tard,
        &c.admin,
        reqwest::Method::POST,
        "/api/v1/journal-entries",
        Some(vente(&c, "2025-05-26", k.normal, "10.00", "0.81")),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    // T1 reste gelé.
    let (s, _) = req(
        &c,
        &plus_tard,
        &c.admin,
        reqwest::Method::POST,
        "/api/v1/journal-entries",
        Some(vente(&c, "2025-03-02", k.normal, "10.00", "0.81")),
    )
    .await;
    assert_eq!(s, 409);
    // Son rectificatif rend la même notice.
    let (s, cr) = req(
        &c,
        &plus_tard,
        &c.admin,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{}/corrections", v[1].0),
        Some(json!({ "version": r["version"] })),
    )
    .await;
    assert_eq!(s, 201, "{cr}");
    assert_eq!(codes_des_notices(&cr), ["ANNUAL_RECONCILIATION_FILED"]);
    assert_eq!(
        cr["notices"][0]["params"]["declaredDelta"],
        n["declaredDelta"]
    );
    // La lecture : T2 changée depuis la concordance.
    let (s, b) = req(
        &c,
        &plus_tard,
        &c.admin,
        reqwest::Method::GET,
        CONCORDANCE,
        None,
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["periods"][1]["changedSinceAnnual"], true);
    assert_eq!(b["periods"][0]["changedSinceAnnual"], false);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reouverture_sous_la_meme_horloge_porte_un_instant_posterieur(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let id = a["id"].as_i64().unwrap();
    let (s, _) = deposer_concordance(
        &c,
        id,
        a["version"].as_i64().unwrap(),
        json!({ "acknowledgeIrreversible": true }),
    )
    .await;
    assert_eq!(s, 200);
    let (_, ver) = statut(&pool, v[1].0).await;
    let (s, r) = rouvrir_a(&c, &c.base_url, v[1].0, i64::from(ver)).await;
    assert_eq!(s, 200, "{r}");
    let (reouvert, depose): (String, String) = sqlx::query_as(
        "SELECT CAST(r.reopened_at AS CHAR), CAST(a.filed_at AS CHAR) FROM vat_returns r, vat_returns a WHERE r.id = ? AND a.id = ?",
    )
    .bind(v[1].0)
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(reouvert > depose, "{reouvert} > {depose}");
    // La période est écrivable.
    let (s, e) = post(
        &c,
        "/api/v1/journal-entries",
        vente(&c, "2025-05-27", k.normal, "10.00", "0.81"),
    )
    .await;
    assert_eq!(s, 201, "{e}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_depot_perime_par_un_rectificatif_intercale(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let (id, version) = (a["id"].as_i64().unwrap(), a["version"].as_i64().unwrap());
    // Un rectificatif de T1 déposé entre le brouillon et le dépôt.
    let (s, r) = rouvrir_a(&c, &c.base_url, v[0].0, v[0].1).await;
    assert_eq!(s, 200, "{r}");
    saisir(&c, vente(&c, "2025-03-10", k.normal, "100.00", "8.10")).await;
    let (s, cr) = post(
        &c,
        &format!("/api/v1/vat-returns/{}/corrections", v[0].0),
        json!({ "version": r["version"] }),
    )
    .await;
    assert_eq!(s, 201, "{cr}");
    let (s, _) = post(
        &c,
        &format!("/api/v1/vat-returns/{}/file", cr["id"]),
        json!({ "version": cr["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200);
    // Périmé, accusable ; `basisChanged`.
    let (s, e) =
        deposer_concordance(&c, id, version, json!({ "acknowledgeIrreversible": true })).await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_RETURN_STALE"), "{e}");
    assert_eq!(e["error"]["details"]["basisChanged"], true);
    assert_eq!(e["error"]["details"]["acknowledgeable"], true);
    // Avec les deux accusés : déposée sur l'instantané.
    let (_, corps, _) = xml(&c, id).await;
    let (s, r) = deposer_concordance(
        &c,
        id,
        version,
        json!({ "acknowledgeIrreversible": true, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["staleAcknowledged"], true);
    assert_eq!(
        r["vatReturn"]["xmlSha256"].as_str().unwrap(),
        sha256(&corps)
    );
    let t = traces(&pool, "vat_return.filed").await;
    let (_, d) = t.last().unwrap();
    assert_eq!(d["stale_acknowledged"], true);
    assert_eq!(d["basis_changed"], true);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_depot_perime_par_une_ligne_et_par_un_brouillon(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let (id, version) = (a["id"].as_i64().unwrap(), a["version"].as_i64().unwrap());
    // Une ligne codée ajoutée dans le T2 rouvert.
    saisir(&c, vente(&c, "2025-06-01", k.normal, "50.00", "4.05")).await;
    let (s, e) =
        deposer_concordance(&c, id, version, json!({ "acknowledgeIrreversible": true })).await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_RETURN_STALE"), "{e}");
    assert_eq!(e["error"]["details"]["acknowledgeable"], true);
    assert!(e["error"]["details"]["linesAdded"].as_u64().unwrap() > 0);
    // Puis un brouillon rectificatif du T2.
    let (s, cr) = post(
        &c,
        &format!("/api/v1/vat-returns/{}/corrections", v[1].0),
        json!({ "version": v[1].1 }),
    )
    .await;
    assert_eq!(s, 201, "{cr}");
    let (s, e) =
        deposer_concordance(&c, id, version, json!({ "acknowledgeIrreversible": true })).await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_RETURN_STALE"), "{e}");
    assert_eq!(
        e["error"]["details"]["blocking"][0]["code"],
        "period_draft_pending"
    );
    let (s, r) = deposer_concordance(
        &c,
        id,
        version,
        json!({ "acknowledgeIrreversible": true, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_reglage_change_refuse_sans_accuse_possible(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let (id, version) = (a["id"].as_i64().unwrap(), a["version"].as_i64().unwrap());
    sqlx::query("UPDATE vat_years SET periodicity = 'half_yearly' WHERE year = 2025")
        .execute(&pool)
        .await
        .unwrap();
    let (s, e) = deposer_concordance(
        &c,
        id,
        version,
        json!({ "acknowledgeIrreversible": true, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_RETURN_STALE"), "{e}");
    assert_eq!(e["error"]["details"]["acknowledgeable"], false);
    assert_eq!(e["error"]["details"]["settingsChanged"], true);
    assert_eq!(e["error"]["details"]["reason"]["code"], "settings_changed");
    assert_eq!(statut(&pool, id).await.0, "draft");
    sqlx::query("UPDATE vat_years SET periodicity = 'quarterly' WHERE year = 2025")
        .execute(&pool)
        .await
        .unwrap();
    let (s, r) =
        deposer_concordance(&c, id, version, json!({ "acknowledgeIrreversible": true })).await;
    assert_eq!(s, 200, "{r}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_recalcul_du_depot_suit_l_arrondi_de_l_instantane(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    sqlx::query("UPDATE vat_years SET round_payable_to_5ct = TRUE WHERE year = 2025")
        .execute(&pool)
        .await
        .unwrap();
    annee_deposee(&c, &k).await;
    let v = sqlx::query_as::<_, (i64, i32)>("SELECT id, version FROM vat_returns WHERE period = 2")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (s, r) = rouvrir_a(&c, &c.base_url, v.0, i64::from(v.1)).await;
    assert_eq!(s, 200, "{r}");
    saisir(&c, vente(&c, "2025-05-20", k.normal, "100.13", "8.12")).await;
    let (s, a) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 0, "kind": "annual", "roundPayableTo5ct": false }),
    )
    .await;
    assert_eq!(s, 201, "{a}");
    assert_eq!(a["roundPayableTo5ct"], false);
    let (s, r) = deposer_concordance(
        &c,
        a["id"].as_i64().unwrap(),
        a["version"].as_i64().unwrap(),
        json!({ "acknowledgeIrreversible": true }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["staleAcknowledged"], false);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_initial_ne_demande_aucun_accuse_d_irreversibilite(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 1 }),
    )
    .await;
    assert_eq!(s, 201);
    let (s, r) = post(
        &c,
        &format!("/api/v1/vat-returns/{}/file", b["id"]),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_route_du_grand_livre_garde_son_refus_du_type_3(pool: MySqlPool) {
    let (c, _) = monter(&pool).await;
    let (s, e) = get(&c, "/api/v1/vat-periods/2025/1/xml?submissionType=3").await;
    assert_eq!(
        (s, code_erreur(&e)),
        (409, "VAT_XML_SUBMISSION_TYPE_NOT_SERVED"),
        "{e}"
    );
    assert_eq!(
        e["error"]["details"],
        json!({
            "submissionType": 3,
            "reason": "needs_filed_returns",
            "annualReconciliation": "/api/v1/vat-returns/annual-reconciliation?year=2025",
        })
    );
}

// ---------------------------------------------------------------------------
// AC-17 (b), (d) — cohérence
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_grand_livre_d_une_periode_egale_le_formulaire(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    annee_avec_t2_corrige(&c, &k).await;
    // Une seconde écriture dans le T2 rouvert (le T3 est déposé, gelé).
    saisir(&c, vente(&c, "2025-06-20", k.normal, "77.70", "6.29")).await;
    let b = lire(&c).await;
    for p in 1..=4 {
        let (s, f) = get(&c, &format!("/api/v1/vat-periods/2025/{p}/form")).await;
        assert_eq!(s, 200, "{f}");
        let periode = &b["periods"][p - 1];
        for x in periode["figures"].as_array().unwrap() {
            let formulaire = f["figures"]
                .as_array()
                .unwrap()
                .iter()
                .find(|y| y["box"] == x["box"])
                .unwrap();
            if x["box"] != 500 && x["box"] != 510 {
                assert_eq!(
                    dec_de(&x["ledger"]),
                    dec_de(&formulaire["amount"]),
                    "T{p} chiffre {}",
                    x["box"]
                );
            }
        }
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_delta_depose_ne_change_plus(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let id = a["id"].as_i64().unwrap();
    deposer_concordance(
        &c,
        id,
        a["version"].as_i64().unwrap(),
        json!({ "acknowledgeIrreversible": true }),
    )
    .await;
    let (_, avant) = get(&c, &format!("/api/v1/vat-returns/{id}")).await;
    inscrire_annee_2026(&pool, c.seeded.company_id).await;
    saisir(&c, vente(&c, "2026-01-10", k.normal, "10.00", "0.81")).await;
    let (_, apres) = get(&c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(avant["figures"], apres["figures"]);
}

async fn inscrire_annee_2026(pool: &MySqlPool, company_id: i64) {
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_year_in_tx(
        &mut tx,
        company_id,
        &kesh_core::accounting::vat_settings::ReglageAnnee {
            year: 2026,
            method: kesh_core::accounting::vat_codes::VatMethod::Effective,
            periodicity: kesh_core::accounting::vat_settings::VatPeriodicity::Quarterly,
            consideration: kesh_core::accounting::vat_settings::VatConsideration::Agreed,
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

// ---------------------------------------------------------------------------
// AC-12 / AC-17 (c) — la vue de lecture tardive ; AC-16 — concurrence
// ---------------------------------------------------------------------------

/// Une seconde connexion, écrivain du journal, tient l'exercice de l'année puis
/// **modifie** une ligne existante d'une écriture du T2 rouvert (montant de la
/// base et de la contrepartie) ; n'insérant rien, elle ne tient aucun verrou de
/// clé étrangère sur la société : le dépôt passe sa sentinelle et attend au
/// **rang 3** (exercices). Après le commit de l'autre, il rend `409
/// VAT_RETURN_STALE` (revue de code P1, M4 : discrimine la mutation 14, rang 3
/// retiré — le dépôt ne l'attendrait pas et recalculerait sans la modification).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_vue_de_lecture_tardive_rend_le_depot_perime(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let (id, version) = (a["id"].as_i64().unwrap(), a["version"].as_i64().unwrap());
    let cid = c.seeded.company_id;
    let ecriture: i64 =
        sqlx::query_scalar("SELECT id FROM journal_entries WHERE entry_date = '2025-05-20'")
            .fetch_one(&pool)
            .await
            .unwrap();
    // L'autre écrivain : l'exercice tenu, puis la base et la contrepartie
    // relevées de 100 (aucun `company_id` touché, aucune insertion).
    let mut tx = pool.begin().await.unwrap();
    let _: Vec<(i64,)> = sqlx::query_as(
        "SELECT id FROM fiscal_years WHERE company_id = ? ORDER BY start_date FOR UPDATE",
    )
    .bind(cid)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    let modifiees = sqlx::query(
        "UPDATE journal_entry_lines SET credit = credit + 100 \
         WHERE entry_id = ? AND vat_role = 'base'",
    )
    .bind(ecriture)
    .execute(&mut *tx)
    .await
    .unwrap()
    .rows_affected();
    assert_eq!(modifiees, 1, "montage : la ligne de base");
    sqlx::query(
        "UPDATE journal_entry_lines SET debit = debit + 100 \
         WHERE entry_id = ? AND vat_role IS NULL AND debit > 0",
    )
    .bind(ecriture)
    .execute(&mut *tx)
    .await
    .unwrap();
    let (url, jeton) = (c.base_url.clone(), c.admin.clone());
    let depot = tokio::spawn(async move {
        let r = reqwest::Client::new()
            .post(format!("{url}/api/v1/vat-returns/{id}/file"))
            .bearer_auth(jeton)
            .json(&json!({ "version": version, "acknowledgeIrreversible": true }))
            .send()
            .await
            .unwrap();
        (r.status().as_u16(), r.json::<Value>().await.unwrap())
    });
    // Le dépôt attend au rang 3 : la requête en attente est celle des exercices.
    let vu = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["fiscal_years", "FOR UPDATE"],
        || depot.is_finished(),
    )
    .await;
    assert!(vu, "le dépôt n'a pas attendu l'exercice (rang 3)");
    tx.commit().await.unwrap();
    let (s, e) = depot.await.unwrap();
    assert_eq!((s, code_erreur(&e)), (409, "VAT_RETURN_STALE"), "{e}");
    assert!(
        e["error"]["details"]["linesChanged"].as_u64().unwrap() > 0,
        "{e}"
    );
}

/// Une horloge que le test avance pendant qu'un geste attend ses verrous
/// (revue de code P1, M4 : mutation 20).
struct HorlogeAvancee(std::sync::Mutex<chrono::DateTime<chrono::Utc>>);

impl kesh_core::horloge::Horloge for HorlogeAvancee {
    fn maintenant(&self) -> chrono::DateTime<chrono::Utc> {
        *self.0.lock().unwrap()
    }
}

/// AC-12.5, C-0-18, AC-16 (1) : l'instant du dépôt est lu **après** ses verrous.
/// Une transaction tient la sentinelle ; le dépôt l'attend ; l'horloge avance
/// pendant l'attente ; `filed_at` porte l'instant d'après. Lu avant les verrous
/// (mutation 20), il porterait l'instant d'avant — et une période rouverte
/// pendant l'attente serait regelée sans être gelée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_instant_du_depot_est_lu_apres_les_verrous(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let (id, version) = (a["id"].as_i64().unwrap(), a["version"].as_i64().unwrap());
    let horloge = std::sync::Arc::new(HorlogeAvancee(std::sync::Mutex::new(instant(INSTANT))));
    let mut etat_avance = etat(&pool, None);
    etat_avance.horloge = horloge.clone() as std::sync::Arc<dyn kesh_core::horloge::Horloge>;
    let url = servir(etat_avance).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::bank_accounts::acquire_company_sentinel_lock(
        &mut tx,
        c.seeded.company_id,
    )
    .await
    .unwrap();
    let jeton = c.admin.clone();
    let depot = tokio::spawn(async move {
        let r = reqwest::Client::new()
            .post(format!("{url}/api/v1/vat-returns/{id}/file"))
            .bearer_auth(jeton)
            .json(&json!({ "version": version, "acknowledgeIrreversible": true }))
            .send()
            .await
            .unwrap();
        (r.status().as_u16(), r.json::<Value>().await.unwrap())
    });
    let vu = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["companies", "FOR UPDATE"],
        || depot.is_finished(),
    )
    .await;
    assert!(vu, "le dépôt n'a pas attendu la sentinelle");
    *horloge.0.lock().unwrap() = instant("2026-03-15T10:00:30Z");
    tx.commit().await.unwrap();
    let (s, r) = depot.await.unwrap();
    assert_eq!(s, 200, "{r}");
    let (depose,): (String,) =
        sqlx::query_as("SELECT CAST(filed_at AS CHAR) FROM vat_returns WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        depose.starts_with("2026-03-15 10:00:30"),
        "filed_at lu avant les verrous : {depose}"
    );
}

/// Le dépôt, puis le brouillon rectificatif, **en séquence** (complète les cas
/// concurrents de l'AC-16 (2) ci-dessous) : la période rouverte est regelée ; la
/// création du brouillon rectificatif rend `409 VAT_RETURN_NOT_CORRECTABLE`
/// (`not_reopened`), et une nouvelle réouverture passe avec la notice.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn apres_le_depot_le_rectificatif_d_une_periode_regelee_exige_une_reouverture(
    pool: MySqlPool,
) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let (s, _) = deposer_concordance(
        &c,
        a["id"].as_i64().unwrap(),
        a["version"].as_i64().unwrap(),
        json!({ "acknowledgeIrreversible": true }),
    )
    .await;
    assert_eq!(s, 200);
    let (_, ver) = statut(&pool, v[1].0).await;
    let (s, e) = post(
        &c,
        &format!("/api/v1/vat-returns/{}/corrections", v[1].0),
        json!({ "version": ver }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&e)),
        (409, "VAT_RETURN_NOT_CORRECTABLE"),
        "{e}"
    );
    assert_eq!(e["error"]["details"]["reason"], "not_reopened");
    let plus_tard = servir(etat(&pool, Some(instant(PLUS_TARD)))).await;
    let (s, r) = rouvrir_a(&c, &plus_tard, v[1].0, i64::from(ver)).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(codes_des_notices(&r), ["ANNUAL_RECONCILIATION_FILED"]);
}

// ---------------------------------------------------------------------------
// AC-16 (1) et (2) — deux gestes réellement simultanés, ordonnés par les verrous
// ---------------------------------------------------------------------------

/// Une requête préparée, envoyée dans une tâche ; rend `(statut, corps)`.
fn lancer(r: reqwest::RequestBuilder) -> tokio::task::JoinHandle<(u16, Value)> {
    tokio::spawn(async move {
        let resp = r.send().await.unwrap();
        let s = resp.status().as_u16();
        let t = resp.text().await.unwrap();
        (s, serde_json::from_str(&t).unwrap_or(Value::String(t)))
    })
}

/// Deux gestes réellement simultanés, sur deux connexions : une transaction tient
/// la sentinelle de la société (rang 1, pris en premier par tout geste de
/// statut) ; le **premier** geste est lancé et attend la sentinelle, puis le
/// **second**, qui attend derrière lui (deux requêtes en attente comptées) ; la
/// sentinelle relâchée, les verrous les servent dans cet ordre (file d'attente
/// de la ligne `companies`). Rend les deux réponses.
async fn deux_gestes_dans_l_ordre(
    pool: &MySqlPool,
    company_id: i64,
    premier: reqwest::RequestBuilder,
    second: reqwest::RequestBuilder,
) -> ((u16, Value), (u16, Value)) {
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id)
        .await
        .unwrap();
    let a = lancer(premier);
    assert!(
        kesh_db::test_fixtures::attendre_des_requetes_en_cours(
            pool,
            &["companies", "FOR UPDATE"],
            1,
            || a.is_finished()
        )
        .await,
        "le premier geste n'a pas attendu la sentinelle"
    );
    let b = lancer(second);
    assert!(
        kesh_db::test_fixtures::attendre_des_requetes_en_cours(
            pool,
            &["companies", "FOR UPDATE"],
            2,
            || b.is_finished()
        )
        .await,
        "le second geste n'a pas attendu derrière le premier"
    );
    tx.commit().await.unwrap();
    (a.await.unwrap(), b.await.unwrap())
}

fn requete(c: &Ctx, base: &str, chemin: &str, corps: Value) -> reqwest::RequestBuilder {
    reqwest::Client::new()
        .post(format!("{base}{chemin}"))
        .bearer_auth(&c.admin)
        .json(&corps)
}

/// La réouverture du T1 et le dépôt de la concordance, chacun à son horloge.
fn reouverture_t1(c: &Ctx, base: &str, t1: (i64, i64)) -> reqwest::RequestBuilder {
    requete(
        c,
        base,
        &format!("/api/v1/vat-returns/{}/reopen", t1.0),
        json!({ "version": t1.1, "motif": "Erreur trouvée en concurrence" }),
    )
}

fn depot_concordance(c: &Ctx, base: &str, a: &Value) -> reqwest::RequestBuilder {
    requete(
        c,
        base,
        &format!("/api/v1/vat-returns/{}/file", a["id"]),
        json!({ "version": a["version"], "acknowledgeIrreversible": true }),
    )
}

async fn instants(pool: &MySqlPool, periode: i64, annuel: i64) -> (String, String, String) {
    sqlx::query_as(
        "SELECT p.status, CAST(p.reopened_at AS CHAR), CAST(a.filed_at AS CHAR) \
         FROM vat_returns p, vat_returns a WHERE p.id = ? AND a.id = ?",
    )
    .bind(periode)
    .bind(annuel)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// AC-16 (1), réouverture gagnante : la réouverture du T1 (horloge du premier
/// geste) prend les verrous avant le dépôt (horloge postérieure). Le dépôt passe
/// sans périmé (la base rouverte garde son instantané), **regèle** le T1
/// (listé à `refiled_return_ids` et à `PERIOD_REOPENED`), `reopened_at <
/// filed_at` : le T1 est gelé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concurrence_reouverture_gagnante_puis_depot(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let plus_tard = servir(etat(&pool, Some(instant(PLUS_TARD)))).await;
    let ((s1, r1), (s2, r2)) = deux_gestes_dans_l_ordre(
        &pool,
        c.seeded.company_id,
        reouverture_t1(&c, &c.base_url, v[0]),
        depot_concordance(&c, &plus_tard, &a),
    )
    .await;
    assert_eq!(s1, 200, "réouverture : {r1}");
    assert!(
        codes_des_notices(&r1).is_empty(),
        "aucune concordance encore : {r1}"
    );
    assert_eq!(s2, 200, "dépôt : {r2}");
    assert_eq!(r2["staleAcknowledged"], false);
    assert_eq!(r2["notices"][0]["code"], "PERIOD_REOPENED", "{r2}");
    let periodes: Vec<i64> = r2["notices"][0]["params"]["periods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["period"].as_i64().unwrap())
        .collect();
    assert_eq!(periodes, [1, 2], "T1 et T2 regelés : {r2}");
    let id = a["id"].as_i64().unwrap();
    let (st, reouvert, depose) = instants(&pool, v[0].0, id).await;
    assert_eq!(st, "filed", "T1 regelé");
    assert!(reouvert < depose, "{reouvert} < {depose}");
    let t = traces(&pool, "vat_return.filed").await;
    let regelees = t.last().unwrap().1["refiled_return_ids"].clone();
    assert!(
        regelees
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["return_id"] == json!(v[0].0)),
        "{regelees}"
    );
    // Le T1 regelé est gelé.
    let (s, e) = req(
        &c,
        &plus_tard,
        &c.admin,
        reqwest::Method::POST,
        "/api/v1/journal-entries",
        Some(vente(&c, "2025-02-10", k.normal, "10.00", "0.81")),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
}

/// AC-16 (1), dépôt gagnant (scénario AC-17 (4) de 84-4a) : le dépôt prend les
/// verrous avant la réouverture du T1 (horloge postérieure) ; la réouverture
/// passe avec `ANNUAL_RECONCILIATION_FILED`, le T1 reste rouvert, `reopened_at >
/// filed_at` : la concordance ne le gèle plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concurrence_depot_gagnant_puis_reouverture(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let plus_tard = servir(etat(&pool, Some(instant(PLUS_TARD)))).await;
    let ((s1, r1), (s2, r2)) = deux_gestes_dans_l_ordre(
        &pool,
        c.seeded.company_id,
        depot_concordance(&c, &c.base_url, &a),
        reouverture_t1(&c, &plus_tard, v[0]),
    )
    .await;
    assert_eq!(s1, 200, "dépôt : {r1}");
    assert_eq!(s2, 200, "réouverture : {r2}");
    assert_eq!(codes_des_notices(&r2), ["ANNUAL_RECONCILIATION_FILED"]);
    let (st, reouvert, depose) = instants(&pool, v[0].0, a["id"].as_i64().unwrap()).await;
    assert_eq!(st, "reopened");
    assert!(reouvert > depose, "{reouvert} > {depose}");
    // Le T1 rouvert après la concordance accepte une ligne codée.
    let (s, e) = req(
        &c,
        &plus_tard,
        &c.admin,
        reqwest::Method::POST,
        "/api/v1/journal-entries",
        Some(vente(&c, "2025-02-10", k.normal, "10.00", "0.81")),
    )
    .await;
    assert_eq!(s, 201, "{e}");
}

/// AC-16 (2), brouillon gagnant : la création du brouillon rectificatif du T2
/// rouvert prend les verrous avant le dépôt ; le dépôt rend `409
/// VAT_RETURN_STALE` (`blocking: period_draft_pending`, accusable), puis passe
/// avec l'accusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concurrence_brouillon_gagnant_puis_depot(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let ((s1, r1), (s2, e2)) = deux_gestes_dans_l_ordre(
        &pool,
        c.seeded.company_id,
        requete(
            &c,
            &c.base_url,
            &format!("/api/v1/vat-returns/{}/corrections", v[1].0),
            json!({ "version": v[1].1 }),
        ),
        depot_concordance(&c, &c.base_url, &a),
    )
    .await;
    assert_eq!(s1, 201, "brouillon : {r1}");
    assert_eq!((s2, code_erreur(&e2)), (409, "VAT_RETURN_STALE"), "{e2}");
    let d = &e2["error"]["details"];
    assert_eq!(d["acknowledgeable"], true);
    assert_eq!(d["blocking"][0]["code"], "period_draft_pending");
    let (s, r) = deposer_concordance(
        &c,
        a["id"].as_i64().unwrap(),
        a["version"].as_i64().unwrap(),
        json!({ "acknowledgeIrreversible": true, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
}

/// AC-16 (2), dépôt gagnant : le dépôt prend les verrous avant la création du
/// brouillon rectificatif du T2 ; la période est regelée, la création rend
/// `409 VAT_RETURN_NOT_CORRECTABLE` (`not_reopened`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concurrence_depot_gagnant_puis_brouillon(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let ((s1, r1), (s2, e2)) = deux_gestes_dans_l_ordre(
        &pool,
        c.seeded.company_id,
        depot_concordance(&c, &c.base_url, &a),
        requete(
            &c,
            &c.base_url,
            &format!("/api/v1/vat-returns/{}/corrections", v[1].0),
            json!({ "version": v[1].1 }),
        ),
    )
    .await;
    assert_eq!(s1, 200, "dépôt : {r1}");
    assert_eq!(
        (s2, code_erreur(&e2)),
        (409, "VAT_RETURN_NOT_CORRECTABLE"),
        "{e2}"
    );
    assert_eq!(e2["error"]["details"]["reason"], "not_reopened");
    assert_eq!(statut(&pool, v[1].0).await.0, "filed");
}

/// AC-12 (M16) : un échec après `mark_filed_in_tx` et la regel (injecté par un
/// déclencheur sur l'audit du dépôt, **avant** le commit) annule aussi la regel.
/// Le test discrimine une regel faite hors de la transaction du dépôt (sur le
/// pool) ou un dépôt commité à part ; il ne discriminerait pas une regel
/// déplacée **après** le commit, qui ne s'exécuterait jamais sur cet échec.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_echec_apres_le_depot_annule_la_regel(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let id = a["id"].as_i64().unwrap();
    sqlx::raw_sql(
        "CREATE TRIGGER echec_injecte BEFORE INSERT ON audit_log FOR EACH ROW \
         BEGIN IF NEW.action = 'vat_return.filed' THEN \
         SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'échec injecté'; END IF; END",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (s, _) = deposer_concordance(
        &c,
        id,
        a["version"].as_i64().unwrap(),
        json!({ "acknowledgeIrreversible": true }),
    )
    .await;
    assert_eq!(s, 500);
    assert_eq!(statut(&pool, id).await.0, "draft", "dépôt annulé");
    assert_eq!(statut(&pool, v[1].0).await.0, "reopened", "regel annulée");
}

/// AC-12 (M18) : une période rouverte **après** la création du brouillon, puis
/// corrigée ; dépôt périmé accusé : `PERIOD_REOPENED` la liste avec le
/// `declaredDelta` de l'instantané déposé (vide), non le delta recalculé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_delta_declare_du_depot_vient_de_l_instantane(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let (s, r) = rouvrir_a(&c, &c.base_url, v[2].0, v[2].1).await;
    assert_eq!(s, 200, "{r}");
    saisir(&c, vente(&c, "2025-08-20", k.normal, "200.00", "16.20")).await;
    let (s, r) = deposer_concordance(
        &c,
        a["id"].as_i64().unwrap(),
        a["version"].as_i64().unwrap(),
        json!({ "acknowledgeIrreversible": true, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["staleAcknowledged"], true);
    assert_eq!(r["notices"][0]["code"], "PERIOD_REOPENED", "{r}");
    let periodes = r["notices"][0]["params"]["periods"].as_array().unwrap();
    let t2 = periodes.iter().find(|p| p["period"] == 2).unwrap();
    let t3 = periodes.iter().find(|p| p["period"] == 3).unwrap();
    assert!(!t2["declaredDelta"].as_array().unwrap().is_empty());
    assert_eq!(t3["declaredDelta"], json!([]), "le recalcul compterait 200");
}

/// AC-14.1 (revue de code P1, M5) : une concordance à delta mixte — une vente
/// ajoutée au taux normal dans le T2, un avoir au taux réduit dans le T3 — se
/// prépare (XML d'essai passé), son XML porte le type 3 et un montant négatif.
async fn concordance_a_delta_mixte(pool: &MySqlPool) -> (Ctx, i64) {
    let (c, k) = monter(pool).await;
    let reduit = code(
        pool,
        c.seeded.company_id,
        ("R", "CH"),
        "sale",
        None,
        Some("reduced"),
    )
    .await;
    let v = annee_avec_t2_corrige(&c, &k).await;
    let (s, r) = rouvrir_a(&c, &c.base_url, v[2].0, v[2].1).await;
    assert_eq!(s, 200, "{r}");
    let a = &c.seeded.accounts;
    saisir(
        &c,
        json!({
            "entryDate": "2025-08-25",
            "journal": "OD",
            "description": "avoir au taux réduit",
            "lines": [
                { "accountId": a["3000"], "debit": "300.00", "credit": "0", "vat": vat(reduit, "base", 1) },
                { "accountId": c.tva_due, "debit": "7.80", "credit": "0", "vat": vat(reduit, "tax", 1) },
                { "accountId": a["1100"], "debit": "0", "credit": "307.80" },
            ],
        }),
    )
    .await;
    let (s, b) = creer_concordance(&c).await;
    assert_eq!(s, 201, "{b}");
    (c, b["id"].as_i64().unwrap())
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_xml_d_une_concordance_a_delta_mixte(pool: MySqlPool) {
    let (c, id) = concordance_a_delta_mixte(&pool).await;
    let (s, corps, _) = xml(&c, id).await;
    assert_eq!(s, 200, "{corps}");
    assert_eq!(valeur(&corps, "typeOfSubmission").as_deref(), Some("3"));
    assert!(corps.contains(">-"), "un montant négatif attendu : {corps}");
    let (_, det) = get(&c, &format!("/api/v1/vat-returns/{id}")).await;
    assert!(
        det["suppliesPerRate"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| dec_de(&p["base"]) < rust_decimal::Decimal::ZERO),
        "{det}"
    );
}

/// AC-14.1 : la validation XSD 2.0.0 du XML de type 3 à montants négatifs, au
/// gate local (patron de `vat_xml_xsd.rs` ; XSD hors dépôt).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
#[ignore = "XSD eCH-0217 hors dépôt : KESH_ECH0217_DIR=<répertoire> --run-ignored only"]
async fn le_xml_d_une_concordance_est_valide_contre_le_xsd(pool: MySqlPool) {
    let dir = std::env::var("KESH_ECH0217_DIR").expect("KESH_ECH0217_DIR absent");
    let (c, id) = concordance_a_delta_mixte(&pool).await;
    let (_, corps, _) = xml(&c, id).await;
    let fichier =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("vat-xml-concordance-mixte.xml");
    std::fs::write(&fichier, &corps).unwrap();
    let script =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../kesh-vat/tests/xsd/validate.py");
    let out = std::process::Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(&dir)
        .arg(&fichier)
        .output()
        .unwrap();
    let sortie = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    println!("{sortie}");
    assert!(out.status.success(), "validation XSD en échec :\n{sortie}");
    assert_eq!(
        sortie
            .lines()
            .filter(|l| l.starts_with("valide : "))
            .count(),
        1,
        "{sortie}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_depots_simultanes_une_seule_trace(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    annee_avec_t2_corrige(&c, &k).await;
    let (_, a) = creer_concordance(&c).await;
    let (id, version) = (a["id"].as_i64().unwrap(), a["version"].as_i64().unwrap());
    let lancer = || {
        let (url, jeton) = (c.base_url.clone(), c.admin.clone());
        tokio::spawn(async move {
            let r = reqwest::Client::new()
                .post(format!("{url}/api/v1/vat-returns/{id}/file"))
                .bearer_auth(jeton)
                .json(&json!({ "version": version, "acknowledgeIrreversible": true }))
                .send()
                .await
                .unwrap();
            r.status().as_u16()
        })
    };
    let (x, y) = (lancer(), lancer());
    let mut s = [x.await.unwrap(), y.await.unwrap()];
    s.sort_unstable();
    assert_eq!(s, [200, 409]);
    let annuelles = traces(&pool, "vat_return.filed")
        .await
        .into_iter()
        .filter(|(_, d)| d["kind"] == "annual")
        .count();
    assert_eq!(annuelles, 1);
}

// ---------------------------------------------------------------------------
// AC-18 — sociétés et rôles
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn societes_roles_et_cles(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    annee_avec_t2_corrige(&c, &k).await;
    let cid = c.seeded.company_id;
    // Consultation : lecture 200, création 403.
    let consultation = un_utilisateur(&pool, cid, "consult84", Role::Consultation).await;
    let jwt = forge_jwt(consultation, "Consultation", cid);
    let (s, _) = req(
        &c,
        &c.base_url,
        &jwt,
        reqwest::Method::GET,
        CONCORDANCE,
        None,
    )
    .await;
    assert_eq!(s, 200);
    let (s, _) = req(
        &c,
        &c.base_url,
        &jwt,
        reqwest::Method::POST,
        "/api/v1/vat-returns",
        Some(json!({ "year": 2025, "period": 0, "kind": "annual" })),
    )
    .await;
    assert_eq!(s, 403);
    // Clé `read` : lecture 200, création 403.
    let (_, lecture) =
        create_key_via_http(&c.client, &c.base_url, &c.admin, "Clé lecture", "read").await;
    let (s, _) = req(
        &c,
        &c.base_url,
        &lecture,
        reqwest::Method::GET,
        CONCORDANCE,
        None,
    )
    .await;
    assert_eq!(s, 200);
    let (s, _) = req(
        &c,
        &c.base_url,
        &lecture,
        reqwest::Method::POST,
        "/api/v1/vat-returns",
        Some(json!({ "year": 2025, "period": 0, "kind": "annual" })),
    )
    .await;
    assert_eq!(s, 403);
    // Clé `read-write` : création et dépôt, acteur `api_key`.
    let (_, ecriture) = create_key_via_http(
        &c.client,
        &c.base_url,
        &c.admin,
        "Clé écriture",
        "read-write",
    )
    .await;
    let (s, a) = req(
        &c,
        &c.base_url,
        &ecriture,
        reqwest::Method::POST,
        "/api/v1/vat-returns",
        Some(json!({ "year": 2025, "period": 0, "kind": "annual" })),
    )
    .await;
    assert_eq!(s, 201, "{a}");
    let id = a["id"].as_i64().unwrap();
    let (s, r) = req(
        &c,
        &c.base_url,
        &ecriture,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{id}/file"),
        Some(json!({ "version": a["version"], "acknowledgeIrreversible": true })),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    let t = traces(&pool, "vat_return.created").await;
    assert_eq!(t.last().unwrap().0, "api_key");
    let t = traces(&pool, "vat_return.filed").await;
    assert_eq!(t.last().unwrap().0, "api_key");
    // Société B : rien de A.
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let utilisateur = un_utilisateur(&pool, b_id, "adminb84", Role::Admin).await;
    let jwt_b = forge_jwt(utilisateur, "Admin", b_id);
    for chemin in [
        format!("/api/v1/vat-returns/{id}"),
        format!("/api/v1/vat-returns/{id}/xml"),
    ] {
        let (s, e) = req(&c, &c.base_url, &jwt_b, reqwest::Method::GET, &chemin, None).await;
        assert_eq!(
            (s, code_erreur(&e)),
            (404, "VAT_RETURN_NOT_FOUND"),
            "{chemin} : {e}"
        );
    }
    let (s, e) = req(
        &c,
        &c.base_url,
        &jwt_b,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{id}/file"),
        Some(json!({ "version": 1, "acknowledgeIrreversible": true })),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (404, "VAT_RETURN_NOT_FOUND"), "{e}");
    // La lecture de B ne voit rien de A : son année n'est pas réglée.
    let (s, e) = req(
        &c,
        &c.base_url,
        &jwt_b,
        reqwest::Method::GET,
        CONCORDANCE,
        None,
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_FORM_UNAVAILABLE"), "{e}");
    assert_eq!(e["error"]["details"]["reason"], "year_not_set");
}

// ---------------------------------------------------------------------------
// Story 84-7 (entrée 22) — le brouillon rectificatif rendu orphelin par la
// concordance : notice au dépôt, refus clair, suppression
// ---------------------------------------------------------------------------

/// C-7-8 : une **seconde société**, posée par SQL avant la concordance de la
/// première (ses identifiants sont donc plus petits) : sa concordance 2025
/// déposée, son T2 regelé (`filed`, `reopened_at` renseigné) et un brouillon
/// rectificatif de ce T2. Rien d'elle ne doit apparaître dans la notice ni dans
/// les `details` de la première. Rend `(concordance, brouillon)`.
async fn seconde_societe_au_brouillon_orphelin(pool: &MySqlPool) -> (i64, i64) {
    let b: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société voisine SA', 'Rue fictive 2', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let u = un_utilisateur(pool, b, "adminvoisine847", Role::Admin).await;
    let poser = |period: i16, kind: &'static str, revision: i32, statut: &'static str| {
        let (debut, fin) = match period {
            0 => ("2025-01-01", "2025-12-31"),
            _ => ("2025-04-01", "2025-06-30"),
        };
        sqlx::query_scalar::<_, i64>(
            "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
             revision, status, method, periodicity, consideration, figures, rounding_5ct, \
             filed_at, filed_by, reopened_at, reopened_by, reopen_reason, supersedes_id, \
             created_by) VALUES (?, 2025, ?, ?, ?, ?, ?, ?, 'effective', 'quarterly', 'agreed', \
             '{}', FALSE, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
        )
        .bind(b)
        .bind(period)
        .bind(debut)
        .bind(fin)
        .bind(kind)
        .bind(revision)
        .bind(statut)
        .bind((statut != "draft").then_some("2026-03-01 10:00:00"))
        .bind((statut != "draft").then_some(u))
        .bind((kind == "initial").then_some("2026-02-01 10:00:00"))
        .bind((kind == "initial").then_some(u))
        .bind((kind == "initial").then_some("Erreur fictive"))
    };
    let annuel = poser(0, "annual", 1, "filed")
        .bind(None::<i64>)
        .bind(u)
        .fetch_one(pool)
        .await
        .unwrap();
    let t2 = poser(2, "initial", 1, "filed")
        .bind(None::<i64>)
        .bind(u)
        .fetch_one(pool)
        .await
        .unwrap();
    let brouillon = poser(2, "correction", 2, "draft")
        .bind(Some(t2))
        .bind(u)
        .fetch_one(pool)
        .await
        .unwrap();
    (annuel, brouillon)
}

/// L'année au T2 rouvert et corrigé, sa concordance créée **puis** le brouillon
/// rectificatif du T2 (créée après lui, la concordance serait refusée,
/// `period_draft_pending`). Rend `(versions, concordance (id, version),
/// brouillon (id, version))`.
async fn concordance_et_brouillon_en_attente(
    c: &Ctx,
    k: &Codes,
) -> (Vec<(i64, i64)>, (i64, i64), (i64, i64)) {
    let v = annee_avec_t2_corrige(c, k).await;
    let (s, a) = creer_concordance(c).await;
    assert_eq!(s, 201, "{a}");
    let (s, cr) = post(
        c,
        &format!("/api/v1/vat-returns/{}/corrections", v[1].0),
        json!({ "version": v[1].1 }),
    )
    .await;
    assert_eq!(s, 201, "{cr}");
    (
        v,
        (a["id"].as_i64().unwrap(), a["version"].as_i64().unwrap()),
        (cr["id"].as_i64().unwrap(), cr["version"].as_i64().unwrap()),
    )
}

/// Le dépôt de la concordance avec ses deux accusés (le brouillon en attente est
/// à lui seul un écart, C-5-8) ; `200` exigé.
async fn deposer_la_concordance_accusee(c: &Ctx, a: (i64, i64)) -> Value {
    let (s, r) = deposer_concordance(
        c,
        a.0,
        a.1,
        json!({ "acknowledgeIrreversible": true, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    r
}

/// AC-8, AC-9, AC-21 (84-7) : la concordance qui regèle le T2 signale son
/// brouillon rectificatif devenu sans objet — notice `CORRECTION_DRAFT_ORPHANED`
/// juste après `PERIOD_REOPENED`, et l'audit `orphaned_correction_drafts` ;
/// rien de la seconde société. Sans le calcul (mutation M3), la notice manque.
/// ⚠️ Le volet de la seconde société ne discrimine pas ici un filtre `company_id`
/// absent : son brouillon remplace sa propre version, jamais regelée par cette
/// concordance (revue P1 de 84-7, L1) ; c'est le refus
/// (`brouillon_orphelin_refuse`, `annualReturnId`) qui le discrimine.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concordance_signale_le_brouillon_rectificatif_orphelin(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let (_, brouillon_b) = seconde_societe_au_brouillon_orphelin(&pool).await;
    let (v, a, (brouillon, _)) = concordance_et_brouillon_en_attente(&c, &k).await;
    let r = deposer_la_concordance_accusee(&c, a).await;
    assert_eq!(
        codes_des_notices(&r)[..2],
        ["PERIOD_REOPENED", "CORRECTION_DRAFT_ORPHANED"]
    );
    let n = &r["notices"][1];
    assert_eq!(
        n["params"],
        json!({ "periods": [{ "period": 2, "returnId": brouillon }] }),
        "la seconde société ({brouillon_b}) n'y figure pas"
    );
    let message = n["message"].as_str().unwrap();
    assert!(
        message.contains("(périodes 2)") && message.contains("Supprimez-les"),
        "{message}"
    );
    // Le brouillon n'est pas supprimé d'office (C-7-4).
    assert_eq!(statut(&pool, brouillon).await.0, "draft");
    let t = traces(&pool, "vat_return.filed").await;
    let (_, d) = t.last().unwrap();
    assert_eq!(
        d["orphaned_correction_drafts"],
        json!([{ "return_id": brouillon, "period": 2, "supersedes_id": v[1].0 }])
    );
    assert!(
        d["notices"]
            .as_array()
            .unwrap()
            .contains(&json!("CORRECTION_DRAFT_ORPHANED")),
        "{d}"
    );
}

/// AC-10, AC-11, AC-21 (84-7), volet 1 (brouillon à jour) : le dépôt du
/// brouillon orphelin rend `409 VAT_RETURN_NOT_CORRECTABLE` (`not_reopened`,
/// contrat inchangé) avec `details.annualReturnId` — la concordance de la
/// société, non celle de la seconde — et le message qui la nomme ; puis la
/// réouverture de la version regelée le rend de nouveau déposable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_brouillon_orphelin_se_refuse_en_nommant_la_concordance(pool: MySqlPool) {
    brouillon_orphelin_refuse(pool, false).await;
}

/// Volet 2 (brouillon périmé) : une écriture codée saisie dans le T2 encore
/// rouvert, **après** le brouillon et avant la concordance, rend le brouillon
/// périmé ; son dépôt reste refusé en `not_reopened`, non en
/// `VAT_RETURN_STALE` : la détection précède le recalcul (C-7-3).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_brouillon_orphelin_perime_se_refuse_en_nommant_la_concordance(pool: MySqlPool) {
    brouillon_orphelin_refuse(pool, true).await;
}

async fn brouillon_orphelin_refuse(pool: MySqlPool, perime: bool) {
    let (c, k) = monter(&pool).await;
    let (annuel_b, _) = seconde_societe_au_brouillon_orphelin(&pool).await;
    let (v, a, (brouillon, version)) = concordance_et_brouillon_en_attente(&c, &k).await;
    if perime {
        saisir(&c, vente(&c, "2025-06-10", k.normal, "20.00", "1.62")).await;
    }
    deposer_la_concordance_accusee(&c, a).await;
    let (s, e) = post(
        &c,
        &format!("/api/v1/vat-returns/{brouillon}/file"),
        json!({ "version": version }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&e)),
        (409, "VAT_RETURN_NOT_CORRECTABLE"),
        "{e}"
    );
    let details = &e["error"]["details"];
    assert_eq!(details["reason"], "not_reopened");
    assert_eq!(details["status"], "filed");
    assert_eq!(details["annualReturnId"], json!(a.0));
    assert_ne!(details["annualReturnId"], json!(annuel_b));
    let message = e["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("concordance annuelle 2025") && message.contains("Supprimez-le"),
        "{message}"
    );
    assert_eq!(statut(&pool, brouillon).await.0, "draft");
    if perime {
        return;
    }
    // Rouvrir la version regelée sans supprimer le brouillon : il se dépose.
    let plus_tard = servir(etat(&pool, Some(instant(PLUS_TARD)))).await;
    let (_, ver) = statut(&pool, v[1].0).await;
    let (s, r) = rouvrir_a(&c, &plus_tard, v[1].0, i64::from(ver)).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = req(
        &c,
        &plus_tard,
        &c.admin,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{brouillon}/file"),
        Some(json!({ "version": version })),
    )
    .await;
    assert_eq!(s, 200, "{r}");
}

/// AC-11 (84-7) : le brouillon orphelin se supprime (`204`, audit inchangé),
/// puis la période se rouvre et se corrige comme toute période (C-0-12).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_brouillon_orphelin_se_supprime_puis_la_periode_se_corrige(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let (v, a, (brouillon, version)) = concordance_et_brouillon_en_attente(&c, &k).await;
    deposer_la_concordance_accusee(&c, a).await;
    let (s, r) = req(
        &c,
        &c.base_url,
        &c.admin,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-returns/{brouillon}"),
        Some(json!({ "version": version })),
    )
    .await;
    assert_eq!(s, 204, "{r}");
    assert_eq!(traces(&pool, "vat_return.draft_deleted").await.len(), 1);
    let plus_tard = servir(etat(&pool, Some(instant(PLUS_TARD)))).await;
    let (_, ver) = statut(&pool, v[1].0).await;
    let (s, r) = rouvrir_a(&c, &plus_tard, v[1].0, i64::from(ver)).await;
    assert_eq!(s, 200, "{r}");
    let (s, cr) = req(
        &c,
        &plus_tard,
        &c.admin,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{}/corrections", v[1].0),
        Some(json!({ "version": r["version"] })),
    )
    .await;
    assert_eq!(s, 201, "{cr}");
    let (s, r) = req(
        &c,
        &plus_tard,
        &c.admin,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{}/file", cr["id"]),
        Some(json!({ "version": cr["version"] })),
    )
    .await;
    assert_eq!(s, 200, "{r}");
}
