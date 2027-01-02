//! Story tva4b-4 — le paiement d'un décompte de TVA proposé au rapprochement
//! bancaire, **par HTTP** (T-13 à T-28 de la fiche) : la candidate
//! `vat_liability` de `GET /reconciliation/proposals`, l'acceptation `type:
//! "vat_liability"` de `POST /reconciliation/accept`, l'annulation du
//! rapprochement (`POST …/transactions/{id}/cancel`) et ses vues.
//!
//! Montage : `common::tva` (codes créés par genre, chiffre, catégorie et
//! juridiction), un décompte déposé par l'API, sa référence et son montant
//! confirmés par `PUT …/payment` (tva4b-3), un compte de décompte
//! (`VatSettlement`), un compte bancaire lié à un compte du grand livre, des
//! transactions posées en SQL (état d'un import). Références calculées,
//! montants et dates fictifs. Pré-requis : MariaDB démarré.

mod common;

use std::sync::atomic::{AtomicU64, Ordering};

use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::audit_traces::create_key_via_http;
use common::tva::*;

/// L'année 2025 est terminée, le quatrième trimestre déposable.
const DEPOT: &str = "2026-01-15T10:00:00Z";
/// Une référence RF d'exemple (ISO 11649), et une autre valide.
const RF_A: &str = "RF18539007547034";
const RF_B: &str = "RF661234567";

struct Montage {
    c: Ctx,
    normal: i64,
    /// Le compte de décompte (`VatSettlement`).
    decompte: i64,
    /// Le compte du grand livre de la banque.
    grand_livre: i64,
    banque: i64,
}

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

/// Un compte bancaire de la société, lié au compte du grand livre `ledger`.
async fn compte_bancaire(pool: &MySqlPool, cid: i64, ledger: i64) -> i64 {
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, journal_account_id) \
         VALUES (?, 'Banque fictive', 'CH9300762011623852957', ?)",
    )
    .bind(cid)
    .bind(ledger)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

async fn monter(pool: &MySqlPool) -> Montage {
    let c = setup_a(pool, Some(instant(DEPOT))).await;
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    common::xml_tva::uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let decompte = compte(pool, cid, "2201", "Liability", "VatSettlement").await;
    let grand_livre = compte_libre(pool, cid, "1020", "Asset").await;
    let banque = compte_bancaire(pool, cid, grand_livre).await;
    Montage {
        c,
        normal,
        decompte,
        grand_livre,
        banque,
    }
}

static IMPORTS: AtomicU64 = AtomicU64::new(1);

/// Une transaction `pending` du compte `banque` (état d'un import), à la date
/// de valeur `valeur` ; rend son identifiant.
#[allow(clippy::too_many_arguments)]
async fn transaction_sur(
    pool: &MySqlPool,
    cid: i64,
    user: i64,
    banque: i64,
    montant: &str,
    reference: Option<&str>,
    details: &str,
    valeur: &str,
) -> i64 {
    let hash = format!("{:064x}", IMPORTS.fetch_add(1, Ordering::SeqCst));
    let import_id = sqlx::query(
        "INSERT INTO bank_imports \
         (company_id, bank_account_id, filename, file_hash, source_format, period_from, period_to, imported_by_user_id) \
         VALUES (?, ?, 'test.xml', ?, 'camt053', ?, ?, ?)",
    )
    .bind(cid)
    .bind(banque)
    .bind(hash)
    .bind(valeur)
    .bind(valeur)
    .bind(user)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO bank_transactions \
         (company_id, import_id, bank_account_id, booking_date, value_date, amount, currency, \
          reference, details, counterparty_name, status) \
         VALUES (?, ?, ?, ?, ?, ?, 'CHF', ?, ?, 'Administration fiscale', 'pending')",
    )
    .bind(cid)
    .bind(import_id)
    .bind(banque)
    .bind(valeur)
    .bind(valeur)
    .bind(montant)
    .bind(reference)
    .bind(details)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

