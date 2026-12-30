//! Story tva4b-3 — la référence RF et le montant à payer d'un décompte de TVA
//! déposé, **par HTTP** : `PUT /api/v1/vat-returns/{id}/payment`, `GET
//! …/payment/proposal`, et l'échéance et le statut du paiement au détail
//! (T11 à T16 et T20 de la fiche).
//!
//! Montage : `common::tva` (codes créés par genre, chiffre, catégorie et
//! juridiction — aucun nom du jeu suisse), un dossier des documents propre au
//! test, une horloge réglable. Références calculées, montants et dates
//! fictifs. Pré-requis : MariaDB démarré.

mod common;

use std::sync::Arc;

use kesh_api::middleware::auth::CurrentUser;
use kesh_api::services::acces::ContexteAcces;
use kesh_api::services::paiement_tva::{self, LectureDuPdf};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::audit_traces::create_key_via_http;
use common::horloge::HorlogeReglable;
use common::tva::*;

/// L'année 2025 est terminée, le quatrième trimestre déposable.
const DEPOT: &str = "2026-01-15T10:00:00Z";
/// Une référence RF d'exemple (ISO 11649), et une autre valide.
const RF_A: &str = "RF18539007547034";
const RF_B: &str = "RF661234567";

struct Montage {
    c: Ctx,
    normal: i64,
    state: kesh_api::AppState,
    docs: tempfile::TempDir,
    horloge: HorlogeReglable,
}

async fn monter(pool: &MySqlPool, instant_initial: &str) -> Montage {
    let docs = tempfile::tempdir().unwrap();
    let horloge = HorlogeReglable::arretee_sur(instant(instant_initial));
    let mut state = etat_avec_horloge(pool, Arc::new(horloge.clone()));
    let mut config = (*state.config).clone();
    config.documents_dir = docs.path().to_string_lossy().to_string();
    state.config = Arc::new(config);
    let c = setup_sur(pool, state.clone()).await;
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    common::xml_tva::uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    Montage {
        c,
        normal,
        state,
        docs,
        horloge,
    }
}

async fn req(
    c: &Ctx,
    jeton: &str,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    let mut r = c
        .client
        .request(methode, format!("{}{chemin}", c.base_url))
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
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

/// Le brouillon d'une période de 2025 ; rend `(id, version)`.
async fn brouillon(c: &Ctx, period: u32) -> (i64, i64) {
    let (s, b) = post(
        c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": period }),
    )
    .await;
    assert_eq!(s, 201, "création : {b}");
    (b["id"].as_i64().unwrap(), b["version"].as_i64().unwrap())
}

/// Le décompte initial d'une période de 2025, créé puis déposé.
async fn deposer(c: &Ctx, period: u32) -> (i64, i64) {
    let (id, v) = brouillon(c, period).await;
    let (s, b) = post(
        c,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": v, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "dépôt : {b}");
    (id, b["vatReturn"]["version"].as_i64().unwrap())
}

fn chemin(id: i64) -> String {
    format!("/api/v1/vat-returns/{id}/payment")
}

async fn payer(c: &Ctx, id: i64, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::PUT, &chemin(id), corps).await
}

async fn payer_ok(c: &Ctx, id: i64, corps: Value) -> Value {
    let (s, b) = payer(c, id, corps).await;
    assert_eq!(s, 200, "{b}");
    b
}

async fn detail(c: &Ctx, id: i64) -> Value {
    let (s, b) = get(c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(s, 200, "{b}");
    b
}

fn codes(b: &Value) -> Vec<String> {
    b["notices"]
        .as_array()
        .unwrap_or_else(|| panic!("notices : {b}"))
        .iter()
        .map(|n| n["code"].as_str().unwrap().to_string())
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

/// Une écriture de fixture posée en SQL direct ; rend son identifiant.
async fn ecriture_fictive(c: &Ctx) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 9001, '2026-01-20', 'Banque', 'Paiement fictif') \
         RETURNING id",
    )
    .bind(c.seeded.company_id)
    .bind(c.seeded.fiscal_year_id)
    .fetch_one(&c.pool)
    .await
    .unwrap()
}

