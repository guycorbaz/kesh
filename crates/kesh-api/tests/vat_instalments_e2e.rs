//! Story 87-5a — les acomptes du décompte annuel, **par HTTP** (T-20 à T-29 de
//! la fiche) : `GET|POST /api/v1/vat-instalments`, `PUT|DELETE
//! /api/v1/vat-instalments/{id}`, la cible `vat_instalment` du rapprochement
//! (proposition, acceptation, annulation), le reste à payer servi par le
//! détail, la liste et la proposition d'un décompte annuel, l'avertissement de
//! révocation et l'échéancier.
//!
//! Montage : `common::tva` (codes créés par genre, chiffre et juridiction —
//! aucun nom du jeu suisse), une horloge arrêtée au 1.6.2027, l'année 2026 au
//! décompte annuel, méthode effective. Montants choisis pour un impôt exact au
//! taux normal de fixture (8,1 % : base 150 000, impôt 12 150) ; références
//! ISO 11649 d'exemple. Pré-requis : MariaDB démarré.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::audit_traces::create_key_via_http;
use common::horloge::HorlogeReglable;
use common::tva::*;

/// Le jour du serveur : l'année 2026 est terminée, son échéance de paiement
/// (28.2.2027, le dernier jour de février) passée.
const AUJOURD_HUI: &str = "2027-06-01T08:00:00Z";
const RF_A: &str = "RF18539007547034";

struct Montage {
    c: Ctx,
    normal: i64,
    decompte: i64,
    grand_livre: i64,
    banque: i64,
}

fn annuelle(year: i32) -> Annee {
    (
        year,
        VatMethod::Effective,
        VatPeriodicity::Yearly,
        VatConsideration::Agreed,
    )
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

async fn monter_avec(pool: &MySqlPool, annees: &[Annee]) -> Montage {
    let horloge = HorlogeReglable::arretee_sur(instant(AUJOURD_HUI));
    let state = etat_avec_horloge(pool, Arc::new(horloge));
    let c = setup_sur(pool, state).await;
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), annees).await;
    common::xml_tva::uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let decompte = compte(pool, cid, "2201", "Liability", "VatSettlement").await;
    let grand_livre = compte_libre(pool, cid, "1020", "Asset").await;
    let banque = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, journal_account_id) \
         VALUES (?, 'Banque fictive', 'CH9300762011623852957', ?)",
    )
    .bind(cid)
    .bind(grand_livre)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    Montage {
        c,
        normal,
        decompte,
        grand_livre,
        banque,
    }
}

async fn monter(pool: &MySqlPool) -> Montage {
    monter_avec(pool, &[annuelle(2026)]).await
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

async fn put(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::PUT, chemin, corps).await
}

async fn supprimer(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::DELETE, chemin, corps).await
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

/// Un acompte de 2026 créé par l'API ; rend son corps.
async fn acompte(c: &Ctx, sequence: i64, due: &str, montant: &str, rf: Option<&str>) -> Value {
    let mut corps =
        json!({ "year": 2026, "sequence": sequence, "dueDate": due, "amount": montant });
    if let Some(rf) = rf {
        corps["rfReference"] = json!(rf);
    }
    let (s, b) = post(c, "/api/v1/vat-instalments", corps).await;
    assert_eq!(s, 201, "création : {b}");
    b
}

async fn acomptes(c: &Ctx, year: i32) -> Value {
    let (s, b) = get(c, &format!("/api/v1/vat-instalments?year={year}")).await;
    assert_eq!(s, 200, "{b}");
    b
}

/// Le décompte annuel 2026 créé puis déposé ; rend `(id, version)`.
async fn deposer(c: &Ctx) -> (i64, i64) {
    let (s, b) = post(
        c,
        "/api/v1/vat-returns",
        json!({ "year": 2026, "period": 1 }),
    )
    .await;
    assert_eq!(s, 201, "création : {b}");
    let (id, v) = (b["id"].as_i64().unwrap(), b["version"].as_i64().unwrap());
    let (s, b) = post(
        c,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": v, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "dépôt : {b}");
    (id, b["vatReturn"]["version"].as_i64().unwrap())
}

async fn detail(c: &Ctx, id: i64) -> Value {
    let (s, b) = get(c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(s, 200, "{b}");
    b
}

static ECRITURES: AtomicU64 = AtomicU64::new(9_100);

/// Le paiement d'un acompte posé en SQL (état forgé : une écriture de
/// fixture, `payment_entry_id` posé comme le pose `mark_paid_in_tx`).
async fn marquer_paye(c: &Ctx, id: i64) {
    let numero = ECRITURES.fetch_add(1, Ordering::SeqCst) as i64;
    let e: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, '2027-01-20', 'Banque', 'Acompte fictif') \
         RETURNING id",
    )
    .bind(c.seeded.company_id)
    .bind(c.seeded.fiscal_year_id)
    .bind(numero)
    .fetch_one(&c.pool)
    .await
    .unwrap();
    // L'écriture porte ses deux lignes au montant de l'acompte : le total payé
    // est celui des écritures (C-0-26).
    let montant: Decimal = sqlx::query_scalar("SELECT amount FROM vat_instalments WHERE id = ?")
        .bind(id)
        .fetch_one(&c.pool)
        .await
        .unwrap();
    for (ordre, compte, debit, credit) in [
        (1, c.tva_due, montant, Decimal::ZERO),
        (2, c.impot_prealable, Decimal::ZERO, montant),
    ] {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(e)
        .bind(compte)
        .bind(ordre)
        .bind(debit)
        .bind(credit)
        .execute(&c.pool)
        .await
        .unwrap();
    }
    sqlx::query(
        "UPDATE vat_instalments SET payment_entry_id = ?, version = version + 1 WHERE id = ?",
    )
    .bind(e)
    .bind(id)
    .execute(&c.pool)
    .await
    .unwrap();
}

static IMPORTS: AtomicU64 = AtomicU64::new(1);

