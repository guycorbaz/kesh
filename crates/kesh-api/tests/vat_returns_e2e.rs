//! Story 84-3a — les décomptes de TVA déposés, **par HTTP** :
//! `/api/v1/vat-returns` (liste, détail, lignes, XML, brouillon, dépôt,
//! suppression).
//!
//! - AC-1 : rangs, clés d'API, sociétés, méthodes ;
//! - AC-2 à AC-4 : la création, l'ordre de ses refus, l'instantané égal au
//!   formulaire, l'en-tête figé ;
//! - AC-5 à AC-7 : les lectures ;
//! - AC-8 : le XML de l'instantané (déterministe, `matchesFiledSha256`, type 2,
//!   trace) ;
//! - AC-9 à AC-12 : le dépôt, le brouillon périmé, le verrou proposé, le gel et
//!   la vue de lecture tardive ;
//! - AC-13 : la suppression ; AC-14 : les corps des refus ; AC-15 : l'audit.
//!
//! Montage : `common::tva` et `common::xml_tva`. Les codes se créent par genre,
//! chiffre, catégorie et juridiction — aucun nom du jeu suisse. Horloge arrêtée
//! (`common::horloge`). Fixtures fictives. Pré-requis : MariaDB démarré.

mod common;

#[path = "common/source_assainie.rs"]
mod assainissement;

use chrono::NaiveDate;
use kesh_core::accounting::vat_returns::{VatReturnKind, instantane_du_formulaire};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::{journal_entries, users, vat_returns as vr};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

use common::audit_traces::create_key_via_http;
use common::capture_rejeu::CaptureRejeu;
use common::interblocage::transaction_lourde;
use common::tva::*;
use common::xml_tva::{
    UID_FICTIF, achat, chemin_xml, diminution, saisir_une_vente_etrangere, toutes, valeur,
};

/// L'instant des tests : le premier trimestre 2025 est terminé, le deuxième en
/// cours.
const INSTANT: &str = "2025-04-15T10:00:00Z";

/// Les codes du montage.
struct Codes {
    normal: i64,
    reduit: i64,
    exportation: i64,
    diminution: i64,
    achat: i64,
    acquisition: i64,
}

/// Société inscrite dès 2020 (UID fictif valide), année 2025 en méthode
/// effective trimestrielle, codes créés ; serveur à l'instant [`INSTANT`].
async fn monter(pool: &MySqlPool) -> (Ctx, Codes) {
    monter_a(pool, INSTANT).await
}

async fn monter_a(pool: &MySqlPool, a: &str) -> (Ctx, Codes) {
    let c = setup_a(pool, Some(instant(a))).await;
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    common::xml_tva::uid_valide(pool, cid).await;
    let ch = |x: &'static str| (x, "CH");
    let k = Codes {
        normal: code(pool, cid, ch("V"), "sale", None, Some("normal")).await,
        reduit: code(pool, cid, ch("R"), "sale", None, Some("reduced")).await,
        exportation: code(pool, cid, ch("EXP"), "sale", Some(220), None).await,
        diminution: code(pool, cid, ch("DIM"), "sale", Some(235), Some("normal")).await,
        achat: code(pool, cid, ch("ACH"), "purchase", Some(400), Some("normal")).await,
        acquisition: code(
            pool,
            cid,
            ch("AQN"),
            "acquisition",
            Some(400),
            Some("normal"),
        )
        .await,
    };
    (c, k)
}

