//! Story 84-4a — le décompte rectificatif, côté serveur, **par HTTP** :
//! `POST /api/v1/vat-returns/{id}/reopen`, `POST /api/v1/vat-returns/{id}/corrections`,
//! le dépôt d'un rectificatif qui remplace la version rouverte, le filtre
//! `period` de la liste, le `delta` du détail, le XML de type 2.
//!
//! - AC-1 à AC-4 : la réouverture, ses refus, son effet et son audit ;
//! - AC-5, AC-6 : la concordance déposée et les `notices` ;
//! - AC-7, AC-15 : le dégel de la seule période rouverte, puis le regel ;
//! - AC-8 à AC-12 : le brouillon rectificatif, son delta, son XML ;
//! - AC-14, AC-16 : le dépôt qui remplace, l'historique ;
//! - AC-17 à AC-20 : concurrence, sociétés, rôles et clés, audit.
//!
//! Montage : `common::tva` et `common::xml_tva`. Codes créés par genre,
//! chiffre, catégorie et juridiction — aucun nom du jeu suisse. Horloge
//! arrêtée. La concordance annuelle (84-5) n'existe pas encore : elle est posée
//! par SQL, à partir d'une version déposée (montage de test seulement).
//! Fixtures fictives. Pré-requis : MariaDB démarré.

mod common;

use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::audit_traces::create_key_via_http;
use common::tva::*;

/// Les deux premiers trimestres 2025 sont terminés.
const INSTANT: &str = "2025-07-15T10:00:00Z";

/// L'instant [`INSTANT`] tel que `DATETIME(3)` le relit.
const INSTANT_SQL: &str = "2025-07-15 10:00:00.000";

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
    req(c, &c.admin, reqwest::Method::POST, chemin, Some(corps)).await
}

/// Le brouillon initial d'une période, déposé ; rend `(id, version)`.
async fn deposer_initial(c: &Ctx, period: u32) -> (i64, i64) {
    let (s, b) = post(
        c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": period }),
    )
    .await;
    assert_eq!(s, 201, "création : {b}");
    let id = b["id"].as_i64().unwrap();
    let (s, b) = deposer(c, id, b["version"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "dépôt : {b}");
    (id, b["vatReturn"]["version"].as_i64().unwrap())
}

async fn deposer(c: &Ctx, id: i64, version: i64) -> (u16, Value) {
    post(
        c,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": version, "acknowledgeStale": true }),
    )
    .await
}

async fn rouvrir(c: &Ctx, id: i64, version: i64, motif: &str) -> (u16, Value) {
    post(
        c,
        &format!("/api/v1/vat-returns/{id}/reopen"),
        json!({ "version": version, "motif": motif }),
    )
    .await
}

async fn corriger(c: &Ctx, id: i64, version: i64) -> (u16, Value) {
    post(
        c,
        &format!("/api/v1/vat-returns/{id}/corrections"),
        json!({ "version": version }),
    )
    .await
}

async fn traces(pool: &MySqlPool, action: &str) -> Vec<Value> {
    let lignes: Vec<(Vec<u8>,)> =
        sqlx::query_as("SELECT details_json FROM audit_log WHERE action = ? ORDER BY id")
            .bind(action)
            .fetch_all(pool)
            .await
            .unwrap();
    lignes
        .into_iter()
        .map(|(d,)| serde_json::from_slice(&d).unwrap())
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

/// La ligne `vat_returns` en texte, colonne par colonne, sans les colonnes
/// nommées (comparaison avant / après).
async fn ligne_sans(pool: &MySqlPool, id: i64, sauf: &[&str]) -> Vec<(String, String)> {
    let colonnes: Vec<(String,)> = sqlx::query_as(
        "SELECT COLUMN_NAME FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = DATABASE() \
         AND TABLE_NAME = 'vat_returns' ORDER BY ORDINAL_POSITION",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let mut v = Vec::new();
    for (col,) in colonnes {
        if sauf.contains(&col.as_str()) {
            continue;
        }
        let val: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT CAST(`{col}` AS CHAR) FROM vat_returns WHERE id = ?"
        )))
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();
        v.push((col, val.unwrap_or_else(|| "NULL".into())));
    }
    v
}

/// Les lignes et pièces d'une version, en texte.
async fn lignes_et_pieces(pool: &MySqlPool, id: i64) -> (Vec<String>, i64) {
    let lignes: Vec<(String,)> = sqlx::query_as(
        "SELECT CONCAT_WS('|', id, journal_entry_id, form_box, rate, amount, base_amount) \
         FROM vat_return_lines WHERE vat_return_id = ? ORDER BY id",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap();
    let pieces: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vat_return_documents WHERE vat_return_id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap();
    (lignes.into_iter().map(|(l,)| l).collect(), pieces)
}

/// Pose par SQL une concordance annuelle 2025 déposée à `filed_at`, à partir
/// de la version `modele` (son instantané et ses réglages) ; rend son id.
async fn poser_concordance(pool: &MySqlPool, modele: i64, filed_at: &str) -> i64 {
    sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, filed_at, \
         filed_by, version, created_by) \
         SELECT company_id, year, 0, '2025-01-01', '2025-12-31', 'annual', 1, 'filed', method, \
         periodicity, consideration, figures, rounding_5ct, ?, created_by, 1, created_by \
         FROM vat_returns WHERE id = ?",
    )
    .bind(filed_at)
    .bind(modele)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query_scalar("SELECT id FROM vat_returns WHERE kind = 'annual'")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// L'invariant de l'en-tête (AC-17 (6)) : au plus une version `filed` ou
/// `reopened` et au plus un brouillon par période.
async fn invariant(pool: &MySqlPool) {
    let doublons: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM (SELECT company_id, year, period, \
         SUM(status = 'filed') AS f, SUM(status = 'reopened') AS r, SUM(status = 'draft') AS b \
         FROM vat_returns GROUP BY company_id, year, period \
         HAVING f + r > 1 OR b > 1) t",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(doublons, 0, "invariant de l'en-tête rompu");
}

fn put_vente(c: &Ctx, k: &Codes, date: &str, base: &str, tva: &str, version: i64) -> Value {
    let mut v = vente(c, date, k.normal, base, tva);
    v["version"] = json!(version);
    v
}

async fn version_de_l_ecriture(c: &Ctx, id: i64) -> i64 {
    let (s, b) = get(c, &format!("/api/v1/journal-entries/{id}")).await;
    assert_eq!(s, 200, "{b}");
    b["version"].as_i64().unwrap()
}

fn codes_des_notices(b: &Value) -> Vec<String> {
    b["notices"]
        .as_array()
        .unwrap_or_else(|| panic!("notices attendues : {b}"))
        .iter()
        .map(|n| n["code"].as_str().unwrap().to_string())
        .collect()
}

