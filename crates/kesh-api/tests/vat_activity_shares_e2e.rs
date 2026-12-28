//! Story 86-3 (AC-11) — `GET /api/v1/vat-activities/shares?year=`, **par HTTP** :
//! forme exacte de la réponse, refus de forme nommant `year`, rôles (Consultation,
//! clé d'API, sans authentification), isolation entre sociétés, coexistence avec
//! `/vat-activities/{id}`, méthode de l'année (effective, taux forfaitaire, TDFN),
//! deux et trois années closes, caducité, base (exportation 220, transfert 225,
//! prestation exclue), année en cours non comptée. Aucune écriture, aucune trace.
//!
//! Lignes posées par SQL (`poser_sql`), horloge arrêtée au 15 juin 2026 (année en
//! cours : 2026). Fixtures fictives.

mod common;

use kesh_api::auth::password::hash_password;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::tva::{
    Annee, Ctx, code_erreur, d, forge_jwt, get, get_avec, inscrire, instant, nombre_de_traces,
    poser_sql, setup_a,
};

fn tdfn(year: i32) -> Annee {
    (
        year,
        VatMethod::NetTaxRate,
        VatPeriodicity::HalfYearly,
        VatConsideration::Agreed,
    )
}

fn methode(year: i32, m: VatMethod) -> Annee {
    let periodicite = if m == VatMethod::Effective {
        VatPeriodicity::Quarterly
    } else {
        VatPeriodicity::HalfYearly
    };
    (year, m, periodicite, VatConsideration::Agreed)
}

/// Le montage : horloge au 15 juin 2026, société inscrite dès 2022.
async fn montage(pool: &MySqlPool, annees: &[Annee]) -> Ctx {
    let c = setup_a(pool, Some(instant("2026-06-15T10:00:00Z"))).await;
    inscrire(pool, c.seeded.company_id, d(2022, 1, 1), annees).await;
    c
}

/// Une activité posée par SQL ; rend son identifiant.
async fn activite(c: &Ctx, numero: &str, libelle: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) VALUES (?, ?, ?) \
         RETURNING id",
    )
    .bind(c.seeded.company_id)
    .bind(numero)
    .bind(libelle)
    .fetch_one(&c.pool)
    .await
    .unwrap()
}

/// Un code de vente : d'activité (`activite`), ou au chiffre `chiffre`.
async fn code(c: &Ctx, nom: &str, activite: Option<i64>, chiffre: Option<i16>) -> i64 {
    let categorie = activite.map(|_| "normal");
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate, activity_id) \
         VALUES (?, ?, 'Libellé fictif', 'sale', ?, ?, ?, TRUE, TRUE, ?) RETURNING id",
    )
    .bind(c.seeded.company_id)
    .bind(nom)
    .bind(chiffre)
    .bind(categorie)
    .bind(activite.is_none())
    .bind(activite)
    .fetch_one(&c.pool)
    .await
    .unwrap()
}

/// Une vente TVA comprise de `montant`, codée `x` en `base`, au 1er juillet de `annee`.
async fn vente(c: &Ctx, annee: i32, x: i64, montant: &str) {
    let a = &c.seeded.accounts;
    poser_sql(
        c,
        d(annee, 7, 1),
        &[
            (a["1100"], montant, "0", None),
            (a["3000"], "0", montant, Some((x, "base", 1))),
        ],
    )
    .await;
}

/// Le taux net d'une activité pour une année, posé par SQL.
async fn taux_net(c: &Ctx, activite: i64, annee: i32, method: &str, propre: bool) {
    sqlx::query(
        "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate, own_rate) \
         VALUES (?, ?, ?, ?, 6.20, ?)",
    )
    .bind(c.seeded.company_id)
    .bind(activite)
    .bind(annee)
    .bind(method)
    .bind(propre)
    .execute(&c.pool)
    .await
    .unwrap();
}