/// Les écritures du premier trimestre 2025 : ventes à deux taux, achat,
/// acquisition, diminution (235). Rend l'identifiant de la vente au taux
/// normal.
async fn ecritures_t1(c: &Ctx, k: &Codes) -> i64 {
    let vente_normale = saisir(c, vente(c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    saisir(c, vente(c, "2025-02-04", k.reduit, "500.00", "13.00")).await;
    saisir(c, achat(c, "2025-02-05", k.achat, "200.00", "16.20")).await;
    saisir(c, acquisition(c, "2025-02-06", k.acquisition, "8.10")).await;
    saisir(
        c,
        diminution(c, "2025-02-07", k.diminution, "100.00", "8.10"),
    )
    .await;
    vente_normale
}

/// Une requête ; rend `(statut, corps JSON ou texte)`.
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

/// Crée le brouillon d'une période (`201` exigé) ; rend le décompte.
async fn creer(c: &Ctx, year: i32, period: u32) -> Value {
    let (s, b) = post(
        c,
        "/api/v1/vat-returns",
        json!({ "year": year, "period": period }),
    )
    .await;
    assert_eq!(s, 201, "création : {b}");
    b
}

async fn deposer(c: &Ctx, id: i64, version: i64, ack: bool) -> (u16, Value) {
    post(
        c,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": version, "acknowledgeStale": ack }),
    )
    .await
}

/// Le XML d'un décompte : `(statut, corps, compte rendu)`.
async fn xml_avec(
    c: &Ctx,
    base: &str,
    jeton: &str,
    id: i64,
) -> (u16, String, Option<Value>, String) {
    let resp = c
        .client
        .get(format!("{base}/api/v1/vat-returns/{id}/xml"))
        .bearer_auth(jeton)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let cr = resp.headers().get("kesh-vat-xml-report").map(|h| {
        let brut = percent_encoding::percent_decode_str(h.to_str().unwrap())
            .decode_utf8()
            .unwrap()
            .into_owned();
        serde_json::from_str::<Value>(&brut).unwrap()
    });
    let cd = resp
        .headers()
        .get("content-disposition")
        .map(|h| h.to_str().unwrap().to_string())
        .unwrap_or_default();
    (status, resp.text().await.unwrap(), cr, cd)
}

async fn xml(c: &Ctx, id: i64) -> String {
    let (s, corps, _, _) = xml_avec(c, &c.base_url, &c.admin, id).await;
    assert_eq!(s, 200, "{corps}");
    corps
}

fn sha256(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

async fn traces(pool: &MySqlPool, action: &str) -> Vec<(String, Option<i64>, Value)> {
    let lignes: Vec<(String, Option<i64>, Vec<u8>)> = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id, details_json FROM audit_log WHERE action = ? \
         ORDER BY id",
    )
    .bind(action)
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .into_iter()
        .map(|(t, k, d)| (t, k, serde_json::from_slice(&d).unwrap()))
        .collect()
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

// ---------------------------------------------------------------------------
// AC-2, AC-3, AC-5, AC-6, AC-15 — la création et l'instantané
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_creation_fige_le_formulaire_ligne_pour_ligne(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    saisir_une_vente_etrangere(&c, "2025-02-20").await;
    let (s, form) = get(&c, "/api/v1/vat-periods/2025/1/form").await;
    assert_eq!(s, 200, "{form}");

    let resp = c
        .client
        .post(format!("{}/api/v1/vat-returns", c.base_url))
        .bearer_auth(&c.admin)
        .json(&json!({ "year": 2025, "period": 1 }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 201);
    let location = resp.headers()["location"].to_str().unwrap().to_string();
    let r: Value = resp.json().await.unwrap();
    let id = r["id"].as_i64().unwrap();
    assert_eq!(location, format!("/api/v1/vat-returns/{id}"));
    for (cle, attendu) in [
        ("status", json!("draft")),
        ("kind", json!("initial")),
        ("revision", json!(1)),
        ("version", json!(0)),
        ("year", json!(2025)),
        ("period", json!(1)),
        ("periodStart", json!("2025-01-01")),
        ("periodEnd", json!("2025-03-31")),
        ("method", json!("effective")),
        ("periodicity", json!("quarterly")),
        ("consideration", json!("agreed")),
        ("roundPayableTo5ct", json!(false)),
        ("amountDue", Value::Null),
        ("xmlSha256", Value::Null),
        ("filedAt", Value::Null),
        ("filedByLabel", Value::Null),
        ("reopenedByLabel", Value::Null),
        ("supersedesId", Value::Null),
    ] {
        assert_eq!(r[cle], attendu, "{cle} : {r}");
    }
    // AC-3 : les chiffres, lignes par taux, acquisitions et totaux du formulaire.
    for cle in ["figures", "suppliesPerRate", "acquisitions", "totals"] {
        assert_eq!(r[cle], form[cle], "{cle}");
    }
    assert_eq!(r["computedAmountDue"], form["totals"]["payableRounded"]);
    let (s, detail) = get(&c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!((s, &detail), (200, &r));

    // AC-6 : les lignes, celles du formulaire, sans la ligne étrangère.
    let (s, lignes) = get(&c, &format!("/api/v1/vat-returns/{id}/lines")).await;
    assert_eq!(s, 200, "{lignes}");
    let lignes = lignes.as_array().unwrap();
    let ids_form: std::collections::BTreeSet<i64> = form["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["lineId"].as_i64().unwrap())
        .collect();
    let ids_instantane: std::collections::BTreeSet<i64> = lignes
        .iter()
        .map(|l| l["journalEntryLineId"].as_i64().unwrap())
        .collect();
    assert_eq!(ids_form, ids_instantane);
    for cle in [
        "journalEntryId",
        "journalEntryLineId",
        "entryNumber",
        "entryDate",
        "accountId",
        "accountNumber",
        "vatCodeId",
        "vatCode",
        "rateCategory",
        "vatRole",
        "lineAmount",
        "formBox",
        "rate",
        "amount",
        "baseAmount",
    ] {
        assert!(lignes[0].get(cle).is_some(), "{cle} : {}", lignes[0]);
    }
    // Les parts impôt des lignes redonnent l'impôt dû des ventes.
    let somme_200: rust_decimal::Decimal = lignes
        .iter()
        .filter(|l| l["formBox"] == json!(200))
        .map(|l| dec_de(&l["baseAmount"]))
        .sum();
    let chiffre_200 = form["figures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["box"] == json!(200))
        .unwrap();
    assert_eq!(somme_200, dec_de(&chiffre_200["amount"]));

    // AC-15 : une trace `vat_return.created`.
    let t = traces(&pool, "vat_return.created").await;
    assert_eq!(t.len(), 1);
    let d = &t[0].2;
    assert_eq!(d["year"], 2025);
    assert_eq!(d["period"], 1);
    assert_eq!(d["kind"], "initial");
    assert_eq!(d["rounding_5ct"], false);
    assert_eq!(d["lines"], json!(lignes.len()));
    assert_eq!(d["computed_amount_due"], r["computedAmountDue"]);
    assert!(d.get("amount_due").is_none());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_ordre_des_refus_de_la_creation(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let avant = nombre_de_traces(&pool).await;
    let cas: Vec<(Value, u16, &str)> = vec![
        // Forme du corps d'abord, même sur une année non réglée.
        (json!({ "year": 2019 }), 400, "VALIDATION_ERROR"),
        (
            json!({ "year": 2019, "period": 1, "kind": "correction" }),
            400,
            "VALIDATION_ERROR",
        ),
        (
            json!({ "year": 2025, "period": 1, "kind": "annual" }),
            400,
            "VALIDATION_ERROR",
        ),
        (
            json!({ "year": 2025, "period": 13 }),
            400,
            "VALIDATION_ERROR",
        ),
        (
            json!({ "year": 2025, "period": 0 }),
            400,
            "VALIDATION_ERROR",
        ),
        // L'année bornée comme celle de `GET /?year=` (revue P1, L5).
        (json!({ "year": 999, "period": 1 }), 400, "VALIDATION_ERROR"),
        (
            json!({ "year": 2019, "period": 1 }),
            409,
            "VAT_FORM_UNAVAILABLE",
        ),
        (
            json!({ "year": 2025, "period": 5 }),
            404,
            "VAT_PERIOD_NOT_FOUND",
        ),
        (
            json!({ "year": 2025, "period": 2 }),
            409,
            "VAT_RETURN_PERIOD_NOT_ENDED",
        ),
    ];
    for (corps, statut, code) in cas {
        let (s, b) = post(&c, "/api/v1/vat-returns", corps.clone()).await;
        assert_eq!((s, code_erreur(&b)), (statut, code), "{corps} → {b}");
        if code == "VALIDATION_ERROR" && corps.get("kind").is_some() {
            assert!(
                b["error"]["message"].as_str().unwrap().contains("kind"),
                "{b}"
            );
        }
        if corps["period"] == json!(13) {
            assert!(
                b["error"]["message"].as_str().unwrap().contains("period"),
                "{b}"
            );
        }
        if code == "VAT_RETURN_PERIOD_NOT_ENDED" {
            assert_eq!(
                b["error"]["details"],
                json!({ "year": 2025, "period": 2, "till": "2025-06-30" })
            );
        }
    }
    let premier = creer(&c, 2025, 1).await;
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 1 }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_DRAFT_EXISTS"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "existingId": premier["id"] })
    );
    // Seule la création réussie écrit une trace.
    assert_eq!(nombre_de_traces(&pool).await, avant + 1);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_returns")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

/// Le nombre de décomptes en base.
async fn nombre_de_decomptes(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM vat_returns")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// AC-2 étape 6 (revue P1, M2) : un formulaire non déposable — une ligne de TVA
/// datée d'un jour non inscrit — refuse la création en `409
/// VAT_XML_FORM_NOT_FILEABLE`, **même corps** que `GET …/xml` de la période, sans
/// ligne ni trace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_formulaire_non_deposable_refuse_la_creation(pool: MySqlPool) {
    let c = setup_a(&pool, Some(instant("2025-07-15T10:00:00Z"))).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2025, 5, 1), &[effective_trimestrielle(2025)]).await;
    common::xml_tva::uid_valide(&pool, cid).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let a = c.seeded.accounts.clone();
    saisir(&c, vente(&c, "2025-05-10", normal, "100.00", "8.10")).await;
    poser_sql(
        &c,
        d(2025, 4, 10),
        &[
            (a["1100"], "108.10", "0", None),
            (a["3000"], "0", "100.00", Some((normal, "base", 1))),
            (c.tva_due, "0", "8.10", Some((normal, "tax", 1))),
        ],
    )
    .await;
    let (s_xml, attendu) = get(&c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(s_xml, 409, "{attendu}");
    let traces_avant = nombre_de_traces(&pool).await;
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 2 }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_XML_FORM_NOT_FILEABLE"),
        "{b}"
    );
    assert_eq!(b, attendu, "même corps que GET …/xml");
    assert_eq!(nombre_de_decomptes(&pool).await, 0);
    assert_eq!(nombre_de_traces(&pool).await, traces_avant, "aucune trace");
}

/// AC-2 étape 6 (revue P1, M2) : un fichier que l'AFC refuserait (UID au chiffre
/// de contrôle faux, taux non publié) refuse la création en `422
/// VAT_XML_REJECTED`, mêmes motifs que `GET …/xml`, sans ligne ni trace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_fichier_refuse_refuse_la_creation(pool: MySqlPool) {
    let c = setup_a(&pool, Some(instant("2025-07-15T10:00:00Z"))).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    common::xml_tva::poser_uid(&pool, cid, common::xml_tva::UID_CONTROLE_FAUX).await;
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from) \
         VALUES (?, 'essai', 'Taux fictif', 5.00, '2020-01-01')",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let aq = code(
        &pool,
        cid,
        ("AQE", "CH"),
        "acquisition",
        Some(400),
        Some("essai"),
    )
    .await;
    saisir(&c, acquisition(&c, "2025-05-02", aq, "5.00")).await;
    let (s_xml, attendu) = get(&c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(s_xml, 422, "{attendu}");
    let traces_avant = nombre_de_traces(&pool).await;
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 2 }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (422, "VAT_XML_REJECTED"), "{b}");
    assert_eq!(b, attendu, "même corps que GET …/xml");
    assert_eq!(nombre_de_decomptes(&pool).await, 0);
    assert_eq!(nombre_de_traces(&pool).await, traces_avant, "aucune trace");
}