// ---------------------------------------------------------------------------
// Le parcours complet : réouverture, rectificatif, dépôt (AC-4, 8, 11, 14, 15, 16, 20)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rouvrir_corriger_deposer_remplace_la_version(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let vente_t1 = saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    let avant = ligne_sans(
        &pool,
        r1,
        &[
            "status",
            "reopened_at",
            "reopened_by",
            "reopen_reason",
            "version",
            "updated_at",
        ],
    )
    .await;
    let lignes_r1 = lignes_et_pieces(&pool, r1).await;

    // AC-4 : la réouverture, motif trimé, `200` avec le détail et les notices.
    let (s, b) = rouvrir(&c, r1, v1, "  Taux erroné sur une vente  ").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["status"], "reopened");
    assert_eq!(b["reopenReason"], "Taux erroné sur une vente");
    assert_eq!(b["reopenedByLabel"], "admin");
    assert_eq!(b["version"], json!(v1 + 1));
    assert_eq!(b["notices"], json!([]));
    assert!(
        b["reopenedAt"]
            .as_str()
            .unwrap()
            .starts_with("2025-07-15T10:00:00")
    );
    // Rien d'autre ne change dans la ligne, ses lignes ni ses pièces.
    assert_eq!(
        ligne_sans(
            &pool,
            r1,
            &[
                "status",
                "reopened_at",
                "reopened_by",
                "reopen_reason",
                "version",
                "updated_at"
            ]
        )
        .await,
        avant
    );
    assert_eq!(lignes_et_pieces(&pool, r1).await, lignes_r1);
    // AC-20 : l'audit porte le motif.
    let t = traces(&pool, "vat_return.reopened").await;
    assert_eq!(t.len(), 1);
    assert_eq!(
        t[0],
        json!({
            "year": 2025, "period": 1, "revision": 1, "kind": "initial",
            "motif": "Taux erroné sur une vente", "notices": [],
            "replaced_reopened_at": null, "replaced_reopen_reason": null,
        })
    );

    // AC-7 (1) : l'écriture comptée se modifie ; une écriture codée du T1 se crée.
    let version = version_de_l_ecriture(&c, vente_t1).await;
    let (s, b) = req(
        &c,
        &c.admin,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{vente_t1}"),
        Some(put_vente(&c, &k, "2025-02-03", "1100.00", "89.10", version)),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let neuve = saisir(&c, vente(&c, "2025-03-10", k.normal, "100.00", "8.10")).await;

    // AC-8 : le rectificatif, instantané neuf, révision 2, delta.
    let (s, r) = corriger(&c, r1, v1 + 1).await;
    assert_eq!(s, 201, "{r}");
    let r2 = r["id"].as_i64().unwrap();
    for (cle, attendu) in [
        ("kind", json!("correction")),
        ("status", json!("draft")),
        ("revision", json!(2)),
        ("supersedesId", json!(r1)),
        ("periodStart", json!("2025-01-01")),
        ("periodEnd", json!("2025-03-31")),
        ("amountDue", Value::Null),
        ("notices", json!([])),
    ] {
        assert_eq!(r[cle], attendu, "{cle} : {r}");
    }
    let delta = &r["delta"];
    assert_eq!(delta["supersededId"], json!(r1));
    assert_eq!(delta["revision"], json!(2));
    assert_eq!(delta["previousRevision"], json!(1));
    assert_eq!(
        dec_de(&delta["totals"]["taxDue"]["delta"]),
        "16.2".parse().unwrap()
    );
    assert!(delta.get("amountDue").is_none());
    // La version rouverte n'est pas modifiée.
    let (_, lue) = get(&c, &format!("/api/v1/vat-returns/{r1}")).await;
    assert_eq!(lue["version"], json!(v1 + 1));
    assert_eq!(lue["delta"], Value::Null, "un initial n'a pas de delta");
    let cree = traces(&pool, "vat_return.created").await;
    let derniere = cree.last().unwrap();
    assert_eq!(derniere["supersedes_id"], json!(r1));
    assert_eq!(derniere["kind"], "correction");
    assert_eq!(derniere["revision"], 2);
    assert_eq!(derniere["notices"], json!([]));

    // AC-12 : le XML du rectificatif est de type 2.
    let (s, b) = req(
        &c,
        &c.admin,
        reqwest::Method::GET,
        &format!("/api/v1/vat-returns/{r2}/xml"),
        None,
    )
    .await;
    assert_eq!(s, 200);
    assert!(
        b.as_str().unwrap().contains("typeOfSubmission>2<"),
        "type 2 attendu"
    );

    // AC-14 : le dépôt du rectificatif remplace r1 dans la même transaction.
    let (s, b) = deposer(&c, r2, r["version"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["notices"], json!([]));
    let (_, lue) = get(&c, &format!("/api/v1/vat-returns/{r1}")).await;
    assert_eq!(lue["status"], "superseded");
    assert_eq!(lue["version"], json!(v1 + 2));
    assert_eq!(lue["reopenReason"], "Taux erroné sur une vente");
    assert_eq!(lignes_et_pieces(&pool, r1).await, lignes_r1);
    let depot = traces(&pool, "vat_return.filed").await;
    let d2 = depot.last().unwrap();
    assert_eq!(d2["supersedes_id"], json!(r1));
    assert_eq!(d2["notices"], json!([]));
    for cle in [
        "tax_due",
        "input_tax",
        "payable",
        "payable_rounded",
        "acquisition_base",
        "acquisition_tax",
    ] {
        for sous in ["previous", "current", "delta"] {
            assert!(
                d2["delta_totals"][cle][sous].is_string(),
                "{cle}.{sous} : {d2}"
            );
        }
    }
    assert_eq!(d2["delta_totals"]["tax_due"]["delta"], "16.2000");
    invariant(&pool).await;

    // AC-15 : le regel — l'écriture comptée par r1 et r2, l'écriture neuve.
    for e in [vente_t1, neuve] {
        let version = version_de_l_ecriture(&c, e).await;
        let (s, b) = req(
            &c,
            &c.admin,
            reqwest::Method::PUT,
            &format!("/api/v1/journal-entries/{e}"),
            Some(put_vente(&c, &k, "2025-02-03", "1.00", "0.08", version)),
        )
        .await;
        assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_FROZEN"), "{b}");
    }

    // AC-16 : l'historique de la période, la version remplacée lisible.
    let (s, h) = get(&c, "/api/v1/vat-returns?year=2025&period=1").await;
    assert_eq!(s, 200, "{h}");
    let periodes = h["periods"].as_array().unwrap();
    assert_eq!(periodes.len(), 1);
    assert_eq!(periodes[0]["number"], 1);
    let versions = h["returns"].as_array().unwrap();
    assert_eq!(versions.len(), 2);
    assert_eq!(versions[0]["id"], json!(r1));
    assert_eq!(versions[0]["supersededById"], json!(r2));
    assert_eq!(versions[0]["reopenReason"], "Taux erroné sur une vente");
    assert_eq!(versions[0]["reopenedByLabel"], "admin");
    assert_eq!(versions[0]["filedByLabel"], "admin");
    assert!(versions[0]["filedBy"].is_number());
    assert_eq!(versions[1]["supersedesId"], json!(r1));
    assert_eq!(versions[1]["supersededById"], Value::Null);
    assert_eq!(versions[1]["reopenedAt"], Value::Null);
    for chemin in [
        format!("/api/v1/vat-returns/{r1}"),
        format!("/api/v1/vat-returns/{r1}/lines"),
        format!("/api/v1/vat-returns/{r1}/xml"),
    ] {
        let (s, b) = req(&c, &c.admin, reqwest::Method::GET, &chemin, None).await;
        assert_eq!(s, 200, "{chemin} : {b}");
    }
    let (_, detail_r2) = get(&c, &format!("/api/v1/vat-returns/{r2}")).await;
    assert_eq!(detail_r2["delta"]["supersededId"], json!(r1));
    // Un filtre `period` hors bornes est refusé ; sans `period`, l'année entière.
    for p in ["13", "-1", "x"] {
        let (s, _) = get(&c, &format!("/api/v1/vat-returns?year=2025&period={p}")).await;
        assert_eq!(s, 400, "period={p}");
    }
    let (_, tout) = get(&c, "/api/v1/vat-returns?year=2025").await;
    assert_eq!(tout["periods"].as_array().unwrap().len(), 4);
    assert_eq!(tout["returns"][0]["supersededById"], json!(r2));
    let (_, zero) = get(&c, "/api/v1/vat-returns?year=2025&period=0").await;
    assert_eq!(zero["periods"], json!([]));
    assert_eq!(zero["returns"], json!([]));
}

// ---------------------------------------------------------------------------
// AC-12 — à chiffres égaux, les deux XML ne diffèrent que par le type
// ---------------------------------------------------------------------------

/// Remplace le contenu de chaque élément `balise` par `X`.
fn neutraliser(xml: &str, balise: &str) -> String {
    let motif = format!("{balise}>");
    let mut sortie = String::new();
    let mut reste = xml;
    while let Some(p) = reste.find(&motif) {
        let debut = p + motif.len();
        sortie.push_str(&reste[..debut]);
        let fin = reste[debut..].find('<').map_or(reste.len(), |q| debut + q);
        sortie.push('X');
        reste = &reste[fin..];
    }
    sortie.push_str(reste);
    sortie
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_xml_du_rectificatif_ne_differe_que_par_le_type(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    assert_eq!(rouvrir(&c, r1, v1, "Contrôle").await.0, 200);
    let (s, r) = corriger(&c, r1, v1 + 1).await;
    assert_eq!(s, 201, "{r}");
    let r2 = r["id"].as_i64().unwrap();
    let xml = |id: i64| {
        let c = &c;
        async move {
            let (s, b) = req(
                c,
                &c.admin,
                reqwest::Method::GET,
                &format!("/api/v1/vat-returns/{id}/xml"),
                None,
            )
            .await;
            assert_eq!(s, 200);
            b.as_str().unwrap().to_string()
        }
    };
    let (x1, x2) = (xml(r1).await, xml(r2).await);
    assert!(x1.contains("typeOfSubmission>1<"));
    assert!(x2.contains("typeOfSubmission>2<"));
    assert_ne!(x1, x2);
    let neutre = |x: &str| {
        ["typeOfSubmission", "generationTime", "businessReferenceId"]
            .iter()
            .fold(x.to_string(), |acc, b| neutraliser(&acc, b))
    };
    assert_eq!(neutre(&x1), neutre(&x2));
    // Le delta d'un rectificatif sans changement est nul.
    assert!(
        r["delta"]["totals"]["payable"]["delta"]
            .as_str()
            .unwrap()
            .parse::<rust_decimal::Decimal>()
            .unwrap()
            .is_zero()
    );
}

// ---------------------------------------------------------------------------
// AC-1, AC-2, AC-3, AC-19 — les refus de la réouverture
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_de_la_reouverture(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let cid = c.seeded.company_id;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    saisir(&c, vente(&c, "2025-05-03", k.normal, "500.00", "40.50")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;

    // AC-1 : un id inconnu rend 404 avant le contrôle du motif.
    let (s, b) = rouvrir(&c, 999_999, 1, "   ").await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"), "{b}");
    // AC-2 : motif vide, trop long.
    let (s, b) = rouvrir(&c, r1, v1, "  \t ").await;
    assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    let (s, b) = rouvrir(&c, r1, v1, &"é".repeat(501)).await;
    assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    assert_ne!(
        rouvrir(&c, r1, v1, "  ").await.1["error"]["message"],
        b["error"]["message"],
        "deux messages distincts"
    );
    // 500 scalaires exactement : admis (verrou optimiste périmé pour ne pas rouvrir).
    let (s, b) = rouvrir(&c, r1, v1 + 7, &"é".repeat(500)).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{b}"
    );
    // AC-3 : brouillon → not_filed.
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 2 }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let brouillon = b["id"].as_i64().unwrap();
    let (s, b) = rouvrir(&c, brouillon, 1, "Erreur").await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_NOT_REOPENABLE"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "reason": "not_filed", "year": 2025, "period": 2, "revision": 1 })
    );
    // Les messages des quatre raisons, comparés en fin de test (revue P1, L4).
    let mut messages = vec![b["error"]["message"].clone()];
    // Une première réouverture, puis la seconde → already_reopened (avant la version).
    assert_eq!(rouvrir(&c, r1, v1, "Erreur").await.0, 200);
    let (s, b) = rouvrir(&c, r1, v1, "Encore").await;
    assert_eq!(
        (s, b["error"]["details"]["reason"].as_str()),
        (409, Some("already_reopened")),
        "{b}"
    );
    messages.push(b["error"]["message"].clone());
    // AC-17 (2) : le brouillon rectificatif → not_filed.
    let (s, r) = corriger(&c, r1, v1 + 1).await;
    assert_eq!(s, 201, "{r}");
    let r2 = r["id"].as_i64().unwrap();
    let (s, b) = rouvrir(&c, r2, 1, "Erreur").await;
    assert_eq!(
        (s, b["error"]["details"]["reason"].as_str()),
        (409, Some("not_filed")),
        "{b}"
    );
    // Déposé, r1 est remplacée → superseded.
    assert_eq!(deposer(&c, r2, r["version"].as_i64().unwrap()).await.0, 200);
    let (s, b) = rouvrir(&c, r1, v1 + 2, "Erreur").await;
    assert_eq!(
        b["error"]["details"],
        json!({ "reason": "superseded", "year": 2025, "period": 1, "revision": 1 }),
        "{s} {b}"
    );
    // Le message nomme la dernière version déposée, la 2 (revue P1, L5).
    let message = b["error"]["message"].as_str().unwrap();
    assert!(message.contains("version 2"), "{message}");
    messages.push(b["error"]["message"].clone());
    // Une concordance → annual_not_correctable, quel que soit son statut.
    let annuel = poser_concordance(&pool, r1, INSTANT_SQL).await;
    let (s, b) = rouvrir(&c, annuel, 1, "Erreur").await;
    assert_eq!(
        (s, b["error"]["details"]["reason"].as_str()),
        (409, Some("annual_not_correctable")),
        "{b}"
    );
    messages.push(b["error"]["message"].clone());
    // Quatre messages distincts, une raison par refus ; une seule réouverture
    // tracée.
    let distincts: std::collections::BTreeSet<String> = messages
        .iter()
        .map(|m| m.as_str().unwrap().to_string())
        .collect();
    assert_eq!(distincts.len(), 4, "{messages:?}");
    assert_eq!(traces(&pool, "vat_return.reopened").await.len(), 1);

    // AC-19 : Comptable, Consultation → 403 ; clé d'API (même Admin) → 403 API_KEY_ADMIN_FORBIDDEN.
    let comptable = un_utilisateur(&pool, cid, "comptable", Role::Comptable).await;
    let lecteur = un_utilisateur(&pool, cid, "lecteur", Role::Consultation).await;
    let (r2_version,): (i64,) = sqlx::query_as("SELECT version FROM vat_returns WHERE id = ?")
        .bind(r2)
        .fetch_one(&pool)
        .await
        .unwrap();
    for jwt in [
        forge_jwt(comptable, "Comptable", cid),
        forge_jwt(lecteur, "Consultation", cid),
    ] {
        let (s, _) = req(
            &c,
            &jwt,
            reqwest::Method::POST,
            &format!("/api/v1/vat-returns/{r2}/reopen"),
            Some(json!({ "version": r2_version, "motif": "x" })),
        )
        .await;
        assert_eq!(s, 403);
    }
    let (_, cle) = create_key_via_http(&c.client, &c.base_url, &c.admin, "Clé", "read-write").await;
    let (s, b) = req(
        &c,
        &cle,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{r2}/reopen"),
        Some(json!({ "version": r2_version, "motif": "x" })),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (403, "API_KEY_ADMIN_FORBIDDEN"),
        "{b}"
    );
    // AC-18 : une autre société → 404, avant le motif.
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let autre = un_utilisateur(&pool, b_id, "autre", Role::Admin).await;
    let jwt_b = forge_jwt(autre, "Admin", b_id);
    for (chemin, corps) in [
        (
            format!("/api/v1/vat-returns/{r2}/reopen"),
            json!({ "version": r2_version, "motif": "" }),
        ),
        (
            format!("/api/v1/vat-returns/{r2}/corrections"),
            json!({ "version": r2_version }),
        ),
    ] {
        let (s, b) = req(&c, &jwt_b, reqwest::Method::POST, &chemin, Some(corps)).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (404, "VAT_RETURN_NOT_FOUND"),
            "{chemin}"
        );
    }
    for chemin in [
        format!("/api/v1/vat-returns/{r2}"),
        "/api/v1/vat-returns?year=2025&period=1".to_string(),
    ] {
        let (s, b) = req(&c, &jwt_b, reqwest::Method::GET, &chemin, None).await;
        if s == 200 {
            assert_eq!(b["returns"], json!([]), "{chemin}");
        } else {
            assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"));
        }
    }
    invariant(&pool).await;
}