async fn transaction(m: &Montage, montant: &str, reference: Option<&str>, details: &str) -> i64 {
    transaction_sur(
        &m.c.pool,
        m.c.seeded.company_id,
        m.c.seeded.admin_user_id,
        m.banque,
        montant,
        reference,
        details,
        "2026-01-20",
    )
    .await
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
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

/// Confirme la référence et le montant (`PUT …/payment`, tva4b-3).
async fn confirmer(c: &Ctx, id: i64, rf: Option<&str>, montant: &str) {
    let v = version(c, id).await;
    let mut corps = json!({ "version": v, "amountDue": montant });
    if let Some(rf) = rf {
        corps["rfReference"] = json!(rf);
    }
    let (s, b) = envoyer(
        c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-returns/{id}/payment"),
        corps,
    )
    .await;
    assert_eq!(s, 200, "confirmation : {b}");
}

async fn detail(c: &Ctx, id: i64) -> Value {
    let (s, b) = get(c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(s, 200, "{b}");
    b
}

async fn version(c: &Ctx, id: i64) -> i64 {
    detail(c, id).await["version"].as_i64().unwrap()
}

/// Le décompte du quatrième trimestre (vente de 1000 + 81), déposé, sa
/// référence `RF_A` et son montant 81.00 confirmés ; rend son identifiant.
async fn decompte_du(m: &Montage) -> i64 {
    saisir(
        &m.c,
        vente(&m.c, "2025-11-03", m.normal, "1000.00", "81.00"),
    )
    .await;
    let (id, _) = deposer(&m.c, 4).await;
    confirmer(&m.c, id, Some(RF_A), "81.00").await;
    id
}

/// Un décompte de remboursement (troisième trimestre, sans référence, montant
/// confirmé de −300.00) ; rend son identifiant.
async fn decompte_remboursement(m: &Montage) -> i64 {
    let (id, _) = deposer(&m.c, 3).await;
    confirmer(&m.c, id, None, "-300.00").await;
    id
}

async fn propositions(m: &Montage) -> Value {
    let (s, b) = get(
        &m.c,
        &format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            m.banque
        ),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    b
}

/// La proposition de la transaction `tx` dans `b`.
fn proposition_de(b: &Value, tx: i64) -> Value {
    b["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["bankTransactionId"] == tx)
        .unwrap_or_else(|| panic!("transaction {tx} absente : {b}"))
        .clone()
}

fn vat(tx: i64, id: i64) -> Value {
    json!({ "type": "vat_liability", "bankTransactionId": tx,
            "target": { "kind": "vat_return", "id": id } })
}

async fn accepter_par(c: &Ctx, jeton: &str, banque: i64, propositions: Value) -> (u16, Value) {
    req(
        c,
        jeton,
        reqwest::Method::POST,
        "/api/v1/reconciliation/accept",
        Some(json!({ "bankAccountId": banque, "proposals": propositions })),
    )
    .await
}

async fn accepter(m: &Montage, propositions: Value) -> Value {
    let (s, b) = accepter_par(&m.c, &m.c.admin, m.banque, propositions).await;
    assert_eq!(s, 200, "{b}");
    b
}

async fn annuler(m: &Montage, tx: i64) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/reconciliation/transactions/{tx}/cancel"),
        json!({}),
    )
    .await
}

async fn paiement(pool: &MySqlPool, id: i64) -> Option<i64> {
    sqlx::query_scalar("SELECT payment_entry_id FROM vat_returns WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn traces(pool: &MySqlPool, action: &str) -> Vec<(String, Option<i64>, i64, Value)> {
    let lignes: Vec<(String, Option<i64>, i64, Vec<u8>)> = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id, entity_id, details_json FROM audit_log \
         WHERE action = ? ORDER BY id",
    )
    .bind(action)
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .into_iter()
        .map(|(t, k, e, d)| (t, k, e, serde_json::from_slice(&d).unwrap()))
        .collect()
}

/// Les clés d'un objet JSON, triées.
fn cles(v: &Value) -> Vec<String> {
    let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
    k.sort();
    k
}

fn trie(v: &[&str]) -> Vec<String> {
    let mut k: Vec<String> = v.iter().map(|s| s.to_string()).collect();
    k.sort();
    k
}

/// Les lignes `(compte, débit, crédit)` d'une écriture, par compte.
async fn lignes(
    pool: &MySqlPool,
    entry: i64,
) -> Vec<(i64, rust_decimal::Decimal, rust_decimal::Decimal)> {
    sqlx::query_as(
        "SELECT account_id, debit, credit FROM journal_entry_lines WHERE entry_id = ? \
         ORDER BY account_id",
    )
    .bind(entry)
    .fetch_all(pool)
    .await
    .unwrap()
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
// T-13 — la proposition
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t13_la_candidate_vat_liability(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let remb = decompte_remboursement(&m).await;
    // Un brouillon et un décompte payé : jamais proposés.
    let (brouillon_id, _) = brouillon(&m.c, 2).await;
    let paiement_tx = transaction(&m, "-81.00", Some("RF18 5390 0754 7034"), "").await;
    let credit = transaction(&m, "300.00", None, "Remboursement TVA").await;
    let b = propositions(&m).await;

    let p = proposition_de(&b, paiement_tx);
    let c0 = &p["candidates"][0];
    assert_eq!(c0["candidateType"], "vat_liability", "{p}");
    assert_eq!(c0["invoiceId"], Value::Null);
    assert_eq!(c0["ruleId"], Value::Null);
    assert!((c0["score"]["total"].as_f64().unwrap() - 1.0).abs() < 1e-9);
    let v = &c0["vatLiability"];
    assert_eq!(v["target"], json!({ "kind": "vat_return", "id": du }));
    assert_eq!(v["direction"], "payment");
    assert_eq!(v["rfReference"], RF_A);
    assert_eq!(v["amountDue"], "81");
    assert_eq!(v["amountGap"], Value::Null);
    assert_eq!(v["referenceMatched"], true);
    assert_eq!(v["vatReturn"]["year"], 2025);
    assert_eq!(v["vatReturn"]["period"], 4);
    assert_eq!(v["vatReturn"]["periodicity"], "quarterly");
    assert_eq!(v["vatReturn"]["kind"], "initial");
    assert_eq!(v["vatReturn"]["revision"], 1);
    assert_eq!(v["vatReturn"]["status"], "filed");
    assert_eq!(v["vatReturn"]["periodStart"], "2025-10-01");
    assert_eq!(v["vatReturn"]["periodEnd"], "2025-12-31");

    let p = proposition_de(&b, credit);
    let c0 = &p["candidates"][0];
    assert_eq!(c0["candidateType"], "vat_liability", "{p}");
    let v = &c0["vatLiability"];
    assert_eq!(v["target"]["id"], remb);
    assert_eq!(v["direction"], "refund");
    assert_eq!(v["rfReference"], Value::Null);
    assert_eq!(v["referenceMatched"], false);
    assert!((c0["score"]["total"].as_f64().unwrap() - 0.40).abs() < 1e-9);

    // Le brouillon n'est proposé nulle part.
    for p in b["proposals"].as_array().unwrap() {
        for c in p["candidates"].as_array().unwrap() {
            assert_ne!(c["vatLiability"]["target"]["id"], brouillon_id, "{c}");
        }
    }
    // Payé : plus proposé.
    let r = accepter(&m, json!([vat(paiement_tx, du)])).await;
    assert_eq!(r["accepted"].as_array().unwrap().len(), 1, "{r}");
    let autre = transaction(&m, "-81.00", Some(RF_A), "").await;
    let b = propositions(&m).await;
    let p = proposition_de(&b, autre);
    assert!(
        !p["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["candidateType"] == "vat_liability"),
        "{p}"
    );
}

/// #2371 — les frais que l'import CSV tire d'un paiement de TVA ne se proposent
/// jamais comme le paiement de la dette, que la référence soit dans le libellé ou
/// dans sa colonne. Sonde : le même débit, au libellé recopié, serait proposé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_frais_d_un_paiement_de_tva_ne_le_reglent_pas(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let profil = kesh_import::CsvProfile {
        bank_name: "Essai".into(),
        filename_pattern: None,
        column_mapping: serde_json::from_value(
            json!({ "date": 0, "amount": 1, "details": 2, "fee": 3, "reference": 4 }),
        )
        .unwrap(),
        date_format: "%Y-%m-%d".into(),
        decimal_separator: '.',
        field_separator: ';',
        encoding: None,
        header_row_count: 1,
        debit_sign: kesh_import::DebitSign::Positive,
    };
    let csv = "Date;Amount;Description;Fee;Reference\n\
               2026-01-20;-81.00;Paiement TVA RF18 5390 0754 7034;1.50;\n\
               2026-01-20;-81.00;Paiement TVA;1.70;RF18539007547034\n";
    let releve = kesh_import::parse_csv(csv.as_bytes(), &profil).unwrap();
    assert_eq!(releve.transactions.len(), 4);
    let mut tx = Vec::new();
    for t in &releve.transactions {
        let montant = t.amount.to_string();
        let id = transaction(&m, &montant, t.reference.as_deref(), &t.details).await;
        sqlx::query("UPDATE bank_transactions SET transaction_id = ? WHERE id = ?")
            .bind(&t.transaction_id)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
        tx.push(id);
    }
    let sonde = transaction(&m, "-1.50", None, "Fee – Paiement TVA RF18 5390 0754 7034").await;
    let b = propositions(&m).await;
    let proposee = |id: i64| {
        b["proposals"].as_array().unwrap().iter().any(|p| {
            p["bankTransactionId"] == id
                && p["candidates"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|c| c["vatLiability"]["target"]["id"] == du)
        })
    };
    assert!(proposee(tx[0]) && proposee(tx[2]), "les paiements : {b}");
    assert!(!proposee(tx[1]) && !proposee(tx[3]), "les frais : {b}");
    assert!(proposee(sonde), "sonde : {b}");
}

/// La candidate `vat_liability` de la transaction `tx` (la première), et le
/// `settlementPending` du détail du décompte qu'elle vise — les deux lectures
/// de la même règle (revue de code P2, M1).
async fn en_attente(m: &Montage, tx: i64, id: i64) -> (Value, Value) {
    let b = propositions(m).await;
    let c0 = proposition_de(&b, tx)["candidates"][0].clone();
    assert_eq!(c0["candidateType"], "vat_liability", "{c0}");
    assert_eq!(c0["vatLiability"]["target"]["id"], id, "{c0}");
    let d = detail(&m.c, id).await;
    assert!(d["settlementPending"].is_boolean(), "{d}");
    (
        c0["vatLiability"]["vatReturn"]["settlementPending"].clone(),
        d["settlementPending"].clone(),
    )
}

/// Story tva4b-6 (revue de code P1 puis P2, Q-0-5, M1) — un décompte déposé
/// **non comptabilisé** reste proposé au paiement, sans refus, et la candidate
/// comme le détail disent que la comptabilisation l'attend
/// (`settlementPending`), ce que les écrans signalent ; la comptabilisation le
/// fait passer à `false`, son annulation à `true`, et l'acceptation passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn q05_un_decompte_non_comptabilise_reste_propose_et_le_dit(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let tx = transaction(&m, "-81.00", Some(RF_A), "").await;

    // Déposé, effectif, montant confirmé, non comptabilisé : proposé, en attente.
    assert_eq!(en_attente(&m, tx, du).await, (json!(true), json!(true)));

    // Comptabilisé (tva4b-1) : plus en attente.
    let (s, p) = get(&m.c, &format!("/api/v1/vat-returns/{du}/settlement")).await;
    assert_eq!(s, 200, "{p}");
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{du}/settlement"),
        json!({ "version": p["version"], "fingerprint": p["proposal"]["fingerprint"] }),
    )
    .await;
    assert_eq!(s, 200, "comptabilisation : {r}");
    assert_eq!(en_attente(&m, tx, du).await, (json!(false), json!(false)));

    // Comptabilisation annulée : de nouveau en attente, toujours proposé, et
    // l'acceptation n'est pas refusée.
    let v = version(&m.c, du).await;
    let (s, r) = envoyer(
        &m.c,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-returns/{du}/settlement"),
        json!({ "version": v }),
    )
    .await;
    assert_eq!(s, 200, "annulation : {r}");
    assert_eq!(en_attente(&m, tx, du).await, (json!(true), json!(true)));
    let r = accepter(&m, json!([vat(tx, du)])).await;
    assert_eq!(r["accepted"].as_array().unwrap().len(), 1, "{r}");
    assert_eq!(r["failed"].as_array().unwrap().len(), 0, "{r}");
}

