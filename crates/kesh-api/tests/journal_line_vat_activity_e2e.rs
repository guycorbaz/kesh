//! Story 86-3b — l'activité d'une ligne d'exportation, **par HTTP** :
//!
//! - saisie (AC-3, AC-4, AC-6) : `POST` et `PUT` d'une exportation rattachée
//!   (`vat.activityId`), réponse et audit qui la portent, `PUT` qui la retire,
//!   réponse et audit d'une écriture sans activité identiques à l'octet ;
//! - refus (AC-3) : activité d'une autre société (`404 VAT_ACTIVITY_NOT_FOUND`,
//!   `details { line, id }`), les trois raisons de `400
//!   VAT_LINE_ACTIVITY_NOT_ALLOWED` (`role`, `code`, `method`), activité inactive
//!   admise ;
//! - geste « attributs de ligne » (AC-5) : poser, changer, retirer l'activité de
//!   la ligne d'exportation d'une écriture écrite par une facture, audit ; sous
//!   verrou de période, refus du gel existant ;
//! - parts des activités (AC-7) : une exportation rattachée entre au `turnover`
//!   de son activité et sort de `unallocatedExemptTurnover` ; une caducité que le
//!   majorant taisait paraît quand l'exportation est rattachée à une autre
//!   activité ;
//! - emplois d'une activité (AC-8) : `DELETE` et changement de numéro d'une
//!   activité employée par une ligne → `409 VAT_ACTIVITY_IN_USE` ;
//! - Story 86-9 (R-10) : une vente au chiffre 235 sans activité, en TDFN, avertie
//!   dès la saisie (`VAT_LINE_NOT_SERVED_BY_METHOD`), jamais refusée.
//!
//! Codes créés par genre et chiffre (jamais par un nom du jeu suisse), horloge
//! arrêtée au 15 juin 2026. Fixtures fictives.

mod common;

use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::{LineType, NewInvoice, NewInvoiceLine};
use kesh_db::repositories::invoices;
use kesh_db::test_fixtures::seed_contact_and_product;
use reqwest::Method;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::tva::{
    Annee, Ctx, code, code_erreur, d, derniere_trace, envoyer, get, inscrire, instant, poser_sql,
    setup_a, valider_sans_codes, vat,
};

fn annee(year: i32, m: VatMethod) -> Annee {
    let periodicite = if m == VatMethod::Effective {
        VatPeriodicity::Quarterly
    } else {
        VatPeriodicity::HalfYearly
    };
    (year, m, periodicite, VatConsideration::Agreed)
}

/// Le montage : horloge au 15 juin 2026 ; 2022 en effective, 2023 à 2026 en
/// TDFN.
async fn montage(pool: &MySqlPool) -> Ctx {
    let c = setup_a(pool, Some(instant("2026-06-15T10:00:00Z"))).await;
    let mut annees = vec![annee(2022, VatMethod::Effective)];
    annees.extend((2023..=2026).map(|y| annee(y, VatMethod::NetTaxRate)));
    inscrire(pool, c.seeded.company_id, d(2022, 1, 1), &annees).await;
    c
}

/// Une activité posée par SQL dans la société `company_id` ; rend son identifiant.
async fn activite(pool: &MySqlPool, company_id: i64, numero: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, ?, 'Activité fictive') RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une vente sans TVA (base seule) au jour `date`, codée `x` ; `activite` posée
/// sur la ligne de base.
fn exportation(c: &Ctx, date: &str, x: i64, montant: &str, activite: Option<i64>) -> Value {
    let a = &c.seeded.accounts;
    let mut v = vat(x, "base", 1);
    if let Some(id) = activite {
        v["activityId"] = json!(id);
    }
    json!({
        "entryDate": date,
        "journal": "OD",
        "description": format!("exportation {date}"),
        "lines": [
            { "accountId": a["1100"], "debit": montant, "credit": "0" },
            { "accountId": a["3000"], "debit": "0", "credit": montant, "vat": v },
        ],
    })
}