/// Story 86-5a1 (AC-26) — une année passée en TDFN dont les écritures sont
/// codées au jeu effectif (lignes de TVA comprises) : le formulaire est servi,
/// bloqué par `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, et la création du brouillon
/// refusée comme le XML de la période (`409 VAT_XML_FORM_NOT_FILEABLE`, même
/// corps), sans décompte ni trace. Monté après la fin du semestre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_annee_tdfn_non_comptable_est_refusee_comme_le_xml(pool: MySqlPool) {
    let (c, k) = monter_a(&pool, "2025-07-15T10:00:00Z").await;
    ecritures_t1(&c, &k).await;
    sqlx::query(
        "UPDATE vat_years SET method = 'net_tax_rate', periodicity = 'half_yearly' \
         WHERE company_id = ? AND year = 2025",
    )
    .bind(c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let (s, form) = get(&c, "/api/v1/vat-periods/2025/1/form").await;
    assert_eq!(s, 200, "{form}");
    assert!(
        form["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w["code"] == "VAT_FORM_LINE_NOT_SERVED_BY_METHOD" && w["blocking"] == true),
        "{form}"
    );
    // Story 86-9 (C-9-19) : chaque ligne non comptée porte sa raison, de la liste
    // close ; une ligne de TVA saisie (non contre-passée) a l'origine `entry`.
    let raisons: Vec<(String, String)> = form["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|w| w["code"] == "VAT_FORM_LINE_NOT_SERVED_BY_METHOD")
        .map(|w| {
            (
                w["reason"].as_str().unwrap_or("absente").to_string(),
                w["origin"].as_str().unwrap_or("-").to_string(),
            )
        })
        .collect();
    assert!(!raisons.is_empty(), "{form}");
    for (raison, origine) in &raisons {
        assert!(
            [
                "sale_without_activity",
                "activity_code_not_valid_for_method",
                "activity_code_in_effective",
                "sale_tax_line",
                "input_tax_line",
                "correction_not_counted"
            ]
            .contains(&raison.as_str()),
            "{raison} : {form}"
        );
        if raison == "sale_tax_line" || raison == "input_tax_line" {
            assert_eq!(origine, "entry", "{form}");
        }
    }
    let (s_xml, attendu) = get(&c, &chemin_xml(2025, 1, "")).await;
    assert_eq!(s_xml, 409, "{attendu}");
    let traces_avant = nombre_de_traces(&pool).await;
    let (s2, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 1 }),
    )
    .await;
    assert_eq!(
        (s2, code_erreur(&b)),
        (409, "VAT_XML_FORM_NOT_FILEABLE"),
        "{b}"
    );
    assert_eq!(b, attendu, "même corps que GET …/xml");
    assert_eq!(nombre_de_decomptes(&pool).await, 0);
    assert_eq!(nombre_de_traces(&pool).await, traces_avant, "aucune trace");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_periode_se_depose_le_lendemain_de_son_dernier_jour(pool: MySqlPool) {
    let (c, k) = monter_a(&pool, "2025-03-31T20:00:00Z").await;
    ecritures_t1(&c, &k).await;
    // 2025-03-31 20:00 UTC est encore le 31 mars à Zurich.
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 1 }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_PERIOD_NOT_ENDED"),
        "{b}"
    );
    let lendemain = servir(etat(&pool, Some(instant("2025-04-01T08:00:00Z")))).await;
    let (s, b) = req(
        &c,
        &lendemain,
        &c.admin,
        reqwest::Method::POST,
        "/api/v1/vat-returns",
        Some(json!({ "year": 2025, "period": 1 })),
    )
    .await;
    assert_eq!(s, 201, "{b}");
}