/// Story tva4b-6 (revue de code P2, M1) — un décompte payable sur lequel
/// *Comptabiliser* serait refusé n'est **pas** dit en attente (aucun avis à
/// l'écran) : rouvert (`VAT_RETURN_NOT_FILED`), remplacé (idem), et de méthode
/// non servie (`VAT_SETTLEMENT_METHOD_NOT_SERVED`, TDFN et forfait jusqu'à
/// l'Epic 86). Il reste proposé dans tous les cas, sans refus (Q-0-5) ; le
/// rectificatif déposé, lui, est en attente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn m1_en_attente_seulement_si_le_geste_est_ouvert(pool: MySqlPool) {
    let m = monter(&pool).await;
    let r1 = decompte_du(&m).await;
    let remb = decompte_remboursement(&m).await;
    let tx = transaction(&m, "-81.00", Some(RF_A), "").await;
    let credit = transaction(&m, "300.00", None, "Remboursement TVA").await;
    assert_eq!(en_attente(&m, tx, r1).await, (json!(true), json!(true)));
    assert_eq!(
        en_attente(&m, credit, remb).await,
        (json!(true), json!(true))
    );

    // Méthode non servie (posée en SQL : le dépôt d'une TDFN n'est pas le
    // sujet) : déposé, non comptabilisé, toujours proposé, mais le geste
    // serait refusé.
    for methode in ["net_tax_rate", "flat_rate"] {
        sqlx::query("UPDATE vat_returns SET method = ? WHERE id = ?")
            .bind(methode)
            .bind(remb)
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(
            en_attente(&m, credit, remb).await,
            (json!(false), json!(false)),
            "{methode}"
        );
    }

    // Rouvert : toujours proposé, plus en attente (le geste serait refusé).
    let v = version(&m.c, r1).await;
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{r1}/reopen"),
        json!({ "version": v, "motif": "Erreur de saisie" }),
    )
    .await;
    assert_eq!(s, 200, "réouverture : {b}");
    assert_eq!(detail(&m.c, r1).await["status"], "reopened");
    assert_eq!(en_attente(&m, tx, r1).await, (json!(false), json!(false)));

    // Remplacé par un rectificatif déposé : toujours proposé (montant confirmé,
    // non payé), plus en attente ; le rectificatif déposé, lui, l'est.
    saisir(&m.c, vente(&m.c, "2025-12-10", m.normal, "500.00", "40.50")).await;
    let v = version(&m.c, r1).await;
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{r1}/corrections"),
        json!({ "version": v }),
    )
    .await;
    assert_eq!(s, 201, "rectificatif : {b}");
    let r2 = b["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{r2}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "dépôt du rectificatif : {b}");
    assert_eq!(detail(&m.c, r1).await["status"], "superseded");
    assert_eq!(en_attente(&m, tx, r1).await, (json!(false), json!(false)));
    assert_eq!(detail(&m.c, r2).await["settlementPending"], true);

    // Aucun refus de l'acceptation pour une version remplacée (Q-0-5).
    let r = accepter(&m, json!([vat(tx, r1)])).await;
    assert_eq!(r["accepted"].as_array().unwrap().len(), 1, "{r}");
}