async fn marquer_paye(c: &Ctx, id: i64) -> i64 {
    let e = ecriture_fictive(c).await;
    sqlx::query("UPDATE vat_returns SET payment_entry_id = ? WHERE id = ?")
        .bind(e)
        .bind(id)
        .execute(&c.pool)
        .await
        .unwrap();
    e
}

/// Une vente de 1000 + 81 au quatrième trimestre 2025.
async fn vente_t4(m: &Montage) {
    saisir(
        &m.c,
        vente(&m.c, "2025-11-03", m.normal, "1000.00", "81.00"),
    )
    .await;
}

// ---------------------------------------------------------------------------
// T11 — confirmer, tracer
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t11_confirmer_et_tracer(pool: MySqlPool) {
    let m = monter(&pool, DEPOT).await;
    vente_t4(&m).await;
    let (id, v) = deposer(&m.c, 4).await;
    let b = payer_ok(
        &m.c,
        id,
        json!({ "version": v, "rfReference": "rf18 5390 0754 7034", "amountDue": "81.00" }),
    )
    .await;
    assert_eq!(b["rfReference"], RF_A);
    assert_eq!(dec_de(&b["amountDue"]), dec!(81));
    assert_eq!(b["version"].as_i64().unwrap(), v + 1);
    assert!(codes(&b).is_empty(), "{b}");
    let t = traces(&pool, "vat_return.payment_set").await;
    assert_eq!(t.len(), 1);
    let d1 = &t[0].2;
    assert_eq!(t[0].0, "user");
    assert_eq!(
        d1["previous"],
        json!({ "rf_reference": null, "amount_due": null })
    );
    assert_eq!(
        d1["new"],
        json!({ "rf_reference": RF_A, "amount_due": "81.00" })
    );
    assert_eq!(d1["computed_amount_due"], "81.00");
    assert_eq!(d1["comparison_basis"], "return");
    assert_eq!(d1["period_total"], Value::Null);
    assert_eq!(d1["notices"], json!([]));
    assert_eq!(d1["year"], 2025);
    // Second geste : `previous` = les premières valeurs.
    let b2 = payer_ok(
        &m.c,
        id,
        json!({ "version": b["version"], "rfReference": RF_B, "amountDue": "80.00" }),
    )
    .await;
    assert_eq!(codes(&b2), vec!["VAT_AMOUNT_DUE_DIFFERS".to_string()]);
    assert_eq!(b2["notices"][0]["params"]["difference"], "-1.00");
    assert!(
        !b2["notices"][0]["message"].as_str().unwrap().is_empty(),
        "message servi"
    );
    let t = traces(&pool, "vat_return.payment_set").await;
    assert_eq!(t.len(), 2);
    assert_eq!(
        t[1].2["previous"],
        json!({ "rf_reference": RF_A, "amount_due": "81.00" })
    );
    assert_eq!(t[1].2["notices"], json!(["VAT_AMOUNT_DUE_DIFFERS"]));
}

// ---------------------------------------------------------------------------
// T12 — l'ordre des refus
// ---------------------------------------------------------------------------

