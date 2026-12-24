//! Story 85-6b1 — la case « autoliquidation par le preneur » et l'attribut des codes TVA,
//! **par HTTP** (AC-1, AC-2, AC-6 à AC-9, AC-17) : `reverseCharge` et
//! `reverseChargeProposed` des factures (POST, PUT, GET, validation, dévalidation), les
//! trois avertissements et leur trace d'audit, la case figée à la validation et gardée à
//! la dévalidation, l'attribut des codes (corps, refus, `PUT` sans le champ, code employé,
//! audit), le jeu suisse, et le RBAC inchangé. Codes créés par genre, chiffre et attribut
//! (jamais par un nom du jeu suisse, sauf le test du jeu). Fixtures fictives. Pré-requis :
//! MariaDB démarré.

mod common;

use common::tva::*;
use serde_json::{Value, json};
use sqlx::MySqlPool;

/// Le montage : société assujettie (2024 à 2026), TVA due désignée, arrondi aux 5
/// centimes désactivé ; codes de vente imposable, prestation à l'étranger (221, sans
/// attribut) et services à un assujetti de l'UE (221, **à l'attribut**) ; un client
/// allemand à numéro TVA et un client suisse sans numéro.
struct M {
    c: Ctx,
    normal: i64,
    etranger: i64,
    dedie: i64,
    client_de: i64,
    client_ch: i64,
}

async fn client(pool: &MySqlPool, cid: i64, pays: Option<&str>, numero: Option<&str>) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, \
         address_country, vat_number) VALUES (?, 'Entreprise', 'Client fictif SA', TRUE, \
         FALSE, ?, ?) RETURNING id",
    )
    .bind(cid)
    .bind(pays)
    .bind(numero)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Un code de vente à l'attribut d'autoliquidation, au chiffre `chiffre`.