async fn parts(c: &Ctx, year: i32) -> Value {
    let (s, b) = get(c, &format!("/api/v1/vat-activities/shares?year={year}")).await;
    assert_eq!(s, 200, "{b}");
    b
}

fn codes(b: &Value) -> Vec<&str> {
    b["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["code"].as_str().unwrap())
        .collect()
}

/// Deux activités 89/11 (taux non propre pour B) et une exportation de 5 sur
/// trois années closes en TDFN : forme exacte, dépassement régulier dès 2026.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn forme_exacte_et_depassement_regulier(pool: MySqlPool) {
    let c = montage(&pool, &[tdfn(2023), tdfn(2024), tdfn(2025), tdfn(2026)]).await;
    let a = activite(&c, "11111", "Conseil").await;
    let b = activite(&c, "22222", "Formation").await;
    let xa = code(&c, "ACTA", Some(a), None).await;
    let xb = code(&c, "ACTB", Some(b), None).await;
    let exo = code(&c, "EXO", None, Some(220)).await;
    for y in 2023..=2025 {
        vente(&c, y, xa, "89.00").await;
        vente(&c, y, xb, "11.00").await;
        vente(&c, y, exo, "5.00").await;
    }
    taux_net(&c, a, 2026, "net_tax_rate", true).await;
    taux_net(&c, b, 2026, "net_tax_rate", false).await;
    let traces = nombre_de_traces(&pool).await;
    let r = parts(&c, 2026).await;
    let annee = |y: i32, counted: bool, provisional: bool, chiffres: bool| {
        let (act, exo, tot) = if chiffres {
            ("100.00", "5.00", "105.00")
        } else {
            ("0.00", "0.00", "0.00")
        };
        json!({ "year": y, "method": "net_tax_rate", "provisional": provisional,
                "counted": counted, "activitiesTurnover": act, "exemptTurnover": exo,
                "unallocatedExemptTurnover": exo, "notificationProcedureTurnover": "0.00",
                "total": tot })
    };
    let part = |y: i32, turnover: &str, share: Value| json!({ "year": y, "turnover": turnover, "sharePct": share });
    assert_eq!(
        r,
        json!({
            "year": 2026, "method": "net_tax_rate", "provisional": true,
            "thresholdPct": "10.00", "periodsBeforeLapse": 3,
            "years": [annee(2023, true, false, true), annee(2024, true, false, true),
                      annee(2025, true, false, true), annee(2026, false, true, false)],
            "activities": [
                { "activityId": a, "activityNumber": "11111", "label": "Conseil", "active": true,
                  "netRate": { "rate": "6.20", "method": "net_tax_rate", "ownRate": true },
                  "shares": [part(2023, "89.00", json!("84.76")), part(2024, "89.00", json!("84.76")),
                             part(2025, "89.00", json!("84.76")), part(2026, "0.00", Value::Null)] },
                { "activityId": b, "activityNumber": "22222", "label": "Formation", "active": true,
                  "netRate": { "rate": "6.20", "method": "net_tax_rate", "ownRate": false },
                  "shares": [part(2023, "11.00", json!("10.48")), part(2024, "11.00", json!("10.48")),
                             part(2025, "11.00", json!("10.48")), part(2026, "0.00", Value::Null)] },
            ],
            "warnings": [{ "code": "VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD", "activityId": b,
                           "firstYear": 2023, "lastYear": 2025, "rateRequiredFrom": 2026 }],
        })
    );
    assert_eq!(nombre_de_traces(&pool).await, traces, "aucune trace");
    // Coexistence avec `/vat-activities/{id}`.
    let (s, un) = get(&c, &format!("/api/v1/vat-activities/{a}")).await;
    assert_eq!(
        (s, un["activityNumber"].clone()),
        (200, json!("11111")),
        "{un}"
    );
}