fn nomme_amount_due(b: &Value) -> bool {
    b["error"]["code"] == "VALIDATION_ERROR"
        && b["error"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("amountDue"))
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t12_refus_dans_l_ordre(pool: MySqlPool) {
    let m = monter(&pool, DEPOT).await;
    let cid = m.c.seeded.company_id;
    vente_t4(&m).await;
    let (id, v) = deposer(&m.c, 4).await;
    let avant = nombre_de_traces(&pool).await;
    let contenu_refusable =
        json!({ "version": v, "amountDue": "1.234", "rfReference": "RF19539007547034" });
    // Inconnu et autre société : 404 avant le contenu.
    let (s, b) = payer(&m.c, 999_999, contenu_refusable.clone()).await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"), "{b}");
    assert_eq!(b["error"]["details"]["vatReturnId"], 999_999);
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let autre = un_utilisateur(&pool, b_id, "autre", Role::Admin).await;
    let jwt_b = forge_jwt(autre, "Admin", b_id);
    let (s, b) = req(
        &m.c,
        &jwt_b,
        reqwest::Method::PUT,
        &chemin(id),
        Some(contenu_refusable),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"), "{b}");
    // Forme invalide : l'extracteur précède, même sur un inconnu.
    for cible in [id, 999_999] {
        let (s, b) = payer(&m.c, cible, json!({ "version": v })).await;
        assert_eq!(s, 400, "{b}");
        assert!(nomme_amount_due(&b), "{b}");
    }
    // Le contenu du montant.
    for texte in [
        "1.234",
        "1e15",
        "abc",
        "1000000000000000",
        "-1000000000000000",
        "1.",
        ".5",
        "-",
        "",
        "1,5",
        "+5",
        "1 5",
    ] {
        let (s, b) = payer(&m.c, id, json!({ "version": v, "amountDue": texte })).await;
        assert_eq!(s, 400, "« {texte} » : {b}");
        assert!(nomme_amount_due(&b), "« {texte} » : {b}");
    }
    // La référence.
    let (s, b) = payer(
        &m.c,
        id,
        json!({ "version": v, "amountDue": "81.00", "rfReference": "RF19539007547034" }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_RF_REFERENCE_INVALID"),
        "{b}"
    );
    assert_eq!(b["error"]["details"], json!({ "reason": "checksum" }));
    // Version périmée.
    let (s, b) = payer(&m.c, id, json!({ "version": v - 1, "amountDue": "81.00" })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{b}"
    );
    // Brouillon.
    let (b_id_brouillon, bv) = brouillon(&m.c, 3).await;
    let (s, b) = payer(
        &m.c,
        b_id_brouillon,
        json!({ "version": bv, "amountDue": "1.00" }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_NOT_FILED"), "{b}");
    assert_eq!(b["error"]["details"]["status"], "draft");
    // Le message du paiement ne parle ni de pièce ni de comptabilisation
    // (intégration de tva4b-3, C-0-20 de l'epic TVA-4b).
    assert_eq!(
        b["error"]["message"],
        "Ce décompte est un brouillon : sa référence de paiement et son montant se posent une fois déposé.",
        "{b}"
    );
    // Seule la création du brouillon a tracé (`vat_return.created`) : aucun
    // refus du paiement.
    assert_eq!(
        nombre_de_traces(&pool).await,
        avant + 1,
        "aucun refus ne trace"
    );
    assert!(traces(&pool, "vat_return.payment_set").await.is_empty());
    assert_eq!(detail(&m.c, id).await["amountDue"], Value::Null);

    // Les formes admises.
    let mut version = v;
    for (texte, attendu) in [
        ("999999999999999.99", dec!(999999999999999.99)),
        ("1.2300", dec!(1.23)),
        ("007.5", dec!(7.5)),
        ("-0", dec!(0)),
    ] {
        let b = payer_ok(
            &m.c,
            id,
            json!({ "version": version, "amountDue": texte, "rfReference": RF_A }),
        )
        .await;
        assert_eq!(dec_de(&b["amountDue"]), attendu, "« {texte} »");
        version = b["version"].as_i64().unwrap();
    }
    let d = detail(&m.c, id).await;
    assert_eq!(dec_de(&d["amountDue"]), dec!(0));
    assert!(!d["amountDue"].as_str().unwrap().starts_with('-'), "{d}");
    let derniere = traces(&pool, "vat_return.payment_set")
        .await
        .pop()
        .unwrap()
        .2;
    assert_eq!(derniere["new"]["amount_due"], "0.00", "-0 sans signe");

    // Payé : le paiement rapproché ferme le geste.
    let e = marquer_paye(&m.c, id).await;
    let (s, b) = payer(
        &m.c,
        id,
        json!({ "version": version, "amountDue": "81.00" }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_PAID"), "{b}");
    assert_eq!(b["error"]["details"], json!({ "paymentEntryId": e }));
    let _ = cid;
}

// ---------------------------------------------------------------------------
// T13 — statuts, rectificatif, concordance
// ---------------------------------------------------------------------------

async fn rouvrir(c: &Ctx, id: i64, version: i64) -> i64 {
    let (s, b) = post(
        c,
        &format!("/api/v1/vat-returns/{id}/reopen"),
        json!({ "version": version, "motif": "Erreur de saisie" }),
    )
    .await;
    assert_eq!(s, 200, "réouverture : {b}");
    b["version"].as_i64().unwrap()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t13_rouvert_remplace_et_rectificatif(pool: MySqlPool) {
    let m = monter(&pool, DEPOT).await;
    vente_t4(&m).await;
    let (r1, v1) = deposer(&m.c, 4).await;
    // Rouvert : admis.
    let v1 = rouvrir(&m.c, r1, v1).await;
    let b = payer_ok(
        &m.c,
        r1,
        json!({ "version": v1, "amountDue": "81.00", "rfReference": RF_A }),
    )
    .await;
    assert_eq!(b["status"], "reopened");
    // Le rectificatif : une vente de 500 + 40.50 de plus.
    saisir(&m.c, vente(&m.c, "2025-12-10", m.normal, "500.00", "40.50")).await;
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{r1}/corrections"),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let r2 = b["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{r2}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let v2 = b["vatReturn"]["version"].as_i64().unwrap();
    // Remplacé : admis.
    let d1 = detail(&m.c, r1).await;
    assert_eq!(d1["status"], "superseded");
    payer_ok(
        &m.c,
        r1,
        json!({ "version": d1["version"], "amountDue": "81.00" }),
    )
    .await;
    // Correction au total de la période : les deux notices.
    let b = payer_ok(
        &m.c,
        r2,
        json!({ "version": v2, "amountDue": "121.50", "rfReference": RF_B }),
    )
    .await;
    assert_eq!(
        codes(&b),
        vec![
            "VAT_AMOUNT_DUE_DIFFERS".to_string(),
            "VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL".to_string()
        ]
    );
    let t = traces(&pool, "vat_return.payment_set")
        .await
        .pop()
        .unwrap()
        .2;
    assert_eq!(t["comparison_basis"], "delta");
    assert_eq!(t["computed_amount_due"], "40.50");
    assert_eq!(t["period_total"], "121.50");
    // Au delta : aucune.
    let b = payer_ok(
        &m.c,
        r2,
        json!({ "version": b["version"], "amountDue": "40.50", "rfReference": RF_B }),
    )
    .await;
    assert!(codes(&b).is_empty(), "{b}");
    // Montant > 0 sans référence.
    let b = payer_ok(
        &m.c,
        r2,
        json!({ "version": b["version"], "amountDue": "40.50", "rfReference": "  " }),
    )
    .await;
    assert_eq!(codes(&b), vec!["VAT_RF_REFERENCE_MISSING".to_string()]);
    assert_eq!(b["rfReference"], Value::Null);
    // Revue de code P1, L7 : un rectificatif dont la version remplacée manque
    // (invariant rompu à la main) — le détail se rend, comme avant la story,
    // l'échéance et le statut du paiement à `null` ; jamais un `500`.
    sqlx::query("UPDATE vat_returns SET supersedes_id = NULL WHERE id = ?")
        .bind(r2)
        .execute(&pool)
        .await
        .unwrap();
    let d2 = detail(&m.c, r2).await;
    assert_eq!(d2["kind"], "correction", "{d2}");
    assert_eq!(d2["paymentStatus"], Value::Null, "{d2}");
    assert_eq!(d2["paymentDueDate"], Value::Null, "{d2}");
    assert_eq!(d2["interestFrom"], Value::Null, "{d2}");
    // Revue de code P2, L9 : la proposition et le `PUT` le refusent en `409`
    // typé (rien à comparer), jamais en `500`, et n'écrivent rien.
    let avant = traces(&pool, "vat_return.payment_set").await.len();
    let (s, b) = get(&m.c, &proposition_chemin(r2)).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_SUPERSEDED_MISSING"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["vatReturnId"], r2, "{b}");
    let (s, b) = payer(
        &m.c,
        r2,
        json!({ "version": d2["version"], "amountDue": "40.50", "rfReference": RF_B }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_SUPERSEDED_MISSING"),
        "{b}"
    );
    assert_eq!(traces(&pool, "vat_return.payment_set").await.len(), avant);
    // Un paiement rapproché reste dit : `paid`, sans échéance ni intérêts.
    marquer_paye(&m.c, r2).await;
    let d2 = detail(&m.c, r2).await;
    assert_eq!(d2["paymentStatus"], "paid", "{d2}");
    assert_eq!(d2["paymentDueDate"], Value::Null, "{d2}");
    assert_eq!(d2["interestFrom"], Value::Null, "{d2}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t13_concordance_annuelle_comparee_a_son_delta(pool: MySqlPool) {
    let m = monter(&pool, "2026-03-15T10:00:00Z").await;
    for date in ["2025-02-03", "2025-05-03", "2025-08-03", "2025-11-03"] {
        saisir(&m.c, vente(&m.c, date, m.normal, "1000.00", "81.00")).await;
    }
    let (t1, v1) = deposer(&m.c, 1).await;
    for p in 2..=4 {
        deposer(&m.c, p).await;
    }
    rouvrir(&m.c, t1, v1).await;
    saisir(&m.c, vente(&m.c, "2025-03-10", m.normal, "100.00", "8.10")).await;
    let (s, b) = post(
        &m.c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 0, "kind": "annual" }),
    )
    .await;
    assert_eq!(s, 201, "concordance : {b}");
    let id = b["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true, "acknowledgeIrreversible": true }),
    )
    .await;
    assert_eq!(s, 200, "dépôt de la concordance : {b}");
    let v = b["vatReturn"]["version"].clone();
    // T20 : aucune échéance pour une concordance, statut ouvert.
    let d = detail(&m.c, id).await;
    assert_eq!(dec_de(&d["computedAmountDue"]), dec!(8.1));
    assert_eq!(d["paymentDueDate"], Value::Null);
    assert_eq!(d["paymentStatus"], "open");
    assert_eq!(d["interestFrom"], Value::Null);
    let b = payer_ok(
        &m.c,
        id,
        json!({ "version": v, "amountDue": "8.00", "rfReference": RF_A }),
    )
    .await;
    assert_eq!(codes(&b), vec!["VAT_AMOUNT_DUE_DIFFERS".to_string()]);
    assert_eq!(b["notices"][0]["params"]["basis"], "return");
    assert_eq!(b["notices"][0]["params"]["computedAmountDue"], "8.10");
}

// ---------------------------------------------------------------------------
// T14 — rôles et clés
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t14_roles_et_cles(pool: MySqlPool) {
    let m = monter(&pool, DEPOT).await;
    let cid = m.c.seeded.company_id;
    vente_t4(&m).await;
    let (id, v) = deposer(&m.c, 4).await;
    let corps = json!({ "version": v, "amountDue": "81.00", "rfReference": RF_A });
    let consultation = un_utilisateur(&pool, cid, "consultation", Role::Consultation).await;
    let jwt = forge_jwt(consultation, "Consultation", cid);
    let (s, b) = req(
        &m.c,
        &jwt,
        reqwest::Method::PUT,
        &chemin(id),
        Some(corps.clone()),
    )
    .await;
    assert_eq!(s, 403, "{b}");
    let (_, lecture) =
        create_key_via_http(&m.c.client, &m.c.base_url, &m.c.admin, "Lecture", "read").await;
    let (s, b) = req(
        &m.c,
        &lecture,
        reqwest::Method::PUT,
        &chemin(id),
        Some(corps.clone()),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (403, "API_KEY_READ_ONLY"), "{b}");
    let (cle, ecriture) = create_key_via_http(
        &m.c.client,
        &m.c.base_url,
        &m.c.admin,
        "Ecriture",
        "read-write",
    )
    .await;
    let (s, b) = req(
        &m.c,
        &ecriture,
        reqwest::Method::PUT,
        &chemin(id),
        Some(corps),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let t = traces(&pool, "vat_return.payment_set").await;
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].0, "api_key");
    assert_eq!(t[0].1, Some(cle));
}

// ---------------------------------------------------------------------------
// T15 — mêmes valeurs : rien d'écrit
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t15_memes_valeurs_sans_ecriture(pool: MySqlPool) {
    let m = monter(&pool, DEPOT).await;
    vente_t4(&m).await;
    let (id, v) = deposer(&m.c, 4).await;
    let b = payer_ok(
        &m.c,
        id,
        json!({ "version": v, "amountDue": "81.00", "rfReference": RF_A }),
    )
    .await;
    let version = b["version"].as_i64().unwrap();
    let avant = nombre_de_traces(&pool).await;
    let b = payer_ok(
        &m.c,
        id,
        json!({ "version": version, "amountDue": "81", "rfReference": "rf18 5390\u{00A0}0754 7034" }),
    )
    .await;
    assert_eq!(b["version"].as_i64().unwrap(), version);
    assert_eq!(nombre_de_traces(&pool).await, avant);
    // Les mêmes valeurs sur un décompte payé : refusées quand même.
    marquer_paye(&m.c, id).await;
    let (s, b) = payer(
        &m.c,
        id,
        json!({ "version": version, "amountDue": "81.00", "rfReference": RF_A }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_PAID"), "{b}");
}

// ---------------------------------------------------------------------------
// T16 — la proposition
// ---------------------------------------------------------------------------

fn proposition_chemin(id: i64) -> String {
    format!("/api/v1/vat-returns/{id}/payment/proposal")
}

async fn joindre_pdf(c: &Ctx, id: i64, octets: &[u8]) -> i64 {
    let form = reqwest::multipart::Form::new()
        .text("kind", "portal_pdf")
        .part(
            "file",
            reqwest::multipart::Part::bytes(octets.to_vec()).file_name("portail.pdf"),
        );
    let resp = c
        .client
        .post(format!("{}/api/v1/vat-returns/{id}/documents", c.base_url))
        .bearer_auth(&c.admin)
        .multipart(form)
        .send()
        .await
        .unwrap();
    let s = resp.status().as_u16();
    let b: Value = resp.json().await.unwrap();
    assert_eq!(s, 201, "pièce : {b}");
    b["document"]["id"].as_i64().unwrap()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t16_proposition(pool: MySqlPool) {
    let m = monter(&pool, DEPOT).await;
    let cid = m.c.seeded.company_id;
    vente_t4(&m).await;
    let (id, v) = deposer(&m.c, 4).await;
    // Brouillon, inconnu, Consultation.
    let (bid, _) = brouillon(&m.c, 3).await;
    let (s, b) = get(&m.c, &proposition_chemin(bid)).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_NOT_FILED"), "{b}");
    assert_eq!(
        b["error"]["message"],
        "Ce décompte est un brouillon : sa référence de paiement et son montant se posent une fois déposé.",
        "{b}"
    );
    let (s, b) = get(&m.c, &proposition_chemin(999_999)).await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"), "{b}");
    let consultation = un_utilisateur(&pool, cid, "consultation", Role::Consultation).await;
    let jwt = forge_jwt(consultation, "Consultation", cid);
    let (s, _) = req(
        &m.c,
        &jwt,
        reqwest::Method::GET,
        &proposition_chemin(id),
        None,
    )
    .await;
    assert_eq!(s, 403);
    // Clé `read` : admise ; aucune pièce.
    let (_, lecture) =
        create_key_via_http(&m.c.client, &m.c.base_url, &m.c.admin, "Lecture", "read").await;
    let (s, p) = req(
        &m.c,
        &lecture,
        reqwest::Method::GET,
        &proposition_chemin(id),
        None,
    )
    .await;
    assert_eq!(s, 200, "{p}");
    assert_eq!(p["vatReturnId"], id);
    assert_eq!(p["version"], v);
    assert_eq!(p["rfReference"]["status"], "not_found");
    assert_eq!(p["amountDue"]["status"], "not_found");
    assert_eq!(p["comparison"]["basis"], "return");
    assert_eq!(p["comparison"]["computedAmountDue"], "81.00");
    assert_eq!(codes(&p), vec!["VAT_PAYMENT_NO_PORTAL_PDF".to_string()]);
    assert!(
        p["notices"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Aucun PDF du portail")
    );
    let avant_pieces = nombre_de_traces(&pool).await;
    // Une pièce `%PDF-` illisible (ou pdfium absent) : 200, non lue.
    let doc = joindre_pdf(&m.c, id, b"%PDF-1.4\n% portail fictif illisible\n%%EOF\n").await;
    let apres_piece = nombre_de_traces(&pool).await;
    let (s, p) = get(&m.c, &proposition_chemin(id)).await;
    assert_eq!(s, 200, "{p}");
    assert_eq!(p["documents"][0]["documentId"], doc);
    assert_eq!(p["documents"][0]["read"], false);
    assert_eq!(p["documents"][0]["reason"], "pdf_unreadable");
    assert_eq!(p["documents"][0]["originalFilename"], "portail.pdf");
    // Le même nom que dans la liste des pièces, extension du type comprise.
    sqlx::query("UPDATE vat_return_documents SET original_filename = 'portail.txt' WHERE id = ?")
        .bind(doc)
        .execute(&pool)
        .await
        .unwrap();
    let (s, p) = get(&m.c, &proposition_chemin(id)).await;
    assert_eq!(s, 200, "{p}");
    assert_eq!(p["documents"][0]["originalFilename"], "portail.txt.pdf");
    assert_eq!(
        codes(&p),
        vec!["VAT_PAYMENT_DOCUMENT_UNREADABLE".to_string()]
    );
    // Revue de code P1, L4 : le message dit la raison, jamais son code brut.
    let message = |p: &Value| p["notices"][0]["message"].as_str().unwrap().to_string();
    assert!(message(&p).contains("le PDF n’a pas pu être décodé"), "{p}");
    assert!(!message(&p).contains("pdf_unreadable"), "{p}");
    // Le fichier retiré du dossier : `gone`.
    let chemin_stocke: String =
        sqlx::query_scalar("SELECT storage_path FROM vat_return_documents WHERE id = ?")
            .bind(doc)
            .fetch_one(&pool)
            .await
            .unwrap();
    std::fs::remove_file(m.docs.path().join(&chemin_stocke)).unwrap();
    let (s, p) = get(&m.c, &proposition_chemin(id)).await;
    assert_eq!(s, 200, "{p}");
    assert_eq!(p["documents"][0]["reason"], "gone");
    assert!(
        message(&p).contains("le fichier est introuvable dans le dossier des documents"),
        "{p}"
    );
    assert!(!message(&p).contains("(gone)"), "{p}");
    // Aucune trace écrite par la route (seule la pièce jointe en a écrit une).
    assert_eq!(nombre_de_traces(&pool).await, apres_piece);
    assert_eq!(apres_piece, avant_pieces + 1, "la seule pièce jointe trace");

    // Le service, avec un lecteur injecté (texte synthétique) : le fichier
    // remis, la référence et le montant proposés.
    std::fs::write(
        m.docs.path().join(&chemin_stocke),
        b"%PDF-1.4\n% portail fictif illisible\n%%EOF\n",
    )
    .unwrap();
    let user = CurrentUser {
        user_id: m.c.seeded.admin_user_id,
        role: Role::Admin,
        company_id: cid,
        exp: 0,
        api_key_id: None,
        idle_exp: None,
        remember: false,
    };
    let acces = ContexteAcces::depuis_api(&user);
    let lecteur: paiement_tva::Lecteur = Arc::new(|_octets: &[u8]| LectureDuPdf::Lue {
        qr: None,
        pages: vec![
            "Chiffre 200 Total 9'999.95".to_string(),
            "Partie paiement\nReference RF18 5390 0754 7034\nMontant CHF 81.00".to_string(),
        ],
    });
    let p = paiement_tva::proposition_du_paiement(
        &acces,
        &m.state.lecture(),
        id,
        m.docs.path().to_path_buf(),
        lecteur,
    )
    .await
    .unwrap();
    let p = serde_json::to_value(p).unwrap();
    assert_eq!(p["version"], v);
    assert_eq!(p["rfReference"]["status"], "proposed");
    assert_eq!(p["rfReference"]["value"], RF_A);
    assert_eq!(p["rfReference"]["formatted"], "RF18 5390 0754 7034");
    assert_eq!(p["rfReference"]["source"], "text");
    assert_eq!(p["amountDue"]["status"], "proposed");
    assert_eq!(p["amountDue"]["value"], "81.00");
    assert_eq!(p["amountDue"]["direction"], "payment");
    assert_eq!(p["amountDue"]["matchesComputed"], true);
    assert_eq!(p["documents"][0]["read"], true);
    assert!(codes(&p).is_empty(), "{p}");
}

// ---------------------------------------------------------------------------
// T20 — l'échéance et le statut au détail
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t20_echeance_et_statut(pool: MySqlPool) {
    let m = monter(&pool, DEPOT).await;
    vente_t4(&m).await;
    let (id, v) = deposer(&m.c, 4).await;
    // T4 2025 : fin 31.12.2025, échéance 01.03.2026.
    m.horloge.regler(instant("2026-02-28T10:00:00Z"));
    let d = detail(&m.c, id).await;
    assert_eq!(d["paymentDueDate"], "2026-03-01");
    assert_eq!(d["paymentStatus"], "open");
    assert_eq!(d["interestFrom"], Value::Null);
    m.horloge.regler(instant("2026-03-01T10:00:00Z"));
    assert_eq!(detail(&m.c, id).await["paymentStatus"], "open");
    m.horloge.regler(instant("2026-03-02T10:00:00Z"));
    let d = detail(&m.c, id).await;
    assert_eq!(d["paymentStatus"], "overdue");
    assert_eq!(d["interestFrom"], "2026-03-02");
    // Un montant confirmé négatif : échéance au dépôt + 60 jours.
    let b = payer_ok(&m.c, id, json!({ "version": v, "amountDue": "-50.00" })).await;
    assert_eq!(b["paymentDueDate"], "2026-03-16");
    assert_eq!(b["paymentStatus"], "open");
    // Payé.
    marquer_paye(&m.c, id).await;
    let d = detail(&m.c, id).await;
    assert_eq!(d["paymentStatus"], "paid");
    assert_eq!(d["interestFrom"], Value::Null);
    // Brouillon : trois `null`.
    let (bid, _) = brouillon(&m.c, 2).await;
    let d = detail(&m.c, bid).await;
    for champ in ["paymentDueDate", "paymentStatus", "interestFrom"] {
        assert_eq!(d[champ], Value::Null, "{champ}");
    }
    // Montant calculé nul (aucune vente au T3), sans montant confirmé.
    let (z, zv) = deposer(&m.c, 3).await;
    let d = detail(&m.c, z).await;
    assert_eq!(dec_de(&d["computedAmountDue"]), dec!(0));
    assert_eq!(d["paymentDueDate"], Value::Null);
    assert_eq!(d["paymentStatus"], "nothing_due");
    assert_eq!(d["interestFrom"], Value::Null);
    // Et après confirmation d'un montant nul.
    let b = payer_ok(&m.c, z, json!({ "version": zv, "amountDue": "0" })).await;
    assert_eq!(b["paymentStatus"], "nothing_due");
    assert_eq!(b["paymentDueDate"], Value::Null);
}