async fn code_a_l_attribut(pool: &MySqlPool, cid: i64, nom: &str, chiffre: i16) -> i64 {
    let id = code(pool, cid, (nom, "CH"), "sale", Some(chiffre), None).await;
    sqlx::query("UPDATE vat_codes SET reverse_charge = TRUE WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    id
}

async fn monter(pool: &MySqlPool) -> M {
    let c = setup(pool).await;
    let cid = c.seeded.company_id;
    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, cid)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    inscrire(
        pool,
        cid,
        d(2024, 1, 1),
        &[
            effective_trimestrielle(2024),
            effective_trimestrielle(2025),
            effective_trimestrielle(2026),
        ],
    )
    .await;
    M {
        normal: code(pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await,
        etranger: code(pool, cid, ("ET", "CH"), "sale", Some(221), None).await,
        dedie: code_a_l_attribut(pool, cid, "UE", 221).await,
        client_de: client(pool, cid, Some("DE"), Some("DE123456789")).await,
        client_ch: client(pool, cid, Some("CH"), None).await,
        c,
    }
}

fn ligne(desc: &str, prix: &str, taux: &str, code: i64) -> Value {
    json!({ "description": desc, "quantity": "1", "unitPrice": prix, "vatRate": taux,
        "vatCodeId": code })
}

async fn post(m: &M, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(&m.c, reqwest::Method::POST, chemin, corps).await
}

async fn put(m: &M, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(&m.c, reqwest::Method::PUT, chemin, corps).await
}

/// Les codes des avertissements d'une réponse.
fn codes_d_avertissement(b: &Value) -> Vec<String> {
    b["warnings"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|w| w["code"].as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// L'avertissement `code` d'une réponse.
fn avertissement<'a>(b: &'a Value, code: &str) -> &'a Value {
    b["warnings"]
        .as_array()
        .and_then(|a| a.iter().find(|w| w["code"] == code))
        .unwrap_or_else(|| panic!("avertissement {code} absent de {b}"))
}

const NON_UE: &str = "REVERSE_CHARGE_CUSTOMER_NOT_EU_VAT";
const NON_COCHEE: &str = "REVERSE_CHARGE_CODE_UNCHECKED";
const TVA_SUISSE: &str = "REVERSE_CHARGE_WITH_SWISS_VAT";

/// **AC-6, C-6b-7** — POST sans le champ : `reverseCharge` nul, la proposition rendue
/// (vraie : code à l'attribut, client allemand à numéro) ; GET d'un brouillon : la même
/// proposition, sans `warnings` ; PUT décoché : choix gardé, proposition toujours vraie,
/// `REVERSE_CHARGE_CODE_UNCHECKED` sur la ligne ; PUT qui omet le champ : choix gardé (no-op) ;
/// `null` : retour à la proposition ; `true` : choix, gardé ensuite si le champ est omis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn brouillon_porte_la_case_et_sa_proposition(pool: MySqlPool) {
    let m = monter(&pool).await;
    let lignes = vec![
        ligne("Conseil", "100.00", "8.1", m.normal),
        ligne("Licence", "500.00", "0", m.dedie),
    ];
    let (s, b) = post(
        &m,
        "/api/v1/invoices",
        json!({ "contactId": m.client_de, "date": "2026-03-10", "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["reverseCharge"], Value::Null, "{b}");
    assert_eq!(b["reverseChargeProposed"], true, "{b}");
    // Case effective cochée (proposition) et une ligne à 8,1 % : TVA suisse signalée.
    assert_eq!(
        avertissement(&b, TVA_SUISSE)["details"]["lines"],
        json!([1])
    );
    assert!(!codes_d_avertissement(&b).contains(&NON_UE.to_string()));
    let id = b["id"].as_i64().unwrap();

    let (s, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(s, 200, "{g}");
    assert_eq!(g["reverseChargeProposed"], true, "{g}");
    assert!(g.get("warnings").is_none(), "{g}");

    // `None` : champ absent ; `Some(v)` : `reverseCharge: v` (`null` compris).
    let corps = |rc: Option<Value>, version: i64| {
        let mut v = json!({ "contactId": m.client_de, "date": "2026-03-10", "version": version,
            "lines": [ligne("Licence", "500.00", "0", m.dedie)] });
        if let Some(rc) = rc {
            v["reverseCharge"] = rc;
        }
        v
    };
    // Revue de code P2 : case enregistrée à `NULL`, `PUT` sans le champ (qui retire la
    // ligne à 8,1 %) → `NULL` gardé, la proposition continue de s'appliquer.
    let (s, u0) = put(
        &m,
        &format!("/api/v1/invoices/{id}"),
        corps(None, b["version"].as_i64().unwrap()),
    )
    .await;
    assert_eq!(s, 200, "{u0}");
    assert_eq!(
        u0["reverseCharge"],
        Value::Null,
        "absent sur NULL : NULL gardé ({u0})"
    );
    assert_eq!(u0["reverseChargeProposed"], true, "{u0}");
    let stockee: Option<bool> =
        sqlx::query_scalar("SELECT reverse_charge FROM invoices WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stockee, None, "NULL gardé en base");
    let (s, u) = put(
        &m,
        &format!("/api/v1/invoices/{id}"),
        corps(Some(json!(false)), u0["version"].as_i64().unwrap()),
    )
    .await;
    assert_eq!(s, 200, "{u}");
    assert_eq!(u["reverseCharge"], false, "{u}");
    assert_eq!(u["reverseChargeProposed"], true, "{u}");
    assert_eq!(
        avertissement(&u, NON_COCHEE)["details"]["lines"],
        json!([1])
    );

    // C-6b-7 (revue de code P1, L-7) : le champ **omis** garde le choix enregistré —
    // aucun changement, no-op (version inchangée).
    let (s, u1) = put(
        &m,
        &format!("/api/v1/invoices/{id}"),
        corps(None, u["version"].as_i64().unwrap()),
    )
    .await;
    assert_eq!(s, 200, "{u1}");
    assert_eq!(
        u1["reverseCharge"], false,
        "absent : le choix est gardé ({u1})"
    );
    assert_eq!(u1["version"], u["version"], "absent : rien ne change");
    assert_eq!(
        avertissement(&u1, NON_COCHEE)["details"]["lines"],
        json!([1])
    );

    // `null` explicite : retour à la proposition ; la case seule change (pas un no-op).
    let (s, u2) = put(
        &m,
        &format!("/api/v1/invoices/{id}"),
        corps(Some(Value::Null), u1["version"].as_i64().unwrap()),
    )
    .await;
    assert_eq!(s, 200, "{u2}");
    assert_eq!(u2["reverseCharge"], Value::Null, "{u2}");
    assert!(
        u2["version"].as_i64() > u1["version"].as_i64(),
        "case changée seule : pas un no-op"
    );

    // `true` : choix explicite ; puis omis, il reste.
    let (s, u3) = put(
        &m,
        &format!("/api/v1/invoices/{id}"),
        corps(Some(json!(true)), u2["version"].as_i64().unwrap()),
    )
    .await;
    assert_eq!(s, 200, "{u3}");
    assert_eq!(u3["reverseCharge"], true, "{u3}");
    let (s, u4) = put(
        &m,
        &format!("/api/v1/invoices/{id}"),
        corps(None, u3["version"].as_i64().unwrap()),
    )
    .await;
    assert_eq!(s, 200, "{u4}");
    assert_eq!(
        u4["reverseCharge"], true,
        "absent : le choix `true` est gardé"
    );
}

/// **AC-8, principe 5** — case cochée pour un client suisse, ligne à TVA suisse : les
/// deux avertissements au brouillon, et dans `vatWarnings` de l'entrée d'audit. Aucune
/// proposition (pays hors du territoire TVA de l'UE). Rien n'est refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn case_cochee_client_suisse_avertit_et_trace(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (s, b) = post(
        &m,
        "/api/v1/invoices",
        json!({ "contactId": m.client_ch, "date": "2026-03-10", "reverseCharge": true,
            "lines": [ligne("Conseil", "100.00", "8.1", m.normal)] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["reverseCharge"], true);
    assert_eq!(b["reverseChargeProposed"], false);
    assert_eq!(
        avertissement(&b, NON_UE)["details"]["case"],
        "country_not_eu",
        "{b}"
    );
    assert_eq!(
        avertissement(&b, TVA_SUISSE)["details"]["lines"],
        json!([1])
    );
    let (action, _, _, details) = derniere_trace(&pool).await;
    assert_eq!(action, "invoice.created");
    assert_eq!(details["reverseCharge"], true, "{details}");
    let codes: Vec<&str> = details["vatWarnings"]
        .as_array()
        .expect("vatWarnings")
        .iter()
        .filter_map(|w| w["code"].as_str())
        .collect();
    assert!(codes.contains(&NON_UE), "{details}");
    assert!(codes.contains(&TVA_SUISSE), "{details}");
}

/// **AC-8** — le code à l'attribut, case à suivre la proposition, client suisse : rien
/// n'est proposé, et l'avertissement de la case non cochée se rend quand même (le code
/// affirme un preneur de l'UE que le client ne confirme pas).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn code_dedie_client_suisse_signale_la_case_non_cochee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (s, b) = post(
        &m,
        "/api/v1/invoices",
        json!({ "contactId": m.client_ch, "date": "2026-03-10",
            "lines": [ligne("Licence", "500.00", "0", m.dedie)] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["reverseChargeProposed"], false);
    assert_eq!(
        avertissement(&b, NON_COCHEE)["details"]["lines"],
        json!([1])
    );
    // Le code sans attribut (221) ne propose rien et ne signale rien (mutation M1).
    let (s, b) = post(
        &m,
        "/api/v1/invoices",
        json!({ "contactId": m.client_de, "date": "2026-03-10",
            "lines": [ligne("Prestation", "500.00", "0", m.etranger)] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["reverseChargeProposed"], false, "{b}");
    assert!(
        codes_d_avertissement(&b)
            .iter()
            .all(|c| !c.starts_with("REVERSE_CHARGE")),
        "{b}"
    );
}

/// **AC-7, AC-9, C-6b-6 (mutations M4, M11)** — la validation fige la case (proposition
/// vraie → `true`), la réponse ne porte plus `reverseChargeProposed` ; le contact changé
/// **après** la validation ne la change pas ; la dévalidation la garde, et sa réponse ne
/// porte pas de proposition (non calculée).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_validation_fige_la_case_et_la_devalidation_la_garde(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (s, b) = post(
        &m,
        "/api/v1/invoices",
        json!({ "contactId": m.client_de, "date": "2026-03-10",
            "lines": [ligne("Licence", "500.00", "0", m.dedie)] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let (s, v) = post(&m, &format!("/api/v1/invoices/{id}/validate"), json!({})).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["reverseCharge"], true, "{v}");
    assert!(v.get("reverseChargeProposed").is_none(), "{v}");
    assert!(
        codes_d_avertissement(&v)
            .iter()
            .all(|c| !c.starts_with("REVERSE_CHARGE")),
        "{v}"
    );

    // Le client devient suisse après la validation : la case reste figée.
    sqlx::query("UPDATE contacts SET address_country = 'CH', vat_number = NULL WHERE id = ?")
        .bind(m.client_de)
        .execute(&pool)
        .await
        .unwrap();
    let (s, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(s, 200, "{g}");
    assert_eq!(g["reverseCharge"], true, "{g}");
    assert!(g.get("reverseChargeProposed").is_none(), "{g}");

    let (s, u) = post(
        &m,
        &format!("/api/v1/invoices/{id}/unvalidate"),
        json!({ "version": g["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{u}");
    assert_eq!(u["status"], "draft");
    assert_eq!(
        u["reverseCharge"], true,
        "la dévalidation garde la case : {u}"
    );
    assert!(u.get("reverseChargeProposed").is_none(), "{u}");
    let stockee: Option<bool> =
        sqlx::query_scalar("SELECT reverse_charge FROM invoices WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stockee, Some(true));
}

/// **AC-7, AC-8** — la validation rend les avertissements sur les valeurs figées : case
/// cochée, client allemand sans numéro → `no_vat_number` ; case décochée malgré une
/// proposition → figée à `false`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_validation_avertit_sur_les_valeurs_figees(pool: MySqlPool) {
    let m = monter(&pool).await;
    let sans_numero = client(&pool, m.c.seeded.company_id, Some("DE"), None).await;
    let (s, b) = post(
        &m,
        "/api/v1/invoices",
        json!({ "contactId": sans_numero, "date": "2026-03-10", "reverseCharge": true,
            "lines": [ligne("Licence", "500.00", "0", m.etranger)] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let (s, v) = post(&m, &format!("/api/v1/invoices/{id}/validate"), json!({})).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["reverseCharge"], true);
    assert_eq!(
        avertissement(&v, NON_UE)["details"]["case"],
        "no_vat_number"
    );
    let (action, _, _, details) = derniere_trace(&pool).await;
    assert_eq!(action, "invoice.validated");
    assert_eq!(details["after"]["reverseCharge"], true, "{details}");

    let (s, b) = post(
        &m,
        "/api/v1/invoices",
        json!({ "contactId": m.client_de, "date": "2026-03-10", "reverseCharge": false,
            "lines": [ligne("Licence", "500.00", "0", m.dedie)] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let (s, v) = post(&m, &format!("/api/v1/invoices/{id}/validate"), json!({})).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["reverseCharge"], false, "{v}");
    assert_eq!(
        avertissement(&v, NON_COCHEE)["details"]["lines"],
        json!([1])
    );
}

/// Le code `id` tel que `GET /vat-codes` le rend.
async fn code_de_la_liste(m: &M, id: i64) -> Value {
    let (s, codes) = get(&m.c, "/api/v1/vat-codes").await;
    assert_eq!(s, 200, "{codes}");
    codes
        .as_array()
        .expect("liste")
        .iter()
        .find(|c| c["id"] == id)
        .cloned()
        .unwrap_or_else(|| panic!("code {id} absent"))
}

/// Un corps de code TVA.
fn corps_de_code(nom: &str, kind: &str, form_box: Option<i64>, cat: Option<&str>) -> Value {
    json!({ "code": nom, "label": "Libellé fictif", "kind": kind, "formBox": form_box,
        "rateCategory": cat, "methods": ["effective"] })
}

/// **AC-1** — l'attribut au corps d'un code : admis sur une vente 221 sans catégorie,
/// rendu par la réponse et tracé à l'audit ; refusé sur une vente imposable, à `null` et
/// en chaîne (champ `reverseCharge`), au `POST` comme au `PUT` ; absent au `POST` =
/// `false` ; absent au `PUT` = valeur gardée ; changer le genre d'un code à l'attribut
/// sans envoyer `false` est refusé en nommant `reverseCharge` ; l'attribut se pose sur un
/// code employé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_attribut_d_un_code_par_l_api(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut corps = corps_de_code("UE2", "sale", Some(221), None);
    corps["reverseCharge"] = json!(true);
    let (s, b) = post(&m, "/api/v1/vat-codes", corps).await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["reverseCharge"], true, "{b}");
    let id = b["id"].as_i64().unwrap();
    let (action, _, _, details) = derniere_trace(&pool).await;
    assert_eq!(action, "vat_code.created", "{details}");
    let instantane = if details.get("after").is_some() {
        &details["after"]
    } else {
        &details
    };
    assert_eq!(instantane["reverse_charge"], true, "{details}");

    let (s, b) = post(
        &m,
        "/api/v1/vat-codes",
        corps_de_code("SANS", "sale", Some(220), None),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["reverseCharge"], false, "absent au POST : faux");

    for (nom, valeur) in [
        ("IMP", json!(true)),
        ("NUL", Value::Null),
        ("OUI", json!("oui")),
    ] {
        let mut corps = if nom == "IMP" {
            corps_de_code(nom, "sale", None, Some("normal"))
        } else {
            corps_de_code(nom, "sale", Some(221), None)
        };
        corps["reverseCharge"] = valeur;
        let (s, b) = post(&m, "/api/v1/vat-codes", corps.clone()).await;
        assert_eq!(s, 400, "{nom} : {b}");
        assert!(b.to_string().contains("reverseCharge"), "{nom} : {b}");
        corps["version"] = json!(0);
        let (s, b) = put(&m, &format!("/api/v1/vat-codes/{id}"), corps).await;
        assert_eq!(s, 400, "PUT {nom} : {b}");
        assert!(b.to_string().contains("reverseCharge"), "PUT {nom} : {b}");
    }

    // PUT sans le champ : la valeur enregistrée est gardée.
    let lu = code_de_la_liste(&m, id).await;
    let mut corps = corps_de_code("UE2", "sale", Some(221), None);
    corps["label"] = json!("Libellé changé");
    corps["version"] = lu["version"].clone();
    let (s, b) = put(&m, &format!("/api/v1/vat-codes/{id}"), corps).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["reverseCharge"], true, "absent au PUT : gardé ({b})");

    // PUT sans le champ, genre changé vers une vente imposable : refus `reverseCharge`.
    let mut corps = corps_de_code("UE2", "sale", None, Some("normal"));
    corps["version"] = b["version"].clone();
    let (s, r) = put(&m, &format!("/api/v1/vat-codes/{id}"), corps).await;
    assert_eq!(s, 400, "{r}");
    assert!(r.to_string().contains("reverseCharge"), "{r}");

    // L'attribut se pose sur un code employé (221 sans attribut, employé par une facture).
    let (s, f) = post(
        &m,
        "/api/v1/invoices",
        json!({ "contactId": m.client_de, "date": "2026-03-10",
            "lines": [ligne("Prestation", "500.00", "0", m.etranger)] }),
    )
    .await;
    assert_eq!(s, 201, "{f}");
    let lu = code_de_la_liste(&m, m.etranger).await;
    let mut corps = corps_de_code("ET", "sale", Some(221), None);
    corps["label"] = lu["label"].clone();
    corps["methods"] = lu["methods"].clone();
    corps["reverseCharge"] = json!(true);
    corps["version"] = lu["version"].clone();
    let (s, b) = put(&m, &format!("/api/v1/vat-codes/{}", m.etranger), corps).await;
    assert_eq!(s, 200, "code employé : {b}");
    assert_eq!(b["reverseCharge"], true);
    assert_eq!(b["inUse"], true, "{b}");
}

/// **AC-2** — l'installation du jeu suisse ajoute le code dédié à une société qui ne l'a
/// pas : exactement un code du jeu porte l'attribut, reconnu par ses attributs.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_jeu_suisse_installe_le_code_a_l_attribut(pool: MySqlPool) {
    let c = setup(&pool).await;
    let (s, b) = envoyer(
        &c,
        reqwest::Method::POST,
        "/api/v1/vat-codes/swiss-set",
        json!({}),
    )
    .await;
    assert!(s == 200 || s == 201, "{b}");
    let (s, codes) = get(&c, "/api/v1/vat-codes").await;
    assert_eq!(s, 200, "{codes}");
    let codes = codes.as_array().expect("liste");
    assert!(codes.len() >= 31, "au moins les trente et un codes du jeu");
    let avec: Vec<&Value> = codes
        .iter()
        .filter(|c| c["reverseCharge"] == true)
        .collect();
    assert_eq!(avec.len(), 1, "un seul code à l'attribut");
    assert_eq!(avec[0]["kind"], "sale");
    assert_eq!(avec[0]["formBox"], 221);
    assert_eq!(avec[0]["rateCategory"], Value::Null);
}

/// **AC-17, RBAC inchangé** — un rôle en lecture ne modifie ni la case d'une facture ni
/// l'attribut d'un code : les refus existants.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_role_en_lecture_ne_modifie_ni_la_case_ni_l_attribut(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (s, b) = post(
        &m,
        "/api/v1/invoices",
        json!({ "contactId": m.client_de, "date": "2026-03-10",
            "lines": [ligne("Licence", "500.00", "0", m.dedie)] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let lecteur = forge_jwt(
        m.c.seeded.admin_user_id,
        "Consultation",
        m.c.seeded.company_id,
    );
    let envoyer_en_lecture = |chemin: String, corps: Value| {
        let client = m.c.client.clone();
        let url = format!("{}{chemin}", m.c.base_url);
        let jeton = lecteur.clone();
        async move {
            client
                .put(url)
                .bearer_auth(jeton)
                .json(&corps)
                .send()
                .await
                .unwrap()
                .status()
                .as_u16()
        }
    };
    let s = envoyer_en_lecture(
        format!("/api/v1/invoices/{id}"),
        json!({ "contactId": m.client_de, "date": "2026-03-10", "reverseCharge": false,
            "version": b["version"], "lines": [ligne("Licence", "500.00", "0", m.dedie)] }),
    )
    .await;
    assert_eq!(s, 403);
    let mut corps = corps_de_code("UE", "sale", Some(221), None);
    corps["reverseCharge"] = json!(false);
    corps["version"] = json!(0);
    let s = envoyer_en_lecture(format!("/api/v1/vat-codes/{}", m.dedie), corps).await;
    assert_eq!(s, 403);
    let stockee: Option<bool> =
        sqlx::query_scalar("SELECT reverse_charge FROM invoices WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stockee, None);
}