// ---------------------------------------------------------------------------
// T-14, T-21 — l'acceptation d'un paiement
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t14_accepter_un_paiement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let v_avant = version(&m.c, du).await;
    let tx = transaction(&m, "-81.00", Some(RF_A), "").await;
    let b = accepter(&m, json!([vat(tx, du)])).await;
    assert_eq!(b["failed"], json!([]), "{b}");
    let a = &b["accepted"][0];
    let entry = a["journalEntryId"].as_i64().unwrap();
    assert_eq!(a["invoiceId"], 0);
    assert_eq!(a["supplierInvoiceId"], Value::Null);
    assert!(a.get("warnings").is_none());
    assert_eq!(
        a["vatLiability"],
        json!({ "target": { "kind": "vat_return", "id": du }, "direction": "payment",
                "amountGap": null, "referenceMatched": true })
    );
    // L'écriture : date de valeur, banque au crédit, compte de décompte au
    // débit, montant de la transaction, libellé dans la langue comptable,
    // journal Banque.
    let (date, journal, description): (chrono::NaiveDate, String, String) =
        sqlx::query_as("SELECT entry_date, journal, description FROM journal_entries WHERE id = ?")
            .bind(entry)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(date, d(2026, 1, 20));
    assert_eq!(journal, "Banque");
    assert_eq!(description, "Paiement TVA 01.10.2025 – 31.12.2025");
    let mut attendu = vec![
        (m.grand_livre, dec!(0), dec!(81.00)),
        (m.decompte, dec!(81.00), dec!(0)),
    ];
    attendu.sort();
    assert_eq!(lignes(&pool, entry).await, attendu);
    // Le lien, le paiement, la version.
    let (statut, lie): (String, Option<i64>) =
        sqlx::query_as("SELECT status, matched_entry_id FROM bank_transactions WHERE id = ?")
            .bind(tx)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((statut.as_str(), lie), ("reconciled", Some(entry)));
    assert_eq!(paiement(&pool, du).await, Some(entry));
    assert_eq!(version(&m.c, du).await, v_avant + 1);
    assert_eq!(detail(&m.c, du).await["paymentEntryId"], entry);
    // Les trois traces, sous le même acteur.
    let paid = traces(&pool, "vat_return.paid").await;
    assert_eq!(paid.len(), 1);
    assert_eq!((paid[0].0.as_str(), paid[0].2), ("user", du));
    let d1 = &paid[0].3;
    assert_eq!(
        cles(d1),
        trie(&[
            "bank_transaction_id",
            "bank_account_id",
            "payment_entry_id",
            "direction",
            "transaction_amount",
            "amount_due",
            "amount_gap",
            "rf_reference",
            "reference_matched",
            "score",
        ])
    );
    assert_eq!(d1["bank_transaction_id"], tx);
    assert_eq!(d1["bank_account_id"], m.banque);
    assert_eq!(d1["payment_entry_id"], entry);
    assert_eq!(d1["direction"], "payment");
    assert_eq!(d1["transaction_amount"], "-81.00");
    assert_eq!(d1["amount_due"], "81.00");
    assert_eq!(d1["amount_gap"], Value::Null);
    assert_eq!(d1["rf_reference"], RF_A);
    assert_eq!(d1["reference_matched"], true);
    assert_eq!(d1["score"], 1.0);
    let acc = traces(&pool, "reconciliation.accepted").await;
    assert_eq!(acc.len(), 1);
    let d2 = &acc[0].3;
    assert_eq!(acc[0].0, "user");
    assert_eq!(
        cles(d2),
        trie(&[
            "type",
            "bank_transaction_id",
            "target",
            "journal_entry_id",
            "score",
            "batch_size",
            "transaction_amount",
        ])
    );
    assert_eq!(d2["type"], "vat_liability");
    assert_eq!(d2["target"], json!({ "kind": "vat_return", "id": du }));
    assert_eq!(d2["journal_entry_id"], entry);
    assert_eq!(d2["batch_size"], 1);
    let creees = traces(&pool, "journal_entry.created").await;
    assert!(creees.iter().any(|t| t.2 == entry && t.0 == "user"));
}

/// T-21 — une date de valeur dans une période de TVA **déposée** : acceptée
/// (l'écriture ne porte aucune ligne codée, le gel ne la vise pas).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t21_une_date_dans_une_periode_deposee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let tx = transaction_sur(
        &pool,
        m.c.seeded.company_id,
        m.c.seeded.admin_user_id,
        m.banque,
        "-81.00",
        Some(RF_A),
        "",
        "2025-12-20",
    )
    .await;
    let b = accepter(&m, json!([vat(tx, du)])).await;
    assert_eq!(b["failed"], json!([]), "{b}");
    let entry = b["accepted"][0]["journalEntryId"].as_i64().unwrap();
    let codees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE entry_id = ? AND vat_code_id IS NOT NULL",
    )
    .bind(entry)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(codees, 0);
}

// ---------------------------------------------------------------------------
// T-15, T-16 — remboursement, montant différent
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t15_accepter_un_remboursement_sans_reference(pool: MySqlPool) {
    let m = monter(&pool).await;
    let remb = decompte_remboursement(&m).await;
    let tx = transaction(&m, "300.00", None, "").await;
    let b = accepter(&m, json!([vat(tx, remb)])).await;
    assert_eq!(b["failed"], json!([]), "{b}");
    let a = &b["accepted"][0];
    assert_eq!(a["vatLiability"]["direction"], "refund");
    assert_eq!(a["vatLiability"]["referenceMatched"], false);
    let entry = a["journalEntryId"].as_i64().unwrap();
    let mut attendu = vec![
        (m.grand_livre, dec!(300.00), dec!(0)),
        (m.decompte, dec!(0), dec!(300.00)),
    ];
    attendu.sort();
    assert_eq!(lignes(&pool, entry).await, attendu);
    assert_eq!(paiement(&pool, remb).await, Some(entry));
    let (description,): (String,) =
        sqlx::query_as("SELECT description FROM journal_entries WHERE id = ?")
            .bind(entry)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(description, "Remboursement TVA 01.07.2025 – 30.09.2025");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t16_montant_different_accepte_et_signale(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let tx = transaction(&m, "-85.00", Some(RF_A), "").await;
    let b = accepter(&m, json!([vat(tx, du)])).await;
    let a = &b["accepted"][0];
    assert_eq!(a["vatLiability"]["amountGap"], "4", "{b}");
    assert!((a["score"]["total"].as_f64().unwrap() - 0.60).abs() < 1e-9);
    let entry = a["journalEntryId"].as_i64().unwrap();
    assert!(
        lignes(&pool, entry)
            .await
            .iter()
            .any(|(c, d, _)| *c == m.decompte && *d == dec!(85.00)),
        "l'écriture porte le montant de la transaction"
    );
    let paid = traces(&pool, "vat_return.paid").await;
    assert_eq!(paid[0].3["amount_gap"], "4.00");
}

/// T-16 (suite) — au montant seul : accepté, `referenceMatched: false`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t16_au_montant_seul(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let tx = transaction(&m, "-81.00", None, "").await;
    let b = accepter(&m, json!([vat(tx, du)])).await;
    assert_eq!(
        b["accepted"][0]["vatLiability"]["referenceMatched"], false,
        "{b}"
    );
    assert!((b["accepted"][0]["score"]["total"].as_f64().unwrap() - 0.40).abs() < 1e-9);
}

// ---------------------------------------------------------------------------
// T-17, T-18 — les refus, rien d'écrit
// ---------------------------------------------------------------------------

/// Le nombre de lignes des tables que l'acceptation écrit.
async fn empreinte(pool: &MySqlPool) -> (i64, i64, i64, i64) {
    let n = |sql: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    (
        n("SELECT COUNT(*) FROM journal_entries").await,
        n("SELECT COUNT(*) FROM bank_transactions WHERE status = 'reconciled'").await,
        n("SELECT COUNT(*) FROM vat_returns WHERE payment_entry_id IS NOT NULL").await,
        n("SELECT COUNT(*) FROM audit_log").await,
    )
}