/// Deux années closes seulement au-delà du seuil → rien ; caducité d'un taux
/// propre sous le seuil trois années closes → `VAT_NET_RATE_LAPSED`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_annees_rien_et_caducite(pool: MySqlPool) {
    let c = montage(&pool, &[tdfn(2023), tdfn(2024), tdfn(2025), tdfn(2026)]).await;
    let a = activite(&c, "11111", "Conseil").await;
    let b = activite(&c, "22222", "Formation").await;
    let xa = code(&c, "ACTA", Some(a), None).await;
    let xb = code(&c, "ACTB", Some(b), None).await;
    // 2023 : B sous le seuil ; 2024, 2025 : B au-delà (deux années seulement).
    for (y, montant_b) in [(2023, "5.00"), (2024, "11.00"), (2025, "11.00")] {
        vente(&c, y, xa, "89.00").await;
        vente(&c, y, xb, montant_b).await;
    }
    taux_net(&c, a, 2026, "net_tax_rate", true).await;
    taux_net(&c, b, 2026, "net_tax_rate", false).await;
    assert_eq!(parts(&c, 2026).await["warnings"], json!([]));
    // Une troisième activité au taux propre (valeur différente) sous le seuil.
    let t = activite(&c, "33333", "Location").await;
    let xt = code(&c, "ACTT", Some(t), None).await;
    for y in 2023..=2025 {
        vente(&c, y, xt, "1.00").await;
    }
    sqlx::query(
        "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate, own_rate) \
         VALUES (?, ?, 2026, 'net_tax_rate', 2.10, TRUE)",
    )
    .bind(c.seeded.company_id)
    .bind(t)
    .execute(&pool)
    .await
    .unwrap();
    let r = parts(&c, 2026).await;
    assert_eq!(
        r["warnings"],
        json!([{ "code": "VAT_NET_RATE_LAPSED", "activityId": t, "firstYear": 2023,
                 "lastYear": 2025, "lapsedFrom": 2026 }]),
        "{r}"
    );
}

/// En effective : `200`, aucun avertissement ; au taux forfaitaire, activité à
/// 30 % sans taux propre trois années : parts, aucun avertissement ; la même en
/// TDFN : l'avertissement (sonde positive).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn methode_de_l_annee(pool: MySqlPool) {
    let c = montage(
        &pool,
        &[
            methode(2022, VatMethod::Effective),
            methode(2023, VatMethod::FlatRate),
            methode(2024, VatMethod::FlatRate),
            methode(2025, VatMethod::FlatRate),
        ],
    )
    .await;
    sqlx::query("UPDATE companies SET org_type = 'Association' WHERE id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let a = activite(&c, "11111", "Conseil").await;
    let b = activite(&c, "22222", "Formation").await;
    let xa = code(&c, "ACTA", Some(a), None).await;
    let xb = code(&c, "ACTB", Some(b), None).await;
    for y in 2023..=2025 {
        vente(&c, y, xa, "70.00").await;
        vente(&c, y, xb, "30.00").await;
    }
    // A a son taux propre (TDFN) pour 2025 : seule B, sans taux, sera avertie en TDFN.
    taux_net(&c, a, 2025, "net_tax_rate", true).await;
    let r = parts(&c, 2022).await;
    assert_eq!(
        (r["method"].clone(), r["warnings"].clone()),
        (json!("effective"), json!([]))
    );
    let r = parts(&c, 2025).await;
    assert_eq!(r["method"], "flat_rate");
    assert_eq!(r["warnings"], json!([]), "{r}");
    assert_eq!(r["activities"][1]["shares"][2]["sharePct"], "30.00");
    // Sonde : les mêmes années en TDFN.
    sqlx::query(
        "UPDATE vat_years SET method = 'net_tax_rate' WHERE company_id = ? AND year >= 2023",
    )
    .bind(c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let r = parts(&c, 2025).await;
    assert_eq!(codes(&r), vec!["VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD"], "{r}");
    // Année demandée close : la chaîne finit à elle, effet l'année suivante.
    assert_eq!(r["warnings"][0]["rateRequiredFrom"], 2026);
    assert_eq!(r["provisional"], false);
}

/// La base : une exportation (220) et un transfert (225) entrent au total, une
/// prestation exclue (230) n'entre pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_base_des_parts(pool: MySqlPool) {
    let c = montage(&pool, &[tdfn(2025)]).await;
    let a = activite(&c, "11111", "Conseil").await;
    let xa = code(&c, "ACTA", Some(a), None).await;
    let exo = code(&c, "EXO", None, Some(220)).await;
    let proc = code(&c, "PROC", None, Some(225)).await;
    let excl = code(&c, "EXCL", None, Some(230)).await;
    vente(&c, 2025, xa, "100.00").await;
    vente(&c, 2025, exo, "20.00").await;
    vente(&c, 2025, proc, "30.00").await;
    vente(&c, 2025, excl, "1000.00").await;
    let r = parts(&c, 2025).await;
    let y = &r["years"][2];
    assert_eq!(y["year"], 2025, "{r}");
    assert_eq!(
        (
            y["activitiesTurnover"].clone(),
            y["exemptTurnover"].clone(),
            y["unallocatedExemptTurnover"].clone(),
            y["notificationProcedureTurnover"].clone(),
            y["total"].clone()
        ),
        (
            json!("100.00"),
            json!("20.00"),
            json!("20.00"),
            json!("30.00"),
            json!("150.00")
        )
    );
    assert_eq!(r["activities"][0]["shares"][2]["sharePct"], "66.67");
}