// ---------------------------------------------------------------------------
// AC-8, AC-9, AC-10 — le brouillon rectificatif et ses refus
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_rectificatif_et_ses_refus(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let cid = c.seeded.company_id;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.03", "81.02")).await;
    // r1 déposé à l'arrondi de 5 centimes.
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 1, "roundPayableTo5ct": true }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let r1 = b["id"].as_i64().unwrap();
    let (s, b) = deposer(&c, r1, b["version"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{b}");
    let v1 = b["vatReturn"]["version"].as_i64().unwrap();

    // AC-8 (3) : version non rouverte → not_reopened.
    let (s, b) = corriger(&c, r1, v1).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_NOT_CORRECTABLE"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "reason": "not_reopened", "status": "filed", "kind": "initial", "revision": 1 })
    );
    // AC-8 (1) : 404 d'abord.
    let (s, b) = corriger(&c, 999_999, 1).await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"), "{b}");
    // AC-9 : `POST /` refuse `kind = correction` et un initial sur une période déposée.
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 1, "kind": "correction" }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    assert!(b["error"]["message"].as_str().unwrap().contains("kind"));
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

    assert_eq!(rouvrir(&c, r1, v1, "Erreur").await.0, 200);
    // AC-8 (4) : version périmée de la version rouverte.
    let (s, b) = corriger(&c, r1, v1).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{b}"
    );
    // AC-9 : la période rouverte n'admet pas non plus de brouillon initial.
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
    // Le rectificatif : même arrondi que la version rouverte (C-4a-15).
    let (s, r) = corriger(&c, r1, v1 + 1).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["roundPayableTo5ct"], json!(true));
    assert_eq!(r["revision"], json!(2));
    let r2 = r["id"].as_i64().unwrap();
    // AC-8 (5) : un brouillon existe déjà → VAT_RETURN_DRAFT_EXISTS de 84-3a.
    let (s, b) = corriger(&c, r1, v1 + 1).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_DRAFT_EXISTS"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["existingId"], json!(r2));
    // AC-10 : supprimer le rectificatif laisse la période rouverte ; le suivant
    // reprend la même révision.
    let (s, _) = req(
        &c,
        &c.admin,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-returns/{r2}"),
        Some(json!({ "version": r["version"] })),
    )
    .await;
    assert_eq!(s, 204);
    let (_, lue) = get(&c, &format!("/api/v1/vat-returns/{r1}")).await;
    assert_eq!(lue["status"], "reopened");
    let (s, r) = corriger(&c, r1, v1 + 1).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(r["revision"], json!(2));
    // Rôle : Consultation → 403 ; Comptable → admis (refus d'état ici).
    let lecteur = un_utilisateur(&pool, cid, "lecteur", Role::Consultation).await;
    let (s, _) = req(
        &c,
        &forge_jwt(lecteur, "Consultation", cid),
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{r1}/corrections"),
        Some(json!({ "version": v1 + 1 })),
    )
    .await;
    assert_eq!(s, 403);
    let comptable = un_utilisateur(&pool, cid, "comptable", Role::Comptable).await;
    let (s, b) = req(
        &c,
        &forge_jwt(comptable, "Comptable", cid),
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{r1}/corrections"),
        Some(json!({ "version": v1 + 1 })),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_RETURN_DRAFT_EXISTS"),
        "{b}"
    );
    invariant(&pool).await;
}