// ---------------------------------------------------------------------------
// AC-4, AC-8 — l'en-tête figé, le XML de l'instantané
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_xml_du_brouillon_est_celui_de_l_instantane(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let vente_normale = ecritures_t1(&c, &k).await;
    let r = creer(&c, 2025, 1).await;
    let id = r["id"].as_i64().unwrap();
    let avant = xml(&c, id).await;
    // generationTime = l'instant de l'horloge à la création, à la seconde.
    assert_eq!(
        valeur(&avant, "generationTime").unwrap(),
        "2025-04-15T10:00:00Z"
    );
    assert_eq!(valeur(&avant, "typeOfSubmission").unwrap(), "1");
    assert_eq!(
        valeur(&avant, "businessReferenceId").unwrap(),
        format!("kesh-2025-01-01_2025-03-31-1-{id}")
    );
    // L'UID figé : celui de l'inscription, à la graphie près.
    assert!(
        avant.contains(UID_FICTIF.trim_start_matches("CHE")),
        "UID figé absent : {avant}"
    );

    // (a) le grand livre change, le nom de la société aussi : le XML du
    // brouillon ne change pas d'un octet.
    let mut put = vente(&c, "2025-02-03", k.normal, "2000.00", "162.00");
    put["version"] = json!(1);
    let (s, b) = req(
        &c,
        &c.base_url,
        &c.admin,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{vente_normale}"),
        Some(put),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    saisir(&c, vente(&c, "2025-03-03", k.normal, "300.00", "24.30")).await;
    sqlx::query("UPDATE companies SET name = 'Nom changé SA' WHERE id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(xml(&c, id).await, avant, "XML tiré du grand livre ?");

    // (b) téléchargé à un autre instant : les mêmes octets.
    let plus_tard = servir(etat(&pool, Some(instant("2025-05-20T09:00:00Z")))).await;
    let (s, apres, cr, _) = xml_avec(&c, &plus_tard, &c.admin, id).await;
    assert_eq!(s, 200);
    assert_eq!(apres, avant);
    let cr = cr.unwrap();
    assert_eq!(cr["vatReturnId"], id);
    assert_eq!(cr["status"], "draft");
    assert_eq!(cr["matchesFiledSha256"], Value::Null);
    assert!(
        cr["notices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n["code"] == "PORTAL_500_510_FALSE_DIFFERENCE")
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_xml_d_un_depot_rend_son_empreinte_et_se_trace(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let (_, cle) = create_key_via_http(&c.client, &c.base_url, &c.admin, "Clé", "read").await;
    let r = creer(&c, 2025, 1).await;
    let id = r["id"].as_i64().unwrap();
    let (s, b) = deposer(&c, id, 0, false).await;
    assert_eq!(s, 200, "{b}");
    let sha = b["vatReturn"]["xmlSha256"].as_str().unwrap().to_string();
    let avant = nombre_de_traces(&pool).await;
    let (s, corps, cr, _) = xml_avec(&c, &c.base_url, &cle, id).await;
    assert_eq!(s, 200);
    // (c) l'empreinte du fichier téléchargé est celle du dépôt.
    assert_eq!(sha256(&corps), sha);
    let cr = cr.unwrap();
    assert_eq!(cr["matchesFiledSha256"], true);
    assert_eq!(cr["status"], "filed");
    // (e) la trace, par la clé d'API.
    assert_eq!(nombre_de_traces(&pool).await, avant + 1);
    let (action, actor_type, cle_id, details) = derniere_trace(&pool).await;
    assert_eq!(
        (action.as_str(), actor_type.as_str()),
        ("report.exported", "api_key")
    );
    assert!(cle_id.is_some());
    assert_eq!(
        details,
        json!({
            "report_type": "vat-return",
            "format": "xml",
            "vat_return_id": id,
            "year": 2025,
            "period": 1,
            "kind": "initial",
            "revision": 1,
            "status": "filed",
            "submission_type": 1,
        })
    );
    // Aucune trace sur 404.
    let (s, b) = get(&c, "/api/v1/vat-returns/999999/xml").await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"));
    assert_eq!(nombre_de_traces(&pool).await, avant + 1);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_rectificatif_porte_le_type_2_et_son_suffixe(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let r = creer(&c, 2025, 1).await;
    let id = r["id"].as_i64().unwrap();
    // (d) un `correction` posé par SQL direct (84-4a n'est pas livrée).
    sqlx::query("UPDATE vat_returns SET kind = 'correction' WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, corps, _, cd) = xml_avec(&c, &c.base_url, &c.admin, id).await;
    assert_eq!(s, 200, "{corps}");
    assert_eq!(valeur(&corps, "typeOfSubmission").unwrap(), "2");
    assert!(
        valeur(&corps, "businessReferenceId")
            .unwrap()
            .ends_with(&format!("-2-{id}"))
    );
    let nom = percent_encoding::percent_decode_str(cd.split("filename*=UTF-8'").nth(1).unwrap())
        .decode_utf8()
        .unwrap()
        .into_owned();
    assert!(nom.contains("rectificatif"), "{nom}");
}

// ---------------------------------------------------------------------------
// AC-9, AC-11, AC-15 — le dépôt
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_depot_nominal_propose_le_verrou_sans_le_poser(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let (_, cle) = create_key_via_http(&c.client, &c.base_url, &c.admin, "Clé", "read-write").await;
    let r = creer(&c, 2025, 1).await;
    let id = r["id"].as_i64().unwrap();
    let avant_xml = xml(&c, id).await;
    // Version périmée.
    let (s, b) = deposer(&c, id, 7, false).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{b}"
    );
    // Par la clé `read-write`.
    let (s, b) = req(
        &c,
        &c.base_url,
        &cle,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{id}/file"),
        Some(json!({ "version": 0 })),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["staleAcknowledged"], false);
    assert_eq!(b["notices"], json!([]));
    assert_eq!(
        b["booksLock"],
        json!({ "current": null, "proposedThrough": "2025-03-31", "canAdvance": true })
    );
    let v = &b["vatReturn"];
    assert_eq!(v["status"], "filed");
    assert_eq!(v["version"], 1);
    assert_eq!(v["amountDue"], Value::Null);
    assert_eq!(v["computedAmountDue"], r["computedAmountDue"]);
    assert_eq!(v["filedAt"], "2025-04-15T10:00:00");
    assert_eq!(v["filedByLabel"], "admin");
    assert_eq!(v["xmlSha256"].as_str().unwrap(), sha256(&avant_xml));
    // Le verrou de période n'est pas écrit.
    let borne: Option<NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
            .bind(c.seeded.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(borne, None);
    // L'audit, par la clé.
    let t = traces(&pool, "vat_return.filed").await;
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].0, "api_key");
    assert!(t[0].1.is_some());
    assert_eq!(t[0].2["stale_acknowledged"], false);
    assert_eq!(t[0].2["stale"], Value::Null);
    assert_eq!(t[0].2["xml_sha256"], v["xmlSha256"]);
    assert_eq!(t[0].2["computed_amount_due"], r["computedAmountDue"]);
    assert!(t[0].2["xml_payable_tax"].is_string());
    // Double dépôt : refusé, sans trace.
    let (s, b) = deposer(&c, id, 1, false).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_ALREADY_FILED"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "existingId": id, "status": "filed", "revision": 1 })
    );
    assert_eq!(traces(&pool, "vat_return.filed").await.len(), 1);
    // Une seconde création de la période : déjà déposée.
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 1 }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_ALREADY_FILED"),
        "{b}"
    );
    // Le verrou proposé s'avance par le geste existant.
    let (s, b) = post(
        &c,
        "/api/v1/companies/current/books-lock",
        json!({ "through": "2025-03-31" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_verrou_deja_au_dela_n_est_pas_propose(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    sqlx::query("UPDATE companies SET books_locked_through = '2025-04-10' WHERE id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = deposer(&c, id, 0, false).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b["booksLock"],
        json!({ "current": "2025-04-10", "proposedThrough": null, "canAdvance": false })
    );
}

// ---------------------------------------------------------------------------
// AC-10 — le brouillon périmé
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ecriture_comptee_modifiee_rend_le_brouillon_perime(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let vente_normale = ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    let du_brouillon = xml(&c, id).await;
    let mut put = vente(&c, "2025-02-03", k.normal, "1100.00", "89.10");
    put["version"] = json!(1);
    let (s, b) = req(
        &c,
        &c.base_url,
        &c.admin,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{vente_normale}"),
        Some(put),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = deposer(&c, id, 0, false).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_STALE"), "{b}");
    let d = &b["error"]["details"];
    assert_eq!(d["acknowledgeable"], true);
    // La base et l'impôt de la vente : deux lignes d'écriture modifiées, sous des
    // identifiants neufs (le `PUT` réécrit les lignes).
    assert_eq!(d["linesChanged"], 2, "{d}");
    assert_eq!(
        (d["linesAdded"].clone(), d["linesRemoved"].clone()),
        (json!(0), json!(0))
    );
    assert!(
        d["figures"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["box"] == 200),
        "{d}"
    );
    assert_eq!(d["settingsChanged"], false);
    assert_eq!(traces(&pool, "vat_return.filed").await.len(), 0);
    // Avec l'accusé : déposé sur l'instantané.
    let (s, b) = deposer(&c, id, 0, true).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["staleAcknowledged"], true);
    assert_eq!(
        b["vatReturn"]["xmlSha256"].as_str().unwrap(),
        sha256(&du_brouillon)
    );
    let t = traces(&pool, "vat_return.filed").await;
    assert_eq!(t[0].2["stale_acknowledged"], true);
    assert_eq!(t[0].2["stale"]["lines_changed"], 2);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ecriture_codee_neuve_compte_une_ligne_ajoutee(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    saisir(
        &c,
        vente_sans_tva(&c, "2025-03-10", k.exportation, "300.00"),
    )
    .await;
    let (s, b) = deposer(&c, id, 0, false).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_STALE"), "{b}");
    assert_eq!(b["error"]["details"]["linesAdded"], 1);
    assert_eq!(
        b["error"]["details"]["lineIds"]["added"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

/// C-0-20 (amende C-0-15) : un réglage de l'année changé depuis le brouillon
/// refuse le dépôt, même avec l'accusé ; rétabli, le dépôt passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_reglage_change_refuse_le_depot_meme_accuse(pool: MySqlPool) {
    reglage_change_ou_supprime(pool, false).await;
}

/// C-0-20 : de même pour l'année de réglage supprimée, puis recréée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_reglage_supprime_refuse_le_depot_meme_accuse(pool: MySqlPool) {
    reglage_change_ou_supprime(pool, true).await;
}

async fn reglage_change_ou_supprime(pool: MySqlPool, supprime: bool) {
    {
        let (c, k) = monter(&pool).await;
        ecritures_t1(&c, &k).await;
        let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
        let du_brouillon = xml(&c, id).await;
        let sql = if supprime {
            "DELETE FROM vat_years WHERE company_id = ? AND year = 2025"
        } else {
            "UPDATE vat_years SET method = 'net_tax_rate', periodicity = 'half_yearly' \
             WHERE company_id = ? AND year = 2025"
        };
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(c.seeded.company_id)
            .execute(&pool)
            .await
            .unwrap();
        let (s, b) = deposer(&c, id, 0, false).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (409, "VAT_RETURN_STALE"),
            "{supprime} {b}"
        );
        let d = &b["error"]["details"];
        assert_eq!(d["settingsChanged"], true);
        assert_eq!(d["acknowledgeable"], false, "{d}");
        assert_eq!(d["reason"]["code"], "settings_changed", "{d}");
        // L'accusé ne lève pas ce refus de certitude ; rien n'est écrit.
        let (s, b) = deposer(&c, id, 0, true).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (409, "VAT_RETURN_STALE"),
            "{supprime} {b}"
        );
        assert_eq!(b["error"]["details"]["acknowledgeable"], false);
        assert!(traces(&pool, "vat_return.filed").await.is_empty());
        let statut: String = sqlx::query_scalar("SELECT status FROM vat_returns WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(statut, "draft");
        // Le réglage rétabli (permis : rien n'est déposé), le dépôt passe sans accusé.
        if supprime {
            let mut tx = pool.begin().await.unwrap();
            kesh_db::repositories::vat_settings::create_year_in_tx(
                &mut tx,
                c.seeded.company_id,
                &kesh_core::accounting::vat_settings::ReglageAnnee {
                    year: 2025,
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
        } else {
            sqlx::query(
                "UPDATE vat_years SET method = 'effective', periodicity = 'quarterly' \
                 WHERE company_id = ? AND year = 2025",
            )
            .bind(c.seeded.company_id)
            .execute(&pool)
            .await
            .unwrap();
        }
        let (s, b) = deposer(&c, id, 0, false).await;
        assert_eq!(s, 200, "{supprime} {b}");
        assert_eq!(b["staleAcknowledged"], false);
        assert_eq!(
            b["vatReturn"]["xmlSha256"].as_str().unwrap(),
            sha256(&du_brouillon)
        );
    }
}

/// C-0-20 (revue P2, L-3) : un **mode** changé seul, puis un réglage changé
/// **avec** un grand livre changé, refusent le dépôt sans accusé possible.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_mode_change_seul_ou_avec_le_grand_livre_refuse_le_depot(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    let refuse = |b: &Value| {
        assert_eq!(code_erreur(b), "VAT_RETURN_STALE", "{b}");
        assert_eq!(b["error"]["details"]["acknowledgeable"], false, "{b}");
        assert_eq!(
            b["error"]["details"]["reason"]["code"], "settings_changed",
            "{b}"
        );
    };
    // Le mode seul.
    sqlx::query(
        "UPDATE vat_years SET consideration = 'received', received_authorized_on = '2024-12-01', \
         afc_reference = 'Décision fictive' WHERE company_id = ? AND year = 2025",
    )
    .bind(c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let (s, b) = deposer(&c, id, 0, true).await;
    assert_eq!(s, 409, "{b}");
    refuse(&b);
    // Le mode rétabli, la méthode changée, et une écriture codée neuve.
    sqlx::query(
        "UPDATE vat_years SET consideration = 'agreed', received_authorized_on = NULL, \
         afc_reference = NULL, method = 'net_tax_rate' WHERE company_id = ? AND year = 2025",
    )
    .bind(c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    saisir(
        &c,
        vente_sans_tva(&c, "2025-03-10", k.exportation, "300.00"),
    )
    .await;
    let (s, b) = deposer(&c, id, 0, true).await;
    assert_eq!(s, 409, "{b}");
    refuse(&b);
    assert!(traces(&pool, "vat_return.filed").await.is_empty());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_nom_change_seul_se_depose_avec_accuse(pool: MySqlPool) {
    // (iv) le nom de la société seul.
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    sqlx::query("UPDATE companies SET name = 'Autre nom SA' WHERE id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = deposer(&c, id, 0, false).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_STALE"), "{b}");
    assert_eq!(
        b["error"]["details"]["header"],
        json!({ "uid": false, "organisationName": true })
    );
    assert_eq!(deposer(&c, id, 0, true).await.0, 200);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_inscription_retiree_se_depose_avec_accuse(pool: MySqlPool) {
    // (v) l'inscription retirée (réglage inchangé) : le recalcul refuse.
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    sqlx::query("DELETE FROM vat_registrations WHERE company_id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = deposer(&c, id, 0, false).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_STALE"), "{b}");
    assert_eq!(
        b["error"]["details"]["reason"]["code"],
        "VAT_FORM_UNAVAILABLE"
    );
    assert_eq!(b["error"]["details"]["acknowledgeable"], true);
    assert_eq!(deposer(&c, id, 0, true).await.0, 200);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_arrondi_contraire_au_reglage_n_est_pas_un_ecart(pool: MySqlPool) {
    // (vi) un arrondi contraire au réglage n'est jamais une cause de péremption.
    let (c, k) = monter(&pool).await;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "100.70", "8.16")).await;
    let (s, r) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 1, "roundPayableTo5ct": true }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["roundPayableTo5ct"], true);
    assert_eq!(r["computedAmountDue"], "8.15");
    let (s, b) = deposer(&c, r["id"].as_i64().unwrap(), 0, false).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["staleAcknowledged"], false);
}

/// AC-9 — la vue de lecture tardive : une écriture codée tenue ouverte par une
/// seconde connexion (exercice verrouillé, puis verrou partagé de la clé
/// étrangère sur `companies` par son `INSERT`) est vue par le recalcul du dépôt,
/// qui l'attend. ⚠️ Ce que le test prouve, et seulement cela : le dépôt n'ouvre
/// pas sa vue avant ses verrous (mutation « lecture ordinaire avant
/// `lock_for_filing_in_tx` » → rouge). Il attend ici dès la **sentinelle** (rang 1,
/// bloquée par le verrou de la clé étrangère), non l'exercice (rang 3) : il
/// resterait vert sans le rang 3 (revue P1, L3).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_vue_du_recalcul_s_ouvre_apres_les_verrous(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    let mut tx = pool.begin().await.unwrap();
    let _: Vec<(i64,)> = sqlx::query_as("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(c.seeded.fiscal_year_id)
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    let e: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 9000, '2025-03-12', 'OD', 'Écriture fictive') \
         RETURNING id",
    )
    .bind(c.seeded.company_id)
    .bind(c.seeded.fiscal_year_id)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    for (rang, (compte, debit, credit, tva)) in [
        (c.seeded.accounts["1100"], "300.00", "0", None),
        (
            c.seeded.accounts["3000"],
            "0",
            "300.00",
            Some(k.exportation),
        ),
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
        .bind(tva)
        .bind(tva.map(|_| "base"))
        .bind(tva.map(|_| 1i16))
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    let client = c.client.clone();
    let url = format!("{}/api/v1/vat-returns/{id}/file", c.base_url);
    let jeton = c.admin.clone();
    let depot = tokio::spawn(async move {
        let resp = client
            .post(url)
            .bearer_auth(jeton)
            .json(&json!({ "version": 0 }))
            .send()
            .await
            .unwrap();
        (resp.status().as_u16(), resp.json::<Value>().await.unwrap())
    });
    let vu = kesh_db::test_fixtures::attendre_une_requete_en_cours(&pool, &["FOR UPDATE"], || {
        depot.is_finished()
    })
    .await;
    assert!(vu, "le dépôt n'a pas attendu");
    tx.commit().await.unwrap();
    let (s, b) = depot.await.unwrap();
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_STALE"), "{b}");
    assert_eq!(b["error"]["details"]["linesAdded"], 1);
    assert_eq!(b["error"]["details"]["acknowledgeable"], true);
}

// ---------------------------------------------------------------------------
// AC-12 — le dépôt gèle (avec 84-2) ; la sérialisation par l'exercice
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_depot_gele_l_ecriture_et_la_periode(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let vente_normale = ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    assert_eq!(deposer(&c, id, 0, false).await.0, 200);
    let mut put = vente(&c, "2025-02-03", k.normal, "1100.00", "89.10");
    put["version"] = json!(1);
    let (s, b) = req(
        &c,
        &c.base_url,
        &c.admin,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{vente_normale}"),
        Some(put),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_FROZEN"), "{b}");
    let (s, b) = post(
        &c,
        "/api/v1/journal-entries",
        vente(&c, "2025-03-20", k.normal, "10.00", "0.81"),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
}

/// La transaction de dépôt tient les exercices de la période (rang 3) : une
/// création codée datée de la période, à `innodb_lock_wait_timeout = 1`, attend
/// puis échoue en 1205.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_transaction_de_depot_serialise_les_ecrivains(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    let mut tx = pool.begin().await.unwrap();
    vr::lock_for_filing_in_tx(&mut tx, c.seeded.company_id, id, 0)
        .await
        .unwrap();
    // Une seconde connexion à `innodb_lock_wait_timeout = 1` : l'écrivain du
    // journal tient d'abord l'exercice de sa date (84-2) ; il attend, puis
    // échoue.
    let pressee = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(1)
        .after_connect(|conn, _| {
            Box::pin(async move {
                sqlx::query("SET SESSION innodb_lock_wait_timeout = 1")
                    .execute(conn)
                    .await?;
                Ok(())
            })
        })
        .connect_with((*pool.connect_options()).clone())
        .await
        .unwrap();
    let a = &c.seeded.accounts;
    let ligne = |compte: i64, debit: rust_decimal::Decimal, credit: rust_decimal::Decimal| {
        kesh_db::entities::journal_entry::NewJournalEntryLine {
            account_id: compte,
            debit,
            credit,
            project_id: None,
            foreign: None,
            vat: None,
        }
    };
    let cent = rust_decimal::Decimal::ONE_HUNDRED;
    let zero = rust_decimal::Decimal::ZERO;
    let res = journal_entries::create(
        &pressee,
        c.seeded.fiscal_year_id,
        kesh_db::entities::audit_log::Acteur::utilisateur(c.seeded.admin_user_id),
        kesh_db::entities::journal_entry::NewJournalEntry {
            company_id: c.seeded.company_id,
            entry_date: d(2025, 3, 25),
            journal: kesh_db::entities::Journal::OD,
            description: "concurrente".into(),
            project_id: None,
            lines: vec![ligne(a["1100"], cent, zero), ligne(a["3000"], zero, cent)],
        },
    )
    .await;
    assert!(
        res.is_err(),
        "l'écriture a passé pendant le dépôt : {res:?}"
    );
    tx.rollback().await.unwrap();
    // Le dépôt abandonné, la même écriture passe.
    let res = journal_entries::create(
        &pressee,
        c.seeded.fiscal_year_id,
        kesh_db::entities::audit_log::Acteur::utilisateur(c.seeded.admin_user_id),
        kesh_db::entities::journal_entry::NewJournalEntry {
            company_id: c.seeded.company_id,
            entry_date: d(2025, 3, 25),
            journal: kesh_db::entities::Journal::OD,
            description: "concurrente".into(),
            project_id: None,
            lines: vec![ligne(a["1100"], cent, zero), ligne(a["3000"], zero, cent)],
        },
    )
    .await;
    assert!(res.is_ok(), "{res:?}");
    let _ = k;
}

// ---------------------------------------------------------------------------
// Story 84-7 (entrée 12) — le cycle dépôt ↔ écrivain du journal, des deux côtés
// ---------------------------------------------------------------------------

/// Une requête `POST` lancée en tâche ; rend `(statut, corps)`.
fn en_tache(c: &Ctx, chemin: &str, corps: Value) -> tokio::task::JoinHandle<(u16, Value)> {
    let client = c.client.clone();
    let url = format!("{}{chemin}", c.base_url);
    let jeton = c.admin.clone();
    tokio::spawn(async move {
        let resp = client
            .post(url)
            .bearer_auth(jeton)
            .json(&corps)
            .send()
            .await
            .unwrap();
        let s = resp.status().as_u16();
        (s, resp.json::<Value>().await.unwrap_or(Value::Null))
    })
}

/// AC-4 (84-7) : **l'écrivain est la victime**. Une transaction de test alourdie
/// tient la sentinelle de la société (rang 1) ; `POST /journal-entries`, lancé
/// en tâche, tient l'exercice de sa date et attend, à l'`INSERT INTO
/// journal_entries`, le verrou partagé de la clé étrangère sur `companies` ; la
/// transaction de test prend alors les verrous du **vrai** dépôt
/// (`lock_for_filing_in_tx`, rangs 2 à 5 : l'exercice tenu par l'écrivain) —
/// cycle ; InnoDB annule la plus légère, l'écrivain, que son enveloppe rejoue.
/// Sans l'enveloppe (mutation M1), la route rend 500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_rejouee_quand_elle_perd_le_cycle_du_depot(pool: MySqlPool) {
    let capture = CaptureRejeu::installer();
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    let cid = c.seeded.company_id;
    let mut lourde = transaction_lourde(&pool).await;
    kesh_db::repositories::bank_accounts::acquire_company_sentinel_lock(&mut lourde, cid)
        .await
        .unwrap();
    let ecrivain = en_tache(
        &c,
        "/api/v1/journal-entries",
        vente(&c, "2025-03-20", k.normal, "10.00", "0.81"),
    );
    let vu = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["INSERT INTO journal_entries"],
        || ecrivain.is_finished(),
    )
    .await;
    assert!(vu, "l'écrivain n'a pas attendu la société");
    vr::lock_for_filing_in_tx(&mut lourde, cid, id, 0)
        .await
        .expect("la transaction de test doit gagner le cycle (sinon le test ne prouve rien)");
    lourde.rollback().await.unwrap();
    let (s, b) = ecrivain.await.unwrap();
    assert_eq!(s, 201, "l'écrivain victime du cycle : {b}");
    capture.exiger_un_rejeu("journal_entries::create_with_policy");
}

/// AC-5 (84-7) : **le dépôt est la victime**. Une transaction de test alourdie
/// tient l'exercice (même texte que l'étape 1 de `create_in_tx_inner`) ; le
/// dépôt, lancé en tâche, prend la sentinelle et `vat_years`, puis attend
/// l'exercice ; la transaction de test insère alors une écriture de la société
/// (clé étrangère sur `companies`, tenue par le dépôt) — cycle ; le dépôt, plus
/// léger, est annulé et rejoué. Sans l'enveloppe (mutation M2), 500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn depot_rejoue_quand_il_perd_le_cycle_d_un_ecrivain(pool: MySqlPool) {
    let capture = CaptureRejeu::installer();
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    let cid = c.seeded.company_id;
    let fy = c.seeded.fiscal_year_id;
    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query(
        "SELECT id, status, start_date, end_date, multi_currency FROM fiscal_years \
         WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(fy)
    .bind(cid)
    .fetch_optional(&mut *lourde)
    .await
    .unwrap()
    .expect("l'exercice du montage");
    let depot = en_tache(
        &c,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": 0 }),
    );
    let vu = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["fiscal_years", "FOR UPDATE"],
        || depot.is_finished(),
    )
    .await;
    assert!(vu, "le dépôt n'a pas attendu l'exercice");
    sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 9200, '2025-06-12', 'OD', 'Écriture fictive')",
    )
    .bind(cid)
    .bind(fy)
    .execute(&mut *lourde)
    .await
    .expect("la transaction de test doit gagner le cycle (sinon le test ne prouve rien)");
    lourde.rollback().await.unwrap();
    let (s, b) = depot.await.unwrap();
    assert_eq!(s, 200, "le dépôt victime du cycle : {b}");
    capture.exiger_un_rejeu("vat_returns::file");
}