/// Accepte une seule proposition, exige un refus `code` dans `failed[]` en
/// `200`, rien d'écrit ; rend ses `details`.
async fn refus(m: &Montage, proposition: Value, code: &str) -> Value {
    let avant = empreinte(&m.c.pool).await;
    let b = accepter(m, json!([proposition])).await;
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(b["failed"][0]["errorCode"], code, "{b}");
    assert_eq!(empreinte(&m.c.pool).await, avant, "rien d'écrit ({code})");
    b["failed"][0]["details"].clone()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t17_les_refus_par_proposition(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let du = decompte_du(&m).await;
    let remb = decompte_remboursement(&m).await;
    let debit = transaction(&m, "-81.00", Some(RF_A), "").await;
    let credit = transaction(&m, "81.00", Some(RF_A), "").await;
    // Introuvable, et d'une autre société : mêmes `details`.
    assert_eq!(
        refus(&m, vat(debit, 999_999), "VAT_RETURN_NOT_FOUND").await,
        Value::Null
    );
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let autre_retour: i64 = sqlx::query_scalar(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, amount_due, \
         filed_at, filed_by, version, created_at, created_by) \
         SELECT ?, year, period, period_start, period_end, kind, revision, status, method, \
         periodicity, consideration, figures, rounding_5ct, amount_due, filed_at, filed_by, 1, \
         created_at, created_by FROM vat_returns WHERE id = ? RETURNING id",
    )
    .bind(b_id)
    .bind(du)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        refus(&m, vat(debit, autre_retour), "VAT_RETURN_NOT_FOUND").await,
        Value::Null
    );
    // Brouillon.
    let (brouillon_id, _) = brouillon(&m.c, 2).await;
    refus(&m, vat(debit, brouillon_id), "VAT_RETURN_NOT_FILED").await;
    // Sans montant confirmé (le premier trimestre, déposé sans confirmation).
    let (sans, _) = deposer(&m.c, 1).await;
    refus(&m, vat(debit, sans), "VAT_PAYMENT_NOT_CONFIRMED").await;
    // Montant confirmé nul.
    sqlx::query("UPDATE vat_returns SET amount_due = 0 WHERE id = ?")
        .bind(sans)
        .execute(&pool)
        .await
        .unwrap();
    refus(&m, vat(debit, sans), "VAT_RETURN_NOTHING_DUE").await;
    // Le sens.
    let d = refus(&m, vat(credit, du), "RECONCILIATION_TRANSACTION_NOT_DEBIT").await;
    assert_eq!(d["reason"], "credit_transaction");
    refus(
        &m,
        vat(debit, remb),
        "RECONCILIATION_TRANSACTION_NOT_CREDIT",
    )
    .await;
    // Le compte de décompte retiré.
    sqlx::query("UPDATE accounts SET role = NULL WHERE id = ?")
        .bind(m.decompte)
        .execute(&pool)
        .await
        .unwrap();
    refus(&m, vat(debit, du), "VAT_SETTLEMENT_ACCOUNT_MISSING").await;
    sqlx::query("UPDATE accounts SET role = 'VatSettlement' WHERE id = ?")
        .bind(m.decompte)
        .execute(&pool)
        .await
        .unwrap();
    // Le verrou de période au-delà de la date de valeur.
    sqlx::query("UPDATE companies SET books_locked_through = '2026-01-31' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    refus(&m, vat(debit, du), "PERIOD_LOCKED").await;
    sqlx::query("UPDATE companies SET books_locked_through = NULL WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    // Le compte de décompte gelé à la date.
    sqlx::query("UPDATE accounts SET frozen_full_through = '2026-01-31' WHERE id = ?")
        .bind(m.decompte)
        .execute(&pool)
        .await
        .unwrap();
    refus(&m, vat(debit, du), "ACCOUNT_FROZEN").await;
    sqlx::query("UPDATE accounts SET frozen_full_through = NULL WHERE id = ?")
        .bind(m.decompte)
        .execute(&pool)
        .await
        .unwrap();
    // La référence et le montant changés entre la proposition et
    // l'acceptation : la note recalculée est nulle.
    confirmer(&m.c, du, Some(RF_B), "80.00").await;
    let d = refus(&m, vat(debit, du), "VAT_LIABILITY_NO_LONGER_MATCHES").await;
    assert_eq!(
        d,
        json!({ "target": { "kind": "vat_return", "id": du }, "rfReference": RF_B,
                "amountDue": "80" })
    );
    // Payé.
    confirmer(&m.c, du, Some(RF_A), "81.00").await;
    let b = accepter(&m, json!([vat(debit, du)])).await;
    let entry = b["accepted"][0]["journalEntryId"].as_i64().unwrap();
    let autre = transaction(&m, "-81.00", Some(RF_A), "").await;
    let d = refus(&m, vat(autre, du), "VAT_RETURN_PAID").await;
    assert_eq!(d, json!({ "vatReturnId": du, "paymentEntryId": entry }));
}

/// T-18 — l'ordre : un brouillon visé par un débit dans le mauvais sens rend
/// `VAT_RETURN_NOT_FILED` (rang 3 avant 4).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t18_l_eligibilite_avant_le_sens(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (brouillon_id, _) = brouillon(&m.c, 2).await;
    let credit = transaction(&m, "81.00", None, "").await;
    refus(&m, vat(credit, brouillon_id), "VAT_RETURN_NOT_FILED").await;
}

