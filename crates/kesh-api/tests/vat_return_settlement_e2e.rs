//! Story tva4b-1 — l'écriture de décompte d'un décompte de TVA déposé, **par
//! HTTP** : `GET`, `POST`, `DELETE /api/v1/vat-returns/{id}/settlement`
//! (tests 13 et 17 à 28 de la fiche).
//!
//! - proposer, comptabiliser (solde du compte de décompte = montant calculé),
//!   l'ordre des refus, l'arrondi et ses comptes refusés ;
//! - le delta d'un rectificatif et d'une concordance annuelle, l'avertissement
//!   d'un rectificatif après une concordance comptabilisée ;
//! - l'annulation (contre-passation datée de l'écriture, historique), les gels ;
//! - les rôles, les sociétés, les clés d'API ;
//! - l'écriture en lecture seule hors du décompte (`OWNED_BY_VAT_RETURN`), son
//!   recodage refusé et sa sortie de la page du recodage ;
//! - TDFN refusé ; la sauvegarde aller-retour ; l'outil MCP des postes ouverts.
//!
//! Montage : `common::tva` et `common::xml_tva`. Les codes se créent par genre,
//! chiffre, catégorie et juridiction — aucun nom du jeu suisse. Horloge arrêtée
//! (l'année 2025 terminée). Fixtures fictives. Pré-requis : MariaDB démarré.

mod common;

use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::audit_traces::create_key_via_http;
use common::tva::*;
use common::xml_tva::achat;

/// L'année 2025 est terminée : ses périodes se déposent.
const INSTANT: &str = "2026-03-15T10:00:00Z";

struct Montage {
    c: Ctx,
    normal: i64,
    achat: i64,
    /// Compte de décompte TVA (`VatSettlement`).
    decompte: i64,
    /// Compte d'arrondi (charge, sans rôle).
    arrondi: i64,
}