// ---------------------------------------------------------------------------
// AC-7 — le dégel de la période rouverte et d'elle seule ; AC-15 — le regel
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_degel_ne_touche_que_la_periode_rouverte(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let cid = c.seeded.company_id;
    let t1 = saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let t2 = saisir(&c, vente(&c, "2025-05-03", k.normal, "500.00", "40.50")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    deposer_initial(&c, 2).await;
    // AC-7 (4) : avant la réouverture, la cause du décompte déposé.
    let (_, e) = get(&c, &format!("/api/v1/journal-entries/{t1}")).await;
    assert_eq!(
        e["editPermission"]["amounts"]["cause"]["code"],
        "VAT_RETURN_FROZEN"
    );
    assert_eq!(rouvrir(&c, r1, v1, "Erreur").await.0, 200);
    let (_, e) = get(&c, &format!("/api/v1/journal-entries/{t1}")).await;
    assert_eq!(e["editPermission"]["amounts"]["verdict"], "allowed", "{e}");
    // AC-7 (2) : le T2 reste gelé.
    let version = version_de_l_ecriture(&c, t2).await;
    let (s, b) = req(
        &c,
        &c.admin,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{t2}"),
        Some(put_vente(&c, &k, "2025-05-03", "1.00", "0.08", version)),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_FROZEN"), "{b}");
    let (s, b) = post(
        &c,
        "/api/v1/journal-entries",
        vente(&c, "2025-05-20", k.normal, "10.00", "0.81"),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
    // AC-7 (1) : une écriture codée du T1 se crée ; le DELETE d'une comptée passe.
    let neuve = saisir(&c, vente(&c, "2025-03-20", k.normal, "10.00", "0.81")).await;
    let (s, b) = req(
        &c,
        &c.admin,
        reqwest::Method::DELETE,
        &format!("/api/v1/journal-entries/{neuve}"),
        None,
    )
    .await;
    assert!(s == 204 || s == 200, "{s} {b}");
    // AC-7 (3) : un autre gel couvre le T1 et refuse avec sa cause.
    sqlx::query("UPDATE companies SET books_locked_through = '2025-02-28' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let version = version_de_l_ecriture(&c, t1).await;
    let (s, b) = req(
        &c,
        &c.admin,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{t1}"),
        Some(put_vente(&c, &k, "2025-02-03", "2.00", "0.16", version)),
    )
    .await;
    // Sa propre cause (le verrou de période), jamais celle du décompte.
    assert_eq!((s, code_erreur(&b)), (400, "PERIOD_LOCKED"), "{b}");
    sqlx::query("UPDATE companies SET books_locked_through = NULL WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    // AC-15 (troisième écriture) : t1, comptée par r1, est dédatée au T3.
    let version = version_de_l_ecriture(&c, t1).await;
    let (s, b) = req(
        &c,
        &c.admin,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{t1}"),
        Some(put_vente(&c, &k, "2025-07-03", "1000.00", "81.00", version)),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (s, r) = corriger(&c, r1, v1 + 1).await;
    assert_eq!(s, 201, "{r}");
    let (s, b) = deposer(
        &c,
        r["id"].as_i64().unwrap(),
        r["version"].as_i64().unwrap(),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    // r1 remplacée ne gèle plus t1 (datée d'une période non déposée).
    let (_, e) = get(&c, &format!("/api/v1/journal-entries/{t1}")).await;
    assert_eq!(e["editPermission"]["amounts"]["verdict"], "allowed", "{e}");
    let version = version_de_l_ecriture(&c, t1).await;
    let (s, b) = req(
        &c,
        &c.admin,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{t1}"),
        Some(put_vente(&c, &k, "2025-07-04", "1000.00", "81.00", version)),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    // AC-7 (4) : après le dépôt du rectificatif, une ligne codée du T1 est refusée.
    let (s, b) = post(
        &c,
        "/api/v1/journal-entries",
        vente(&c, "2025-03-21", k.normal, "10.00", "0.81"),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
}

// ---------------------------------------------------------------------------
// AC-5, AC-6, AC-7 (5), AC-4 (horloge) — la concordance déposée
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_concordance_deposee_n_empeche_pas_la_reouverture(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let t2 = saisir(&c, vente(&c, "2025-05-03", k.normal, "500.00", "40.50")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    let (r2, v2) = deposer_initial(&c, 2).await;
    // La concordance déposée à l'instant même de l'horloge (borne C-4a-16).
    let annuel = poser_concordance(&pool, r1, INSTANT_SQL).await;
    // Elle compte une écriture du T2 (portée a) : copie d'une ligne de r2.
    sqlx::query(
        "INSERT INTO vat_return_lines (vat_return_id, company_id, journal_entry_id, \
         journal_entry_line_id, entry_number, entry_date, account_id, account_number, \
         vat_code_id, vat_code, rate_category, vat_role, line_amount, form_box, rate, amount, \
         base_amount) SELECT ?, company_id, journal_entry_id, journal_entry_line_id, \
         entry_number, entry_date, account_id, account_number, vat_code_id, vat_code, \
         rate_category, vat_role, line_amount, form_box, rate, amount, base_amount \
         FROM vat_return_lines WHERE vat_return_id = ? AND journal_entry_id = ?",
    )
    .bind(annuel)
    .bind(r2)
    .bind(t2)
    .execute(&pool)
    .await
    .unwrap();

    // AC-5 : la réouverture passe, avec la notice ; `reopened_at` = filed_at + 1 ms.
    let (s, b) = rouvrir(&c, r1, v1, "Erreur plus ancienne").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(codes_des_notices(&b), ["ANNUAL_RECONCILIATION_FILED"]);
    let n = &b["notices"][0];
    assert_eq!(n["params"]["year"], 2025);
    assert_eq!(n["params"]["annualReturnId"], json!(annuel));
    assert!(
        n["params"]["filedAt"]
            .as_str()
            .unwrap()
            .starts_with("2025-07-15T10:00:00")
    );
    assert_eq!(n["params"]["declaredDelta"], json!([]));
    assert!(n["message"].as_str().is_some_and(|m| !m.is_empty()));
    let (reouvert,): (String,) =
        sqlx::query_as("SELECT CAST(reopened_at AS CHAR) FROM vat_returns WHERE id = ?")
            .bind(r1)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reouvert, "2025-07-15 10:00:00.001");
    let t = traces(&pool, "vat_return.reopened").await;
    assert_eq!(t[0]["notices"], json!(["ANNUAL_RECONCILIATION_FILED"]));

    // AC-7 (5) : la concordance ne gèle pas le T1 rouvert après elle.
    let neuve = saisir(&c, vente(&c, "2025-03-10", k.normal, "100.00", "8.10")).await;
    // Le T2 (non rouvert) reste refusé, par dates et par écriture comptée.
    let (s, b) = post(
        &c,
        "/api/v1/journal-entries",
        vente(&c, "2025-05-20", k.normal, "10.00", "0.81"),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
    let version = version_de_l_ecriture(&c, t2).await;
    let (s, b) = req(
        &c,
        &c.admin,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{t2}"),
        Some(put_vente(&c, &k, "2025-05-03", "1.00", "0.08", version)),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_FROZEN"), "{b}");

    // AC-8 : le rectificatif d'une période déclarée par la concordance est permis.
    let (s, r) = corriger(&c, r1, v1 + 1).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(codes_des_notices(&r), ["ANNUAL_RECONCILIATION_FILED"]);
    assert_eq!(
        traces(&pool, "vat_return.created").await.last().unwrap()["notices"],
        json!(["ANNUAL_RECONCILIATION_FILED"])
    );
    // AC-14 : son dépôt rend la notice ; le T1 est de nouveau gelé.
    let (s, b) = deposer(
        &c,
        r["id"].as_i64().unwrap(),
        r["version"].as_i64().unwrap(),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(codes_des_notices(&b), ["ANNUAL_RECONCILIATION_FILED"]);
    assert_eq!(
        traces(&pool, "vat_return.filed").await.last().unwrap()["notices"],
        json!(["ANNUAL_RECONCILIATION_FILED"])
    );
    let (s, b) = post(
        &c,
        "/api/v1/journal-entries",
        vente(&c, "2025-03-11", k.normal, "10.00", "0.81"),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
    let _ = neuve;

    // Une concordance antérieure à l'instant : `reopened_at` = l'instant lu.
    sqlx::query("UPDATE vat_returns SET filed_at = '2025-07-15 09:00:00' WHERE id = ?")
        .bind(annuel)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(rouvrir(&c, r2, v2, "Autre").await.0, 200);
    let (reouvert,): (String,) =
        sqlx::query_as("SELECT CAST(reopened_at AS CHAR) FROM vat_returns WHERE id = ?")
            .bind(r2)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reouvert, "2025-07-15 10:00:00.000");
    invariant(&pool).await;
}

/// AC-4 : une version regelée par la concordance (C-0-16) se rouvre ; l'audit
/// garde l'instant et le motif de la réouverture remplacée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reouverture_d_une_version_regelee_garde_la_precedente(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    assert_eq!(rouvrir(&c, r1, v1, "Première").await.0, 200);
    // La regel de 84-5 (`mark_reopened_refiled_in_tx`), simulée.
    sqlx::query(
        "UPDATE vat_returns SET status = 'filed', version = version + 1, \
         reopened_at = '2025-07-01 08:00:00.000' WHERE id = ?",
    )
    .bind(r1)
    .execute(&pool)
    .await
    .unwrap();
    let (s, b) = rouvrir(&c, r1, v1 + 2, "Seconde").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["reopenReason"], "Seconde");
    let t = traces(&pool, "vat_return.reopened").await;
    assert_eq!(t.len(), 2);
    assert_eq!(t[1]["replaced_reopen_reason"], "Première");
    assert_eq!(t[1]["replaced_reopened_at"], "2025-07-01T08:00:00");
    assert_eq!(t[0]["replaced_reopen_reason"], Value::Null);
}

// ---------------------------------------------------------------------------
// AC-6 — verrou de période, exercice clos, prescriptions
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_notices_de_la_reouverture(pool: MySqlPool) {
    let (c, k) = monter_a(&pool, "2031-02-01T10:00:00Z").await;
    let cid = c.seeded.company_id;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    saisir(&c, vente(&c, "2025-05-03", k.normal, "500.00", "40.50")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    let (r2, v2) = deposer_initial(&c, 2).await;
    sqlx::query("UPDATE companies SET books_locked_through = '2025-02-15' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let (exercice,): (String,) = sqlx::query_as(
        "SELECT name FROM fiscal_years WHERE company_id = ? AND start_date <= '2025-02-01' \
         AND end_date >= '2025-02-01'",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE company_id = ? AND name = ?")
        .bind(cid)
        .bind(&exercice)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = rouvrir(&c, r1, v1, "Erreur").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        codes_des_notices(&b),
        [
            "BOOKS_LOCK_COVERS_PERIOD",
            "FISCAL_YEAR_CLOSED_IN_PERIOD",
            "PRESCRIPTION_LIKELY"
        ]
    );
    assert_eq!(
        b["notices"][0]["params"],
        json!({ "booksLockedThrough": "2025-02-15", "periodEnd": "2025-03-31" })
    );
    assert_eq!(
        b["notices"][1]["params"],
        json!({ "fiscalYearNames": [exercice] })
    );
    assert_eq!(
        b["notices"][2]["params"],
        json!({ "year": 2025, "prescribedFrom": "2031-01-01" })
    );
    // Le rectificatif et son dépôt ne rendent que les notices d'état (revue P1,
    // L3 : statut établi, exercice rouvert le temps du geste).
    let ouvrir = |statut: &'static str| {
        let (pool, exercice) = (pool.clone(), exercice.clone());
        async move {
            sqlx::query("UPDATE fiscal_years SET status = ? WHERE company_id = ? AND name = ?")
                .bind(statut)
                .bind(cid)
                .bind(exercice)
                .execute(&pool)
                .await
                .unwrap();
        }
    };
    ouvrir("Open").await;
    let (s, r) = corriger(&c, r1, v1 + 1).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(codes_des_notices(&r), ["PRESCRIPTION_LIKELY"]);
    let (s, d) = deposer(
        &c,
        r["id"].as_i64().unwrap(),
        r["version"].as_i64().unwrap(),
    )
    .await;
    assert_eq!(s, 200, "{d}");
    assert_eq!(codes_des_notices(&d), ["PRESCRIPTION_LIKELY"]);
    ouvrir("Closed").await;
    // Le verrou de période qui ne couvre plus la période : aucune notice.
    sqlx::query("UPDATE companies SET books_locked_through = '2025-03-31' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = rouvrir(&c, r2, v2, "Erreur").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        codes_des_notices(&b),
        ["FISCAL_YEAR_CLOSED_IN_PERIOD", "PRESCRIPTION_LIKELY"]
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_prescription_absolue_remplace_la_relative(pool: MySqlPool) {
    let (c, k) = monter_a(&pool, "2036-01-02T10:00:00Z").await;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    let (s, b) = rouvrir(&c, r1, v1, "Erreur").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(codes_des_notices(&b), ["PRESCRIPTION_ABSOLUTE"]);
    assert_eq!(
        b["notices"][0]["params"],
        json!({ "year": 2025, "absolutelyPrescribedFrom": "2036-01-01" })
    );
}

// ---------------------------------------------------------------------------
// AC-17 — concurrence (deux requêtes simultanées)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_reouvertures_et_deux_rectificatifs_simultanes(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    let (a, b) = tokio::join!(rouvrir(&c, r1, v1, "A"), rouvrir(&c, r1, v1, "B"));
    let mut statuts = [a.0, b.0];
    statuts.sort_unstable();
    assert_eq!(statuts, [200, 409], "{a:?} {b:?}");
    let refus = if a.0 == 409 { &a.1 } else { &b.1 };
    assert_eq!(refus["error"]["details"]["reason"], "already_reopened");
    assert_eq!(traces(&pool, "vat_return.reopened").await.len(), 1);
    invariant(&pool).await;

    let (a, b) = tokio::join!(corriger(&c, r1, v1 + 1), corriger(&c, r1, v1 + 1));
    let mut statuts = [a.0, b.0];
    statuts.sort_unstable();
    assert_eq!(statuts, [201, 409], "{a:?} {b:?}");
    let refus = if a.0 == 409 { &a.1 } else { &b.1 };
    assert_eq!(code_erreur(refus), "VAT_RETURN_DRAFT_EXISTS");
    let brouillons: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vat_returns WHERE status = 'draft'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(brouillons, 1);
    invariant(&pool).await;
}

// ---------------------------------------------------------------------------
// Revue de code P1 — M1 : l'instant et la concordance lus APRÈS les verrous
// ---------------------------------------------------------------------------

/// AC-4, AC-5, C-4a-16, AC-17 (4) « concordance d'abord » : une transaction
/// tient la sentinelle de la société et pose une concordance déposée **plus
/// tard** que l'horloge (arrêtée) du serveur ; la réouverture attend la
/// sentinelle (rang 1 de `lock_for_update_in_tx`), puis voit la concordance :
/// notice présente et `reopened_at = filed_at + 1 ms`. Si la route lisait la
/// **concordance** avant ses verrous — ou ne prenait pas ses verrous en tête
/// (mutation 9) —, la concordance, non encore validée, lui échapperait : aucune
/// notice, et `reopened_at` vaudrait l'instant de l'horloge. ⚠️ Seule la lecture
/// de la concordance est discriminante ici : l'horloge étant arrêtée, lire
/// l'instant avant ou après les verrous rend la même valeur ; l'ordre de la
/// lecture de l'instant est gardé par `la_reouverture_lit_l_instant_apres_ses_verrous`
/// (Story 84-7, horloge réglable). Ce test garde la borne `filed_at + 1 ms`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reouverture_lit_la_concordance_et_l_instant_apres_les_verrous(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    let cid = c.seeded.company_id;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;

    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::bank_accounts::acquire_company_sentinel_lock(&mut tx, cid)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, filed_at, \
         filed_by, version, created_by) \
         SELECT company_id, year, 0, '2025-01-01', '2025-12-31', 'annual', 1, 'filed', method, \
         periodicity, consideration, figures, rounding_5ct, '2025-07-15 10:00:05.000', \
         created_by, 1, created_by FROM vat_returns WHERE id = ?",
    )
    .bind(r1)
    .execute(&mut *tx)
    .await
    .unwrap();

    let (url, jeton) = (c.base_url.clone(), c.admin.clone());
    let reouverture = tokio::spawn(async move {
        let resp = reqwest::Client::new()
            .post(format!("{url}/api/v1/vat-returns/{r1}/reopen"))
            .bearer_auth(jeton)
            .json(&json!({ "version": v1, "motif": "Erreur plus ancienne" }))
            .send()
            .await
            .unwrap();
        (resp.status().as_u16(), resp.json::<Value>().await.unwrap())
    });
    let vu = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["companies", "FOR UPDATE"],
        || reouverture.is_finished(),
    )
    .await;
    assert!(vu, "la réouverture n'a pas attendu la sentinelle");
    tx.commit().await.unwrap();
    let (s, b) = reouverture.await.unwrap();
    assert_eq!(s, 200, "{b}");
    assert_eq!(codes_des_notices(&b), ["ANNUAL_RECONCILIATION_FILED"]);
    let (reouvert,): (String,) =
        sqlx::query_as("SELECT CAST(reopened_at AS CHAR) FROM vat_returns WHERE id = ?")
            .bind(r1)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reouvert, "2025-07-15 10:00:05.001");
    invariant(&pool).await;
}

// ---------------------------------------------------------------------------
// Story 84-7 (entrée 24) — l'instant lu après les verrous, discriminé par une
// horloge que le test déplace pendant l'attente
// ---------------------------------------------------------------------------

/// Une requête `POST` lancée en tâche, et son attente vue sur la sentinelle de
/// la société (tenue par le test) ; rend la tâche.
async fn en_attente_de_la_sentinelle(
    c: &Ctx,
    chemin: String,
    corps: Value,
) -> tokio::task::JoinHandle<(u16, Value)> {
    let (url, jeton) = (format!("{}{chemin}", c.base_url), c.admin.clone());
    let tache = tokio::spawn(async move {
        let resp = reqwest::Client::new()
            .post(url)
            .bearer_auth(jeton)
            .json(&corps)
            .send()
            .await
            .unwrap();
        (resp.status().as_u16(), resp.json::<Value>().await.unwrap())
    });
    let vu = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &c.pool,
        &["companies", "FOR UPDATE"],
        || tache.is_finished(),
    )
    .await;
    assert!(vu, "la requête n'a pas attendu la sentinelle");
    tache
}

/// Le montage à horloge réglable, arrêtée sur [`INSTANT`] (T1) : la société et
/// son code, une vente du T1 2025 ; rend `(contexte, horloge)`.
async fn monter_reglable(pool: &MySqlPool) -> (Ctx, common::horloge::HorlogeReglable) {
    let horloge = common::horloge::HorlogeReglable::arretee_sur(instant(INSTANT));
    let c = setup_avec_horloge(pool, std::sync::Arc::new(horloge.clone())).await;
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    common::xml_tva::uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    saisir(&c, vente(&c, "2025-02-03", normal, "1000.00", "81.00")).await;
    (c, horloge)
}

/// AC-15 (84-7, C-4a-16, C-0-18) : la réouverture attend la sentinelle que tient
/// le test ; pendant l'attente, l'horloge passe de T1 à T2 = T1 + 1 h ; la
/// réouverture rend `reopened_at = T2`. Lu avant les verrous (mutation M5),
/// l'instant vaudrait T1. Sans concordance déposée : la borne `filed_at + 1 ms`
/// ne s'applique pas (gardée par le test précédent).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reouverture_lit_l_instant_apres_ses_verrous(pool: MySqlPool) {
    let (c, horloge) = monter_reglable(&pool).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::bank_accounts::acquire_company_sentinel_lock(
        &mut tx,
        c.seeded.company_id,
    )
    .await
    .unwrap();
    let reouverture = en_attente_de_la_sentinelle(
        &c,
        format!("/api/v1/vat-returns/{r1}/reopen"),
        json!({ "version": v1, "motif": "Erreur trouvée" }),
    )
    .await;
    horloge.regler(instant("2025-07-15T11:00:00Z"));
    tx.commit().await.unwrap();
    let (s, b) = reouverture.await.unwrap();
    assert_eq!(s, 200, "{b}");
    let (reouvert,): (String,) =
        sqlx::query_as("SELECT CAST(reopened_at AS CHAR) FROM vat_returns WHERE id = ?")
            .bind(r1)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reouvert, "2025-07-15 11:00:00.000");
    invariant(&pool).await;
}

/// C-7-7 (84-7, recommandé) : la même preuve pour l'instant du dépôt
/// (`filed_at`, C-0-18) — le dépôt attend la sentinelle (rang 1 de
/// `lock_for_filing_in_tx`), l'horloge passe à T2, `filed_at = T2`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_depot_lit_l_instant_apres_ses_verrous(pool: MySqlPool) {
    let (c, horloge) = monter_reglable(&pool).await;
    let (s, b) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": 1 }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::bank_accounts::acquire_company_sentinel_lock(
        &mut tx,
        c.seeded.company_id,
    )
    .await
    .unwrap();
    let depot = en_attente_de_la_sentinelle(
        &c,
        format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": b["version"] }),
    )
    .await;
    horloge.regler(instant("2025-07-15T11:00:00Z"));
    tx.commit().await.unwrap();
    let (s, r) = depot.await.unwrap();
    assert_eq!(s, 200, "{r}");
    let (depose,): (String,) =
        sqlx::query_as("SELECT CAST(filed_at AS CHAR) FROM vat_returns WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(depose, "2025-07-15 11:00:00.000");
}

// ---------------------------------------------------------------------------
// Revue de code P1 — M2 : rectificatif périmé, lectures d'une version rouverte,
// motif au journal d'audit, `supersededById`
// ---------------------------------------------------------------------------

async fn deposer_sans_accuse(c: &Ctx, id: i64, version: i64) -> (u16, Value) {
    post(
        c,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": version }),
    )
    .await
}

async fn version_et_statut(pool: &MySqlPool, id: i64) -> (i32, String) {
    sqlx::query_as("SELECT version, status FROM vat_returns WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_rectificatif_perime_et_la_version_rouverte(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    assert_eq!(rouvrir(&c, r1, v1, "  Taux erroné  ").await.0, 200);

    // AC-16 : une version rouverte se lit comme une version déposée.
    for chemin in [
        format!("/api/v1/vat-returns/{r1}"),
        format!("/api/v1/vat-returns/{r1}/lines"),
        format!("/api/v1/vat-returns/{r1}/xml"),
    ] {
        let (s, b) = req(&c, &c.admin, reqwest::Method::GET, &chemin, None).await;
        assert_eq!(s, 200, "{chemin} : {b}");
    }
    let (_, lignes) = get(&c, &format!("/api/v1/vat-returns/{r1}/lines")).await;
    assert!(!lignes.as_array().unwrap().is_empty());

    // AC-20 : le journal d'audit rend l'action traduite et le motif.
    let (s, journal) = get(&c, "/api/v1/audit-log?action=vat_return.reopened").await;
    assert_eq!(s, 200, "{journal}");
    let entree = &journal["items"][0];
    assert_eq!(entree["action"], "vat_return.reopened");
    assert_eq!(entree["actionLabel"], "Décompte TVA rouvert", "{entree}");
    assert_eq!(entree["entityId"], json!(r1));
    assert_eq!(entree["details"]["motif"], "Taux erroné", "{entree}");

    // Le rectificatif en brouillon ne « remplace » encore rien (revue P1, L1).
    let (s, r) = corriger(&c, r1, v1 + 1).await;
    assert_eq!(s, 201, "{r}");
    let r2 = r["id"].as_i64().unwrap();
    let (_, h) = get(&c, "/api/v1/vat-returns?year=2025&period=1").await;
    assert_eq!(h["returns"][0]["id"], json!(r1));
    assert_eq!(h["returns"][0]["supersededById"], Value::Null, "{h}");

    // AC-10 : une écriture ajoutée dans la période rend le rectificatif périmé.
    saisir(&c, vente(&c, "2025-03-12", k.normal, "100.00", "8.10")).await;
    let (s, b) = deposer_sans_accuse(&c, r2, r["version"].as_i64().unwrap()).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_STALE"), "{b}");
    assert_eq!(b["error"]["details"]["acknowledgeable"], true, "{b}");
    assert!(
        b["error"]["details"]["linesAdded"].as_i64().unwrap() >= 1,
        "{b}"
    );
    // AC-14 : rien n'est resté — la remplacée toujours rouverte, version inchangée ;
    // le rectificatif toujours brouillon ; aucun `vat_return.filed` de plus.
    assert_eq!(
        version_et_statut(&pool, r1).await,
        (i32::try_from(v1 + 1).unwrap(), "reopened".to_string())
    );
    assert_eq!(version_et_statut(&pool, r2).await.1, "draft");
    assert_eq!(traces(&pool, "vat_return.filed").await.len(), 1);
    invariant(&pool).await;
    // Avec l'accusé : déposé sur ce qui a été figé, la remplacée `superseded`.
    let (s, b) = deposer(&c, r2, r["version"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["staleAcknowledged"], true);
    assert_eq!(version_et_statut(&pool, r1).await.1, "superseded");
    let (_, h) = get(&c, "/api/v1/vat-returns?year=2025&period=1").await;
    assert_eq!(h["returns"][0]["supersededById"], json!(r2), "{h}");
    invariant(&pool).await;
}

// ---------------------------------------------------------------------------
// Revue de code P1 — M2 : AC-7 (1) et (5), attributs de ligne et recodage
// ---------------------------------------------------------------------------

/// Une écriture **sans code** au jour `date` (débiteur 1100, produit 3000) ;
/// rend `(identifiant, version, ligne du produit)`.
async fn ecriture_sans_code(c: &Ctx, date: &str) -> (i64, i64, i64) {
    let a = &c.seeded.accounts;
    let id = saisir(
        c,
        ecriture(
            date,
            "vente sans code",
            json!([
                { "accountId": a["1100"], "debit": "100.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00" },
            ]),
        ),
    )
    .await;
    let (s, b) = get(c, &format!("/api/v1/journal-entries/{id}")).await;
    assert_eq!(s, 200, "{b}");
    let ligne = b["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["accountId"] == a["3000"])
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    (id, b["version"].as_i64().unwrap(), ligne)
}

async fn attribuer(c: &Ctx, (id, version, ligne): (i64, i64, i64), code: i64) -> (u16, Value) {
    req(
        c,
        &c.admin,
        reqwest::Method::PATCH,
        &format!("/api/v1/journal-entries/{id}/line-attributes"),
        Some(json!({
            "version": version,
            "lines": [ { "lineId": ligne, "vat": { "codeId": code, "role": "base", "group": 1 } } ]
        })),
    )
    .await
}

async fn recoder(c: &Ctx, (id, version, ligne): (i64, i64, i64), code: i64) -> (u16, Value) {
    post(
        c,
        "/api/v1/vat-recoding/apply",
        json!({ "entries": [ { "entryId": id, "version": version,
            "lines": [ { "lineId": ligne, "vatCodeId": code } ] } ] }),
    )
    .await
}

/// Le dégel des attributs de TVA et du recodage dans le T1 rouvert, sans
/// concordance (AC-7 (1)) ou sous une concordance déposée avant la réouverture
/// (AC-7 (5)) ; le T2 reste refusé quand la concordance le couvre.
async fn degel_des_attributs(pool: &MySqlPool, avec_concordance: bool) {
    let (c, k) = monter(pool).await;
    let cid = c.seeded.company_id;
    let exportation = code(pool, cid, ("EXP", "CH"), "sale", Some(220), None).await;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let a = ecriture_sans_code(&c, "2025-02-10").await;
    let b = ecriture_sans_code(&c, "2025-02-11").await;
    let t2 = ecriture_sans_code(&c, "2025-05-10").await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    if avec_concordance {
        poser_concordance(pool, r1, "2025-07-15 09:00:00.000").await;
    }
    // Avant la réouverture : refusés.
    let (s, corps) = attribuer(&c, a, exportation).await;
    assert_eq!(
        (s, code_erreur(&corps)),
        (409, "VAT_PERIOD_FILED"),
        "{corps}"
    );
    let (s, corps) = recoder(&c, b, exportation).await;
    assert_eq!(s, 200, "{corps}");
    assert_eq!(corps["accepted"], json!([]), "{corps}");
    assert_eq!(corps["failed"].as_array().unwrap().len(), 1, "{corps}");

    assert_eq!(rouvrir(&c, r1, v1, "Erreur").await.0, 200);
    // Après : le T1 rouvert admet l'attribut et le recodage.
    let (s, corps) = attribuer(&c, a, exportation).await;
    assert_eq!(s, 200, "{corps}");
    let (s, corps) = recoder(&c, b, exportation).await;
    assert_eq!(s, 200, "{corps}");
    assert_eq!(corps["accepted"].as_array().unwrap().len(), 1, "{corps}");
    // Le T2 : libre sans concordance, refusé sous elle (la période n'est pas rouverte).
    let (s, corps) = attribuer(&c, t2, exportation).await;
    if avec_concordance {
        assert_eq!(
            (s, code_erreur(&corps)),
            (409, "VAT_PERIOD_FILED"),
            "{corps}"
        );
    } else {
        assert_eq!(s, 200, "{corps}");
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reouverture_degele_attributs_et_recodage(pool: MySqlPool) {
    degel_des_attributs(&pool, false).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reouverture_degele_attributs_et_recodage_sous_la_concordance(pool: MySqlPool) {
    degel_des_attributs(&pool, true).await;
}

// ---------------------------------------------------------------------------
// Revue de code P2 — L2 : la « dernière version déposée » sur trois versions
// ---------------------------------------------------------------------------

/// Rouvre `id` puis dépose son rectificatif ; rend `(id, version)` du rectificatif
/// déposé.
async fn rouvrir_et_remplacer(c: &Ctx, id: i64, version: i64) -> (i64, i64) {
    let (s, b) = rouvrir(c, id, version, "Correction").await;
    assert_eq!(s, 200, "{b}");
    let (s, r) = corriger(c, id, b["version"].as_i64().unwrap()).await;
    assert_eq!(s, 201, "{r}");
    let nouveau = r["id"].as_i64().unwrap();
    let (s, d) = deposer(c, nouveau, r["version"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{d}");
    (nouveau, d["vatReturn"]["version"].as_i64().unwrap())
}

/// r1 → r2 → r3 : rouvrir r1 ou r2 (toutes deux remplacées) nomme la version 3,
/// la révision maximale **courante** — ni la première trouvée, ni une version
/// remplacée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_refus_superseded_nomme_la_derniere_de_trois_versions(pool: MySqlPool) {
    let (c, k) = monter(&pool).await;
    saisir(&c, vente(&c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    let (r1, v1) = deposer_initial(&c, 1).await;
    let (r2, v2) = rouvrir_et_remplacer(&c, r1, v1).await;
    let (r3, _) = rouvrir_et_remplacer(&c, r2, v2).await;
    let (_, h) = get(&c, "/api/v1/vat-returns?year=2025&period=1").await;
    let revisions: Vec<(i64, i64, String)> = h["returns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            (
                v["id"].as_i64().unwrap(),
                v["revision"].as_i64().unwrap(),
                v["status"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        revisions,
        [
            (r1, 1, "superseded".to_string()),
            (r2, 2, "superseded".to_string()),
            (r3, 3, "filed".to_string()),
        ]
    );
    for remplacee in [r1, r2] {
        let (_, lue) = get(&c, &format!("/api/v1/vat-returns/{remplacee}")).await;
        let (s, b) = rouvrir(&c, remplacee, lue["version"].as_i64().unwrap(), "Erreur").await;
        assert_eq!(
            (s, b["error"]["details"]["reason"].as_str()),
            (409, Some("superseded")),
            "{b}"
        );
        let message = b["error"]["message"].as_str().unwrap();
        assert!(message.contains("version 3"), "{remplacee} : {message}");
        assert!(!message.contains("version 2,"), "{message}");
    }
    invariant(&pool).await;
}