// ---------------------------------------------------------------------------
// T-19, T-20 — un décompte, un paiement
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t19_deux_propositions_du_meme_lot(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let a = transaction(&m, "-81.00", Some(RF_A), "").await;
    let b_tx = transaction(&m, "-81.00", Some(RF_A), "").await;
    // Une règle, pour une troisième proposition du lot.
    let charge = compte_libre(&pool, m.c.seeded.company_id, "6500", "Expense").await;
    let (s, r) = post(
        &m.c,
        "/api/v1/reconciliation/rules",
        json!({ "label": "Frais", "matchType": "counterparty_contains",
                "matchValue": "Frais fictifs", "counterpartyAccountId": charge }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    let rule_id = r["id"].as_i64().unwrap();
    let frais = transaction(&m, "-5.00", None, "").await;
    sqlx::query("UPDATE bank_transactions SET counterparty_name = 'Frais fictifs SA' WHERE id = ?")
        .bind(frais)
        .execute(&pool)
        .await
        .unwrap();
    let b = accepter(
        &m,
        json!([
            vat(a, du),
            vat(b_tx, du),
            { "type": "rule", "bankTransactionId": frais, "ruleId": rule_id,
              "counterpartyAccountId": charge }
        ]),
    )
    .await;
    let acceptees: Vec<i64> = b["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["bankTransactionId"].as_i64().unwrap())
        .collect();
    assert_eq!(acceptees, vec![a, frais], "{b}");
    assert_eq!(b["failed"][0]["bankTransactionId"], b_tx);
    assert_eq!(b["failed"][0]["errorCode"], "VAT_RETURN_PAID");
    assert_eq!(b["failed"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t20_deux_lots_concurrents_sur_deux_comptes(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let du = decompte_du(&m).await;
    let grand_livre_2 = compte_libre(&pool, cid, "1021", "Asset").await;
    let banque_2 = compte_bancaire(&pool, cid, grand_livre_2).await;
    let a = transaction(&m, "-81.00", Some(RF_A), "").await;
    let b_tx = transaction_sur(
        &pool,
        cid,
        m.c.seeded.admin_user_id,
        banque_2,
        "-81.00",
        Some(RF_A),
        "",
        "2026-01-20",
    )
    .await;
    // Le décompte tenu : le premier lot attend sur sa ligne.
    let mut tient = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM vat_returns WHERE id = ? FOR UPDATE")
        .bind(du)
        .fetch_all(&mut *tient)
        .await
        .unwrap();
    let lancer = |banque: i64, tx: i64| {
        let c = m.c.base_url.clone();
        let jeton = m.c.admin.clone();
        let client = m.c.client.clone();
        tokio::spawn(async move {
            let resp = client
                .post(format!("{c}/api/v1/reconciliation/accept"))
                .bearer_auth(jeton)
                .json(&json!({ "bankAccountId": banque, "proposals": [vat(tx, du)] }))
                .send()
                .await
                .unwrap();
            let s = resp.status().as_u16();
            (s, resp.json::<Value>().await.unwrap())
        })
    };
    let premier = lancer(m.banque, a);
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["vat_returns", "LOCK IN SHARE MODE"],
            || premier.is_finished()
        )
        .await,
        "le premier lot attend la ligne du décompte"
    );
    let second = lancer(banque_2, b_tx);
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["companies", "FOR UPDATE"],
            || second.is_finished()
        )
        .await,
        "le second lot attend la sentinelle"
    );
    tient.commit().await.unwrap();
    let (s1, b1) = premier.await.unwrap();
    let (s2, b2) = second.await.unwrap();
    assert_eq!((s1, s2), (200, 200), "{b1} {b2}");
    assert_eq!(b1["accepted"].as_array().unwrap().len(), 1, "{b1}");
    assert_eq!(b2["failed"][0]["errorCode"], "VAT_RETURN_PAID", "{b2}");
    let paiements: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions WHERE status = 'reconciled'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(paiements, 1, "un seul paiement");
}

// ---------------------------------------------------------------------------
// T-31 (c) — le lot mixte prend la sentinelle en tête (revue de code P1, M1)
// ---------------------------------------------------------------------------

/// Un lot porte un éclatement puis une proposition `vat_liability`. Un tiers
/// tient l'exercice ; le lot l'attend (l'éclatement écrit son écriture), puis
/// un vrai geste de décompte (`lock_for_payment_in_tx`, le verrou de
/// l'acceptation d'un paiement) arrive. À la libération, le lot prend
/// l'exercice : sans la sentinelle en tête de lot (code d'avant la revue P1),
/// le geste tiendrait déjà la sentinelle en attendant l'exercice, et la
/// proposition `vat_liability` demanderait la sentinelle en tenant l'exercice
/// — cycle, 1213 (le geste, sans rejeu, échoue). Avec elle, le geste attend la
/// sentinelle : le lot accepte les deux propositions, le geste aboutit après.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t31c_le_lot_mixte_prend_la_sentinelle_en_tete(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let du = decompte_du(&m).await;
    let eclatee = transaction(&m, "-50.00", None, "Frais fictifs").await;
    let payee = transaction(&m, "-81.00", Some(RF_A), "").await;
    let exercice: i64 = sqlx::query_scalar(
        "SELECT id FROM fiscal_years WHERE company_id = ? \
         AND start_date <= '2026-01-20' AND end_date >= '2026-01-20'",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();

    let mut tiers = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(exercice)
        .fetch_all(&mut *tiers)
        .await
        .unwrap();
    let lot = {
        let c = m.c.base_url.clone();
        let jeton = m.c.admin.clone();
        let client = m.c.client.clone();
        let banque = m.banque;
        let charge = m.c.seeded.accounts["4000"];
        tokio::spawn(async move {
            let resp = client
                .post(format!("{c}/api/v1/reconciliation/accept"))
                .bearer_auth(jeton)
                .json(&json!({ "bankAccountId": banque, "proposals": [
                    { "type": "split", "bankTransactionId": eclatee, "splits": [
                        { "counterpartyAccountId": charge, "amount": "30.00",
                          "description": "Frais fictifs A" },
                        { "counterpartyAccountId": charge, "amount": "20.00",
                          "description": "Frais fictifs B" } ] },
                    vat(payee, du),
                ] }))
                .send()
                .await
                .unwrap();
            let s = resp.status().as_u16();
            (s, resp.json::<Value>().await.unwrap())
        })
    };
    if !kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["fiscal_years", "FOR UPDATE"],
        || lot.is_finished(),
    )
    .await
    {
        tiers.rollback().await.unwrap();
        panic!(
            "le lot devait attendre l'exercice ; il a rendu {:?}",
            lot.await.unwrap()
        );
    }
    let geste = {
        let p = pool.clone();
        tokio::spawn(async move {
            let mut tx = p.begin().await.unwrap();
            kesh_db::repositories::vat_returns::lock_for_payment_in_tx(
                &mut tx,
                cid,
                du,
                d(2026, 1, 20),
            )
            .await?;
            tx.commit().await.unwrap();
            Ok::<(), kesh_db::errors::DbError>(())
        })
    };
    assert!(
        kesh_db::test_fixtures::attendre_des_requetes_en_cours(&pool, &["FOR UPDATE"], 2, || {
            lot.is_finished() || geste.is_finished()
        })
        .await,
        "le geste de décompte attend à son tour"
    );
    tiers.commit().await.unwrap();
    let (s, b) = lot.await.unwrap();
    let decompte = geste.await.unwrap();
    assert!(decompte.is_ok(), "⛔ aucun 1213 attendu : {decompte:?}");
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 2, "{b}");
    assert_eq!(b["failed"].as_array().unwrap().len(), 0, "{b}");
    assert!(paiement(&pool, du).await.is_some(), "le décompte est payé");
}