/// Une transaction `pending` du compte de la banque au 20.1.2027.
async fn transaction(m: &Montage, montant: &str, reference: Option<&str>) -> i64 {
    let cid = m.c.seeded.company_id;
    let hash = format!("{:064x}", IMPORTS.fetch_add(1, Ordering::SeqCst) + 7_000);
    let import_id = sqlx::query(
        "INSERT INTO bank_imports \
         (company_id, bank_account_id, filename, file_hash, source_format, period_from, period_to, imported_by_user_id) \
         VALUES (?, ?, 'test.xml', ?, 'camt053', '2027-01-20', '2027-01-20', ?)",
    )
    .bind(cid)
    .bind(m.banque)
    .bind(hash)
    .bind(m.c.seeded.admin_user_id)
    .execute(&m.c.pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO bank_transactions \
         (company_id, import_id, bank_account_id, booking_date, value_date, amount, currency, \
          reference, details, counterparty_name, status) \
         VALUES (?, ?, ?, '2027-01-20', '2027-01-20', ?, 'CHF', ?, '', 'Administration fiscale', \
         'pending')",
    )
    .bind(cid)
    .bind(import_id)
    .bind(m.banque)
    .bind(montant)
    .bind(reference)
    .execute(&m.c.pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

fn inst(tx: i64, id: i64) -> Value {
    json!({ "type": "vat_liability", "bankTransactionId": tx,
            "target": { "kind": "vat_instalment", "id": id } })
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

fn cles(v: &Value) -> Vec<String> {
    let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
    k.sort();
    k
}

/// Aucune clé `camelCase` dans les `details` (récursivement) : C-5a-17.
fn sans_camel_case(v: &Value) {
    if let Some(o) = v.as_object() {
        for (k, x) in o {
            assert!(
                !k.chars().any(|c| c.is_ascii_uppercase()),
                "clé camelCase « {k} » : {v}"
            );
            sans_camel_case(x);
        }
    }
}

fn codes_des(notices: &Value) -> Vec<String> {
    notices
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["code"].as_str().unwrap().to_string())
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
// T-20 — la saisie
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t20_saisie_et_refus(pool: MySqlPool) {
    let m = monter(&pool).await;
    let c = &m.c;
    let (s, b) = post(
        c,
        "/api/v1/vat-instalments",
        json!({ "year": 2026, "sequence": 1, "dueDate": "2026-05-30", "amount": "1500.00",
                "rfReference": "rf18 5390 0754 7034", "note": "  Facture de l’AFC  " }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    assert_eq!(b["rfReference"], RF_A, "forme normalisée");
    assert_eq!(b["note"], "Facture de l’AFC");
    assert_eq!(b["amount"], "1500.00");
    assert_eq!(b["paymentEntryId"], Value::Null);
    assert_eq!(b["version"], 0);
    assert_eq!(b["status"], "overdue", "échéance passée, non payé");
    assert_eq!(b["interestFrom"], "2026-05-31");
    assert_eq!(b["notices"], json!([]));
    // La trace, clés en `snake_case`.
    let t = traces(&pool, "vat_instalment.created").await;
    assert_eq!(t.len(), 1);
    assert_eq!((t[0].0.as_str(), t[0].2), ("user", id));
    assert_eq!(
        cles(&t[0].3),
        [
            "amount",
            "due_date",
            "note",
            "notices",
            "rf_reference",
            "sequence",
            "year"
        ]
    );
    assert_eq!(t[0].3["amount"], "1500.00");
    assert_eq!(t[0].3["notices"], json!([]));

    // Notices, jamais un refus : échéance et minimum.
    let b = acompte(c, 2, "2026-08-31", "100.00", None).await;
    assert_eq!(
        codes_des(&b["notices"]),
        [
            "VAT_INSTALMENT_DUE_DATE_UNEXPECTED",
            "VAT_INSTALMENT_BELOW_MINIMUM"
        ]
    );
    assert!(
        b["notices"][0]["message"]
            .as_str()
            .unwrap()
            .contains("31.08.2026"),
        "{b}"
    );

    // Les refus.
    for montant in ["0", "-1", "1.234", "abc"] {
        let (s, b) = post(
            c,
            "/api/v1/vat-instalments",
            json!({ "year": 2026, "sequence": 3, "dueDate": "2026-11-30", "amount": montant }),
        )
        .await;
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "VALIDATION_ERROR"),
            "{montant} : {b}"
        );
    }
    let (s, b) = post(
        c,
        "/api/v1/vat-instalments",
        json!({ "year": 2026, "sequence": 3, "dueDate": "2026-11-30", "amount": "1",
                "rfReference": "RF00 1234" }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_RF_REFERENCE_INVALID"),
        "{b}"
    );
    let (s, b) = post(
        c,
        "/api/v1/vat-instalments",
        json!({ "year": 2026, "sequence": 1, "dueDate": "2026-05-30", "amount": "1" }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_INSTALMENT_SEQUENCE_TAKEN"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "year": 2026, "sequence": 1, "existingId": id })
    );
    for corps in [
        json!({ "year": 2026, "sequence": 3, "dueDate": "2026-11-30", "amount": "1", "foo": 1 }),
        json!({ "year": 2026, "sequence": 4, "dueDate": "2026-11-30", "amount": "1" }),
        json!({ "year": 2026, "sequence": 3, "dueDate": "0999-11-30", "amount": "1" }),
        json!({ "year": 999, "sequence": 3, "dueDate": "2026-11-30", "amount": "1" }),
        json!({ "year": 2026, "sequence": 3, "dueDate": "2026-11-30", "amount": "1",
                "note": "x".repeat(501) }),
    ] {
        let (s, b) = post(c, "/api/v1/vat-instalments", corps.clone()).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "VALIDATION_ERROR"),
            "{corps} : {b}"
        );
    }
}

// ---------------------------------------------------------------------------
// T-21 — modification et suppression
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t21_modification_et_suppression(pool: MySqlPool) {
    let m = monter(&pool).await;
    let c = &m.c;
    let a = acompte(c, 1, "2026-05-30", "1500.00", Some(RF_A)).await;
    let id = a["id"].as_i64().unwrap();
    let chemin = format!("/api/v1/vat-instalments/{id}");
    let corps = |v: &Value| json!({ "version": v, "dueDate": "2026-05-30", "amount": "1500.00" });

    let (s, b) = put(
        c,
        &chemin,
        json!({ "version": 7, "dueDate": "2026-05-30", "amount": "1" }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{b}"
    );
    let (s, b) = put(c, "/api/v1/vat-instalments/999999", corps(&json!(0))).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (404, "VAT_INSTALMENT_NOT_FOUND"),
        "{b}"
    );
    assert_eq!(b["error"]["details"], json!({ "vatInstalmentId": 999999 }));

    // Valeurs identiques : 200, ni trace ni version.
    let avant = nombre_de_traces(&pool).await;
    let (s, b) = put(c, &chemin, corps(&a["version"])).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["version"], a["version"]);
    assert_eq!(b["rfReference"], RF_A, "absent : inchangée");
    assert_eq!(nombre_de_traces(&pool).await, avant);

    // La note seule : la référence absente est gardée.
    let mut x = corps(&a["version"]);
    x["note"] = json!("Rappel");
    let (s, b) = put(c, &chemin, x).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["rfReference"], RF_A);
    assert_eq!(b["note"], "Rappel");
    assert_eq!(b["version"], 1);
    let t = traces(&pool, "vat_instalment.updated").await;
    assert_eq!(t.len(), 1);
    assert_eq!(cles(&t[0].3), ["new", "notices", "previous"]);
    sans_camel_case(&t[0].3);

    // `null` et chaîne vide effacent.
    let mut x = corps(&b["version"]);
    x["rfReference"] = Value::Null;
    x["note"] = json!("");
    let (s, b) = put(c, &chemin, x).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        (b["rfReference"].clone(), b["note"].clone()),
        (Value::Null, Value::Null)
    );
    let mut x = corps(&b["version"]);
    x["rfReference"] = json!("   ");
    let (s, b) = put(c, &chemin, x).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["version"], 2, "blanche = null, déjà nulle : rien d'écrit");

    // Revue de code P1, L-4 : `rfReference: ""` sur une référence **posée** et
    // `note: null` sur une note **posée** effacent l'une et l'autre.
    let mut x = corps(&b["version"]);
    x["rfReference"] = json!(RF_A);
    x["note"] = json!("Rappel");
    let (s, b) = put(c, &chemin, x).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        (b["rfReference"].as_str(), b["version"].as_i64()),
        (Some(RF_A), Some(3))
    );
    let mut x = corps(&b["version"]);
    x["rfReference"] = json!("");
    x["note"] = Value::Null;
    let (s, b) = put(c, &chemin, x).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        (
            b["rfReference"].clone(),
            b["note"].clone(),
            b["version"].clone()
        ),
        (Value::Null, Value::Null, json!(4))
    );

    // Un acompte **payé** sans référence : `rfReference: null` et les mêmes
    // échéance et montant ne changent rien — `200`, ni trace ni version (L-4).
    let paye_id = acompte(c, 2, "2026-08-30", "1500.00", None).await["id"]
        .as_i64()
        .unwrap();
    marquer_paye(c, paye_id).await;
    let avant = nombre_de_traces(&pool).await;
    let (s, r) = put(
        c,
        &format!("/api/v1/vat-instalments/{paye_id}"),
        json!({ "version": 1, "dueDate": "2026-08-30", "amount": "1500.00",
                "rfReference": null }),
    )
    .await;
    assert_eq!((s, r["version"].as_i64()), (200, Some(1)), "{r}");
    assert_eq!(nombre_de_traces(&pool).await, avant);

    // Suppression.
    let (s, b) = supprimer(c, &chemin, json!({ "version": 9 })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{b}"
    );
    let (s, _) = supprimer(c, &chemin, json!({ "version": 4 })).await;
    assert_eq!(s, 204);
    let t = traces(&pool, "vat_instalment.deleted").await;
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].2, id);
    sans_camel_case(&t[0].3);
    let (s, b) = supprimer(c, &chemin, json!({ "version": 4 })).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (404, "VAT_INSTALMENT_NOT_FOUND"),
        "{b}"
    );
}