/// Refus de forme (`year` absent, `abc`, `999`, `10000`), rôles, clé d'API, sans
/// authentification, isolation entre sociétés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_roles_et_isolation(pool: MySqlPool) {
    let c = montage(&pool, &[tdfn(2025)]).await;
    for requete in ["", "?year=", "?year=abc", "?year=999", "?year=10000"] {
        let (s, b) = get(&c, &format!("/api/v1/vat-activities/shares{requete}")).await;
        assert_eq!(s, 400, "{requete} : {b}");
        assert_eq!(code_erreur(&b), "VALIDATION_ERROR");
        assert!(
            b["error"]["message"].as_str().unwrap().contains("year"),
            "{requete} : {b}"
        );
    }
    let cid = c.seeded.company_id;
    let a = activite(&c, "11111", "Conseil").await;
    let xa = code(&c, "ACTA", Some(a), None).await;
    vente(&c, 2025, xa, "100.00").await;
    let chemin = "/api/v1/vat-activities/shares?year=2025";
    // Rôle Consultation, clé d'API.
    let consult = users::create(
        &pool,
        NewUser {
            username: "consultation".into(),
            password_hash: hash_password("password123").unwrap(),
            role: Role::Consultation,
            active: true,
            company_id: cid,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let jwt = forge_jwt(consult, "Consultation", cid);
    let (s, b) = get_avec(&c, &c.base_url, &jwt, chemin).await;
    assert_eq!(s, 200, "{b}");
    let (_, cle) =
        common::create_key_via_http(&c.client, &c.base_url, &c.admin, "lecture", "read").await;
    let (s, b) = get_avec(&c, &c.base_url, &cle, chemin).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["activities"][0]["activityId"], a);
    // Sans authentification.
    let s = c
        .client
        .get(format!("{}{chemin}", c.base_url))
        .send()
        .await
        .unwrap()
        .status()
        .as_u16();
    assert_eq!(s, 401);
    // Une autre société ne voit rien de la première.
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let u = users::create(
        &pool,
        NewUser {
            username: "autre".into(),
            password_hash: hash_password("password123").unwrap(),
            role: Role::Admin,
            active: true,
            company_id: autre,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let (s, b) = get_avec(&c, &c.base_url, &forge_jwt(u, "Admin", autre), chemin).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["activities"], json!([]), "{b}");
    assert_eq!(b["years"][2]["total"], "0.00", "{b}");
}