// ---------------------------------------------------------------------------
// T-22, T-23 — l'annulation
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t22_t23_annuler_le_rapprochement_du_paiement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let tx = transaction(&m, "-81.00", Some(RF_A), "").await;
    let b = accepter(&m, json!([vat(tx, du)])).await;
    let entry = b["accepted"][0]["journalEntryId"].as_i64().unwrap();
    let v_paye = version(&m.c, du).await;
    let historique_avant: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vat_return_settlement_cancellations")
            .fetch_one(&pool)
            .await
            .unwrap();
    // La vue avant l'annulation.
    let (s, vue) = get(&m.c, &format!("/api/v1/reconciliation/transactions/{tx}")).await;
    assert_eq!(s, 200, "{vue}");
    assert_eq!(vue["kind"], "vat_liability");
    assert_eq!(vue["cancellable"], true);
    let attendu = json!({
        "target": { "kind": "vat_return", "id": du },
        "direction": "payment",
        "vatReturn": { "year": 2025, "period": 4, "periodicity": "quarterly",
                       "kind": "initial", "revision": 1 },
        // Story 87-5a : le champ frère de l'acompte, `null` pour un décompte.
        "vatInstalment": null
    });
    assert_eq!(vue["vatLiability"], attendu);
    // L'annulation.
    let (s, r) = annuler(&m, tx).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["kind"], "vat_liability");
    assert_eq!(r["vatLiability"], attendu);
    let inverse = r["reversalJournalEntryId"].as_i64().unwrap();
    assert_eq!(paiement(&pool, du).await, None);
    assert_eq!(version(&m.c, du).await, v_paye + 1);
    assert_eq!(detail(&m.c, du).await["paymentEntryId"], Value::Null);
    let annulees = traces(&pool, "vat_return.payment_cancelled").await;
    assert_eq!(annulees.len(), 1);
    assert_eq!(annulees[0].2, du);
    assert_eq!(
        cles(&annulees[0].3),
        trie(&[
            "bank_transaction_id",
            "payment_entry_id",
            "reversal_journal_entry_id"
        ])
    );
    assert_eq!(annulees[0].3["bank_transaction_id"], tx);
    assert_eq!(annulees[0].3["payment_entry_id"], entry);
    assert_eq!(annulees[0].3["reversal_journal_entry_id"], inverse);
    let rc = traces(&pool, "reconciliation.cancelled").await;
    assert_eq!(rc.len(), 1);
    let d = &rc[0].3;
    assert_eq!(d["kind"], "vat_liability");
    assert_eq!(d["matchedEntryId"], entry);
    assert_eq!(d["reversalJournalEntryId"], inverse);
    assert_eq!(
        d["vatLiabilityTarget"],
        json!({ "kind": "vat_return", "id": du })
    );
    let historique_apres: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vat_return_settlement_cancellations")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(historique_apres, historique_avant, "C-0-11");
    // T-23 — la transaction revient en proposition, et s'accepte de nouveau.
    let b = propositions(&m).await;
    let p = proposition_de(&b, tx);
    assert_eq!(p["candidates"][0]["candidateType"], "vat_liability", "{p}");
    let b = accepter(&m, json!([vat(tx, du)])).await;
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t22_une_ecriture_propre_ordinaire_garde_son_genre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let charge = compte_libre(&pool, m.c.seeded.company_id, "6500", "Expense").await;
    let tx = transaction(&m, "-20.00", None, "").await;
    let (s, b) = post(
        &m.c,
        "/api/v1/reconciliation/manual",
        json!({ "bankAccountId": m.banque, "bankTransactionId": tx,
                "counterpartyAccountId": charge, "description": "Frais" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (_, vue) = get(&m.c, &format!("/api/v1/reconciliation/transactions/{tx}")).await;
    assert_eq!(vue["kind"], "entry");
    assert_eq!(vue["vatLiability"], Value::Null);
    let (s, r) = annuler(&m, tx).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["kind"], "entry");
    assert_eq!(r["vatLiability"], Value::Null);
    let rc = traces(&pool, "reconciliation.cancelled").await;
    assert_eq!(rc[0].3["vatLiabilityTarget"], Value::Null);
    assert!(
        traces(&pool, "vat_return.payment_cancelled")
            .await
            .is_empty()
    );
}

// ---------------------------------------------------------------------------
// T-24 — deux sociétés
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t24_deux_societes(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let admin_b = un_utilisateur(&pool, b_id, "admin-b", Role::Admin).await;
    let jwt_b = forge_jwt(admin_b, "Admin", b_id);
    let ledger_b = compte_libre(&pool, b_id, "1020", "Asset").await;
    let banque_b = compte_bancaire(&pool, b_id, ledger_b).await;
    let tx_b = transaction_sur(
        &pool,
        b_id,
        admin_b,
        banque_b,
        "-81.00",
        Some(RF_A),
        "",
        "2026-01-20",
    )
    .await;
    let (s, b) = req(
        &m.c,
        &jwt_b,
        reqwest::Method::GET,
        &format!("/api/v1/reconciliation/proposals?bankAccountId={banque_b}"),
        None,
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let p = proposition_de(&b, tx_b);
    assert!(
        !p["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["candidateType"] == "vat_liability"),
        "{p}"
    );
    let (s, r) = accepter_par(&m.c, &jwt_b, banque_b, json!([vat(tx_b, du)])).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["failed"][0]["errorCode"], "VAT_RETURN_NOT_FOUND");
    assert_eq!(r["failed"][0]["details"], Value::Null);
    assert_eq!(paiement(&pool, du).await, None);
}

// ---------------------------------------------------------------------------
// T-25 — clés d'API et rôles
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t25_cle_d_api_et_lecteur(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let du = decompte_du(&m).await;
    let tx = transaction(&m, "-81.00", Some(RF_A), "").await;
    let lecteur = un_utilisateur(&pool, cid, "lecteur", Role::Consultation).await;
    let jwt_l = forge_jwt(lecteur, "Consultation", cid);
    let (s, _) = accepter_par(&m.c, &jwt_l, m.banque, json!([vat(tx, du)])).await;
    assert_eq!(s, 403);
    let (cle, secret) = create_key_via_http(
        &m.c.client,
        &m.c.base_url,
        &m.c.admin,
        "Ecriture",
        "read-write",
    )
    .await;
    let (s, b) = accepter_par(&m.c, &secret, m.banque, json!([vat(tx, du)])).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    let (s, r) = req(
        &m.c,
        &secret,
        reqwest::Method::POST,
        &format!("/api/v1/reconciliation/transactions/{tx}/cancel"),
        Some(json!({})),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    for action in [
        "vat_return.paid",
        "reconciliation.accepted",
        "vat_return.payment_cancelled",
        "reconciliation.cancelled",
    ] {
        let t = traces(&pool, action).await;
        assert_eq!(t.len(), 1, "{action}");
        assert_eq!(
            (t[0].0.as_str(), t[0].1),
            ("api_key", Some(cle)),
            "{action}"
        );
    }
}

// ---------------------------------------------------------------------------
// T-26, T-27 — le décompte payé gelé, l'annulation refusée
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t26_un_decompte_paye_est_gele_jusqu_a_l_annulation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    // Comptabilisé (tva4b-1), puis payé.
    let (s, p) = get(&m.c, &format!("/api/v1/vat-returns/{du}/settlement")).await;
    assert_eq!(s, 200, "{p}");
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{du}/settlement"),
        json!({ "version": p["version"], "fingerprint": p["proposal"]["fingerprint"] }),
    )
    .await;
    assert_eq!(s, 200, "comptabilisation : {b}");
    let tx = transaction(&m, "-81.00", Some(RF_A), "").await;
    accepter(&m, json!([vat(tx, du)])).await;
    let v = version(&m.c, du).await;
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-returns/{du}/payment"),
        json!({ "version": v, "amountDue": "80.00", "rfReference": RF_A }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_PAID"), "{b}");
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-returns/{du}/settlement"),
        json!({ "version": v }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_SETTLEMENT_PAID"), "{b}");
    // Après l'annulation du rapprochement, les deux redeviennent possibles.
    let (s, r) = annuler(&m, tx).await;
    assert_eq!(s, 200, "{r}");
    confirmer(&m.c, du, Some(RF_A), "80.00").await;
    let v = version(&m.c, du).await;
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-returns/{du}/settlement"),
        json!({ "version": v }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t27_l_annulation_refusee_n_ecrit_rien(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let tx = transaction(&m, "-81.00", Some(RF_A), "").await;
    let b = accepter(&m, json!([vat(tx, du)])).await;
    let entry = b["accepted"][0]["journalEntryId"].as_i64().unwrap();
    sqlx::query("UPDATE companies SET books_locked_through = '2026-01-31' WHERE id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let traces_avant = nombre_de_traces(&pool).await;
    let (s, r) = annuler(&m, tx).await;
    assert_eq!((s, code_erreur(&r)), (400, "PERIOD_LOCKED"), "{r}");
    assert_eq!(
        paiement(&pool, du).await,
        Some(entry),
        "le paiement reste posé"
    );
    assert_eq!(nombre_de_traces(&pool).await, traces_avant, "aucune trace");
}

// ---------------------------------------------------------------------------
// T-28 — le corps
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t28_le_corps(pool: MySqlPool) {
    let m = monter(&pool).await;
    let tx = transaction(&m, "-81.00", Some(RF_A), "").await;
    let (s, b) = accepter_par(
        &m.c,
        &m.c.admin,
        m.banque,
        // Story 87-5a : `vat_instalment` est devenue une sorte connue ; une
        // sorte inconnue reste un corps invalide.
        json!([{ "type": "vat_liability", "bankTransactionId": tx,
                 "target": { "kind": "vat_bogus", "id": 3 } }]),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    let (s, b) = accepter_par(&m.c, &m.c.admin, m.banque, json!([vat(tx, 0)])).await;
    assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("target.id doit être strictement positif (type='vat_liability')"),
        "{b}"
    );
    let (s, b) = accepter_par(
        &m.c,
        &m.c.admin,
        m.banque,
        json!([{ "type": "bogus", "bankTransactionId": tx }]),
    )
    .await;
    assert_eq!(s, 400, "{b}");
    assert!(
        b["error"]["message"].as_str().unwrap().contains(
            "[\"invoice\", \"split\", \"rule\", \"supplier_invoice\", \"invoice_group\", \"supplier_invoice_group\", \"vat_liability\"]"
        ),
        "{b}"
    );
}

/// Story 108-1 (#936, AC2) — une panne de base du paiement d'une dette de TVA
/// (fonction `database_error` de `reconciliation_vat.rs`, étape (9) : le
/// rapprochement de la transaction) ne recopie pas son texte dans la réponse :
/// `DATABASE_ERROR`, `details.message` fixe ; la règle du même lot passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_panne_de_base_n_est_pas_recopiee_dans_la_reponse(pool: MySqlPool) {
    use common::panne_de_base;
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let a = transaction(&m, "-81.00", Some(RF_A), "").await;
    let charge = compte_libre(&pool, m.c.seeded.company_id, "6500", "Expense").await;
    let (s, r) = post(
        &m.c,
        "/api/v1/reconciliation/rules",
        json!({ "label": "Frais", "matchType": "counterparty_contains",
                "matchValue": "Frais fictifs", "counterpartyAccountId": charge }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    let rule_id = r["id"].as_i64().unwrap();
    let frais = transaction(&m, "-5.00", None, "").await;
    sqlx::query("UPDATE bank_transactions SET counterparty_name = 'Frais fictifs SA' WHERE id = ?")
        .bind(frais)
        .execute(&pool)
        .await
        .unwrap();
    panne_de_base::poser_sur_transaction(&pool, a).await;
    let b = accepter(
        &m,
        json!([
            vat(a, du),
            { "type": "rule", "bankTransactionId": frais, "ruleId": rule_id,
              "counterpartyAccountId": charge }
        ]),
    )
    .await;
    panne_de_base::retirer(&pool).await;
    let b = panne_de_base::assert_panne_sans_fuite(&b.to_string(), panne_de_base::TEMOIN, a);
    assert_eq!(b["failed"].as_array().unwrap().len(), 1, "{b}");
    let acceptees: Vec<i64> = b["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["bankTransactionId"].as_i64().unwrap())
        .collect();
    assert_eq!(acceptees, vec![frais], "{b}");
    assert_eq!(paiement(&pool, du).await, None, "rien de payé");
}

// ---------------------------------------------------------------------------
// #2370 — « déjà comptabilisée » se revérifie à l'acceptation, septième type
// (fiche `fix-2370-deja-comptabilisee.md`)
// ---------------------------------------------------------------------------

/// AC-1, AC-3 — le paiement de la TVA déjà saisi au journal : l'acceptation est
/// refusée, rien d'écrit ; la liste du refus, renvoyée, l'accepte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2370_ac1_un_paiement_de_tva_deja_saisi(pool: MySqlPool) {
    let m = monter(&pool).await;
    let du = decompte_du(&m).await;
    let tx = transaction(&m, "-81.00", Some(RF_A), "").await;
    let deja = proposition_de(&propositions(&m).await, tx)["alreadyBooked"].clone();
    assert_eq!(deja["entryCount"], 0, "rien à la lecture : {deja}");
    let (s, b) = post(
        &m.c,
        "/api/v1/journal-entries",
        json!({
            "entryDate": "2026-01-19",
            "journal": "Banque",
            "description": "Paiement TVA",
            "lines": [
                { "accountId": m.decompte, "debit": "81.00", "credit": "0" },
                { "accountId": m.grand_livre, "debit": "0", "credit": "81.00" },
            ],
        }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let semblable = b["id"].as_i64().unwrap();
    let avant = empreinte(&pool).await;
    let b = accepter(&m, json!([vat(tx, du)])).await;
    assert_eq!(empreinte(&pool).await, avant, "rien d'écrit : {b}");
    assert_eq!(paiement(&pool, du).await, None, "rien de payé");
    assert_eq!(
        b["failed"],
        json!([{ "bankTransactionId": tx,
                 "errorCode": "RECONCILIATION_POSSIBLY_ALREADY_BOOKED",
                 "details": { "journalEntryIds": [semblable] } }])
    );
    let mut confirmee = vat(tx, du);
    confirmee["acknowledgedEntryIds"] = json!([semblable]);
    let b = accepter(&m, json!([confirmee])).await;
    assert_eq!(b["failed"], json!([]), "{b}");
    assert!(paiement(&pool, du).await.is_some());
}