// ---------------------------------------------------------------------------
// AC-13, AC-14 — la suppression et les refus
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seul_un_brouillon_se_supprime(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    async fn supprimer_par(c: &Ctx, id: i64, version: i64) -> (u16, Value) {
        let chemin = format!("/api/v1/vat-returns/{id}");
        req(
            c,
            &c.base_url,
            &c.admin,
            reqwest::Method::DELETE,
            &chemin,
            Some(json!({ "version": version })),
        )
        .await
    }
    let supprimer = |id: i64, version: i64| supprimer_par(&c, id, version);
    let (s, b) = supprimer(999_999, 1).await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"));
    assert_eq!(b["error"]["details"], json!({ "vatReturnId": 999_999 }));
    let (s, b) = supprimer(id, 3).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{b}"
    );
    let (s, _) = supprimer(id, 0).await;
    assert_eq!(s, 204);
    let t = traces(&pool, "vat_return.draft_deleted").await;
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].2["kind"], "initial");
    assert!(t[0].2["computed_amount_due"].is_string());
    let n: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vat_return_lines WHERE vat_return_id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(n, 0);
    // Une nouvelle création est admise ; déposée, elle ne se supprime plus.
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    assert_eq!(deposer(&c, id, 0, false).await.0, 200);
    for statut in ["filed", "reopened", "superseded"] {
        sqlx::query(
            "UPDATE vat_returns SET status = ?, reopened_at = filed_at, \
             reopened_by = filed_by, reopen_reason = 'Motif fictif' WHERE id = ?",
        )
        .bind(statut)
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
        let (s, b) = supprimer(id, 1).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (409, "VAT_RETURN_IMMUTABLE"),
            "{statut} {b}"
        );
        assert_eq!(b["error"]["details"], json!({ "status": statut }));
    }
    let n: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vat_return_lines WHERE vat_return_id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(n > 0, "les lignes d'un dépôt restent");
}