/// Le code d'erreur, `details.reason` et `details.line` d'un refus.
fn refus(b: &Value) -> (&str, Value, Value) {
    (
        code_erreur(b),
        b["error"]["details"]["reason"].clone(),
        b["error"]["details"]["line"].clone(),
    )
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn saisie_d_une_exportation_rattachee(pool: MySqlPool) {
    let c = montage(&pool).await;
    let cid = c.seeded.company_id;
    let a = activite(&pool, cid, "11111").await;
    let b = activite(&pool, cid, "22222").await;
    let exo = code(&pool, cid, ("EXO", "CH"), "sale", Some(220), None).await;

    // POST : 201, la réponse et l'audit portent l'activité.
    let (s, r) = envoyer(
        &c,
        Method::POST,
        "/api/v1/journal-entries",
        exportation(&c, "2025-03-02", exo, "100.00", Some(a)),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["lines"][1]["vat"]["activityId"], a, "{r}");
    let id = r["id"].as_i64().unwrap();
    let (action, _, _, details) = derniere_trace(&pool).await;
    assert_eq!(action, "journal_entry.created");
    assert_eq!(details["lines"][1]["vat"]["activityId"], a, "{details}");
    let (s, lu) = get(&c, &format!("/api/v1/journal-entries/{id}")).await;
    assert_eq!(
        (s, lu["lines"][1]["vat"]["activityId"].clone()),
        (200, json!(a))
    );

    // PUT : l'activité change ; puis un PUT qui ne l'envoie pas la retire.
    let mut put = exportation(&c, "2025-03-02", exo, "100.00", Some(b));
    put["version"] = r["version"].clone();
    let (s, r) = envoyer(
        &c,
        Method::PUT,
        &format!("/api/v1/journal-entries/{id}"),
        put,
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["lines"][1]["vat"]["activityId"], b);
    let (action, _, _, details) = derniere_trace(&pool).await;
    assert_eq!(action, "journal_entry.updated");
    assert_eq!(details["before"]["lines"][1]["vat"]["activityId"], a);
    assert_eq!(details["after"]["lines"][1]["vat"]["activityId"], b);
    let mut put = exportation(&c, "2025-03-02", exo, "100.00", None);
    put["version"] = r["version"].clone();
    let (s, r) = envoyer(
        &c,
        Method::PUT,
        &format!("/api/v1/journal-entries/{id}"),
        put,
    )
    .await;
    assert_eq!(s, 200, "{r}");
    // Sans activité : `vat` identique à l'octet (aucune clé `activityId`).
    assert_eq!(
        r["lines"][1]["vat"],
        json!({ "codeId": exo, "role": "base", "group": 1 })
    );
    let (_, _, _, details) = derniere_trace(&pool).await;
    assert_eq!(
        details["after"]["lines"][1]["vat"],
        json!({ "codeId": exo, "role": "base", "group": 1 }),
        "{details}"
    );

    // Une activité inactive est admise (signaler, jamais bloquer).
    sqlx::query("UPDATE vat_activities SET active = FALSE WHERE id = ?")
        .bind(a)
        .execute(&pool)
        .await
        .unwrap();
    let (s, r) = envoyer(
        &c,
        Method::POST,
        "/api/v1/journal-entries",
        exportation(&c, "2025-04-02", exo, "50.00", Some(a)),
    )
    .await;
    assert_eq!(
        (s, r["lines"][1]["vat"]["activityId"].clone()),
        (201, json!(a)),
        "{r}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_de_l_activite_d_une_ligne(pool: MySqlPool) {
    let c = montage(&pool).await;
    let cid = c.seeded.company_id;
    let a = activite(&pool, cid, "11111").await;
    let exo = code(&pool, cid, ("EXO", "CH"), "sale", Some(220), None).await;
    let c221 = code(&pool, cid, ("E221", "CH"), "sale", Some(221), None).await;

    // Une activité d'une autre société → 404, `details { line, id }`.
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let etrangere = activite(&pool, autre, "11111").await;
    for id in [etrangere, a + 10_000] {
        let (s, r) = envoyer(
            &c,
            Method::POST,
            "/api/v1/journal-entries",
            exportation(&c, "2025-03-02", exo, "100.00", Some(id)),
        )
        .await;
        assert_eq!((s, code_erreur(&r)), (404, "VAT_ACTIVITY_NOT_FOUND"), "{r}");
        assert_eq!(r["error"]["details"], json!({ "line": 2, "id": id }), "{r}");
    }

    // Raison `code` : un code au chiffre 221.
    let (s, r) = envoyer(
        &c,
        Method::POST,
        "/api/v1/journal-entries",
        exportation(&c, "2025-03-02", c221, "100.00", Some(a)),
    )
    .await;
    assert_eq!(s, 400, "{r}");
    assert_eq!(
        refus(&r),
        ("VAT_LINE_ACTIVITY_NOT_ALLOWED", json!("code"), json!(2))
    );
    // Raison `method` : la même exportation en 2022 (effective).
    let (s, r) = envoyer(
        &c,
        Method::POST,
        "/api/v1/journal-entries",
        exportation(&c, "2022-03-02", exo, "100.00", Some(a)),
    )
    .await;
    assert_eq!(s, 400, "{r}");
    assert_eq!(
        refus(&r),
        ("VAT_LINE_ACTIVITY_NOT_ALLOWED", json!("method"), json!(2))
    );
    // Raison `role` : une ligne de TVA (en effective, où elle est admise par les
    // contrôles existants) qui porte l'activité.
    let ac = &c.seeded.accounts;
    let corps = json!({
        "entryDate": "2022-03-02", "journal": "OD", "description": "ligne de TVA",
        "lines": [
            { "accountId": ac["1100"], "debit": "110.00", "credit": "0" },
            { "accountId": ac["3000"], "debit": "0", "credit": "100.00", "vat": vat(exo, "base", 1) },
            { "accountId": c.tva_due, "debit": "0", "credit": "10.00",
              "vat": { "codeId": exo, "role": "tax", "group": 1, "activityId": a } },
        ],
    });
    let (s, r) = envoyer(&c, Method::POST, "/api/v1/journal-entries", corps).await;
    assert_eq!(s, 400, "{r}");
    assert_eq!(
        refus(&r),
        ("VAT_LINE_ACTIVITY_NOT_ALLOWED", json!("role"), json!(3))
    );
    // Aucune écriture n'a été posée.
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE vat_activity_id IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0);
}

/// Une facture client validée en 2025 (taux 0), écriture sans code ; rend
/// `(écriture, version, ligne de produit)`.
async fn facture_validee(pool: &MySqlPool, c: &Ctx) -> (i64, i64, i64) {
    let cid = c.seeded.company_id;
    let (contact, _) = seed_contact_and_product(pool, cid).await.unwrap();
    let (inv, _) = invoices::create(
        pool,
        Acteur::utilisateur(c.seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: cid,
            contact_id: contact,
            date: d(2025, 3, 10),
            due_date: None,
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: LineType::Priced,
                description: "Prestation à l'étranger".into(),
                quantity: dec!(1),
                unit_price: dec!(250.00),
                vat_rate: dec!(0),
            }],
        },
    )
    .await
    .expect("facture");
    let v = valider_sans_codes(pool, cid, inv.id, c.seeded.admin_user_id).await;
    let entry = v.journal_entry.entry;
    let produit = v
        .journal_entry
        .lines
        .iter()
        .find(|l| l.credit > rust_decimal::Decimal::ZERO)
        .expect("ligne de produit")
        .id;
    (entry.id, i64::from(entry.version), produit)
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_geste_rattache_apres_coup_une_exportation_facturee(pool: MySqlPool) {
    let c = montage(&pool).await;
    let cid = c.seeded.company_id;
    let a = activite(&pool, cid, "11111").await;
    let b = activite(&pool, cid, "22222").await;
    let exo = code(&pool, cid, ("EXO", "CH"), "sale", Some(220), None).await;
    let (id, mut version, ligne) = facture_validee(&pool, &c).await;
    let chemin = format!("/api/v1/journal-entries/{id}/line-attributes");
    let geste = |version: i64, activite: Option<i64>| {
        let mut v = vat(exo, "base", 1);
        if let Some(x) = activite {
            v["activityId"] = json!(x);
        }
        json!({ "version": version, "lines": [ { "lineId": ligne, "vat": v } ] })
    };

    // Poser (code et activité), changer l'activité seule, la retirer.
    for (activite, attendue) in [
        (Some(a), json!(a)),
        (Some(b), json!(b)),
        (None, Value::Null),
    ] {
        let (s, r) = envoyer(&c, Method::PATCH, &chemin, geste(version, activite)).await;
        assert_eq!(s, 200, "{activite:?} : {r}");
        let l = r["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["id"] == ligne)
            .unwrap();
        assert_eq!(l["vat"]["activityId"], attendue, "{r}");
        version = r["version"].as_i64().unwrap();
        let (action, _, _, details) = derniere_trace(&pool).await;
        assert_eq!(action, "journal_entry.line_attributes_changed");
        let apres = details["after"]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["vat"]["codeId"] == exo)
            .unwrap()
            .clone();
        assert_eq!(apres["vat"]["activityId"], attendue, "{details}");
    }
    // Rien à faire : la même activité reposée ne change pas la version.
    let (s, r) = envoyer(&c, Method::PATCH, &chemin, geste(version, None)).await;
    assert_eq!((s, r["version"].as_i64()), (200, Some(version)), "{r}");

    // Sous verrou de période : le refus du gel existant, même accusé.
    sqlx::query("UPDATE companies SET books_locked_through = '2025-03-31' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let mut corps = geste(version, Some(a));
    corps["acknowledgeClosedPeriods"] = json!(true);
    let (s, r) = envoyer(&c, Method::PATCH, &chemin, corps).await;
    assert_eq!((s, code_erreur(&r)), (400, "PERIOD_LOCKED"), "{r}");
}

/// Une vente TVA comprise de `montant`, codée `x` en `base`, au 1er juillet de
/// `annee` ; rend l'identifiant de la ligne de base.
async fn vente_sql(c: &Ctx, annee: i32, x: i64, montant: &str) -> i64 {
    let a = &c.seeded.accounts;
    poser_sql(
        c,
        d(annee, 7, 1),
        &[
            (a["1100"], montant, "0", None),
            (a["3000"], "0", montant, Some((x, "base", 1))),
        ],
    )
    .await[1]
}

async fn rattacher(pool: &MySqlPool, lignes: &[i64], activite: Option<i64>) {
    for l in lignes {
        sqlx::query("UPDATE journal_entry_lines SET vat_activity_id = ? WHERE id = ?")
            .bind(activite)
            .bind(l)
            .execute(pool)
            .await
            .unwrap();
    }
}

async fn parts(c: &Ctx, year: i32) -> Value {
    let (s, b) = get(c, &format!("/api/v1/vat-activities/shares?year={year}")).await;
    assert_eq!(s, 200, "{b}");
    b
}

/// Code d'activité `nom` posé par SQL (TDFN seulement).
async fn code_d_activite(pool: &MySqlPool, cid: i64, nom: &str, act: i64) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate, activity_id) \
         VALUES (?, ?, 'Libellé fictif', 'sale', 'normal', FALSE, TRUE, TRUE, ?) RETURNING id",
    )
    .bind(cid)
    .bind(nom)
    .bind(act)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_parts_comptent_l_exportation_rattachee(pool: MySqlPool) {
    let c = montage(&pool).await;
    let cid = c.seeded.company_id;
    let a = activite(&pool, cid, "11111").await;
    let b = activite(&pool, cid, "22222").await;
    let xa = code_d_activite(&pool, cid, "ACTA", a).await;
    let xb = code_d_activite(&pool, cid, "ACTB", b).await;
    let exo = code(&pool, cid, ("EXO", "CH"), "sale", Some(220), None).await;
    // A : 8 % du total, taux propre (2,10) ; B : 82 %, taux propre ; exportations :
    // 10 % non ventilées. Le majorant de A (8 + 10) tait sa caducité.
    let mut exportations = Vec::new();
    for y in 2023..=2025 {
        vente_sql(&c, y, xa, "8.00").await;
        vente_sql(&c, y, xb, "82.00").await;
        exportations.push(vente_sql(&c, y, exo, "10.00").await);
    }
    for (act, taux) in [(a, "2.10"), (b, "6.20")] {
        sqlx::query(
            "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate, own_rate) \
             VALUES (?, ?, 2026, 'net_tax_rate', ?, TRUE)",
        )
        .bind(cid)
        .bind(act)
        .bind(taux)
        .execute(&pool)
        .await
        .unwrap();
    }
    let r = parts(&c, 2026).await;
    assert_eq!(r["years"][2]["unallocatedExemptTurnover"], "10.00", "{r}");
    assert_eq!(r["activities"][0]["shares"][2]["turnover"], "8.00", "{r}");
    assert_eq!(
        r["warnings"],
        json!([]),
        "le majorant tait la caducité : {r}"
    );

    // Rattachées à A : elles entrent à son `turnover` et sortent de « non ventilées ».
    rattacher(&pool, &exportations, Some(a)).await;
    let r = parts(&c, 2026).await;
    assert_eq!(r["years"][2]["unallocatedExemptTurnover"], "0.00", "{r}");
    assert_eq!(r["years"][2]["exemptTurnover"], "10.00", "{r}");
    assert_eq!(r["activities"][0]["shares"][2]["turnover"], "18.00", "{r}");
    assert_eq!(r["warnings"], json!([]), "{r}");

    // Rattachées à B : la caducité de A, désormais certaine, paraît.
    rattacher(&pool, &exportations, Some(b)).await;
    let r = parts(&c, 2026).await;
    assert_eq!(r["activities"][1]["shares"][2]["turnover"], "92.00", "{r}");
    assert_eq!(
        r["warnings"],
        json!([{ "code": "VAT_NET_RATE_LAPSED", "activityId": a, "firstYear": 2023,
                 "lastYear": 2025, "lapsedFrom": 2026 }]),
        "{r}"
    );

    // Sonde : détachées, elles reviennent à « non ventilées », la caducité se tait.
    rattacher(&pool, &exportations, None).await;
    let r = parts(&c, 2026).await;
    assert_eq!(r["years"][2]["unallocatedExemptTurnover"], "10.00", "{r}");
    assert_eq!(r["warnings"], json!([]), "{r}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_activite_employee_par_une_ligne(pool: MySqlPool) {
    let c = montage(&pool).await;
    let cid = c.seeded.company_id;
    let a = activite(&pool, cid, "11111").await;
    let exo = code(&pool, cid, ("EXO", "CH"), "sale", Some(220), None).await;
    let chemin = format!("/api/v1/vat-activities/{a}");
    let (_, lue) = get(&c, &chemin).await;
    assert_eq!(lue["inUse"], false, "{lue}");
    let (s, r) = envoyer(
        &c,
        Method::POST,
        "/api/v1/journal-entries",
        exportation(&c, "2025-03-02", exo, "100.00", Some(a)),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    let (_, lue) = get(&c, &chemin).await;
    assert_eq!(lue["inUse"], true, "{lue}");
    // Le numéro ne change pas.
    let (s, r) = envoyer(
        &c,
        Method::PUT,
        &chemin,
        json!({ "activityNumber": "54321", "label": "Activité fictive", "active": true,
                "version": 0 }),
    )
    .await;
    assert_eq!((s, code_erreur(&r)), (409, "VAT_ACTIVITY_IN_USE"), "{r}");
    assert_eq!(r["error"]["details"]["id"], a);
    // Elle ne se supprime pas.
    let (s, r) = envoyer(&c, Method::DELETE, &chemin, json!({ "version": 0 })).await;
    assert_eq!((s, code_erreur(&r)), (409, "VAT_ACTIVITY_IN_USE"), "{r}");
    // Une ligne d'une autre société ne l'emploie pas : la même activité, sans
    // ligne de la société, se supprime.
    sqlx::query("UPDATE journal_entry_lines SET vat_activity_id = NULL")
        .execute(&pool)
        .await
        .unwrap();
    let (s, r) = envoyer(&c, Method::DELETE, &chemin, json!({ "version": 0 })).await;
    assert_eq!(s, 204, "{r}");
}

/// Story 86-9 (R-10 ; revue d'intégration de 86-5a1, LOW-5) — un code de vente
/// au chiffre fixe 235, valide en TDFN et sans activité, est **accepté** à la
/// création (aucun refus neuf), mais une ligne `base` de ce code dans une année
/// en TDFN est **avertie** dès la saisie (`POST`, audit) et au geste
/// « attributs de ligne » — le formulaire de la période la refuserait
/// (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, bloquant) : l'avertissement de la
/// saisie n'est plus la dernière alerte. Une vente d'activité de la même année
/// n'en reçoit aucun.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_vente_au_235_sans_activite_est_avertie_des_la_saisie_en_tdfn(pool: MySqlPool) {
    let c = montage(&pool).await;
    let cid = c.seeded.company_id;
    let (s, dim) = envoyer(
        &c,
        Method::POST,
        "/api/v1/vat-codes",
        json!({ "code": "DIMX", "label": "Diminutions fictives", "kind": "sale",
                "formBox": 235, "rateCategory": "normal",
                "methods": ["effective", "net_tax_rate"] }),
    )
    .await;
    assert_eq!(s, 201, "la création reste admise : {dim}");
    let dim = dim["id"].as_i64().unwrap();
    let a = &c.seeded.accounts;
    let diminution = |date: &str, v: Option<Value>| {
        let mut l = json!({ "accountId": a["3000"], "debit": "100.00", "credit": "0" });
        if let Some(v) = v {
            l["vat"] = v;
        }
        json!({
            "entryDate": date,
            "journal": "OD",
            "description": format!("diminution {date}"),
            "lines": [ l, { "accountId": a["1100"], "debit": "0", "credit": "100.00" } ],
        })
    };
    let attendu = json!([{ "code": "VAT_LINE_NOT_SERVED_BY_METHOD", "line": 1, "group": 1,
                           "year": 2025,
                 "method": "net_tax_rate", "reason": "sale_without_activity",
                 "variant": "reduction" }]);

    // La saisie : 201, l'avertissement, et l'audit qui le porte.
    let (s, r) = envoyer(
        &c,
        Method::POST,
        "/api/v1/journal-entries",
        diminution("2025-03-02", Some(vat(dim, "base", 1))),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["warnings"], attendu, "{r}");
    let (action, _, _, details) = derniere_trace(&pool).await;
    assert_eq!(action, "journal_entry.created");
    assert_eq!(details["vatWarnings"], attendu, "{details}");

    // Le geste « attributs de ligne » sur une écriture sans code : 200 et le
    // même avertissement.
    let (s, r) = envoyer(
        &c,
        Method::POST,
        "/api/v1/journal-entries",
        diminution("2025-03-03", None),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    let ligne = r["lines"][0]["id"].as_i64().unwrap();
    let (s, g) = envoyer(
        &c,
        Method::PATCH,
        &format!("/api/v1/journal-entries/{}/line-attributes", r["id"]),
        json!({ "version": r["version"], "lines": [ { "lineId": ligne, "vat": vat(dim, "base", 1) } ] }),
    )
    .await;
    assert_eq!(s, 200, "{g}");
    assert_eq!(g["warnings"], attendu, "{g}");

    // En contre-prestations reçues, l'avertissement est le même : il ne lit que
    // la méthode de l'année.
    let mode = |m: &'static str| {
        let pool = pool.clone();
        async move {
            let recu = m == "received";
            sqlx::query(
                "UPDATE vat_years SET consideration = ?, received_authorized_on = ?, \
                 afc_reference = ? WHERE company_id = ? AND year = 2025",
            )
            .bind(m)
            .bind(recu.then_some("2024-12-01"))
            .bind(recu.then_some("Décision fictive"))
            .bind(cid)
            .execute(&pool)
            .await
            .unwrap();
        }
    };
    mode("received").await;
    let (s, r) = envoyer(
        &c,
        Method::POST,
        "/api/v1/journal-entries",
        diminution("2025-03-04", Some(vat(dim, "base", 1))),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["warnings"], attendu, "{r}");
    mode("agreed").await;

    // Le formulaire du semestre ne compte pas ces lignes : son avertissement
    // bloquant les nomme (la saisie n'a fait que l'annoncer).
    let (_, f) = get(&c, "/api/v1/vat-periods/2025/1/form").await;
    assert!(
        f.to_string().contains("VAT_FORM_LINE_NOT_SERVED_BY_METHOD"),
        "{f}"
    );

    // Sonde : une vente d'activité de la même année n'est pas avertie.
    let act = activite(&pool, cid, "33333").await;
    let x = code_d_activite(&pool, cid, "ACTX", act).await;
    sqlx::query(
        "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate, own_rate) \
         VALUES (?, ?, 2025, 'net_tax_rate', '6.20', TRUE)",
    )
    .bind(cid)
    .bind(act)
    .execute(&pool)
    .await
    .unwrap();
    let (s, r) = envoyer(
        &c,
        Method::POST,
        "/api/v1/journal-entries",
        json!({
            "entryDate": "2025-03-04",
            "journal": "OD",
            "description": "vente d'activité",
            "lines": [
                { "accountId": a["1100"], "debit": "100.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00",
                  "vat": vat(x, "base", 1) },
            ],
        }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    assert!(r["warnings"].as_array().is_none_or(Vec::is_empty), "{r}");
}