/// Un compte sans rôle ; rend son identifiant.
async fn compte_libre(pool: &MySqlPool, cid: i64, numero: &str, typ: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, ?, 'Compte fictif', ?) RETURNING id",
    )
    .bind(cid)
    .bind(numero)
    .bind(typ)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn monter_sans_decompte(pool: &MySqlPool) -> (Ctx, i64, i64) {
    let c = setup_a(pool, Some(instant(INSTANT))).await;
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    common::xml_tva::uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let ach = code(
        pool,
        cid,
        ("ACH", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    (c, normal, ach)
}

async fn monter(pool: &MySqlPool) -> Montage {
    let (c, normal, achat) = monter_sans_decompte(pool).await;
    let cid = c.seeded.company_id;
    let decompte = compte(pool, cid, "2201", "Liability", "VatSettlement").await;
    let arrondi = compte_libre(pool, cid, "6999", "Expense").await;
    Montage {
        c,
        normal,
        achat,
        decompte,
        arrondi,
    }
}

/// Une vente de 1000 + 81 et un achat de 200 + 16.20 au premier trimestre.
async fn ecritures_t1(m: &Montage) {
    saisir(
        &m.c,
        vente(&m.c, "2025-02-03", m.normal, "1000.00", "81.00"),
    )
    .await;
    saisir(&m.c, achat(&m.c, "2025-02-05", m.achat, "200.00", "16.20")).await;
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

/// Un corps brut (JSON illisible compris).
async fn brut(c: &Ctx, methode: reqwest::Method, chemin: &str, corps: &str) -> (u16, Value) {
    let resp = c
        .client
        .request(methode, format!("{}{chemin}", c.base_url))
        .bearer_auth(&c.admin)
        .header("content-type", "application/json")
        .body(corps.to_string())
        .send()
        .await
        .unwrap();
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

/// Le décompte initial d'une période de 2025, créé puis déposé ; rend `(id,
/// version)`.
async fn deposer_initial(c: &Ctx, period: u32, arrondi_5ct: bool) -> (i64, i64) {
    let (s, b) = post(
        c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": period, "roundPayableTo5ct": arrondi_5ct }),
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

fn chemin(id: i64) -> String {
    format!("/api/v1/vat-returns/{id}/settlement")
}

async fn proposition(c: &Ctx, id: i64) -> Value {
    let (s, b) = get(c, &chemin(id)).await;
    assert_eq!(s, 200, "{b}");
    b
}

async fn comptabiliser(c: &Ctx, id: i64, corps: Value) -> (u16, Value) {
    post(c, &chemin(id), corps).await
}

/// Comptabilise à la proposition courante (`200` exigé) ; rend la réponse.
async fn comptabiliser_ok(c: &Ctx, id: i64) -> Value {
    let p = proposition(c, id).await;
    let (s, b) = comptabiliser(
        c,
        id,
        json!({ "version": p["version"], "fingerprint": p["proposal"]["fingerprint"] }),
    )
    .await;
    assert_eq!(s, 200, "comptabilisation : {b}");
    b
}

async fn annuler(c: &Ctx, id: i64, version: i64) -> (u16, Value) {
    envoyer(
        c,
        reqwest::Method::DELETE,
        &chemin(id),
        json!({ "version": version }),
    )
    .await
}

async fn version(c: &Ctx, id: i64) -> i64 {
    let (s, b) = get(c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(s, 200, "{b}");
    b["version"].as_i64().unwrap()
}

/// Le solde créditeur d'un compte (crédit − débit), toutes écritures.
async fn solde_crediteur(pool: &MySqlPool, account_id: i64) -> Decimal {
    sqlx::query_scalar(
        "SELECT CAST(COALESCE(SUM(credit - debit), 0) AS DECIMAL(19,4)) \
         FROM journal_entry_lines WHERE account_id = ?",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn ligne_de(p: &Value, account_id: i64) -> &Value {
    p["proposal"]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["accountId"] == account_id)
        .unwrap_or_else(|| panic!("aucune ligne sur le compte {account_id} : {p}"))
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

/// Rouvre `id`, saisit `ecriture`, crée et dépose le rectificatif ; rend son
/// identifiant.
async fn rectifier(c: &Ctx, id: i64, version: i64, ecriture: Value) -> i64 {
    let v = rouvrir(c, id, version).await;
    saisir(c, ecriture).await;
    let (s, b) = post(
        c,
        &format!("/api/v1/vat-returns/{id}/corrections"),
        json!({ "version": v }),
    )
    .await;
    assert_eq!(s, 201, "rectificatif : {b}");
    let r2 = b["id"].as_i64().unwrap();
    let (s, b) = post(
        c,
        &format!("/api/v1/vat-returns/{r2}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "dépôt du rectificatif : {b}");
    r2
}

// ---------------------------------------------------------------------------
// Test 17 — proposer, puis comptabiliser
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposer_puis_comptabiliser(pool: MySqlPool) {
    let m = monter(&pool).await;
    ecritures_t1(&m).await;
    let (id, v) = deposer_initial(&m.c, 1, false).await;

    let p = proposition(&m.c, id).await;
    assert_eq!(p["state"], "proposed", "{p}");
    assert_eq!(p["vatReturnId"], id);
    assert_eq!(p["version"], v);
    assert!(p["settled"].is_null());
    let pr = &p["proposal"];
    assert_eq!(pr["date"], "2025-03-31");
    assert_eq!(pr["defaultDate"], "2025-03-31");
    assert!(pr["dateMoved"].is_null());
    assert_eq!(pr["basis"], "initial");
    assert_eq!(pr["label"], "Décompte TVA du 01.01.2025 au 31.03.2025");
    assert_eq!(pr["periodFrom"], "2025-01-01");
    assert_eq!(pr["periodTill"], "2025-03-31");
    assert_eq!(pr["previousEntries"], json!([]));
    assert_eq!(pr["nothingToPost"], false);
    assert_eq!(pr["blockers"], json!([]));
    assert_eq!(pr["warnings"], json!([]));
    assert!(pr["rounding"].is_null());
    assert_eq!(dec_de(&pr["settlementAmount"]), dec!(64.8));
    let l = ligne_de(&p, m.c.tva_due);
    assert_eq!(
        (l["kind"].as_str(), dec_de(&l["debit"])),
        (Some("vat"), dec!(81))
    );
    let l = ligne_de(&p, m.c.impot_prealable);
    assert_eq!(
        (l["kind"].as_str(), dec_de(&l["credit"])),
        (Some("vat"), dec!(16.2))
    );
    let l = ligne_de(&p, m.decompte);
    assert_eq!(
        (l["kind"].as_str(), dec_de(&l["credit"])),
        (Some("settlement"), dec!(64.8))
    );
    assert_eq!(dec_de(&pr["totals"]["debit"]), dec!(81));
    assert_eq!(dec_de(&pr["totals"]["credit"]), dec!(81));
    let empreinte = pr["fingerprint"].as_str().unwrap();
    assert_eq!(empreinte.len(), 64);
    // Le `GET` n'écrit rien.
    assert!(traces(&pool, "vat_return.settled").await.is_empty());

    // Par une clé d'API `read-write` : l'acteur est la clé.
    let (cle_id, cle) =
        create_key_via_http(&m.c.client, &m.c.base_url, &m.c.admin, "Clé", "read-write").await;
    let (s, b) = req(
        &m.c,
        &cle,
        reqwest::Method::POST,
        &chemin(id),
        Some(json!({ "version": v, "fingerprint": empreinte })),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let entree = b["entry"]["id"].as_i64().unwrap();
    assert_eq!(b["entry"]["date"], "2025-03-31");
    assert_eq!(b["vatReturn"]["settlementEntryId"], entree);
    assert!(b["vatReturn"]["paymentEntryId"].is_null());
    assert_eq!(b["vatReturn"]["version"], v + 1);
    assert_eq!(b["warnings"], json!([]));

    // L'écriture : journal OD, sans code TVA, sans projet.
    let (journal, libelle): (String, String) =
        sqlx::query_as("SELECT journal, description FROM journal_entries WHERE id = ?")
            .bind(entree)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(journal, "OD");
    assert_eq!(libelle, "Décompte TVA du 01.01.2025 au 31.03.2025");
    let codees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE entry_id = ? \
         AND (vat_code_id IS NOT NULL OR project_id IS NOT NULL)",
    )
    .bind(entree)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(codees, 0);
    // Le solde du compte de décompte est le montant calculé.
    assert_eq!(
        solde_crediteur(&pool, m.decompte).await,
        dec_de(&b["vatReturn"]["computedAmountDue"])
    );
    assert_eq!(solde_crediteur(&pool, m.c.tva_due).await, Decimal::ZERO);
    assert_eq!(
        solde_crediteur(&pool, m.c.impot_prealable).await,
        Decimal::ZERO
    );

    // L'audit : la clé, dans la même transaction.
    let t = traces(&pool, "vat_return.settled").await;
    assert_eq!(t.len(), 1);
    let (actor, key, details) = &t[0];
    assert_eq!((actor.as_str(), *key), ("api_key", Some(cle_id)));
    assert_eq!(details["entry_id"], entree);
    assert_eq!(details["basis"], "initial");
    assert_eq!(details["settlement_amount"], "64.80");
    assert_eq!(details["fingerprint_checked"], true);
    assert_eq!(details["previous_entry_ids"], json!([]));
    let creees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'journal_entry.created' \
         AND entity_id = ? AND actor_api_key_id = ?",
    )
    .bind(entree)
    .bind(cle_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(creees, 1, "journal_entry.created par la clé");

    // Le `GET` dit désormais « comptabilisé ».
    let p = proposition(&m.c, id).await;
    assert_eq!(p["state"], "settled");
    assert!(p["proposal"].is_null());
    assert_eq!(p["settled"]["entry"]["id"], entree);
    assert_eq!(p["settled"]["cancellable"], true);
    assert!(p["settled"]["cancelBlockedBy"].is_null());
}

// ---------------------------------------------------------------------------
// Test 18 — les refus, dans l'ordre
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_de_forme_avant_le_404(pool: MySqlPool) {
    let m = monter(&pool).await;
    let inconnu = chemin(999_999);
    for corps in [
        "{",
        "{}",
        r#"{"version": 0, "date": "2025-13-01"}"#,
        r#"{"version": 0, "date": "0999-01-01"}"#,
        r#"{"version": "x"}"#,
    ] {
        let (s, b) = brut(&m.c, reqwest::Method::POST, &inconnu, corps).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "VALIDATION_ERROR"),
            "POST {corps} : {b}"
        );
    }
    for corps in ["{", "{}"] {
        let (s, b) = brut(&m.c, reqwest::Method::DELETE, &inconnu, corps).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "VALIDATION_ERROR"),
            "DELETE {corps} : {b}"
        );
    }
    for q in [
        "?date=abc",
        "?date=0999-01-01",
        "?roundingAccountId=x",
        "?roundingAccountId=1&roundingAccountId=2",
    ] {
        let (s, b) = get(&m.c, &format!("{inconnu}{q}")).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "VALIDATION_ERROR"),
            "GET {q} : {b}"
        );
    }
    // Bien formés : 404 aux trois routes.
    let (s, b) = get(&m.c, &inconnu).await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"), "{b}");
    let (s, b) = comptabiliser(&m.c, 999_999, json!({ "version": 0 })).await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"), "{b}");
    let (s, b) = annuler(&m.c, 999_999, 0).await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"), "{b}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_dans_l_ordre(pool: MySqlPool) {
    let (c, normal, ach) = monter_sans_decompte(&pool).await;
    let cid = c.seeded.company_id;
    saisir(&c, vente(&c, "2025-02-03", normal, "1000.00", "81.00")).await;
    saisir(&c, achat(&c, "2025-02-05", ach, "200.00", "16.20")).await;
    let (id, v) = deposer_initial(&c, 1, false).await;

    // Brouillon : NOT_FILED aux deux routes.
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 2 }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let brouillon = b["id"].as_i64().unwrap();
    let (s, b) = get(&c, &chemin(brouillon)).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_NOT_FILED"), "{b}");
    assert_eq!(b["error"]["details"]["status"], "draft");
    let (s, b) = comptabiliser(&c, brouillon, json!({ "version": 0 })).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_NOT_FILED"), "{b}");
    // Le message de la comptabilisation ne parle pas de pièce (revue P2, L4).
    let message = b["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("comptabilise") && !message.contains("pièce"),
        "{b}"
    );

    // Aucun compte de décompte : empêchement au `GET`, 400 au `POST`.
    let p = proposition(&c, id).await;
    assert_eq!(
        p["proposal"]["blockers"][0]["code"], "VAT_SETTLEMENT_ACCOUNT_MISSING",
        "{p}"
    );
    assert!(
        !p["proposal"]["blockers"][0]["message"]
            .as_str()
            .unwrap()
            .is_empty()
    );
    let (s, b) = comptabiliser(&c, id, json!({ "version": v })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_SETTLEMENT_ACCOUNT_MISSING"),
        "{b}"
    );
    let decompte = compte(&pool, cid, "2201", "Liability", "VatSettlement").await;

    // Version périmée.
    let (s, b) = comptabiliser(&c, id, json!({ "version": v + 7 })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{b}"
    );
    // Empreinte périmée : la proposition recalculée est rendue.
    let (s, b) = comptabiliser(&c, id, json!({ "version": v, "fingerprint": "abc" })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_SETTLEMENT_PROPOSAL_CHANGED"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["proposal"]["basis"], "initial");

    // Comptabilisé : `ALREADY_SETTLED`, même avec la bonne version.
    let r = comptabiliser_ok(&c, id).await;
    let entree = r["entry"]["id"].as_i64().unwrap();
    assert_eq!(solde_crediteur(&pool, decompte).await, dec!(64.8));
    let (s, b) = comptabiliser(&c, id, json!({ "version": v + 1 })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_ALREADY_SETTLED"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["entryId"], entree);

    // Période sans mouvement : rien à passer.
    let (vide, vv) = deposer_initial(&c, 3, false).await;
    let p = proposition(&c, vide).await;
    assert_eq!(p["proposal"]["nothingToPost"], true, "{p}");
    assert_eq!(p["proposal"]["lines"], json!([]));
    assert_eq!(
        p["proposal"]["blockers"][0]["code"],
        "VAT_SETTLEMENT_NOTHING_TO_POST"
    );
    let (s, b) = comptabiliser(&c, vide, json!({ "version": vv })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_SETTLEMENT_NOTHING_TO_POST"),
        "{b}"
    );
    // Annuler ce qui n'est pas comptabilisé.
    let (s, b) = annuler(&c, vide, vv).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_NOT_SETTLED"), "{b}");
    let (s, b) = annuler(&c, vide, vv + 3).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{b}"
    );

    // Une date reçue hors de la période : permise, avertie.
    let (t4, v4) = {
        saisir(&c, vente(&c, "2025-11-03", normal, "100.00", "8.10")).await;
        deposer_initial(&c, 4, false).await
    };
    let (s, b) = comptabiliser(&c, t4, json!({ "version": v4, "date": "2026-01-15" })).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["entry"]["date"], "2026-01-15");
    assert_eq!(
        b["warnings"][0]["code"], "VAT_SETTLEMENT_DATE_OUTSIDE_PERIOD",
        "{b}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn arrondi_et_compte_d_arrondi(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    // 81.03 − 16.20 = 64.83, arrondi à 64.80 par le formulaire.
    saisir(
        &m.c,
        vente(&m.c, "2025-02-03", m.normal, "1000.37", "81.03"),
    )
    .await;
    saisir(&m.c, achat(&m.c, "2025-02-05", m.achat, "200.00", "16.20")).await;
    let (id, v) = deposer_initial(&m.c, 1, true).await;

    let p = proposition(&m.c, id).await;
    assert_eq!(
        p["proposal"]["blockers"][0]["code"], "VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING",
        "{p}"
    );
    let (s, b) = comptabiliser(&m.c, id, json!({ "version": v })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING"),
        "{b}"
    );

    // Les comptes refusés, chacun par sa raison.
    let archive = compte_libre(&pool, cid, "6991", "Expense").await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(archive)
        .execute(&pool)
        .await
        .unwrap();
    let non_imputable = compte_libre(&pool, cid, "6992", "Expense").await;
    sqlx::query("UPDATE accounts SET postable = FALSE WHERE id = ?")
        .bind(non_imputable)
        .execute(&pool)
        .await
        .unwrap();
    let en_devise = compte_libre(&pool, cid, "6993", "Expense").await;
    sqlx::query("UPDATE accounts SET currency = 'EUR' WHERE id = ?")
        .bind(en_devise)
        .execute(&pool)
        .await
        .unwrap();
    let miroir = compte_libre(&pool, cid, "6994", "Expense").await;
    let source = compte_libre(&pool, cid, "6995", "Expense").await;
    sqlx::query("UPDATE accounts SET mirror_account_id = ? WHERE id = ?")
        .bind(miroir)
        .bind(source)
        .execute(&pool)
        .await
        .unwrap();
    // Une autre société.
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let etranger = compte_libre(&pool, b_id, "6996", "Expense").await;
    for (compte_id, raison) in [
        (999_999, "unknown"),
        (etranger, "unknown"),
        (archive, "archived"),
        (non_imputable, "not_postable"),
        (miroir, "mirror"),
        (en_devise, "foreign_currency"),
        (m.c.tva_due, "vat_role"),
        (m.decompte, "settlement_role"),
    ] {
        let (s, b) = comptabiliser(
            &m.c,
            id,
            json!({ "version": v, "roundingAccountId": compte_id }),
        )
        .await;
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID"),
            "{raison} : {b}"
        );
        assert_eq!(b["error"]["details"]["reason"], raison, "{b}");
        assert_eq!(b["error"]["details"]["accountId"], compte_id);
        let (s, p) = get(
            &m.c,
            &format!("{}?roundingAccountId={compte_id}", chemin(id)),
        )
        .await;
        assert_eq!(s, 200, "{p}");
        assert_eq!(
            p["proposal"]["blockers"][0]["code"],
            "VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID"
        );
    }

    // `in_movement` (revue de code P1, M2) : un compte du mouvement qui a perdu
    // son rôle de TVA depuis la saisie n'est plus refusé comme `vat_role`, mais
    // reste refusé — il porte déjà une ligne de l'écriture.
    let role_avant: Option<String> = sqlx::query_scalar("SELECT role FROM accounts WHERE id = ?")
        .bind(m.c.impot_prealable)
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET role = NULL WHERE id = ?")
        .bind(m.c.impot_prealable)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = comptabiliser(
        &m.c,
        id,
        json!({ "version": v, "roundingAccountId": m.c.impot_prealable }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_SETTLEMENT_ROUNDING_ACCOUNT_INVALID"),
        "in_movement : {b}"
    );
    assert_eq!(b["error"]["details"]["reason"], "in_movement", "{b}");
    sqlx::query("UPDATE accounts SET role = ? WHERE id = ?")
        .bind(role_avant)
        .bind(m.c.impot_prealable)
        .execute(&pool)
        .await
        .unwrap();

    // Le compte proposé par le réglage de la société.
    kesh_db::repositories::company_invoice_settings::get_or_create_default(&pool, cid)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_rounding_account_id = ? WHERE company_id = ?",
    )
    .bind(m.arrondi)
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let p = proposition(&m.c, id).await;
    assert_eq!(p["proposal"]["blockers"], json!([]), "{p}");
    assert_eq!(p["proposal"]["rounding"]["proposedAccountId"], m.arrondi);
    assert_eq!(p["proposal"]["rounding"]["accountId"], m.arrondi);
    // L'arrondi du formulaire (`arrondir_solde`) : 64.83 → 64.80, écart −0.03,
    // un produit, au crédit du compte d'arrondi.
    assert_eq!(dec_de(&p["proposal"]["rounding"]["amount"]), dec!(-0.03));
    let l = ligne_de(&p, m.arrondi);
    assert_eq!(
        (l["kind"].as_str(), dec_de(&l["credit"])),
        (Some("rounding"), dec!(0.03))
    );
    let r = comptabiliser_ok(&m.c, id).await;
    assert_eq!(solde_crediteur(&pool, m.decompte).await, dec!(64.8));
    assert_eq!(dec_de(&r["vatReturn"]["computedAmountDue"]), dec!(64.8));
    let t = traces(&pool, "vat_return.settled").await;
    assert_eq!(t[0].2["rounding_amount"], "-0.03");
    assert_eq!(t[0].2["rounding_account_id"], m.arrondi);
}

// ---------------------------------------------------------------------------
// Tests 19, 21 — le rectificatif et l'annulation
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rectificatif_delta(pool: MySqlPool) {
    let m = monter(&pool).await;
    ecritures_t1(&m).await;
    let (r1, _) = deposer_initial(&m.c, 1, false).await;
    let e1 = comptabiliser_ok(&m.c, r1).await["entry"]["id"]
        .as_i64()
        .unwrap();
    let v1 = version(&m.c, r1).await;
    let r2 = rectifier(
        &m.c,
        r1,
        v1,
        vente(&m.c, "2025-03-10", m.normal, "500.00", "40.50"),
    )
    .await;

    let p = proposition(&m.c, r2).await;
    let pr = &p["proposal"];
    assert_eq!(pr["basis"], "correction", "{p}");
    assert_eq!(
        pr["label"],
        "Décompte TVA rectificatif n° 2 du 01.01.2025 au 31.03.2025"
    );
    assert_eq!(pr["previousEntries"][0]["entryId"], e1);
    assert_eq!(pr["previousEntries"][0]["returnId"], r1);
    assert_eq!(pr["previousEntries"][0]["revision"], 1);
    assert_eq!(
        pr["lines"].as_array().unwrap().len(),
        2,
        "le delta seul : {p}"
    );
    assert_eq!(dec_de(&ligne_de(&p, m.c.tva_due)["debit"]), dec!(40.5));
    assert_eq!(dec_de(&ligne_de(&p, m.decompte)["credit"]), dec!(40.5));
    assert_eq!(dec_de(&pr["settlementAmount"]), dec!(40.5));
    let r = comptabiliser_ok(&m.c, r2).await;
    // Les deux écritures portent ensemble le montant de r2.
    assert_eq!(
        solde_crediteur(&pool, m.decompte).await,
        dec_de(&r["vatReturn"]["computedAmountDue"])
    );
    assert_eq!(solde_crediteur(&pool, m.decompte).await, dec!(105.3));

    // r1, remplacée et comptabilisée : « déjà comptabilisé », jamais « non déposé ».
    let (s, b) = comptabiliser(&m.c, r1, json!({ "version": version(&m.c, r1).await })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_ALREADY_SETTLED"),
        "{b}"
    );
    assert_eq!(proposition(&m.c, r1).await["state"], "settled");
    // On annule d'abord la plus récente.
    let (s, b) = annuler(&m.c, r1, version(&m.c, r1).await).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_SETTLEMENT_LATER_VERSION_SETTLED"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["returnId"], r2);
    assert_eq!(b["error"]["details"]["revision"], 2);
    assert_eq!(
        proposition(&m.c, r1).await["settled"]["cancelBlockedBy"],
        "VAT_SETTLEMENT_LATER_VERSION_SETTLED"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rectificatif_sur_version_jamais_comptabilisee(pool: MySqlPool) {
    let m = monter(&pool).await;
    ecritures_t1(&m).await;
    let (r1, v1) = deposer_initial(&m.c, 1, false).await;
    let r2 = rectifier(
        &m.c,
        r1,
        v1,
        vente(&m.c, "2025-03-10", m.normal, "500.00", "40.50"),
    )
    .await;
    let p = proposition(&m.c, r2).await;
    assert_eq!(p["proposal"]["previousEntries"], json!([]));
    assert_eq!(dec_de(&p["proposal"]["settlementAmount"]), dec!(105.3));
    assert_eq!(
        p["proposal"]["warnings"][0]["code"], "VAT_SETTLEMENT_PREVIOUS_NOT_SETTLED",
        "{p}"
    );
    // r1 rouverte puis remplacée, jamais comptabilisée : non déposée en l'état.
    let (s, b) = get(&m.c, &chemin(r1)).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_NOT_FILED"), "{b}");
    assert_eq!(b["error"]["details"]["status"], "superseded");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annulation(pool: MySqlPool) {
    let m = monter(&pool).await;
    ecritures_t1(&m).await;
    let (id, _) = deposer_initial(&m.c, 1, false).await;
    let r = comptabiliser_ok(&m.c, id).await;
    let entree = r["entry"]["id"].as_i64().unwrap();
    let v = r["vatReturn"]["version"].as_i64().unwrap();

    let (s, b) = annuler(&m.c, id, v).await;
    assert_eq!(s, 200, "{b}");
    assert!(b["vatReturn"]["settlementEntryId"].is_null());
    assert_eq!(b["vatReturn"]["version"], v + 1);
    // La contre-passation est datée de l'écriture d'origine.
    assert_eq!(b["reversalEntry"]["date"], "2025-03-31");
    let inverse = b["reversalEntry"]["id"].as_i64().unwrap();
    let reverses: Option<i64> =
        sqlx::query_scalar("SELECT reverses_entry_id FROM journal_entries WHERE id = ?")
            .bind(inverse)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reverses, Some(entree));
    assert_eq!(solde_crediteur(&pool, m.decompte).await, Decimal::ZERO);
    // L'historique.
    let lignes: Vec<(i64, i64, i64, chrono::NaiveDateTime, i64)> = sqlx::query_as(
        "SELECT vat_return_id, journal_entry_id, reversal_entry_id, cancelled_at, cancelled_by \
         FROM vat_return_settlement_cancellations",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        lignes,
        vec![(
            id,
            entree,
            inverse,
            instant(INSTANT).naive_utc(),
            m.c.seeded.admin_user_id
        )]
    );
    let t = traces(&pool, "vat_return.settlement_cancelled").await;
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].2["entry_id"], entree);
    assert_eq!(t[0].2["reversal_entry_id"], inverse);
    assert_eq!(t[0].2["reversal_date"], "2025-03-31");
    // Le décompte redevient comptabilisable ; une seconde comptabilisation, puis
    // une seconde annulation, laissent deux lignes d'historique.
    let p = proposition(&m.c, id).await;
    assert_eq!(p["state"], "proposed");
    let r = comptabiliser_ok(&m.c, id).await;
    let (s, b) = annuler(&m.c, id, r["vatReturn"]["version"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{b}");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_return_settlement_cancellations")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 2);
}

// ---------------------------------------------------------------------------
// Test 20, 27 — la concordance annuelle
// ---------------------------------------------------------------------------

/// Quatre périodes déposées (une vente chacune), une correction au premier
/// trimestre, la concordance créée et déposée ; rend `(concordance, t1)`.
async fn concordance_deposee(m: &Montage) -> (i64, i64) {
    for date in ["2025-02-03", "2025-05-03", "2025-08-03", "2025-11-03"] {
        saisir(&m.c, vente(&m.c, date, m.normal, "1000.00", "81.00")).await;
    }
    let (t1, v1) = deposer_initial(&m.c, 1, false).await;
    for p in 2..=4 {
        deposer_initial(&m.c, p, false).await;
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
    (id, t1)
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concordance_annuelle(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (annuelle, _) = concordance_deposee(&m).await;
    let p = proposition(&m.c, annuelle).await;
    let pr = &p["proposal"];
    assert_eq!(pr["basis"], "annual", "{p}");
    assert_eq!(pr["label"], "Concordance annuelle TVA 2025");
    assert_eq!(pr["date"], "2025-12-31");
    assert_eq!(dec_de(&ligne_de(&p, m.c.tva_due)["debit"]), dec!(8.1));
    assert_eq!(dec_de(&pr["settlementAmount"]), dec!(8.1));
    comptabiliser_ok(&m.c, annuelle).await;
    assert_eq!(solde_crediteur(&pool, m.decompte).await, dec!(8.1));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rectificatif_apres_concordance(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (annuelle, t1) = concordance_deposee(&m).await;
    comptabiliser_ok(&m.c, annuelle).await;
    // Le premier trimestre, regelé par la concordance, se rouvre et se rectifie.
    let v1 = version(&m.c, t1).await;
    let r2 = rectifier(
        &m.c,
        t1,
        v1,
        vente(&m.c, "2025-03-12", m.normal, "200.00", "16.20"),
    )
    .await;
    let p = proposition(&m.c, r2).await;
    let w = p["proposal"]["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["code"] == "VAT_SETTLEMENT_AFTER_ANNUAL")
        .unwrap_or_else(|| panic!("avertissement attendu : {p}"));
    assert_eq!(w["params"]["annualReturnId"], annuelle);
    // La concordance a déclaré 8.10 au premier trimestre.
    assert_eq!(dec_de(&w["params"]["declaredDelta"]), dec!(8.1));
    // La proposition n'est pas réduite : r2 porte 81 + 8.10 + 16.20.
    assert_eq!(dec_de(&p["proposal"]["settlementAmount"]), dec!(105.3));
}

// ---------------------------------------------------------------------------
// Test 22 — les gels, sans moteur neuf
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn gels(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    ecritures_t1(&m).await;
    let (id, v) = deposer_initial(&m.c, 1, false).await;

    // Exercice clos.
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE company_id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = comptabiliser(&m.c, id, json!({ "version": v, "date": "2025-03-31" })).await;
    assert_eq!((s, code_erreur(&b)), (400, "FISCAL_YEAR_CLOSED"), "{b}");
    let (s, b) = comptabiliser(&m.c, id, json!({ "version": v })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_SETTLEMENT_DATE_UNAVAILABLE"),
        "{b}"
    );
    let p = proposition(&m.c, id).await;
    assert!(p["proposal"]["date"].is_null());
    assert_eq!(
        p["proposal"]["blockers"][0]["code"],
        "VAT_SETTLEMENT_DATE_UNAVAILABLE"
    );
    sqlx::query("UPDATE fiscal_years SET status = 'Open' WHERE company_id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();

    // Verrou de période : la date reçue est refusée, la date proposée déplacée.
    sqlx::query("UPDATE companies SET books_locked_through = '2025-03-31' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = comptabiliser(&m.c, id, json!({ "version": v, "date": "2025-03-31" })).await;
    assert_eq!((s, code_erreur(&b)), (400, "PERIOD_LOCKED"), "{b}");
    let p = proposition(&m.c, id).await;
    assert_eq!(p["proposal"]["date"], "2025-04-01");
    assert_eq!(p["proposal"]["dateMoved"]["reason"], "PERIOD_LOCKED");
    assert_eq!(p["proposal"]["dateMoved"]["through"], "2025-03-31");
    assert_eq!(
        p["proposal"]["warnings"][0]["code"],
        "VAT_SETTLEMENT_DATE_MOVED"
    );
    sqlx::query("UPDATE companies SET books_locked_through = NULL WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();

    // Gel complet du compte de TVA due à la date.
    sqlx::query("UPDATE accounts SET frozen_full_through = '2025-03-31' WHERE id = ?")
        .bind(m.c.tva_due)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = comptabiliser(&m.c, id, json!({ "version": v, "date": "2025-03-31" })).await;
    assert_eq!((s, code_erreur(&b)), (409, "ACCOUNT_FROZEN"), "{b}");
    sqlx::query("UPDATE accounts SET frozen_full_through = NULL WHERE id = ?")
        .bind(m.c.tva_due)
        .execute(&pool)
        .await
        .unwrap();

    // Période du décompte déposé, écriture sans code : permise.
    let r = comptabiliser_ok(&m.c, id).await;
    assert_eq!(r["entry"]["date"], "2025-03-31");

    // Annulation sous un verrou de période qui couvre la date de l'écriture.
    sqlx::query("UPDATE companies SET books_locked_through = '2025-06-30' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = annuler(&m.c, id, r["vatReturn"]["version"].as_i64().unwrap()).await;
    assert_eq!((s, code_erreur(&b)), (400, "PERIOD_LOCKED"), "{b}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_ecriture_de_decompte_n_est_jamais_comptee(pool: MySqlPool) {
    let m = monter(&pool).await;
    ecritures_t1(&m).await;
    let (id, v) = deposer_initial(&m.c, 1, false).await;
    // Datée dans la période suivante.
    let (s, b) = comptabiliser(&m.c, id, json!({ "version": v, "date": "2025-04-01" })).await;
    assert_eq!(s, 200, "{b}");
    let entree = b["entry"]["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 2 }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let (s, lignes) = get(&m.c, &format!("/api/v1/vat-returns/{}/lines", b["id"])).await;
    assert_eq!(s, 200);
    assert!(
        lignes
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l["journalEntryId"] != entree),
        "{lignes}"
    );
}

// ---------------------------------------------------------------------------
// Test 23 — rôles et sociétés
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rbac_et_societe(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    ecritures_t1(&m).await;
    let (id, v) = deposer_initial(&m.c, 1, false).await;
    let consultation = un_utilisateur(&pool, cid, "consultation", Role::Consultation).await;
    let jwt = forge_jwt(consultation, "Consultation", cid);
    let (s, _) = req(&m.c, &jwt, reqwest::Method::GET, &chemin(id), None).await;
    assert_eq!(s, 200);
    for methode in [reqwest::Method::POST, reqwest::Method::DELETE] {
        let (s, b) = req(
            &m.c,
            &jwt,
            methode.clone(),
            &chemin(id),
            Some(json!({ "version": v })),
        )
        .await;
        assert_eq!(s, 403, "{methode} {b}");
    }
    let (_, lecture) =
        create_key_via_http(&m.c.client, &m.c.base_url, &m.c.admin, "Lecture", "read").await;
    let (s, _) = req(&m.c, &lecture, reqwest::Method::GET, &chemin(id), None).await;
    assert_eq!(s, 200);
    let (s, b) = req(
        &m.c,
        &lecture,
        reqwest::Method::POST,
        &chemin(id),
        Some(json!({ "version": v })),
    )
    .await;
    assert_eq!(s, 403, "{b}");
    // Une autre société : 404 aux trois routes, rien d'écrit.
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let autre = un_utilisateur(&pool, b_id, "autre", Role::Admin).await;
    let jwt_b = forge_jwt(autre, "Admin", b_id);
    let avant = nombre_de_traces(&pool).await;
    for (methode, corps) in [
        (reqwest::Method::GET, None),
        (reqwest::Method::POST, Some(json!({ "version": v }))),
        (reqwest::Method::DELETE, Some(json!({ "version": v }))),
    ] {
        let (s, b) = req(&m.c, &jwt_b, methode.clone(), &chemin(id), corps).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (404, "VAT_RETURN_NOT_FOUND"),
            "{methode}"
        );
    }
    assert_eq!(nombre_de_traces(&pool).await, avant);
}

// ---------------------------------------------------------------------------
// Story tva4b-6 (AC-8, AC-18) — `vatSettlement` sur le détail d'une écriture
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn detail_porte_le_decompte_de_l_ecriture_de_decompte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    ecritures_t1(&m).await;
    let (id, _) = deposer_initial(&m.c, 1, false).await;
    let r = comptabiliser_ok(&m.c, id).await;
    let entree = r["entry"]["id"].as_i64().unwrap();
    let v = r["vatReturn"]["version"].as_i64().unwrap();
    let attendu = json!({
        "vatReturnId": id,
        "year": 2025,
        "period": 1,
        "periodicity": "quarterly",
        "kind": "initial",
        "revision": 1,
        "periodStart": "2025-01-01",
        "periodEnd": "2025-03-31",
    });

    // L'écriture de décompte : la référence complète, forme de `settledVatReturn`.
    let detail = format!("/api/v1/journal-entries/{entree}");
    let (s, b) = get(&m.c, &detail).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["vatSettlement"], attendu);
    assert_eq!(b["reversalBlockedBy"], "OWNED_BY_VAT_RETURN");

    // Une écriture ordinaire : `null`, toujours présent.
    let ordinaire: i64 = sqlx::query_scalar(
        "SELECT id FROM journal_entries WHERE company_id = ? AND id <> ? ORDER BY id LIMIT 1",
    )
    .bind(cid)
    .bind(entree)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (s, b) = get(&m.c, &format!("/api/v1/journal-entries/{ordinaire}")).await;
    assert_eq!(s, 200, "{b}");
    assert!(b.as_object().unwrap().contains_key("vatSettlement"));
    assert!(b["vatSettlement"].is_null());
    // Revue de code P1 (M1) — `vatSettlementCancelledOf` : présent, `null` hors
    // de la paire d'une comptabilisation annulée (l'écriture de décompte en
    // vigueur comprise, que nomme `vatSettlement`).
    assert!(
        b.as_object()
            .unwrap()
            .contains_key("vatSettlementCancelledOf")
    );
    assert!(b["vatSettlementCancelledOf"].is_null());
    let (_, b) = get(&m.c, &detail).await;
    assert!(b["vatSettlementCancelledOf"].is_null(), "{b}");

    // La Consultation et une clé en lecture lisent le champ (droits du détail).
    let consultation = un_utilisateur(&pool, cid, "consultation", Role::Consultation).await;
    let jwt = forge_jwt(consultation, "Consultation", cid);
    let (s, b) = req(&m.c, &jwt, reqwest::Method::GET, &detail, None).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["vatSettlement"], attendu);
    let (_, lecture) =
        create_key_via_http(&m.c.client, &m.c.base_url, &m.c.admin, "Lecture", "read").await;
    let (s, b) = req(&m.c, &lecture, reqwest::Method::GET, &detail, None).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["vatSettlement"], attendu);

    // Une autre société : `404`, et la lecture du dépôt, filtrée par société, ne
    // rend jamais le décompte d'une autre société.
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let autre = un_utilisateur(&pool, b_id, "autre", Role::Admin).await;
    let jwt_b = forge_jwt(autre, "Admin", b_id);
    let (s, b) = req(&m.c, &jwt_b, reqwest::Method::GET, &detail, None).await;
    assert_eq!(s, 404, "{b}");
    assert_eq!(
        kesh_db::repositories::vat_returns::find_settlement_ref_of_entry(&pool, b_id, entree)
            .await
            .unwrap(),
        None
    );
    assert!(
        kesh_db::repositories::vat_returns::find_settlement_ref_of_entry(&pool, cid, entree)
            .await
            .unwrap()
            .is_some()
    );

    // La comptabilisation annulée : `null` sur l'écriture d'origine et sur son inverse.
    let (s, b) = annuler(&m.c, id, v).await;
    assert_eq!(s, 200, "{b}");
    let inverse = b["reversalEntry"]["id"].as_i64().unwrap();
    for e in [entree, inverse] {
        let (s, b) = get(&m.c, &format!("/api/v1/journal-entries/{e}")).await;
        assert_eq!(s, 200, "{b}");
        assert!(b["vatSettlement"].is_null(), "écriture {e} : {b}");
    }
    // Revue de code P1 (M1) — la paire se nomme : l'écriture annulée et son
    // inverse portent le décompte et leur rôle (lus dans l'historique des
    // annulations), ce qui permet à l'écran de ne pas offrir *Modifier les
    // attributs* (refus certain du rang 5 bis de `line_attributes`).
    for (e, role) in [(entree, "cancelled"), (inverse, "reversal")] {
        let (s, b) = get(&m.c, &format!("/api/v1/journal-entries/{e}")).await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(
            b["vatSettlementCancelledOf"],
            json!({ "vatReturnId": id, "role": role }),
            "écriture {e} : {b}"
        );
    }
    // La lecture du dépôt est filtrée par société : la paire se lit pour la
    // société A (revue de code P2, L5 : la positive au niveau du dépôt), jamais
    // pour la société B.
    use kesh_db::repositories::vat_returns::{PaireDeDecompteAnnulee, RoleDansLaPaire};
    for (e, role) in [
        (entree, RoleDansLaPaire::Annulee),
        (inverse, RoleDansLaPaire::ContrePassation),
    ] {
        assert_eq!(
            kesh_db::repositories::vat_returns::find_cancelled_settlement_pair_of_entry(
                &pool, cid, e
            )
            .await
            .unwrap(),
            Some(PaireDeDecompteAnnulee {
                vat_return_id: id,
                role
            })
        );
    }
    for e in [entree, inverse] {
        assert_eq!(
            kesh_db::repositories::vat_returns::find_cancelled_settlement_pair_of_entry(
                &pool, b_id, e
            )
            .await
            .unwrap(),
            None
        );
    }
    let (s, b) = req(
        &m.c,
        &jwt_b,
        reqwest::Method::GET,
        &format!("/api/v1/journal-entries/{inverse}"),
        None,
    )
    .await;
    assert_eq!(s, 404, "{b}");
}

// ---------------------------------------------------------------------------
// Tests 13, 24 — l'écriture en lecture seule hors du décompte
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_en_lecture_seule(pool: MySqlPool) {
    let m = monter(&pool).await;
    ecritures_t1(&m).await;
    // Le témoin positif de la page du recodage (revue de code P1, M2) : une
    // écriture codable du même compte et de la même période.
    let temoin = saisir(&m.c, ecriture_sans_code(&m, "2025-03-20", m.decompte)).await;
    let (id, _) = deposer_initial(&m.c, 1, false).await;
    let r = comptabiliser_ok(&m.c, id).await;
    let entree = r["entry"]["id"].as_i64().unwrap();
    let (s, e) = get(&m.c, &format!("/api/v1/journal-entries/{entree}")).await;
    assert_eq!(s, 200, "{e}");
    assert_eq!(e["reversalBlockedBy"], "OWNED_BY_VAT_RETURN", "{e}");
    assert_eq!(e["modificationBlockedBy"], "OWNED_BY_VAT_RETURN", "{e}");
    let lignes: Vec<Value> = e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| json!({ "accountId": l["accountId"], "debit": l["debit"], "credit": l["credit"] }))
        .collect();
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{entree}"),
        json!({ "entryDate": "2025-03-30", "journal": "OD", "description": "x",
                "lines": lignes, "version": e["version"] }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OWNED_BY_VAT_RETURN"),
        "PUT {b}"
    );
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::DELETE,
        &format!("/api/v1/journal-entries/{entree}"),
        json!({}),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OWNED_BY_VAT_RETURN"),
        "DELETE {b}"
    );
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/journal-entries/{entree}/reverse"),
        json!({}),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OWNED_BY_VAT_RETURN"),
        "reverse {b}"
    );

    // Test 13 — poser un code TVA sur la ligne de la TVA due : refusé.
    let ligne_tva = e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["accountId"] == m.c.tva_due)
        .unwrap()["id"]
        .clone();
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::PATCH,
        &format!("/api/v1/journal-entries/{entree}/line-attributes"),
        json!({ "version": e["version"], "lines": [ { "lineId": ligne_tva, "vat": vat(m.normal, "tax", 1) } ] }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OWNED_BY_VAT_RETURN"),
        "PATCH {b}"
    );
    // Le libellé reste refusé comme pour toute écriture de pièce.
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::PATCH,
        &format!("/api/v1/journal-entries/{entree}/line-attributes"),
        json!({ "version": e["version"], "description": "Autre libellé" }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OWNED_BY_VAT_RETURN"),
        "PATCH libellé {b}"
    );

    // La page du recodage ne la propose pas (son compte de décompte compris),
    // et propose le témoin du même compte et de la même période.
    let listees = ecritures_du_recodage(&m, "2025-01-01", "2025-12-31").await;
    assert!(
        listees.contains(&temoin),
        "le témoin manque à la page : {listees:?}"
    );
    assert!(
        !listees.contains(&entree),
        "l'écriture de décompte est proposée au recodage : {listees:?}"
    );
}

/// Une écriture sans code TVA : 10.00 au débit de `compte`, au crédit de la
/// caisse.
fn ecriture_sans_code(m: &Montage, date: &str, compte: i64) -> Value {
    json!({
        "entryDate": date,
        "journal": "OD",
        "description": format!("sans code {date}"),
        "lines": [
            { "accountId": compte, "debit": "10.00", "credit": "0" },
            { "accountId": m.c.seeded.accounts["1000"], "debit": "0", "credit": "10.00" },
        ],
    })
}

/// Les écritures que la page du recodage propose sur le compte de décompte,
/// dans `[from, to]`.
async fn ecritures_du_recodage(m: &Montage, from: &str, to: &str) -> Vec<i64> {
    let (s, page) = get(
        &m.c,
        &format!(
            "/api/v1/vat-recoding/lines?from={from}&to={to}&accountIds={}",
            m.decompte
        ),
    )
    .await;
    assert_eq!(s, 200, "{page}");
    page["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["entryId"].as_i64().unwrap())
        .collect()
}

/// `(version, [(lineId, accountId)])` d'une écriture.
async fn lignes_de(m: &Montage, entree: i64) -> (i64, Vec<(i64, i64)>) {
    let (s, e) = get(&m.c, &format!("/api/v1/journal-entries/{entree}")).await;
    assert_eq!(s, 200, "{e}");
    (
        e["version"].as_i64().unwrap(),
        e["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| (l["id"].as_i64().unwrap(), l["accountId"].as_i64().unwrap()))
            .collect(),
    )
}

fn ligne_du_compte(lignes: &[(i64, i64)], compte: i64) -> i64 {
    lignes
        .iter()
        .find(|(_, a)| *a == compte)
        .unwrap_or_else(|| panic!("aucune ligne sur {compte} : {lignes:?}"))
        .0
}

// ---------------------------------------------------------------------------
// Revue de code P1 (H1) — le refus d'AC-20 dans les lots : par élément
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recodage_lot_refus_par_element(pool: MySqlPool) {
    let m = monter(&pool).await;
    ecritures_t1(&m).await;
    let (id, _) = deposer_initial(&m.c, 1, false).await;
    let r = comptabiliser_ok(&m.c, id).await;
    let entree = r["entry"]["id"].as_i64().unwrap();
    let (ve, le) = lignes_de(&m, entree).await;
    // Un élément légitime du même lot : une charge sans code, hors de la
    // période déposée.
    let legitime = saisir(
        &m.c,
        ecriture_sans_code(&m, "2025-05-10", m.c.seeded.accounts["4000"]),
    )
    .await;
    let (vl, ll) = lignes_de(&m, legitime).await;
    let charge = ligne_du_compte(&ll, m.c.seeded.accounts["4000"]);
    let (s, b) = post(
        &m.c,
        "/api/v1/vat-recoding/apply",
        json!({ "entries": [
            { "entryId": entree, "version": ve,
              "lines": [ { "lineId": ligne_du_compte(&le, m.decompte), "vatCodeId": m.achat } ] },
            { "entryId": legitime, "version": vl,
              "lines": [ { "lineId": charge, "vatCodeId": m.achat } ] },
        ]}),
    )
    .await;
    assert_eq!(s, 200, "le lot entier refusé : {b}");
    assert_eq!(
        b["failed"],
        json!([{ "entryId": entree, "errorCode": "OWNED_BY_VAT_RETURN",
                 "details": { "documentId": id, "documentNumber": null } }]),
        "{b}"
    );
    let acceptees: Vec<i64> = b["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["entryId"].as_i64().unwrap())
        .collect();
    assert_eq!(acceptees, vec![legitime], "{b}");
    let codee: Option<i64> =
        sqlx::query_scalar("SELECT vat_code_id FROM journal_entry_lines WHERE id = ?")
            .bind(charge)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(codee, Some(m.achat));

    // L'appariement : l'écriture de décompte, nommée dans un lot, y est refusée
    // par élément ; le lot répond 200 et l'élément légitime du même lot est
    // accepté. Le recalcul de l'appariement ne propose aucune paire sur les
    // lignes de l'écriture de décompte : le refus est
    // `VAT_PAIRING_NO_LONGER_MATCHES`, rendu avant la règle 5 bis (la
    // classification `OWNED_BY_VAT_RETURN`, partagée par `appliquer_lot`, est
    // prouvée par le lot du recodage ci-dessus).
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(m.achat)
        .bind(m.c.seeded.accounts["4000"])
        .execute(&pool)
        .await
        .unwrap();
    let a_apparier = saisir(
        &m.c,
        json!({
            "entryDate": "2025-05-20",
            "journal": "OD",
            "description": "achat sans code",
            "lines": [
                { "accountId": m.c.seeded.accounts["4000"], "debit": "100.00", "credit": "0" },
                { "accountId": m.c.impot_prealable, "debit": "8.10", "credit": "0" },
                { "accountId": m.c.seeded.accounts["1100"], "debit": "0", "credit": "108.10" },
            ],
        }),
    )
    .await;
    let (s, page) = get(
        &m.c,
        "/api/v1/vat-recoding/pairings?from=2025-05-01&to=2025-05-31",
    )
    .await;
    assert_eq!(s, 200, "{page}");
    let proposee = page["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["entryId"] == a_apparier)
        .unwrap_or_else(|| panic!("l'écriture à apparier n'est pas proposée : {page}"));
    let paires: Vec<Value> = proposee["pairing"]["pairs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            json!({ "taxLineId": p["taxLineId"], "vatCodeId": p["vatCodeId"],
                    "baseLineIds": p["baseLineIds"] })
        })
        .collect();
    assert!(!paires.is_empty(), "aucune paire proposée : {proposee}");
    let (ve, _) = lignes_de(&m, entree).await;
    let (s, b) = post(
        &m.c,
        "/api/v1/vat-recoding/pairings/apply",
        json!({ "entries": [
            { "entryId": entree, "version": ve,
              "pairs": [ { "taxLineId": ligne_du_compte(&le, m.c.tva_due), "vatCodeId": m.normal,
                           "baseLineIds": [ ligne_du_compte(&le, m.decompte) ] } ] },
            { "entryId": a_apparier, "version": proposee["version"], "pairs": paires },
        ]}),
    )
    .await;
    assert_eq!(s, 200, "le lot d'appariement entier refusé : {b}");
    let acceptees: Vec<i64> = b["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["entryId"].as_i64().unwrap())
        .collect();
    assert_eq!(acceptees, vec![a_apparier], "{b}");
    assert_eq!(b["failed"].as_array().unwrap().len(), 1, "{b}");
    assert_eq!(b["failed"][0]["entryId"], entree, "{b}");
    assert_eq!(
        b["failed"][0]["errorCode"], "VAT_PAIRING_NO_LONGER_MATCHES",
        "{b}"
    );
}

// ---------------------------------------------------------------------------
// Intégration de la fin de l'Epic 84 — l'écriture de décompte sous verrou de
// période : `OWNED_BY_VAT_RETURN` (rang 5 bis, définitif) l'emporte sur
// `PERIOD_LOCKED` (rang 8, le code TVA figé, levé par l'Administrateur)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_de_decompte_sous_verrou_de_periode(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    ecritures_t1(&m).await;
    let (id, _) = deposer_initial(&m.c, 1, false).await;
    let r = comptabiliser_ok(&m.c, id).await;
    let entree = r["entry"]["id"].as_i64().unwrap();
    // Le témoin : une écriture ordinaire sans code, hors de la période déposée,
    // sous le même verrou.
    let temoin = saisir(
        &m.c,
        ecriture_sans_code(&m, "2025-05-10", m.c.seeded.accounts["4000"]),
    )
    .await;
    sqlx::query("UPDATE companies SET books_locked_through = '2025-05-31' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();

    // Le geste unitaire : un seul refus, celui de la propriété.
    let (ve, le) = lignes_de(&m, entree).await;
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::PATCH,
        &format!("/api/v1/journal-entries/{entree}/line-attributes"),
        json!({ "version": ve, "lines": [
            { "lineId": ligne_du_compte(&le, m.c.tva_due), "vat": vat(m.normal, "tax", 1) } ] }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OWNED_BY_VAT_RETURN"),
        "PATCH sous verrou {b}"
    );

    // Le lot du recodage : un refus par élément, chacun avec ses `details`.
    let (vt, lt) = lignes_de(&m, temoin).await;
    let (s, b) = post(
        &m.c,
        "/api/v1/vat-recoding/apply",
        json!({ "entries": [
            { "entryId": entree, "version": ve,
              "lines": [ { "lineId": ligne_du_compte(&le, m.decompte), "vatCodeId": m.achat } ] },
            { "entryId": temoin, "version": vt,
              "lines": [ { "lineId": ligne_du_compte(&lt, m.c.seeded.accounts["4000"]),
                           "vatCodeId": m.achat } ] },
        ]}),
    )
    .await;
    assert_eq!(s, 200, "le lot entier refusé : {b}");
    assert_eq!(b["accepted"], json!([]), "{b}");
    let mut failed = b["failed"].as_array().unwrap().clone();
    failed.sort_by_key(|f| f["entryId"].as_i64().unwrap());
    let mut attendu = vec![
        json!({ "entryId": entree, "errorCode": "OWNED_BY_VAT_RETURN",
                "details": { "documentId": id, "documentNumber": null } }),
        json!({ "entryId": temoin, "errorCode": "PERIOD_LOCKED",
                "details": { "lockedThrough": "2025-05-31", "attempted": "2025-05-10" } }),
    ];
    attendu.sort_by_key(|f| f["entryId"].as_i64().unwrap());
    assert_eq!(failed, attendu, "{b}");
}

// ---------------------------------------------------------------------------
// Revue de code P1 (M1) — la paire d'une comptabilisation annulée
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paire_annulee_non_recodable(pool: MySqlPool) {
    let m = monter(&pool).await;
    ecritures_t1(&m).await;
    let (id, v) = deposer_initial(&m.c, 1, false).await;
    // Datée dans la période suivante, non déposée : la paire n'est sous aucun
    // gel de dépôt.
    let (s, r) = comptabiliser(&m.c, id, json!({ "version": v, "date": "2025-04-01" })).await;
    assert_eq!(s, 200, "{r}");
    let entree = r["entry"]["id"].as_i64().unwrap();
    let (s, b) = annuler(&m.c, id, r["vatReturn"]["version"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{b}");
    let inverse = b["reversalEntry"]["id"].as_i64().unwrap();
    let temoin = saisir(&m.c, ecriture_sans_code(&m, "2025-05-10", m.decompte)).await;

    for ecriture in [entree, inverse] {
        let (ve, le) = lignes_de(&m, ecriture).await;
        let ligne = ligne_du_compte(&le, m.decompte);
        let (s, b) = envoyer(
            &m.c,
            reqwest::Method::PATCH,
            &format!("/api/v1/journal-entries/{ecriture}/line-attributes"),
            json!({ "version": ve, "lines": [ { "lineId": ligne, "vat": vat(m.achat, "base", 1) } ] }),
        )
        .await;
        assert_eq!(
            (s, code_erreur(&b)),
            (409, "OWNED_BY_VAT_RETURN"),
            "PATCH {ecriture} : {b}"
        );
        assert_eq!(b["error"]["details"]["documentId"], id, "{b}");
        // Le lot du recodage : refus par élément.
        let (s, b) = post(
            &m.c,
            "/api/v1/vat-recoding/apply",
            json!({ "entries": [ { "entryId": ecriture, "version": ve,
                                   "lines": [ { "lineId": ligne, "vatCodeId": m.achat } ] } ] }),
        )
        .await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(b["failed"][0]["errorCode"], "OWNED_BY_VAT_RETURN", "{b}");
    }
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE entry_id IN (?, ?) \
         AND vat_code_id IS NOT NULL",
    )
    .bind(entree)
    .bind(inverse)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0, "aucun code posé sur la paire");

    // La page du recodage : le témoin, jamais la paire.
    let listees = ecritures_du_recodage(&m, "2025-04-01", "2025-06-30").await;
    assert!(listees.contains(&temoin), "témoin absent : {listees:?}");
    assert!(
        !listees.contains(&entree) && !listees.contains(&inverse),
        "la paire annulée est proposée au recodage : {listees:?}"
    );
}

// ---------------------------------------------------------------------------
// Revue du code d'intégration de la fin de l'Epic 84 (L3) — la paire d'une
// comptabilisation annulée, sous verrou de période : `OWNED_BY_VAT_RETURN`
// l'emporte sur `PERIOD_LOCKED`, au `PATCH` et par élément du lot
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paire_annulee_sous_verrou_de_periode(pool: MySqlPool) {
    let m = monter(&pool).await;
    ecritures_t1(&m).await;
    let (id, v) = deposer_initial(&m.c, 1, false).await;
    let (s, r) = comptabiliser(&m.c, id, json!({ "version": v, "date": "2025-04-01" })).await;
    assert_eq!(s, 200, "{r}");
    let entree = r["entry"]["id"].as_i64().unwrap();
    let (s, b) = annuler(&m.c, id, r["vatReturn"]["version"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{b}");
    let inverse = b["reversalEntry"]["id"].as_i64().unwrap();
    // Le verrou se pose après l'annulation, sur la période des deux écritures.
    sqlx::query("UPDATE companies SET books_locked_through = '2025-06-30' WHERE id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();

    for ecriture in [entree, inverse] {
        let (ve, le) = lignes_de(&m, ecriture).await;
        let ligne = ligne_du_compte(&le, m.decompte);
        let (s, b) = envoyer(
            &m.c,
            reqwest::Method::PATCH,
            &format!("/api/v1/journal-entries/{ecriture}/line-attributes"),
            json!({ "version": ve, "lines": [ { "lineId": ligne, "vat": vat(m.achat, "base", 1) } ] }),
        )
        .await;
        assert_eq!(
            (s, code_erreur(&b)),
            (409, "OWNED_BY_VAT_RETURN"),
            "PATCH sous verrou {ecriture} : {b}"
        );
        assert_eq!(b["error"]["details"]["documentId"], id, "{b}");
        let (s, b) = post(
            &m.c,
            "/api/v1/vat-recoding/apply",
            json!({ "entries": [ { "entryId": ecriture, "version": ve,
                                   "lines": [ { "lineId": ligne, "vatCodeId": m.achat } ] } ] }),
        )
        .await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(b["accepted"], json!([]), "{b}");
        assert_eq!(b["failed"][0]["errorCode"], "OWNED_BY_VAT_RETURN", "{b}");
        assert_eq!(b["failed"][0]["details"]["documentId"], id, "{b}");
    }
}

// ---------------------------------------------------------------------------
// Revue de code P1 (L4) — l'audit ne nomme un compte d'arrondi que s'il y a un
// arrondi
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn audit_sans_arrondi_sans_compte_d_arrondi(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    kesh_db::repositories::company_invoice_settings::get_or_create_default(&pool, cid)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_rounding_account_id = ? WHERE company_id = ?",
    )
    .bind(m.arrondi)
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    ecritures_t1(&m).await;
    let (id, _) = deposer_initial(&m.c, 1, false).await;
    // Sans écart, la proposition ne montre aucun arrondi ; le compte proposé
    // par le réglage était pourtant tracé avant le correctif.
    let p = proposition(&m.c, id).await;
    assert!(p["proposal"]["rounding"].is_null(), "{p}");
    comptabiliser_ok(&m.c, id).await;
    let t = traces(&pool, "vat_return.settled").await;
    assert_eq!(t[0].2["rounding_amount"], "0.00", "{:?}", t[0].2);
    assert!(t[0].2["rounding_account_id"].is_null(), "{:?}", t[0].2);
}

// ---------------------------------------------------------------------------
// Test 25 — TDFN non servi
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn methode_non_servie(pool: MySqlPool) {
    let m = monter(&pool).await;
    ecritures_t1(&m).await;
    let (id, v) = deposer_initial(&m.c, 1, false).await;
    // Forgé en base : le dépôt d'un décompte TDFN n'est pas servi.
    sqlx::query("UPDATE vat_returns SET method = 'net_tax_rate' WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = get(&m.c, &chemin(id)).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_SETTLEMENT_METHOD_NOT_SERVED"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["method"], "net_tax_rate");
    let (s, b) = comptabiliser(&m.c, id, json!({ "version": v })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_SETTLEMENT_METHOD_NOT_SERVED"),
        "{b}"
    );
}