/// AC-14 — au dépôt d'un rectificatif dont la version remplacée n'est plus
/// rouverte, `NonCorrigeable` est démêlé en `VAT_RETURN_NOT_CORRECTABLE`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_rectificatif_dont_la_version_n_est_plus_rouverte(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let a = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    assert_eq!(deposer(&c, a, 0, false).await.0, 200);
    let cid = c.seeded.company_id;
    // La version A rouverte, un rectificatif B posé par le dépôt de 84-1, puis A
    // remise à `filed` (construction directe : la course est impossible sous
    // les verrous).
    sqlx::query(
        "UPDATE vat_returns SET status = 'reopened', reopened_at = filed_at, \
         reopened_by = filed_by, reopen_reason = 'Motif fictif' WHERE id = ?",
    )
    .bind(a)
    .execute(&pool)
    .await
    .unwrap();
    let ra = vr::find_by_id(&pool, cid, a).await.unwrap().unwrap();
    let i = ra.instantane().unwrap();
    let lignes: Vec<_> = vr::list_lines(&pool, cid, a)
        .await
        .unwrap()
        .iter()
        .map(|l| l.ligne().unwrap())
        .collect();
    let mut tx = pool.begin().await.unwrap();
    let b = vr::create_draft_in_tx(
        &mut tx,
        cid,
        c.seeded.admin_user_id,
        ra.created_at,
        VatReturnKind::Correction,
        Some(a),
        &i,
        &lignes,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    sqlx::query("UPDATE vat_returns SET status = 'filed' WHERE id = ?")
        .bind(a)
        .execute(&pool)
        .await
        .unwrap();
    let (s, corps) = deposer(&c, b.id, 0, true).await;
    assert_eq!(
        (s, code_erreur(&corps)),
        (409, "VAT_RETURN_NOT_CORRECTABLE"),
        "{corps}"
    );
    assert_eq!(
        corps["error"]["details"],
        json!({ "reason": "not_reopened", "status": "filed", "kind": "initial", "revision": 1 })
    );
    let _ = instantane_du_formulaire;
}