// ---------------------------------------------------------------------------
// T-22 à T-25 — le paiement par le rapprochement
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t22_a_t25_paiement_par_le_rapprochement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let c = &m.c;
    let a = acompte(c, 1, "2026-05-30", "3000.00", Some(RF_A)).await;
    let id = a["id"].as_i64().unwrap();
    let tx = transaction(&m, "-3000.00", Some("RF18 5390 0754 7034")).await;
    let credit = transaction(&m, "3000.00", None).await;

    // T-23 — la proposition.
    let (s, b) = get(
        c,
        &format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            m.banque
        ),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let de = |t: i64| {
        b["proposals"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["bankTransactionId"] == t)
            .cloned()
            .unwrap_or_else(|| json!({ "candidates": [] }))
    };
    let p = de(tx);
    let c0 = &p["candidates"][0];
    assert_eq!(c0["candidateType"], "vat_liability", "{p}");
    assert!((c0["score"]["total"].as_f64().unwrap() - 1.0).abs() < 1e-9);
    let v = &c0["vatLiability"];
    assert_eq!(v["target"], json!({ "kind": "vat_instalment", "id": id }));
    assert_eq!(v["direction"], "payment");
    assert_eq!(v["vatReturn"], Value::Null);
    // Revue P1, M-1 : montant égal, aucune notice d'écart (champ omis).
    assert_eq!(v["notices"], Value::Null, "{v}");
    assert_eq!(
        v["vatInstalment"],
        json!({ "year": 2026, "sequence": 1, "dueDate": "2026-05-30" })
    );
    assert!(
        !de(credit)["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["candidateType"] == "vat_liability"),
        "un crédit ne paie pas un acompte"
    );

    // T-22, T-25 — l'acceptation, la seconde proposition du lot refusée, une
    // cible d'une autre société introuvable.
    let tx2 = transaction(&m, "-3000.00", Some(RF_A)).await;
    let tx3 = transaction(&m, "-3000.00", Some(RF_A)).await;
    let (s, r) = accepter_par(
        c,
        &c.admin,
        m.banque,
        json!([inst(tx, id), inst(tx2, id), inst(tx3, 999_999)]),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["accepted"].as_array().unwrap().len(), 1, "{r}");
    let entry = r["accepted"][0]["journalEntryId"].as_i64().unwrap();
    assert_eq!(
        r["accepted"][0]["vatLiability"]["target"],
        json!({ "kind": "vat_instalment", "id": id })
    );
    let failed = r["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 2, "{r}");
    assert_eq!(failed[0]["bankTransactionId"], tx2);
    assert_eq!(failed[0]["errorCode"], "VAT_INSTALMENT_PAID");
    assert_eq!(
        failed[0]["details"],
        json!({ "vatInstalmentId": id, "paymentEntryId": entry })
    );
    assert_eq!(failed[1]["errorCode"], "VAT_INSTALMENT_NOT_FOUND");
    assert_eq!(failed[1]["details"], Value::Null);

    // L'écriture : banque au crédit, compte de décompte au débit, libellé.
    let description: String =
        sqlx::query_scalar("SELECT description FROM journal_entries WHERE id = ?")
            .bind(entry)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(description, "Acompte TVA 2026 n° 1");
    let mut lignes: Vec<(i64, Decimal, Decimal)> = sqlx::query_as(
        "SELECT account_id, debit, credit FROM journal_entry_lines WHERE entry_id = ? \
         ORDER BY account_id",
    )
    .bind(entry)
    .fetch_all(&pool)
    .await
    .unwrap();
    lignes.sort();
    let mut attendu = vec![
        (m.grand_livre, dec!(0), dec!(3000.00)),
        (m.decompte, dec!(3000.00), dec!(0)),
    ];
    attendu.sort();
    assert_eq!(lignes, attendu);

    // L'audit `vat_instalment.paid`, forme de `vat_return.paid`.
    let paid = traces(&pool, "vat_instalment.paid").await;
    assert_eq!(paid.len(), 1);
    assert_eq!((paid[0].0.as_str(), paid[0].2), ("user", id));
    assert_eq!(
        cles(&paid[0].3),
        [
            "amount_due",
            "amount_gap",
            "bank_account_id",
            "bank_transaction_id",
            "direction",
            "payment_entry_id",
            "reference_matched",
            "rf_reference",
            "score",
            "transaction_amount",
        ]
    );
    assert_eq!(paid[0].3["direction"], "payment");
    assert_eq!(paid[0].3["amount_due"], "3000.00");
    assert_eq!(paid[0].3["payment_entry_id"], entry);

    // L'acompte payé : figé, la note seule modifiable.
    let b = acomptes(c, 2026).await;
    let l = &b["instalments"][0];
    assert_eq!(l["status"], "paid");
    assert_eq!(l["paymentEntryId"], entry);
    let chemin = format!("/api/v1/vat-instalments/{id}");
    let (s, e) = supprimer(c, &chemin, json!({ "version": l["version"] })).await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_INSTALMENT_PAID"), "{e}");
    assert_eq!(
        e["error"]["details"],
        json!({ "vatInstalmentId": id, "paymentEntryId": entry })
    );
    let (s, e) = put(
        c,
        &chemin,
        json!({ "version": l["version"], "dueDate": "2026-05-30", "amount": "2900.00" }),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_INSTALMENT_PAID"), "{e}");
    let (s, e) = put(
        c,
        &chemin,
        json!({ "version": l["version"], "dueDate": "2026-05-30", "amount": "3000.00",
                "rfReference": null }),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_INSTALMENT_PAID"), "{e}");
    let (s, e) = put(
        c,
        &chemin,
        json!({ "version": l["version"], "dueDate": "2026-05-30", "amount": "3000.00",
                "note": "Payé le 20 janvier" }),
    )
    .await;
    assert_eq!(s, 200, "{e}");

    // La vue de l'annulation, puis T-24 — l'annulation.
    let (s, vue) = get(c, &format!("/api/v1/reconciliation/transactions/{tx}")).await;
    assert_eq!(s, 200, "{vue}");
    assert_eq!(
        vue["vatLiability"],
        json!({ "target": { "kind": "vat_instalment", "id": id }, "direction": "payment",
                "vatReturn": null,
                "vatInstalment": { "year": 2026, "sequence": 1, "dueDate": "2026-05-30" } })
    );
    let (s, r) = post(
        c,
        &format!("/api/v1/reconciliation/transactions/{tx}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    let inverse = r["reversalJournalEntryId"].as_i64().unwrap();
    let annulees = traces(&pool, "vat_instalment.payment_cancelled").await;
    assert_eq!(annulees.len(), 1);
    assert_eq!(annulees[0].2, id);
    assert_eq!(
        cles(&annulees[0].3),
        [
            "bank_transaction_id",
            "payment_entry_id",
            "reversal_journal_entry_id"
        ]
    );
    assert_eq!(annulees[0].3["reversal_journal_entry_id"], inverse);
    let b = acomptes(c, 2026).await;
    assert_eq!(b["instalments"][0]["paymentEntryId"], Value::Null);
    // Revue de code P3, L3 : l'annulation retire aussi le montant payé.
    assert_eq!(b["instalments"][0]["paidAmount"], Value::Null, "{b}");
    assert_eq!(b["summary"]["paidTotal"], "0.00", "{b}");
    // Aucune clé camelCase dans les cinq traces.
    for action in [
        "vat_instalment.created",
        "vat_instalment.updated",
        "vat_instalment.paid",
        "vat_instalment.payment_cancelled",
    ] {
        for t in traces(&pool, action).await {
            sans_camel_case(&t.3);
        }
    }
    // De nouveau supprimable.
    let (s, b) = supprimer(
        c,
        &chemin,
        json!({ "version": b["instalments"][0]["version"] }),
    )
    .await;
    assert_eq!(s, 204, "{b}");
}

/// T-24 (refus) — une annulation refusée (livres verrouillés) n'écrit rien :
/// le paiement reste posé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t24_annulation_refusee_n_ecrit_rien(pool: MySqlPool) {
    let m = monter(&pool).await;
    let c = &m.c;
    let id = acompte(c, 1, "2026-05-30", "3000.00", Some(RF_A)).await["id"]
        .as_i64()
        .unwrap();
    let tx = transaction(&m, "-3000.00", Some(RF_A)).await;
    let (s, r) = accepter_par(c, &c.admin, m.banque, json!([inst(tx, id)])).await;
    assert_eq!(s, 200, "{r}");
    let entry = r["accepted"][0]["journalEntryId"].as_i64().unwrap();
    sqlx::query("UPDATE companies SET books_locked_through = '2027-01-31' WHERE id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let avant = nombre_de_traces(&pool).await;
    let (s, r) = post(
        c,
        &format!("/api/v1/reconciliation/transactions/{tx}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!((s, code_erreur(&r)), (400, "PERIOD_LOCKED"), "{r}");
    let pose: Option<i64> =
        sqlx::query_scalar("SELECT payment_entry_id FROM vat_instalments WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(pose, Some(entry), "le paiement reste posé");
    assert_eq!(nombre_de_traces(&pool).await, avant);
}

/// T-27b — un acompte de 3 000 payé par une transaction de 2 900 : accepté à
/// l'écart, l'écriture porte 2 900, le reste à payer impute **2 900** (C-0-26,
/// qui tranche C-5a-13) : il augmente de 100 par rapport au montant saisi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t27b_ecart_de_paiement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let c = &m.c;
    saisir(c, vente(c, "2026-03-01", m.normal, "150000.00", "12150.00")).await;
    let (annuel, _) = deposer(c).await;
    let id = acompte(c, 1, "2026-05-30", "3000.00", Some(RF_A)).await["id"]
        .as_i64()
        .unwrap();
    let tx = transaction(&m, "-2900.00", Some(RF_A)).await;
    // Revue de code P1, M-1 : l'écart se signale dès la proposition…
    let (s, b) = get(
        c,
        &format!(
            "/api/v1/reconciliation/proposals?bankAccountId={}",
            m.banque
        ),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let candidate = b["proposals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["bankTransactionId"] == tx)
        .map(|p| p["candidates"][0]["vatLiability"].clone())
        .unwrap();
    assert_eq!(
        codes_des(&candidate["notices"]),
        ["VAT_INSTALMENT_PAID_AMOUNT_DIFFERS"],
        "{candidate}"
    );
    assert_eq!(
        candidate["notices"][0]["params"],
        json!({ "amount": "3000.00", "paidAmount": "2900.00", "gap": "-100.00" })
    );
    let (s, r) = accepter_par(c, &c.admin, m.banque, json!([inst(tx, id)])).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["accepted"][0]["vatLiability"]["amountGap"], "-100", "{r}");
    // … à l'acceptation…
    assert_eq!(
        codes_des(&r["accepted"][0]["vatLiability"]["notices"]),
        ["VAT_INSTALMENT_PAID_AMOUNT_DIFFERS"],
        "{r}"
    );
    let entry = r["accepted"][0]["journalEntryId"].as_i64().unwrap();
    let debit: Decimal = sqlx::query_scalar(
        "SELECT debit FROM journal_entry_lines WHERE entry_id = ? AND account_id = ?",
    )
    .bind(entry)
    .bind(m.decompte)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit, dec!(2900.00));
    assert_eq!(
        traces(&pool, "vat_instalment.paid").await[0].3["amount_gap"],
        "-100.00"
    );
    let b = acomptes(c, 2026).await;
    // … et au détail de l'acompte payé, pour information : le reste à payer
    // impute le **montant payé** (C-0-26) — 2 900 et non 3 000, le reste
    // augmente de l'écart (100).
    let rendu = &b["instalments"][0];
    assert_eq!(rendu["paidAmount"], "2900.00", "{rendu}");
    assert_eq!(
        codes_des(&rendu["notices"]),
        ["VAT_INSTALMENT_PAID_AMOUNT_DIFFERS"],
        "{rendu}"
    );
    assert!(
        rendu["notices"][0]["message"]
            .as_str()
            .unwrap()
            .contains("2’900.00"),
        "{rendu}"
    );
    assert_eq!(b["summary"]["invoicedTotal"], "3000.00");
    assert_eq!(b["summary"]["paidTotal"], "2900.00");
    assert_eq!(b["summary"]["remainingToPay"], "9250.00");
    let det = detail(c, annuel).await;
    assert_eq!(det["instalments"]["paidTotal"], "2900.00");
    assert_eq!(det["instalments"]["remainingToPay"], "9250.00");
    assert_eq!(dec_de_libre(&det["computedAmountDue"]), dec!(9250));
    // L'échéancier juge la période sur le même reste.
    let (s, cal) = get(c, "/api/v1/vat-calendar?year=2026").await;
    assert_eq!(s, 200, "{cal}");
    assert_eq!(
        cal["periods"][0]["payment"]["comparison"]["computedAmountDue"], "9250.00",
        "{cal}"
    );
}

// ---------------------------------------------------------------------------
// T-26 — le reste à payer
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t26_reste_a_payer(pool: MySqlPool) {
    let m = monter(&pool).await;
    let c = &m.c;
    saisir(c, vente(c, "2026-03-01", m.normal, "150000.00", "12150.00")).await;
    let (annuel, version) = deposer(c).await;
    let a1 = acompte(c, 1, "2026-05-30", "3000.00", None).await["id"]
        .as_i64()
        .unwrap();
    let a2 = acompte(c, 2, "2026-08-30", "3000.00", None).await["id"]
        .as_i64()
        .unwrap();
    let a3 = acompte(c, 3, "2026-11-30", "3000.00", None).await["id"]
        .as_i64()
        .unwrap();
    marquer_paye(c, a1).await;
    marquer_paye(c, a2).await;

    let b = acomptes(c, 2026).await;
    assert_eq!(b["today"], "2027-06-01");
    assert_eq!(
        b["setting"],
        json!({ "method": "effective", "periodicity": "yearly" })
    );
    assert_eq!(b["expected"].as_array().unwrap().len(), 3);
    assert_eq!(
        b["summary"],
        json!({ "invoicedTotal": "9000.00", "paidTotal": "6000.00", "annualReturnId": annuel,
                "annualTax": "12150.00", "remainingToPay": "6150.00" })
    );
    assert_eq!(b["notices"], json!([]), "74 % : au-dessus du seuil");
    let det = detail(c, annuel).await;
    assert_eq!(
        det["instalments"],
        json!({ "invoicedTotal": "9000.00", "paidTotal": "6000.00", "annualTax": "12150.00",
                "remainingToPay": "6150.00", "count": 3, "notices": [] })
    );
    assert_eq!(dec_de_libre(&det["computedAmountDue"]), dec!(6150));
    // Montant non confirmé : statut et échéance sur le reste (M-13).
    assert_eq!(det["paymentStatus"], "overdue");
    assert_eq!(det["paymentDueDate"], "2027-02-28");
    // La liste : l'initiale porte le reste.
    let (s, l) = get(c, "/api/v1/vat-returns?year=2026").await;
    assert_eq!(s, 200, "{l}");
    assert_eq!(
        dec_de_libre(&l["returns"][0]["computedAmountDue"]),
        dec!(6150)
    );
    // La proposition du paiement : la comparaison au reste.
    let (s, p) = get(c, &format!("/api/v1/vat-returns/{annuel}/payment/proposal")).await;
    assert_eq!(s, 200, "{p}");
    assert_eq!(p["comparison"]["computedAmountDue"], "6150.00");

    // `PUT …/payment` : au reste, aucune notice d'écart ; à l'impôt entier, la
    // notice, et le statut jugé sur le montant confirmé.
    let (s, r) = put(
        c,
        &format!("/api/v1/vat-returns/{annuel}/payment"),
        json!({ "version": version, "amountDue": "6150.00" }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert!(
        !codes_des(&r["notices"]).contains(&"VAT_AMOUNT_DUE_DIFFERS".to_string()),
        "{r}"
    );
    let trace = traces(&pool, "vat_return.payment_set").await;
    assert_eq!(trace[0].3["instalments_paid"], "6000.00");
    assert_eq!(trace[0].3["computed_amount_due"], "6150.00");
    let (s, r) = put(
        c,
        &format!("/api/v1/vat-returns/{annuel}/payment"),
        json!({ "version": r["version"], "amountDue": "12150.00" }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert!(
        codes_des(&r["notices"]).contains(&"VAT_AMOUNT_DUE_DIFFERS".to_string()),
        "{r}"
    );
    assert_eq!(r["paymentStatus"], "overdue");
    assert_eq!(r["paymentDueDate"], "2027-02-28");

    // Reste nul (acomptes payés égaux à l'impôt), montant défait : `nothing_due`.
    sqlx::query("UPDATE vat_returns SET amount_due = NULL WHERE id = ?")
        .bind(annuel)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE vat_instalments SET amount = 6150.00 WHERE id = ?")
        .bind(a3)
        .execute(&pool)
        .await
        .unwrap();
    marquer_paye(c, a3).await;
    let det = detail(c, annuel).await;
    assert_eq!(det["instalments"]["remainingToPay"], "0.00");
    assert_eq!(det["paymentStatus"], "nothing_due");
    assert_eq!(det["paymentDueDate"], Value::Null);
    assert_eq!(det["interestFrom"], Value::Null);

    // T-28 — l'échéancier : les acomptes saisis, la période sur le reste.
    let (s, cal) = get(c, "/api/v1/vat-calendar?year=2026").await;
    assert_eq!(s, 200, "{cal}");
    assert_eq!(cal["instalments"]["source"], "recorded");
    let items = cal["instalments"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["instalmentId"], a1);
    assert_eq!(items[0]["share"], Value::Null);
    assert_eq!(items[0]["amount"], "3000.00");
    assert_eq!(items[0]["status"], "paid");
    assert_eq!(
        cal["periods"][0]["payment"]["status"], "nothing_due",
        "{cal}"
    );
}

/// T-26 (suite) — le trop-versé : reste négatif, remboursement dû au 60e jour
/// après le dépôt ; un rectificatif garde le total de sa période (M-12).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t26_trop_verse_et_rectificatif(pool: MySqlPool) {
    let m = monter(&pool).await;
    let c = &m.c;
    saisir(c, vente(c, "2026-03-01", m.normal, "50000.00", "4050.00")).await;
    let (annuel, version) = deposer(c).await;
    let a1 = acompte(c, 1, "2026-05-30", "4500.00", None).await["id"]
        .as_i64()
        .unwrap();
    marquer_paye(c, a1).await;
    let det = detail(c, annuel).await;
    assert_eq!(det["instalments"]["remainingToPay"], "-450.00");
    // Déposé le 1.6.2027 : remboursement au 60e jour, le 31.7.2027.
    assert_eq!(det["paymentDueDate"], "2027-07-31");
    // T-28 de 87-4 (AC-15, revue de code P1, L-3) : l'échéancier juge la
    // période sur le même reste négatif — un remboursement.
    let (s, cal) = get(c, "/api/v1/vat-calendar?year=2026").await;
    assert_eq!(s, 200, "{cal}");
    let paiement = &cal["periods"][0]["payment"];
    assert_eq!(paiement["direction"], "refund", "{cal}");
    assert_eq!(
        paiement["comparison"]["computedAmountDue"], "-450.00",
        "{cal}"
    );

    // Un rectificatif : l'initiale remplacée garde son reste ; le rectificatif
    // porte le total de sa période, et `instalments: null`.
    let (s, r) = post(
        c,
        &format!("/api/v1/vat-returns/{annuel}/reopen"),
        json!({ "version": version, "motif": "Vente oubliée" }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    saisir(c, vente(c, "2026-04-01", m.normal, "10000.00", "810.00")).await;
    let (s, b) = post(
        c,
        &format!("/api/v1/vat-returns/{annuel}/corrections"),
        json!({ "version": r["version"] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let rect = b["id"].as_i64().unwrap();
    let (s, b) = post(
        c,
        &format!("/api/v1/vat-returns/{rect}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let det_r = detail(c, rect).await;
    assert_eq!(det_r["instalments"], Value::Null);
    assert_eq!(dec_de_libre(&det_r["computedAmountDue"]), dec!(4860));
    let (s, l) = get(c, "/api/v1/vat-returns?year=2026").await;
    assert_eq!(s, 200, "{l}");
    for r in l["returns"].as_array().unwrap() {
        let attendu = if r["id"] == annuel {
            dec!(-450)
        } else {
            dec!(4860)
        };
        assert_eq!(dec_de_libre(&r["computedAmountDue"]), attendu, "{r}");
    }
    let b = acomptes(c, 2026).await;
    assert_eq!(b["summary"]["annualReturnId"], annuel);
    assert_eq!(b["summary"]["remainingToPay"], "-450.00");
}

/// Un montant rendu en chaîne ou en nombre, normalisé.
fn dec_de_libre(v: &Value) -> Decimal {
    match v {
        Value::String(s) => s.parse::<Decimal>().unwrap().normalize(),
        Value::Number(n) => n.to_string().parse::<Decimal>().unwrap().normalize(),
        autre => panic!("montant attendu : {autre}"),
    }
}

// ---------------------------------------------------------------------------
// T-27 — l'avertissement de révocation
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t27_revocation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let c = &m.c;
    // Un brouillon annuel : `instalments: null`, aucun résumé.
    saisir(c, vente(c, "2026-03-01", m.normal, "100000.00", "8100.00")).await;
    let (s, b) = post(
        c,
        "/api/v1/vat-returns",
        json!({ "year": 2026, "period": 1 }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let brouillon = b["id"].as_i64().unwrap();
    assert_eq!(detail(c, brouillon).await["instalments"], Value::Null);
    acompte(c, 1, "2026-05-30", "3240.00", None).await;
    let b = acomptes(c, 2026).await;
    assert_eq!(b["summary"]["annualReturnId"], Value::Null);
    assert_eq!(b["notices"], json!([]), "avant le dépôt, aucune notice");
    let v = detail(c, brouillon).await["version"].clone();
    let (s, r) = post(
        c,
        &format!("/api/v1/vat-returns/{brouillon}/file"),
        json!({ "version": v, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    let b = acomptes(c, 2026).await;
    assert_eq!(codes_des(&b["notices"]), ["VAT_INSTALMENTS_TOO_LOW"]);
    let n = &b["notices"][0];
    assert_eq!(n["params"]["ratio"], "40");
    assert_eq!(n["params"]["thresholdPercent"], "50");
    let message = n["message"]
        .as_str()
        .unwrap()
        .replace(['\u{2068}', '\u{2069}'], "");
    assert!(
        message.contains("40 %") && message.contains("50 %"),
        "{message}"
    );
    let det = detail(c, brouillon).await;
    assert_eq!(
        codes_des(&det["instalments"]["notices"]),
        ["VAT_INSTALMENTS_TOO_LOW"]
    );
    // 4 049,99 de 8 100 : 49,99 %, jamais 50.
    let id = b["instalments"][0]["id"].as_i64().unwrap();
    let (s, r) = put(
        c,
        &format!("/api/v1/vat-instalments/{id}"),
        json!({ "version": b["instalments"][0]["version"], "dueDate": "2026-05-30",
                "amount": "4049.99" }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    let b = acomptes(c, 2026).await;
    assert_eq!(b["notices"][0]["params"]["ratio"], "49.99");
    assert!(
        b["notices"][0]["message"]
            .as_str()
            .unwrap()
            .replace(['\u{2068}', '\u{2069}'], "")
            .contains("49,99 %")
    );
}

// ---------------------------------------------------------------------------
// T-28b — un acompte hors année annuelle
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t28b_annee_trimestrielle_avec_un_acompte(pool: MySqlPool) {
    let m = monter_avec(&pool, &[effective_trimestrielle(2026)]).await;
    let c = &m.c;
    let (s, cal) = get(c, "/api/v1/vat-calendar?year=2026").await;
    assert_eq!(s, 200, "{cal}");
    assert_eq!(cal["instalments"], Value::Null, "aucun acompte saisi");
    let b = acompte(c, 1, "2026-05-30", "1500.00", None).await;
    assert_eq!(codes_des(&b["notices"]), ["VAT_INSTALMENT_YEAR_NOT_YEARLY"]);
    let (s, cal) = get(c, "/api/v1/vat-calendar?year=2026").await;
    assert_eq!(s, 200, "{cal}");
    assert_eq!(cal["instalments"]["source"], "recorded");
    assert_eq!(cal["instalments"]["items"][0]["instalmentId"], b["id"]);
    let l = acomptes(c, 2026).await;
    assert_eq!(l["expected"], json!([]));
}

// ---------------------------------------------------------------------------
// T-29 — multi-société et RBAC
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t29_societes_roles_et_cles(pool: MySqlPool) {
    let m = monter(&pool).await;
    let c = &m.c;
    let cid = c.seeded.company_id;
    let a = acompte(c, 1, "2026-05-30", "1500.00", None).await;
    let id = a["id"].as_i64().unwrap();

    // Une autre société : l'acompte est indiscernable d'un absent.
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 2', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let u_autre = un_utilisateur(&pool, autre, "comptable-autre", Role::Comptable).await;
    let jwt_autre = forge_jwt(u_autre, "Comptable", autre);
    let corps = json!({ "version": 0, "dueDate": "2026-05-30", "amount": "1" });
    let (s, b) = req(
        c,
        &jwt_autre,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-instalments/{id}"),
        Some(corps.clone()),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (404, "VAT_INSTALMENT_NOT_FOUND"),
        "{b}"
    );
    let (s, b) = req(
        c,
        &jwt_autre,
        reqwest::Method::GET,
        "/api/v1/vat-instalments?year=2026",
        None,
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["instalments"], json!([]));
    // L'autre société a son propre acompte n° 1 de 2026.
    let (s, b) = req(
        c,
        &jwt_autre,
        reqwest::Method::POST,
        "/api/v1/vat-instalments",
        Some(json!({ "year": 2026, "sequence": 1, "dueDate": "2026-05-30", "amount": "1" })),
    )
    .await;
    assert_eq!(s, 201, "{b}");

    // Lecteur : lit, ne saisit pas.
    let lecteur = un_utilisateur(&pool, cid, "lecteur", Role::Consultation).await;
    let jwt_l = forge_jwt(lecteur, "Consultation", cid);
    let (s, _) = req(
        c,
        &jwt_l,
        reqwest::Method::GET,
        "/api/v1/vat-instalments?year=2026",
        None,
    )
    .await;
    assert_eq!(s, 200);
    let (s, _) = req(
        c,
        &jwt_l,
        reqwest::Method::POST,
        "/api/v1/vat-instalments",
        Some(json!({ "year": 2026, "sequence": 2, "dueDate": "2026-08-30", "amount": "1" })),
    )
    .await;
    assert_eq!(s, 403);
    let (s, _) = req(
        c,
        &jwt_l,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-instalments/{id}"),
        Some(json!({ "version": 0 })),
    )
    .await;
    assert_eq!(s, 403);

    // Clés d'API : `read` lit et ne saisit pas ; `read-write` saisit, tracée.
    let (_, lecture) =
        create_key_via_http(&c.client, &c.base_url, &c.admin, "Lecture", "read").await;
    let (s, _) = req(
        c,
        &lecture,
        reqwest::Method::GET,
        "/api/v1/vat-instalments?year=2026",
        None,
    )
    .await;
    assert_eq!(s, 200);
    let (s, _) = req(
        c,
        &lecture,
        reqwest::Method::POST,
        "/api/v1/vat-instalments",
        Some(json!({ "year": 2026, "sequence": 2, "dueDate": "2026-08-30", "amount": "1" })),
    )
    .await;
    assert_eq!(s, 403);
    let (cle, ecriture) =
        create_key_via_http(&c.client, &c.base_url, &c.admin, "Ecriture", "read-write").await;
    let (s, b) = req(
        c,
        &ecriture,
        reqwest::Method::POST,
        "/api/v1/vat-instalments",
        Some(json!({ "year": 2026, "sequence": 2, "dueDate": "2026-08-30", "amount": "1500" })),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let t = traces(&pool, "vat_instalment.created").await;
    let derniere = t.last().unwrap();
    assert_eq!((derniere.0.as_str(), derniere.1), ("api_key", Some(cle)));
    // Revue de code P1, L-4 : le paiement accepté par la clé est tracé sous
    // elle (`vat_instalment.paid`).
    let tx = transaction(&m, "-1500.00", None).await;
    let (s, r) = accepter_par(c, &ecriture, m.banque, json!([inst(tx, id)])).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["accepted"].as_array().unwrap().len(), 1, "{r}");
    let t = traces(&pool, "vat_instalment.paid").await;
    assert_eq!(t.len(), 1);
    assert_eq!(
        (t[0].0.as_str(), t[0].1, t[0].2),
        ("api_key", Some(cle), id)
    );

    // Paramètres : `year` requis, unique, borné.
    for q in ["", "?year=abc", "?year=2026&year=2027", "?year=99999"] {
        let (s, b) = get(c, &format!("/api/v1/vat-instalments{q}")).await;
        assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{q} : {b}");
    }
}

/// T-27 (AC-18, C-5a-19) — le message de révocation porte les pourcentages de
/// la langue des messages, par `format_vat_rate` : « 40 % », « 50 % » et
/// « 49,99 % » en français, « 49.99 % » en allemand ; en italien et en anglais,
/// la chaîne que rend la fonction (le test compare à son appel, non à un
/// littéral). Les `params` restent des chaînes à point, sans zéro final.
#[test]
fn t27_pourcentages_par_la_langue_des_messages() {
    use kesh_core::accounting::vat_instalments::notice_de_revocation;
    use kesh_core::accounting::vat_lines::{LangueTaux, format_vat_rate};
    use kesh_i18n::Locale;
    /// La langue globale des erreurs est rétablie même si une assertion panique.
    struct LangueRetablie;
    impl Drop for LangueRetablie {
        fn drop(&mut self) {
            kesh_api::errors::init_error_i18n(bundle(), test_config().locale);
        }
    }
    let _retablir = LangueRetablie;
    let n = notice_de_revocation(dec!(8100), dec!(3240), VatMethod::Effective).expect("notice");
    assert_eq!(n.params["ratio"], "40");
    assert_eq!(n.params["thresholdPercent"], "50");
    let n2 =
        notice_de_revocation(dec!(10000), dec!(4999.99), VatMethod::Effective).expect("notice");
    for (locale, langue) in [
        (Locale::FrCh, LangueTaux::Fr),
        (Locale::DeCh, LangueTaux::De),
        (Locale::ItCh, LangueTaux::It),
        (Locale::EnCh, LangueTaux::En),
    ] {
        kesh_api::errors::init_error_i18n(bundle(), locale);
        let lire = |x| {
            kesh_api::services::acomptes_tva::notice_traduite(x)
                .message
                .replace(['\u{2068}', '\u{2069}'], "")
        };
        let (m, m2) = (lire(&n), lire(&n2));
        for (texte, taux) in [(&m, dec!(40)), (&m, dec!(50)), (&m2, dec!(49.99))] {
            assert!(
                texte.contains(&format_vat_rate(&taux, langue)),
                "{locale:?} {taux} : {texte}"
            );
        }
        match locale {
            Locale::FrCh => {
                assert!(m.contains("40 %") && m.contains("50 %"), "{m}");
                assert!(m2.contains("49,99 %"), "{m2}");
            }
            Locale::DeCh => assert!(m2.contains("49.99 %"), "{m2}"),
            _ => {}
        }
    }
}