// ---------------------------------------------------------------------------
// AC-1 — rangs, clés, sociétés, méthodes
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rangs_cles_et_societes(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let cid = c.seeded.company_id;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    let lectures = [
        "/api/v1/vat-returns?year=2025".to_string(),
        format!("/api/v1/vat-returns/{id}"),
        format!("/api/v1/vat-returns/{id}/lines"),
        format!("/api/v1/vat-returns/{id}/xml"),
    ];
    let ecritures = [
        (
            reqwest::Method::POST,
            "/api/v1/vat-returns".to_string(),
            json!({ "year": 2025, "period": 1 }),
        ),
        (
            reqwest::Method::POST,
            format!("/api/v1/vat-returns/{id}/file"),
            json!({ "version": 0 }),
        ),
        (
            reqwest::Method::DELETE,
            format!("/api/v1/vat-returns/{id}"),
            json!({ "version": 0 }),
        ),
    ];
    // Consultation : lit, n'écrit pas.
    let consultation = un_utilisateur(&pool, cid, "consultation", Role::Consultation).await;
    let jwt = forge_jwt(consultation, "Consultation", cid);
    for chemin in &lectures {
        let (s, b) = req(&c, &c.base_url, &jwt, reqwest::Method::GET, chemin, None).await;
        assert_eq!(s, 200, "{chemin} {b}");
    }
    for (m, chemin, corps) in &ecritures {
        let (s, _) = req(
            &c,
            &c.base_url,
            &jwt,
            m.clone(),
            chemin,
            Some(corps.clone()),
        )
        .await;
        assert_eq!(s, 403, "{m} {chemin}");
    }
    // Clé `read` : lit ; écrit `403 API_KEY_READ_ONLY`.
    let (_, lecture) =
        create_key_via_http(&c.client, &c.base_url, &c.admin, "Lecture", "read").await;
    for chemin in &lectures {
        assert_eq!(
            req(
                &c,
                &c.base_url,
                &lecture,
                reqwest::Method::GET,
                chemin,
                None
            )
            .await
            .0,
            200
        );
    }
    for (m, chemin, corps) in &ecritures {
        let (s, b) = req(
            &c,
            &c.base_url,
            &lecture,
            m.clone(),
            chemin,
            Some(corps.clone()),
        )
        .await;
        assert_eq!(
            (s, code_erreur(&b)),
            (403, "API_KEY_READ_ONLY"),
            "{m} {chemin}"
        );
    }
    // Méthodes non montées : 405.
    for (m, chemin) in [
        (reqwest::Method::PUT, format!("/api/v1/vat-returns/{id}")),
        (reqwest::Method::DELETE, "/api/v1/vat-returns".to_string()),
        (
            reqwest::Method::GET,
            format!("/api/v1/vat-returns/{id}/file"),
        ),
    ] {
        assert_eq!(
            req(
                &c,
                &c.base_url,
                &c.admin,
                m.clone(),
                &chemin,
                Some(json!({}))
            )
            .await
            .0,
            405,
            "{m} {chemin}"
        );
    }
    // Une autre société ne voit ni ne dépose ni ne supprime.
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let autre = un_utilisateur(&pool, b_id, "autre", Role::Admin).await;
    let jwt_b = forge_jwt(autre, "Admin", b_id);
    let (s, inconnu) = get(&c, "/api/v1/vat-returns/999999").await;
    assert_eq!(s, 404);
    for chemin in &lectures[1..] {
        let (s, b) = req(&c, &c.base_url, &jwt_b, reqwest::Method::GET, chemin, None).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (404, "VAT_RETURN_NOT_FOUND"),
            "{chemin}"
        );
    }
    let (_, b) = req(
        &c,
        &c.base_url,
        &jwt_b,
        reqwest::Method::GET,
        &format!("/api/v1/vat-returns/{id}"),
        None,
    )
    .await;
    assert_eq!(b["error"]["message"], inconnu["error"]["message"]);
    for (m, chemin, corps) in &ecritures[1..] {
        let (s, b) = req(
            &c,
            &c.base_url,
            &jwt_b,
            m.clone(),
            chemin,
            Some(corps.clone()),
        )
        .await;
        assert_eq!(
            (s, code_erreur(&b)),
            (404, "VAT_RETURN_NOT_FOUND"),
            "{m} {chemin}"
        );
    }
    let (s, b) = req(
        &c,
        &c.base_url,
        &jwt_b,
        reqwest::Method::GET,
        "/api/v1/vat-returns?year=2025",
        None,
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["returns"], json!([]));
    // Clé `read-write` d'un comptable : crée.
    let comptable = un_utilisateur(&pool, cid, "comptable", Role::Comptable).await;
    let jwt_comptable = forge_jwt(comptable, "Comptable", cid);
    let (_, rw) = create_key_via_http(
        &c.client,
        &c.base_url,
        &jwt_comptable,
        "Écriture",
        "read-write",
    )
    .await;
    let (s, _) = req(
        &c,
        &c.base_url,
        &rw,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-returns/{id}"),
        Some(json!({ "version": 0 })),
    )
    .await;
    assert_eq!(s, 204);
    let (s, b) = req(
        &c,
        &c.base_url,
        &rw,
        reqwest::Method::POST,
        "/api/v1/vat-returns",
        Some(json!({ "year": 2025, "period": 1 })),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    // `year` obligatoire.
    let (s, b) = get(&c, "/api/v1/vat-returns").await;
    assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"));
}

// ---------------------------------------------------------------------------
// AC-7 — la liste d'une année
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_liste_et_le_statut_de_chaque_periode(pool: MySqlPool) {
    let (c, k) = monter_a(&pool, "2025-07-15T10:00:00Z").await;
    ecritures_t1(&c, &k).await;
    saisir(&c, vente(&c, "2025-05-03", k.normal, "100.00", "8.10")).await;
    let t1 = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    assert_eq!(deposer(&c, t1, 0, false).await.0, 200);
    let t2 = creer(&c, 2025, 2).await["id"].as_i64().unwrap();
    let (s, b) = get(&c, "/api/v1/vat-returns?year=2025").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["periodicity"], "quarterly");
    let periods = b["periods"].as_array().unwrap();
    assert_eq!(periods.len(), 4);
    assert_eq!(periods[0]["filing"]["status"], "filed");
    assert_eq!(periods[0]["filing"]["currentReturnId"], t1);
    assert_eq!(periods[0]["filing"]["revision"], 1);
    assert_eq!(periods[1]["filing"]["status"], "draft");
    assert_eq!(periods[1]["filing"]["draftId"], t2);
    assert_eq!(periods[2]["filing"]["status"], "none");
    assert_eq!(periods[3]["filing"]["status"], "none");
    assert_eq!(periods[0]["number"], 1);
    assert!(periods[0].get("available").is_some());
    let returns = b["returns"].as_array().unwrap();
    assert_eq!(returns.len(), 2);
    for cle in [
        "id",
        "period",
        "kind",
        "revision",
        "status",
        "computedAmountDue",
        "amountDue",
        "filedAt",
        "createdAt",
        "version",
    ] {
        assert!(returns[0].get(cle).is_some(), "{cle}");
    }
    // Une année non réglée : `periods: []`, `periodicity: null`.
    let (s, b) = get(&c, "/api/v1/vat-returns?year=2019").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["periods"], json!([]));
    assert_eq!(b["periodicity"], Value::Null);
    // Une année mensuelle : douze périodes ; une année en TDFN : leur motif.
    sqlx::query("UPDATE vat_years SET periodicity = 'monthly' WHERE company_id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (_, b) = get(&c, "/api/v1/vat-returns?year=2025").await;
    assert_eq!(b["periods"].as_array().unwrap().len(), 12);
    // Les versions trimestrielles ne se rangent sous aucune période mensuelle
    // (revue P1, L7) ; elles restent dans `returns`.
    for p in b["periods"].as_array().unwrap() {
        assert_eq!(p["filing"]["status"], "none", "{p}");
    }
    assert_eq!(b["returns"].as_array().unwrap().len(), 2);
    sqlx::query("UPDATE vat_years SET method = 'net_tax_rate', periodicity = 'half_yearly' WHERE company_id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    // Story 86-5a1 (AC-26) : une année TDFN est servie, aucun motif.
    let (_, b) = get(&c, "/api/v1/vat-returns?year=2025").await;
    for p in b["periods"].as_array().unwrap() {
        assert!(p["unavailableReason"].is_null(), "{p}");
        assert!(p.get("unavailableReason").is_some(), "{p}");
    }
    let _ = (UID_FICTIF, chemin_xml(2025, 1, ""), toutes("<a/>", "a"));
}

// ---------------------------------------------------------------------------
// C-3a-19, arbitrage A3 — `enregistrer_brouillon_in_tx` sur un instantané
// construit à la main
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn enregistrer_un_instantane_construit_a_la_main(pool: MySqlPool) {
    use kesh_api::services::acces::ContexteAcces;
    use kesh_api::services::depots_tva;
    use kesh_core::horloge::HorlogeFixe;

    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    // L'instantané d'une période, construit sans le service du formulaire : on
    // part de celui qu'un brouillon a figé, chiffres retouchés à la main.
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    let cid = c.seeded.company_id;
    let modele = vr::find_by_id(&pool, cid, id).await.unwrap().unwrap();
    let mut i = modele.instantane().unwrap();
    let lignes: Vec<_> = vr::list_lines(&pool, cid, id)
        .await
        .unwrap()
        .iter()
        .map(|l| l.ligne().unwrap())
        .collect();
    let mut tx = pool.begin().await.unwrap();
    vr::delete_draft_in_tx(&mut tx, cid, id, 0).await.unwrap();
    let user = kesh_api::middleware::auth::CurrentUser {
        user_id: c.seeded.admin_user_id,
        role: Role::Admin,
        company_id: cid,
        exp: i64::MAX,
        api_key_id: None,
        idle_exp: None,
        remember: false,
    };
    let acces = ContexteAcces::depuis_api(&user);
    let horloge = HorlogeFixe(instant("2025-04-20T12:34:56Z"));
    let entete = depots_tva::entete_fige_de_la_societe(
        &mut tx,
        &acces,
        &horloge,
        d(2025, 3, 31),
        Some("Texte fictif".into()),
    )
    .await
    .unwrap();
    assert_eq!(entete.uid, UID_FICTIF);
    assert_eq!(
        entete.generation_time,
        instant("2025-04-20T12:34:56Z").timestamp()
    );
    i.header = entete.clone();
    let v = depots_tva::enregistrer_brouillon_in_tx(
        &mut tx,
        &acces,
        &horloge,
        VatReturnKind::Initial,
        None,
        &i,
        &lignes,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(
        v.instantane().unwrap().header,
        entete,
        "l'en-tête reçu, inchangé"
    );
    let corps = xml(&c, v.id).await;
    assert_eq!(
        valeur(&corps, "generationTime").unwrap(),
        "2025-04-20T12:34:56Z"
    );
    // Un instantané au XML refusé (UID mal formé) ne crée aucune ligne.
    let mut refuse = i.clone();
    refuse.header.uid = "CHE100000013".into();
    let mut tx = pool.begin().await.unwrap();
    vr::delete_draft_in_tx(&mut tx, cid, v.id, 0).await.unwrap();
    let e = depots_tva::enregistrer_brouillon_in_tx(
        &mut tx,
        &acces,
        &horloge,
        VatReturnKind::Initial,
        None,
        &refuse,
        &lignes,
    )
    .await
    .unwrap_err();
    assert!(
        matches!(e, kesh_api::errors::AppError::VatXmlRejected { .. }),
        "{e:?}"
    );
    tx.rollback().await.unwrap();
}

// ---------------------------------------------------------------------------
// AC-19 — garde de source (`source_assainie`)
// ---------------------------------------------------------------------------

/// Les fautes que la garde cherche dans un code assaini : nom de code du jeu
/// suisse en dur, littéral de chiffre 3xx ou 38x, heure système, audit sans
/// acteur.
fn fautes_de_source(code: &str) -> Vec<String> {
    let mut fautes = Vec::new();
    for nom in ["\"TVA\"", "\"IPM\"", "\"IPI\"", "\"DIMCP\"", "\"EXPORT\""] {
        if code.contains(nom) {
            fautes.push(format!("nom de code {nom}"));
        }
    }
    let chiffre = regex::Regex::new(r"(?:^|[^\w-])(3\d\d)(?:[^\w-]|$)").unwrap();
    for c in chiffre.captures_iter(code) {
        fautes.push(format!("chiffre {}", &c[1]));
    }
    for interdit in [HEURE_SYSTEME, HEURE_LOCALE, "NewAuditLogEntry::user("] {
        if code.contains(interdit) {
            fautes.push(interdit.to_string());
        }
    }
    fautes
}

/// L'heure système et l'heure locale, écrites en deux morceaux : la garde de la
/// date du jour (`date_du_jour_garde.rs`) inventorie les formes écrites en entier.
const HEURE_SYSTEME: &str = concat!("Utc", "::now()");
const HEURE_LOCALE: &str = concat!("Local", "::now()");

#[test]
fn la_garde_de_source_du_service_et_des_routes_des_depots() {
    for (fichier, temoin) in [
        ("kesh-api/src/services/depots_tva.rs", "pub fn ecarts("),
        (
            "kesh-api/src/routes/vat_returns.rs",
            "pub async fn file_vat_return(",
        ),
        // Story 84-5 (AC-20, revue de code P1 M6) : le calcul et le service de la
        // concordance annuelle.
        (
            "kesh-core/src/accounting/vat_annual.rs",
            "pub fn instantane_de_la_concordance(",
        ),
        (
            "kesh-api/src/services/concordance_annuelle.rs",
            "pub async fn concordance_annuelle_sur(",
        ),
    ] {
        let brut = std::fs::read_to_string(assainissement::racine_crates().join(fichier)).unwrap();
        let code = assainissement::source_assainie(&brut);
        assert!(code.contains(temoin), "montage : {fichier} lu");
        assert_eq!(fautes_de_source(&code), Vec::<String>::new(), "{fichier}");
    }
}

/// Témoin : la garde rougit sur un texte fautif, et ignore un bloc de test.
#[test]
fn la_garde_de_source_des_depots_voit_un_texte_fautif() {
    let fautif = format!(
        "fn f() {{ let c = \"IPM\"; let n = 302; let t = {HEURE_SYSTEME}; \
         NewAuditLogEntry::user(1); }}\n\
         #[cfg(test)]\nmod tests {{\n    fn t() {{ let x = 383; }}\n}}\n"
    );
    assert_eq!(
        fautes_de_source(&assainissement::source_assainie(&fautif)),
        vec![
            "nom de code \"IPM\"".to_string(),
            "chiffre 302".to_string(),
            HEURE_SYSTEME.to_string(),
            "NewAuditLogEntry::user(".to_string(),
        ]
    );
}

/// Le dépôt (sentinelle de société puis exercice) et une création d'écriture
/// codée **par la route réelle** `POST /api/v1/journal-entries` (exercice, garde
/// du gel de 84-2, puis clé étrangère sur la société) peuvent s'interbloquer
/// (1213) : chacun est rejoué par son enveloppe. Les seules issues admises
/// (C-7-2) : `(201, 409 VAT_RETURN_STALE)` — l'écriture est commise avant le
/// dépôt, dont le recalcul la voit, et le dépôt lancé sans accusé est refusé —
/// et `(409 VAT_PERIOD_FILED, 200)` — le dépôt a gagné, l'écrivain lit la
/// période déposée. Jamais de `500`, jamais `(201, 200)` ni `(409, 409)`.
/// ⚠️ Les deux requêtes partent ensemble, sans temporisation : le test ne force
/// plus le croisement et ne prétend pas discriminer le rejeu — la preuve du
/// rejeu, des deux côtés, est portée par
/// `ecriture_rejouee_quand_elle_perd_le_cycle_du_depot` et
/// `depot_rejoue_quand_il_perd_le_cycle_d_un_ecrivain` (Story 84-7, AC-6).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn depot_et_creation_concurrents_aboutissent_tous_deux(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    ecritures_t1(&c, &k).await;
    let id = creer(&c, 2025, 1).await["id"].as_i64().unwrap();
    let ecrivain = en_tache(
        &c,
        "/api/v1/journal-entries",
        vente_sans_tva(&c, "2025-03-14", k.exportation, "300.00"),
    );
    let depot = en_tache(
        &c,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": 0, "acknowledgeStale": false }),
    );
    let (se, be) = ecrivain.await.unwrap();
    let (sd, bd) = depot.await.unwrap();
    let issue = ((se, code_erreur(&be)), (sd, code_erreur(&bd)));
    assert!(
        issue == ((201, ""), (409, "VAT_RETURN_STALE"))
            || issue == ((409, "VAT_PERIOD_FILED"), (200, "")),
        "issue non admise : écrivain {se} {be} ; dépôt {sd} {bd}"
    );
}
