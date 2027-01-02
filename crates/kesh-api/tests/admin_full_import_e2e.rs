//! Tests E2E HTTP Story 17-3c — Import complet d'installation (`.keshbackup`).
//!
//! Couverture AC :
//! - AC11 : succès → 200 + JSON `{ backupCreated, tablesRestored, rowsRestored,
//!   sourceVersion, sessionInvalidated:true }` ; RBAC non-Admin 403 ; anti-PAT 403
//! - AC12 : refus 409 version incompatible ; 400 SHA tamper ; 400 formatVersion ;
//!   400 IMPORT_SCHEMA_MISMATCH (colonne source inconnue)
//! - AC14/AC16/O-1 : round-trip — l'import **remplace** l'état destination,
//!   audit `admin.full_import` inséré avec `user_id = MIN(admin)` **source**
//!   (≠ caller, jamais de viol FK)
//! - AC17 : rollback transactionnel sur INSERT en échec → destination intacte
//! - DC11 : import sur instance onboardée → `onboarding_state` reste « done »
//!
//! Pré-requis : MariaDB démarré (sqlx::test crée une DB éphémère par test).
//! ⚠️ `GET_LOCK('kesh_full_import')` est server-wide : en parallèle, les imports
//! se sérialisent (CI tourne `--test-threads=1`).

use kesh_db::entities::Acteur;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::backup::TableRestore;
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{Language, NewCompany, NewUser, OrgType, Role};
use kesh_db::post_restore::ReplayedBackfill;
use kesh_db::repositories::{companies, users};
use reqwest::multipart;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

#[path = "../../kesh-db/tests/support/installations_atteintes.rs"]
mod installations_atteintes;

mod common;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        TEST_ADMIN_PASSWORD.to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

async fn spawn_app(pool: MySqlPool) -> TestApp {
    spawn_app_with(pool, test_config()).await
}

/// Story 15-13b — `spawn_app` sur une configuration donnée (test 17 : dossier
/// de sauvegarde inutilisable).
async fn spawn_app_with(pool: MySqlPool, config: Config) -> TestApp {
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = Arc::new(
        kesh_i18n::I18nBundle::load(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);
    let app = build_router(state, "nonexistent-static-dir".to_string());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match tokio::net::TcpStream::connect(addr).await {
            Ok(_) => break,
            Err(_) if std::time::Instant::now() < deadline => {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            Err(e) => panic!("test server not ready in 2s: {e}"),
        }
    }
    TestApp {
        base_url: format!("http://{}", addr),
        client: reqwest::Client::new(),
    }
}

fn forge_jwt(user_id: i64, role: &str, company_id: i64) -> String {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        company_id,
        iat: now,
        exp: now + 3600,
    };
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
    )
    .unwrap()
}

struct Ctx {
    #[allow(dead_code)]
    company_id: i64,
    user_id: i64,
    jwt: String,
}

async fn seed_admin(pool: &MySqlPool, label: &str) -> Ctx {
    seed_role(pool, label, Role::Admin).await
}

async fn seed_role(pool: &MySqlPool, label: &str, role: Role) -> Ctx {
    let company_id = companies::create(
        pool,
        NewCompany {
            name: format!("CI {label}"),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Independant,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap()
    .id;

    let user_id = users::create(
        pool,
        NewUser {
            username: format!("{label}_user"),
            password_hash: hash_password("password123").unwrap(),
            role,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;

    let jwt = forge_jwt(user_id, role.as_str(), company_id);
    Ctx {
        company_id,
        user_id,
        jwt,
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut s = String::with_capacity(64);
    for b in digest {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

async fn export_backup(app: &TestApp, jwt: &str) -> Vec<u8> {
    let resp = app
        .client
        .get(app.url("/api/v1/admin/full-export"))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "export préalable doit réussir");
    resp.bytes().await.unwrap().to_vec()
}

fn backup_form(bytes: Vec<u8>) -> multipart::Form {
    multipart::Form::new().part(
        "file",
        multipart::Part::bytes(bytes)
            .file_name("installation.keshbackup")
            .mime_str("application/octet-stream")
            .unwrap(),
    )
}

async fn post_import(app: &TestApp, jwt: &str, bytes: Vec<u8>) -> reqwest::Response {
    app.client
        .post(app.url("/api/v1/admin/full-import"))
        .header("Authorization", format!("Bearer {jwt}"))
        .multipart(backup_form(bytes))
        .send()
        .await
        .unwrap()
}

/// Décompose un `.keshbackup` en (manifest JSON, {table → ndjson bytes}).
fn unzip(bytes: &[u8]) -> (Value, BTreeMap<String, Vec<u8>>) {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut manifest = Value::Null;
    let mut data = BTreeMap::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).unwrap();
        let name = entry.name().unwrap().to_string();
        if name == "manifest.json" {
            let mut s = String::new();
            entry.read_to_string(&mut s).unwrap();
            manifest = serde_json::from_str(&s).unwrap();
        } else if let Some(t) = name
            .strip_prefix("data/")
            .and_then(|n| n.strip_suffix(".ndjson"))
        {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).unwrap();
            data.insert(t.to_string(), buf);
        }
    }
    (manifest, data)
}

/// Reconstruit un `.keshbackup` depuis (manifest, données) — pour forger des
/// backups invalides à partir d'un export réel.
fn rezip(manifest: &Value, data: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let mut cursor = std::io::Cursor::new(Vec::<u8>::new());
    {
        let mut zip = ZipWriter::new(&mut cursor);
        let opts: SimpleFileOptions =
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (table, ndjson) in data {
            zip.start_file(format!("data/{table}.ndjson"), opts)
                .unwrap();
            zip.write_all(ndjson).unwrap();
        }
        zip.add_directory("files/", opts).unwrap();
        zip.start_file("manifest.json", opts).unwrap();
        zip.write_all(&serde_json::to_vec_pretty(manifest).unwrap())
            .unwrap();
        zip.finish().unwrap();
    }
    cursor.into_inner()
}

// ============================================================
// AC14/AC16/O-1 — round-trip : remplacement + audit user_id source
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_replaces_state_and_audits_source_admin(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;

    // Source : 1 admin A + sa company. C'est l'état à sauvegarder.
    let a = seed_admin(&pool, "Source").await;
    let backup = export_backup(&app, &a.jwt).await;

    // Destination divergente : un 2e admin B (id > A) + une company « Ghost ».
    let b = seed_admin(&pool, "Dest").await;
    assert!(b.user_id != a.user_id, "B doit avoir un id distinct de A");
    let ghost = companies::create(
        &pool,
        NewCompany {
            name: "Ghost SA".into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Independant,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap()
    .id;
    let _ = ghost;

    // Import du backup source via le JWT de B (caller ≠ admin source).
    let resp = post_import(&app, &b.jwt, backup).await;
    assert_eq!(resp.status(), 200, "import → 200");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["sessionInvalidated"], true);
    assert_eq!(body["sourceVersion"], env!("CARGO_PKG_VERSION"));
    assert!(body["tablesRestored"].as_u64().unwrap() >= 1);
    assert_eq!(body["backupCreated"], true);

    // L'état destination est REMPLACÉ par la source : seule la company de A
    // subsiste (B + Ghost effacés).
    let company_names: Vec<String> = sqlx::query_scalar("SELECT name FROM companies ORDER BY name")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(
        company_names,
        vec!["CI Source".to_string()],
        "seule la company source doit subsister : {company_names:?}"
    );

    // Seul l'admin A subsiste (B effacé).
    let admin_ids: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM users WHERE role = 'Admin' ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(admin_ids, vec![a.user_id], "seul l'admin source subsiste");

    // O-1 : l'audit import porte user_id = MIN(admin) SOURCE (= A), PAS le
    // caller B (qui n'existe plus après le remplacement de `users`).
    //
    // ⚠️ **Le MOTIF de ce choix a changé, pas le choix.** Il était contraint :
    // écrire le caller aurait violé `fk_audit_log_user`. Cette FK a été RETIRÉE
    // par la Story 25-1a (#376) — `user_id` est devenu un pointeur logique, pour
    // que la piste survive au remplacement de `users`. Rien n'oblige donc plus
    // techniquement à choisir l'admin source ; c'est désormais une décision, et
    // elle reste la bonne : attribuer l'import à un compte qui n'existe plus dans
    // l'installation restaurée produirait une entrée que personne ne peut relier
    // à quiconque.
    //
    // ⛔ Une assertion dont la justification est périmée est une assertion qu'on
    // relira de travers — c'est le motif dominant de l'Epic 24, et il vaut pour
    // les commentaires de test autant que pour les manuels.
    let (audit_uid, actor): (i64, String) = sqlx::query_as(
        "SELECT user_id, actor_type FROM audit_log \
         WHERE action = 'admin.full_import' ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .expect("audit row admin.full_import");
    assert_eq!(audit_uid, a.user_id, "audit user_id = admin source (O-1)");
    assert_ne!(audit_uid, b.user_id, "audit user_id ≠ caller (O-1)");
    assert_eq!(actor, "user");

    // T-C7 : « login admin source possible » — le password_hash de A a été
    // fidèlement restauré ⇒ on peut se reconnecter avec ses identifiants.
    let login = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&serde_json::json!({"username": "Source_user", "password": "password123"}))
        .send()
        .await
        .unwrap();
    assert_eq!(
        login.status(),
        200,
        "login admin source possible après import (password_hash + FK intègres)"
    );
}

// ============================================================
// AC11 — RBAC + anti-PAT
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_non_admin_returns_403(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Acme").await;
    let backup = export_backup(&app, &admin.jwt).await;

    for (label, role) in [
        ("comptable", Role::Comptable),
        ("consultation", Role::Consultation),
    ] {
        let ctx = seed_role(&pool, label, role).await;
        let resp = post_import(&app, &ctx.jwt, backup.clone()).await;
        assert_eq!(resp.status(), 403, "{label} → 403");
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_via_pat_returns_403(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Acme").await;
    let backup = export_backup(&app, &admin.jwt).await;

    // Crée un PAT read-write via l'API (JWT admin).
    let create = app
        .client
        .post(app.url("/api/v1/settings/api-keys"))
        .header("Authorization", format!("Bearer {}", admin.jwt))
        .json(&serde_json::json!({ "name": "ci-pat", "scope": "read-write" }))
        .send()
        .await
        .unwrap();
    assert_eq!(create.status(), 201);
    let key = create.json::<Value>().await.unwrap()["key"]
        .as_str()
        .unwrap()
        .to_string();

    let resp = post_import(&app, &key, backup).await;
    assert_eq!(resp.status(), 403, "import via PAT → 403");
    let body: Value = resp.json().await.unwrap();
    // Story 22-4a (#167) — code changé : la couche d'`admin_routes` répond avant
    // le handler. Le `ensure_not_pat` du handler subsiste (D3), non atteint.
    assert_eq!(body["error"]["code"], "API_KEY_ADMIN_FORBIDDEN");
}

// ============================================================
// AC12 — refus version / SHA / format / schéma
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_refuses_incompatible_version_409(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Acme").await;
    let backup = export_backup(&app, &admin.jwt).await;

    // Force keshVersionMinRequired très élevé → downgrade impossible.
    let (mut manifest, data) = unzip(&backup);
    manifest["keshVersionMinRequired"] = Value::from("99.0.0");
    let forged = rezip(&manifest, &data);

    let resp = post_import(&app, &admin.jwt, forged).await;
    assert_eq!(resp.status(), 409, "version incompatible → 409");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "IMPORT_VERSION_INCOMPATIBLE");
    assert_eq!(body["error"]["details"]["sourceMinRequired"], "99.0.0");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_refuses_sha_tamper_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Acme").await;
    let backup = export_backup(&app, &admin.jwt).await;

    // Altère le NDJSON companies sans mettre à jour le sha du manifeste.
    let (manifest, mut data) = unzip(&backup);
    let companies_ndjson = data.get_mut("companies").unwrap();
    companies_ndjson.extend_from_slice(b"{\"id\":424242,\"name\":\"Injected\"}\n");
    let forged = rezip(&manifest, &data);

    let resp = post_import(&app, &admin.jwt, forged).await;
    assert_eq!(resp.status(), 400, "SHA tamper → 400");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_BACKUP_STRUCTURE");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_refuses_unknown_format_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Acme").await;
    let backup = export_backup(&app, &admin.jwt).await;

    // Story 31-1a (#503) : le format 2 est désormais valide — le premier
    // format inconnu est 3.
    let (mut manifest, data) = unzip(&backup);
    manifest["formatVersion"] = Value::from(3);
    let forged = rezip(&manifest, &data);

    let resp = post_import(&app, &admin.jwt, forged).await;
    assert_eq!(resp.status(), 400, "formatVersion 3 → 400");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_BACKUP_STRUCTURE");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_refuses_schema_mismatch_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Acme").await;
    let backup = export_backup(&app, &admin.jwt).await;

    // Ajoute une colonne inexistante aux columnNames de companies (la source
    // « connaît » une colonne que la destination ignore) → unknownColumns.
    // Le sha du NDJSON reste valide (on ne touche pas aux bytes data).
    let (mut manifest, data) = unzip(&backup);
    let cols = manifest["tables"]["companies"]["columnNames"]
        .as_array_mut()
        .unwrap();
    cols.push(Value::from("colonne_fantome"));
    let forged = rezip(&manifest, &data);

    let resp = post_import(&app, &admin.jwt, forged).await;
    assert_eq!(resp.status(), 400, "colonne inconnue → 400");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "IMPORT_SCHEMA_MISMATCH");
    assert_eq!(body["error"]["details"]["table"], "companies");
    assert!(
        body["error"]["details"]["unknownColumns"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "colonne_fantome")
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_refuses_missing_required_column_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Acme").await;
    let backup = export_backup(&app, &admin.jwt).await;

    // Retire une colonne destination NOT NULL sans défaut (companies.name) des
    // columnNames source → chemin c2 `missingRequiredColumns`. Le NDJSON (bytes)
    // est inchangé donc le SHA reste valide ; le rejet vient du check schéma.
    let (mut manifest, data) = unzip(&backup);
    let cols = manifest["tables"]["companies"]["columnNames"]
        .as_array_mut()
        .unwrap();
    cols.retain(|c| c != "name");
    let forged = rezip(&manifest, &data);

    let resp = post_import(&app, &admin.jwt, forged).await;
    assert_eq!(
        resp.status(),
        400,
        "colonne requise absente de la source → 400"
    );
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "IMPORT_SCHEMA_MISMATCH");
    assert_eq!(body["error"]["details"]["table"], "companies");
    assert!(
        body["error"]["details"]["missingRequiredColumns"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "name"),
        "missingRequiredColumns doit contenir 'name'"
    );
}

// ============================================================
// AC17 — rollback transactionnel : destination intacte sur échec restore
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_rolls_back_on_insert_failure(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let keep = seed_admin(&pool, "KeepMe").await;
    let _ = keep;
    let backup = export_backup(&app, &keep.jwt).await;

    // Forge un backup où la company contient un ide_number invalide (viole
    // chk_companies_ide_format, CHECK appliqué même sous FOREIGN_KEY_CHECKS=0)
    // → l'INSERT échoue en cours de restore → rollback. On conserve TOUTES les
    // colonnes réelles (sinon IMPORT_SCHEMA_MISMATCH 400 court-circuiterait
    // avant l'INSERT) — seul `ide_number` est rendu invalide.
    let (mut manifest, mut data) = unzip(&backup);
    let first_line = std::str::from_utf8(data.get("companies").unwrap())
        .unwrap()
        .lines()
        .next()
        .expect("au moins une company dans le backup")
        .to_string();
    let mut obj: serde_json::Map<String, Value> = serde_json::from_str(&first_line).unwrap();
    obj.insert("ide_number".to_string(), Value::from("PAS-UN-IDE"));
    let ndjson = format!("{}\n", serde_json::to_string(&Value::Object(obj)).unwrap()).into_bytes();
    data.insert("companies".to_string(), ndjson.clone());
    manifest["tables"]["companies"]["sha256"] = Value::from(sha256_hex(&ndjson));
    // rowCount et columnNames inchangés (1 ligne, colonnes réelles).
    let forged = rezip(&manifest, &data);

    let resp = post_import(&app, &keep.jwt, forged).await;
    assert_eq!(resp.status(), 500, "INSERT invalide → 500 (rollback)");
    // Story 15-13b (#576, test 18) — échec APRÈS la sauvegarde : le code reste
    // celui de l'import, dont le message dit vrai (la sauvegarde existe).
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ADMIN_FULL_IMPORT_FAILED");

    // Destination intacte : la company KeepMe d'origine est toujours là.
    let names: Vec<String> = sqlx::query_scalar("SELECT name FROM companies ORDER BY name")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(
        names,
        vec!["CI KeepMe".to_string()],
        "rollback : l'état destination doit être intact, got {names:?}"
    );
    // L'admin d'origine subsiste aussi (pas d'état mi-effacé).
    let admin_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'Admin'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(admin_count, 1, "admin d'origine préservé après rollback");
}

// ============================================================
// Story 15-13b (#576, test 17) — la sauvegarde ne peut pas être écrite
// ============================================================

/// Le dossier de sauvegarde est le chemin d'un FICHIER existant : sa création
/// échoue même sous root (en CI comme en local). L'import est refusé en
/// `ADMIN_PRE_IMPORT_BACKUP_FAILED`, avec le repli Rust (ce binaire n'appelle
/// pas `init_error_i18n`) qui ne promet aucune sauvegarde, et l'installation
/// reste intacte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_refuses_when_backup_cannot_be_written(pool: MySqlPool) {
    let occupe = tempfile::NamedTempFile::new().expect("fichier témoin");
    let mut config = test_config();
    config.admin_backup_dir = occupe.path().to_str().unwrap().to_string();
    let app = spawn_app_with(pool.clone(), config).await;
    let keep = seed_admin(&pool, "KeepMe").await;
    // Story 31-1a (AC4) : l'export déborde lui aussi dans le dossier de
    // sauvegarde — il se fait donc par une instance au dossier utilisable.
    let export_app = spawn_app(pool.clone()).await;
    let backup = export_backup(&export_app, &keep.jwt).await;

    let resp = post_import(&app, &keep.jwt, backup).await;
    assert_eq!(resp.status(), 500, "sauvegarde impossible → 500");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ADMIN_PRE_IMPORT_BACKUP_FAILED");
    let message = body["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("aucune sauvegarde n'a été créée"),
        "message : {message}"
    );

    let names: Vec<String> = sqlx::query_scalar("SELECT name FROM companies ORDER BY name")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(names, vec!["CI KeepMe".to_string()], "installation intacte");
    let admin_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'Admin'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(admin_count, 1, "admin d'origine préservé");
}

// ============================================================
// DC11 — onboarding forcé « done » post-import (anti catch-22 #120)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_forces_onboarding_done(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Acme").await;
    let _ = admin;

    // Destination « non onboardée » : onboarding_state à l'étape 0.
    sqlx::query("INSERT INTO onboarding_state (step_completed, is_demo) VALUES (0, FALSE)")
        .execute(&pool)
        .await
        .unwrap();

    let backup = export_backup(&app, &admin.jwt).await;
    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200);

    // onboarding_state forcé « done » (>= 7) car la source a 1 company non-stub
    // + 1 admin → pas de réouverture du catch-22.
    let step: i32 = sqlx::query_scalar("SELECT step_completed FROM onboarding_state LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(
        step >= 7,
        "onboarding forcé done (step_completed >= 7), got {step}"
    );
}

// ============================================================
// Story 16-1d (#281) — rejeu des backfills après restore, de bout en bout
// ============================================================
//
// # Pourquoi ces six cas ne sont pas substituables par des tests unitaires
//
// Le défaut que 16-1c ferme naît de l'**interaction** entre le chemin d'import
// et des migrations que la PR ne touche pas : `_sqlx_migrations` n'étant pas
// restaurée, une migration de backfill reste marquée appliquée et ne repasse
// jamais. Aucun test unitaire ne voit cette interaction — seul un import réel,
// depuis un backup réel, la met en scène.
//
// # Le montage, et pourquoi il passe par la base source et non par le fichier
//
// Deux gestes sont sûrs sur un `.keshbackup` réel :
//
// - **retirer une colonne des `columnNames` du manifeste** — les octets NDJSON
//   ne bougent pas, donc le `sha256` et le `rowCount` restent valides, et le
//   restore ne cite que les `columnNames` (`backup.rs:468`) : la colonne prend
//   son `DEFAULT` ou `NULL`. C'est ce que font déjà
//   `full_import_refuses_schema_mismatch_400` et son voisin ;
// - **muter la base AVANT l'export**, quand l'état visé est atteignable.
//
// **Supprimer** des lignes NDJSON ne l'est pas : `rezip` ne recalcule pas le
// `rowCount`, que `parse_and_verify` vérifie (`import.rs:163-166`).
//
// # Ce que ces tests N'ont pas le droit d'asserter
//
// Le corps de réponse HTTP de `full-import` est **inchangé** (16-1c, D-C7) : le
// rapport de rejeu vit dans le détail d'audit. Côté `audit_log`, `outcome` est
// le **code d'archive stable** de `ReplayOutcome::code()` — jamais un
// `format!("{:?}")` d'enum, qui dériverait au premier renommage de variant.

use std::collections::HashMap;

use kesh_db::entities::contact::Salutation;
use kesh_db::entities::{ContactType, NewContact, NewInvoice, NewInvoiceLine};
use kesh_db::repositories::{accounts, company_invoice_settings, contacts, invoices};
use rust_decimal_macros::dec;

/// Versions des deux entrées du registre, pour retrouver **l'entrée qu'un cas
/// discrimine** dans le rapport d'audit.
///
/// ⚠️ Chaque cas asserte l'entrée qui le concerne, **retrouvée par sa
/// `version`** — jamais la longueur du vecteur ni son ordre. Sans cette borne,
/// deux des cinq mutations de `T-D3` feraient varier le rapport de cas annoncés
/// verts : la mutation 1 bascule `ROLE_POSTABLE` en `Skipped` dans C3, et la
/// mutation 5 réduit le vecteur à un seul élément, observé par quatre cas.
const REVENUE_BACKFILL: i64 = 20260729000001;
const ROLE_POSTABLE: i64 = 20260722000001;
/// Story 25-2-c (#381) — entrée déplacée au registre des retirés quand
/// `journal_entry_number_sequences` a refermé la fenêtre d'importabilité.
const SETTLEMENT_TYPE: i64 = 20260828000001;

/// Un compte **titre** du plan PME — parent d'entrées du plan, donc jamais
/// imputable, et jamais mouvementé par la fixture.
///
/// Il est la sonde du backfill **structurel** de `postable` (`20260722000001:161`),
/// que le compte `2979` ne couvre pas : ce dernier n'exerce que le backfill par
/// numéro (`role = 'CurrentYearResult'`, `:177`).
const TITLE_ACCOUNT: &str = "10";

// ⚠️ **C4 n'est pas dans ce fichier, et c'est délibéré** — la numérotation des
// cas saute de C3 à C5. Le cas de transactionnalité (échec injecté *pendant* le
// rejeu) vit en test d'intégration `kesh-db` : cf. 16-1c et `replay_with_registry`.
// Par le chemin HTTP, `AppError::AdminFullImportFailed` rend un `500` générique
// dont le détail est loggé et jamais exposé — l'échec y serait indiscernable de
// celui d'un `INSERT` du restore. D'où **six** cas ici, et non sept.

/// Rejoue l'import du backup forgé et exige un `200`.
///
/// Le geste est identique dans les six cas — seul le manifeste diffère — d'où
/// la factorisation, qui évite six copies de la paire `rezip` + assertion de
/// statut. Les tests **antérieurs** du fichier gardent leur `post_import` nu :
/// ils attendent des `4xx`, pas un succès.
async fn import_ok(app: &TestApp, jwt: &str, manifest: &Value, data: &BTreeMap<String, Vec<u8>>) {
    let resp = post_import(app, jwt, rezip(manifest, data)).await;
    assert_eq!(resp.status(), 200, "l'import doit réussir");
}

/// Une société **complète** : plan comptable réel, exercice ouvert, réglages de
/// facturation, contact.
///
/// ⚠️ `seed_role` ne sait créer qu'une société et un utilisateur — ni plan
/// comptable, ni facture, ni écriture. Sans cette fixture, **C1 — le cas
/// nominal de l'issue #281 — porterait sur un ensemble vide et serait vert
/// pour rien.** C'est le mode d'échec que la mutation 5 de `T-D3` mesure.
struct Business {
    ctx: Ctx,
    accounts: HashMap<String, i64>,
    contact_id: i64,
}

/// Sème une société exploitable de bout en bout.
///
/// ⚠️ **Le plan vient de `bulk_create_from_chart`, et c'est essentiel.**
/// `seed_accounting_company` (`test_fixtures.rs`) insère **cinq comptes en dur**
/// (`1000`, `1100`, `2000`, `3000`, `4000`) **sans jamais renseigner `role`** et
/// **sans le compte `2979`** : C5 y serait inconstructible, son candidat
/// n'existant pas, et C2 n'aurait aucun rôle à réattribuer. Et il ne faut pas
/// davantage s'inspirer d'`accounts_role_backfill.rs`, dont le doc-module
/// **interdit** `bulk_create_from_chart` — sa technique repose sur un montage
/// **partiel** des migrations, impossible ici où `#[sqlx::test]` monte le
/// `MIGRATOR` entier.
async fn seed_business(pool: &MySqlPool, label: &str) -> Business {
    let ctx = seed_admin(pool, label).await;

    // Exercice ouvert LARGE : `validate_invoice` exige un exercice couvrant la
    // date de facture (`invoices.rs:1730-1733`, `FiscalYearInvalid` sinon).
    // Sans lui, la validation échoue, aucune écriture n'est produite, et C1
    // passe à vide.
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice 16-1d', '2020-01-01', '2030-12-31', 'Open')",
    )
    .bind(ctx.company_id)
    .execute(pool)
    .await
    .expect("exercice ouvert");

    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("plan comptable PME");
    let created = accounts::bulk_create_from_chart(pool, ctx.company_id, &chart, "fr")
        .await
        .expect("semis du plan comptable");
    let accounts_map: HashMap<String, i64> =
        created.into_iter().map(|a| (a.number, a.id)).collect();

    // `insert_with_defaults` résout 1100 (créance) et 3000 (produit) depuis le
    // plan. Il ne renseigne PAS `default_vat_payable_account_id` — d'où des
    // factures montées SANS TVA, cf. `validated_invoice`.
    company_invoice_settings::insert_with_defaults(pool, ctx.company_id)
        .await
        .expect("réglages de facturation");

    let contact_id = contacts::create(
        pool,
        Acteur::utilisateur(ctx.user_id),
        NewContact {
            vat_number: None,
            company_id: ctx.company_id,
            contact_type: ContactType::Entreprise,
            name: format!("Client {label}"),
            first_name: None,
            last_name: None,
            is_client: true,
            is_supplier: false,
            address: None,
            address_street: Some("Rue du Test".into()),
            address_building: Some("2".into()),
            address_postal_code: Some("1000".into()),
            address_city: Some("Lausanne".into()),
            address_country: Some("CH".into()),
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: Salutation::default(),
        },
    )
    .await
    .expect("contact client")
    .id;

    // Story tva1-2a (#395) : la validation contrôle les taux à la date ; la
    // société montée à la main reçoit les quatre taux 2024 (dont le 0 % de ses
    // factures), comme à l'onboarding.
    kesh_db::repositories::vat_rates::seed_default_swiss_rates(pool, ctx.company_id)
        .await
        .expect("taux 2024");

    Business {
        ctx,
        accounts: accounts_map,
        contact_id,
    }
}

/// Crée puis **valide** une facture par le vrai moteur, produisant son écriture.
///
/// ⚠️ **Deux lignes, et aucune TVA.** Deux lignes parce que le backfill pose le
/// compte de l'écriture sur **toutes** les lignes de la facture, ce qu'une
/// facture mono-ligne ne prouverait pas. Aucune TVA parce que
/// `insert_with_defaults` ne renseigne pas `default_vat_payable_account_id`, que
/// `validate_invoice` exige dès que la facture porte de la TVA
/// (`invoices.rs:1497-1500`, `ConfigurationRequired`). L'exonération est un cas
/// suisse légitime sous le seuil de CHF 100 000.
///
/// ⚠️ Cette combinaison — exonéré **et** validé par le vrai moteur — est
/// **inédite dans le dépôt** : les tests exonérés de 16-1a-bis montent leurs
/// écritures en SQL brut, et son seul test passant par le moteur utilise deux
/// taux non nuls. Ne pas la chercher toute faite.
async fn validated_invoice(pool: &MySqlPool, biz: &Business) -> i64 {
    validated_invoice_au(
        pool,
        biz,
        chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
    )
    .await
}

/// [`validated_invoice`] à la date donnée (Story 107-1 : un test dont la borne de
/// verrou suit le jour du test date ses pièces sur lui).
async fn validated_invoice_au(pool: &MySqlPool, biz: &Business, date: chrono::NaiveDate) -> i64 {
    let invoice_id = invoices::create(
        pool,
        Acteur::utilisateur(biz.ctx.user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: biz.ctx.company_id,
            contact_id: biz.contact_id,
            date,
            due_date: None,
            payment_terms: None,
            project_id: None,
            lines: vec![
                NewInvoiceLine {
                    vat_code_id: None,
                    price_type: Default::default(),
                    description: "Prestation".into(),
                    quantity: dec!(3),
                    unit_price: dec!(33.35),
                    vat_rate: dec!(0),
                    revenue_account_id: None,
                    line_type: kesh_db::entities::LineType::Priced,
                },
                NewInvoiceLine {
                    vat_code_id: None,
                    price_type: Default::default(),
                    description: "Marchandise".into(),
                    quantity: dec!(7),
                    unit_price: dec!(12.55),
                    vat_rate: dec!(0),
                    revenue_account_id: None,
                    line_type: kesh_db::entities::LineType::Priced,
                },
            ],
        },
    )
    .await
    .map(|(inv, _)| inv.id)
    .expect("création de la facture par le vrai chemin applicatif");

    invoices::validate_invoice(
        pool,
        biz.ctx.company_id,
        invoice_id,
        Acteur::utilisateur(biz.ctx.user_id),
    )
    .await
    .expect("validation par le vrai chemin applicatif");

    invoice_id
}

/// Retire une colonne des `columnNames` du manifeste.
///
/// ⚠️ **Les octets NDJSON ne sont volontairement PAS touchés**, et c'est ce qui
/// rend le geste sûr : `sha256` et `rowCount` restent valides, et le restore ne
/// cite que les `columnNames` (`backup.rs:468`). La colonne prend donc son
/// `DEFAULT` ou `NULL` à la restauration — exactement l'état qu'un backup
/// antérieur à la migration produirait. *(D'où une signature à trois arguments
/// et non quatre : passer `data` laisserait croire qu'il est modifié.)*
fn strip_column(manifest: &mut Value, table: &str, column: &str) {
    let cols = manifest["tables"][table]["columnNames"]
        .as_array_mut()
        .unwrap_or_else(|| panic!("table {table} absente du manifeste"));
    let before = cols.len();
    cols.retain(|c| c != column);
    assert_eq!(
        cols.len(),
        before - 1,
        "la colonne {table}.{column} devait être présente au manifeste avant retrait"
    );
}

/// Rejoue le registre **retiré** sur la base que l'import vient de restaurer, et
/// rend son rapport typé.
///
/// ⚠️ **Story 24-2 (#371) — pourquoi ces cas ne passent plus par l'import.**
/// La création de `invoice_settlements` a refermé la fenêtre d'importabilité
/// au-delà des deux entrées de backfill : un backup assez ancien pour les
/// déclencher est désormais dépourvu de cette table, donc refusé en 400 avant
/// tout rejeu. Ces deux entrées-là ont donc quitté `POST_RESTORE_BACKFILLS` —
/// c'est le mécanisme qui fonctionne, pas une régression.
///
/// ⚠️ **Le registre de production a été VIDE de la Story 32-5a (#723) à la Story
/// 33-1a** — il l'avait été entre les Stories 24-2 et 24-3, puis de la 25-2-c à la
/// 15-1a2-ii : la création de `mcp_keys` l'avait vidé de nouveau en refermant la
/// fenêtre sur le rejeu du lettrage (`20261010000001`), passé à son tour au registre
/// retiré. Il porte aujourd'hui la seule numérotation interne (33-1a). Ce que ce
/// helper injecte, ce sont les entrées RETIRÉES, et elles seules — le lettrage
/// compris depuis la 32-5a.
///
/// Ces cas gardent pourtant toute leur substance : ils éprouvent la MACHINERIE
/// (ordre, sémantique OU des sentinelles, classes A/B, codes de sortie, nombre
/// de lignes touchées) **sur des données réellement restaurées par le chemin
/// HTTP**. Seul le déclencheur change : le registre est injecté par la couture
/// `replay_with_registry`, prévue pour ça, au lieu d'être lu du const de
/// production.
///
/// ⛔ Les supprimer aurait été l'autre issue, et la mauvaise : le mécanisme
/// redeviendra actif à la prochaine migration de backfill, et il n'aurait alors
/// plus de couverture de bout en bout.
async fn replay_retired(pool: &MySqlPool, manifest: &Value) -> Vec<ReplayedBackfill> {
    // Seules les COLONNES entrent dans la décision des sentinelles ; les lignes
    // sont déjà en base, restaurées par l'import.
    let mut tables: BTreeMap<String, TableRestore> = BTreeMap::new();
    for (name, spec) in manifest["tables"].as_object().expect("manifeste.tables") {
        let column_names = spec["columnNames"]
            .as_array()
            .expect("columnNames")
            .iter()
            .map(|c| c.as_str().expect("nom de colonne").to_string())
            .collect();
        tables.insert(
            name.clone(),
            TableRestore {
                column_names,
                rows: Vec::new(),
            },
        );
    }

    let mut tx = pool.begin().await.expect("begin");
    let report = kesh_db::post_restore::replay_with_registry(
        &mut tx,
        &tables,
        kesh_db::post_restore::RETIRED_BACKFILLS,
    )
    .await
    .expect("le rejeu du registre retiré doit réussir");
    tx.commit().await.expect("commit");
    report
}

/// L'entrée du rapport typé **que le cas discrimine**, retrouvée par sa version.
fn retired_entry(report: &[ReplayedBackfill], version: i64) -> &ReplayedBackfill {
    report
        .iter()
        .find(|e| e.version == version)
        .unwrap_or_else(|| panic!("entrée {version} absente du rapport de rejeu"))
}

/// Le rapport de rejeu, relu depuis le détail d'audit de `admin.full_import`.
async fn backfill_report(pool: &MySqlPool) -> Vec<Value> {
    // `details_json` est de type `JSON` : MariaDB l'expose en `BLOB`, pas en
    // `VARCHAR` — le décoder en `String` échoue au niveau du protocole.
    let details: Vec<u8> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'admin.full_import' \
         ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .expect("entrée d'audit admin.full_import");
    let parsed: Value = serde_json::from_slice(&details).expect("details_json parsable");
    parsed["backfills_replayed"]
        .as_array()
        .expect("clé backfills_replayed présente au détail d'audit")
        .clone()
}

/// Les `revenue_account_id` des lignes d'une facture, dans l'ordre.
async fn line_accounts(pool: &MySqlPool, invoice_id: i64) -> Vec<Option<i64>> {
    sqlx::query_scalar(
        "SELECT revenue_account_id FROM invoice_lines WHERE invoice_id = ? ORDER BY position",
    )
    .bind(invoice_id)
    .fetch_all(pool)
    .await
    .expect("lecture des comptes de produit des lignes")
}

/// Le rôle d'un compte, par son numéro.
async fn account_role(pool: &MySqlPool, number: &str) -> Option<String> {
    sqlx::query_scalar("SELECT role FROM accounts WHERE number = ?")
        .bind(number)
        .fetch_one(pool)
        .await
        .expect("lecture du rôle de compte")
}

/// L'imputabilité d'un compte, par son numéro.
async fn account_postable(pool: &MySqlPool, number: &str) -> bool {
    sqlx::query_scalar::<_, i8>("SELECT postable FROM accounts WHERE number = ?")
        .bind(number)
        .fetch_one(pool)
        .await
        .expect("lecture de l'imputabilité de compte")
        != 0
}

/// **C1 — le cas nominal de l'issue #281.** Un backup produit avant la
/// migration `20260729000001` n'a pas la colonne `invoice_lines.revenue_account_id` ;
/// sans rejeu, l'import la laisserait `NULL` **définitivement**, la migration
/// restant marquée appliquée.
///
/// # Ce que ce test discrimine
///
/// Le mécanisme entier, de bout en bout. Il tomberait si le rejeu n'était pas
/// câblé, s'il tournait avant la garde de comptage, ou si l'entrée de classe A
/// disparaissait du registre.
///
/// ⚠️ **Sans facture validée dans la source, l'assertion porterait sur un
/// ensemble vide et ce test serait vert pour rien** — c'est précisément ce que
/// mesure la mutation 5 de `T-D3` (registre vidé de son entrée `20260729000001` :
/// C1 **et** C1-bis doivent rougir). D'où la pré-condition explicite ci-dessous.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_replays_revenue_account_backfill(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "C1").await;
    let invoice_id = validated_invoice(&pool, &biz).await;
    let revenue = biz.accounts["3000"];

    assert_eq!(
        line_accounts(&pool, invoice_id).await,
        vec![Some(revenue), Some(revenue)],
        "pré-condition : 16-1a matérialise le compte de produit à la validation — \
         sans elle, ce test porterait sur un ensemble vide"
    );

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(&mut manifest, "invoice_lines", "revenue_account_id");
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;
    // Story 24-2 (#371) : ces deux entrées-là ont quitté le registre de
    // production (fenêtre refermée), le rejeu est donc déclenché explicitement
    // sur les entrées retirées — cf. `replay_retired`, qui dit pourquoi elles ont
    // quitté le registre de production.
    let report = replay_retired(&pool, &manifest).await;

    assert_eq!(
        line_accounts(&pool, invoice_id).await,
        vec![Some(revenue), Some(revenue)],
        "le rejeu doit reposer, sur TOUTES les lignes, le compte que l'écriture a crédité"
    );

    let e = retired_entry(&report, REVENUE_BACKFILL);
    // ⚠️ **Ce cas n'épingle PAS la classe déclarée**, et c'est délibéré : il
    // asserte que l'entrée a été REJOUÉE, pas *à quel titre*. Discriminer la
    // classe A de la classe B est le rôle de **C1-bis**, et lui seul.
    //
    // Une rédaction antérieure comparait ici à `"REPLAYED_UNCONDITIONAL"`. La
    // mutation 1 de `T-D3` — classe A rendue conditionnelle — l'a révélé : elle
    // faisait rougir C1 **et** C1-bis, alors qu'elle ne doit tuer que C1-bis.
    // Les deux cas se recouvraient, et la mutation ne pouvait plus mesurer ce
    // qu'elle vise. Le protocole de mutation a donc corrigé le montage, pas
    // seulement constaté la couleur.
    assert!(
        e.outcome.code() == "REPLAYED_UNCONDITIONAL"
            || e.outcome.code() == "REPLAYED_SENTINELS_ABSENT",
        "l'entrée doit avoir été REJOUÉE (et non sautée), got {e:?}"
    );
    // Décompte **exact**, et non `>= 2` : la base est fraîche, la facture porte
    // exactement deux lignes, et l'entrée somme ses DEUX `UPDATE` — celui des
    // `invoice_lines` et son miroir `credit_note_lines`, qui ne trouve rien ici
    // faute d'avoir. Une borne lâche laisserait passer un `WHERE` élargi qui
    // toucherait des lignes hors périmètre.
    assert_eq!(
        e.rows_affected, 2,
        "exactement les deux lignes de la facture, et rien d'autre, got {e:?}"
    );
}

/// **C1-bis — la colonne est PRÉSENTE et vide.** Le backup provient d'un binaire
/// qui portait déjà `revenue_account_id`, mais dont les lignes ne l'avaient pas
/// renseignée (montage : on l'efface dans la base source **avant** l'export).
///
/// # Ce que ce test discrimine
///
/// **La classe A — le rejeu inconditionnel.** Il tombe si l'entrée
/// `20260729000001` est traitée en **classe B** : une sentinelle
/// `(invoice_lines, revenue_account_id)` serait alors **présente**, l'entrée
/// serait `Skipped`, et les lignes resteraient `NULL`.
///
/// C'est le cas qui justifie la décision D-C1 de 16-1c : la colonne est créée
/// par `20260727000001` et remplie par `20260729000001`, deux migrations
/// distinctes — une sentinelle mentirait sur tout backup pris entre les deux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_replays_class_a_even_when_column_is_present(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "C1bis").await;
    let invoice_id = validated_invoice(&pool, &biz).await;
    let revenue = biz.accounts["3000"];

    // L'état visé est atteignable : on mute la base source PUIS on exporte.
    sqlx::query("UPDATE invoice_lines SET revenue_account_id = NULL WHERE invoice_id = ?")
        .bind(invoice_id)
        .execute(&pool)
        .await
        .expect("effacement du compte de produit dans la source");
    assert_eq!(
        line_accounts(&pool, invoice_id).await,
        vec![None, None],
        "pré-condition : la source exporte des lignes vides, colonne PRÉSENTE"
    );

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    assert!(
        manifest["tables"]["invoice_lines"]["columnNames"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "revenue_account_id"),
        "montage : la colonne doit être PRÉSENTE au manifeste — c'est tout l'enjeu du cas"
    );
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;
    // Story 24-2 (#371) : ces deux entrées-là ont quitté le registre de
    // production (fenêtre refermée), le rejeu est donc déclenché explicitement
    // sur les entrées retirées — cf. `replay_retired`, qui dit pourquoi elles ont
    // quitté le registre de production.
    let report = replay_retired(&pool, &manifest).await;

    assert_eq!(
        line_accounts(&pool, invoice_id).await,
        vec![Some(revenue), Some(revenue)],
        "classe A : le rejeu est INCONDITIONNEL, la présence de la colonne ne le sautage pas"
    );
    assert_eq!(
        retired_entry(&report, REVENUE_BACKFILL).outcome.code(),
        "REPLAYED_UNCONDITIONAL"
    );
}

/// **C2 — classe B, déclenchement.** Backup sans `accounts.role` ni
/// `accounts.postable` : les deux sentinelles manquent, l'entrée se rejoue.
///
/// # Ce que ce test discrimine
///
/// Le **déclenchement** de la classe B. Sans rejeu, le restore laisserait
/// `role = NULL` partout et `postable` à son `DEFAULT TRUE` — la perte
/// silencieuse décrite par l'issue, qui casse la présentation des fonds propres
/// par rôle **et** la condition d'imputabilité du backfill de 16-1a-bis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_replays_role_and_postable_when_both_columns_absent(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "C2").await;

    assert_eq!(
        account_role(&pool, "1100").await.as_deref(),
        Some("Receivable"),
        "pré-condition : le plan semé porte bien les rôles"
    );
    assert!(
        !account_postable(&pool, TITLE_ACCOUNT).await,
        "pré-condition : un compte titre naît NON imputable ({TITLE_ACCOUNT}) — \
         `is_postable` écarte tout numéro parent d'une entrée du plan"
    );

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(&mut manifest, "accounts", "role");
    strip_column(&mut manifest, "accounts", "postable");
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;
    // Story 24-2 (#371) : ces deux entrées-là ont quitté le registre de
    // production (fenêtre refermée), le rejeu est donc déclenché explicitement
    // sur les entrées retirées — cf. `replay_retired`, qui dit pourquoi elles ont
    // quitté le registre de production.
    let report = replay_retired(&pool, &manifest).await;

    assert_eq!(
        account_role(&pool, "1100").await.as_deref(),
        Some("Receivable"),
        "le rejeu doit réattribuer le rôle de créance au compte 1100"
    );
    // Second rôle asserté, et ce n'est pas de la redondance : `2979` est le
    // maillon d'une CHAÎNE. Le dernier statement de l'extrait rend non imputable
    // « tout compte portant le rôle `CurrentYearResult` » — rôle que le neuvième
    // `UPDATE` vient de poser. Si ce neuvième régressait, le dernier ne trouverait
    // plus rien et l'assertion sur `2979` non imputable tomberait sans dire
    // pourquoi. L'asserter ici nomme le maillon rompu.
    assert_eq!(
        account_role(&pool, "2979").await.as_deref(),
        Some("CurrentYearResult"),
        "le rôle dont dépend le dernier statement de l'extrait doit être reposé"
    );
    assert!(
        !account_postable(&pool, "2979").await,
        "le compte de résultat de l'exercice doit être rendu NON imputable par le rejeu"
    );
    // ⚠️ **Le second `UPDATE` de `postable` ne suffit pas à couvrir l'entrée.**
    // `20260722000001` en porte DEUX : le backfill #2, par numéro via
    // `role = 'CurrentYearResult'` (le `2979` ci-dessus), et le backfill #1,
    // **purement structurel** (`:161`), qui rend non imputable tout compte à
    // enfants actifs jamais mouvementé. La colonne est `NOT NULL DEFAULT TRUE`
    // (`:77`) : retirée du manifeste, elle revient donc à `TRUE` sur TOUT le
    // plan, comptes titres compris. Sans cette assertion, une régression du
    // backfill #1 — ou sa disparition au découpage en statements — laisserait un
    // compte de regroupement imputable après restore sans qu'aucun cas ne rougisse.
    assert!(
        !account_postable(&pool, TITLE_ACCOUNT).await,
        "le backfill STRUCTUREL de `postable` doit aussi avoir été rejoué : \
         {TITLE_ACCOUNT} a des enfants actifs et aucune écriture"
    );

    let e = retired_entry(&report, ROLE_POSTABLE);
    assert_eq!(e.outcome.code(), "REPLAYED_SENTINELS_ABSENT");
    assert!(
        e.rows_affected > 0,
        "un rejeu déclenché qui ne touche AUCUNE ligne serait muet, got {e:?}"
    );
    let missing: Vec<&str> = e
        .outcome
        .missing_sentinels()
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(
        missing,
        vec!["accounts.role", "accounts.postable"],
        "les DEUX sentinelles manquent"
    );
}

/// **C2-bis — sémantique OU des sentinelles.** Backup portant `accounts.role`
/// mais **pas** `accounts.postable` : **une seule** sentinelle manque, et cela
/// suffit à déclencher le rejeu.
///
/// # Ce que ce test discrimine
///
/// Le **OU** entre sentinelles. Il tombe si le déclencheur est implémenté en
/// **ET** — l'entrée serait alors sautée et `postable` resterait à son
/// `DEFAULT TRUE`, y compris sur le compte de résultat de l'exercice.
///
/// ⚠️ **Discriminant synthétique assumé.** Les deux colonnes sont ajoutées par
/// le **même** `ALTER TABLE` (`20260722000001:74-77`), donc co-présentes dans
/// tout backup réel : cet état n'est pas atteignable en production et se
/// construit par `strip_column`. Le cas ne décrit donc aucun scénario vécu — il
/// **verrouille la règle** pour les entrées futures, qui pourront porter des
/// sentinelles sur des colonnes de migrations différentes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_replays_when_only_one_sentinel_is_absent(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "C2bis").await;

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(&mut manifest, "accounts", "postable");
    assert!(
        manifest["tables"]["accounts"]["columnNames"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "role"),
        "montage : `role` doit RESTER au manifeste — sans quoi le cas testerait C2"
    );
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;
    // Story 24-2 (#371) : ces deux entrées-là ont quitté le registre de
    // production (fenêtre refermée), le rejeu est donc déclenché explicitement
    // sur les entrées retirées — cf. `replay_retired`, qui dit pourquoi elles ont
    // quitté le registre de production.
    let report = replay_retired(&pool, &manifest).await;

    let e = retired_entry(&report, ROLE_POSTABLE);
    assert_eq!(
        e.outcome.code(),
        "REPLAYED_SENTINELS_ABSENT",
        "UNE sentinelle absente suffit — un ET rendrait ici `SKIPPED`"
    );
    let missing: Vec<&str> = e
        .outcome
        .missing_sentinels()
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(
        missing,
        vec!["accounts.postable"],
        "UNE seule sentinelle manque — c'est tout l'enjeu du OU"
    );

    assert!(
        !account_postable(&pool, "2979").await,
        "le rejeu déclenché doit recalculer l'imputabilité du compte de résultat"
    );
}

/// **C3 — classe B, conditionnement.** Backup complet, dont le rôle du compte
/// `1100` a été **délibérément effacé**. Les deux sentinelles sont présentes :
/// la donnée du backup fait foi, l'entrée est **sautée**, et le rôle effacé le
/// reste.
///
/// # Ce que ce test discrimine
///
/// Le **conditionnement** de la classe B — il tombe si l'entrée est rendue
/// inconditionnelle, un rejeu réécrivant alors `'Receivable'` sur un champ que
/// l'administrateur avait vidé.
///
/// ⚠️ **« Poser `role` / `postable` à la main sur des valeurs non standard » ne
/// suffirait PAS** — le montage littéral produirait un test **muet**. Les dix
/// `UPDATE` de rôle sont gardés `role IS NULL`, donc no-op sur un rôle
/// renseigné ; et les deux `UPDATE` de `postable` visent des états que l'API ne
/// peut pas produire, `effective_postable` (`accounts.rs:126-131`) forçant
/// `postable = false` sur un compte à rôle `CurrentYearResult` ou à enfants
/// actifs, **à la création comme à la mise à jour**. Un rejeu inconditionnel
/// serait alors entièrement no-op et la mutation 3 ne rougirait pas.
///
/// Le montage discriminant est **atteignable par l'API** : `PUT /accounts/{id}`
/// documente `role: null` comme l'acte de retrait (`routes/accounts.rs:70`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_skips_role_backfill_when_sentinels_are_present(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "C3").await;

    // Le retrait délibéré, dans la base source.
    sqlx::query("UPDATE accounts SET role = NULL WHERE company_id = ? AND number = '1100'")
        .bind(biz.ctx.company_id)
        .execute(&pool)
        .await
        .expect("retrait délibéré du rôle du compte 1100");
    assert_eq!(
        account_role(&pool, "1100").await,
        None,
        "pré-condition : le rôle est effacé dans la source"
    );

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;
    // Story 24-2 (#371) : ces deux entrées-là ont quitté le registre de
    // production (fenêtre refermée), le rejeu est donc déclenché explicitement
    // sur les entrées retirées — cf. `replay_retired`, qui dit pourquoi elles ont
    // quitté le registre de production.
    let report = replay_retired(&pool, &manifest).await;

    assert_eq!(
        account_role(&pool, "1100").await,
        None,
        "la donnée du backup fait foi : un rôle DÉLIBÉRÉMENT effacé doit le rester"
    );

    let e = retired_entry(&report, ROLE_POSTABLE);
    assert_eq!(
        e.outcome.code(),
        "SKIPPED",
        "sentinelles présentes → skip strict, aucun statement envoyé à la base"
    );
    assert_eq!(
        e.outcome.missing_sentinels().len(),
        0,
        "aucune sentinelle manquante"
    );
    assert_eq!(e.rows_affected, 0, "un skip strict ne touche aucune ligne");
}

/// **C5 — l'ordre de rejeu est un invariant.** Backup sans `accounts.role`, sans
/// `accounts.postable` et sans `invoice_lines.revenue_account_id`, dont l'unique
/// candidat du backfill de produit est le **compte de résultat de l'exercice**
/// n° `2979`.
///
/// # Ce que ce test discrimine
///
/// L'**ordre croissant** des versions. En ordre correct, `20260722000001` rend
/// `2979` non imputable **avant** que `20260729000001` ne cherche ses candidats,
/// qu'il restreint à `a.postable = TRUE` : plus aucun candidat, la ligne reste
/// `NULL`. En ordre inversé, le backfill de produit verrait `postable = TRUE`
/// partout — la valeur `DEFAULT` que le restore vient de poser — retiendrait
/// `2979` et l'écrirait sur les lignes.
///
/// ⚠️ **Retirer `postable` du manifeste est INDISPENSABLE.** S'il y restait, il
/// vaudrait déjà `FALSE` sur `2979` : le restore reposerait la valeur telle
/// quelle et le test passerait **dans les deux ordres**, sans rien discriminer.
///
/// ⚠️ **NE PAS AJOUTER de ligne d'écriture : cela INVERSE le test.**
/// `HAVING COUNT(*) = 1` (`20260729000001:264`) compte les candidats de
/// l'écriture **entière**, et une facture canonique en produit déjà exactement
/// un. Avec une ligne de plus : en ordre **correct**, `2979` est écarté et il
/// reste un candidat → la ligne reçoit `3000` et l'attendu échoue ; en ordre
/// **inversé**, deux candidats → `HAVING` échoue → la ligne reste `NULL` et le
/// test passe. Rouge sur l'implémentation correcte, vert sur la fautive.
///
/// ⚠️ **NE PAS créer d'écriture séparée** : `jel.entry_id = i.journal_entry_id`
/// (`:254`) la rendrait invisible au backfill — muet dans les deux ordres.
///
/// Le candidat s'obtient donc en **REPOINTANT** l'unique ligne de crédit de
/// produit, par SQL direct sur la base source. Aucun chemin applicatif ne peut
/// produire cet état : `POST /invoices` refuse un compte de produit non
/// imputable ; l'écriture d'une **facture** ne se modifie pas (la modification,
/// rouverte par la Story 15-8a, refuse une écriture possédée par une pièce —
/// `OWNED_BY_INVOICE` — et appliquerait de toute façon la garde de postabilité) ;
/// et `2979` **naît** non imputable, le seed
/// appliquant `is_postable`, jumelle pure d'`effective_postable`. Le repointage
/// préserve en outre l'équilibre débit/crédit, qu'aucun `CHECK` ne protège.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_replays_backfills_in_increasing_version_order(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "C5").await;
    let invoice_id = validated_invoice(&pool, &biz).await;
    let result_account = biz.accounts["2979"];

    // Repointage de l'unique ligne de crédit de produit vers `2979`.
    let repointed = sqlx::query(
        "UPDATE journal_entry_lines jel \
         JOIN invoices i ON i.journal_entry_id = jel.entry_id \
         SET jel.account_id = ? \
         WHERE i.id = ? AND jel.credit > 0 AND jel.credit = i.total_amount",
    )
    .bind(result_account)
    .bind(invoice_id)
    .execute(&pool)
    .await
    .expect("repointage de la ligne de crédit de produit")
    .rows_affected();
    assert_eq!(repointed, 1, "exactement une ligne de crédit à repointer");

    // Assertion de montage : l'écriture compte EXACTEMENT un candidat au sens du
    // critère, et c'est bien `2979`. Sans elle, un montage décalé rendrait le
    // test muet plutôt que discriminant.
    let candidates: Vec<i64> = sqlx::query_scalar(
        "SELECT jel.account_id FROM journal_entry_lines jel \
         JOIN invoices i ON i.journal_entry_id = jel.entry_id \
         WHERE i.id = ? AND jel.credit > 0 AND jel.credit = i.total_amount",
    )
    .bind(invoice_id)
    .fetch_all(&pool)
    .await
    .expect("candidats du critère d'unicité");
    assert_eq!(
        candidates,
        vec![result_account],
        "montage : UN seul candidat, et c'est le compte de résultat de l'exercice"
    );

    // L'état « pré-16-1a » des lignes s'obtient par le seul `strip_column` :
    // retirée des `columnNames`, la colonne n'est pas citée par l'`INSERT` du
    // restore et reprend son défaut, `NULL`. Un `UPDATE … SET NULL` sur la base
    // source avant export serait redondant — c'est déjà ainsi que procède C1.
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(&mut manifest, "accounts", "role");
    strip_column(&mut manifest, "accounts", "postable");
    strip_column(&mut manifest, "invoice_lines", "revenue_account_id");
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;
    // Story 24-2 (#371) : ces deux entrées-là ont quitté le registre de
    // production (fenêtre refermée), le rejeu est donc déclenché explicitement
    // sur les entrées retirées — cf. `replay_retired`, qui dit pourquoi elles ont
    // quitté le registre de production.
    let report = replay_retired(&pool, &manifest).await;

    assert!(
        !account_postable(&pool, "2979").await,
        "montage : le rejeu de `20260722000001` doit avoir rendu 2979 non imputable"
    );
    assert_eq!(
        line_accounts(&pool, invoice_id).await,
        vec![None, None],
        "ordre CROISSANT : 2979 est rendu non imputable AVANT que le backfill de produit \
         ne cherche ses candidats, il n'en reste donc aucun et la ligne reste NULL. \
         En ordre inversé, `postable` vaudrait TRUE (valeur DEFAULT posée par le restore) \
         et 2979 serait écrit sur les lignes."
    );

    // L'ordre se lit AUSSI dans le rapport, et pas seulement dans son effet :
    // une inversion qui, par accident, laisserait la donnée correcte serait
    // sinon invisible ici.
    let versions: Vec<i64> = report.iter().map(|e| e.version).collect();
    // ⚠️ Story 25-2-c (#381) — **quatre** entrées désormais, et non deux. La
    // création de `journal_entry_number_sequences` a refermé la fenêtre
    // d'importabilité au-delà de `20260828000001` et `20260910000001`, qui ont
    // donc rejoint le registre des retirés. Ce test n'observe pas un défaut : il
    // observe une liste qui s'est allongée, et l'ordre CROISSANT — le seul objet
    // de son assertion — reste vérifié.
    // ⚠️ Story 32-5a (#723) — **cinq** entrées : la création de `mcp_keys` a
    // refermé la fenêtre sur le rejeu du lettrage (`LETTERING_BACKFILL`), passé à
    // son tour au registre retiré, en dernier.
    assert_eq!(
        versions,
        vec![
            ROLE_POSTABLE,
            REVENUE_BACKFILL,
            SETTLEMENT_TYPE,
            AUDIT_ACTOR_LABEL,
            LETTERING_BACKFILL
        ],
        "le rejeu suit l'ordre de version CROISSANT"
    );
}

/// ⛔ **Le rapport d'import reflète EXACTEMENT le registre de production.**
///
/// ⚠️ **Ce cas a déjà fait son office une fois, et c'est ce qui le justifie.**
/// Écrit en Story 24-2 (#371) sous le nom « l'import ne rejoue plus rien » — la
/// création de `invoice_settlements` ayant refermé la fenêtre d'importabilité
/// au-delà des deux entrées d'alors —, il a **rougi dès la Story 24-3** (#372),
/// qui en inscrit une nouvelle. C'est exactement le garde-fou annoncé : *« si
/// quelqu'un ré-inscrit une entrée sans vérifier qu'elle est DANS la fenêtre,
/// il rougit et force à relire le triage. »* Le triage a été relu, l'entrée est
/// légitime, et l'assertion suit.
///
/// Elle est écrite **contre le registre** et non contre une liste recopiée :
/// une entrée ajoutée ou retirée sans mise à jour du triage la fait rougir.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_report_mirrors_the_production_registry(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "CW").await;
    let _invoice_id = validated_invoice(&pool, &biz).await;

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    let report = backfill_report(&pool).await;
    let attendues: Vec<i64> = kesh_db::post_restore::POST_RESTORE_BACKFILLS
        .iter()
        .map(|e| e.version)
        .collect();
    let rendues: Vec<i64> = report
        .iter()
        .map(|e| e["version"].as_i64().expect("version au rapport"))
        .collect();
    assert_eq!(
        rendues, attendues,
        "le rapport doit porter une entrée par entrée du registre, dans l'ordre"
    );

    // ⚠️ L'issue attendue se DÉDUIT de la classe déclarée, jamais écrite en dur
    // (Story 15-1a2-ii, R3-1 = F3-1). Le backup vient du binaire COURANT : il
    // porte donc toute colonne sentinelle, et une entrée de classe B doit être
    // SAUTÉE — un `REPLAYED_*` signalerait une sentinelle qui ne détecte plus
    // rien. Une entrée de classe A est rejouée à chaque import, et sur cette
    // base à jour (une facture validée, non soldée) elle ne touche rien.
    //
    // Story 33-1a (#926) : le registre n'est plus vide, l'assertion de montage de la
    // 15-1a2-ii revient, et la boucle qui suit a de nouveau matière.
    assert!(
        !report.is_empty(),
        "montage : le registre de production porte au moins une entrée"
    );
    for (e, entree) in report
        .iter()
        .zip(kesh_db::post_restore::POST_RESTORE_BACKFILLS.iter())
    {
        let attendue = match entree.trigger {
            kesh_db::post_restore::BackfillTrigger::Unconditional => "REPLAYED_UNCONDITIONAL",
            kesh_db::post_restore::BackfillTrigger::Sentinels(_) => "SKIPPED",
        };
        assert_eq!(
            e["outcome"], attendue,
            "entrée {} : got {e:?}",
            entree.label
        );
        assert_eq!(
            e["rows_affected"], 0,
            "entrée {} : base à jour ⇒ aucune ligne touchée, got {e:?}",
            entree.label
        );
    }
}

// ============================================================================
// Story 15-1a2-ii (#518) — AC16 : le rattrapage du lettrage rejoué à l'import
//
// ⚠️ Story 32-5a (#723) : M1 a quitté le registre de production (la création
// de `mcp_keys` a refermé la fenêtre). Les cas ci-dessous la rejouent par
// `replay_retired`, sur la base que l'import vient de restaurer, et lisent son
// entrée au rapport typé (`retired_entry`) — motif de la 24-2.
// ============================================================================

/// Version de M1, au registre retiré (classe A) depuis la Story 32-5a.
const LETTERING_BACKFILL: i64 = 20261010000001;

/// Les marques de toutes les lignes, triées par ligne.
async fn lettering_marks(pool: &MySqlPool) -> Vec<(i64, Option<i64>, Option<String>)> {
    sqlx::query_as(
        "SELECT id, lettering_key, lettering_origin FROM journal_entry_lines ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .expect("marques")
}

/// Les marques des lignes de l'écriture `entry_id`, dans l'ordre des positions.
async fn entry_marks(pool: &MySqlPool, entry_id: i64) -> Vec<(Option<i64>, Option<String>)> {
    sqlx::query_as(
        "SELECT lettering_key, lettering_origin FROM journal_entry_lines WHERE entry_id = ? \
         ORDER BY line_order",
    )
    .bind(entry_id)
    .fetch_all(pool)
    .await
    .expect("marques de l'écriture")
}

/// La marque de la ligne de l'écriture `entry_id` sur le compte `account_id`.
async fn line_mark(
    pool: &MySqlPool,
    entry_id: i64,
    account_id: i64,
) -> (Option<i64>, Option<String>) {
    sqlx::query_as(
        "SELECT lettering_key, lettering_origin FROM journal_entry_lines \
         WHERE entry_id = ? AND account_id = ?",
    )
    .bind(entry_id)
    .bind(account_id)
    .fetch_one(pool)
    .await
    .expect("marque de la ligne")
}

/// Les pièces du lettrage, posées par les GESTES (qui lettrent) : une facture
/// client soldée, une facture fournisseur payée, une facture fournisseur
/// annulée (achat contre-passé), une écriture manuelle contre-passée.
struct LetteringPieces {
    sale_entry: i64,
    settlement_entry: i64,
    purchase_entry: i64,
    payment_entry: i64,
    cancelled_purchase_entry: i64,
    manual_entry: i64,
    receivable: i64,
    payable: i64,
}

async fn lettering_pieces(pool: &MySqlPool, biz: &Business) -> LetteringPieces {
    lettering_pieces_au(
        pool,
        biz,
        chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
        chrono::NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
    )
    .await
}

/// [`lettering_pieces`] à des dates données : la facture de vente à `vente`, tout
/// le reste (règlement, achat, écriture manuelle) à `le` (Story 107-1).
async fn lettering_pieces_au(
    pool: &MySqlPool,
    biz: &Business,
    vente: chrono::NaiveDate,
    le: chrono::NaiveDate,
) -> LetteringPieces {
    use kesh_db::entities::{
        Journal, NewJournalEntry, NewJournalEntryLine, NewSupplierInvoice, NewSupplierInvoiceLine,
        SettlementChoice,
    };
    use kesh_db::repositories::{
        invoice_settlements, invoice_settlements_write, journal_entries, supplier_invoices,
    };
    let company = biz.ctx.company_id;
    let user = biz.ctx.user_id;
    let caisse = biz.accounts["1000"];
    let receivable = biz.accounts["1100"];
    let payable = biz.accounts["2000"];

    let invoice = validated_invoice_au(pool, biz, vente).await;
    let due = invoice_settlements::amount_due(pool, invoice)
        .await
        .expect("reste dû");
    let settlement_entry = invoice_settlements_write::settle_invoice(
        pool,
        Acteur::utilisateur(user),
        company,
        invoice,
        SettlementChoice::InternalAccount { account_id: caisse },
        due,
        le,
        common::invoice_version(pool, invoice).await,
    )
    .await
    .expect("règlement complet")
    .journal_entry_id;
    let sale_entry: i64 = sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(invoice)
        .fetch_one(pool)
        .await
        .unwrap();

    let supplier: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_supplier) \
         VALUES (?, 'Entreprise', 'Fournisseur 15-1a2-ii', TRUE) RETURNING id",
    )
    .bind(company)
    .fetch_one(pool)
    .await
    .expect("fournisseur");
    let supplier_invoice = |numero: &'static str| async move {
        supplier_invoices::create_validated(
            pool,
            NewSupplierInvoice {
                prices_include_vat: false,
                company_id: company,
                contact_id: supplier,
                supplier_invoice_number: Some(numero.into()),
                invoice_date: le,
                due_date: None,
                creditor_iban: None,
                creditor_qr_iban: None,
                payment_reference: None,
                expected_payment_amount: None,
                project_id: None,
                lines: vec![NewSupplierInvoiceLine {
                    vat_code_id: None,
                    vat_amount: None,
                    declared_base_amount: None,
                    description: "Achat".into(),
                    quantity: dec!(1),
                    unit_price: dec!(50),
                    vat_rate: dec!(0),
                    expense_account_id: biz.accounts["4000"],
                }],
            },
            Acteur::utilisateur(user),
        )
        .await
        .expect("facture fournisseur")
        .invoice
    };
    let paid = supplier_invoice("FF-PAYEE").await;
    let payment_entry = supplier_invoices::pay(
        pool,
        company,
        paid.id,
        SettlementChoice::InternalAccount { account_id: caisse },
        le,
        Acteur::utilisateur(user),
    )
    .await
    .expect("paiement")
    .invoice
    .settlement_journal_entry_id
    .expect("écriture de paiement");
    let cancelled = supplier_invoice("FF-ANNULEE").await;
    supplier_invoices::cancel(pool, company, cancelled.id, Acteur::utilisateur(user))
        .await
        .expect("annulation");

    let fy: i64 = sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ?")
        .bind(company)
        .fetch_one(pool)
        .await
        .unwrap();
    let manual = journal_entries::create(
        pool,
        fy,
        kesh_db::entities::audit_log::Acteur::utilisateur(user),
        NewJournalEntry {
            company_id: company,
            entry_date: le,
            journal: Journal::OD,
            description: "Écriture manuelle 15-1a2-ii".into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: caisse,
                    debit: dec!(20),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: payable,
                    debit: dec!(0),
                    credit: dec!(20),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        },
    )
    .await
    .expect("écriture manuelle");
    journal_entries::reverse(
        pool,
        company,
        manual.entry.id,
        kesh_db::entities::audit_log::Acteur::utilisateur(user),
        crate::common::jour::aujourd_hui_test(),
    )
    .await
    .expect("contre-passation");

    let pieces = LetteringPieces {
        sale_entry,
        settlement_entry,
        purchase_entry: paid.purchase_journal_entry_id.expect("écriture d'achat"),
        payment_entry,
        cancelled_purchase_entry: cancelled
            .purchase_journal_entry_id
            .expect("écriture d'achat"),
        manual_entry: manual.entry.id,
        receivable,
        payable,
    };
    // Montage : les gestes ont lettré.
    let (k, o) = line_mark(pool, pieces.sale_entry, receivable).await;
    assert!(
        k.is_some() && o.as_deref() == Some("document"),
        "montage : vente lettrée"
    );
    let (k, o) = line_mark(pool, pieces.purchase_entry, payable).await;
    assert!(
        k.is_some() && o.as_deref() == Some("document"),
        "montage : achat lettré"
    );
    let (k, o) = line_mark(pool, pieces.cancelled_purchase_entry, payable).await;
    assert!(
        k.is_some() && o.as_deref() == Some("reversal"),
        "montage : achat annulé"
    );
    assert!(
        entry_marks(pool, pieces.manual_entry)
            .await
            .iter()
            .all(|m| m.1.as_deref() == Some("reversal")),
        "montage : paire manuelle"
    );
    pieces
}

/// Efface toutes les marques en SQL brut — une base « d'avant la 15-1a2 ».
async fn erase_marks(pool: &MySqlPool) -> u64 {
    sqlx::query(
        "UPDATE journal_entry_lines SET lettering_key = NULL, lettering_origin = NULL \
         WHERE lettering_key IS NOT NULL",
    )
    .execute(pool)
    .await
    .expect("effacement")
    .rows_affected()
}

/// AC16 (a) — une sauvegarde **sans** lettrage (marques à `NULL` dans l'archive)
/// importée puis rejouée par le registre retiré (Story 32-5a) : les groupes
/// `document` et la paire `reversal` de l'achat annulé sont posés, le rapport
/// typé nomme M1 `REPLAYED_UNCONDITIONAL` ; la paire de la contre-passation
/// manuelle reste **ouverte** (M2 n'est pas rejouée).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_replays_document_lettering(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "LA").await;
    let p = lettering_pieces(&pool, &biz).await;
    assert!(erase_marks(&pool).await > 0, "montage : marques effacées");

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    let report = replay_retired(&pool, &manifest).await;
    let m1 = retired_entry(&report, LETTERING_BACKFILL);
    assert_eq!(m1.outcome.code(), "REPLAYED_UNCONDITIONAL", "{m1:?}");
    assert!(m1.rows_affected > 0, "{m1:?}");

    let vente = line_mark(&pool, p.sale_entry, p.receivable).await;
    assert_eq!(vente.1.as_deref(), Some("document"), "vente lettrée");
    assert_eq!(
        line_mark(&pool, p.settlement_entry, p.receivable).await,
        vente
    );
    let achat = line_mark(&pool, p.purchase_entry, p.payable).await;
    assert_eq!(achat.1.as_deref(), Some("document"), "achat lettré");
    assert_eq!(line_mark(&pool, p.payment_entry, p.payable).await, achat);
    let annule = line_mark(&pool, p.cancelled_purchase_entry, p.payable).await;
    assert_eq!(annule.1.as_deref(), Some("reversal"), "achat annulé lettré");
    assert!(
        entry_marks(&pool, p.manual_entry)
            .await
            .iter()
            .all(|m| m.0.is_none()),
        "la paire manuelle reste ouverte : M2 n'est pas rejouée"
    );
}

/// AC16 (b) — une paire `reversal` **libre** délettrée à la main (`DELETE
/// /letterings`), sauvegardée puis réimportée, **reste délettrée** : son `NULL`
/// est un choix de l'utilisateur, que le rejeu ne réécrit pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_keeps_a_dissolved_free_reversal_pair(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "LB").await;
    let p = lettering_pieces(&pool, &biz).await;
    let cles: std::collections::BTreeSet<i64> = entry_marks(&pool, p.manual_entry)
        .await
        .into_iter()
        .filter_map(|m| m.0)
        .collect();
    assert!(!cles.is_empty(), "montage : la paire manuelle est lettrée");
    for cle in cles {
        let resp = app
            .client
            .delete(app.url(&format!("/api/v1/letterings/{cle}")))
            .header("Authorization", format!("Bearer {}", biz.ctx.jwt))
            .send()
            .await
            .unwrap();
        assert!(
            resp.status().is_success(),
            "délettrage à la main : {}",
            resp.status()
        );
    }

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    let report = replay_retired(&pool, &manifest).await;
    assert_eq!(
        retired_entry(&report, LETTERING_BACKFILL).outcome.code(),
        "REPLAYED_UNCONDITIONAL"
    );
    assert!(
        entry_marks(&pool, p.manual_entry)
            .await
            .iter()
            .all(|m| m.0.is_none()),
        "la paire délettrée à la main reste délettrée"
    );
}

/// AC16 (c) — une base **à jour**, portant des pièces lettrées par les gestes
/// (facture client soldée, facture fournisseur payée, facture fournisseur
/// annulée — les trois étapes de M1), sans pièce rendue lettrable depuis,
/// réimportée : marques inchangées **et** `rows_affected == 0` pour M1. sqlx pose
/// `CLIENT_FOUND_ROWS` : un M1 privé de sa garde `lettering_key IS NULL`
/// trouverait les lignes déjà lettrées et compterait > 0 en les réécrivant à
/// l'identique, là où « marques inchangées » resterait vert.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_an_up_to_date_base_is_a_noop(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "LC").await;
    lettering_pieces(&pool, &biz).await;
    let avant = lettering_marks(&pool).await;

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    let report = replay_retired(&pool, &manifest).await;
    let m1 = retired_entry(&report, LETTERING_BACKFILL);
    assert_eq!(m1.outcome.code(), "REPLAYED_UNCONDITIONAL", "{m1:?}");
    assert_eq!(
        m1.rows_affected, 0,
        "M1 ne touche rien sur une base à jour : {m1:?}"
    );
    assert_eq!(lettering_marks(&pool).await, avant, "marques inchangées");
}

/// AC16 (d) — une facture historique **entièrement close**, restée non lettrée
/// (abstention), dont un administrateur lève ensuite la borne : la pièce reste
/// ouverte en vivant (rien ne la resynchronise) ; exportée puis réimportée, M1
/// **la lettre**. C'est l'état 1 de la justification de classe A — le rejeu n'y
/// est pas un no-op strict, et ce test le nomme.
///
/// Recette (validation P3, F3-3 — un geste vivant lettre toujours) : facture
/// validée et réglée en période ouverte ; marques effacées en SQL brut ; borne
/// posée après le règlement ; puis `unlock_books`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_letters_a_reopened_historical_piece(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "LD").await;
    // Story 107-1 (#1125) : pièces et borne suivent le jour du test (la borne
    // vient après le règlement et reste antérieure au jour).
    let p = lettering_pieces_au(
        &pool,
        &biz,
        crate::common::jour::jours_avant(40),
        crate::common::jour::jours_avant(30),
    )
    .await;
    erase_marks(&pool).await;
    let borne = crate::common::jour::jours_avant(20);
    // Story 35-5a0 (D4, revue P2) : le jour que reçoivent `lock_books` / `unlock_books`.
    companies::lock_books(
        &pool,
        Acteur::utilisateur(biz.ctx.user_id),
        biz.ctx.company_id,
        borne,
        crate::common::jour::aujourd_hui_test(),
    )
    .await
    .expect("borne posée après le règlement");
    companies::unlock_books(
        &pool,
        biz.ctx.user_id,
        biz.ctx.company_id,
        None,
        "réouverture".into(),
        crate::common::jour::aujourd_hui_test(),
    )
    .await
    .expect("borne levée");
    assert_eq!(
        line_mark(&pool, p.sale_entry, p.receivable).await,
        (None, None),
        "en vivant, la pièce rouverte reste ouverte"
    );

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    let report = replay_retired(&pool, &manifest).await;
    let m1 = retired_entry(&report, LETTERING_BACKFILL);
    assert!(m1.rows_affected > 0, "{m1:?}");
    let vente = line_mark(&pool, p.sale_entry, p.receivable).await;
    assert_eq!(
        vente.1.as_deref(),
        Some("document"),
        "M1 lettre la pièce rouverte"
    );
    assert_eq!(
        line_mark(&pool, p.settlement_entry, p.receivable).await,
        vente
    );
}

// ============================================================================
// Story 22-1 (#294/#295) — la jambe IMPORT du mécanisme D6
// ============================================================================

/// AC6 — un backup antérieur à la Story 22-1 arrive avec
/// `client_number_canonical` vide : le backfill Rust, appelé en fin d'import,
/// le remplit. C'est l'esprit du garde-fou P7 tenu SANS entrée au registre
/// SQL — la migration est du DDL pur, seul ce chemin rejoue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_backfills_client_number_canonical(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "cn_backfill").await;

    // Contact legacy : numéro posé, canonique volontairement NULL — l'INSERT
    // brut reproduit l'état d'un backup produit avant la story. Passer par le
    // repository serait un contresens : il remplit la canonique.
    sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, client_number) \
         VALUES (?, 'Personne', 'Legacy CN', TRUE, 'CL\u{00C9}-IMP-1')",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();

    let backup = export_backup(&app, &ctx.jwt).await;
    let resp = post_import(&app, &ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "import d'un backup sain : 200");

    let canonical: Option<String> = sqlx::query_scalar(
        "SELECT CAST(client_number_canonical AS CHAR) FROM contacts \
         WHERE client_number = 'CL\u{00C9}-IMP-1'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        canonical.as_deref(),
        Some("cl\u{00E9}-imp-1"),
        "le backfill d'import remplit la canonique du parc restauré"
    );
}

/// AC6/D5 — un backup en COLLISION est refusé en **400
/// `IMPORT_CLIENT_NUMBER_COLLISION`**, rapport nominatif dans
/// `details.report`, et l'état précédent est préservé (rollback). Un backup
/// en collision ne s'installe pas : il se répare d'abord.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_refuses_client_number_collision_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "cn_collision").await;

    for (name, number) in [("Coll A", "CLI-IMP-1"), ("Coll B", "CLI\u{200B}-IMP-1")] {
        sqlx::query(
            "INSERT INTO contacts (company_id, contact_type, name, is_client, client_number) \
             VALUES (?, 'Personne', ?, TRUE, ?)",
        )
        .bind(ctx.company_id)
        .bind(name)
        .bind(number)
        .execute(&pool)
        .await
        .unwrap();
    }

    let backup = export_backup(&app, &ctx.jwt).await;
    let resp = post_import(&app, &ctx.jwt, backup).await;
    assert_eq!(resp.status(), 400, "backup en collision : refusé");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"], "IMPORT_CLIENT_NUMBER_COLLISION",
        "code dédié — l'intégrateur se fie au champ code : {body}"
    );
    let report = body["error"]["details"]["report"].as_str().unwrap_or("");
    assert!(
        report.contains("CLI-IMP-1") && report.contains("\\u{200b}"),
        "le rapport nomme les fiches, invisible ESCAPÉ (outil de réparation) : {report}"
    );

    // Rollback : les deux fiches d'origine sont intactes, canonique toujours
    // vide — rien n'a été ni supprimé ni backfillé.
    let (remaining, filled): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COUNT(client_number_canonical) FROM contacts \
         WHERE client_number LIKE '%IMP-1'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((remaining, filled), (2, 0), "état précédent préservé");
}

/// Story 106-1 (#2133, AC8) — un contact **archivé** dont la forme normalisée
/// dépasse 50 caractères ne fait plus refuser la sauvegarde : l'import répond
/// 200, la fiche saine est remplie, la canonique de l'archivé n'est pas écrite,
/// et le démarrage suivant (`remplir_numeros_client`) ne signale rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_accepts_an_archived_overlong_client_number(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "cn_archive_long").await;

    let ligatures = "\u{FB01}".repeat(50);
    for (name, number, active) in [
        ("Archivé long", ligatures.as_str(), false),
        ("Actif sain", "CLI-ARCH-1", true),
    ] {
        sqlx::query(
            "INSERT INTO contacts (company_id, contact_type, name, is_client, active, client_number) \
             VALUES (?, 'Personne', ?, TRUE, ?, ?)",
        )
        .bind(ctx.company_id)
        .bind(name)
        .bind(active)
        .bind(number)
        .execute(&pool)
        .await
        .unwrap();
    }

    let backup = export_backup(&app, &ctx.jwt).await;
    let resp = post_import(&app, &ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "l'archivé trop long ne refuse plus");

    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT name, CAST(client_number_canonical AS CHAR) FROM contacts \
         WHERE name IN ('Archivé long', 'Actif sain') ORDER BY name",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        rows,
        vec![
            ("Actif sain".to_string(), Some("cli-arch-1".to_string())),
            ("Archivé long".to_string(), None),
        ],
        "actif rempli, canonique de l'archivé non écrite"
    );

    let rapport = kesh_api::demarrage::remplir_numeros_client(&pool)
        .await
        .expect("démarrage sur la base restaurée");
    assert!(
        rapport.est_vide(),
        "le démarrage suivant ne signale rien : {}",
        rapport.rapport()
    );
}

/// Story 24-4c (#380) — **la restauration qui fait RECULER le verrou de période
/// laisse une trace, et cette trace porte l'ANCIENNE valeur.**
///
/// ⛔ Ce test existe parce que son absence était **cochée comme faite**. Deux
/// cases des tâches de la 24-4c affirmaient que ce chemin était testé ; il ne
/// l'était pas, et c'est la revue de code qui l'a vu. *Une case cochée est une
/// affirmation, et elle se vérifie comme les autres.*
///
/// ⚠️ **Le piège que ce test verrouille** : `companies` figure dans
/// `TABLES_TO_TRUNCATE`, donc l'import la VIDE avant de la ré-insérer. Lire la
/// borne à l'endroit où l'entrée d'audit s'écrit rapporterait la **nouvelle**
/// valeur comme étant l'ancienne — une trace qui ne trace rien, sur le chemin
/// même qu'elle existe pour couvrir. L'assertion sur `before` est donc le cœur
/// du test, pas un détail.
///
/// ⚠️ **L'action est `books.restored`, jamais `books.unlocked`** : ce dernier a
/// un seul producteur, le déverrouillage délibéré par un Admin. L'entrée écrite
/// ici est signée par `MIN(id)` des admins du dataset restauré — quelqu'un qui
/// n'a rien déverrouillé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_traces_a_receding_books_lock(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;

    // Source : un admin et sa company, SANS verrou de période.
    let a = seed_admin(&pool, "Source").await;
    let backup = export_backup(&app, &a.jwt).await;

    // Destination : la même installation, mais les livres y ont été verrouillés
    // depuis la sauvegarde.
    let borne = crate::common::jour::aujourd_hui_test() - chrono::Duration::days(30);
    sqlx::query("UPDATE companies SET books_locked_through = ?")
        .bind(borne)
        .execute(&pool)
        .await
        .unwrap();

    // Restaurer l'archive ramène la borne à NULL — le recul maximal.
    let resp = post_import(&app, &a.jwt, backup).await;
    assert_eq!(resp.status(), 200, "import → 200");

    let apres: Option<chrono::NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies ORDER BY id LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        apres.is_none(),
        "la borne suit les livres restaurés : {apres:?}"
    );

    // ⛔ L'entrée d'audit existe, porte le bon verbe, et surtout l'ANCIENNE valeur.
    let details: Option<String> = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log WHERE action = 'books.restored'",
    )
    .fetch_optional(&pool)
    .await
    .unwrap();
    let details = details.expect("une entrée `books.restored` doit exister — sans elle, la restauration est un déverrouillage SILENCIEUX");
    assert!(
        details.contains(&borne.to_string()),
        "la trace doit porter l'ANCIENNE borne ({borne}), relevée AVANT le restore : {details}"
    );

    // ⚠️ Et jamais `books.unlocked` : le filtre du réviseur doit rester utilisable.
    let usurpations: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'books.unlocked'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        usurpations, 0,
        "une restauration n'est pas un déverrouillage délibéré"
    );
}

/// Story 24-4c (#380) — une restauration qui fait **AVANCER** la borne n'écrit
/// **aucune** trace.
///
/// ⚠️ Le contre-test du précédent, et il n'est pas décoratif : une comparaison
/// écrite à la légère (`before != after`) tracerait aussi les avancées, et le
/// journal se remplirait d'entrées `books.restored` qui ne signalent rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_does_not_trace_an_advancing_books_lock(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;

    let a = seed_admin(&pool, "Source").await;
    // La source PORTE un verrou ; la destination n'en aura pas.
    let borne = crate::common::jour::aujourd_hui_test() - chrono::Duration::days(30);
    sqlx::query("UPDATE companies SET books_locked_through = ?")
        .bind(borne)
        .execute(&pool)
        .await
        .unwrap();
    let backup = export_backup(&app, &a.jwt).await;

    sqlx::query("UPDATE companies SET books_locked_through = NULL")
        .execute(&pool)
        .await
        .unwrap();

    let resp = post_import(&app, &a.jwt, backup).await;
    assert_eq!(resp.status(), 200);

    let traces: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'books.restored'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        traces, 0,
        "la borne AVANCE (NULL → date) : rien ne recule, donc rien à tracer"
    );
}

/// Story 24-4c (#380) · AC 4 — ⛔ **le verrou tient sous la VALIDATION D'UNE
/// FACTURE, pas seulement sous la saisie manuelle.**
///
/// C'est le point que l'AC 4 exigeait et qu'aucun test n'exerçait : une garde
/// posée aux routes aurait laissé onze chemins ouverts, et valider une facture
/// antidatée aurait produit exactement l'écriture que la story interdit — le
/// fait qu'elle vienne d'une pièce n'y change rien.
///
/// ⚠️ Ce test vit ici et non dans `period_lock_e2e.rs` parce que le montage
/// d'une facture validée (société, contact, séquences, réglages de facturation)
/// existe **déjà** dans ce fichier. *Un fixture qu'on porte est un fixture
/// qu'on duplique, et deux copies divergent.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn validating_a_backdated_invoice_is_refused_by_the_period_lock(pool: MySqlPool) {
    let _app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Verrou").await;

    // La borne tombe APRÈS la date de la facture (jour − 40) et avant
    // aujourd'hui — les deux conditions que `lock_books` impose.
    // Story 107-1 (#1125) : la borne et la facture suivent le jour du test.
    let borne = crate::common::jour::jours_avant(20);
    sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
        .bind(borne)
        .bind(biz.ctx.company_id)
        .execute(&pool)
        .await
        .unwrap();

    let invoice_id = invoices::create(
        &pool,
        Acteur::utilisateur(biz.ctx.user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: biz.ctx.company_id,
            contact_id: biz.contact_id,
            date: crate::common::jour::jours_avant(40),
            due_date: None,
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                description: "Prestation antidatée".into(),
                quantity: dec!(1),
                unit_price: dec!(100.00),
                vat_rate: dec!(0),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
            }],
        },
    )
    .await
    .map(|(inv, _)| inv.id)
    .expect("le brouillon se crée : il ne porte aucune écriture");

    let err = invoices::validate_invoice(
        &pool,
        biz.ctx.company_id,
        invoice_id,
        Acteur::utilisateur(biz.ctx.user_id),
    )
    .await
    .expect_err("valider produit l'écriture de vente — le verrou doit la refuser");

    assert!(
        matches!(err, kesh_db::errors::DbError::PeriodLocked { .. }),
        "le refus doit être PeriodLocked et non un message générique, or : {err:?}"
    );

    // ⛔ Et rien n'est entré : la validation est atomique, la facture reste brouillon.
    let statut: String = sqlx::query_scalar("SELECT status FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        statut, "draft",
        "un refus ne doit rien laisser à moitié fait"
    );
}

// ============================================================================
// Story 25-1a (#377) — la piste d'audit traverse l'import par le chemin HTTP
// ============================================================================

/// Version de l'entrée de registre que ces deux cas discriminent.
const AUDIT_ACTOR_LABEL: i64 = 20260910000001;

/// Les libellés d'acteur présents en base, triés — la sonde des deux cas.
async fn actor_labels(pool: &MySqlPool) -> Vec<String> {
    let mut v: Vec<String> =
        sqlx::query_scalar("SELECT actor_label FROM audit_log ORDER BY id ASC")
            .fetch_all(pool)
            .await
            .expect("lecture des libellés d'acteur");
    v.sort();
    v
}

// ⚠️ Story 25-2-c (#381) — `report_entry` a été SUPPRIMÉ, et son absence est un
// fait, pas un oubli. Il sélectionnait une entrée dans le rapport d'audit de
// `admin.full_import` ; ses trois derniers appelants — les cas C7, C7-bis et
// C7-ter du libellé d'acteur — lisent désormais le rapport rendu par
// `replay_retired`, l'entrée `20260910000001` ayant quitté le registre de
// production quand `journal_entry_number_sequences` a refermé la fenêtre
// d'importabilité. Le compilateur l'a signalé `never used` ; le garder sous un
// `#[allow(dead_code)]` aurait fait taire un signal juste.
//
// `backfill_report`, lui, reste employé : d'autres cas lisent toujours le
// rapport d'audit de l'import.

/// **C7 — un backup PRÉ-25-1a s'importe, et ses entrées d'audit ressortent
/// NOMMÉES.** Le manifeste est privé de `audit_log.actor_label` : la sentinelle
/// manque, l'entrée `20260910000001` se rejoue, et les lignes venues de
/// l'archive reçoivent le nom de leur acteur.
///
/// # Ce que ce test discrimine, et pourquoi les tests existants ne le font pas
///
/// C'est le **seul** cas qui traverse la chaîne complète — export, retrait de la
/// colonne, `POST /admin/full-import`, fusion, rejeu post-restore — sur la
/// table `audit_log`. `restore_merges_audit_log_and_keeps_actor_names`
/// (`kesh-db`) exerce `restore_tables_in_tx` en direct, avec des lignes **déjà
/// pourvues** du libellé : il prouve la fusion, jamais le rejeu.
///
/// ⛔ **L'assertion porte sur l'ABSENCE de libellé vide, et c'est délibéré.**
/// Sans le rejeu, la ligne réinsérée depuis l'archive porterait `''` — la valeur
/// `DEFAULT` de la colonne, que le restore repose puisque la colonne manque au
/// manifeste. Asserter « aucun `''` » tombe donc dès que l'entrée du registre
/// est neutralisée, alors qu'asserter la seule ligne d'origine passerait
/// toujours : elle, la fusion la laisse intacte.
///
/// ⚠️ **La fusion produit un DOUBLON attendu — parce que les colonnes de l'archive
/// diffèrent de celles de la base** (archive privée d'`actor_label`) : la
/// restauration ne dédoublonne alors pas (Story 110-1, #1964 ; elle ne reconnaît
/// une entrée identique que colonnes égales). `audit_log` étant exclue du
/// `DELETE`, la ligne d'origine reste ET sa jumelle d'archive est réinsérée sous
/// un nouvel `id`. Les deux doivent porter le même nom d'acteur — l'une parce
/// qu'elle ne fut jamais touchée, l'autre par le rejeu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_replays_actor_label_when_column_is_absent(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "al_absent").await;

    // Une entrée d'audit écrite par le chemin réel : le sous-SELECT du
    // repository pose le libellé, comme en production.
    let mut tx = pool.begin().await.expect("begin");
    kesh_db::repositories::audit_log::insert_in_tx(
        &mut tx,
        kesh_db::entities::NewAuditLogEntry::user(ctx.user_id, "test.trace", "contact", 1, None),
    )
    .await
    .expect("écriture de l'entrée d'audit source");
    tx.commit().await.expect("commit");

    assert_eq!(
        actor_labels(&pool).await,
        vec!["al_absent_user".to_string()],
        "pré-condition : la source porte UNE entrée, nommée"
    );

    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(&mut manifest, "audit_log", "actor_label");
    import_ok(&app, &ctx.jwt, &manifest, &data).await;
    // ⚠️ Story 25-2-c (#381) — `20260910000001` a quitté le registre de
    // production : la création de `journal_entry_number_sequences` a refermé la
    // fenêtre d'importabilité au-delà d'elle. Le rejeu se déclenche donc
    // explicitement sur les entrées retirées, exactement comme la Story 24-2
    // l'a fait pour ses deux prédécesseurs.
    //
    // ⛔ **Ce que ce basculement coûte, et pourquoi il est acceptable.** Ce test
    // n'éprouve plus le comportement réel d'un import, mais la MACHINERIE de
    // rejeu. C'est légitime seulement parce que le cas simulé est devenu
    // INATTEIGNABLE : une instance qui porte `journal_entry_number_sequences`
    // (17 septembre) porte forcément `actor_label` (10 septembre) — sqlx
    // n'applique pas les migrations dans le désordre —, et un backup dépourvu de
    // la table est refusé au contrôle de couverture bien avant tout rejeu. *Si ce
    // raisonnement est faux, ce commentaire est l'endroit où le contester.*
    let report = replay_retired(&pool, &manifest).await;

    // ⛔ Le cœur du cas : plus aucune ligne sans nom d'acteur.
    let vides: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE actor_label = ''")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        vides, 0,
        "le rejeu doit nommer l'acteur des entrées venues de l'archive — \
         sans lui elles resteraient au DEFAULT '' de la colonne"
    );

    // La ligne d'origine ET sa jumelle d'archive portent le même nom. Le compte
    // est EXACT : une borne lâche laisserait passer une fusion qui perd une
    // ligne ou en duplique trois.
    let traces: Vec<String> = sqlx::query_scalar(
        "SELECT actor_label FROM audit_log WHERE action = 'test.trace' ORDER BY id ASC",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        traces,
        vec!["al_absent_user".to_string(), "al_absent_user".to_string()],
        "fusion : la ligne d'origine est conservée, celle de l'archive est ajoutée et nommée"
    );

    // Et le rapport le DIT — sinon un exploitant ne saurait pas qu'un rattrapage
    // a eu lieu sur sa piste d'audit.
    //
    // ⚠️ Story 25-2-c (#381) — la source du rapport CHANGE, pas son contenu :
    // l'entrée ayant quitté le registre de production, elle ne figure plus au
    // rapport d'audit de `admin.full_import` (`backfill_report`) mais dans celui
    // que `replay_retired` REND. Les codes d'issue, eux, sont les mêmes — ils
    // sont contractuels précisément pour survivre à ce genre de déplacement.
    let e = retired_entry(&report, AUDIT_ACTOR_LABEL);
    assert_eq!(
        e.outcome.code(),
        "REPLAYED_SENTINELS_ABSENT",
        "sentinelle absente ⇒ rejeu déclaré, got {e:?}"
    );
    assert_eq!(
        e.outcome.missing_sentinels(),
        ["audit_log.actor_label".to_string()],
        "la sentinelle manquante doit être NOMMÉE au rapport, got {e:?}"
    );
}

/// **C7-bis — un backup POST-25-1a n'est pas réécrit.** La colonne est présente
/// au manifeste : l'entrée est `Skipped`, et un libellé porté par l'archive
/// survit tel quel.
///
/// # Ce que ce test discrimine
///
/// Le **skip strict** de la classe B sur cette entrée. L'`UPDATE` de rejeu est
/// gardé `WHERE actor_label = ''`, mais cette garde ne suffirait pas à protéger
/// un cas que C7 ne voit pas : un libellé **divergent** du nom actuel de
/// l'utilisateur. C'est tout l'objet de l'instantané — un acteur renommé depuis
/// doit rester nommé comme il l'était à l'écriture. Ici le libellé d'archive est
/// délibérément rendu différent du `username` pour que la jointure, si elle
/// tournait, l'écrase de façon visible.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_preserves_archived_actor_label_when_column_is_present(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "al_present").await;

    let mut tx = pool.begin().await.expect("begin");
    kesh_db::repositories::audit_log::insert_in_tx(
        &mut tx,
        kesh_db::entities::NewAuditLogEntry::user(ctx.user_id, "test.trace", "contact", 1, None),
    )
    .await
    .expect("écriture de l'entrée d'audit source");
    tx.commit().await.expect("commit");

    // Le nom d'ALORS, divergent du `username` d'aujourd'hui : c'est le
    // discriminant. L'état est atteignable en production — il suffit que
    // l'utilisateur ait été renommé depuis l'écriture.
    sqlx::query("UPDATE audit_log SET actor_label = 'nom_d_alors' WHERE action = 'test.trace'")
        .execute(&pool)
        .await
        .expect("pose du libellé historique");

    let backup = export_backup(&app, &ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    assert!(
        manifest["tables"]["audit_log"]["columnNames"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "actor_label"),
        "montage : la colonne doit être PRÉSENTE au manifeste — c'est tout l'enjeu du cas"
    );
    // Story 110-1 (#1964) — l'entrée locale est rendue DISTINCTE de celle de
    // l'archive après l'export : identique, la copie d'archive serait reconnue
    // et non insérée, et ce test ne prouverait plus que le libellé de l'archive
    // n'est pas réécrit. (Après l'export, l'état local se corrige sans rien
    // changer à l'archive.)
    sqlx::query("UPDATE audit_log SET actor_label = 'nom_local' WHERE action = 'test.trace'")
        .execute(&pool)
        .await
        .expect("libellé local rendu distinct de celui de l'archive");
    import_ok(&app, &ctx.jwt, &manifest, &data).await;

    // `ORDER BY id` : la copie locale (plus petit `id`) d'abord, puis la copie
    // d'archive insérée par l'import.
    let traces: Vec<String> = sqlx::query_scalar(
        "SELECT actor_label FROM audit_log WHERE action = 'test.trace' ORDER BY id ASC",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        traces,
        vec!["nom_local".to_string(), "nom_d_alors".to_string()],
        "le libellé de l'archive fait foi : un instantané ne se recalcule pas par jointure"
    );

    // ⚠️ Story 25-2-c (#381) — `20260910000001` a quitté le registre de
    // production : la création de `journal_entry_number_sequences` a refermé la
    // fenêtre d'importabilité au-delà d'elle. Le rejeu est donc déclenché
    // explicitement sur les entrées retirées, et son issue se lit au rapport
    // RENDU plutôt qu'à celui de l'audit d'import.
    //
    // ⛔ Ce que ce test éprouve ne change pas d'un iota : la colonne étant
    // PRÉSENTE au manifeste, la sentinelle est trouvée et l'entrée est `Skipped`.
    // C'est le discernement du mécanisme qui est en jeu, pas son effet.
    let report = replay_retired(&pool, &manifest).await;
    let e = retired_entry(&report, AUDIT_ACTOR_LABEL);
    assert_eq!(
        e.outcome.code(),
        "SKIPPED",
        "sentinelle présente ⇒ skip strict, got {e:?}"
    );
    assert_eq!(
        e.rows_affected, 0,
        "un skip strict ne touche aucune ligne, got {e:?}"
    );
}

/// **C7-ter — la GARDE, exercée là où le rejeu tourne vraiment.**
///
/// # Le trou que ce cas ferme, et pourquoi C7 / C7-bis ne le voient pas
///
/// `WHERE actor_label = ''` est ce qui protège l'instantané d'une entrée LOCALE
/// pendant un rejeu déclenché. Or aucun des deux cas précédents ne l'exerce :
///
/// - **C7-bis** ne fait pas tourner l'`UPDATE` du tout — sentinelle présente,
///   l'entrée est `Skipped`. Il éprouve le déclencheur, pas la garde.
/// - **C7** fait bien tourner l'`UPDATE`, mais sa seule ligne nommée porte
///   `al_absent_user` — exactement ce que la jointure produirait. Retirer la
///   garde y serait **indiscernable** : le test resterait vert.
///
/// Ici le libellé local est délibérément **divergent** du `username`. Sans la
/// garde, le rejeu l'écrase et les deux lignes deviennent identiques.
///
/// ⛔ **Et le dommage réel n'est pas cosmétique.** Après le restore, `users` est
/// celle du **backup** : le `user_id` d'une entrée locale y désigne le porteur de
/// cet identifiant dans l'instance SOURCE — c'est-à-dire, potentiellement,
/// **quelqu'un d'autre**. Un rejeu sans garde ne rendrait pas l'entrée anonyme,
/// il l'attribuerait à un tiers. C'est le mensonge silencieux que la Story 25-1a
/// existe pour fermer, et rien ne l'exerçait.
///
/// L'état de départ est atteignable en production : il suffit qu'un utilisateur
/// ait été renommé depuis l'écriture — ce que l'instantané est fait pour tenir.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_replay_does_not_overwrite_a_local_actor_label(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "al_guard").await;

    let mut tx = pool.begin().await.expect("begin");
    kesh_db::repositories::audit_log::insert_in_tx(
        &mut tx,
        kesh_db::entities::NewAuditLogEntry::user(ctx.user_id, "test.trace", "contact", 1, None),
    )
    .await
    .expect("écriture de l'entrée d'audit source");
    tx.commit().await.expect("commit");

    // Le nom d'ALORS — l'utilisateur a été renommé depuis l'écriture.
    sqlx::query("UPDATE audit_log SET actor_label = 'nom_d_alors' WHERE action = 'test.trace'")
        .execute(&pool)
        .await
        .expect("pose du libellé historique");

    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    // Sentinelle retirée ⇒ le rejeu TOURNE. C'est ce qui distingue ce cas de C7-bis.
    strip_column(&mut manifest, "audit_log", "actor_label");
    import_ok(&app, &ctx.jwt, &manifest, &data).await;
    // ⚠️ Story 25-2-c (#381) — `20260910000001` a quitté le registre de
    // production : la création de `journal_entry_number_sequences` a refermé la
    // fenêtre d'importabilité au-delà d'elle. Le rejeu se déclenche donc
    // explicitement sur les entrées retirées, exactement comme la Story 24-2
    // l'a fait pour ses deux prédécesseurs.
    //
    // ⛔ **Ce que ce basculement coûte, et pourquoi il est acceptable.** Ce test
    // n'éprouve plus le comportement réel d'un import, mais la MACHINERIE de
    // rejeu. C'est légitime seulement parce que le cas simulé est devenu
    // INATTEIGNABLE : une instance qui porte `journal_entry_number_sequences`
    // (17 septembre) porte forcément `actor_label` (10 septembre) — sqlx
    // n'applique pas les migrations dans le désordre —, et un backup dépourvu de
    // la table est refusé au contrôle de couverture bien avant tout rejeu. *Si ce
    // raisonnement est faux, ce commentaire est l'endroit où le contester.*
    let report = replay_retired(&pool, &manifest).await;

    // ⚠️ Story 25-2-c (#381) — même substitution de source que dans C7 : l'entrée
    // a quitté le registre de production, son issue se lit désormais au rapport
    // rendu par `replay_retired` et non à celui de l'audit d'import.
    assert_eq!(
        retired_entry(&report, AUDIT_ACTOR_LABEL).outcome.code(),
        "REPLAYED_SENTINELS_ABSENT",
        "pré-condition du cas : le rejeu doit avoir TOURNÉ, sinon la garde n'est pas exercée"
    );

    // ⛔ Le cœur : deux libellés DIFFÉRENTS. La ligne locale garde son
    // instantané, celle de l'archive — arrivée vide — reçoit le nom résolu.
    let mut traces: Vec<String> = sqlx::query_scalar(
        "SELECT actor_label FROM audit_log WHERE action = 'test.trace' ORDER BY id ASC",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    traces.sort();
    assert_eq!(
        traces,
        vec!["al_guard_user".to_string(), "nom_d_alors".to_string()],
        "la garde `actor_label = ''` doit épargner l'entrée LOCALE : sans elle, le rejeu \
         réattribue une entrée conservée au porteur ACTUEL de son user_id — qui, après \
         remplacement de `users` par celle du backup, peut être quelqu'un d'autre"
    );
}

// ============================================================
// Story 25-1c-zero (refs #378) — `audit_log.company_id` à travers l'import
// ============================================================

/// Version de la migration de la colonne — exemptée du rejeu, jamais au registre.
const AUDIT_COMPANY_ID: i64 = 20260915000001;

/// Écrit une entrée d'audit par le chemin réel : le sous-SELECT du repository pose
/// `company_id`, comme en production.
async fn write_trace(pool: &MySqlPool, user_id: i64, action: &str) {
    let mut tx = pool.begin().await.expect("begin");
    kesh_db::repositories::audit_log::insert_in_tx(
        &mut tx,
        kesh_db::entities::NewAuditLogEntry::user(user_id, action, "contact", 1, None),
    )
    .await
    .expect("écriture de l'entrée d'audit");
    tx.commit().await.expect("commit");
}

/// Les `company_id` des entrées d'une action, dans l'ordre des `id` — la copie
/// LOCALE d'abord, la copie fusionnée depuis l'archive ensuite (elle reçoit un
/// `id` neuf).
async fn company_ids(pool: &MySqlPool, action: &str) -> Vec<Option<i64>> {
    sqlx::query_scalar("SELECT company_id FROM audit_log WHERE action = ? ORDER BY id ASC")
        .bind(action)
        .fetch_all(pool)
        .await
        .expect("lecture des company_id")
}

/// **AC 7 — un backup SANS la colonne reste importable, et ses entrées arrivent
/// `NULL`.**
///
/// ⚠️ **Ce `NULL` est le coût ASSUMÉ de l'exemption périssable** de la migration
/// `20260915000001` (`EXEMPT_MIGRATIONS`) : pas de rejeu post-restore, par arbitrage
/// du 2026-09-11. Un tel backup ne peut venir que d'un build de développement
/// situé entre `20260827000001` et cette migration — aucune version publiée ne s'y
/// trouve. Le test l'écrit pour qu'on ne le découvre pas plus tard.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_without_company_column_merges_archive_entries_as_null(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "co_absent").await;
    write_trace(&pool, ctx.user_id, "test.trace").await;

    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(&mut manifest, "audit_log", "company_id");
    import_ok(&app, &ctx.jwt, &manifest, &data).await;

    assert_eq!(
        company_ids(&pool, "test.trace").await,
        vec![Some(ctx.company_id), None],
        "la copie locale garde sa société ; la copie venue d'un backup sans la colonne \
         arrive `NULL` et le RESTE — aucun rejeu ne la complète"
    );

    // Et rien n'a été rejoué : la migration n'est pas au registre.
    let report = backfill_report(&pool).await;
    assert!(
        report
            .iter()
            .all(|e| e["version"].as_i64() != Some(AUDIT_COMPANY_ID)),
        "la migration de `company_id` est EXEMPTÉE du rejeu, elle ne doit pas figurer au \
         rapport : {report:?}"
    );
}

/// **AC 8 — CARACTÉRISATION : ce que l'import fait des `company_id`, mesuré pour la
/// Story 25-1c.**
///
/// ⛔ **Ce test ne valide pas un comportement souhaitable : il MESURE un état que la
/// 25-1c devra traiter** avant d'afficher quoi que ce soit par société. Après un
/// restore, les entrées locales conservées portent le `company_id` d'une société que
/// le restore a remplacée. Deux sous-cas, qui ne se valent pas :
///
/// - **identiques** — la société locale a le même `id` qu'une société restaurée (le
///   cas probable : une seule société, `id = 1` des deux côtés). Une consultation
///   scopée présenterait à la société restaurée des traces d'une autre instance
///   comme les siennes ;
/// - **différents** — la société locale n'existe plus. Une consultation scopée ne
///   montrerait ces entrées à personne.
///
/// # Montage — un seul aller-retour produit les deux sous-cas
///
/// 1. U1 (société C1) écrit `test.verbatim`, sur laquelle on pose la société inexistante
///    `999` ; **export** ;
/// 2. C1 est **renommée localement** — pour la base, une autre identité sous le même
///    `id` —, puis U1 écrit `test.identiques` : une entrée LOCALE, absente de l'archive ;
/// 3. U2 (société C2, absente de l'archive) écrit `test.differents` ;
/// 4. **import** avec le JWT de U2.
///
/// ⚠️ **`test.identiques` est écrite APRÈS l'export, et c'est ce qui la rend
/// discriminante.** Écrite avant, elle partirait dans l'archive : la C1 locale et la C1
/// restaurée seraient la même société, et l'assertion serait vraie par construction
/// (passe 1 de revue de code, Blind Hunter).
///
/// La fusion ne duplique que les entrées exportées qui DIFFÈRENT d'une locale (Story
/// 110-1 : une entrée identique n'est pas réinsérée) ; la copie locale a le plus petit `id`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn characterization_full_import_keeps_company_ids_as_written(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;

    let u1 = seed_admin(&pool, "car_un").await;
    write_trace(&pool, u1.user_id, "test.verbatim").await;
    sqlx::query("UPDATE audit_log SET company_id = 999 WHERE action = 'test.verbatim'")
        .execute(&pool)
        .await
        .expect("pose d'une société que le sous-SELECT ne produirait jamais");

    let backup = export_backup(&app, &u1.jwt).await;
    let (manifest, _) = unzip(&backup);
    assert!(
        manifest["tables"]["audit_log"]["columnNames"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "company_id"),
        "montage : la colonne doit être PRÉSENTE au manifeste — c'est le cas caractérisé"
    );
    // Story 110-1 (#1964) — après l'export, l'entrée locale `test.verbatim` est
    // rendue DISTINCTE de sa copie d'archive (libellé d'acteur) : identique, la
    // copie d'archive serait reconnue et non insérée, et « verbatim » ne prouverait
    // plus que la ligne fusionnée n'est pas recalculée. Son `company_id` reste 999.
    let libelle_archive: String =
        sqlx::query_scalar("SELECT actor_label FROM audit_log WHERE action = 'test.verbatim'")
            .fetch_one(&pool)
            .await
            .expect("libellé de l'entrée exportée");
    assert_ne!(
        libelle_archive, "nom_local",
        "montage : libellé d'archive distinct"
    );
    sqlx::query("UPDATE audit_log SET actor_label = 'nom_local' WHERE action = 'test.verbatim'")
        .execute(&pool)
        .await
        .expect("libellé local rendu distinct");

    // Après l'export : C1 change d'identité LOCALEMENT, et U1 écrit sous cette identité.
    // Pour la base, c'est une autre société qui porte le même `id` que la C1 de l'archive.
    const NOM_LOCAL: &str = "Identité locale, absente de l'archive";
    sqlx::query("UPDATE companies SET name = ? WHERE id = ?")
        .bind(NOM_LOCAL)
        .bind(u1.company_id)
        .execute(&pool)
        .await
        .expect("renommage local de C1");
    // Le montage se verrouille lui-même : sans cette relecture, retirer le renommage
    // laisserait le test vert (passe 2 de revue de code, L1).
    let nom_a_l_ecriture: String = sqlx::query_scalar("SELECT name FROM companies WHERE id = ?")
        .bind(u1.company_id)
        .fetch_one(&pool)
        .await
        .expect("relecture de C1 avant l'écriture");
    assert_eq!(
        nom_a_l_ecriture, NOM_LOCAL,
        "montage : C1 porte l'identité LOCALE au moment où l'entrée est écrite"
    );
    write_trace(&pool, u1.user_id, "test.identiques").await;

    let u2 = seed_admin(&pool, "car_deux").await;
    assert_ne!(u2.company_id, u1.company_id, "montage : C2 ≠ C1");
    assert_ne!(
        u2.company_id, 999,
        "montage : C2 ne doit pas coïncider avec la valeur posée"
    );
    write_trace(&pool, u2.user_id, "test.differents").await;

    let resp = post_import(&app, &u2.jwt, backup).await;
    assert_eq!(
        resp.status(),
        200,
        "import par un administrateur absent de l'archive"
    );

    let societes: Vec<i64> = sqlx::query_scalar("SELECT id FROM companies ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(
        societes,
        vec![u1.company_id],
        "montage : seule C1 subsiste — C2 a été remplacée par le restore"
    );

    // Sous-cas « identiques » : l'entrée LOCALE porte C1, et C1 existe encore — mais sous
    // l'identité RESTAURÉE, non sous celle qui était la sienne quand l'entrée a été écrite.
    // Une seule copie : l'entrée, postérieure à l'export, n'était pas dans l'archive.
    assert_eq!(
        company_ids(&pool, "test.identiques").await,
        vec![Some(u1.company_id)],
        "une seule copie, locale : écrite après l'export"
    );
    let nom_restaure: String = sqlx::query_scalar("SELECT name FROM companies WHERE id = ?")
        .bind(u1.company_id)
        .fetch_one(&pool)
        .await
        .expect("société C1 restaurée");
    // Égalité STRICTE avec le nom de l'archive — `seed_admin` nomme la société
    // `CI {label}` —, et non une simple différence avec `NOM_LOCAL`, vraie par construction.
    assert_eq!(
        nom_restaure, "CI car_un",
        "sous-cas « identiques » : même `id`, identité de l'ARCHIVE — une consultation scopée \
         présenterait cette entrée à une société qui ne l'a pas écrite"
    );

    // Sous-cas « différents » : l'entrée locale de U2 porte C2, que le restore a
    // supprimée. Elle n'a pas de copie d'archive : écrite après l'export.
    assert_eq!(
        company_ids(&pool, "test.differents").await,
        vec![Some(u2.company_id)],
    );

    // « Verbatim » : les deux copies portent la valeur posée — l'import n'a rien
    // recalculé, ni sur la ligne conservée ni sur la ligne fusionnée.
    assert_eq!(
        company_ids(&pool, "test.verbatim").await,
        vec![Some(999), Some(999)],
    );
    // Deux copies distinctes, ordonnées par `id` : la locale, puis celle de
    // l'archive, dont le libellé d'acteur n'a pas été réécrit non plus.
    let libelles: Vec<String> = sqlx::query_scalar(
        "SELECT actor_label FROM audit_log WHERE action = 'test.verbatim' ORDER BY id ASC",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(libelles, vec!["nom_local".to_string(), libelle_archive]);

    // L'entrée d'import porte la société RESTAURÉE : son acteur est le plus petit
    // administrateur du jeu restauré (U1), non l'importateur (U2, dans C2).
    let import_company: Option<i64> = sqlx::query_scalar(
        "SELECT company_id FROM audit_log WHERE action = 'admin.full_import' \
         ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .expect("entrée admin.full_import");
    assert_eq!(import_company, Some(u1.company_id));
    assert_ne!(import_company, Some(u2.company_id));
}

/// **Story 25-4-c3-a1 (#476) — un backup antérieur au compte de différences
/// d'arrondi reste importable, et le réglage arrive `NULL`.**
///
/// La sauvegarde lit ses colonnes dans `INFORMATION_SCHEMA` : elle suit la
/// colonne d'elle-même. Ce test prouve l'autre sens — un `.keshbackup` produit
/// avant la migration `20260930000001`, donc sans la colonne, passe
/// `check_schema_compat` (colonne facultative) et laisse le réglage vide : la
/// société le désignera à nouveau dans les paramètres.
///
/// Story 25-4-d1 (#384) : de même pour les trois comptes des natures d'écart
/// soldé (migration `20261001000003`) — un backup qui ne les porte pas laisse
/// les trois réglages vides.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_without_designated_account_columns_leaves_the_settings_null(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "arrondi_absent").await;
    let charge = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '6940', 'Différences d''arrondi', 'Expense')",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .expect("compte de charge")
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id, default_rounding_account_id, \
         default_discount_account_id, default_bank_fees_account_id, default_bad_debt_account_id) \
         VALUES (?, ?, ?, ?, ?) ON DUPLICATE KEY UPDATE \
         default_rounding_account_id = VALUES(default_rounding_account_id), \
         default_discount_account_id = VALUES(default_discount_account_id), \
         default_bank_fees_account_id = VALUES(default_bank_fees_account_id), \
         default_bad_debt_account_id = VALUES(default_bad_debt_account_id)",
    )
    .bind(ctx.company_id)
    .bind(charge)
    .bind(charge)
    .bind(charge)
    .bind(charge)
    .execute(&pool)
    .await
    .expect("réglage");

    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    const COLUMNS: [&str; 4] = [
        "default_rounding_account_id",
        "default_discount_account_id",
        "default_bank_fees_account_id",
        "default_bad_debt_account_id",
    ];
    for column in COLUMNS {
        strip_column(&mut manifest, "company_invoice_settings", column);
    }
    import_ok(&app, &ctx.jwt, &manifest, &data).await;

    for column in COLUMNS {
        let values: Vec<Option<i64>> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT {column} FROM company_invoice_settings"
        )))
        .fetch_all(&pool)
        .await
        .expect("lecture du réglage");
        assert!(
            !values.is_empty() && values.iter().all(Option::is_none),
            "un backup sans la colonne {column} laisse le réglage vide : {values:?}"
        );
    }
}

/// Story 25-4-c4-a (#494) — Un brouillon portant un arrondi figé (montage brut)
/// et une société au réglage désactivé : l'export puis l'import restituent
/// `invoices.rounding_amount` et `round_to_5_centimes` à l'identique.
async fn seed_rounding_state(pool: &MySqlPool, company_id: i64) {
    let contact_id = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Personne', 'Client arrondi', TRUE)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("contact")
    .last_insert_id() as i64;
    let invoice_id = sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, status, date, total_amount, rounding_amount) \
         VALUES (?, ?, 'draft', '2026-06-15', 234.52, -0.02)",
    )
    .bind(company_id)
    .bind(contact_id)
    .execute(pool)
    .await
    .expect("facture")
    .last_insert_id() as i64;
    // Un avoir aussi (brouillon, montage brut) : sans lui, la colonne
    // `credit_notes.rounding_amount` ne serait exercée par aucun des deux tests
    // (revue de code P1, lentille B).
    sqlx::query(
        "INSERT INTO credit_notes (company_id, contact_id, invoice_id, status, date, total_amount, rounding_amount) \
         VALUES (?, ?, ?, 'draft', '2026-06-20', 234.52, -0.02)",
    )
    .bind(company_id)
    .bind(contact_id)
    .bind(invoice_id)
    .execute(pool)
    .await
    .expect("avoir");
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id, round_to_5_centimes) VALUES (?, FALSE) \
         ON DUPLICATE KEY UPDATE round_to_5_centimes = FALSE",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("réglage");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_restores_the_rounding_columns(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "arrondi_5ct").await;
    seed_rounding_state(&pool, ctx.company_id).await;

    let backup = export_backup(&app, &ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    import_ok(&app, &ctx.jwt, &manifest, &data).await;

    let rounding: Vec<rust_decimal::Decimal> =
        sqlx::query_scalar("SELECT rounding_amount FROM invoices")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(rounding, vec![rust_decimal_macros::dec!(-0.02)]);
    let cn_rounding: Vec<rust_decimal::Decimal> =
        sqlx::query_scalar("SELECT rounding_amount FROM credit_notes")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        cn_rounding,
        vec![rust_decimal_macros::dec!(-0.02)],
        "arrondi de l'avoir restauré"
    );
    let enabled: Vec<bool> =
        sqlx::query_scalar("SELECT round_to_5_centimes FROM company_invoice_settings")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        enabled,
        vec![false],
        "le réglage désactivé survit à l'import"
    );
}

/// Une sauvegarde ANTÉRIEURE à la migration `20261001000001` (sans les trois
/// colonnes) s'importe : les pièces reprennent un arrondi nul — elles ont été
/// émises sans — et le réglage son défaut, actif.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_without_rounding_columns_takes_the_defaults(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "arrondi_absent_5ct").await;
    seed_rounding_state(&pool, ctx.company_id).await;

    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(&mut manifest, "invoices", "rounding_amount");
    strip_column(&mut manifest, "credit_notes", "rounding_amount");
    strip_column(
        &mut manifest,
        "company_invoice_settings",
        "round_to_5_centimes",
    );
    import_ok(&app, &ctx.jwt, &manifest, &data).await;

    let rounding: Vec<rust_decimal::Decimal> =
        sqlx::query_scalar("SELECT rounding_amount FROM invoices")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(rounding, vec![rust_decimal::Decimal::ZERO]);
    let cn_rounding: Vec<rust_decimal::Decimal> =
        sqlx::query_scalar("SELECT rounding_amount FROM credit_notes")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        cn_rounding,
        vec![rust_decimal::Decimal::ZERO],
        "avoir émis sans arrondi"
    );
    let enabled: Vec<bool> =
        sqlx::query_scalar("SELECT round_to_5_centimes FROM company_invoice_settings")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(enabled.iter().all(|e| *e), "défaut actif : {enabled:?}");
}

/// Story 25-4-e (#495) — une sauvegarde antérieure, sans la colonne du montant
/// minimum, s'importe : le réglage reste vide (aucun seuil).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_without_minimum_amount_column_leaves_no_threshold(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "minimum_absent").await;
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id, minimum_invoice_amount) VALUES (?, 5.00) \
         ON DUPLICATE KEY UPDATE minimum_invoice_amount = 5.00",
    )
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .expect("réglage");
    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(
        &mut manifest,
        "company_invoice_settings",
        "minimum_invoice_amount",
    );
    import_ok(&app, &ctx.jwt, &manifest, &data).await;
    let minimum: Vec<Option<rust_decimal::Decimal>> =
        sqlx::query_scalar("SELECT minimum_invoice_amount FROM company_invoice_settings")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(
        !minimum.is_empty() && minimum.iter().all(Option::is_none),
        "{minimum:?}"
    );
}

/// Montage brut : un exercice, une écriture, une facture validée et un règlement de
/// 40.00 en compte interne (`fee_amount` à sa valeur par défaut). Partagé par les
/// tests d'import d'une sauvegarde antérieure à une colonne de `invoice_settlements`.
async fn seed_raw_settlement(pool: &MySqlPool, company_id: i64) {
    let fy = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date) \
         VALUES (?, 'Exercice 2026', '2026-01-01', '2026-12-31')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("exercice")
    .last_insert_id() as i64;
    let entry = sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, journal, description) \
         VALUES (?, ?, 1, '2026-06-15', 'OD', 'Règlement de montage')",
    )
    .bind(company_id)
    .bind(fy)
    .execute(pool)
    .await
    .expect("écriture")
    .last_insert_id() as i64;
    let account = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '1000', 'Caisse', 'Asset')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("compte")
    .last_insert_id() as i64;
    let contact = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Personne', 'Client solde', TRUE)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("contact")
    .last_insert_id() as i64;
    let invoice = sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, status, date, total_amount, journal_entry_id) \
         VALUES (?, ?, 'validated', '2026-06-01', 100.00, ?)",
    )
    .bind(company_id)
    .bind(contact)
    .bind(entry)
    .execute(pool)
    .await
    .expect("facture")
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, amount, \
         settled_on, settlement_type, settlement_account_id) \
         VALUES (?, ?, ?, 40.00, '2026-06-15', 'internal_account', ?)",
    )
    .bind(company_id)
    .bind(invoice)
    .bind(entry)
    .bind(account)
    .execute(pool)
    .await
    .expect("règlement");
}

/// Story 67-1a (AC 12) — une sauvegarde 0.22.0, sans les deux colonnes des frais
/// de rappel (`company_dunning_settings.fee_income_account_id`,
/// `invoice_settlements.fee_amount`), s'importe : le compte de produit reste non
/// désigné, la part de frais des règlements vaut 0 (valeur par défaut — revue P1,
/// LOW 4 : la sauvegarde porte un règlement, la valeur est lue).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_sauvegarde_0_22_0_sans_colonnes_frais(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "frais_absents").await;
    sqlx::query("INSERT IGNORE INTO company_dunning_settings (company_id) VALUES (?)")
        .bind(ctx.company_id)
        .execute(&pool)
        .await
        .expect("réglages de rappel");
    seed_raw_settlement(&pool, ctx.company_id).await;
    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(
        &mut manifest,
        "company_dunning_settings",
        "fee_income_account_id",
    );
    strip_column(&mut manifest, "invoice_settlements", "fee_amount");
    import_ok(&app, &ctx.jwt, &manifest, &data).await;
    let designes: Vec<Option<i64>> =
        sqlx::query_scalar("SELECT fee_income_account_id FROM company_dunning_settings")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(
        !designes.is_empty() && designes.iter().all(Option::is_none),
        "{designes:?}"
    );
    let parts: Vec<rust_decimal::Decimal> =
        sqlx::query_scalar("SELECT fee_amount FROM invoice_settlements")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        parts,
        vec![rust_decimal::Decimal::ZERO],
        "le règlement restauré porte 0 de frais"
    );
}

/// **Story 25-4-d2a (#384) — un backup antérieur au solde du reste reste
/// importable, et ses règlements arrivent sans nature ni ventilation.**
///
/// La migration `20261001000004` ajoute `write_off_nature` et `write_off_vat`
/// (nullables) et recrée les CHECK de `invoice_settlements`. Un `.keshbackup`
/// produit avant elle ne porte ni les deux colonnes ni aucun solde : ses lignes
/// de règlement doivent s'importer en `NULL`, que la nouvelle contrainte
/// `chk_invoice_settlements_write_off_nature` accepte pour un règlement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_without_write_off_columns_keeps_the_settlements(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "solde_absent").await;
    seed_raw_settlement(&pool, ctx.company_id).await;

    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    for column in ["write_off_nature", "write_off_vat"] {
        strip_column(&mut manifest, "invoice_settlements", column);
    }
    import_ok(&app, &ctx.jwt, &manifest, &data).await;

    let rows: Vec<(String, Option<String>, Option<serde_json::Value>)> = sqlx::query_as(
        "SELECT settlement_type, write_off_nature, write_off_vat FROM invoice_settlements",
    )
    .fetch_all(&pool)
    .await
    .expect("règlements relus");
    assert_eq!(
        rows,
        vec![("internal_account".to_string(), None, None)],
        "le règlement est restauré, sans nature ni ventilation"
    );
}

// ============================================================
// Story 15-1a-i (#518) — la marque du lettrage traverse la sauvegarde
// ============================================================

/// Pose une écriture `montant` (> 0 : débit ; < 0 : crédit) sur `compte`, avec
/// sa contrepartie sur `contre`, dans l'exercice `fy` ; rend l'id de la ligne
/// sur `compte`.
async fn ligne_lettrable(
    pool: &MySqlPool,
    company_id: i64,
    fy: i64,
    numero: i64,
    (compte, contre): (i64, i64),
    montant: rust_decimal::Decimal,
) -> i64 {
    let (debit, credit) = if montant > rust_decimal::Decimal::ZERO {
        (montant, rust_decimal::Decimal::ZERO)
    } else {
        (rust_decimal::Decimal::ZERO, -montant)
    };
    let entry = sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, '2026-03-01', 'OD', 'lettrage 15-1a-i')",
    )
    .bind(company_id)
    .bind(fy)
    .bind(numero)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let mut ids = Vec::new();
    for (n, (account, d, c)) in [(compte, debit, credit), (contre, credit, debit)]
        .into_iter()
        .enumerate()
    {
        ids.push(
            sqlx::query(
                "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(entry)
            .bind(account)
            .bind(n as i32 + 1)
            .bind(d)
            .bind(c)
            .execute(pool)
            .await
            .unwrap()
            .last_insert_id() as i64,
        );
    }
    ids[0]
}

/// La marque `(lettering_key, lettering_origin)` des lignes `ids`, dans l'ordre.
async fn marques(pool: &MySqlPool, ids: &[i64]) -> Vec<(Option<i64>, Option<String>)> {
    let mut out = Vec::new();
    for id in ids {
        out.push(
            sqlx::query_as(
                "SELECT lettering_key, lettering_origin FROM journal_entry_lines WHERE id = ?",
            )
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap(),
        );
    }
    out
}

/// Story 15-1a-i (#518), revue P1 (E-1 = A-L4) — **une ligne lettrée
/// traverse l'export puis l'import d'installation avec sa marque**.
///
/// La garde lexicale de R3 exempte `backup.rs` au motif qu'il « rétablit les
/// marques telles qu'exportées » ; ce test en est la preuve, au lieu de la
/// lecture des colonnes dynamiques. Trois temps :
///
/// 1. l'**export** porte `lettering_key` et `lettering_origin` (manifeste et
///    NDJSON) ;
/// 2. la base est rendue **divergente** (le groupe est délettré), puis
///    l'**import** rétablit la marque, clé et origine, sur les deux lignes ;
/// 3. une sauvegarde **antérieure** à la marque (colonnes retirées du
///    manifeste, comme `strip_column` le fait pour les autres migrations)
///    s'importe, et ses lignes reviennent **ouvertes** (`NULL`) — ce que la
///    migration `20261009000001` promet.
///
/// Mutation rejouée au Dev Agent Record : exclure les deux colonnes de
/// l'export (`non_generated_columns`) → temps 1 et 2 rouges.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_lettering_marks(pool: MySqlPool) {
    use kesh_db::repositories::letterings::{self, Actor, Mode, Origin};

    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Lettrage").await;
    let company_id = biz.ctx.company_id;
    let fy: i64 = sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ?")
        .bind(company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let comptes = (biz.accounts["1100"], biz.accounts["3000"]);
    let a = ligne_lettrable(&pool, company_id, fy, 1, comptes, dec!(250)).await;
    let b = ligne_lettrable(&pool, company_id, fy, 2, comptes, dec!(-250)).await;
    let acteur = Actor {
        user_id: biz.ctx.user_id,
        api_key_id: None,
    };
    let mut tx = pool.begin().await.unwrap();
    let groupe = letterings::create_group_in_tx(
        &mut tx,
        company_id,
        &[a, b],
        Origin::Manual,
        Mode::Manual,
        acteur,
    )
    .await
    .expect("lettrage de la source");
    tx.commit().await.unwrap();
    let marque = (Some(groupe.key), Some("manual".to_string()));
    assert_eq!(marques(&pool, &[a, b]).await, vec![marque.clone(); 2]);

    // (1) L'export porte la marque.
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    let colonnes = manifest["tables"]["journal_entry_lines"]["columnNames"]
        .as_array()
        .expect("columnNames de journal_entry_lines");
    for c in ["lettering_key", "lettering_origin"] {
        assert!(colonnes.iter().any(|x| x == c), "{c} absent du manifeste");
    }
    let lignes: Vec<Value> = std::str::from_utf8(&data["journal_entry_lines"])
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    for id in [a, b] {
        let l = lignes
            .iter()
            .find(|l| l["id"] == id)
            .unwrap_or_else(|| panic!("ligne {id} absente de l'export"));
        assert_eq!(l["lettering_key"], groupe.key, "ligne {id}");
        assert_eq!(l["lettering_origin"], "manual", "ligne {id}");
    }

    // (2) Base divergente — le groupe est délettré —, puis import : la marque
    // revient, clé et origine, sur les deux lignes.
    let mut tx = pool.begin().await.unwrap();
    letterings::dissolve_group_in_tx(&mut tx, company_id, groupe.key, Mode::Manual, acteur)
        .await
        .expect("délettrage de la destination");
    tx.commit().await.unwrap();
    assert_eq!(marques(&pool, &[a, b]).await, vec![(None, None); 2]);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;
    assert_eq!(
        marques(&pool, &[a, b]).await,
        vec![marque; 2],
        "l'import doit rétablir la marque telle qu'exportée"
    );

    // (3) Une sauvegarde antérieure à la marque s'importe ; ses lignes
    // reviennent ouvertes.
    let mut ancien = manifest.clone();
    strip_column(&mut ancien, "journal_entry_lines", "lettering_key");
    strip_column(&mut ancien, "journal_entry_lines", "lettering_origin");
    import_ok(&app, &biz.ctx.jwt, &ancien, &data).await;
    assert_eq!(marques(&pool, &[a, b]).await, vec![(None, None); 2]);
}

// --- Story 15-7b3 — réparation à la restauration (#528) ---------------------

/// Un id qu'aucune société ne porte : la société effacée par une remise à zéro
/// v0.12.x.
const DEAD_COMPANY_15_7B3: i64 = 999_999;

/// Montage de #528 (tests 2 et 2 bis) : A (`seed_admin`) puis B, administrateur
/// d'id supérieur, sur la même société ; une clé d'API active créée par A ;
/// puis l'état orphelin. Rend `(A, B, société, jeton de la clé, id de la clé)`.
async fn monter_528(pool: &MySqlPool) -> (Ctx, i64, i64, String, i64) {
    let pool = pool.clone();
    let a = seed_admin(&pool, "A").await;
    let company = a.company_id;
    let b = users::create(
        &pool,
        NewUser {
            username: "b_admin".into(),
            password_hash: hash_password("password123").unwrap(),
            role: Role::Admin,
            active: true,
            company_id: company,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    assert!(b > a.user_id, "montage : B d'id supérieur à A");
    let (token, key_hash) = kesh_api::auth::api_key::generate_pat();
    let mut tx = pool.begin().await.unwrap();
    let key = kesh_db::repositories::api_keys::create_in_tx(
        &mut tx,
        kesh_db::entities::NewApiKey {
            company_id: company,
            created_by_user_id: a.user_id,
            name: "intégration".into(),
            key_hash,
            scope: kesh_db::entities::ApiKeyScope::ReadWrite,
            expires_at: None,
        },
    )
    .await
    .unwrap()
    .id;
    tx.commit().await.unwrap();
    installations_atteintes::rendre_principaux_orphelins(&pool, DEAD_COMPANY_15_7B3).await;
    (a, b, company, token, key)
}

/// Test 2 (15-7b3, AC 3, 4) — l'import d'une archive prise sur une installation
/// atteinte par #528 la répare **dans sa transaction** : A et B rattachés à la
/// société restante ; la clé d'API — acceptée avant l'import, mais en 500 sur
/// la société effacée — est révoquée puis repointée, et répond 401 ; l'entrée
/// `installation.repaired` est signée par A, l'acteur d'`admin.full_import`
/// (plus petit administrateur du jeu restauré), **non** par B qui a lancé
/// l'import ; l'entrée `admin.full_import` désigne la société vivante.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_repairs_an_installation_hit_by_528(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (a, b, company, token, key) = monter_528(&pool).await;

    let current_by_key = || {
        app.client
            .get(app.url("/api/v1/companies/current"))
            .header("Authorization", format!("Bearer {token}"))
            .send()
    };
    assert_eq!(
        current_by_key().await.unwrap().status(),
        500,
        "avant l'import : la clé est acceptée, la société qu'elle désigne n'existe pas"
    );

    let jwt_b = forge_jwt(b, "Admin", company);
    let backup = export_backup(&app, &jwt_b).await;
    let resp = post_import(&app, &jwt_b, backup).await;
    assert_eq!(resp.status(), 200, "import → 200");

    let user_companies: Vec<i64> = sqlx::query_scalar("SELECT company_id FROM users ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(user_companies, vec![company, company]);
    let (key_company, revoked): (i64, bool) =
        sqlx::query_as("SELECT company_id, revoked_at IS NOT NULL FROM api_keys WHERE id = ?")
            .bind(key)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((key_company, revoked), (company, true));
    assert_eq!(current_by_key().await.unwrap().status(), 401);

    let repaired: Vec<(i64, Value)> = sqlx::query_as(
        "SELECT user_id, details_json FROM audit_log WHERE action = 'installation.repaired'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(repaired.len(), 1, "{repaired:?}");
    assert_eq!(repaired[0].0, a.user_id, "acteur : A, non B");
    assert_eq!(repaired[0].1["trigger"], "restore");
    assert_eq!(repaired[0].1["triggered_by_user"], b);
    assert_eq!(repaired[0].1["company_id"], company);
    assert_eq!(repaired[0].1["users_repointed"], 2);
    let import_entry: (i64, Option<i64>) = sqlx::query_as(
        "SELECT user_id, company_id FROM audit_log WHERE action = 'admin.full_import' \
         ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        import_entry,
        (a.user_id, Some(company)),
        "admin.full_import : même acteur, société vivante"
    );
}

/// Test 2 bis (15-7b3, AC 3 ; revue P1, A1) — une erreur de la réparation
/// **annule l'import entier** : le déclencheur fait échouer l'entrée
/// `installation.repaired` ⇒ 500 `ADMIN_FULL_IMPORT_FAILED`, et l'installation
/// est celle d'avant l'import — la société témoin, posée après l'export, est
/// toujours là ; les principaux restent orphelins, la clé active ; aucune
/// entrée `installation.repaired` ni `admin.full_import`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_is_undone_when_the_repair_fails(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (_a, b, company, _token, key) = monter_528(&pool).await;
    let jwt_b = forge_jwt(b, "Admin", company);
    let backup = export_backup(&app, &jwt_b).await;
    let temoin = companies::create(
        &pool,
        NewCompany {
            name: "Témoin SA".into(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Independant,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap()
    .id;
    installations_atteintes::poser_declencheur_en_echec(
        &pool,
        "t_15_7b3_repair",
        "BEFORE INSERT ON audit_log",
        Some("NEW.action = 'installation.repaired'"),
    )
    .await;

    let resp = post_import(&app, &jwt_b, backup).await;
    assert_eq!(resp.status(), 500);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ADMIN_FULL_IMPORT_FAILED");

    let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM companies ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(ids, vec![company, temoin], "installation d'avant l'import");
    let user_companies: Vec<i64> = sqlx::query_scalar("SELECT company_id FROM users ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(user_companies, vec![DEAD_COMPANY_15_7B3; 2]);
    let (key_company, revoked): (i64, bool) =
        sqlx::query_as("SELECT company_id, revoked_at IS NOT NULL FROM api_keys WHERE id = ?")
            .bind(key)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((key_company, revoked), (DEAD_COMPANY_15_7B3, false));
    let entries: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log \
         WHERE action IN ('installation.repaired', 'admin.full_import')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(entries, 0);
}

// ===========================================================================
// Story 26-2a (#622, AC5) — la description d'un compte bancaire dans la
// sauvegarde d'installation : l'export est générique (colonnes lues dans
// `information_schema`), elle y entre seule.
// ===========================================================================

async fn seed_described_bank_account(pool: &MySqlPool, company_id: i64) -> i64 {
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, description, iban, is_primary) \
         VALUES (?, 'UBS', 'Épargne', 'CH9300762011623852957', TRUE)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

async fn bank_name_and_description(pool: &MySqlPool, id: i64) -> (String, Option<String>) {
    sqlx::query_as("SELECT bank_name, description FROM bank_accounts WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Aller-retour : un compte décrit, export, modification en base, import → la
/// description de la sauvegarde est restituée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_restitue_la_description_des_comptes_bancaires(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "Desc").await;
    let id = seed_described_bank_account(&pool, ctx.company_id).await;

    let backup = export_backup(&app, &ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    assert!(
        manifest["tables"]["bank_accounts"]["columnNames"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "description"),
        "la colonne doit être au manifeste"
    );
    sqlx::query("UPDATE bank_accounts SET description = 'Modifiée' WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    import_ok(&app, &ctx.jwt, &manifest, &data).await;
    assert_eq!(
        bank_name_and_description(&pool, id).await,
        ("UBS".to_string(), Some("Épargne".to_string()))
    );
}

/// Sauvegarde **antérieure** à la colonne (forgée par `strip_column`) : import
/// → `200`, compte restauré, description `NULL` (colonne nullable, donc pas
/// requise par le contrôle de schéma).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_d_une_sauvegarde_sans_description(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "DescOld").await;
    let id = seed_described_bank_account(&pool, ctx.company_id).await;

    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(&mut manifest, "bank_accounts", "description");

    import_ok(&app, &ctx.jwt, &manifest, &data).await;
    assert_eq!(
        bank_name_and_description(&pool, id).await,
        ("UBS".to_string(), None)
    );
}

// ============================================================
// Story 31-1a (#503) — les pièces dans la sauvegarde (AC7 à AC13, T-a6b)
// ============================================================

#[path = "support/pieces.rs"]
mod pieces;

/// La fixture produite par l'exporteur **de la v0.14.0** (AC10, T-a0) : format
/// 1, deux pièces référencées (un document fournisseur, un PDF figé), `files/`
/// vide. Jamais régénérée — cf. `generate_fixture_0_14_0`.
const FIXTURE_0_14_0: &[u8] = include_bytes!("fixtures/keshbackup-0.14.0-format1.keshbackup");

fn config_docs(documents: &Path, backup: &Path) -> Config {
    let mut config = test_config();
    config.documents_dir = documents.to_string_lossy().to_string();
    config.admin_backup_dir = backup.to_string_lossy().to_string();
    config
}

/// Contenus d'une archive, par nom (table ou pièce).
type Contenus = BTreeMap<String, Vec<u8>>;

/// Décompose une archive : manifeste, NDJSON par table, pièces de `files/`.
fn ouvrir_tout(bytes: &[u8]) -> (Value, Contenus, Contenus) {
    let (manifest, data) = unzip(bytes);
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut fichiers = BTreeMap::new();
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).unwrap();
        if let Some(nom) = entry
            .name()
            .unwrap()
            .strip_prefix("files/")
            .filter(|n| !n.is_empty())
            .map(str::to_string)
        {
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).unwrap();
            fichiers.insert(nom, buf);
        }
    }
    (manifest, data, fichiers)
}

/// [`rezip`] qui garde aussi les pièces (`files/<nom>`, sans compression).
fn rezip_tout(
    manifest: &Value,
    data: &BTreeMap<String, Vec<u8>>,
    fichiers: &BTreeMap<String, Vec<u8>>,
) -> Vec<u8> {
    let mut cursor = std::io::Cursor::new(Vec::<u8>::new());
    {
        let mut zip = ZipWriter::new(&mut cursor);
        let opts: SimpleFileOptions =
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (table, ndjson) in data {
            zip.start_file(format!("data/{table}.ndjson"), opts)
                .unwrap();
            zip.write_all(ndjson).unwrap();
        }
        zip.add_directory("files/", opts).unwrap();
        let stored = opts.compression_method(CompressionMethod::Stored);
        for (nom, contenu) in fichiers {
            zip.start_file(format!("files/{nom}"), stored).unwrap();
            zip.write_all(contenu).unwrap();
        }
        zip.start_file("manifest.json", opts).unwrap();
        zip.write_all(&serde_json::to_vec_pretty(manifest).unwrap())
            .unwrap();
        zip.finish().unwrap();
    }
    cursor.into_inner()
}

/// Récrit les lignes d'une table du backup par `f`, NDJSON et empreinte du
/// manifeste compris.
fn recrire_table(
    manifest: &mut Value,
    data: &mut BTreeMap<String, Vec<u8>>,
    table: &str,
    mut f: impl FnMut(&mut serde_json::Map<String, Value>),
) {
    let mut ndjson = Vec::new();
    for ligne in std::str::from_utf8(&data[table]).unwrap().lines() {
        let mut obj: serde_json::Map<String, Value> = serde_json::from_str(ligne).unwrap();
        f(&mut obj);
        ndjson.extend_from_slice(serde_json::to_string(&obj).unwrap().as_bytes());
        ndjson.push(b'\n');
    }
    manifest["tables"][table]["sha256"] = Value::from(sha256_hex(&ndjson));
    data.insert(table.to_string(), ndjson);
}

/// Rend une sauvegarde de format 1 à partir d'un export de format 2 : version
/// 1, sans les deux listes, `files/` vide — la forme qu'écrivait la 0.14.0.
fn en_format_1(bytes: &[u8]) -> Vec<u8> {
    let (mut manifest, data) = unzip(bytes);
    manifest["formatVersion"] = Value::from(1);
    let obj = manifest.as_object_mut().unwrap();
    obj.remove("files");
    obj.remove("filesNotIncluded");
    rezip(&manifest, &data)
}

/// Une installation qui porte deux pièces : un document fournisseur et le PDF
/// figé d'une facture validée.
struct DeuxPieces {
    app: TestApp,
    jwt: String,
    company_id: i64,
    document_id: i64,
    invoice_id: i64,
    doc_path: String,
    doc: Vec<u8>,
    pdf_path: String,
    pdf: Vec<u8>,
}

async fn deux_pieces(pool: &MySqlPool, docs: &Path, backup: &Path) -> DeuxPieces {
    let (seeded, invoice_id) = pieces::seed_company_with_invoice(pool).await;
    let doc = b"%PDF-1.4\n% document fournisseur fictif 31-1a\n%%EOF\n".to_vec();
    let (document_id, doc_path) =
        pieces::seed_document(pool, seeded.company_id, docs, &doc, "pdf").await;
    let app = spawn_app_with(pool.clone(), config_docs(docs, backup)).await;
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);
    let (pdf_path, pdf) =
        pieces::freeze_pdf(pool, &app.client, &app.base_url, &jwt, invoice_id).await;
    DeuxPieces {
        app,
        jwt,
        company_id: seeded.company_id,
        document_id,
        invoice_id,
        doc_path,
        doc,
        pdf_path,
        pdf,
    }
}

/// `GET` authentifié : statut et octets.
async fn telecharger(app: &TestApp, jwt: &str, chemin: &str) -> (u16, Vec<u8>) {
    let resp = app
        .client
        .get(app.url(chemin))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.bytes().await.unwrap().to_vec())
}

/// Vide la base comme une installation passée par `/setup` (société
/// provisoire), puis crée un administrateur : rend son JWT.
async fn installation_vierge(pool: &MySqlPool) -> String {
    kesh_db::test_fixtures::truncate_all(pool).await.unwrap();
    kesh_db::test_fixtures::seed_stub_company_only(pool)
        .await
        .unwrap();
    seed_admin(pool, "Neuf").await.jwt
}

async fn ghost(pool: &MySqlPool) {
    seed_role(pool, "Ghost", Role::Comptable).await;
}

async fn ghost_present(pool: &MySqlPool) -> bool {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies WHERE name = 'CI Ghost'")
        .fetch_one(pool)
        .await
        .unwrap();
    n == 1
}

/// AC13 — restauration d'une sauvegarde de format 2 sur une installation
/// vierge dont le dossier des documents est vide : les deux pièces sont
/// écrites, les deux `GET` rendent les octets d'origine, et l'audit porte les
/// comptes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac13_format_2_sur_installation_vierge(pool: MySqlPool) {
    let docs_a = pieces::dossier();
    let backup = pieces::dossier();
    let a = deux_pieces(&pool, docs_a.path(), backup.path()).await;
    let sauvegarde = export_backup(&a.app, &a.jwt).await;

    let jwt_neuf = installation_vierge(&pool).await;
    let docs_b = pieces::dossier();
    let app_b = spawn_app_with(pool.clone(), config_docs(docs_b.path(), backup.path())).await;
    let resp = post_import(&app_b, &jwt_neuf, sauvegarde).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["filesRestored"], 2);
    assert_eq!(body["filesMissing"], 0);
    assert_eq!(
        std::fs::read(docs_b.path().join(&a.doc_path)).unwrap(),
        a.doc
    );
    assert_eq!(
        std::fs::read(docs_b.path().join(&a.pdf_path)).unwrap(),
        a.pdf
    );

    let doc = format!(
        "/api/v1/imported-supplier-invoices/{}/source-document",
        a.document_id
    );
    assert_eq!(
        telecharger(&app_b, &a.jwt, &doc).await,
        (200, a.doc.clone())
    );
    let pdf = format!("/api/v1/invoices/{}/pdf", a.invoice_id);
    assert_eq!(
        telecharger(&app_b, &a.jwt, &pdf).await,
        (200, a.pdf.clone())
    );

    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'admin.full_import' \
         ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["files_restored"], 2);
    assert_eq!(details["files_missing"], 0);
    assert_eq!(details["source_format_version"], 2);
    let _ = a.company_id;
}

/// AC13 — la même chose avec une sauvegarde de **format 1** : la base est
/// restaurée, les deux pièces manquent et le disent (`filesMissing = 2`), les
/// deux `GET` rendent 410 — le comportement que #503 décrit, annoncé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac13_format_1_sur_installation_vierge(pool: MySqlPool) {
    let docs_a = pieces::dossier();
    let backup = pieces::dossier();
    let a = deux_pieces(&pool, docs_a.path(), backup.path()).await;
    let sauvegarde = en_format_1(&export_backup(&a.app, &a.jwt).await);

    let jwt_neuf = installation_vierge(&pool).await;
    let docs_b = pieces::dossier();
    let app_b = spawn_app_with(pool.clone(), config_docs(docs_b.path(), backup.path())).await;
    let resp = post_import(&app_b, &jwt_neuf, sauvegarde).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["filesRestored"], 0);
    assert_eq!(body["filesMissing"], 2);
    let doc = format!(
        "/api/v1/imported-supplier-invoices/{}/source-document",
        a.document_id
    );
    assert_eq!(telecharger(&app_b, &a.jwt, &doc).await.0, 410);
    let pdf = format!("/api/v1/invoices/{}/pdf", a.invoice_id);
    assert_eq!(telecharger(&app_b, &a.jwt, &pdf).await.0, 410);
}

/// AC9, AC13 (M-a9) — une sauvegarde de format 1 restaurée sur **la même**
/// installation, dont le dossier des documents porte encore les deux pièces :
/// `filesMissing = 0` (le compte se fait sur la destination, pas sur le
/// backup), et les deux `GET` rendent 200.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn format_1_restauree_sur_la_meme_installation(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup = pieces::dossier();
    let a = deux_pieces(&pool, docs.path(), backup.path()).await;
    let sauvegarde = en_format_1(&export_backup(&a.app, &a.jwt).await);

    let resp = post_import(&a.app, &a.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["filesRestored"], 0);
    assert_eq!(body["filesMissing"], 0);
    let pdf = format!("/api/v1/invoices/{}/pdf", a.invoice_id);
    assert_eq!(
        telecharger(&a.app, &a.jwt, &pdf).await,
        (200, a.pdf.clone())
    );
}

/// AC-a15 de la Story 32-5a (C-32-5-26) — la sauvegarde produite par la
/// **vraie** 0.14.0 est **refusée** : 400 `INVALID_BACKUP_STRUCTURE`, aucune
/// entrée `admin.full_import`, aucune table changée.
///
/// ⚠️ **L'AC10 de la Story 31-1a, que ce test portait (« la sauvegarde de la
/// 0.14.0 s'importe », 200), est dépassé par la Q4 de Guy (2026-10-24)** : la
/// 0.16.0 ajoute `mcp_keys` et `mcp_server_settings` à l'inventaire, et le
/// contrôle de couverture de l'import (`parse_and_verify`) exige l'égalité des
/// inventaires de tables — une sauvegarde qui ne les porte pas est refusée
/// (« table 'mcp_keys' absente du manifeste »). C'est le seul test de cette
/// limite contre une sauvegarde **réellement produite** par une version
/// antérieure ; le format 1 lui-même reste éprouvé par
/// `format_1_restauree_sur_la_meme_installation`, qui part d'un export courant.
/// Tue la mutation Ma7 (un `parse_and_verify` qui tolérerait une table absente).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac10_la_sauvegarde_de_la_0_14_0_est_refusee(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup = pieces::dossier();
    let admin = seed_admin(&pool, "Acme").await;
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), backup.path())).await;

    async fn counts(pool: &MySqlPool) -> Vec<(&'static str, i64)> {
        let mut v = Vec::new();
        for &t in kesh_db::backup::TABLES_TO_TRUNCATE {
            let n: i64 =
                sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM `{t}`")))
                    .fetch_one(pool)
                    .await
                    .unwrap_or_else(|e| panic!("count {t}: {e}"));
            v.push((t, n));
        }
        v
    }
    let avant = counts(&pool).await;

    let resp = post_import(&app, &admin.jwt, FIXTURE_0_14_0.to_vec()).await;
    assert_eq!(resp.status(), 400, "{}", resp.text().await.unwrap());
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_BACKUP_STRUCTURE", "{body}");
    let imports: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'admin.full_import'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(imports, 0, "aucune entrée admin.full_import");
    assert_eq!(counts(&pool).await, avant, "aucune table changée");
}

// ============================================================
// Story 113-4 (#790) — la fixture de format 2 de la 0.28.0
// ============================================================

/// La sauvegarde de **format 2 écrite par l'exporteur de la v0.28.0** (zip
/// 2.6.1), figée avant la montée de la bibliothèque `zip` : trois pièces dont
/// une de plus de 64 Kio. Jamais régénérée — cf. `generate_fixture_0_28_0`
/// (`admin_full_export_e2e.rs`).
///
/// ⚠️ **Avenir** : une table ou une colonne ajoutée depuis garde ce test à
/// `200` si elle est inscrite à la liste close des absences admises
/// (`kesh_db::backup::ABSENCES_ADMISES_EPIC_37`) — le cas de
/// `journal_entry_documents` (Story 41-3), première table neuve depuis la
/// fixture. Sans cette inscription, ou si une table disparaît, l'archive est
/// refusée (`IMPORT_SCHEMA_MISMATCH` pour une colonne,
/// `INVALID_BACKUP_STRUCTURE` pour une table), comme
/// `ac10_la_sauvegarde_de_la_0_14_0_est_refusee`. Seule une décision du
/// mainteneur change l'attendu, jamais un ajustement silencieux.
const FIXTURE_0_28_0: &[u8] = include_bytes!("fixtures/keshbackup-0.28.0-format2.keshbackup");

/// AC3 — la sauvegarde de la 0.28.0 s'importe : 200, nombre de lignes par table
/// égal au manifeste, chaque pièce écrite dans le dossier des documents avec
/// l'empreinte du manifeste. Tue **M1a** (`ecrire_les_pieces` n'écrit rien :
/// pièces absentes) et **M1b-1** (`verifier_piece` ne lit que le premier tampon
/// de 64 Kio : la grande pièce est lue tronquée, donc 400 sur une archive saine).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac3_la_sauvegarde_de_la_0_28_0_s_importe(pool: MySqlPool) {
    let (manifest, _, fichiers) = ouvrir_tout(FIXTURE_0_28_0);
    assert_eq!(manifest["formatVersion"], 2);
    assert_eq!(fichiers.len(), 3);
    assert!(fichiers.values().any(|f| f.len() > 65_536));

    let jwt_neuf = installation_vierge(&pool).await;
    let docs = pieces::dossier();
    let backup = pieces::dossier();
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), backup.path())).await;
    let resp = post_import(&app, &jwt_neuf, FIXTURE_0_28_0.to_vec()).await;
    let status = resp.status();
    let texte = resp.text().await.unwrap();
    assert_eq!(status, 200, "{texte}");
    let body: Value = serde_json::from_str(&texte).unwrap();
    assert_eq!(body["filesRestored"], 3, "{body}");
    assert_eq!(body["filesMissing"], 0, "{body}");

    for (table, meta) in manifest["tables"].as_object().unwrap() {
        // L'import écrit sa propre entrée `admin.full_import` au journal d'audit,
        // et ne restaure jamais `onboarding_state` (DC11, `backup.rs`).
        if table == "audit_log" || table == "onboarding_state" {
            continue;
        }
        let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM `{table}`"
        )))
        .fetch_one(&pool)
        .await
        .unwrap_or_else(|e| panic!("count {table}: {e}"));
        assert_eq!(n, meta["rowCount"].as_i64().unwrap(), "table {table}");
    }
    for piece in manifest["files"].as_array().unwrap() {
        let chemin = piece["path"].as_str().unwrap();
        let ecrit = std::fs::read(docs.path().join(chemin))
            .unwrap_or_else(|e| panic!("pièce {chemin} absente du dossier des documents : {e}"));
        assert_eq!(
            sha256_hex(&ecrit),
            piece["sha256"].as_str().unwrap(),
            "{chemin}"
        );
        assert_eq!(ecrit.len() as u64, piece["byteSize"].as_u64().unwrap());
    }
    // Story 41-3 (AC5) : l'archive ne porte pas la table des pièces jointes.
    assert!(manifest["tables"].get("journal_entry_documents").is_none());
    assert_eq!(nombre_de_pieces(&pool).await, 0, "table des pièces vide");
}

/// AC3 (négatif sur données) — un octet de la grande pièce altéré dans une
/// **copie** de la fixture (manifeste inchangé) : l'import refuse en 400
/// `INVALID_BACKUP_STRUCTURE` (le message d'empreinte n'est qu'au journal).
/// Tue **M1b-2** (`verifier_piece` saute la comparaison d'empreinte : le refus
/// vient alors de `restore_document`, en 500 `ADMIN_FULL_IMPORT_FAILED`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac3_la_sauvegarde_de_la_0_28_0_alteree_est_refusee(pool: MySqlPool) {
    let (manifest, data, mut fichiers) = ouvrir_tout(FIXTURE_0_28_0);
    let gros = fichiers
        .iter()
        .find(|(_, f)| f.len() > 65_536)
        .map(|(n, _)| n.clone())
        .expect("une pièce de plus de 64 Kio");
    let dernier = fichiers.get_mut(&gros).unwrap().last_mut().unwrap();
    *dernier ^= 0x01;
    let copie = rezip_tout(&manifest, &data, &fichiers);

    let jwt_neuf = installation_vierge(&pool).await;
    let docs = pieces::dossier();
    let backup = pieces::dossier();
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), backup.path())).await;
    let resp = post_import(&app, &jwt_neuf, copie).await;
    assert_eq!(resp.status(), 400, "{}", resp.text().await.unwrap());
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_BACKUP_STRUCTURE", "{body}");
}

/// AC7 (format 2) — une pièce de `files` qu'aucune ligne restaurée ne
/// référence → 400.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn format_2_piece_sans_ligne_refusee(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup = pieces::dossier();
    let a = deux_pieces(&pool, docs.path(), backup.path()).await;
    let (mut manifest, data, mut fichiers) = ouvrir_tout(&export_backup(&a.app, &a.jwt).await);
    let intrus = b"piece sans ligne".to_vec();
    let nom = format!("{}.pdf", sha256_hex(&intrus));
    manifest["files"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "path": nom, "sha256": sha256_hex(&intrus), "byteSize": intrus.len(),
        }));
    fichiers.insert(nom, intrus);
    let resp = post_import(&a.app, &a.jwt, rezip_tout(&manifest, &data, &fichiers)).await;
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_BACKUP_STRUCTURE");
}

/// AC7 (format 2) — l'empreinte de la pièce n'est pas celle que déclare sa
/// ligne (`file_hash` récrit dans le NDJSON) → 400.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn format_2_empreinte_differente_de_la_ligne_refusee(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup = pieces::dossier();
    let a = deux_pieces(&pool, docs.path(), backup.path()).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&export_backup(&a.app, &a.jwt).await);
    recrire_table(
        &mut manifest,
        &mut data,
        "imported_supplier_invoices",
        |l| {
            l.insert("file_hash".into(), Value::from(sha256_hex(b"autre")));
        },
    );
    let resp = post_import(&a.app, &a.jwt, rezip_tout(&manifest, &data, &fichiers)).await;
    assert_eq!(resp.status(), 400);
}

/// AC7 (format 2) — une pièce référencée par le backup qui n'est ni dans
/// `files` ni dans `filesNotIncluded` → 400 (sauvegarde incomplète).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn format_2_piece_referencee_non_declaree_refusee(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup = pieces::dossier();
    let a = deux_pieces(&pool, docs.path(), backup.path()).await;
    let (mut manifest, data, mut fichiers) = ouvrir_tout(&export_backup(&a.app, &a.jwt).await);
    manifest["files"]
        .as_array_mut()
        .unwrap()
        .retain(|f| f["path"] != a.doc_path.as_str());
    fichiers.remove(&a.doc_path);
    let resp = post_import(&a.app, &a.jwt, rezip_tout(&manifest, &data, &fichiers)).await;
    assert_eq!(resp.status(), 400);
}

/// AC7, AC9 — une table `invoices` sans la colonne `pdf_storage_path` (backup
/// antérieur à la migration `20261003000001`) vaut « aucune référence » pour
/// cette table : ni panique ni 400, et `filesMissing` se calcule sans elle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn table_invoices_sans_colonne_de_pdf(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup = pieces::dossier();
    let (seeded, _) = pieces::seed_company_with_invoice(&pool).await;
    pieces::seed_document(&pool, seeded.company_id, docs.path(), b"seule piece", "pdf").await;
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), backup.path())).await;
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);
    let (mut manifest, data, fichiers) = ouvrir_tout(&export_backup(&app, &jwt).await);
    strip_column(&mut manifest, "invoices", "pdf_storage_path");
    let resp = post_import(&app, &jwt, rezip_tout(&manifest, &data, &fichiers)).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["filesRestored"], 1);
    assert_eq!(body["filesMissing"], 0);
}

/// AC8 (M-a7, M-a8) — le dossier des documents refuse l'écriture (c'est un
/// fichier) : l'import est refusé en 500 et **la base n'est pas touchée** — les
/// pièces s'écrivent avant le remplacement des tables.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_d_ecriture_des_pieces_laisse_la_base_intacte(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup = pieces::dossier();
    let a = deux_pieces(&pool, docs.path(), backup.path()).await;
    let sauvegarde = export_backup(&a.app, &a.jwt).await;
    ghost(&pool).await;

    let fichier = tempfile::NamedTempFile::new().unwrap();
    let app = spawn_app_with(pool.clone(), config_docs(fichier.path(), backup.path())).await;
    let resp = post_import(&app, &a.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 500);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ADMIN_FULL_IMPORT_FAILED");
    assert!(ghost_present(&pool).await, "la base n'a pas été remplacée");
}

/// AC8 — une pièce présente mais **altérée** dans le dossier des documents est
/// remplacée atomiquement par celle de l'archive.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn piece_presente_alteree_remplacee(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup = pieces::dossier();
    let a = deux_pieces(&pool, docs.path(), backup.path()).await;
    let sauvegarde = export_backup(&a.app, &a.jwt).await;
    std::fs::write(docs.path().join(&a.doc_path), b"altere apres la sauvegarde").unwrap();

    let resp = post_import(&a.app, &a.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["filesRestored"], 2);
    assert_eq!(body["filesMissing"], 0);
    assert_eq!(std::fs::read(docs.path().join(&a.doc_path)).unwrap(), a.doc);
}

/// AC11 (M-a17) — un dossier de sauvegarde absent est créé par l'import.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_cree_le_dossier_de_sauvegarde_absent(pool: MySqlPool) {
    let admin = seed_admin(&pool, "Acme").await;
    let sauvegarde = export_backup(&spawn_app(pool.clone()).await, &admin.jwt).await;
    let docs = pieces::dossier();
    let racine = pieces::dossier();
    let absent = racine.path().join("absent").join("sous-dossier");
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), &absent)).await;
    let resp = post_import(&app, &admin.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert!(absent.is_dir(), "dossier de sauvegarde créé");
}

/// AC11 — un dossier de sauvegarde existant mais **non inscriptible** (`0500`)
/// refuse l'import en `ADMIN_PRE_IMPORT_BACKUP_FAILED`, base intacte. Sous
/// `root`, le test échoue bruyamment au lieu de passer à vide.
#[cfg(unix)]
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_dossier_de_sauvegarde_non_inscriptible(pool: MySqlPool) {
    use std::os::unix::fs::PermissionsExt;
    let admin = seed_admin(&pool, "Acme").await;
    let sauvegarde = export_backup(&spawn_app(pool.clone()).await, &admin.jwt).await;
    ghost(&pool).await;
    let docs = pieces::dossier();
    let racine = pieces::dossier();
    let backup = racine.path().join("sauvegardes");
    std::fs::create_dir(&backup).unwrap();
    std::fs::set_permissions(&backup, std::fs::Permissions::from_mode(0o500)).unwrap();
    assert!(
        std::fs::File::create(backup.join("sonde")).is_err(),
        "le test s'exécute avec des droits qui ignorent les permissions (root ?) : \
         il ne prouverait rien — relancer sous un utilisateur ordinaire"
    );
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), &backup)).await;
    let resp = post_import(&app, &admin.jwt, sauvegarde).await;
    std::fs::set_permissions(&backup, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(resp.status(), 500);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ADMIN_PRE_IMPORT_BACKUP_FAILED");
    assert!(ghost_present(&pool).await, "base intacte");
}

// ---------------------------------------------------------------------------
// Story 32-5b (AC-b6, C-32-5-23) — une clé MCP restaurée authentifie
// ---------------------------------------------------------------------------

/// Crée une clé MCP par le dépôt et `generate_mcp_key`, pour la société
/// `company_id` et le créateur `createur` ; rend `(id, jeton)`.
async fn cle_mcp_restauree(
    pool: &MySqlPool,
    company_id: i64,
    createur: i64,
    nom: &str,
    portees: &[kesh_db::entities::McpScope],
    validation: kesh_db::entities::SendValidation,
) -> (i64, String) {
    let (jeton, key_hash) = kesh_api::auth::api_key::generate_mcp_key();
    let mut tx = pool.begin().await.unwrap();
    let id = kesh_db::repositories::mcp_keys::create_in_tx(
        &mut tx,
        kesh_db::entities::NewMcpKey {
            company_id,
            created_by_user_id: createur,
            name: nom.into(),
            key_hash,
            scopes: kesh_db::entities::McpScopes::new(portees.iter().copied()).unwrap(),
            send_validation: validation,
            expires_at: None,
        },
    )
    .await
    .unwrap()
    .id;
    tx.commit().await.unwrap();
    (id, jeton)
}

/// `revoked_at IS NOT NULL` de la clé `id`, ou `None` si la ligne n'existe pas.
async fn mcp_key_revoked(pool: &MySqlPool, id: i64) -> Option<bool> {
    sqlx::query_scalar::<_, i64>(
        "SELECT CAST(revoked_at IS NOT NULL AS SIGNED) FROM mcp_keys WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .unwrap()
    .map(|v| v != 0)
}

/// AC-b6 — une clé MCP restaurée **authentifie**, avec ses portées et sa
/// politique d'origine : K1 est exportée puis supprimée, K2 créée après
/// l'export ; après l'import, K1 authentifie et K2 non (absente de la
/// sauvegarde) ; une clé révoquée avant l'export reste refusée **et revient
/// révoquée** ; une clé révoquée **après** l'export redevient active, comme le
/// dit le manuel d'administration (revue P1, B3 = E4). Le créateur des clés
/// est un second administrateur, d'identifiant distinct de la société (revue
/// P1, E1). Aucun privilège posé à la main : l'authentification passe par le
/// service.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_restores_mcp_keys_that_authenticate(pool: MySqlPool) {
    use kesh_api::errors::AppError;
    use kesh_api::services::acces::{Canal, Portee};
    use kesh_api::services::cles_mcp::authentifier;
    use kesh_api::services::poignees::{Lecture, Trace};
    use kesh_db::entities::{McpScope, SendValidation};

    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Mcp").await;
    let createur = users::create(
        &pool,
        NewUser {
            username: "createur_mcp".into(),
            password_hash: hash_password("password123").unwrap(),
            role: Role::Admin,
            active: true,
            company_id: admin.company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    assert_ne!(
        createur, admin.company_id,
        "montage : créateur et société d'identifiants distincts"
    );
    let c = admin.company_id;
    let (k1, jeton_k1) = cle_mcp_restauree(
        &pool,
        c,
        createur,
        "K1",
        &[McpScope::ContactsRead, McpScope::BooksRead],
        SendValidation::Exempt,
    )
    .await;
    let (kr, jeton_kr) = cle_mcp_restauree(
        &pool,
        c,
        createur,
        "révoquée",
        &[McpScope::BooksRead],
        SendValidation::Required,
    )
    .await;
    let (k3, jeton_k3) = cle_mcp_restauree(
        &pool,
        c,
        createur,
        "révoquée après l'export",
        &[McpScope::InvoicesRead],
        SendValidation::Required,
    )
    .await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::mcp_keys::revoke_in_tx(&mut tx, c, kr, 1)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let sauvegarde = export_backup(&app, &admin.jwt).await;

    sqlx::query("DELETE FROM mcp_keys WHERE id = ?")
        .bind(k1)
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::mcp_keys::revoke_in_tx(&mut tx, c, k3, 1)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let (k2, jeton_k2) = cle_mcp_restauree(
        &pool,
        c,
        createur,
        "K2",
        &[McpScope::InvoicesRead],
        SendValidation::Required,
    )
    .await;
    let lecture = Lecture::new(pool.clone(), kesh_api::horloge::horloge_de_test());
    let trace = Trace::new(pool.clone());
    // Montage : avant l'import, K1 (supprimée) et K3 (révoquée) n'authentifient
    // pas, K2 si.
    for jeton in [&jeton_k1, &jeton_k3] {
        assert!(matches!(
            authentifier(&lecture, &trace, jeton).await,
            Err(AppError::Unauthenticated(_))
        ));
    }
    assert!(authentifier(&lecture, &trace, &jeton_k2).await.is_ok());

    let resp = post_import(&app, &admin.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 200, "l'import doit réussir");

    let cle = authentifier(&lecture, &trace, &jeton_k1)
        .await
        .expect("K1 restaurée authentifie");
    assert_eq!(cle.cle_id, k1);
    assert_eq!(cle.validation, SendValidation::Exempt);
    assert_eq!(cle.acces.company_id(), c);
    assert_eq!(cle.acces.user_id(), createur);
    assert_eq!(
        cle.acces.canal(),
        &Canal::Mcp {
            portees: [Portee::BooksRead, Portee::ContactsRead].into()
        }
    );
    for (nom, jeton) in [("K2", &jeton_k2), ("révoquée", &jeton_kr)] {
        let r = authentifier(&lecture, &trace, jeton).await;
        assert!(
            matches!(r, Err(AppError::Unauthenticated(_))),
            "{nom} après l'import : {:?}",
            r.err()
        );
    }
    // Les lignes elles-mêmes, et non le seul refus : K2 absente, la révoquée
    // revenue révoquée, K3 revenue active.
    assert_eq!(mcp_key_revoked(&pool, k2).await, None, "K2 absente");
    assert_eq!(
        mcp_key_revoked(&pool, kr).await,
        Some(true),
        "révoquée avant l'export : restaurée révoquée"
    );
    assert_eq!(
        mcp_key_revoked(&pool, k3).await,
        Some(false),
        "révoquée après l'export : restaurée active"
    );
    let cle3 = authentifier(&lecture, &trace, &jeton_k3)
        .await
        .expect("K3, révoquée après l'export, authentifie de nouveau");
    assert_eq!(cle3.cle_id, k3);
}

// ---------------------------------------------------------------------------
// Story 32-8a (AC-A10) — les envois MCP reviennent octet pour octet
// ---------------------------------------------------------------------------

/// Une ligne de `mcp_sends`, colonne par colonne ; résumé et contenu en octets.
#[derive(Debug, PartialEq, sqlx::FromRow)]
struct LigneEnvoi {
    id: i64,
    company_id: i64,
    mcp_key_id: i64,
    tool_name: String,
    state: String,
    summary: Option<Vec<u8>>,
    content: Option<Vec<u8>>,
    modified: bool,
    expires_at: chrono::NaiveDateTime,
    decided_at: Option<chrono::NaiveDateTime>,
    decided_by_user_id: Option<i64>,
    version: i32,
    created_at: chrono::NaiveDateTime,
}

async fn ligne_envoi(pool: &MySqlPool, id: i64) -> Option<LigneEnvoi> {
    sqlx::query_as(
        "SELECT id, company_id, mcp_key_id, tool_name, state, \
         CAST(summary AS BINARY) AS summary, CAST(content AS BINARY) AS content, modified, \
         expires_at, decided_at, decided_by_user_id, version, created_at \
         FROM mcp_sends WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .unwrap()
}

/// AC-A10 — un envoi validé **modifié** (contenu de 65 536 octets piégé) et un
/// envoi en attente sont exportés ; entre l'export et l'import, le premier est
/// supprimé et le second refusé par le pool du test ; après l'import, les deux
/// lignes sont égales à celles d'avant l'export, colonne par colonne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_restores_mcp_sends_byte_for_byte(pool: MySqlPool) {
    use kesh_db::entities::mcp_send::{Decision, NouvelEnvoi};
    use kesh_db::entities::{McpScope, SendValidation};
    use kesh_db::repositories::mcp_sends;

    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Envois").await;
    let c = admin.company_id;
    let (k, _jeton) = cle_mcp_restauree(
        &pool,
        c,
        admin.user_id,
        "envois",
        &[McpScope::BooksRead],
        SendValidation::Required,
    )
    .await;

    let tete = "Écriture n° 12\tÉlan\tçà\n\\u{202E} ⚠ 帳\n";
    let contenu = format!("{tete}{}\n\n", "x".repeat(65_536 - tete.len() - 2));
    assert_eq!(contenu.len(), 65_536, "montage");

    let mut tx = pool.begin().await.unwrap();
    let mut ids = Vec::new();
    for texte in ["déposé", "en attente\t "] {
        ids.push(
            mcp_sends::deposer_in_tx(
                &mut tx,
                &NouvelEnvoi {
                    company_id: c,
                    mcp_key_id: k,
                    tool_name: "outil".into(),
                    summary: Some("résumé — Élan".into()),
                    content: texte.into(),
                },
                86_400,
                20,
            )
            .await
            .unwrap(),
        );
    }
    let (valide, attente) = (ids[0], ids[1]);
    let decide = mcp_sends::decider_in_tx(
        &mut tx,
        c,
        valide,
        1,
        Decision::Valider {
            contenu: Some(contenu.clone()),
        },
        admin.user_id,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert!(decide.modified, "montage : validé modifié");

    let avant_valide = ligne_envoi(&pool, valide).await.unwrap();
    let avant_attente = ligne_envoi(&pool, attente).await.unwrap();
    assert_eq!(
        avant_valide.content.as_deref(),
        Some(contenu.as_bytes()),
        "montage"
    );
    assert_eq!(
        (avant_valide.state.as_str(), avant_valide.modified),
        ("approved", true),
        "montage"
    );
    assert_eq!(avant_attente.state, "pending", "montage");

    let sauvegarde = export_backup(&app, &admin.jwt).await;

    sqlx::query("DELETE FROM mcp_sends WHERE id = ?")
        .bind(valide)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE mcp_sends SET state = 'refused', content = NULL, summary = NULL, \
         decided_at = NOW(3), decided_by_user_id = ?, version = version + 1 WHERE id = ?",
    )
    .bind(admin.user_id)
    .bind(attente)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(ligne_envoi(&pool, valide).await, None, "montage : supprimé");
    assert_ne!(
        ligne_envoi(&pool, attente).await.as_ref(),
        Some(&avant_attente),
        "montage : refusé"
    );

    let resp = post_import(&app, &admin.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 200, "l'import doit réussir");

    assert_eq!(ligne_envoi(&pool, valide).await, Some(avant_valide));
    assert_eq!(ligne_envoi(&pool, attente).await, Some(avant_attente));
    let compte: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mcp_sends")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(compte, 2);
}

// ---------------------------------------------------------------------------
// Story v017-3b (#687, AC-19) — une sauvegarde portant une facture fournisseur
// au TTC sous le centime se restaure à l'identique (contrainte « données à
// garder » du 2026-10-30, § 2).
// ---------------------------------------------------------------------------

#[path = "../../kesh-db/tests/support/sous_centime.rs"]
mod sous_centime;

/// L'état écrit d'une facture fournisseur : TTC, lignes, lignes d'écriture
/// d'achat et de règlement, montants à quatre décimales.
async fn supplier_invoice_state(pool: &MySqlPool, id: i64) -> Vec<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT CONCAT('facture ', total_amount, ' ', status, ' ', purchase_journal_entry_id, ' ', \
                COALESCE(settlement_journal_entry_id, '-')) FROM supplier_invoices WHERE id = ? \
         UNION ALL SELECT CONCAT('ligne ', quantity, ' ', unit_price, ' ', line_total) \
           FROM supplier_invoice_lines WHERE supplier_invoice_id = ? \
         UNION ALL SELECT CONCAT('écriture ', jel.entry_id, ' ', jel.account_id, ' ', jel.debit, ' ', jel.credit) \
           FROM journal_entry_lines jel JOIN supplier_invoices si \
             ON jel.entry_id IN (si.purchase_journal_entry_id, si.settlement_journal_entry_id) \
          WHERE si.id = ? ORDER BY 1",
    )
    .bind(id)
    .bind(id)
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// AC-19 (v017-3b) — deux factures montées comme une base 0.16.x à `100.0040`,
/// l'une validée, l'autre payée : exportées, **altérées** après l'export, puis
/// réimportées, chacune se relit à l'identique de l'export. La restauration
/// réécrit donc les `100.0040` (`INSERT` générique de `backup.rs`), sans passer
/// par `create_in_tx`, dont la garde du centime les refuserait.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_restores_a_supplier_invoice_under_the_centime(pool: MySqlPool) {
    use kesh_db::entities::{NewSupplierInvoice, NewSupplierInvoiceLine, SettlementChoice};
    use kesh_db::repositories::supplier_invoices;

    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "SC").await;
    let company = biz.ctx.company_id;
    let le = chrono::NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();
    let supplier: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_supplier) \
         VALUES (?, 'Entreprise', 'Fournisseur v017-3b', TRUE) RETURNING id",
    )
    .bind(company)
    .fetch_one(&pool)
    .await
    .expect("fournisseur");
    let mut ids = Vec::new();
    for numero in ["FF-0-16-OUVERTE", "FF-0-16-PAYEE"] {
        let id = supplier_invoices::create_validated(
            &pool,
            NewSupplierInvoice {
                prices_include_vat: false,
                company_id: company,
                contact_id: supplier,
                supplier_invoice_number: Some(numero.into()),
                invoice_date: le,
                due_date: None,
                creditor_iban: None,
                creditor_qr_iban: None,
                payment_reference: None,
                expected_payment_amount: None,
                project_id: None,
                lines: vec![NewSupplierInvoiceLine {
                    vat_code_id: None,
                    vat_amount: None,
                    declared_base_amount: None,
                    description: "Achat".into(),
                    quantity: dec!(1),
                    unit_price: dec!(100.00),
                    vat_rate: dec!(0),
                    expense_account_id: biz.accounts["4000"],
                }],
            },
            Acteur::utilisateur(biz.ctx.user_id),
        )
        .await
        .expect("facture fournisseur")
        .invoice
        .id;
        sous_centime::amener_sous_le_centime(&pool, id).await;
        ids.push(id);
    }
    supplier_invoices::pay(
        &pool,
        company,
        ids[1],
        SettlementChoice::InternalAccount {
            account_id: biz.accounts["1000"],
        },
        le,
        Acteur::utilisateur(biz.ctx.user_id),
    )
    .await
    .expect("paiement de la facture sous le centime");

    let mut avant = Vec::new();
    for &id in &ids {
        let etat = supplier_invoice_state(&pool, id).await;
        assert!(
            etat.iter().filter(|l| l.contains("100.0040")).count() >= 3,
            "montage : {etat:?}"
        );
        avant.push(etat);
    }

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    // Altérées APRÈS l'export : seule la restauration peut les ramener.
    sqlx::raw_sql(
        "UPDATE supplier_invoice_lines SET unit_price = 1, line_total = 1; \
         UPDATE supplier_invoices SET total_amount = 1; \
         UPDATE journal_entry_lines SET debit = 1 WHERE debit = 100.0040; \
         UPDATE journal_entry_lines SET credit = 1 WHERE credit = 100.0040;",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert_ne!(supplier_invoice_state(&pool, ids[0]).await, avant[0]);

    let (manifest, data) = unzip(&backup);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    for (id, etat) in ids.iter().zip(&avant) {
        assert_eq!(
            &supplier_invoice_state(&pool, *id).await,
            etat,
            "la facture {id} se relit à l'identique"
        );
    }
}

// ============================================================
// Story v016-2a (#816) — un relevé saisi à la main se sauvegarde et se
// restaure (AC-3), et une sauvegarde de la 0.16.x s'importe dans la 0.17.0
// (AC-3-bis, contrainte du Project Lead du 2026-10-30, C-v016-2-16).
// ============================================================

/// Un compte bancaire lié à un compte de banque du plan, et un exercice ouvert.
async fn v0162a_bank_account(pool: &MySqlPool, company_id: i64) -> (i64, i64, i64) {
    let ledger = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '1020', 'Banque', 'Asset', 1, 1)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let bank = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Banque Exemple', 'CH4431999123000889012', TRUE, ?)",
    )
    .bind(company_id)
    .bind(ledger)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let fy = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice 2026', '2026-01-01', '2026-12-31', 'Open')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    (bank, ledger, fy)
}

/// La liste des imports et chaque détail (transactions comprises), tels que
/// l'API les rend — ce qu'un utilisateur relit après une restauration.
async fn v0162a_imports_as_served(app: &TestApp, jwt: &str) -> Vec<Value> {
    let resp = app
        .client
        .get(app.url("/api/v1/bank-imports?limit=100"))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let list: Value = resp.json().await.unwrap();
    let mut out = vec![list["items"].clone()];
    for item in list["items"].as_array().unwrap() {
        let resp = app
            .client
            .get(app.url(&format!("/api/v1/bank-imports/{}", item["id"])))
            .header("Authorization", format!("Bearer {jwt}"))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200);
        out.push(resp.json().await.unwrap());
    }
    out
}

fn v0162a_manual_body(bank_account_id: i64, from: &str, to: &str) -> Value {
    serde_json::json!({
        "bankAccountId": bank_account_id,
        "periodFrom": from, "periodTo": to,
        "statementNumber": "S-1",
        "openingBalance": "100.00", "closingBalance": "90.00",
        "lines": [
            { "bookingDate": from, "details": "Frais", "amount": "10.00", "direction": "debit" }
        ]
    })
}

/// AC-3 — l'aller-retour d'un relevé `MANUAL` : exporté, réimporté dans la
/// même version, relevé et transactions identiques ; le manifeste porte
/// le `keshVersionMinRequired` courant (`"0.17.0"` à la v016-2a, `"0.17.6"`
/// depuis la Story 34-11a1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_a_manual_statement(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Manuel").await;
    let (bank, _, _) = v0162a_bank_account(&pool, admin.company_id).await;
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports/manual"))
        .header("Authorization", format!("Bearer {}", admin.jwt))
        .json(&v0162a_manual_body(bank, "2026-09-01", "2026-09-30"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "{}", resp.text().await.unwrap());

    let before = v0162a_imports_as_served(&app, &admin.jwt).await;
    assert_eq!(before[0][0]["sourceFormat"], "MANUAL", "montage");
    let backup = export_backup(&app, &admin.jwt).await;
    let (manifest, _) = unzip(&backup);
    assert_eq!(manifest["keshVersionMinRequired"], "0.17.6");

    // La base change après l'export ; l'import la remet à l'état sauvegardé.
    sqlx::query("UPDATE bank_imports SET statement_id = 'modifié'")
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(v0162a_imports_as_served(&app, &admin.jwt).await, before);
}

/// AC-3-bis — une sauvegarde dont le manifeste est celui d'une 0.16.x
/// (`keshVersion` `0.16.1`, `keshVersionMinRequired` `0.14.0`), portant un
/// import CAMT à soldes, un import CSV et des transactions dont une
/// rapprochée, s'importe dans la 0.17.0 : `200`, puis chaque import et chaque
/// transaction se relit à l'identique par l'API ; la base garde
/// `min_required = 0.17.0` (`_kesh_version` n'est pas restaurée) ; un relevé
/// saisi se crée ensuite normalement.
///
/// Moyen retenu (a) : la sauvegarde est exportée par la 0.17.0, puis son
/// manifeste — non signé (`admin_backup/manifest.rs`), seules les tables
/// portant un `sha256` — est récrit comme l'écrirait une 0.16.x. Licite parce
/// que la 0.17.0 n'ajoute aucune table (`bank_imports_manual_source_adds_no_table`,
/// `draft_migration_adds_no_table`), tous deux dans `migrations_upgrade_path.rs`.
/// ⚠️ *Corrigé à la Story v017-4a (#849)* : ce doc-comment disait « ni colonne »
/// — vrai de la seule `20261030000001` ; `20261031000001` ajoute
/// `imported_supplier_invoices.link_origin`. Ce test-ci ne porte aucun document,
/// la colonne y est vide ; le chemin « colonne absente de la source » est exercé
/// par `full_import_accepts_a_0_16_backup_with_supplier_invoices`, qui la retire
/// du manifeste et des lignes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_accepts_a_0_16_backup(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Seize").await;
    let (bank, ledger, fy) = v0162a_bank_account(&pool, admin.company_id).await;
    let entry = sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 1, '2026-09-15', 'Banque', 'Encaissement')",
    )
    .bind(admin.company_id)
    .bind(fy)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let revenue = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '3200', 'Ventes', 'Revenue', 1, 1)",
    )
    .bind(admin.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    for (order, account, debit, credit) in [(1, ledger, "50.00", "0"), (2, revenue, "0", "50.00")] {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(entry)
        .bind(account)
        .bind(order)
        .bind(debit)
        .bind(credit)
        .execute(&pool)
        .await
        .unwrap();
    }
    let camt = sqlx::query(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
         source_format, statement_id, period_from, period_to, opening_balance, closing_balance, \
         transaction_count, imported_by_user_id) VALUES (?, ?, 'releve-09.xml', REPEAT('a', 64), \
         'CAMT053_V04', 'STMT-09', '2026-09-01', '2026-09-30', 1000.00, 1050.00, 2, ?)",
    )
    .bind(admin.company_id)
    .bind(bank)
    .bind(admin.user_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let csv = sqlx::query(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
         source_format, period_from, period_to, transaction_count, imported_by_user_id) \
         VALUES (?, ?, 'releve-10.csv', REPEAT('b', 64), 'CSV', '2026-10-01', '2026-10-31', 1, ?)",
    )
    .bind(admin.company_id)
    .bind(bank)
    .bind(admin.user_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, \
         value_date, amount, currency, reference, details, counterparty_name, status, \
         matched_entry_id) VALUES \
         (?, ?, ?, '2026-09-15', '2026-09-15', 50.00, 'CHF', 'F-1', 'Virement reçu', \
          'Client Exemple SA', 'reconciled', ?), \
         (?, ?, ?, '2026-09-20', NULL, -4.80, 'CHF', NULL, 'Frais', NULL, 'pending', NULL), \
         (?, ?, ?, '2026-10-05', NULL, 12.50, 'CHF', NULL, 'Intérêts', NULL, 'pending', NULL)",
    )
    .bind(admin.company_id)
    .bind(camt)
    .bind(bank)
    .bind(entry)
    .bind(admin.company_id)
    .bind(camt)
    .bind(bank)
    .bind(admin.company_id)
    .bind(csv)
    .bind(bank)
    .execute(&pool)
    .await
    .unwrap();

    let before = v0162a_imports_as_served(&app, &admin.jwt).await;
    assert_eq!(
        before[0].as_array().unwrap().len(),
        2,
        "montage : deux imports"
    );
    let backup = export_backup(&app, &admin.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    manifest["keshVersion"] = Value::from("0.16.1");
    manifest["keshVersionMinRequired"] = Value::from("0.14.0");
    let backup_016 = rezip(&manifest, &data);

    // La base diverge de la sauvegarde avant l'import.
    sqlx::query("DELETE FROM bank_transactions WHERE import_id = ?")
        .bind(csv)
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &admin.jwt, backup_016).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        v0162a_imports_as_served(&app, &admin.jwt).await,
        before,
        "chaque import et chaque transaction se relit à l'identique"
    );
    let min_required: String =
        sqlx::query_scalar("SELECT kesh_version_min_required FROM _kesh_version WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(min_required, "0.17.6", "_kesh_version n'est pas restaurée");

    // Le relevé saisi suit le CAMT restauré (clôture 1050.00) : le solde de
    // départ y est confronté, preuve que le relevé restauré se relit aussi
    // par la saisie.
    let mut body = v0162a_manual_body(bank, "2026-11-01", "2026-11-30");
    body["openingBalance"] = Value::from("1050.00");
    body["closingBalance"] = Value::from("1040.00");
    let resp = app
        .client
        .post(app.url("/api/v1/bank-imports/manual"))
        .header("Authorization", format!("Bearer {}", admin.jwt))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "{}", resp.text().await.unwrap());
}

/// AC-3-bis, le sens inverse : la **fonction de compatibilité** que le handler
/// d'import appelle (`routes/admin.rs`, `check_import_version_compat`, dont le
/// `DowngradeRefused` devient `409 IMPORT_VERSION_INCOMPATIBLE`) refuse, pour
/// un binaire `0.16.1`, le `min_required` `0.17.0` qu'écrit la 0.17.0 (lu dans
/// un vrai export par `full_import_round_trip_keeps_a_manual_statement`). Le
/// handler lui-même n'est pas joué : un binaire `0.16.1` ne se monte pas dans
/// ce test (revue de code P1, B3).
#[test]
fn a_0_17_backup_is_refused_by_a_0_16_1_binary() {
    assert!(matches!(
        kesh_db::version::check_import_version_compat("0.17.0", "0.16.1"),
        Err(kesh_db::version::VersionError::DowngradeRefused { .. })
    ));
    assert!(kesh_db::version::check_import_version_compat("0.14.0", "0.17.0").is_ok());
}

/// Story 34-11a1 (#972, AC-12) — une sauvegarde 0.17.6 (manifeste `min_required`
/// `0.17.6`, lu dans un vrai export par `full_import_round_trip_keeps_a_manual_statement`)
/// est refusée par un binaire 0.17.5 ; une sauvegarde 0.17.5 (`min_required` `0.17.0`)
/// s'importe dans la 0.17.6. Même limite que ci-dessus : le handler 0.17.5 n'est pas joué.
#[test]
fn a_0_17_6_backup_is_refused_by_a_0_17_5_binary() {
    assert!(matches!(
        kesh_db::version::check_import_version_compat("0.17.6", "0.17.5"),
        Err(kesh_db::version::VersionError::DowngradeRefused { .. })
    ));
    assert!(kesh_db::version::check_import_version_compat("0.17.0", "0.17.6").is_ok());
}

// ============================================================
// Story v017-4a (#849, AC-3) — les sauvegardes et les factures fournisseur
// ============================================================

/// Story 36-7a (#1125) — une date de pièce du décor fournisseur : l'année N-1
/// (N, l'année du jour du test), dans l'exercice N-1..N de [`v0174a_decor`] ;
/// l'annulation, datée au jour par le serveur, tombe dans le même exercice.
fn v0174a_jour(m: u32, j: u32) -> String {
    use chrono::Datelike;
    let n = crate::common::jour::aujourd_hui_test().year();
    chrono::NaiveDate::from_ymd_opt(n - 1, m, j)
        .unwrap()
        .to_string()
}

/// Le décor fournisseur d'une société de test : exercice N-1..N (Story 36-7a ;
/// 2026 jusque-là), comptes (banque, TVA récupérable, créanciers, charges),
/// réglages, fournisseur, compte bancaire lié. Synthétique. Rend
/// `(fournisseur, charges, compte bancaire)`.
async fn v0174a_decor(pool: &MySqlPool, company_id: i64) -> (i64, i64, i64) {
    use chrono::Datelike;
    let n = crate::common::jour::aujourd_hui_test().year();
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, ?, ?, ?, 'Open')",
    )
    .bind(company_id)
    .bind(format!("Exercice {}-{n}", n - 1))
    .bind(chrono::NaiveDate::from_ymd_opt(n - 1, 1, 1).unwrap())
    .bind(chrono::NaiveDate::from_ymd_opt(n, 12, 31).unwrap())
    .execute(pool)
    .await
    .unwrap();
    let mut acc = BTreeMap::new();
    for (number, name, kind) in [
        ("1020", "Banque", "Asset"),
        ("1170", "TVA récupérable", "Asset"),
        ("2000", "Créanciers", "Liability"),
        ("4000", "Charges", "Expense"),
    ] {
        let id = sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
             VALUES (?, ?, ?, ?, 1, 1)",
        )
        .bind(company_id)
        .bind(number)
        .bind(name)
        .bind(kind)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        acc.insert(number, id);
    }
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id, default_payable_account_id, \
         default_vat_recoverable_account_id) VALUES (?, ?, ?)",
    )
    .bind(company_id)
    .bind(acc["2000"])
    .bind(acc["1170"])
    .execute(pool)
    .await
    .unwrap();
    // Story 85-7a (AC-4, #396 a) : le taux d'une facture fournisseur se contrôle
    // à sa date ; le taux de la saisie est déclaré, comme le ferait l'administrateur.
    kesh_db::test_fixtures::declare_custom_vat_rate(
        pool,
        company_id,
        rust_decimal::Decimal::new(810, 2),
    )
    .await
    .unwrap();
    let supplier = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_supplier) \
         VALUES (?, 'Entreprise', 'Fournisseur sauvegardé SA', TRUE)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let bank = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Banque Exemple', 'CH9300762011623852957', TRUE, ?)",
    )
    .bind(company_id)
    .bind(acc["1020"])
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    (supplier, acc["4000"], bank)
}

/// `POST` puis le corps JSON de la réponse, statut vérifié.
async fn v0174a_post(app: &TestApp, jwt: &str, path: &str, body: Value, expected: u16) -> Value {
    let resp = app
        .client
        .post(app.url(path))
        .header("Authorization", format!("Bearer {jwt}"))
        .json(&body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    assert_eq!(status, expected, "{path} : {text}");
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

/// Une facture fournisseur créée (brouillon), puis validée si `valider`.
async fn v0174a_invoice(
    app: &TestApp,
    jwt: &str,
    supplier: i64,
    expense: i64,
    numero: &str,
    valider: bool,
) -> Value {
    let created = v0174a_post(
        app,
        jwt,
        "/api/v1/supplier-invoices",
        serde_json::json!({
            "contactId": supplier, "supplierInvoiceNumber": numero,
            "invoiceDate": v0174a_jour(6, 15),
            "creditorIban": "CH5604835012345678009",
            "lines": [{ "description": "Fourniture", "quantity": "1", "unitPrice": "100.00",
                        "vatRate": "8.1", "expenseAccountId": expense }],
        }),
        201,
    )
    .await;
    if !valider {
        return created;
    }
    v0174a_post(
        app,
        jwt,
        &format!("/api/v1/supplier-invoices/{}/validate", created["id"]),
        serde_json::json!({ "version": created["version"] }),
        200,
    )
    .await
}

async fn v0174a_get(app: &TestApp, jwt: &str, id: &Value) -> Value {
    let resp = app
        .client
        .get(app.url(&format!("/api/v1/supplier-invoices/{id}")))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    resp.json().await.unwrap()
}

/// AC-3 (a) — une sauvegarde **sans** la colonne `link_origin` (forme de la
/// 0.16.x, puis forme de la rc1), portant des factures fournisseur validée,
/// payée et annulée et un document lié, s'importe dans la 0.17.0 : `200`,
/// chaque facture se relit à l'identique par `GET`, `link_origin` vaut `NULL`,
/// et la facture validée se dévalide puis se revalide.
async fn v0174a_backup_without_link_origin(pool: MySqlPool, version: &str, min_required: &str) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Sans origine").await;
    let (supplier, expense, bank) = v0174a_decor(&pool, admin.company_id).await;
    let open = v0174a_invoice(&app, &admin.jwt, supplier, expense, "FF-O", true).await;
    let paid = v0174a_invoice(&app, &admin.jwt, supplier, expense, "FF-P", true).await;
    v0174a_post(
        &app,
        &admin.jwt,
        &format!("/api/v1/supplier-invoices/{}/pay", paid["id"]),
        serde_json::json!({ "settlementType": "bank_transfer", "bankAccountId": bank,
                            "paymentDate": v0174a_jour(6, 20) }),
        200,
    )
    .await;
    let cancelled = v0174a_invoice(&app, &admin.jwt, supplier, expense, "FF-A", true).await;
    v0174a_post(
        &app,
        &admin.jwt,
        &format!("/api/v1/supplier-invoices/{}/cancel", cancelled["id"]),
        serde_json::json!({}),
        200,
    )
    .await;
    let doc = sqlx::query(
        "INSERT INTO imported_supplier_invoices (company_id, file_hash, storage_path, \
         original_filename, mime_type, byte_size) \
         VALUES (?, REPEAT('c', 64), 'doc-v0174a.pdf', 'doc.pdf', 'application/pdf', 10)",
    )
    .bind(admin.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    v0174a_post(
        &app,
        &admin.jwt,
        &format!("/api/v1/supplier-invoices/{}/source-document", open["id"]),
        serde_json::json!({ "importedSupplierInvoiceId": doc }),
        200,
    )
    .await;

    let ids = [
        open["id"].clone(),
        paid["id"].clone(),
        cancelled["id"].clone(),
    ];
    let mut before = Vec::new();
    for id in &ids {
        before.push(v0174a_get(&app, &admin.jwt, id).await);
    }
    let backup = export_backup(&app, &admin.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["keshVersion"] = Value::from(version);
    manifest["keshVersionMinRequired"] = Value::from(min_required);
    recrire_table(
        &mut manifest,
        &mut data,
        "imported_supplier_invoices",
        |o| {
            o.remove("link_origin");
        },
    );
    strip_column(&mut manifest, "imported_supplier_invoices", "link_origin");
    let ancienne = rezip_tout(&manifest, &data, &fichiers);

    let resp = post_import(&app, &admin.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    for (id, b) in ids.iter().zip(&before) {
        let mut apres = v0174a_get(&app, &admin.jwt, id).await;
        let mut avant = b.clone();
        // L'origine du lien ne survit pas à une sauvegarde qui ne la porte pas.
        for v in [&mut apres, &mut avant] {
            if let Some(sd) = v.get_mut("sourceDocument").and_then(Value::as_object_mut) {
                sd.remove("linkOrigin");
            }
        }
        assert_eq!(apres, avant, "facture {id} relue à l'identique");
    }
    let origin: Option<String> =
        sqlx::query_scalar("SELECT link_origin FROM imported_supplier_invoices WHERE id = ?")
            .bind(doc)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(origin, None, "colonne absente de la source : NULL");

    let o = v0174a_get(&app, &admin.jwt, &open["id"]).await;
    let d = v0174a_post(
        &app,
        &admin.jwt,
        &format!("/api/v1/supplier-invoices/{}/unvalidate", open["id"]),
        serde_json::json!({ "version": o["version"] }),
        200,
    )
    .await;
    assert_eq!(d["status"], "draft");
    let r = v0174a_post(
        &app,
        &admin.jwt,
        &format!("/api/v1/supplier-invoices/{}/validate", open["id"]),
        serde_json::json!({ "version": d["version"] }),
        200,
    )
    .await;
    assert_eq!(r["status"], "open");
}

/// AC-3 (a) — forme de la 0.16.x.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_accepts_a_0_16_backup_with_supplier_invoices(pool: MySqlPool) {
    v0174a_backup_without_link_origin(pool, "0.16.1", "0.14.0").await;
}

/// AC-3 (a) — forme de la rc1 (même version Cargo, sans `link_origin`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_accepts_an_rc1_backup_with_supplier_invoices(pool: MySqlPool) {
    v0174a_backup_without_link_origin(pool, "0.17.0", "0.17.0").await;
}

/// AC-3 (b) — aller-retour dans la 0.17.0 d'une base qui porte un brouillon et
/// une facture validée : chaque facture identique, le brouillon reste
/// brouillon, sans écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_a_draft(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Brouillon").await;
    let (supplier, expense, _) = v0174a_decor(&pool, admin.company_id).await;
    let draft = v0174a_invoice(&app, &admin.jwt, supplier, expense, "FF-B", false).await;
    let open = v0174a_invoice(&app, &admin.jwt, supplier, expense, "FF-V", true).await;
    let before = [
        v0174a_get(&app, &admin.jwt, &draft["id"]).await,
        v0174a_get(&app, &admin.jwt, &open["id"]).await,
    ];
    let backup = export_backup(&app, &admin.jwt).await;
    sqlx::query("DELETE FROM supplier_invoice_lines WHERE supplier_invoice_id = ?")
        .bind(draft["id"].as_i64().unwrap())
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let after = [
        v0174a_get(&app, &admin.jwt, &draft["id"]).await,
        v0174a_get(&app, &admin.jwt, &open["id"]).await,
    ];
    assert_eq!(after, before);
    assert_eq!(after[0]["status"], "draft");
    assert_eq!(after[0]["purchaseJournalEntryId"], Value::Null);
}

// ============================================================
// Story v0172-session (0.17.3, #876) — la restauration complète révoque
// toutes les sessions, et garde le réglage d'inactivité de la destination
// (AC-5, C-v0172s-23)
// ============================================================

/// Pose une ligne `refresh_tokens` (échéance future), éventuellement révoquée,
/// dont la colonne `token` porte `stored` tel quel.
async fn insert_refresh_row(pool: &MySqlPool, user_id: i64, revoked: Option<&str>, stored: &str) {
    let r = sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token, expires_at, revoked_at, revoked_reason) \
         VALUES (?, ?, ?, IF(? IS NULL, NULL, NOW(3)), ?)",
    )
    .bind(user_id)
    .bind(stored)
    .bind(Utc::now().naive_utc() + TimeDelta::hours(1))
    .bind(revoked)
    .bind(revoked)
    .execute(pool)
    .await
    .unwrap();
    assert_eq!(r.rows_affected(), 1);
}

/// Pose une ligne `refresh_tokens` (échéance future), éventuellement révoquée.
/// Depuis la 0.17.4 (#890), la ligne porte l'**empreinte** du jeton ; rend le
/// jeton clair (celui qu'un cookie présenterait).
async fn v0172s_refresh_row(pool: &MySqlPool, user_id: i64, revoked: Option<&str>) -> String {
    let token = uuid::Uuid::new_v4().to_string();
    insert_refresh_row(
        pool,
        user_id,
        revoked,
        &common::independent_refresh_digest(&token),
    )
    .await;
    token
}

async fn v0172s_set_idle(pool: &MySqlPool, minutes: i32) {
    sqlx::query(
        "INSERT INTO _kesh_installation_settings (id, session_idle_minutes, version) \
         VALUES (1, ?, 1) ON DUPLICATE KEY UPDATE session_idle_minutes = VALUES(session_idle_minutes)",
    )
    .bind(minutes)
    .execute(pool)
    .await
    .expect("table _kesh_installation_settings");
}

async fn v0172s_active_rows(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE revoked_at IS NULL")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn v0172s_full_import_revokes_every_session_and_keeps_idle_setting(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Sessions").await;
    let actif = v0172s_refresh_row(&pool, admin.user_id, None).await;
    let deconnecte = v0172s_refresh_row(&pool, admin.user_id, Some("logout")).await;
    v0172s_set_idle(&pool, 30).await;
    let backup = export_backup(&app, &admin.jwt).await;
    // Après l'export : une ligne active de la destination, et le réglage à 45.
    let destination = v0172s_refresh_row(&pool, admin.user_id, None).await;
    v0172s_set_idle(&pool, 45).await;

    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());

    assert_eq!(
        v0172s_active_rows(&pool).await,
        0,
        "plus aucune ligne active"
    );
    let motif = |t: String| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, Option<String>>(
                "SELECT revoked_reason FROM refresh_tokens WHERE token = ?",
            )
            .bind(common::independent_refresh_digest(&t))
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    assert_eq!(
        motif(actif.clone()).await.as_deref(),
        Some("password_change")
    );
    assert_eq!(
        motif(deconnecte).await.as_deref(),
        Some("logout"),
        "motif gardé"
    );
    let restante: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE token = ?")
        .bind(common::independent_refresh_digest(&destination))
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        restante, 0,
        "la table est remplacée par celle de la sauvegarde"
    );

    // Le cookie d'une ligne restaurée ne renouvelle plus rien.
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&serde_json::json!({ "refreshToken": actif }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401, "renouvellement d'une ligne restaurée");
    let resp = app
        .client
        .post(app.url("/api/v1/auth/activity"))
        .header(
            "Cookie",
            format!(
                "kesh_access_token={}; kesh_refresh_token={actif}",
                admin.jwt
            ),
        )
        .json(&serde_json::json!({ "idleMs": 0 }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401, "battement d'une ligne restaurée");

    let reglage: i32 = sqlx::query_scalar(
        "SELECT session_idle_minutes FROM _kesh_installation_settings WHERE id = 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        reglage, 45,
        "le réglage de la destination n'est pas restauré"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn v0172s_failed_import_after_revocation_point_keeps_sessions(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "SansAdmin").await;
    let backup = export_backup(&app, &admin.jwt).await;
    // L'archive ne porte plus aucun Administrateur : refus après la révocation.
    let (mut manifest, mut data) = unzip(&backup);
    let users_nd = String::from_utf8(data["users"].clone()).unwrap();
    assert!(users_nd.contains("\"Admin\""), "la source porte un Admin");
    let sans = users_nd.replace("\"Admin\"", "\"Comptable\"").into_bytes();
    manifest["tables"]["users"]["sha256"] = Value::from(sha256_hex(&sans));
    data.insert("users".into(), sans);
    let actif = v0172s_refresh_row(&pool, admin.user_id, None).await;
    assert_eq!(v0172s_active_rows(&pool).await, 1);

    let resp = post_import(&app, &admin.jwt, rezip(&manifest, &data)).await;
    assert!(
        !resp.status().is_success(),
        "import sans Admin refusé, rendu {}",
        resp.status()
    );
    assert_eq!(v0172s_active_rows(&pool).await, 1, "transaction annulée");
    let r: Option<String> =
        sqlx::query_scalar("SELECT revoked_reason FROM refresh_tokens WHERE token = ?")
            .bind(common::independent_refresh_digest(&actif))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(r, None, "la ligne de la destination reste active");
}

// ============================================================
// Story v0174-session-1 (0.17.4, #890) — la sauvegarde n'emporte que des
// empreintes ; une sauvegarde 0.17.3 (jetons clairs) s'importe sans y replanter
// un jeton clair (AC-5, AC-6, C-v0174s-6)
// ============================================================

/// Pose une ligne **forme 0.17.3** : un UUID v4 clair (échéance future),
/// éventuellement révoquée. Rend la valeur posée.
async fn v0174s_legacy_row(pool: &MySqlPool, user_id: i64, revoked: Option<&str>) -> String {
    let token = uuid::Uuid::new_v4().to_string();
    insert_refresh_row(pool, user_id, revoked, &token).await;
    token
}

/// Les lignes `token` du NDJSON de `refresh_tokens` d'une archive.
fn v0174s_archived_tokens(backup: &[u8]) -> Vec<String> {
    let (_, data) = unzip(backup);
    let nd = data
        .get("refresh_tokens")
        .expect("entrée data/refresh_tokens.ndjson");
    String::from_utf8(nd.clone())
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Value = serde_json::from_str(l).unwrap();
            v["token"].as_str().expect("colonne token").to_string()
        })
        .collect()
}

/// AC-5 (a) — une archive dont `refresh_tokens` porte des UUID clairs (forme
/// 0.17.3, actifs et révoqués) s'importe ; aucun jeton clair ne reste ; les
/// empreintes de l'archive sont présentes et toutes révoquées.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn v0174s_full_import_erases_legacy_clear_tokens(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Legacy").await;
    let clair_actif = v0174s_legacy_row(&pool, admin.user_id, None).await;
    let clair_revoque = v0174s_legacy_row(&pool, admin.user_id, Some("logout")).await;
    // Une ligne à empreinte (forme 0.17.4), active.
    let empreinte = common::independent_refresh_digest(&uuid::Uuid::new_v4().to_string());
    insert_refresh_row(&pool, admin.user_id, None, &empreinte).await;

    let backup = export_backup(&app, &admin.jwt).await;
    // D'abord : l'archive porte bien les lignes claires posées (validation P3,
    // P3-7 : sans quoi le cas resterait vert à vide).
    let archived = v0174s_archived_tokens(&backup);
    let claires = archived
        .iter()
        .filter(|t| **t == clair_actif || **t == clair_revoque)
        .count();
    assert_eq!(claires, 2, "l'archive porte les deux lignes claires");
    assert!(archived.contains(&empreinte), "et la ligne à empreinte");

    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());

    let claires_restantes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens WHERE SUBSTRING(token, 15, 1) <> '0'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(claires_restantes, 0, "aucun jeton clair après l'import");
    let (present, actives): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), CAST(COALESCE(SUM(revoked_at IS NULL), 0) AS SIGNED) \
         FROM refresh_tokens WHERE token = ?",
    )
    .bind(&empreinte)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(present, 1, "la ligne à empreinte de l'archive est présente");
    assert_eq!(actives, 0, "et révoquée");
}

/// AC-5 (c) — une ligne forme 0.17.3 de la destination survit à un import
/// refusé (la transaction annule aussi l'effacement). Vert avant correctif :
/// témoin du rollback.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn v0174s_failed_import_keeps_legacy_rows(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "SansAdminLegacy").await;
    let backup = export_backup(&app, &admin.jwt).await;
    let (mut manifest, mut data) = unzip(&backup);
    let users_nd = String::from_utf8(data["users"].clone()).unwrap();
    let sans = users_nd.replace("\"Admin\"", "\"Comptable\"").into_bytes();
    manifest["tables"]["users"]["sha256"] = Value::from(sha256_hex(&sans));
    data.insert("users".into(), sans);
    let clair = v0174s_legacy_row(&pool, admin.user_id, None).await;

    let resp = post_import(&app, &admin.jwt, rezip(&manifest, &data)).await;
    assert!(!resp.status().is_success(), "rendu {}", resp.status());
    let r: (i64, Option<String>) =
        sqlx::query_as("SELECT COUNT(*), MAX(revoked_reason) FROM refresh_tokens WHERE token = ?")
            .bind(&clair)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(r, (1, None), "la ligne forme 0.17.3 survit, active");
}

/// AC-6 — après une connexion, l'export `.keshbackup` ne contient pas la
/// valeur du cookie, et contient son empreinte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn v0174s_backup_carries_no_usable_token(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Cookie").await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&serde_json::json!({ "username": "Cookie_user", "password": "password123" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "connexion");
    let cookie = common::refresh_cookie(&resp);

    let backup = export_backup(&app, &admin.jwt).await;
    let (_, data) = unzip(&backup);
    let nd = String::from_utf8(data["refresh_tokens"].clone()).unwrap();
    assert!(
        !nd.contains(&cookie),
        "la sauvegarde ne porte pas la valeur du cookie"
    );
    assert!(
        v0174s_archived_tokens(&backup).contains(&common::independent_refresh_digest(&cookie)),
        "elle porte son empreinte"
    );
}

// ============================================================================
// Story 33-1a (#926) — AC20 : le numéro interne rejoué à l'import
// ============================================================================

const NUMERO_INTERNE_VERSION: i64 = 20261106000001;

/// Crée et valide une facture fournisseur par le vrai moteur.
async fn facture_numerotee(
    pool: &MySqlPool,
    biz: &Business,
    supplier: i64,
    date: (i32, u32, u32),
) -> kesh_db::repositories::supplier_invoices::SupplierInvoiceWithLines {
    use kesh_db::entities::{NewSupplierInvoice, NewSupplierInvoiceLine};
    use rust_decimal_macros::dec;
    kesh_db::repositories::supplier_invoices::create_validated(
        pool,
        NewSupplierInvoice {
            prices_include_vat: false,
            company_id: biz.ctx.company_id,
            contact_id: supplier,
            // Story 48-12a (#975) : un numéro par facture — la règle anti-doublon
            // refuse le même numéro du même fournisseur dans la même année.
            supplier_invoice_number: Some(format!("ABC-{}-{:02}-{:02}", date.0, date.1, date.2)),
            invoice_date: chrono::NaiveDate::from_ymd_opt(date.0, date.1, date.2).unwrap(),
            due_date: None,
            creditor_iban: None,
            creditor_qr_iban: None,
            payment_reference: None,
            expected_payment_amount: None,
            project_id: None,
            lines: vec![NewSupplierInvoiceLine {
                vat_code_id: None,
                vat_amount: None,
                declared_base_amount: None,
                description: "Achat".into(),
                quantity: dec!(1),
                unit_price: dec!(50),
                vat_rate: dec!(0),
                expense_account_id: biz.accounts["4000"],
            }],
        },
        Acteur::utilisateur(biz.ctx.user_id),
    )
    .await
    .expect("facture fournisseur")
}

/// Un fournisseur, et le compte créanciers aux réglages.
async fn pret_pour_les_achats(pool: &MySqlPool, biz: &Business) -> i64 {
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(biz.accounts["2000"])
    .bind(biz.ctx.company_id)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_supplier) \
         VALUES (?, 'Entreprise', 'Fournisseur 33-1a', TRUE) RETURNING id",
    )
    .bind(biz.ctx.company_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn numeros_internes(pool: &MySqlPool, company_id: i64) -> Vec<Option<String>> {
    sqlx::query_scalar(
        "SELECT internal_number FROM supplier_invoices WHERE company_id = ? ORDER BY id",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn compteur_de_la_societe(pool: &MySqlPool, company_id: i64) -> i64 {
    sqlx::query_scalar("SELECT supplier_invoice_next_number FROM fiscal_years WHERE company_id = ?")
        .bind(company_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn entree_numero_interne(pool: &MySqlPool) -> Value {
    backfill_report(pool)
        .await
        .into_iter()
        .find(|e| e["version"] == NUMERO_INTERNE_VERSION)
        .expect("le rapport porte la numérotation interne")
}

/// Une sauvegarde 0.17.4 — sans les trois colonnes — reçoit les numéros et les
/// compteurs de la migration, par la vraie route et le registre de production ; le
/// format revient au défaut ; la validation suivante prend le numéro d'après.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_0_17_4_backup_gives_the_numbers(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "NI").await;
    let c = biz.ctx.company_id;
    let supplier = pret_pour_les_achats(&pool, &biz).await;
    let seconde = facture_numerotee(&pool, &biz, supplier, (2026, 5, 1)).await;
    let premiere = facture_numerotee(&pool, &biz, supplier, (2026, 2, 1)).await;
    assert_eq!(
        seconde.invoice.internal_number.as_deref(),
        Some("FF-2020-001")
    );
    assert_eq!(
        premiere.invoice.internal_number.as_deref(),
        Some("FF-2020-002")
    );
    sqlx::query(
        "UPDATE company_invoice_settings SET supplier_internal_number_format = 'KF-{YEAR}-{SEQ}' \
         WHERE company_id = ?",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(&mut manifest, "supplier_invoices", "internal_number");
    strip_column(
        &mut manifest,
        "fiscal_years",
        "supplier_invoice_next_number",
    );
    strip_column(
        &mut manifest,
        "company_invoice_settings",
        "supplier_internal_number_format",
    );
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    // Numérotés par date, comme à la montée.
    assert_eq!(
        numeros_internes(&pool, c).await,
        vec![
            Some("FF-2020-002".to_string()),
            Some("FF-2020-001".to_string())
        ]
    );
    assert_eq!(compteur_de_la_societe(&pool, c).await, 3);
    let format: String = sqlx::query_scalar(
        "SELECT supplier_internal_number_format FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(format, "FF-{YEAR}-{SEQ:03}", "le format revient au défaut");
    let entree = entree_numero_interne(&pool).await;
    assert_eq!(entree["outcome"], "REPLAYED_SENTINELS_ABSENT", "{entree}");
    assert_eq!(
        entree["rows_affected"], 3,
        "deux factures, un exercice : {entree}"
    );

    let suivante = facture_numerotee(&pool, &biz, supplier, (2026, 6, 1)).await;
    assert_eq!(
        suivante.invoice.internal_number.as_deref(),
        Some("FF-2020-003")
    );
}

/// Une sauvegarde 0.17.5 garde les siens : le **dernier** numéro émis est supprimé,
/// si bien que le compteur (4) passe le plus grand numéro plus un (3) : seule la
/// restauration de la colonne le redonne, un recalcul depuis les numéros le perdrait.
/// L'entrée est sautée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_0_17_5_backup_keeps_the_numbers(pool: MySqlPool) {
    use kesh_db::repositories::supplier_invoices;
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "NJ").await;
    let c = biz.ctx.company_id;
    let u = biz.ctx.user_id;
    let supplier = pret_pour_les_achats(&pool, &biz).await;
    facture_numerotee(&pool, &biz, supplier, (2026, 2, 1)).await;
    facture_numerotee(&pool, &biz, supplier, (2026, 3, 1)).await;
    let perdue = facture_numerotee(&pool, &biz, supplier, (2026, 4, 1)).await;
    let brouillon = supplier_invoices::unvalidate(
        &pool,
        c,
        perdue.invoice.id,
        perdue.invoice.version,
        kesh_db::entities::Acteur::utilisateur(u),
    )
    .await
    .unwrap();
    supplier_invoices::delete_draft(&pool, c, brouillon.invoice.id, u)
        .await
        .unwrap();

    let attendus = vec![
        Some("FF-2020-001".to_string()),
        Some("FF-2020-002".to_string()),
    ];
    assert_eq!(numeros_internes(&pool, c).await, attendus);
    assert_eq!(compteur_de_la_societe(&pool, c).await, 4);

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    assert_eq!(numeros_internes(&pool, c).await, attendus);
    assert_eq!(compteur_de_la_societe(&pool, c).await, 4);
    let entree = entree_numero_interne(&pool).await;
    assert_eq!(entree["outcome"], "SKIPPED", "{entree}");
    assert_eq!(entree["rows_affected"], 0, "{entree}");

    let suivante = facture_numerotee(&pool, &biz, supplier, (2026, 6, 1)).await;
    assert_eq!(
        suivante.invoice.internal_number.as_deref(),
        Some("FF-2020-004"),
        "le numéro supprimé n'est pas repris"
    );
}

// ===========================================================================
// Story 34-11a1 (#972, AC-12) — un compte sans IBAN dans une sauvegarde
// ===========================================================================

/// Les comptes de la société, relus colonne par colonne (l'IBAN nul compris).
async fn sans_iban_comptes(
    pool: &MySqlPool,
    company_id: i64,
) -> Vec<(i64, String, Option<String>, String, Option<String>, bool)> {
    sqlx::query_as(
        "SELECT id, bank_name, iban, account_kind, card_last4, is_primary FROM bank_accounts \
         WHERE company_id = ? ORDER BY id",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Un compte bancaire principal et une carte de crédit forgée en base (aucune
/// route ne la crée avant la 34-11a2).
async fn sans_iban_decor(pool: &MySqlPool, company_id: i64) {
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary) \
         VALUES (?, 'Banque Exemple', 'CH9300762011623852957', TRUE)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, account_kind, iban, card_last4) \
         VALUES (?, 'Visa', 'credit_card', NULL, '1234')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
}

/// AC-12, premier volet (revue P1, A2) — un `.keshbackup` 0.17.6 qui porte une
/// carte sans IBAN se réimporte à l'identique : `iban` nul, `account_kind`,
/// `card_last4` ; la base modifiée entre l'export et l'import est remise à l'état
/// sauvegardé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_a_card_without_iban(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Carte").await;
    sans_iban_decor(&pool, admin.company_id).await;
    let avant = sans_iban_comptes(&pool, admin.company_id).await;
    assert_eq!(avant.len(), 2, "montage : un compte et une carte");
    assert!(
        avant
            .iter()
            .any(|c| c.2.is_none() && c.3 == "credit_card" && c.4.as_deref() == Some("1234"))
    );

    let backup = export_backup(&app, &admin.jwt).await;
    let (manifest, data) = unzip(&backup);
    assert_eq!(manifest["keshVersionMinRequired"], "0.17.6");
    let lignes = std::str::from_utf8(&data["bank_accounts"]).unwrap();
    assert!(
        lignes.contains("\"credit_card\"") && lignes.contains("\"1234\""),
        "la carte est exportée avec son type et ses quatre chiffres : {lignes}"
    );

    sqlx::query(
        "UPDATE bank_accounts SET card_last4 = '9999', bank_name = 'Modifiée' WHERE iban IS NULL",
    )
    .execute(&pool)
    .await
    .unwrap();
    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        sans_iban_comptes(&pool, admin.company_id).await,
        avant,
        "chaque compte relu à l'identique, la carte comprise"
    );
}

/// AC-12, troisième volet (revue P1, E4) — une sauvegarde de forme 0.17.5, sans
/// `account_kind` ni `card_last4`, s'importe dans la 0.17.6 : ses comptes
/// deviennent `bank`, sans quatre chiffres, l'IBAN intact (`DEFAULT` et `NULL`
/// de la colonne — la justification de l'exemption P7).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_0_17_5_backup_makes_every_account_a_bank_account(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Forme 0175").await;
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary) \
         VALUES (?, 'Banque Exemple', 'CH9300762011623852957', TRUE)",
    )
    .bind(admin.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let backup = export_backup(&app, &admin.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["keshVersion"] = Value::from("0.17.5");
    manifest["keshVersionMinRequired"] = Value::from("0.17.0");
    recrire_table(&mut manifest, &mut data, "bank_accounts", |o| {
        o.remove("account_kind");
        o.remove("card_last4");
    });
    strip_column(&mut manifest, "bank_accounts", "account_kind");
    strip_column(&mut manifest, "bank_accounts", "card_last4");
    let ancienne = rezip_tout(&manifest, &data, &fichiers);

    // La base porte une carte avant l'import : l'import la remplace.
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, account_kind, iban, card_last4) \
         VALUES (?, 'Visa', 'credit_card', NULL, '1234')",
    )
    .bind(admin.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let resp = post_import(&app, &admin.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let apres = sans_iban_comptes(&pool, admin.company_id).await;
    assert_eq!(apres.len(), 1, "{apres:?}");
    assert_eq!(apres[0].2.as_deref(), Some("CH9300762011623852957"));
    assert_eq!(apres[0].3, "bank");
    assert_eq!(apres[0].4, None);
}

// ---------------------------------------------------------------------------
// Story 37-1 (AC-6) — sauvegarde 0.17.6 (avant l'Epic 37) et aller-retour
// ---------------------------------------------------------------------------

/// `(multi_currency_enabled, fx_gain, fx_loss, fx_transit)` de la société.
async fn reglage_multi_devises(
    pool: &MySqlPool,
    company_id: i64,
) -> (bool, Option<i64>, Option<i64>, Option<i64>) {
    sqlx::query_as(
        "SELECT multi_currency_enabled, fx_gain_account_id, fx_loss_account_id, \
         fx_transit_account_id FROM companies WHERE id = ?",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// `(currency, fx_gain, fx_loss)` d'un compte.
async fn devise_du_compte(pool: &MySqlPool, id: i64) -> (Option<String>, Option<i64>, Option<i64>) {
    sqlx::query_as(
        "SELECT currency, fx_gain_account_id, fx_loss_account_id \
         FROM accounts WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// `(multi_currency, opening_rate_kind, closing_rate_kind)` des exercices de la
/// société, par identifiant.
async fn modes_des_exercices(pool: &MySqlPool, company_id: i64) -> Vec<(bool, String, String)> {
    sqlx::query_as(
        "SELECT multi_currency, opening_rate_kind, closing_rate_kind FROM fiscal_years \
         WHERE company_id = ? ORDER BY id",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Pose en SQL direct un réglage multi-devises complet (l'activation vient en
/// phase suivante) : société multi-devises et ses trois comptes, un compte en
/// USD à comptes propres, l'exercice multi-devises au genre d'ouverture `month`.
async fn poser_multi_devises(pool: &MySqlPool, biz: &Business) -> i64 {
    let c = biz.ctx.company_id;
    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = TRUE, fx_gain_account_id = ?, \
         fx_loss_account_id = ?, fx_transit_account_id = ? WHERE id = ?",
    )
    .bind(biz.accounts["3000"])
    .bind(biz.accounts["4000"])
    .bind(biz.accounts["1000"])
    .bind(c)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE accounts SET currency = 'USD', fx_gain_account_id = ?, fx_loss_account_id = ? \
         WHERE id = ?",
    )
    .bind(biz.accounts["3000"])
    .bind(biz.accounts["4000"])
    .bind(biz.accounts["1020"])
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE fiscal_years SET multi_currency = TRUE, opening_rate_kind = 'month' \
         WHERE company_id = ?",
    )
    .bind(c)
    .execute(pool)
    .await
    .unwrap();
    biz.accounts["1020"]
}

/// AC-6 — une sauvegarde **0.17.6** (simulée : export courant d'une société
/// mono-devise, colonnes de la liste close des absences admises retirées du
/// manifeste et des NDJSON, `keshVersion` 0.17.6) se réimporte : 200, réglage
/// et exercices à leur défaut (mono-devise, `day`), comptes sans devise — même
/// sur une base qui portait un réglage actif avant l'import.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_0_17_6_backup_takes_the_multi_currency_defaults(pool: MySqlPool) {
    use kesh_db::backup::{ABSENCES_ADMISES_EPIC_37, Absence};
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Forme 0176").await;
    let c = biz.ctx.company_id;
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["keshVersion"] = Value::from("0.17.6");
    manifest["keshVersionMinRequired"] = Value::from("0.17.6");
    let mut retirees = 0;
    // Les tables d'abord : une colonne d'une table absente (Story 81-1c :
    // `vat_codes.jurisdiction`, `vat_registrations.jurisdiction` et `scheme`)
    // part avec sa table.
    for entree in ABSENCES_ADMISES_EPIC_37 {
        if let Absence::Table(table) = entree.absence {
            manifest["tables"].as_object_mut().unwrap().remove(table);
            data.remove(table);
        }
    }
    for entree in ABSENCES_ADMISES_EPIC_37 {
        if let Absence::Colonne(table, colonne) = entree.absence {
            if !data.contains_key(table) {
                continue;
            }
            recrire_table(&mut manifest, &mut data, table, |o| {
                o.remove(colonne);
            });
            strip_column(&mut manifest, table, colonne);
            retirees += 1;
        }
    }
    assert_eq!(
        retirees, 44,
        "les dix colonnes de la 37-1, les trois de la 37-3a (lignes d'écriture), \
         `vat_rates.jurisdiction` de la 81-1c, les dix-sept des documents codés (85-2), \
         l'origine du PDF des factures (115-1), les quatre de la facture émise \
         ailleurs (115-3b), \
         la case d'autoliquidation des factures (85-6b1 ; la table des codes \
         n'existe pas dans cette sauvegarde), l'activité d'une ligne d'exportation \
         (86-3b), les cinq du lien des factures à un bail (80-5a) et \
         `companies.manages_leases` (80-6)"
    );
    let ancienne = rezip_tout(&manifest, &data, &fichiers);

    assert!(
        manifest["tables"].get("exchange_rates").is_none(),
        "Story 37-2 : la sauvegarde 0.17.6 ne porte pas la table des cours"
    );

    // La base porte un réglage actif avant l'import : l'import le remplace.
    let compte_usd = poser_multi_devises(&pool, &biz).await;
    // Story 37-2 (AC-7, R1) : un cours retenu avant l'import est effacé comme
    // toute donnée de la société remplacée ; la table reste vide.
    sqlx::query(
        "INSERT INTO exchange_rates (company_id, currency, kind, rate_date, rate, source) \
         VALUES (?, 'USD', 'month', '2026-01-01', 0.8800000000, 'manual')",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let cours: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM exchange_rates")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        cours, 0,
        "aucun cours retenu après l'import d'une sauvegarde 0.17.6"
    );

    assert_eq!(
        reglage_multi_devises(&pool, c).await,
        (false, None, None, None)
    );
    assert_eq!(
        devise_du_compte(&pool, compte_usd).await,
        (None, None, None)
    );
    let devises: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM accounts WHERE currency IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(devises, 0, "aucun compte en devise");
    // Story 37-3a (AC-1) : les lignes d'écriture réimportées sont en CHF.
    let lignes_en_devise: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE amount_currency IS NOT NULL \
         OR exchange_rate IS NOT NULL OR rate_source IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(lignes_en_devise, 0, "lignes aux trois colonnes NULL");
    let modes = modes_des_exercices(&pool, c).await;
    assert!(!modes.is_empty());
    assert!(
        modes
            .iter()
            .all(|m| *m == (false, "day".to_string(), "day".to_string())),
        "{modes:?}"
    );
}

/// Story 70-1a — sème deux articles à `created_at` explicite et ancien, avec leur
/// historique : `Loyer import` (une entrée, du jour de création) et `Service
/// import` (deux entrées, la seconde future). Rend leurs identifiants.
async fn articles_avec_historique(pool: &MySqlPool, company_id: i64) -> (i64, i64) {
    let mut ids = Vec::new();
    for (name, prix, created_at) in [
        ("Loyer import", "1200.0000", "2026-03-15 23:59:30"),
        ("Service import", "95.0000", "2026-05-02 10:00:00"),
    ] {
        ids.push(
            sqlx::query(
                "INSERT INTO products (company_id, name, unit_price, vat_rate, created_at) \
                 VALUES (?, ?, ?, 8.10, ?)",
            )
            .bind(company_id)
            .bind(name)
            .bind(prix)
            .bind(created_at)
            .execute(pool)
            .await
            .unwrap()
            .last_insert_id() as i64,
        );
    }
    for (id, jour, prix) in [
        (ids[0], "2026-03-15", "1200.0000"),
        (ids[1], "2026-05-02", "90.5000"),
        (ids[1], "2099-01-01", "95.0000"),
    ] {
        sqlx::query(
            "INSERT INTO product_prices (product_id, valid_from, unit_price) VALUES (?, ?, ?)",
        )
        .bind(id)
        .bind(jour)
        .bind(prix)
        .execute(pool)
        .await
        .unwrap();
    }
    (ids[0], ids[1])
}

/// L'historique d'un article et son type, après import : `(type, [(jour, prix)])`.
async fn historique_importe(pool: &MySqlPool, name: &str) -> (String, Vec<(String, String)>) {
    let (id, product_type): (i64, String) =
        sqlx::query_as("SELECT id, product_type FROM products WHERE name = ?")
            .bind(name)
            .fetch_one(pool)
            .await
            .unwrap();
    let entrees = sqlx::query_as(
        "SELECT DATE_FORMAT(valid_from, '%Y-%m-%d'), CAST(unit_price AS CHAR) \
         FROM product_prices WHERE product_id = ? ORDER BY valid_from",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap();
    (product_type, entrees)
}

/// Story 70-1a (#1832, AC-5, mutation M7) — **une sauvegarde de la v0.22.0 reste
/// importable** : sans la table `product_prices` ni la colonne
/// `products.product_type`, elle s'importe, et chaque article y reçoit le type
/// `other` et **exactement une** entrée, à son prix, datée de son `created_at`
/// (rejeu de classe A). Le manifeste « colonne présente, table absente » (celui
/// du test d'import 0.17.6) s'importe de même. Une sauvegarde complète, avec
/// un historique de deux entrées, s'importe sans entrée de plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_product_prices_gives_each_product_one_price(
    pool: MySqlPool,
) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Forme 0220").await;
    let c = biz.ctx.company_id;
    articles_avec_historique(&pool, c).await;
    sqlx::query("UPDATE products SET product_type = 'rent' WHERE company_id = ?")
        .bind(c)
        .execute(&pool)
        .await
        .unwrap();
    let backup = export_backup(&app, &biz.ctx.jwt).await;

    // (1) La forme 0.22.0 : ni la table, ni la colonne.
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["keshVersion"] = Value::from("0.22.0");
    manifest["tables"]
        .as_object_mut()
        .unwrap()
        .remove("product_prices")
        .expect("product_prices au manifeste");
    data.remove("product_prices");
    recrire_table(&mut manifest, &mut data, "products", |o| {
        o.remove("product_type");
    });
    strip_column(&mut manifest, "products", "product_type");
    let resp = post_import(&app, &biz.ctx.jwt, rezip_tout(&manifest, &data, &fichiers)).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        historique_importe(&pool, "Loyer import").await,
        (
            "other".to_string(),
            vec![("2026-03-15".to_string(), "1200.0000".to_string())]
        ),
        "sauvegarde 0.22.0 : type `other`, une entrée au prix, datée du created_at"
    );
    assert_eq!(
        historique_importe(&pool, "Service import").await,
        (
            "other".to_string(),
            vec![("2026-05-02".to_string(), "95.0000".to_string())]
        ),
        "sauvegarde 0.22.0 : le prix repris est celui de la colonne (le miroir)"
    );

    // (2) Colonne présente, table absente (le manifeste du test 0.17.6).
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["tables"]
        .as_object_mut()
        .unwrap()
        .remove("product_prices")
        .unwrap();
    data.remove("product_prices");
    let resp = post_import(&app, &biz.ctx.jwt, rezip_tout(&manifest, &data, &fichiers)).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let (product_type, entrees) = historique_importe(&pool, "Service import").await;
    assert_eq!(product_type, "rent", "la colonne présente est restaurée");
    assert_eq!(
        entrees,
        vec![("2026-05-02".to_string(), "95.0000".to_string())],
        "colonne sans table : chaque article reçoit UNE entrée"
    );

    // (3) La sauvegarde complète : l'historique de deux entrées revient tel quel.
    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        historique_importe(&pool, "Service import").await.1,
        vec![
            ("2026-05-02".to_string(), "90.5000".to_string()),
            ("2099-01-01".to_string(), "95.0000".to_string()),
        ],
        "sauvegarde complète : aucune entrée de plus"
    );
    let report = backfill_report(&pool).await;
    let entree = report
        .iter()
        .find(|e| e["version"] == 20261224000001_i64)
        .expect("l'entrée de la 70-1a au rapport");
    assert_eq!(entree["outcome"], "REPLAYED_UNCONDITIONAL");
    assert_eq!(entree["rows_affected"], 0);
}

/// AC-6 — la liste close ne tolère **que** ses entrées : une table **hors
/// liste** retirée d'une sauvegarde 0.17.6 reste refusée (400, le refus
/// d'origine tient), et rien n'est importé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_0_17_6_backup_without_a_listed_table_is_refused(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Forme 0176 sans table").await;
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["keshVersion"] = Value::from("0.17.6");
    manifest["keshVersionMinRequired"] = Value::from("0.17.6");
    assert!(!kesh_db::backup::table_absente_admise("projects"));
    manifest["tables"]
        .as_object_mut()
        .unwrap()
        .remove("projects")
        .expect("projects au manifeste");
    data.remove("projects");
    let resp = post_import(&app, &biz.ctx.jwt, rezip_tout(&manifest, &data, &fichiers)).await;
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVALID_BACKUP_STRUCTURE", "{body}");
    let imports: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'admin.full_import'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(imports, 0, "aucune entrée admin.full_import");
}

/// AC-6 — **aller-retour** d'une sauvegarde 37-1 : réglage multi-devises et
/// ses trois comptes, devise et comptes propres d'un compte, mode et genres des
/// exercices reviennent tels qu'exportés (le `.keshbackup` lit ses colonnes à
/// `information_schema` : aucune énumération à la main).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_multi_currency_setting(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Aller-retour 37-1").await;
    let c = biz.ctx.company_id;
    let compte_usd = poser_multi_devises(&pool, &biz).await;
    let reglage = reglage_multi_devises(&pool, c).await;
    let devise = devise_du_compte(&pool, compte_usd).await;
    let modes = modes_des_exercices(&pool, c).await;
    assert!(reglage.0 && devise.0.is_some(), "montage : réglage posé");
    let backup = export_backup(&app, &biz.ctx.jwt).await;

    // Entre l'export et l'import, tout revient au défaut.
    sqlx::query(
        "UPDATE accounts SET currency = NULL, fx_gain_account_id = NULL, \
         fx_loss_account_id = NULL WHERE company_id = ?",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = FALSE, fx_gain_account_id = NULL, \
         fx_loss_account_id = NULL, fx_transit_account_id = NULL WHERE id = ?",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE fiscal_years SET multi_currency = FALSE, opening_rate_kind = 'day' \
         WHERE company_id = ?",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();

    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(reglage_multi_devises(&pool, c).await, reglage);
    assert_eq!(devise_du_compte(&pool, compte_usd).await, devise);
    assert_eq!(modes_des_exercices(&pool, c).await, modes);
}

/// Story 37-3a (AC-8) — **aller-retour** d'une ligne d'écriture en devise :
/// montant à 4 décimales et cours à 10 reviennent identiques (export générique
/// par `information_schema`, restauration sous `chk_jel_fx_*`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_a_foreign_currency_line(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Aller-retour 37-3a").await;
    let c = biz.ctx.company_id;
    let compte_usd = poser_multi_devises(&pool, &biz).await;
    let fy: i64 = sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ? LIMIT 1")
        .bind(c)
        .fetch_one(&pool)
        .await
        .unwrap();
    let entry_id: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 9001, \
         (SELECT start_date FROM fiscal_years WHERE id = ?), 'OD', 'Ligne USD') RETURNING id",
    )
    .bind(c)
    .bind(fy)
    .bind(fy)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         amount_currency, exchange_rate, rate_source) VALUES \
         (?, ?, 1, 12.34, 0, 1234.5678, 0.0099956789, 'manual'), \
         (?, ?, 2, 0, 12.34, NULL, NULL, NULL)",
    )
    .bind(entry_id)
    .bind(compte_usd)
    .bind(entry_id)
    .bind(biz.accounts["3000"])
    .execute(&pool)
    .await
    .unwrap();
    let lire = || async {
        sqlx::query_scalar::<_, String>(
            "SELECT CONCAT_WS('|', account_id, debit, credit, IFNULL(amount_currency, '-'), \
             IFNULL(exchange_rate, '-'), IFNULL(rate_source, '-')) \
             FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
        )
        .bind(entry_id)
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    let avant = lire().await;
    assert!(
        avant[0].contains("1234.5678|0.0099956789|manual"),
        "{avant:?}"
    );
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    sqlx::query("DELETE FROM journal_entry_lines WHERE entry_id = ?")
        .bind(entry_id)
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(lire().await, avant, "ligne en devise identique");
}

/// Story 37-3a (AC-4, cas (h)) — **restauration** sur une installation sans
/// valeur publiée (table système vide) : une ligne `afc` au cours restauré se
/// crée sans aucune récupération, et le `PUT` du seul libellé d'une écriture
/// `afc` restaurée passe (revue de code P1 : test exigé par la fiche, absent).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_then_afc_line_at_the_restored_rate(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Restauration afc 37-3a").await;
    let c = biz.ctx.company_id;
    let compte_usd = poser_multi_devises(&pool, &biz).await;
    let debut: chrono::NaiveDate =
        sqlx::query_scalar("SELECT start_date FROM fiscal_years WHERE company_id = ? LIMIT 1")
            .bind(c)
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query(
        "INSERT INTO exchange_rates (company_id, currency, kind, rate_date, rate, source) \
         VALUES (?, 'USD', 'month', DATE_FORMAT(?, '%Y-%m-01'), 0.91193, 'afc')",
    )
    .bind(c)
    .bind(debut)
    .execute(&pool)
    .await
    .unwrap();
    let corps = |description: &str| {
        json!({
            "entryDate": debut.to_string(),
            "journal": "OD",
            "description": description,
            "lines": [
                { "accountId": compte_usd, "debit": "1125.83", "credit": "0",
                  "foreign": { "amount": "1234.56", "rate": "0.91193", "rateSource": "afc" } },
                { "accountId": biz.accounts["3000"], "debit": "0", "credit": "1125.83" },
            ],
        })
    };
    let poster = |body: Value| {
        app.client
            .post(app.url("/api/v1/journal-entries"))
            .header("Authorization", format!("Bearer {}", biz.ctx.jwt))
            .json(&body)
            .send()
    };
    let r = poster(corps("Avant la sauvegarde")).await.unwrap();
    assert_eq!(r.status(), 201, "{}", r.text().await.unwrap());
    let avant: Value = r.json().await.unwrap();
    let id = avant["id"].as_i64().unwrap();

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let publiees: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _kesh_fetched_exchange_rates")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        publiees, 0,
        "aucune valeur publiée : installation sans récupération"
    );

    // Création d'une ligne `afc` au cours restauré.
    let r = poster(corps("Après la restauration")).await.unwrap();
    assert_eq!(r.status(), 201, "{}", r.text().await.unwrap());
    let cree: Value = r.json().await.unwrap();
    assert_eq!(cree["lines"][0]["foreign"]["rateSource"], "afc", "{cree}");

    // `PUT` du seul libellé de l'écriture `afc` restaurée.
    let mut body = corps("Libellé modifié");
    body["version"] = avant["version"].clone();
    let r = app
        .client
        .put(app.url(&format!("/api/v1/journal-entries/{id}")))
        .header("Authorization", format!("Bearer {}", biz.ctx.jwt))
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200, "{}", r.text().await.unwrap());
    let modifiee: Value = r.json().await.unwrap();
    assert_eq!(modifiee["description"], "Libellé modifié", "{modifiee}");
    assert_eq!(
        modifiee["lines"][0]["foreign"]["rateSource"], "afc",
        "{modifiee}"
    );
}

/// Les lignes `exchange_rates` de la base, toutes colonnes, en texte, par id.
async fn cours_retenus(pool: &MySqlPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT CONCAT_WS('|', id, company_id, currency, kind, rate_date, rate, source, version, \
             IFNULL(acknowledged_rate, '-'), IFNULL(acknowledged_at, '-'), \
             IFNULL(updated_by, '-'), created_at, updated_at) \
         FROM exchange_rates ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Story 37-2 (AC-7) — **aller-retour** des cours retenus : une ligne `afc`
/// copiée par Kesh (`updated_by` `NULL`, acquittée) et une ligne `manual`
/// (version 3), à 10 décimales, reviennent identiques, toutes colonnes ; après
/// l'import, sur des tables système vides (aucune valeur publiée),
/// `GET /exchange-rates/lookup` rend 200 sans aucun appel sortant — ni valeur
/// publiée, ni état de récupération écrits.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_company_exchange_rates(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Aller-retour 37-2").await;
    let c = biz.ctx.company_id;
    poser_multi_devises(&pool, &biz).await;
    sqlx::query(
        "INSERT INTO exchange_rates (company_id, currency, kind, rate_date, rate, source, \
             version, acknowledged_rate, acknowledged_at, updated_by) VALUES \
         (?, 'USD', 'month', '2026-01-01', 0.8812345678, 'afc', 1, 0.8900000000, \
             '2026-02-01 10:00:00.123', NULL), \
         (?, 'EUR', 'day', '2026-03-31', 0.9512345678, 'manual', 3, NULL, NULL, ?)",
    )
    .bind(c)
    .bind(c)
    .bind(biz.ctx.user_id)
    .execute(&pool)
    .await
    .unwrap();
    let avant = cours_retenus(&pool).await;
    assert_eq!(avant.len(), 2, "montage : deux cours retenus");
    let backup = export_backup(&app, &biz.ctx.jwt).await;

    sqlx::query("DELETE FROM exchange_rates")
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        cours_retenus(&pool).await,
        avant,
        "cours retenus identiques"
    );

    let r = app
        .client
        .get(app.url("/api/v1/exchange-rates/lookup?currency=USD&date=2026-01-15&kind=month"))
        .header("Authorization", format!("Bearer {}", biz.ctx.jwt))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let b: Value = r.json().await.unwrap();
    assert_eq!(b["source"], "afc", "{b}");
    assert_eq!(b["effectiveRate"], "0.8812345678", "{b}");
    assert_eq!(b["publishedRate"], Value::Null, "{b}");
    for table in ["_kesh_fetched_exchange_rates", "_kesh_exchange_rate_fetch"] {
        let n: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(n, 0, "{table} : aucun appel sortant, rien d'écrit");
    }
}

/// Les codes TVA et leurs équivalences de la base, toutes colonnes, en texte.
async fn codes_tva(pool: &MySqlPool) -> Vec<String> {
    let mut v: Vec<String> = sqlx::query_scalar(
        "SELECT CONCAT_WS('|', id, company_id, code, label, kind, IFNULL(form_box, '-'), \
             IFNULL(rate_category, '-'), valid_effective, valid_net_tax_rate, valid_flat_rate, \
             deductible_pct, active, version, created_at, updated_at, jurisdiction) \
         FROM vat_codes ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let eq: Vec<String> = sqlx::query_scalar(
        "SELECT CONCAT_WS('|', 'eq', id, code_id, method, equivalent_code_id) \
         FROM vat_code_equivalences ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    v.extend(eq);
    v
}

/// Story tva1-1a (AC-13) — **aller-retour** des codes TVA : le jeu suisse, un
/// code modifié (part déductible, désactivé) et une équivalence reviennent
/// identiques, toutes colonnes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_vat_codes(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Aller-retour tva1-1a").await;
    let c = biz.ctx.company_id;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_codes::install_swiss_set_in_tx(&mut tx, c)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    sqlx::query(
        "UPDATE vat_codes SET deductible_pct = 75.50, active = FALSE, version = 2 \
         WHERE company_id = ? AND code = 'IPI'",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO vat_code_equivalences (code_id, method, equivalent_code_id) \
         SELECT s.id, 'net_tax_rate', t.id FROM vat_codes s, vat_codes t \
         WHERE s.company_id = ? AND t.company_id = s.company_id \
           AND s.code = 'TVA' AND t.code = 'EXPORT'",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    // Story 81-1c (AC-15) : un code, un taux et une inscription d'une autre
    // juridiction (fixture) font l'aller-retour avec leur juridiction.
    sqlx::query(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, rate_category, \
         valid_effective) VALUES (?, 'DE', 'DEVENTE', 'Vente DE', 'sale', 'normal', TRUE)",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Normal DE', 19.00, '2020-01-01')",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO vat_registrations (company_id, jurisdiction, scheme, registered_from, \
         vat_number) VALUES (?, 'DE', 'oss_union', '2025-01-01', 'DE123456789')",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    let juridictions = |pool: MySqlPool| async move {
        sqlx::query_scalar::<_, String>(
            "SELECT CONCAT_WS('|', 'r', jurisdiction, category, rate) FROM vat_rates \
             UNION ALL SELECT CONCAT_WS('|', 'i', jurisdiction, scheme, vat_number) \
             FROM vat_registrations ORDER BY 1",
        )
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    let jur_avant = juridictions(pool.clone()).await;
    assert!(
        jur_avant.iter().any(|l| l == "i|DE|oss_union|DE123456789"),
        "{jur_avant:?}"
    );
    assert!(
        jur_avant.iter().any(|l| l == "r|DE|normal|19.00"),
        "{jur_avant:?}"
    );
    let avant = codes_tva(&pool).await;
    assert_eq!(
        avant.len(),
        33,
        "montage : trente et un codes du jeu, un code DE et une équivalence"
    );
    let backup = export_backup(&app, &biz.ctx.jwt).await;

    sqlx::query("DELETE FROM vat_code_equivalences")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM vat_codes")
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(codes_tva(&pool).await, avant, "codes TVA identiques");
    assert_eq!(
        juridictions(pool.clone()).await,
        jur_avant,
        "taux et inscriptions identiques, juridiction et régime compris"
    );
}

/// Story 81-1c (AC-15) — une sauvegarde **antérieure** à la migration
/// `20261205000002` (simulée : les quatre colonnes de juridiction et de régime
/// retirées du manifeste et des données) se réimporte : 200, colonnes à leur
/// défaut (`CH`, `domestic`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_the_jurisdiction_columns(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Sans juridiction 81-1c").await;
    let c = biz.ctx.company_id;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_codes::install_swiss_set_in_tx(&mut tx, c)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    sqlx::query(
        "INSERT INTO vat_registrations (company_id, registered_from, vat_number) \
         VALUES (?, '2024-01-01', 'CHE109322551')",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    for (table, colonnes) in [
        ("vat_codes", &["jurisdiction"][..]),
        ("vat_rates", &["jurisdiction"][..]),
        ("vat_registrations", &["jurisdiction", "scheme"][..]),
    ] {
        recrire_table(&mut manifest, &mut data, table, |o| {
            for col in colonnes {
                assert!(o.remove(*col).is_some(), "montage : {table}.{col}");
            }
        });
        for col in colonnes {
            strip_column(&mut manifest, table, col);
        }
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let codes: Vec<String> = sqlx::query_scalar("SELECT DISTINCT jurisdiction FROM vat_codes")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(codes, ["CH"]);
    let n_codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_codes")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n_codes, 31);
    let taux: Vec<String> = sqlx::query_scalar("SELECT DISTINCT jurisdiction FROM vat_rates")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(taux, ["CH"]);
    let inscriptions: Vec<(String, String)> =
        sqlx::query_as("SELECT jurisdiction, scheme FROM vat_registrations")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(inscriptions, [("CH".to_string(), "domestic".to_string())]);
}

/// Story tva1-1a (AC-13, C-1-7) — une sauvegarde **antérieure**, sans les deux
/// tables des codes TVA (simulée : retirées du manifeste et des données), se
/// réimporte : 200, tables vides, même si la base portait des codes avant
/// l'import.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_vat_codes_leaves_them_empty(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Sans codes tva1-1a").await;
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    for table in ["vat_codes", "vat_code_equivalences"] {
        assert!(manifest["tables"].get(table).is_some(), "montage : {table}");
        manifest["tables"].as_object_mut().unwrap().remove(table);
        data.remove(table);
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);

    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_codes::install_swiss_set_in_tx(&mut tx, biz.ctx.company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert!(
        codes_tva(&pool).await.is_empty(),
        "aucun code après l'import"
    );
}

/// Les lignes d'une table, colonne par colonne (sauf `exclues`), en texte
/// (`∅` pour `NULL`), triées par `id`.
async fn lignes_en_texte(pool: &MySqlPool, table: &str, exclues: &[&str]) -> Vec<String> {
    let colonnes: Vec<String> = sqlx::query_scalar(
        "SELECT COLUMN_NAME FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? ORDER BY ORDINAL_POSITION",
    )
    .bind(table)
    .fetch_all(pool)
    .await
    .unwrap();
    let expr: Vec<String> = colonnes
        .iter()
        .filter(|c| !exclues.contains(&c.as_str()))
        .map(|c| format!("COALESCE(CAST(`{c}` AS CHAR), '∅')"))
        .collect();
    assert!(!expr.is_empty(), "table {table} sans colonne");
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT CONCAT_WS('|', {}) FROM `{table}` ORDER BY id",
        expr.join(", ")
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Story 84-1 (AC-9.4 a) — **aller-retour** des décomptes de TVA : une version
/// remplacée (rouverte, motif), sa correction déposée avec empreinte, un
/// brouillon d'une autre période, une concordance déposée, leurs lignes (dont
/// une sans chiffre) et une pièce, **avec son fichier** : tout revient
/// identique, colonne par colonne (`current_slot`, générée, hors liste), et le
/// fichier de la pièce est restauré.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_vat_returns(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup_dir = pieces::dossier();
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), backup_dir.path())).await;
    let ctx = seed_admin(&pool, "Aller-retour 84-1").await;
    let (c, u) = (ctx.company_id, ctx.user_id);
    let inserer = |sql: String| {
        let pool = pool.clone();
        async move {
            sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
                .execute(&pool)
                .await
                .unwrap()
                .last_insert_id() as i64
        }
    };
    let entete = "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, \
         kind, revision, status, method, periodicity, consideration, figures, rounding_5ct, \
         xml_sha256, filed_at, filed_by, supersedes_id, reopened_at, reopened_by, reopen_reason, \
         created_at, created_by) VALUES ";
    let ancienne = inserer(format!(
        "{entete}({c}, 2026, 1, '2026-01-01', '2026-03-31', 'initial', 1, 'superseded', \
         'effective', 'quarterly', 'agreed', '{{\"format\":1,\"x\":\"12.3400\"}}', FALSE, NULL, \
         '2026-04-10 10:00:00.123', {u}, NULL, '2026-05-01 09:00:00.456', {u}, \
         'Erreur de saisie', '2026-04-01 08:00:00', {u})"
    ))
    .await;
    let correction = inserer(format!(
        "{entete}({c}, 2026, 1, '2026-01-01', '2026-03-31', 'correction', 2, 'filed', \
         'effective', 'quarterly', 'agreed', '{{\"format\":1}}', TRUE, '{}', \
         '2026-05-10 10:00:00', {u}, {ancienne}, NULL, NULL, NULL, '2026-05-02 08:00:00', {u})",
        "ab".repeat(32)
    ))
    .await;
    inserer(format!(
        "{entete}({c}, 2026, 2, '2026-04-01', '2026-06-30', 'initial', 1, 'draft', \
         'effective', 'quarterly', 'agreed', '{{}}', FALSE, NULL, NULL, NULL, NULL, NULL, NULL, \
         NULL, '2026-07-01 08:00:00', {u})"
    ))
    .await;
    inserer(format!(
        "{entete}({c}, 2026, 0, '2026-01-01', '2026-12-31', 'annual', 1, 'filed', \
         'effective', 'quarterly', 'agreed', '{{}}', FALSE, NULL, '2027-02-01 10:00:00', {u}, \
         NULL, NULL, NULL, NULL, '2027-01-15 08:00:00', {u})"
    ))
    .await;
    for (vr, form_box, rate, amount, base) in [
        (ancienne, "302", "8.10", "0", "-1000"),
        (ancienne, "NULL", "NULL", "0", "0"),
        (correction, "302", "8.10", "-81", "0"),
    ] {
        inserer(format!(
            "INSERT INTO vat_return_lines (vat_return_id, company_id, journal_entry_id, \
             journal_entry_line_id, entry_number, entry_date, account_id, account_number, \
             vat_code_id, vat_code, rate_category, vat_role, line_amount, form_box, rate, amount, \
             base_amount) VALUES ({vr}, {c}, 11, 111, 7, '2026-02-10', 5, '3200', 3, 'V81', \
             'normal', 'base', -1000.0001, {form_box}, {rate}, {amount}, {base})"
        ))
        .await;
    }
    let contenu = b"%PDF-1.4\n% confirmation de depot fictive 84-1\n%%EOF\n".to_vec();
    let h = sha256_hex(&contenu);
    let chemin = format!("{h}.pdf");
    std::fs::write(docs.path().join(&chemin), &contenu).unwrap();
    inserer(format!(
        "INSERT INTO vat_return_documents (vat_return_id, company_id, kind, storage_path, \
         original_filename, mime_type, size_bytes, sha256, uploaded_at, uploaded_by) \
         VALUES ({correction}, {c}, 'portal_pdf', '{chemin}', 'confirmation.pdf', \
         'application/pdf', {}, '{h}', '2026-05-10 10:05:00', {u})",
        contenu.len()
    ))
    .await;
    let tables = ["vat_returns", "vat_return_lines", "vat_return_documents"];
    let mut avant = Vec::new();
    for t in tables {
        avant.push(lignes_en_texte(&pool, t, &["current_slot"]).await);
    }
    assert_eq!(
        avant.iter().map(Vec::len).collect::<Vec<_>>(),
        vec![4, 3, 1],
        "montage"
    );
    let sauvegarde = export_backup(&app, &ctx.jwt).await;

    for t in ["vat_return_documents", "vat_return_lines"] {
        sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM {t}")))
            .execute(&pool)
            .await
            .unwrap();
    }
    sqlx::query("UPDATE vat_returns SET supersedes_id = NULL")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM vat_returns")
        .execute(&pool)
        .await
        .unwrap();
    std::fs::remove_file(docs.path().join(&chemin)).unwrap();
    let resp = post_import(&app, &ctx.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["filesMissing"], 0, "{body}");
    for (t, a) in tables.iter().zip(&avant) {
        assert_eq!(
            &lignes_en_texte(&pool, t, &["current_slot"]).await,
            a,
            "{t} identique après l'import"
        );
    }
    let restaure = std::fs::read(docs.path().join(&chemin)).expect("pièce restaurée");
    assert_eq!(sha256_hex(&restaure), h);
}

/// Story 84-1 (AC-9.4 b) — une sauvegarde **antérieure** à la migration
/// `20261211000001`, sans les trois tables des décomptes (simulée : retirées
/// du manifeste et des données), se réimporte : 200, trois tables vides, même
/// si la base en portait avant l'import.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_vat_returns_leaves_them_empty(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "Sans décomptes 84-1").await;
    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    for table in ["vat_returns", "vat_return_lines", "vat_return_documents"] {
        assert!(manifest["tables"].get(table).is_some(), "montage : {table}");
        manifest["tables"].as_object_mut().unwrap().remove(table);
        data.remove(table);
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);

    let vr = sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, filed_at, \
         filed_by, created_by) VALUES (?, 2026, 1, '2026-01-01', '2026-03-31', 'initial', 1, \
         'filed', 'effective', 'quarterly', 'agreed', '{}', FALSE, '2026-04-10 10:00:00', ?, ?)",
    )
    .bind(ctx.company_id)
    .bind(ctx.user_id)
    .bind(ctx.user_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query(
        "INSERT INTO vat_return_lines (vat_return_id, company_id, journal_entry_id, \
         journal_entry_line_id, entry_number, entry_date, account_id, account_number, \
         vat_code_id, vat_code, vat_role, line_amount, amount, base_amount) \
         VALUES (?, ?, 1, 1, 1, '2026-02-01', 1, '3200', 1, 'V', 'base', 1, 0, 0)",
    )
    .bind(vr)
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let resp = post_import(&app, &ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let n: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM vat_returns) + (SELECT COUNT(*) FROM vat_return_lines) \
         + (SELECT COUNT(*) FROM vat_return_documents)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0, "aucun décompte après l'import");
}

/// Story 86-1a (AC-14.3) — **aller-retour** des activités TVA : deux activités,
/// trois taux nets et un code d'activité, posés par les dépôts, reviennent
/// identiques colonne par colonne après l'import (clés étrangères respectées :
/// ordre inverse de l'inventaire).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_vat_activities(pool: MySqlPool) {
    use kesh_core::accounting::vat_codes::{MethodSet, VatCodeKind, VatMethod};
    use kesh_db::entities::{VatActivityFields, VatCodeFields, VatNetRateFields};
    use kesh_db::repositories::{bank_accounts, vat_activities, vat_codes, vat_net_rates};
    use rust_decimal::Decimal;

    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "Aller-retour 86-1a").await;
    let c = ctx.company_id;
    let mut tx = pool.begin().await.unwrap();
    bank_accounts::acquire_company_sentinel_lock(&mut tx, c)
        .await
        .unwrap();
    let mut ids = Vec::new();
    for (numero, actif) in [("12345", true), ("T0005", false)] {
        let a = vat_activities::create_in_tx(
            &mut tx,
            c,
            &VatActivityFields {
                activity_number: numero.into(),
                label: format!("Activité {numero}"),
                active: actif,
            },
        )
        .await
        .unwrap();
        ids.push(a.id);
    }
    for (a, an, m, r, propre, reference) in [
        (
            ids[0],
            2025,
            VatMethod::NetTaxRate,
            Decimal::new(620, 2),
            true,
            Some("AFC-1"),
        ),
        (
            ids[0],
            2026,
            VatMethod::FlatRate,
            Decimal::new(21, 1),
            false,
            None,
        ),
        (
            ids[1],
            2025,
            VatMethod::NetTaxRate,
            Decimal::new(300, 2),
            true,
            None,
        ),
    ] {
        vat_net_rates::upsert_in_tx(
            &mut tx,
            c,
            a,
            an,
            &VatNetRateFields {
                method: m,
                rate: r,
                own_rate: propre,
                granted_on: chrono::NaiveDate::from_ymd_opt(2025, 1, 15),
                afc_reference: reference.map(str::to_string),
            },
            None,
        )
        .await
        .unwrap();
    }
    vat_codes::create_in_tx(
        &mut tx,
        c,
        &VatCodeFields {
            code: "TD".into(),
            label: "Vente TDFN".into(),
            kind: VatCodeKind::Sale,
            form_box: None,
            rate_category: Some("normal".into()),
            methods: MethodSet {
                effective: false,
                net_tax_rate: true,
                flat_rate: false,
            },
            deductible_pct: Decimal::ONE_HUNDRED,
            active: true,
            reverse_charge: false,
            activity_id: Some(ids[0]),
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    let tables = ["vat_activities", "vat_net_rates", "vat_codes"];
    let mut avant = Vec::new();
    for t in tables {
        avant.push(lignes_en_texte(&pool, t, &[]).await);
    }
    assert_eq!((avant[0].len(), avant[1].len()), (2, 3), "montage");
    assert!(
        avant[2]
            .iter()
            .any(|l| l.ends_with(&format!("|{}", ids[0]))),
        "montage : un code porte l'activité ({:?})",
        avant[2]
    );
    let sauvegarde = export_backup(&app, &ctx.jwt).await;
    let resp = post_import(&app, &ctx.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    for (t, a) in tables.iter().zip(&avant) {
        assert_eq!(
            &lignes_en_texte(&pool, t, &[]).await,
            a,
            "{t} identique après l'import"
        );
    }
}

/// Story 86-1a (AC-14.2) — une sauvegarde **antérieure** à la migration
/// `20261218000001`, sans les deux tables des activités ni la colonne
/// `vat_codes.activity_id` (simulée : retirées du manifeste et des données), se
/// réimporte : 200, tables vides, codes sans activité — même si la base en
/// portait avant l'import.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_vat_activities_leaves_them_empty(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "Sans activités 86-1a").await;
    let c = ctx.company_id;
    sqlx::query(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, 'V', 'Vente', 'sale', 'normal', TRUE)",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    for table in ["vat_activities", "vat_net_rates"] {
        assert!(manifest["tables"].get(table).is_some(), "montage : {table}");
        manifest["tables"].as_object_mut().unwrap().remove(table);
        data.remove(table);
    }
    recrire_table(&mut manifest, &mut data, "vat_codes", |o| {
        assert!(
            o.remove("activity_id").is_some(),
            "montage : vat_codes.activity_id"
        );
    });
    strip_column(&mut manifest, "vat_codes", "activity_id");
    let ancienne = rezip_tout(&manifest, &data, &fichiers);

    // La base porte une activité, un taux et un code rattaché avant l'import.
    let a = sqlx::query(
        "INSERT INTO vat_activities (company_id, activity_number, label) VALUES (?, '12345', 'x')",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query(
        "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate) \
         VALUES (?, ?, 2025, 'net_tax_rate', 6.2)",
    )
    .bind(c)
    .bind(a)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE vat_codes SET activity_id = ?")
        .bind(a)
        .execute(&pool)
        .await
        .unwrap();

    let resp = post_import(&app, &ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let n: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM vat_activities) + (SELECT COUNT(*) FROM vat_net_rates)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0, "aucune activité ni aucun taux après l'import");
    let codes = valeurs_colonne(&pool, "vat_codes", "activity_id").await;
    assert!(!codes.is_empty(), "import : vat_codes porte une ligne");
    assert!(
        codes.iter().all(|v| v == "<NULL>"),
        "codes sans activité : {codes:?}"
    );
}

/// Story 86-3b (AC-9) — pose, en SQL, une activité et une écriture dont la ligne
/// `base` d'un code de vente porte cette activité ; rend l'activité.
async fn poser_une_exportation_rattachee(pool: &MySqlPool, biz: &Business) -> i64 {
    let c = biz.ctx.company_id;
    let activite: i64 = sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '12345', 'Activité') RETURNING id",
    )
    .bind(c)
    .fetch_one(pool)
    .await
    .unwrap();
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective) \
         VALUES (?, 'EXP', 'Exportation', 'sale', 220, TRUE) RETURNING id",
    )
    .bind(c)
    .fetch_one(pool)
    .await
    .unwrap();
    let fy: i64 = sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ? LIMIT 1")
        .bind(c)
        .fetch_one(pool)
        .await
        .unwrap();
    let entry: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 9101, '2026-03-02', 'OD', 'Exportation') \
         RETURNING id",
    )
    .bind(c)
    .bind(fy)
    .fetch_one(pool)
    .await
    .unwrap();
    for (ordre, compte, debit, credit, base) in [
        (1, biz.accounts["1100"], "100.00", "0", false),
        (2, biz.accounts["3200"], "0", "100.00", true),
    ] {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
             vat_code_id, vat_role, vat_group, vat_activity_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(entry)
        .bind(compte)
        .bind(ordre)
        .bind(debit)
        .bind(credit)
        .bind(base.then_some(code))
        .bind(base.then_some("base"))
        .bind(base.then_some(1i16))
        .bind(base.then_some(activite))
        .execute(pool)
        .await
        .unwrap();
    }
    activite
}

/// Story 86-3b (AC-9) — l'aller-retour d'une sauvegarde neuve garde l'activité
/// d'une ligne d'exportation ; une sauvegarde **antérieure** à la migration
/// `20261218000002` (simulée : colonne retirée du manifeste et des données) se
/// réimporte, ses lignes non ventilées (`NULL`), grâce à l'absence admise.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_keeps_the_activity_of_an_export_line_and_takes_an_older_backup(
    pool: MySqlPool,
) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Exportation 86-3b").await;
    let activite = poser_une_exportation_rattachee(&pool, &biz).await;
    let avant = valeurs_colonne(&pool, "journal_entry_lines", "vat_activity_id").await;
    assert!(
        avant.contains(&activite.to_string()),
        "montage : une ligne porte l'activité ({avant:?})"
    );
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let resp = post_import(&app, &biz.ctx.jwt, backup.clone()).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        valeurs_colonne(&pool, "journal_entry_lines", "vat_activity_id").await,
        avant,
        "relu à l'identique"
    );

    // Sauvegarde antérieure : la colonne retirée ; l'absence admise la rend
    // importable.
    assert!(
        kesh_db::backup::ABSENCES_ADMISES_EPIC_37
            .iter()
            .any(|e| matches!(
                e.absence,
                kesh_db::backup::Absence::Colonne("journal_entry_lines", "vat_activity_id")
            )),
        "journal_entry_lines.vat_activity_id figure aux absences admises"
    );
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    recrire_table(&mut manifest, &mut data, "journal_entry_lines", |o| {
        assert!(
            o.remove("vat_activity_id").is_some(),
            "montage : journal_entry_lines.vat_activity_id"
        );
    });
    strip_column(&mut manifest, "journal_entry_lines", "vat_activity_id");
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let apres = valeurs_colonne(&pool, "journal_entry_lines", "vat_activity_id").await;
    assert!(!apres.is_empty(), "les lignes sont importées");
    assert!(
        apres.iter().all(|v| v == "<NULL>"),
        "lignes non ventilées : {apres:?}"
    );
}

/// Nombre de pièces jointes aux écritures en base.
async fn nombre_de_pieces(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entry_documents")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Une pièce fictive : ligne en base et fichier dans `docs`. `ecriture` à `None`
/// donne une pièce à rattacher, avec son contexte.
async fn piece_jointe(
    pool: &MySqlPool,
    ctx: &Ctx,
    docs: &Path,
    ecriture: Option<i64>,
    contenu: &[u8],
    ext: &str,
) -> String {
    let h = sha256_hex(contenu);
    let chemin = format!("{h}.{ext}");
    std::fs::write(docs.join(&chemin), contenu).unwrap();
    let ancienne = ecriture.is_none();
    sqlx::query(
        "INSERT INTO journal_entry_documents (company_id, journal_entry_id, storage_path, \
         original_filename, size_bytes, sha256, uploaded_at, uploaded_by, former_entry_number, \
         former_entry_date, former_entry_description) \
         VALUES (?, ?, ?, ?, ?, ?, '2026-03-11 08:00:00.123', ?, ?, ?, ?)",
    )
    .bind(ctx.company_id)
    .bind(ecriture)
    .bind(&chemin)
    .bind(format!("pièce fictive.{ext}"))
    .bind(contenu.len() as i64)
    .bind(&h)
    .bind(ctx.user_id)
    .bind(ancienne.then_some(12_i64))
    .bind(ancienne.then_some("2026-02-28"))
    .bind(ancienne.then_some("Écriture disparue"))
    .execute(pool)
    .await
    .unwrap();
    chemin
}

/// Une écriture fictive d'une société de test, avec son exercice.
async fn ecriture_fictive(pool: &MySqlPool, company_id: i64) -> i64 {
    let fy = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice 2026', '2026-01-01', '2026-12-31', 'Open')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 1, '2026-03-10', 'OD', 'Écriture fictive')",
    )
    .bind(company_id)
    .bind(fy)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Story 41-3 (AC4) — **aller-retour** des pièces jointes aux écritures : une
/// pièce jointe en `.pdf` et une à rattacher en `.bin`. Les lignes et les deux
/// fichiers retirés avant l'import, tout revient, à l'octet près. Tue M7
/// (l'entrée de `FILE_REFERENCES` retirée : les fichiers ne partiraient pas).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_entry_documents(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup_dir = pieces::dossier();
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), backup_dir.path())).await;
    let ctx = seed_admin(&pool, "Aller-retour 41-3").await;
    let entry = ecriture_fictive(&pool, ctx.company_id).await;
    let pdf = b"%PDF-1.4\n% recu fictif 41-3\n%%EOF\n".to_vec();
    let bin = vec![0u8, 1, 2, 0xff, 0xfe, b'k'];
    let fichiers = [
        (
            piece_jointe(&pool, &ctx, docs.path(), Some(entry), &pdf, "pdf").await,
            pdf,
        ),
        (
            piece_jointe(&pool, &ctx, docs.path(), None, &bin, "bin").await,
            bin,
        ),
    ];
    let avant = lignes_en_texte(&pool, "journal_entry_documents", &[]).await;
    assert_eq!(avant.len(), 2, "montage");
    let sauvegarde = export_backup(&app, &ctx.jwt).await;
    let (manifest, _, _) = ouvrir_tout(&sauvegarde);
    assert_eq!(manifest["formatVersion"], 2);

    sqlx::query("DELETE FROM journal_entry_documents")
        .execute(&pool)
        .await
        .unwrap();
    for (chemin, _) in &fichiers {
        std::fs::remove_file(docs.path().join(chemin)).unwrap();
    }
    let resp = post_import(&app, &ctx.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["filesRestored"], 2, "{body}");
    assert_eq!(body["filesMissing"], 0, "{body}");
    assert_eq!(
        lignes_en_texte(&pool, "journal_entry_documents", &[]).await,
        avant
    );
    for (chemin, contenu) in &fichiers {
        assert_eq!(
            &std::fs::read(docs.path().join(chemin)).expect("pièce restaurée"),
            contenu,
            "{chemin}"
        );
    }
}

/// Story 41-3 (AC5) — une sauvegarde **antérieure** à la migration
/// `20261225000001`, sans la table (simulée : retirée du manifeste et des
/// données), se réimporte : 200, table vide, alors que la base portait une pièce.
/// Tue M8 (l'inscription à `ABSENCES_ADMISES_EPIC_37` retirée : 400).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_entry_documents_leaves_them_empty(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup_dir = pieces::dossier();
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), backup_dir.path())).await;
    let ctx = seed_admin(&pool, "Sans pièces 41-3").await;
    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    let table = "journal_entry_documents";
    assert!(manifest["tables"].get(table).is_some(), "montage : {table}");
    manifest["tables"].as_object_mut().unwrap().remove(table);
    data.remove(table);
    let ancienne = rezip_tout(&manifest, &data, &fichiers);

    let entry = ecriture_fictive(&pool, ctx.company_id).await;
    piece_jointe(&pool, &ctx, docs.path(), Some(entry), b"recu fictif", "pdf").await;
    assert_eq!(nombre_de_pieces(&pool).await, 1, "montage");
    let resp = post_import(&app, &ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        nombre_de_pieces(&pool).await,
        0,
        "aucune pièce après l'import"
    );
}

/// Story tva4b-1 (AC-3) — une sauvegarde **antérieure** à la migration
/// `20261215000001` (simulée : `vat_returns` sans `payment_entry_id`, sans la
/// table `vat_return_settlement_cancellations`) se réimporte : 200, les
/// décomptes avec `payment_entry_id` à `NULL`, l'historique vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_settlement_history_leaves_it_empty(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "Sans historique tva4b-1").await;
    sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, filed_at, \
         filed_by, created_by) VALUES (?, 2026, 1, '2026-01-01', '2026-03-31', 'initial', 1, \
         'filed', 'effective', 'quarterly', 'agreed', '{}', FALSE, '2026-04-10 10:00:00', ?, ?)",
    )
    .bind(ctx.company_id)
    .bind(ctx.user_id)
    .bind(ctx.user_id)
    .execute(&pool)
    .await
    .unwrap();
    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    let table = "vat_return_settlement_cancellations";
    assert!(manifest["tables"].get(table).is_some(), "montage : {table}");
    manifest["tables"].as_object_mut().unwrap().remove(table);
    data.remove(table);
    recrire_table(&mut manifest, &mut data, "vat_returns", |o| {
        o.remove("payment_entry_id");
    });
    strip_column(&mut manifest, "vat_returns", "payment_entry_id");
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let (decomptes, payes, annulations): (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM vat_returns), \
         (SELECT COUNT(*) FROM vat_returns WHERE payment_entry_id IS NOT NULL), \
         (SELECT COUNT(*) FROM vat_return_settlement_cancellations)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((decomptes, payes, annulations), (1, 0, 0));
}

/// Story tva4b-1 (test 26) — **aller-retour** d'un décompte comptabilisé, puis
/// annulé, puis comptabilisé de nouveau : `settlement_entry_id` et la ligne
/// d'historique reviennent intacts, et la propriété de l'écriture de décompte
/// est rétablie (`document_owners` la rend au décompte). Montage brut : état
/// imité d'un cycle comptabiliser / annuler / comptabiliser.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_settlement_and_its_history(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "Aller-retour tva4b-1").await;
    let (c, u) = (ctx.company_id, ctx.user_id);
    let fy = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date) \
         VALUES (?, 'Exercice 2026', '2026-01-01', '2026-12-31')",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let compte = |numero: &'static str, typ: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query(
                "INSERT INTO accounts (company_id, number, name, account_type) \
                 VALUES (?, ?, 'Compte fictif', ?)",
            )
            .bind(c)
            .bind(numero)
            .bind(typ)
            .execute(&pool)
            .await
            .unwrap()
            .last_insert_id() as i64
        }
    };
    let tva = compte("2200", "Liability").await;
    let decompte = compte("2201", "Liability").await;
    let ecriture = |numero: i64, reverses: Option<i64>, (d, cr): (i64, i64)| {
        let pool = pool.clone();
        async move {
            let e = sqlx::query(
                "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, \
                 entry_date, journal, description, reverses_entry_id) \
                 VALUES (?, ?, ?, '2026-03-31', 'OD', 'Décompte TVA fictif', ?)",
            )
            .bind(c)
            .bind(fy)
            .bind(numero)
            .bind(reverses)
            .execute(&pool)
            .await
            .unwrap()
            .last_insert_id() as i64;
            for (n, (a, deb, cre)) in [(d, "81.00", "0"), (cr, "0", "81.00")]
                .into_iter()
                .enumerate()
            {
                sqlx::query(
                    "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, \
                     credit) VALUES (?, ?, ?, ?, ?)",
                )
                .bind(e)
                .bind(a)
                .bind(n as i32 + 1)
                .bind(deb)
                .bind(cre)
                .execute(&pool)
                .await
                .unwrap();
            }
            e
        }
    };
    let annulee = ecriture(1, None, (tva, decompte)).await;
    let inverse = ecriture(2, Some(annulee), (decompte, tva)).await;
    let passee = ecriture(3, None, (tva, decompte)).await;
    let vr = sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, filed_at, \
         filed_by, created_by, settlement_entry_id) VALUES (?, 2026, 1, '2026-01-01', \
         '2026-03-31', 'initial', 1, 'filed', 'effective', 'quarterly', 'agreed', '{}', FALSE, \
         '2026-04-10 10:00:00', ?, ?, ?)",
    )
    .bind(c)
    .bind(u)
    .bind(u)
    .bind(passee)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO vat_return_settlement_cancellations (company_id, vat_return_id, \
         journal_entry_id, reversal_entry_id, cancelled_at, cancelled_by) \
         VALUES (?, ?, ?, ?, '2026-04-20 09:00:00.123', ?)",
    )
    .bind(c)
    .bind(vr)
    .bind(annulee)
    .bind(inverse)
    .bind(u)
    .execute(&pool)
    .await
    .unwrap();
    type Historique = Vec<(i64, i64, i64, chrono::NaiveDateTime, i64)>;
    let lire = || {
        let pool = pool.clone();
        async move {
            let s: Option<i64> =
                sqlx::query_scalar("SELECT settlement_entry_id FROM vat_returns WHERE id = ?")
                    .bind(vr)
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            let h: Historique = sqlx::query_as(
                "SELECT vat_return_id, journal_entry_id, reversal_entry_id, cancelled_at, \
                 cancelled_by FROM vat_return_settlement_cancellations ORDER BY id",
            )
            .fetch_all(&pool)
            .await
            .unwrap();
            (s, h)
        }
    };
    let avant = lire().await;
    assert_eq!(avant.0, Some(passee));
    assert_eq!(avant.1.len(), 1);

    let backup = export_backup(&app, &ctx.jwt).await;
    let resp = post_import(&app, &ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(lire().await, avant, "décompte et historique intacts");
    let mut conn = pool.acquire().await.unwrap();
    let owners = kesh_db::repositories::journal_entries::document_owners(&mut conn, c, &[passee])
        .await
        .unwrap();
    assert_eq!(
        owners[&passee][0].kind,
        kesh_db::repositories::journal_entries::DocumentKind::VatReturn,
        "propriété rétablie"
    );
}

/// Story 85-2 — les dix-sept colonnes des documents codés : (table, colonne,
/// valeur posée avant l'export, défaut attendu après l'import d'une
/// sauvegarde qui ne les porte pas). Valeurs lues en texte (`CAST AS CHAR`).
const COLONNES_DOCUMENTS_CODES: &[(&str, &str, &str, &str)] = &[
    ("products", "vat_code_id", "CODE", "<NULL>"),
    ("products", "price_type", "gross", "net"),
    ("invoice_lines", "vat_code_id", "CODE", "<NULL>"),
    ("invoice_lines", "price_type", "gross", "net"),
    ("credit_note_lines", "vat_code_id", "CODE", "<NULL>"),
    ("credit_note_lines", "price_type", "gross", "net"),
    ("invoices", "vat_rounding", "per_rate", "per_line"),
    ("invoices", "supply_country", "DE", "<NULL>"),
    ("invoices", "customer_vat_number", "DE123456789", "<NULL>"),
    ("credit_notes", "vat_rounding", "per_rate", "per_line"),
    ("supplier_invoices", "prices_include_vat", "1", "0"),
    ("supplier_invoice_lines", "vat_code_id", "CODE", "<NULL>"),
    ("supplier_invoice_lines", "vat_amount", "8.1000", "<NULL>"),
    (
        "supplier_invoice_lines",
        "declared_base_amount",
        "100.0000",
        "<NULL>",
    ),
    ("contacts", "vat_number", "DE123456789", "<NULL>"),
    (
        "company_invoice_settings",
        "default_product_price_type",
        "gross",
        "net",
    ),
    ("company_invoice_settings", "price_display", "gross", "net"),
];

/// Les valeurs d'une colonne, en texte, pour la société (toutes les lignes).
async fn valeurs_colonne(pool: &MySqlPool, table: &str, colonne: &str) -> Vec<String> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT COALESCE(CAST(`{colonne}` AS CHAR), '<NULL>') FROM {table}"
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Story 85-2 (AC-7, `import_sauvegarde_sans_colonnes_tva_documents`) — une
/// sauvegarde de la version précédente (simulée : les dix-sept colonnes
/// retirées du manifeste et des données) se réimporte : 200, chaque colonne à
/// son défaut (`net`, `per_line`, 0, NULL), sur chaque ligne. Et l'aller-retour
/// d'une sauvegarde qui les porte rend les valeurs posées (export générique,
/// colonnes lues à `information_schema`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_sauvegarde_sans_colonnes_tva_documents(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Documents codés 85-2").await;
    let c = biz.ctx.company_id;
    let facture = validated_invoice(&pool, &biz).await;
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, 'V85', 'Libellé', 'sale', 'normal', TRUE) RETURNING id",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    // Un article, un avoir (sur une facture annulée posée en SQL brut), une
    // facture fournisseur : une ligne au moins dans chacune des neuf tables.
    sqlx::query(
        "INSERT INTO products (company_id, name, unit_price, vat_rate) \
         VALUES (?, 'Conseil', 150.00, 8.10)",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    let ecriture: i64 = sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(facture)
        .fetch_one(&pool)
        .await
        .unwrap();
    let annulee = sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, status, date, total_amount) \
         VALUES (?, ?, 'cancelled', '2026-03-10', 100.00)",
    )
    .bind(c)
    .bind(biz.contact_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id();
    let avoir = sqlx::query(
        "INSERT INTO credit_notes (company_id, contact_id, invoice_id, credit_note_number, \
         status, date, total_amount, journal_entry_id) \
         VALUES (?, ?, ?, 'AV-2026-001', 'issued', '2026-03-15', 100.00, ?)",
    )
    .bind(c)
    .bind(biz.contact_id)
    .bind(annulee)
    .bind(ecriture)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query(
        "INSERT INTO credit_note_lines (credit_note_id, position, description, quantity, \
         unit_price, vat_rate, line_total) VALUES (?, 0, 'Conseil', 1, 100.00, 8.10, 100.00)",
    )
    .bind(avoir)
    .execute(&pool)
    .await
    .unwrap();
    let fournisseur = sqlx::query(
        "INSERT INTO supplier_invoices (company_id, contact_id, status, invoice_date, \
         total_amount) VALUES (?, ?, 'draft', '2026-03-05', 108.10)",
    )
    .bind(c)
    .bind(biz.contact_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query(
        "INSERT INTO supplier_invoice_lines (supplier_invoice_id, position, description, \
         quantity, unit_price, vat_rate, line_total, expense_account_id) \
         VALUES (?, 0, 'Fournitures', 1, 100.00, 8.10, 100.00, ?)",
    )
    .bind(fournisseur)
    .bind(biz.accounts["4000"])
    .execute(&pool)
    .await
    .unwrap();
    // Les valeurs non par défaut, sur chaque ligne (les lignes chiffrées
    // seulement pour le code : un commentaire n'en porte pas).
    for (table, colonne, valeur, _) in COLONNES_DOCUMENTS_CODES {
        let valeur = if *valeur == "CODE" {
            code.to_string()
        } else {
            format!("'{valeur}'")
        };
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE {table} SET {colonne} = {valeur}"
        )))
        .execute(&pool)
        .await
        .unwrap_or_else(|e| panic!("montage : {table}.{colonne} : {e}"));
    }
    let attendu = |valeur: &str| {
        if valeur == "CODE" {
            code.to_string()
        } else {
            valeur.to_string()
        }
    };
    for (table, colonne, valeur, _) in COLONNES_DOCUMENTS_CODES {
        let lues = valeurs_colonne(&pool, table, colonne).await;
        assert!(!lues.is_empty(), "montage : {table} porte une ligne");
        assert!(
            lues.iter().all(|v| *v == attendu(valeur)),
            "montage : {table}.{colonne} = {lues:?}"
        );
    }
    let backup = export_backup(&app, &biz.ctx.jwt).await;

    // Aller-retour : la sauvegarde qui porte les colonnes les rend.
    let resp = post_import(&app, &biz.ctx.jwt, backup.clone()).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    for (table, colonne, valeur, _) in COLONNES_DOCUMENTS_CODES {
        let lues = valeurs_colonne(&pool, table, colonne).await;
        assert!(!lues.is_empty(), "aller-retour : {table} porte une ligne");
        assert!(
            lues.iter().all(|v| *v == attendu(valeur)),
            "aller-retour : {table}.{colonne} = {lues:?}"
        );
    }

    // La sauvegarde de la version précédente : sans les dix-sept colonnes.
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    for (table, colonne, _, _) in COLONNES_DOCUMENTS_CODES {
        recrire_table(&mut manifest, &mut data, table, |o| {
            assert!(o.remove(*colonne).is_some(), "montage : {table}.{colonne}");
        });
        strip_column(&mut manifest, table, colonne);
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    for (table, colonne, _, defaut) in COLONNES_DOCUMENTS_CODES {
        let lues = valeurs_colonne(&pool, table, colonne).await;
        assert!(!lues.is_empty(), "import : {table} porte une ligne");
        assert!(
            lues.iter().all(|v| v == defaut),
            "import : {table}.{colonne} prend son défaut {defaut}, reçu {lues:?}"
        );
    }
    assert_eq!(COLONNES_DOCUMENTS_CODES.len(), 17);
}

/// Story 85-6b1 (AC-3) — les deux colonnes de l'autoliquidation : une sauvegarde qui les
/// porte les rend telles quelles (facture validée cochée, code à l'attribut) ; une
/// sauvegarde de la version précédente (simulée : colonnes retirées du manifeste et des
/// données) se réimporte, l'attribut à `FALSE` (0) et la case à `NULL`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_sauvegarde_sans_colonnes_autoliquidation(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Autoliquidation 85-6b1").await;
    let c = biz.ctx.company_id;
    let facture = validated_invoice(&pool, &biz).await;
    sqlx::query(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective, \
         reverse_charge) VALUES (?, 'UE', 'Libellé', 'sale', 221, TRUE, TRUE)",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE invoices SET reverse_charge = TRUE WHERE id = ?")
        .bind(facture)
        .execute(&pool)
        .await
        .unwrap();
    let colonnes: [(&str, &str, &str, &str); 2] = [
        ("vat_codes", "reverse_charge", "1", "0"),
        ("invoices", "reverse_charge", "1", "<NULL>"),
    ];
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let resp = post_import(&app, &biz.ctx.jwt, backup.clone()).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    for (table, colonne, valeur, _) in colonnes {
        let lues = valeurs_colonne(&pool, table, colonne).await;
        assert!(
            lues.iter().any(|v| v == valeur),
            "aller-retour : {table}.{colonne} = {lues:?}"
        );
    }
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    for (table, colonne, _, _) in colonnes {
        recrire_table(&mut manifest, &mut data, table, |o| {
            assert!(o.remove(colonne).is_some(), "montage : {table}.{colonne}");
        });
        strip_column(&mut manifest, table, colonne);
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    for (table, colonne, _, defaut) in colonnes {
        let lues = valeurs_colonne(&pool, table, colonne).await;
        assert!(!lues.is_empty(), "import : {table} porte une ligne");
        assert!(
            lues.iter().all(|v| v == defaut),
            "import : {table}.{colonne} prend son défaut {defaut}, reçu {lues:?}"
        );
    }
}

/// Story 115-1 (#1609) — un PDF d'origine fait l'aller-retour : la ligne et le
/// fichier retirés avant l'import, l'origine et les octets reviennent. Une
/// sauvegarde de la version précédente (simulée : sans la colonne) se réimporte,
/// toutes ses factures à l'origine `kesh`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_sauvegarde_avec_et_sans_origine_du_pdf(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup_dir = pieces::dossier();
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), backup_dir.path())).await;
    let biz = seed_business(&pool, "PDF d'origine 115-1").await;
    let id = validated_invoice(&pool, &biz).await;
    let original = b"%PDF-1.4\n% facture fictive 115-1\n%%EOF\n";
    let chemin = format!("{}.pdf", sha256_hex(original));
    let fichier = docs.path().join(&chemin);
    std::fs::write(&fichier, original).unwrap();
    let mut tx = pool.begin().await.unwrap();
    invoices::set_original_pdf_in_tx(
        &mut tx,
        biz.ctx.company_id,
        id,
        &invoices::FrozenPdf {
            storage_path: chemin.clone(),
            sha256: sha256_hex(original),
            language: "FR".into(),
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let origines = || valeurs_colonne(&pool, "invoices", "pdf_origin");
    assert_eq!(origines().await, ["external"], "montage");
    let backup = export_backup(&app, &biz.ctx.jwt).await;

    sqlx::query(
        "UPDATE invoices SET pdf_origin = 'kesh', pdf_storage_path = NULL, pdf_sha256 = NULL, \
         pdf_frozen_at = NULL, pdf_language = NULL",
    )
    .execute(&pool)
    .await
    .unwrap();
    std::fs::remove_file(&fichier).unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, backup.clone()).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(origines().await, ["external"]);
    assert_eq!(
        valeurs_colonne(&pool, "invoices", "pdf_storage_path").await,
        [chemin]
    );
    assert_eq!(std::fs::read(&fichier).unwrap(), original);

    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    recrire_table(&mut manifest, &mut data, "invoices", |o| {
        assert!(o.remove("pdf_origin").is_some(), "montage");
    });
    strip_column(&mut manifest, "invoices", "pdf_origin");
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(origines().await, ["kesh"]);
}

/// Story 115-3b (#1609) — les quatre colonnes d'une facture émise ailleurs font
/// l'aller-retour ; une sauvegarde de la version précédente (simulée : sans elles) se
/// réimporte, toutes à `NULL`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_sauvegarde_avec_et_sans_original_externe(pool: MySqlPool) {
    const COLONNES: [(&str, &str); 4] = [
        ("external_total", "108.1000"),
        ("external_vat_total", "8.1000"),
        ("external_payment_reference", "RF18539007547034"),
        (
            "external_request_sha256",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ),
    ];
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Facture émise ailleurs 115-3b").await;
    let id = validated_invoice(&pool, &biz).await;
    let sets: Vec<String> = COLONNES
        .iter()
        .map(|(c, v)| format!("{c} = '{v}'"))
        .collect();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE invoices SET pdf_origin = 'external', {} WHERE id = ?",
        sets.join(", ")
    )))
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let resp = post_import(&app, &biz.ctx.jwt, backup.clone()).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    for (colonne, valeur) in COLONNES {
        let lues = valeurs_colonne(&pool, "invoices", colonne).await;
        assert_eq!(lues, [valeur], "aller-retour : {colonne}");
    }

    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    recrire_table(&mut manifest, &mut data, "invoices", |o| {
        for (colonne, _) in COLONNES {
            assert!(o.remove(colonne).is_some(), "montage : {colonne}");
        }
    });
    for (colonne, _) in COLONNES {
        strip_column(&mut manifest, "invoices", colonne);
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    for (colonne, _) in COLONNES {
        let lues = valeurs_colonne(&pool, "invoices", colonne).await;
        assert_eq!(lues, ["<NULL>"], "import : {colonne}");
    }
}

/// Story 115-1, amendement P-1 — un PDF remplacé suit la sauvegarde : la pièce et
/// son fichier disparus, l'import les rend, et elle se télécharge.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_rend_le_pdf_remplace_d_une_facture(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup_dir = pieces::dossier();
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), backup_dir.path())).await;
    let biz = seed_business(&pool, "PDF remplacé 115-1").await;
    let id = validated_invoice(&pool, &biz).await;
    let ancien = b"%PDF-1.4\n% facture fictive 115-1\n%%EOF\n".to_vec();
    let mut piece = 0;
    for octets in [
        ancien.clone(),
        b"%PDF-1.4\n% le bon fichier\n%%EOF\n".to_vec(),
    ] {
        let part = reqwest::multipart::Part::bytes(octets).file_name("facture.pdf");
        let resp = app
            .client
            .put(app.url(&format!("/api/v1/invoices/{id}/original-pdf?replace=true")))
            .bearer_auth(&biz.ctx.jwt)
            .multipart(reqwest::multipart::Form::new().part("file", part))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
        let b: Value = resp.json().await.unwrap();
        piece = b["replacedDocumentId"].as_i64().unwrap_or(0);
    }
    assert!(piece > 0, "montage : une pièce");
    let backup = export_backup(&app, &biz.ctx.jwt).await;

    sqlx::query("DELETE FROM journal_entry_documents")
        .execute(&pool)
        .await
        .unwrap();
    std::fs::remove_file(docs.path().join(format!("{}.pdf", sha256_hex(&ancien)))).unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let resp = app
        .client
        .get(app.url(&format!("/api/v1/journal-entry-documents/{piece}")))
        .bearer_auth(&biz.ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(resp.bytes().await.unwrap().to_vec(), ancien);
}

/// Story tva1-3 (AC-14) — une sauvegarde **antérieure**, sans les deux tables
/// des réglages TVA (simulée : retirées du manifeste et des données), se
/// réimporte : 200, tables vides — la société est non assujettie — même si la
/// base portait des réglages avant l'import.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_vat_settings_leaves_them_empty(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Sans réglages tva1-3").await;
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    for table in ["vat_registrations", "vat_years"] {
        assert!(manifest["tables"].get(table).is_some(), "montage : {table}");
        manifest["tables"].as_object_mut().unwrap().remove(table);
        data.remove(table);
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);

    sqlx::query(
        "INSERT INTO vat_registrations (company_id, registered_from, vat_number) \
         VALUES (?, '2024-01-01', 'CHE109322551')",
    )
    .bind(biz.ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
         VALUES (?, 2024, 'effective', 'quarterly', 'agreed')",
    )
    .bind(biz.ctx.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let n: i64 = sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM vat_registrations) + (SELECT COUNT(*) FROM vat_years)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0, "aucun réglage TVA après l'import");
}

/// Revue P2 (E2) — un `.keshbackup` retouché à la main, `account_kind = "BANK"`
/// (empreinte recalculée) : l'`INSERT` du restore heurte
/// `chk_bank_accounts_account_kind`, la transaction est annulée — refus
/// `500 ADMIN_FULL_IMPORT_FAILED`, comme tout `INSERT` invalide
/// (`full_import_rolls_back_on_insert_failure`) — et la base reste telle qu'avant
/// l'import, sans rien de la sauvegarde.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_refuses_a_forged_account_kind_and_keeps_the_base(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Type forgé").await;
    sans_iban_decor(&pool, admin.company_id).await;
    let backup = export_backup(&app, &admin.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    recrire_table(&mut manifest, &mut data, "bank_accounts", |o| {
        if o.get("account_kind") == Some(&Value::from("bank")) {
            o.insert("account_kind".into(), Value::from("BANK"));
        }
    });
    let forgee = rezip_tout(&manifest, &data, &fichiers);

    // La base change après l'export : c'est cet état qui doit survivre au refus.
    sqlx::query("UPDATE bank_accounts SET bank_name = 'Après export' WHERE iban IS NOT NULL")
        .execute(&pool)
        .await
        .unwrap();
    let avant = sans_iban_comptes(&pool, admin.company_id).await;

    let resp = post_import(&app, &admin.jwt, forgee).await;
    assert_eq!(resp.status(), 500, "un type hors domaine ne s'importe pas");
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ADMIN_FULL_IMPORT_FAILED", "{body}");
    assert_eq!(
        sans_iban_comptes(&pool, admin.company_id).await,
        avant,
        "la base est intacte après le refus"
    );
}

// ---------------------------------------------------------------------------
// Story 43-1a (#823, AC10) — la sauvegarde d'un règlement groupé
// ---------------------------------------------------------------------------

/// Un compte bancaire lié au 1020 du plan et une transaction `pending` de
/// `amount` (CHF), rendus `(compte bancaire, transaction)`.
async fn banque_et_transaction(
    pool: &MySqlPool,
    biz: &Business,
    amount: rust_decimal::Decimal,
) -> (i64, i64) {
    let c = biz.ctx.company_id;
    let bank_account_id = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, journal_account_id) \
         VALUES (?, 'Banque', 'CH9300762011623852957', ?)",
    )
    .bind(c)
    .bind(biz.accounts["1020"])
    .execute(pool)
    .await
    .expect("compte bancaire")
    .last_insert_id() as i64;
    let jour = chrono::NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
    let import_id = sqlx::query(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
         source_format, period_from, period_to, imported_by_user_id) \
         VALUES (?, ?, 'groupe.xml', SHA2('groupe', 256), 'camt053', ?, ?, ?)",
    )
    .bind(c)
    .bind(bank_account_id)
    .bind(jour)
    .bind(jour)
    .bind(biz.ctx.user_id)
    .execute(pool)
    .await
    .expect("import")
    .last_insert_id() as i64;
    let bt = sqlx::query(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, \
         amount, currency, details) VALUES (?, ?, ?, ?, ?, 'CHF', 'virement groupé')",
    )
    .bind(c)
    .bind(import_id)
    .bind(bank_account_id)
    .bind(jour)
    .bind(amount)
    .execute(pool)
    .await
    .expect("transaction")
    .last_insert_id() as i64;
    (bank_account_id, bt)
}

/// L'empreinte de ce que la 43-1a ajoute : règlements (ligne comprise),
/// factures fournisseur (ligne de règlement), plafond.
async fn empreinte_groupes(pool: &MySqlPool, company_id: i64) -> Vec<String> {
    let mut out: Vec<String> = sqlx::query_scalar(
        "SELECT CONCAT_WS('|', id, invoice_id, journal_entry_id, \
         COALESCE(journal_entry_line_id, '-'), amount) FROM invoice_settlements \
         WHERE company_id = ? ORDER BY id",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .unwrap();
    out.extend(
        sqlx::query_scalar::<_, String>(
            "SELECT CONCAT_WS('|', id, COALESCE(settlement_journal_entry_line_id, '-')) \
             FROM supplier_invoices WHERE company_id = ? ORDER BY id",
        )
        .bind(company_id)
        .fetch_all(pool)
        .await
        .unwrap(),
    );
    out.push(
        sqlx::query_scalar::<_, String>(
            "SELECT CAST(group_settlement_max_difference AS CHAR) \
             FROM company_invoice_settings WHERE company_id = ?",
        )
        .bind(company_id)
        .fetch_one(pool)
        .await
        .unwrap(),
    );
    out
}

/// AC10 — l'aller-retour `.keshbackup` d'une base qui porte un règlement groupé
/// client : empreintes identiques, colonne de ligne et plafond compris.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trips_a_grouped_settlement(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "GR").await;
    let c = biz.ctx.company_id;
    let a = validated_invoice(&pool, &biz).await;
    let b = validated_invoice(&pool, &biz).await;
    let du_a = kesh_db::repositories::invoice_settlements::amount_due(&pool, a)
        .await
        .unwrap();
    let du_b = kesh_db::repositories::invoice_settlements::amount_due(&pool, b)
        .await
        .unwrap();
    let (bank_account_id, bt) = banque_et_transaction(&pool, &biz, du_a + du_b).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::grouped_settlements::settle_invoices_in_tx(
        &mut tx,
        c,
        bank_account_id,
        bt,
        &[a, b],
        None,
        1,
        kesh_db::entities::audit_log::Acteur::utilisateur(biz.ctx.user_id),
        chrono::NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(),
    )
    .await
    .expect("aucune erreur de base")
    .expect("groupe réglé");
    tx.commit().await.unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET group_settlement_max_difference = 2.50 \
         WHERE company_id = ?",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    let avant = empreinte_groupes(&pool, c).await;
    assert!(
        avant.iter().filter(|l| !l.contains("|-|")).count() >= 2,
        "assertion de montage : deux règlements portent leur ligne — {avant:?}"
    );

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    assert_eq!(empreinte_groupes(&pool, c).await, avant);
}

/// AC10 — une sauvegarde 0.18.0 (sans les trois colonnes de la 43-1a)
/// s'importe : colonnes de ligne à `NULL`, plafond remis à 5.0000.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_0_18_0_backup_resets_the_group_ceiling(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "G18").await;
    let c = biz.ctx.company_id;
    let a = validated_invoice(&pool, &biz).await;
    let version: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(a)
        .fetch_one(&pool)
        .await
        .unwrap();
    kesh_db::repositories::invoice_settlements_write::settle_invoice(
        &pool,
        Acteur::utilisateur(biz.ctx.user_id),
        c,
        a,
        kesh_db::entities::SettlementChoice::InternalAccount {
            account_id: biz.accounts["1000"],
        },
        dec!(50.00),
        chrono::NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(),
        version,
    )
    .await
    .expect("règlement unitaire");
    sqlx::query(
        "UPDATE company_invoice_settings SET group_settlement_max_difference = 2.50 \
         WHERE company_id = ?",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(
        &mut manifest,
        "invoice_settlements",
        "journal_entry_line_id",
    );
    strip_column(
        &mut manifest,
        "supplier_invoices",
        "settlement_journal_entry_line_id",
    );
    strip_column(
        &mut manifest,
        "company_invoice_settings",
        "group_settlement_max_difference",
    );
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    let lignes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM invoice_settlements \
         WHERE company_id = ? AND journal_entry_line_id IS NOT NULL",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(lignes, 0);
    let reglements: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM invoice_settlements WHERE company_id = ?")
            .bind(c)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reglements, 1, "le règlement unitaire est restauré");
    let plafond: rust_decimal::Decimal = sqlx::query_scalar(
        "SELECT group_settlement_max_difference FROM company_invoice_settings \
         WHERE company_id = ?",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        plafond,
        dec!(5.0000),
        "le plafond revient à sa valeur par défaut"
    );
}

/// Story 101-9a (#2050, AC6 a) — le seuil du compte d'arrondi lu après l'import.
async fn rounding_threshold(pool: &MySqlPool, company_id: i64) -> rust_decimal::Decimal {
    sqlx::query_scalar(
        "SELECT difference_rounding_threshold FROM company_invoice_settings \
         WHERE company_id = ?",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Story 101-9a (#2050, AC6 a) — une sauvegarde d'avant la migration du seuil
/// (colonne retirée du manifeste) s'importe : le seuil reçoit son défaut, 0.0500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_the_rounding_threshold_resets_it(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "S9A").await;
    let c = biz.ctx.company_id;
    sqlx::query(
        "UPDATE company_invoice_settings SET difference_rounding_threshold = 0.40 \
         WHERE company_id = ?",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(
        &mut manifest,
        "company_invoice_settings",
        "difference_rounding_threshold",
    );
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    assert_eq!(
        rounding_threshold(&pool, c).await,
        dec!(0.0500),
        "le seuil revient à sa valeur par défaut"
    );
}

/// Story 101-9a (#2050, AC6 b) — l'aller-retour d'une base au seuil 0.25 le
/// restitue. **Garde de non-régression, vraie par construction** : la sauvegarde
/// est générique (colonnes lues du schéma), aucun code ne nomme la colonne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_rounding_threshold(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "S9B").await;
    let c = biz.ctx.company_id;
    sqlx::query(
        "UPDATE company_invoice_settings SET difference_rounding_threshold = 0.25 \
         WHERE company_id = ?",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    sqlx::query(
        "UPDATE company_invoice_settings SET difference_rounding_threshold = 0.90 \
         WHERE company_id = ?",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    assert_eq!(rounding_threshold(&pool, c).await, dec!(0.2500));
}

// ---------------------------------------------------------------------------
// Story 49-1a (#1242) — T3 : les types de lignes à l'import (AC4)
// ---------------------------------------------------------------------------

/// Les lignes de facture et d'avoir, une chaîne par ligne, sur les colonnes de
/// la 0.19.0 (sans `line_type`), puis les types seuls.
async fn empreinte_lignes(pool: &MySqlPool) -> (Vec<String>, Vec<String>) {
    let mut lignes = Vec::new();
    let mut types = Vec::new();
    for (table, parent) in [
        ("invoice_lines", "invoice_id"),
        ("credit_note_lines", "credit_note_id"),
    ] {
        let rows: Vec<(String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT CONCAT_WS('|', id, {parent}, position, description, quantity, unit_price, \
             vat_rate, line_total, COALESCE(revenue_account_id, '<NULL>'), created_at), \
             line_type FROM {table} ORDER BY id"
        )))
        .fetch_all(pool)
        .await
        .unwrap();
        for (l, t) in rows {
            lignes.push(format!("{table}|{l}"));
            types.push(format!("{table}|{t}"));
        }
    }
    (lignes, types)
}

/// Une facture validée et son avoir, par le vrai chemin (lignes chiffrées).
async fn facture_et_avoir(pool: &MySqlPool, biz: &Business) {
    let invoice_id = validated_invoice(pool, biz).await;
    kesh_db::repositories::credit_notes::create_credit_note(
        pool,
        kesh_db::entities::NewCreditNote {
            company_id: biz.ctx.company_id,
            invoice_id,
            date: chrono::NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        },
        Acteur::utilisateur(biz.ctx.user_id),
    )
    .await
    .expect("avoir");
}

/// T3 (a) — une sauvegarde **0.19.0** (manifeste sans `line_type` sur les deux
/// tables de lignes) s'importe : chaque ligne de facture et d'avoir est
/// identique à ce qu'elle était, et `priced`. Tue la mutation « `NOT NULL` sans
/// `DEFAULT` » (`is_required` exigerait alors la colonne à la source).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_sauvegarde_0_19_0_donne_les_memes_lignes(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "T3a").await;
    validated_invoice(&pool, &biz).await;
    facture_et_avoir(&pool, &biz).await;
    let (avant, _) = empreinte_lignes(&pool).await;
    assert_eq!(
        avant.len(),
        6,
        "anti-vacuité : 4 lignes de facture, 2 d'avoir"
    );

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, data) = unzip(&backup);
    strip_column(&mut manifest, "invoice_lines", "line_type");
    strip_column(&mut manifest, "credit_note_lines", "line_type");
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;

    let (apres, types) = empreinte_lignes(&pool).await;
    assert_eq!(
        apres, avant,
        "les lignes d'une sauvegarde 0.19.0 sont identiques"
    );
    assert!(
        types.iter().all(|t| t.ends_with("|priced")),
        "le DEFAULT donne `priced` : {types:?}"
    );
}

/// T3 (b) — une sauvegarde **0.20.0** portant un commentaire et un titre, sur
/// une facture et sur son avoir, fait l'aller-retour sans perte ni refus de
/// contrainte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_sauvegarde_aller_retour_ligne_de_commentaire(pool: MySqlPool) {
    use kesh_db::entities::LineType;

    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "T3b").await;
    let neutre = |lt: LineType, desc: &str| NewInvoiceLine {
        vat_code_id: None,
        price_type: Default::default(),
        description: desc.into(),
        quantity: dec!(0),
        unit_price: dec!(0),
        vat_rate: dec!(0),
        revenue_account_id: None,
        line_type: lt,
    };
    let (inv, _) = invoices::create(
        &pool,
        Acteur::utilisateur(biz.ctx.user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: biz.ctx.company_id,
            contact_id: biz.contact_id,
            date: chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            due_date: None,
            payment_terms: None,
            project_id: None,
            lines: vec![
                neutre(LineType::Heading, "Travaux"),
                NewInvoiceLine {
                    vat_code_id: None,
                    price_type: Default::default(),
                    description: "Prestation".into(),
                    quantity: dec!(2),
                    unit_price: dec!(50),
                    vat_rate: dec!(0),
                    revenue_account_id: None,
                    line_type: LineType::Priced,
                },
                neutre(LineType::Comment, "Selon devis"),
            ],
        },
    )
    .await
    .expect("facture à commentaire");
    invoices::validate_invoice(
        &pool,
        biz.ctx.company_id,
        inv.id,
        Acteur::utilisateur(biz.ctx.user_id),
    )
    .await
    .expect("validation");
    kesh_db::repositories::credit_notes::create_credit_note(
        &pool,
        kesh_db::entities::NewCreditNote {
            company_id: biz.ctx.company_id,
            invoice_id: inv.id,
            date: chrono::NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        },
        Acteur::utilisateur(biz.ctx.user_id),
    )
    .await
    .expect("avoir");
    let avant = empreinte_lignes(&pool).await;
    assert_eq!(
        avant.1.iter().filter(|t| !t.ends_with("|priced")).count(),
        4,
        "anti-vacuité : un titre et un commentaire, sur la facture et l'avoir"
    );

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (manifest, data) = unzip(&backup);
    import_ok(&app, &biz.ctx.jwt, &manifest, &data).await;
    assert_eq!(
        empreinte_lignes(&pool).await,
        avant,
        "aller-retour sans perte"
    );
}

// ---------------------------------------------------------------------------
// Story 38-11b (AC-7) — le compte PayPal, ses transactions et une règle à
// filtres dans une sauvegarde ; une sauvegarde 0.19.0 sans les colonnes neuves
// ---------------------------------------------------------------------------

/// Les colonnes neuves de la 38-11b, relues : `(provider, provider_account,
/// fee_account_id)` des comptes, `(provider_type, counterparty_email)` des
/// transactions, `(provider_type, counterparty_email, direction)` des règles.
#[allow(clippy::type_complexity)]
async fn paypal_colonnes(
    pool: &MySqlPool,
) -> (
    Vec<(Option<String>, Option<String>, Option<i64>)>,
    Vec<(Option<String>, Option<String>)>,
    Vec<(Option<String>, Option<String>, Option<String>)>,
) {
    (
        sqlx::query_as("SELECT provider, provider_account, fee_account_id FROM bank_accounts ORDER BY id")
            .fetch_all(pool)
            .await
            .unwrap(),
        sqlx::query_as("SELECT provider_type, counterparty_email FROM bank_transactions ORDER BY id")
            .fetch_all(pool)
            .await
            .unwrap(),
        sqlx::query_as(
            "SELECT provider_type, counterparty_email, direction FROM reconciliation_rules ORDER BY id",
        )
        .fetch_all(pool)
        .await
        .unwrap(),
    )
}

/// Un compte PayPal sans IBAN (compte de frais), une transaction PayPal et une
/// règle à filtres, écrits en base.
async fn paypal_decor(pool: &MySqlPool, company_id: i64, user_id: i64) {
    let compte = |numero: &'static str, type_: &'static str| async move {
        sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
             VALUES (?, ?, ?, ?, 1, 1)",
        )
        .bind(company_id)
        .bind(numero)
        .bind(format!("Compte {numero}"))
        .bind(type_)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
    };
    let solde = compte("1030", "Asset").await;
    let frais = compte("6940", "Expense").await;
    let bank = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id, \
         provider, provider_account, fee_account_id) \
         VALUES (?, 'PayPal', NULL, FALSE, ?, 'paypal', 'PayPal www', ?)",
    )
    .bind(company_id)
    .bind(solde)
    .bind(frais)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let import = sqlx::query(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, source_format, \
         period_from, period_to, transaction_count, imported_by_user_id) \
         VALUES (?, ?, 'Download.CSV', REPEAT('a', 64), 'CSV', '2020-01-03', '2020-01-03', 1, ?)",
    )
    .bind(company_id)
    .bind(bank)
    .bind(user_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, amount, \
         currency, reference, details, transaction_id, provider_type, counterparty_email) \
         VALUES (?, ?, ?, '2020-01-03', 100.00, 'CHF', 'TXN 0TEST1', 'Website Payment', '0TEST1', \
         'Website Payment', 'alice@example.invalid')",
    )
    .bind(company_id)
    .bind(import)
    .bind(bank)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO reconciliation_rules (company_id, label, match_type, match_value, \
         counterparty_account_id, priority, provider_type, counterparty_email, direction) \
         VALUES (?, 'Ventes PayPal', 'counterparty_contains', 'Alice', ?, 10, 'Website Payment', \
         'alice@example.invalid', 'credit')",
    )
    .bind(company_id)
    .bind(frais)
    .execute(pool)
    .await
    .unwrap();
}

/// AC-7 — aller-retour d'un compte PayPal, de ses transactions et d'une règle à
/// filtres : les colonnes neuves passent seules (lecture de
/// `information_schema`), la base modifiée revient à l'état sauvegardé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_a_paypal_account(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "PayPal").await;
    paypal_decor(&pool, admin.company_id, admin.user_id).await;
    let avant = paypal_colonnes(&pool).await;
    assert_eq!(
        avant.0,
        [(
            Some("paypal".into()),
            Some("PayPal www".into()),
            avant.0[0].2
        )]
    );
    assert!(avant.0[0].2.is_some());

    let backup = export_backup(&app, &admin.jwt).await;
    sqlx::query("UPDATE bank_transactions SET counterparty_email = 'autre@example.invalid'")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE reconciliation_rules SET direction = 'debit'")
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(paypal_colonnes(&pool).await, avant, "relu à l'identique");
}

/// AC-7 — une sauvegarde de forme 0.19.0, sans les huit colonnes neuves,
/// s'importe : les colonnes valent `NULL` (la règle `missing_required_columns`
/// ne refuse qu'une colonne obligatoire).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_0_19_0_backup_without_paypal_columns(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Forme 0190").await;
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary) \
         VALUES (?, 'Banque Exemple', 'CH9300762011623852957', TRUE)",
    )
    .bind(admin.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let backup = export_backup(&app, &admin.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["keshVersion"] = Value::from("0.19.0");
    for (table, colonnes) in [
        (
            "bank_accounts",
            &["provider", "provider_account", "fee_account_id"][..],
        ),
        (
            "bank_transactions",
            &["provider_type", "counterparty_email"][..],
        ),
        (
            "reconciliation_rules",
            &["provider_type", "counterparty_email", "direction"][..],
        ),
    ] {
        recrire_table(&mut manifest, &mut data, table, |o| {
            for c in colonnes {
                o.remove(*c);
            }
        });
        for c in colonnes {
            strip_column(&mut manifest, table, c);
        }
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    paypal_decor(&pool, admin.company_id, admin.user_id).await;

    let resp = post_import(&app, &admin.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let (comptes, transactions, regles) = paypal_colonnes(&pool).await;
    assert_eq!(comptes, [(None, None, None)]);
    assert!(transactions.is_empty());
    assert!(regles.is_empty());
}

// ---------------------------------------------------------------------------
// Story 40-7b (AC-8) — le compte Stripe et son compte de versement dans une
// sauvegarde ; une sauvegarde de la version précédente sans la colonne neuve
// ---------------------------------------------------------------------------

/// Deux comptes écrits en base : une destination de versement (un compte Wise
/// sans IBAN) et un compte Stripe qui la désigne (clé étrangère sur la même
/// table). Rend `(destination, stripe)`.
async fn stripe_decor(pool: &MySqlPool, company_id: i64) -> (i64, i64) {
    let compte = |numero: &'static str| async move {
        sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
             VALUES (?, ?, ?, 'Asset', 1, 1)",
        )
        .bind(company_id)
        .bind(numero)
        .bind(format!("Compte {numero}"))
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
    };
    let (l1, l2) = (compte("1040").await, compte("1041").await);
    let destination = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id, \
         provider, provider_account) VALUES (?, 'Wise', NULL, FALSE, ?, 'wise', 'Wise boutique')",
    )
    .bind(company_id)
    .bind(l1)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let stripe = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id, \
         provider, provider_account, payout_bank_account_id) \
         VALUES (?, 'Stripe', NULL, FALSE, ?, 'stripe', 'Stripe boutique', ?)",
    )
    .bind(company_id)
    .bind(l2)
    .bind(destination)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    (destination, stripe)
}

/// `(id, provider, payout_bank_account_id)` des comptes, par id.
async fn stripe_colonnes(pool: &MySqlPool) -> Vec<(i64, Option<String>, Option<i64>)> {
    sqlx::query_as("SELECT id, provider, payout_bank_account_id FROM bank_accounts ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// AC-8 — aller-retour d'un compte Stripe et de son compte de versement : la
/// colonne neuve passe seule (lecture de `information_schema`), sa clé
/// étrangère sur la même table n'empêche pas la restauration ; la base
/// modifiée revient à l'état sauvegardé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_a_stripe_payout_account(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Stripe").await;
    let (destination, stripe) = stripe_decor(&pool, admin.company_id).await;
    let avant = stripe_colonnes(&pool).await;
    assert!(
        avant.contains(&(stripe, Some("stripe".into()), Some(destination))),
        "{avant:?}"
    );

    let backup = export_backup(&app, &admin.jwt).await;
    sqlx::query("UPDATE bank_accounts SET payout_bank_account_id = NULL")
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(stripe_colonnes(&pool).await, avant, "relu à l'identique");
}

/// Revue P1 (L3) — aller-retour d'un compte Stripe d'identifiant **inférieur**
/// à celui de sa destination (cas ordinaire : le compte Stripe créé d'abord, la
/// destination ensuite, puis un `PUT`) : la clé étrangère sur la même table
/// vise une ligne restaurée plus tard, ce qui ne doit pas empêcher la
/// restauration (`FOREIGN_KEY_CHECKS = 0`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_with_a_destination_of_higher_id(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Stripe inverse").await;
    let c = admin.company_id;
    let mut plan = Vec::new();
    for numero in ["1040", "1041"] {
        plan.push(
            sqlx::query(
                "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
                 VALUES (?, ?, ?, 'Asset', 1, 1)",
            )
            .bind(c)
            .bind(numero)
            .bind(format!("Compte {numero}"))
            .execute(&pool)
            .await
            .unwrap()
            .last_insert_id() as i64,
        );
    }
    let stripe = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id, \
         provider, provider_account) VALUES (?, 'Stripe', NULL, FALSE, ?, 'stripe', 'Stripe boutique')",
    )
    .bind(c)
    .bind(plan[0])
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let destination = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id, \
         provider, provider_account) VALUES (?, 'Wise', NULL, FALSE, ?, 'wise', 'Wise boutique')",
    )
    .bind(c)
    .bind(plan[1])
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query("UPDATE bank_accounts SET payout_bank_account_id = ? WHERE id = ?")
        .bind(destination)
        .bind(stripe)
        .execute(&pool)
        .await
        .unwrap();
    assert!(destination > stripe);
    let avant = stripe_colonnes(&pool).await;
    assert!(
        avant.contains(&(stripe, Some("stripe".into()), Some(destination))),
        "{avant:?}"
    );

    let backup = export_backup(&app, &admin.jwt).await;
    sqlx::query("UPDATE bank_accounts SET payout_bank_account_id = NULL")
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(stripe_colonnes(&pool).await, avant, "relu à l'identique");
}

/// AC-8 — une sauvegarde de la version précédente, sans la colonne
/// `payout_bank_account_id`, s'importe : elle vaut `NULL` (la règle
/// `missing_required_columns` ne refuse qu'une colonne obligatoire ; la liste
/// close `ABSENCES_ADMISES_EPIC_37` n'est pas touchée).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_the_payout_column(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Forme precedente").await;
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary) \
         VALUES (?, 'Banque Exemple', 'CH9300762011623852957', TRUE)",
    )
    .bind(admin.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let backup = export_backup(&app, &admin.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    recrire_table(&mut manifest, &mut data, "bank_accounts", |o| {
        o.remove("payout_bank_account_id");
    });
    strip_column(&mut manifest, "bank_accounts", "payout_bank_account_id");
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    stripe_decor(&pool, admin.company_id).await;

    let resp = post_import(&app, &admin.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let comptes = stripe_colonnes(&pool).await;
    assert_eq!(comptes.len(), 1, "{comptes:?}");
    assert_eq!((comptes[0].1.clone(), comptes[0].2), (None, None));
}

/// Story 47-1 (AC-10) — le numéro du miroir de chaque compte source de la
/// société, par numéro (les identifiants sont ceux de la sauvegarde).
async fn miroirs_par_numero(pool: &MySqlPool, company_id: i64) -> Vec<(String, String)> {
    sqlx::query_as(
        "SELECT s.number, t.number FROM accounts s JOIN accounts t ON t.id = s.mirror_account_id \
         WHERE s.company_id = ? ORDER BY s.number",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Story 47-1 (AC-10) — pose un lien de miroir en SQL : source 2279 (passif),
/// miroir 1189 (actif non imputable).
async fn poser_un_miroir(pool: &MySqlPool, company_id: i64) {
    let cible = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, postable) \
         VALUES (?, '1189', 'Créances sociales', 'Asset', FALSE)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, mirror_account_id) \
         VALUES (?, '2279', 'Dettes sociales', 'Liability', ?)",
    )
    .bind(company_id)
    .bind(cible)
    .execute(pool)
    .await
    .unwrap();
}

/// Story 47-1 (AC-10) — l'aller-retour d'une sauvegarde neuve conserve les
/// miroirs ; une sauvegarde **0.19.0** (sans la colonne `mirror_account_id`)
/// s'importe, miroirs vides (règle générique de `check_schema_compat`, colonne
/// facultative), sans entrée à `ABSENCES_ADMISES_EPIC_37`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_keeps_mirrors_and_takes_a_0_19_0_backup_without_them(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Miroirs").await;
    let c = biz.ctx.company_id;
    poser_un_miroir(&pool, c).await;
    let attendu = vec![("2279".to_string(), "1189".to_string())];
    assert_eq!(miroirs_par_numero(&pool, c).await, attendu);

    // Aller-retour d'une sauvegarde neuve.
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let resp = post_import(&app, &biz.ctx.jwt, backup.clone()).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        miroirs_par_numero(&pool, c).await,
        attendu,
        "miroirs conservés"
    );

    // Sauvegarde 0.19.0 : la colonne retirée du manifeste et des NDJSON.
    assert!(
        !kesh_db::backup::ABSENCES_ADMISES_EPIC_37
            .iter()
            .any(|e| matches!(
                e.absence,
                kesh_db::backup::Absence::Colonne("accounts", "mirror_account_id")
            )),
        "la colonne n'a pas à figurer à ABSENCES_ADMISES_EPIC_37"
    );
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["keshVersion"] = Value::from("0.19.0");
    recrire_table(&mut manifest, &mut data, "accounts", |o| {
        o.remove("mirror_account_id");
    });
    strip_column(&mut manifest, "accounts", "mirror_account_id");
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert!(
        miroirs_par_numero(&pool, c).await.is_empty(),
        "miroirs vides après l'import d'une sauvegarde 0.19.0"
    );
    let comptes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM accounts WHERE company_id = ? AND number IN ('1189', '2279')",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(comptes, 2, "les comptes eux-mêmes sont importés");
}

/// Revue d'intégration P1 de l'Epic 47 (L-2) — une sauvegarde de forme 0.19.1
/// réelle, **sans aucune** des colonnes neuves de la release à la fois (le
/// miroir de l'Epic 47, les huit colonnes PayPal de l'Epic 38, la destination
/// de versement de l'Epic 40), s'importe : toutes valent `NULL` (règle
/// générique de `check_schema_compat`, colonnes facultatives absentes), les
/// comptes et le compte bancaire sont importés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_0_19_1_backup_without_any_new_column(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Forme 0191").await;
    let c = admin.company_id;
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary) \
         VALUES (?, 'Banque Exemple', 'CH9300762011623852957', TRUE)",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    poser_un_miroir(&pool, c).await;
    let backup = export_backup(&app, &admin.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["keshVersion"] = Value::from("0.19.1");
    for (table, colonnes) in [
        ("accounts", &["mirror_account_id"][..]),
        (
            "bank_accounts",
            &[
                "provider",
                "provider_account",
                "fee_account_id",
                "payout_bank_account_id",
            ][..],
        ),
        (
            "bank_transactions",
            &["provider_type", "counterparty_email"][..],
        ),
        (
            "reconciliation_rules",
            &["provider_type", "counterparty_email", "direction"][..],
        ),
    ] {
        recrire_table(&mut manifest, &mut data, table, |o| {
            for col in colonnes {
                o.remove(*col);
            }
        });
        for col in colonnes {
            strip_column(&mut manifest, table, col);
        }
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    // Après la sauvegarde : un compte PayPal, ses transactions et une règle à
    // filtres, que l'import doit effacer avec le reste.
    paypal_decor(&pool, c, admin.user_id).await;

    let resp = post_import(&app, &admin.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert!(
        miroirs_par_numero(&pool, c).await.is_empty(),
        "miroirs vides"
    );
    let (comptes, transactions, regles) = paypal_colonnes(&pool).await;
    assert_eq!(comptes, [(None, None, None)]);
    assert!(transactions.is_empty() && regles.is_empty());
    let versements: Vec<(i64, Option<String>, Option<i64>)> = stripe_colonnes(&pool).await;
    assert_eq!(versements.len(), 1, "{versements:?}");
    assert_eq!((&versements[0].1, versements[0].2), (&None, None));
    let comptes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM accounts WHERE company_id = ? AND number IN ('1189', '2279')",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(comptes, 2, "les comptes du miroir sont importés, sans lien");
}

// ============================================================
// Story 2067a (T-22, AC 12, M-compat) — une sauvegarde de la 0.26.1, sans la colonne
// `remember_device` de `refresh_tokens`, s'importe ; les sessions sont révoquées.
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_accepts_a_backup_without_remember_device_column(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Old").await;
    sqlx::query("INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES (?, ?, ?)")
        .bind(admin.user_id)
        .bind("00000000-0000-0000-0000-000000000001")
        .bind(chrono::Utc::now().naive_utc() + chrono::TimeDelta::hours(1))
        .execute(&pool)
        .await
        .unwrap();
    let backup = export_backup(&app, &admin.jwt).await;

    // Ramène la sauvegarde à la forme de la 0.26.1 : ni la colonne au manifeste, ni la
    // clé dans les lignes ; empreinte recalculée.
    let (mut manifest, mut data) = unzip(&backup);
    let table = &mut manifest["tables"]["refresh_tokens"];
    assert!(
        table["columnNames"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c == "remember_device"),
        "la sauvegarde de la 0.27 porte la colonne"
    );
    table["columnNames"]
        .as_array_mut()
        .unwrap()
        .retain(|c| c != "remember_device");
    let lignes: Vec<String> = std::str::from_utf8(data.get("refresh_tokens").unwrap())
        .unwrap()
        .lines()
        .map(|l| {
            let mut o: serde_json::Map<String, Value> = serde_json::from_str(l).unwrap();
            assert!(o.remove("remember_device").is_some());
            serde_json::to_string(&Value::Object(o)).unwrap()
        })
        .collect();
    assert!(!lignes.is_empty(), "une session dans la sauvegarde");
    let ndjson = format!("{}\n", lignes.join("\n")).into_bytes();
    table["sha256"] = Value::from(sha256_hex(&ndjson));
    data.insert("refresh_tokens".to_string(), ndjson);
    let ancienne = rezip(&manifest, &data);

    let resp = post_import(&app, &admin.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "import d'une sauvegarde 0.26.1");
    let vivantes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE revoked_at IS NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(vivantes, 0, "toutes les sessions révoquées");
    let marquees: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE remember_device = TRUE")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(marquees, 0, "lignes anciennes : non marquées");
}

// ============================================================
// Story 2067a (T-14, AC 6, M6 de la revue P1) — la restauration complète révoque
// une session « rester connecté » vivante : la révocation de masse ne filtre pas
// sur la marque.
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_revokes_a_live_remembered_session(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Old").await;
    let clair = "00000000-0000-0000-0000-0000000000aa";
    sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token, expires_at, remember_device) VALUES (?, ?, ?, TRUE)",
    )
    .bind(admin.user_id)
    .bind(crate::common::independent_refresh_digest(clair))
    .bind(chrono::Utc::now().naive_utc() + chrono::TimeDelta::days(10))
    .execute(&pool)
    .await
    .unwrap();
    // La sauvegarde (0.27, colonne présente) porte la ligne marquée vivante.
    let backup = export_backup(&app, &admin.jwt).await;

    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "import complet");

    let vivantes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE revoked_at IS NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(vivantes, 0, "aucune session vivante après la restauration");
    let marquee_revoquee: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens WHERE remember_device = TRUE AND revoked_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(marquee_revoquee, 1, "la session marquée est révoquée");

    let r = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&serde_json::json!({ "refreshToken": clair }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        r.status(),
        401,
        "le jeton de la session marquée ne renouvelle plus"
    );
}

/// Story tva1-4a (AC-7) — les attributs TVA des lignes d'une société (par
/// numéro d'écriture et rang) et le code par défaut de ses comptes (par
/// numéro), colonne par colonne.
#[allow(clippy::type_complexity)]
async fn colonnes_tva(
    pool: &MySqlPool,
    company_id: i64,
) -> (
    Vec<(
        i64,
        i32,
        Option<i64>,
        Option<String>,
        Option<i16>,
        Option<String>,
    )>,
    Vec<(String, Option<i64>)>,
) {
    let lignes = sqlx::query_as(
        "SELECT je.entry_number, jel.line_order, jel.vat_code_id, jel.vat_role, jel.vat_group, \
         CAST(jel.vat_base_amount AS CHAR) FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id WHERE je.company_id = ? \
         ORDER BY je.entry_number, jel.line_order",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .unwrap();
    let comptes = sqlx::query_as(
        "SELECT number, default_vat_code_id FROM accounts WHERE company_id = ? \
         AND default_vat_code_id IS NOT NULL ORDER BY number",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .unwrap();
    (lignes, comptes)
}

/// Story tva1-4a (AC-7) — pose une écriture codée (`base` et `tax` d'un même
/// groupe, la `tax` avec `vat_base_amount`) et un compte avec défaut, en SQL.
async fn poser_une_ecriture_codee(pool: &MySqlPool, biz: &Business) {
    let c = biz.ctx.company_id;
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, 'V81', 'Vente 8.1', 'sale', 'normal', TRUE) RETURNING id",
    )
    .bind(c)
    .fetch_one(pool)
    .await
    .unwrap();
    let fy: i64 = sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ? LIMIT 1")
        .bind(c)
        .fetch_one(pool)
        .await
        .unwrap();
    let entry: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 9001, '2026-03-02', 'OD', 'Vente codée') RETURNING id",
    )
    .bind(c)
    .bind(fy)
    .fetch_one(pool)
    .await
    .unwrap();
    let ventes = biz.accounts["3200"];
    for (ordre, compte, debit, credit, role, base) in [
        (1, biz.accounts["1100"], "108.10", "0", None, None),
        (2, ventes, "0", "100.00", Some("base"), None),
        (
            3,
            biz.accounts["2200"],
            "0",
            "8.10",
            Some("tax"),
            Some("100.0000"),
        ),
    ] {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
             vat_code_id, vat_role, vat_group, vat_base_amount) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(entry)
        .bind(compte)
        .bind(ordre)
        .bind(debit)
        .bind(credit)
        .bind(role.map(|_| code))
        .bind(role)
        .bind(role.map(|_| 1i16))
        .bind(base)
        .execute(pool)
        .await
        .unwrap();
    }
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(code)
        .bind(ventes)
        .execute(pool)
        .await
        .unwrap();
}

/// Story tva1-4a (AC-7, C-4-11) — l'aller-retour d'une sauvegarde neuve garde
/// les attributs TVA colonne par colonne ; une sauvegarde privée des cinq
/// colonnes neuves s'importe (colonnes `NULL`), sans entrée à
/// `ABSENCES_ADMISES_EPIC_37`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_keeps_vat_codes_on_lines_and_takes_a_backup_without_them(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Lignes codees").await;
    let c = biz.ctx.company_id;
    poser_une_ecriture_codee(&pool, &biz).await;
    let avant = colonnes_tva(&pool, c).await;
    assert_eq!(
        avant.0.iter().filter(|l| l.2.is_some()).count(),
        2,
        "deux lignes codées : {avant:?}"
    );
    assert_eq!(avant.1.len(), 1, "{avant:?}");

    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let resp = post_import(&app, &biz.ctx.jwt, backup.clone()).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(colonnes_tva(&pool, c).await, avant, "relu à l'identique");

    // Story 85-2 : la garde porte sur la table (`journal_entry_lines`,
    // `accounts`) — les `vat_code_id` des documents codés y sont inscrits, eux.
    for (table, colonne) in [
        ("journal_entry_lines", "vat_code_id"),
        ("journal_entry_lines", "vat_role"),
        ("journal_entry_lines", "vat_group"),
        ("journal_entry_lines", "vat_base_amount"),
        ("accounts", "default_vat_code_id"),
    ] {
        assert!(
            !kesh_db::backup::ABSENCES_ADMISES_EPIC_37
                .iter()
                .any(|e| matches!(
                    e.absence,
                    kesh_db::backup::Absence::Colonne(t, col) if t == table && col == colonne
                )),
            "{table}.{colonne} n'a pas à figurer à ABSENCES_ADMISES_EPIC_37"
        );
    }
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    for (table, colonnes) in [
        (
            "journal_entry_lines",
            &["vat_code_id", "vat_role", "vat_group", "vat_base_amount"][..],
        ),
        ("accounts", &["default_vat_code_id"][..]),
    ] {
        recrire_table(&mut manifest, &mut data, table, |o| {
            for col in colonnes {
                o.remove(*col);
            }
        });
        for col in colonnes {
            strip_column(&mut manifest, table, col);
        }
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let apres = colonnes_tva(&pool, c).await;
    assert_eq!(apres.0.len(), avant.0.len(), "les lignes sont importées");
    assert!(
        apres
            .0
            .iter()
            .all(|l| l.2.is_none() && l.3.is_none() && l.4.is_none() && l.5.is_none()),
        "{apres:?}"
    );
    assert!(apres.1.is_empty(), "{apres:?}");
}

// ---------------------------------------------------------------------------
// Story 88-1a (AC-2, AC-2 bis) — les bornes de gel d'un compte voyagent dans
// la sauvegarde ; une restauration qui en lève une se trace.
// ---------------------------------------------------------------------------

/// Un compte `number` de la société, avec ses bornes de gel, écrit en SQL.
async fn compte_gele(
    pool: &MySqlPool,
    company_id: i64,
    number: &str,
    full: Option<chrono::NaiveDate>,
    amounts: Option<chrono::NaiveDate>,
) -> i64 {
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, postable, \
         frozen_full_through, frozen_amounts_through) VALUES (?, ?, ?, 'Asset', TRUE, ?, ?)",
    )
    .bind(company_id)
    .bind(number)
    .bind(format!("Compte {number}"))
    .bind(full)
    .bind(amounts)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Les bornes de gel des comptes gelés de la société, par numéro.
async fn gels_par_numero(
    pool: &MySqlPool,
    company_id: i64,
) -> Vec<(String, Option<chrono::NaiveDate>, Option<chrono::NaiveDate>)> {
    sqlx::query_as(
        "SELECT number, frozen_full_through, frozen_amounts_through FROM accounts \
         WHERE company_id = ? AND (frozen_full_through IS NOT NULL \
         OR frozen_amounts_through IS NOT NULL) ORDER BY number",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Les entrées `account.freeze_restored` : `(entity_id, user_id, details)`.
async fn traces_de_gel_restaure(pool: &MySqlPool) -> Vec<(i64, i64, Value)> {
    let lignes: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT entity_id, user_id, CAST(details_json AS CHAR) FROM audit_log \
         WHERE action = 'account.freeze_restored' AND entity_type = 'account' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .into_iter()
        .map(|(e, u, d)| (e, u, serde_json::from_str(&d).unwrap()))
        .collect()
}

fn jour(a: i32, m: u32, j: u32) -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(a, m, j).unwrap()
}

/// AC-2 — l'aller-retour d'une sauvegarde neuve conserve les bornes ; une
/// sauvegarde antérieure (sans les deux colonnes) s'importe, bornes `NULL`
/// (colonnes facultatives), sans entrée à `ABSENCES_ADMISES_EPIC_37`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_keeps_account_freezes_and_takes_a_backup_without_them(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Gels").await;
    let c = admin.company_id;
    compte_gele(
        &pool,
        c,
        "1020",
        Some(jour(2025, 12, 31)),
        Some(jour(2026, 3, 31)),
    )
    .await;
    compte_gele(&pool, c, "1021", None, Some(jour(2026, 1, 31))).await;
    let attendu = gels_par_numero(&pool, c).await;
    assert_eq!(attendu.len(), 2);

    let backup = export_backup(&app, &admin.jwt).await;
    let resp = post_import(&app, &admin.jwt, backup.clone()).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        gels_par_numero(&pool, c).await,
        attendu,
        "bornes conservées"
    );
    assert!(
        traces_de_gel_restaure(&pool).await.is_empty(),
        "les mêmes bornes : aucune levée"
    );

    for col in ["frozen_full_through", "frozen_amounts_through"] {
        assert!(
            !kesh_db::backup::ABSENCES_ADMISES_EPIC_37
                .iter()
                .any(|e| matches!(e.absence, kesh_db::backup::Absence::Colonne("accounts", c) if c == col)),
            "{col} n'a pas à figurer à ABSENCES_ADMISES_EPIC_37"
        );
    }
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    recrire_table(&mut manifest, &mut data, "accounts", |o| {
        o.remove("frozen_full_through");
        o.remove("frozen_amounts_through");
    });
    strip_column(&mut manifest, "accounts", "frozen_full_through");
    strip_column(&mut manifest, "accounts", "frozen_amounts_through");
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &admin.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert!(
        gels_par_numero(&pool, c).await.is_empty(),
        "aucun compte gelé après l'import d'une sauvegarde sans les colonnes"
    );
    let comptes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM accounts WHERE company_id = ? AND number IN ('1020', '1021')",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(comptes, 2, "les comptes eux-mêmes sont importés");
}

/// AC-2 bis — une sauvegarde prise **avant** la pose d'un gel, importée après,
/// écrit `account.freeze_restored` (et jamais `account.unfrozen`), avec les
/// bornes d'avant et d'après ; un compte gelé absent de la sauvegarde aussi
/// (identifiant `0`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_traces_a_receding_account_freeze(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Gel recule").await;
    let c = admin.company_id;
    compte_gele(&pool, c, "1020", None, Some(jour(2026, 1, 31))).await;
    let backup = export_backup(&app, &admin.jwt).await;

    // Après la sauvegarde : le gel avance et un compte gelé naît.
    sqlx::query(
        "UPDATE accounts SET frozen_full_through = ?, frozen_amounts_through = ? \
         WHERE company_id = ? AND number = '1020'",
    )
    .bind(jour(2025, 12, 31))
    .bind(jour(2026, 3, 31))
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    compte_gele(&pool, c, "1099", Some(jour(2025, 6, 30)), None).await;
    // Un compte gelé dont la borne ne bouge pas : aucune trace.

    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());

    let restaure: i64 =
        sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = '1020'")
            .bind(c)
            .fetch_one(&pool)
            .await
            .unwrap();
    let traces = traces_de_gel_restaure(&pool).await;
    assert_eq!(traces.len(), 2, "{traces:?}");
    let (id_1020, user, d1020) = traces
        .iter()
        .find(|t| t.2["number"] == json!("1020"))
        .cloned()
        .expect("trace du 1020");
    assert_eq!(id_1020, restaure, "identifiant du compte restauré");
    assert_eq!(
        user, admin.user_id,
        "signée par le premier administrateur restauré"
    );
    assert_eq!(
        d1020["before"],
        json!({ "fullThrough": "2025-12-31", "amountsThrough": "2026-03-31" })
    );
    assert_eq!(
        d1020["after"],
        json!({ "fullThrough": null, "amountsThrough": "2026-01-31" })
    );
    assert_eq!(d1020["motif"], json!("restauration de sauvegarde"));
    assert!(d1020.get("triggered_by_user").is_some(), "{d1020}");

    let (id_1099, _, d1099) = traces
        .iter()
        .find(|t| t.2["number"] == json!("1099"))
        .cloned()
        .expect("trace du 1099, absent de la sauvegarde");
    assert_eq!(id_1099, 0, "compte qui n'existe plus : identifiant 0");
    assert_eq!(
        d1099["after"],
        json!({ "fullThrough": null, "amountsThrough": null })
    );

    let usurpations: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'account.unfrozen'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        usurpations, 0,
        "une restauration n'est pas une levée délibérée"
    );
}

/// AC-2 bis — une sauvegarde qui porte le même gel, ou une borne plus tardive,
/// n'écrit aucune trace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_does_not_trace_a_kept_or_advancing_account_freeze(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin = seed_admin(&pool, "Gel avance").await;
    let c = admin.company_id;
    compte_gele(&pool, c, "1020", Some(jour(2025, 12, 31)), None).await;
    compte_gele(&pool, c, "1021", None, Some(jour(2026, 3, 31))).await;
    let backup = export_backup(&app, &admin.jwt).await;

    // Le 1021 recule ici (la sauvegarde l'avance donc), le 1020 ne bouge pas.
    sqlx::query(
        "UPDATE accounts SET frozen_amounts_through = ? WHERE company_id = ? AND number = '1021'",
    )
    .bind(jour(2026, 1, 31))
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();

    let resp = post_import(&app, &admin.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert!(
        traces_de_gel_restaure(&pool).await.is_empty(),
        "rien ne recule : rien à tracer"
    );
}

/// Story tva4b-2 (AC-8, test 22) — **aller-retour** d'une société dont un
/// décompte est comptabilisé et porte un PDF du portail, et dont une autre
/// comptabilisation a été annulée : la concordance de la période
/// (`settlementEntries` compris, états `live`, `cancelled`, `reversal`), les
/// justificatifs de l'écriture de décompte et la pièce téléchargeable sont
/// identiques après l'import. Montage brut (SQL direct) : l'état d'un cycle
/// comptabiliser / annuler / comptabiliser, comme le test 26 de tva4b-1.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_settlement_in_concordance_and_documents(pool: MySqlPool) {
    let docs = pieces::dossier();
    let backup_dir = pieces::dossier();
    let app = spawn_app_with(pool.clone(), config_docs(docs.path(), backup_dir.path())).await;
    let ctx = seed_admin(&pool, "Aller-retour tva4b-2").await;
    let (c, u) = (ctx.company_id, ctx.user_id);
    let executer = |sql: String| {
        let pool = pool.clone();
        async move {
            sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
                .execute(&pool)
                .await
                .unwrap()
                .last_insert_id() as i64
        }
    };
    executer(format!(
        "INSERT INTO vat_registrations (company_id, registered_from, vat_number) \
         VALUES ({c}, '2020-01-01', 'CHE109322551')"
    ))
    .await;
    executer(format!(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
         VALUES ({c}, 2025, 'effective', 'quarterly', 'agreed')"
    ))
    .await;
    let fy = executer(format!(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date) \
         VALUES ({c}, 'Exercice 2025', '2025-01-01', '2025-12-31')"
    ))
    .await;
    let mut comptes = Vec::new();
    for (numero, typ, role) in [
        ("2200", "Liability", "VatPayable"),
        ("1170", "Asset", "VatRecoverable"),
        ("2201", "Liability", "VatSettlement"),
    ] {
        comptes.push(
            executer(format!(
                "INSERT INTO accounts (company_id, number, name, account_type, role) \
                 VALUES ({c}, '{numero}', 'Compte fictif', '{typ}', '{role}')"
            ))
            .await,
        );
    }
    let (due, prealable, decompte) = (comptes[0], comptes[1], comptes[2]);
    // Une écriture de décompte sans code au 31.03.2025 : TVA due au débit,
    // impôt préalable et compte de décompte au crédit ; sens inversés pour la
    // contre-passation.
    let ecriture = |n: i64, reverses: Option<i64>| async move {
        let e = executer(format!(
            "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, \
                 entry_date, journal, description, reverses_entry_id) \
                 VALUES ({c}, {fy}, {n}, '2025-03-31', 'OD', 'Décompte TVA fictif', {})",
            reverses.map_or("NULL".to_string(), |r| r.to_string())
        ))
        .await;
        for (rang, (compte, mut debit, mut credit)) in [
            (due, "81.00", "0"),
            (prealable, "0", "16.20"),
            (decompte, "0", "64.80"),
        ]
        .into_iter()
        .enumerate()
        {
            if reverses.is_some() {
                std::mem::swap(&mut debit, &mut credit);
            }
            executer(format!(
                "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, \
                     credit) VALUES ({e}, {compte}, {}, {debit}, {credit})",
                rang + 1
            ))
            .await;
        }
        e
    };
    let annulee = ecriture(1, None).await;
    let inverse = ecriture(2, Some(annulee)).await;
    let vivante = ecriture(3, None).await;
    let vr = executer(format!(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, filed_at, \
         filed_by, created_by, settlement_entry_id) VALUES ({c}, 2025, 1, '2025-01-01', \
         '2025-03-31', 'initial', 1, 'filed', 'effective', 'quarterly', 'agreed', '{{}}', FALSE, \
         '2025-04-10 10:00:00', {u}, {u}, {vivante})"
    ))
    .await;
    executer(format!(
        "INSERT INTO vat_return_settlement_cancellations (company_id, vat_return_id, \
         journal_entry_id, reversal_entry_id, cancelled_at, cancelled_by) \
         VALUES ({c}, {vr}, {annulee}, {inverse}, '2025-04-20 09:00:00', {u})"
    ))
    .await;
    let contenu = b"%PDF-1.4\n% confirmation de depot fictive tva4b-2\n%%EOF\n".to_vec();
    let h = sha256_hex(&contenu);
    let chemin = format!("{h}.pdf");
    std::fs::write(docs.path().join(&chemin), &contenu).unwrap();
    let piece = executer(format!(
        "INSERT INTO vat_return_documents (vat_return_id, company_id, kind, storage_path, \
         original_filename, mime_type, size_bytes, sha256, uploaded_by) \
         VALUES ({vr}, {c}, 'portal_pdf', '{chemin}', 'confirmation.pdf', 'application/pdf', \
         {}, '{h}', {u})",
        contenu.len()
    ))
    .await;

    let lire = |chemin: String| {
        let app = &app;
        let jwt = ctx.jwt.clone();
        async move {
            let resp = app
                .client
                .get(app.url(&chemin))
                .bearer_auth(jwt)
                .send()
                .await
                .unwrap();
            (resp.status().as_u16(), resp.bytes().await.unwrap().to_vec())
        }
    };
    let concordance = "/api/v1/vat-periods/2025/1/concordance".to_string();
    let justificatifs = format!("/api/v1/journal-entries/{vivante}/documents");
    let telechargement = format!("/api/v1/vat-returns/{vr}/documents/{piece}");
    let (s, avant) = lire(concordance.clone()).await;
    assert_eq!(s, 200, "{}", String::from_utf8_lossy(&avant));
    let avant: Value = serde_json::from_slice(&avant).unwrap();
    assert_eq!(avant["status"], "balanced", "{avant}");
    let etats: Vec<(i64, &str)> = avant["settlementEntries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["entryId"].as_i64().unwrap(), s["state"].as_str().unwrap()))
        .collect();
    assert_eq!(
        etats,
        [
            (annulee, "cancelled"),
            (inverse, "reversal"),
            (vivante, "live")
        ]
    );
    let (s, docs_avant) = lire(justificatifs.clone()).await;
    assert_eq!(s, 200);
    let docs_avant: Value = serde_json::from_slice(&docs_avant).unwrap();
    assert_eq!(docs_avant[0]["kind"], "vatReturnDocument", "{docs_avant}");
    assert_eq!(lire(telechargement.clone()).await, (200, contenu.clone()));

    let sauvegarde = export_backup(&app, &ctx.jwt).await;
    std::fs::remove_file(docs.path().join(&chemin)).unwrap();
    let resp = post_import(&app, &ctx.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());

    let (s, apres) = lire(concordance).await;
    assert_eq!(s, 200);
    assert_eq!(serde_json::from_slice::<Value>(&apres).unwrap(), avant);
    let (s, docs_apres) = lire(justificatifs).await;
    assert_eq!(s, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&docs_apres).unwrap(),
        docs_avant
    );
    assert_eq!(lire(telechargement).await, (200, contenu));
}

/// Story 87-5a (AC-3, T-30) — **aller-retour** des acomptes : deux acomptes,
/// l'un payé (écriture de paiement et transaction rapprochée qui la pointe),
/// l'autre avec note et référence ; tout revient identique, colonne par
/// colonne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_vat_instalments(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "Aller-retour 87-5a").await;
    let (c, u) = (ctx.company_id, ctx.user_id);
    let inserer = |sql: String| {
        let pool = pool.clone();
        async move {
            sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
                .execute(&pool)
                .await
                .unwrap()
                .last_insert_id() as i64
        }
    };
    let fy = inserer(format!(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date) \
         VALUES ({c}, 'Exercice 2027', '2027-01-01', '2027-12-31')"
    ))
    .await;
    let entry = inserer(format!(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES ({c}, {fy}, 1, '2027-01-20', 'Banque', \
         'Acompte TVA 2026 n° 1')"
    ))
    .await;
    let bank = inserer(format!(
        "INSERT INTO bank_accounts (company_id, bank_name, iban) \
         VALUES ({c}, 'Banque fictive', 'CH9300762011623852957')"
    ))
    .await;
    let import = inserer(format!(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
         source_format, period_from, period_to, imported_by_user_id) VALUES ({c}, {bank}, \
         'test.xml', REPEAT('e', 64), 'camt053', '2027-01-20', '2027-01-20', {u})"
    ))
    .await;
    inserer(format!(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, \
         value_date, amount, currency, reference, details, counterparty_name, status, \
         matched_entry_id) VALUES ({c}, {import}, {bank}, '2027-01-20', '2027-01-20', \
         -1500.00, 'CHF', 'RF18539007547034', 'Acompte', 'Administration fiscale', \
         'reconciled', {entry})"
    ))
    .await;
    inserer(format!(
        "INSERT INTO vat_instalments (company_id, year, sequence, due_date, amount, \
         rf_reference, payment_entry_id, note, version, created_at, created_by) VALUES \
         ({c}, 2026, 1, '2026-05-30', 1500.0000, 'RF18539007547034', {entry}, NULL, 1, \
         '2026-04-02 08:00:00.123', {u}), \
         ({c}, 2026, 2, '2026-08-30', 1500.0000, NULL, NULL, 'Facture reçue le 2 juillet', 0, \
         '2026-07-02 08:00:00', {u})"
    ))
    .await;
    let avant = lignes_en_texte(&pool, "vat_instalments", &[]).await;
    assert_eq!(avant.len(), 2, "montage");
    let sauvegarde = export_backup(&app, &ctx.jwt).await;
    sqlx::query("DELETE FROM vat_instalments")
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &ctx.jwt, sauvegarde).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        lignes_en_texte(&pool, "vat_instalments", &[]).await,
        avant,
        "vat_instalments identique après l'import"
    );
}

/// Story 87-5a (AC-3, T-30) — une sauvegarde **antérieure** à la migration
/// `20261219000001` (simulée : la table retirée du manifeste et des données)
/// se réimporte : 200, aucun acompte, même si la base en portait.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_vat_instalments_leaves_it_empty(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "Sans acomptes 87-5a").await;
    let backup = export_backup(&app, &ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    assert!(
        manifest["tables"].get("vat_instalments").is_some(),
        "montage"
    );
    manifest["tables"]
        .as_object_mut()
        .unwrap()
        .remove("vat_instalments");
    data.remove("vat_instalments");
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    sqlx::query(
        "INSERT INTO vat_instalments (company_id, year, sequence, due_date, amount, created_by) \
         VALUES (?, 2026, 1, '2026-05-30', 1500, ?)",
    )
    .bind(ctx.company_id)
    .bind(ctx.user_id)
    .execute(&pool)
    .await
    .unwrap();
    let resp = post_import(&app, &ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_instalments")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "aucun acompte après l'import");
}

// ============================================================
// Story 110-1 (#1964) — restaurer sur la même installation ne double pas le journal
// ============================================================

/// Entrées du journal par action, lues par un `SELECT COUNT(*)` indépendant de
/// l'export (une assertion dont les deux côtés sortent du même extracteur est
/// vraie par construction).
async fn entrees_par_action(pool: &MySqlPool) -> BTreeMap<String, i64> {
    let lignes: Vec<(String, i64)> =
        sqlx::query_as("SELECT action, COUNT(*) FROM audit_log GROUP BY action")
            .fetch_all(pool)
            .await
            .expect("décompte du journal");
    lignes.into_iter().collect()
}

/// Les entrées que l'export puis la restauration écrivent eux-mêmes.
const ECRITES_PAR_LA_RESTAURATION: &[&str] = &[
    "admin.full_export",
    "admin.full_import",
    "installation.repaired",
    "books.restored",
    "account.freeze_restored",
];

/// Lit `audit_entries_already_present` au détail de la dernière `admin.full_import`.
async fn entrees_reconnues(pool: &MySqlPool) -> u64 {
    let details: String = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log WHERE action = 'admin.full_import' \
         ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .expect("entrée admin.full_import");
    let v: Value = serde_json::from_str(&details).unwrap();
    v["audit_entries_already_present"]
        .as_u64()
        .expect("clé audit_entries_already_present")
}

/// Nombre de lignes de `audit_log` dans l'archive (NDJSON, une ligne par entrée).
fn lignes_du_journal_de_l_archive(backup: &[u8]) -> u64 {
    let (_, data) = unzip(backup);
    data.get("audit_log")
        .map(|b| b.split(|&c| c == b'\n').filter(|l| !l.is_empty()).count() as u64)
        .unwrap_or(0)
}

/// **AC1, AC4, AC5bis** — exporter puis restaurer sur la même installation, deux
/// fois, ne copie aucune ancienne entrée ; seules s'ajoutent celles que l'export
/// et la restauration écrivent eux-mêmes, et l'entrée de l'import dit combien
/// d'entrées de l'archive étaient déjà présentes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_sur_la_meme_installation_ne_double_pas_le_journal(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ctx = seed_admin(&pool, "meme_inst").await;
    write_trace(&pool, ctx.user_id, "test.ancienne_a").await;
    write_trace(&pool, ctx.user_id, "test.ancienne_b").await;
    write_trace(&pool, ctx.user_id, "test.ancienne_b").await;

    let anciennes = |m: &BTreeMap<String, i64>| -> BTreeMap<String, i64> {
        m.iter()
            .filter(|(a, _)| !ECRITES_PAR_LA_RESTAURATION.contains(&a.as_str()))
            .map(|(a, n)| (a.clone(), *n))
            .collect()
    };
    let avant = anciennes(&entrees_par_action(&pool).await);
    assert_eq!(avant.get("test.ancienne_b"), Some(&2), "montage");

    for tour in 1..=2 {
        let etat_avant = entrees_par_action(&pool).await;
        let backup = export_backup(&app, &ctx.jwt).await;
        let dans_l_archive = lignes_du_journal_de_l_archive(&backup);
        assert!(
            dans_l_archive >= 3,
            "tour {tour} : l'archive porte le journal"
        );

        let resp = post_import(&app, &ctx.jwt, backup).await;
        assert_eq!(resp.status(), 200, "tour {tour} : l'import doit réussir");

        let apres = entrees_par_action(&pool).await;
        assert_eq!(
            anciennes(&apres),
            avant,
            "tour {tour} : aucune ancienne entrée ne doit être copiée (AC1)"
        );
        // AC4 : l'export et la restauration n'écrivent chacun qu'une entrée de
        // leur propre action ; une copie, au second tour, des entrées du premier
        // les ferait croître de plus (la partition « anciennes / écrites » ne le
        // verrait pas, vraie par construction).
        for action in ["admin.full_export", "admin.full_import"] {
            assert_eq!(
                apres.get(action).copied().unwrap_or(0)
                    - etat_avant.get(action).copied().unwrap_or(0),
                1,
                "tour {tour} : une seule entrée `{action}` neuve (AC4)"
            );
        }
        assert_eq!(
            entrees_reconnues(&pool).await,
            dans_l_archive,
            "tour {tour} : toutes les entrées de l'archive étaient déjà présentes (AC5bis)"
        );
    }
}

// ---------------------------------------------------------------------------
// Story 80-1a (AC-4) — les baux à l'import : sauvegarde sans baux, aller-retour
// ---------------------------------------------------------------------------

/// Pose par SQL direct deux fiches de bail de la société et trois lignes
/// d'historique ; la première porte tous les champs facultatifs.
async fn poser_baux(pool: &MySqlPool, biz: &Business) {
    let c = biz.ctx.company_id;
    let compte: i64 = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '3477', 'Produits des loyers', 'Revenue')",
    )
    .bind(c)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    // Story 80-1c (AC-4) : un bail au code « exclu » (chiffre 230), un bail sans
    // code.
    let mut tx = pool.begin().await.unwrap();
    let exclu = kesh_db::repositories::vat_codes::create_in_tx(
        &mut tx,
        c,
        &kesh_db::entities::VatCodeFields {
            code: "EXCLU-BAIL".into(),
            label: "Loyers exclus".into(),
            kind: kesh_core::accounting::vat_codes::VatCodeKind::Sale,
            form_box: Some(230),
            rate_category: None,
            methods: kesh_core::accounting::vat_codes::MethodSet::EFFECTIVE,
            deductible_pct: rust_decimal::Decimal::ONE_HUNDRED,
            active: true,
            reverse_charge: false,
            activity_id: None,
        },
    )
    .await
    .unwrap()
    .id;
    tx.commit().await.unwrap();
    let immeuble: i64 =
        sqlx::query("INSERT INTO buildings (company_id, name) VALUES (?, 'Immeuble des baux')")
            .bind(c)
            .execute(pool)
            .await
            .unwrap()
            .last_insert_id() as i64;
    let mut objets = Vec::new();
    for libelle in ["Appartement 3 pièces", "Place de parc"] {
        objets.push(
            sqlx::query("INSERT INTO building_units (building_id, label) VALUES (?, ?)")
                .bind(immeuble)
                .bind(libelle)
                .execute(pool)
                .await
                .unwrap()
                .last_insert_id() as i64,
        );
    }
    // Story 80-4b : un bail trimestriel payé par ordre permanent, ses charges « au
    // décompte », et un bail aux valeurs par défaut.
    let pleine: i64 = sqlx::query(
        "INSERT INTO leases (company_id, contact_id, unit_id, start_date, \
         fixed_term, end_date, due_terms, notice_months, termination_terms, reference_rate, \
         cpi_at_signature, last_adjustment_date, deposit_held, deposit_amount, deposit_bank, \
         deposit_date, remark, billing_months, billing_anchor_month, standing_order, \
         rent_account_id, vat_code_id, active) \
         VALUES (?, ?, ?, '2024-04-01', TRUE, '2027-03-31', \
         'payable d''avance', 3, 'fin de mois', 1.75, '107.1', '2025-04-01', TRUE, 4500.00, \
         'Banque cantonale', '2024-03-15', 'Clés remises', 3, 2, TRUE, ?, ?, TRUE)",
    )
    .bind(c)
    .bind(biz.contact_id)
    .bind(objets[0])
    .bind(compte)
    .bind(exclu)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let place: i64 = sqlx::query(
        "INSERT INTO leases (company_id, contact_id, unit_id, start_date, rent_account_id, \
         active) VALUES (?, ?, ?, '2025-01-01', ?, FALSE)",
    )
    .bind(c)
    .bind(biz.contact_id)
    .bind(objets[1])
    .bind(compte)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    for (bail, date, montant, regime) in [
        (pleine, "2024-04-01", "1500.00", "included"),
        (pleine, "2025-04-01", "1550.00", "statement"),
        (place, "2025-01-01", "120.00", "included"),
    ] {
        sqlx::query(
            "INSERT INTO lease_amounts (lease_id, valid_from, rent_amount, charges_regime) \
             VALUES (?, ?, ?, ?)",
        )
        .bind(bail)
        .bind(date)
        .bind(montant)
        .bind(regime)
        .execute(pool)
        .await
        .unwrap();
    }
}

/// Les baux et leurs lignes, chaque ligne rendue en JSON (tous les champs).
async fn baux_en_base(pool: &MySqlPool) -> (Vec<String>, Vec<String>) {
    let baux: Vec<String> = sqlx::query_scalar(
        "SELECT CAST(JSON_OBJECT('id', id, 'company_id', company_id, 'contact_id', contact_id, \
         'unit_id', unit_id, 'billing_months', billing_months, \
         'billing_anchor_month', billing_anchor_month, 'standing_order', standing_order, 'start_date', start_date, \
         'fixed_term', fixed_term, 'end_date', end_date, 'due_terms', due_terms, \
         'notice_months', notice_months, 'termination_terms', termination_terms, \
         'reference_rate', reference_rate, 'cpi_at_signature', cpi_at_signature, \
         'last_adjustment_date', last_adjustment_date, 'deposit_held', deposit_held, \
         'deposit_amount', deposit_amount, 'deposit_bank', deposit_bank, \
         'deposit_date', deposit_date, 'remark', remark, 'rent_account_id', rent_account_id, \
         'vat_code_id', vat_code_id, 'active', active, 'version', version) AS CHAR) \
         FROM leases ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let lignes: Vec<String> = sqlx::query_scalar(
        "SELECT CAST(JSON_OBJECT('id', id, 'lease_id', lease_id, 'valid_from', valid_from, \
         'rent_amount', rent_amount, 'charges_regime', charges_regime, \
         'charges_amount', charges_amount) AS CHAR) FROM lease_amounts ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    (baux, lignes)
}

/// AC-4 — une sauvegarde **sans** les deux tables des baux (forme de la
/// v0.24.1 : tables retirées du manifeste et des NDJSON) s'importe ; les baux
/// restent vides, même si la base en portait avant l'import (mutation M12 :
/// `leases` retirée des absences admises fait refuser l'import).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_leases_leaves_them_empty(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Sans baux").await;
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["keshVersion"] = Value::from("0.24.1");
    for table in ["leases", "lease_amounts", "lease_parties"] {
        assert!(
            manifest["tables"]
                .as_object_mut()
                .unwrap()
                .remove(table)
                .is_some(),
            "la sauvegarde courante porte {table}"
        );
        data.remove(table);
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);

    poser_baux(&pool, &biz).await;
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        baux_en_base(&pool).await,
        (Vec::new(), Vec::new()),
        "les baux sont vides après l'import d'une sauvegarde sans baux"
    );
}

/// AC-4 — une sauvegarde **avec** deux fiches (dont une archivée, l'autre
/// portant garantie, dates et taux) et trois lignes d'historique s'importe à
/// l'identique : export, base modifiée, import, valeurs comparées champ par
/// champ.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_leases_and_amounts(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Avec baux").await;
    poser_baux(&pool, &biz).await;
    let avant = baux_en_base(&pool).await;
    assert_eq!(
        (avant.0.len(), avant.1.len()),
        (2, 3),
        "montage : {avant:?}"
    );
    let backup = export_backup(&app, &biz.ctx.jwt).await;

    sqlx::query("DELETE FROM lease_amounts")
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        avant.0.iter().any(|b| !b.contains("\"vat_code_id\": null"))
            && avant.0.iter().any(|b| b.contains("\"vat_code_id\": null")),
        "montage : un bail codé et un bail sans code : {avant:?}"
    );
    assert!(
        avant.0.iter().any(|b| {
            [
                "\"billing_months\": 3",
                "\"billing_anchor_month\": 2",
                "\"standing_order\": 1",
            ]
            .iter()
            .all(|champ| b.contains(champ))
        }) && avant.1.iter().any(|a| a.contains("\"statement\"")),
        "montage : trimestre, ordre permanent, « au décompte » : {avant:?}"
    );
    // Story 80-1c : le code du bail est effacé avant l'import, qui le rétablit ;
    // Story 80-4b : la périodicité et l'ordre permanent aussi.
    sqlx::query(
        "UPDATE leases SET remark = 'changée', vat_code_id = NULL, billing_months = 1, \
         billing_anchor_month = 1, standing_order = FALSE, version = version + 1",
    )
    .execute(&pool)
    .await
    .unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(
        baux_en_base(&pool).await,
        avant,
        "aller-retour à l'identique"
    );
}

/// Story 80-5a (AC-3) — la facture trimestrielle d'un bail revient à l'identique, nature
/// de sa ligne et clé d'unicité engendrée comprises ; la colonne engendrée n'est pas dans
/// la sauvegarde. La même sauvegarde, privée des cinq colonnes (forme de la version
/// précédente), s'importe : le lien revient vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_lease_of_an_invoice(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Facture de loyer").await;
    poser_baux(&pool, &biz).await;
    let facture = validated_invoice(&pool, &biz).await;
    sqlx::query(
        "UPDATE invoices SET lease_id = (SELECT MIN(id) FROM leases), lease_kind = 'rent', \
         lease_period_start = '2026-02-01', lease_period_end = '2026-04-30' WHERE id = ?",
    )
    .bind(facture)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE invoice_lines SET lease_nature = 'rent' WHERE invoice_id = ?")
        .bind(facture)
        .execute(&pool)
        .await
        .unwrap();
    let colonnes = [
        ("invoices", "lease_id"),
        ("invoices", "lease_kind"),
        ("invoices", "lease_period_start"),
        ("invoices", "lease_period_end"),
        ("invoice_lines", "lease_nature"),
    ];
    async fn lues(pool: &MySqlPool, colonnes: &[(&str, &str)]) -> Vec<Vec<String>> {
        let mut v = Vec::new();
        for (table, colonne) in colonnes {
            v.push(valeurs_colonne(pool, table, colonne).await);
        }
        v.push(valeurs_colonne(pool, "invoices", "lease_rent_key").await);
        v
    }
    let avant = lues(&pool, &colonnes).await;
    assert!(
        avant.iter().all(|v| v.iter().any(|x| x != "<NULL>")),
        "montage : {avant:?}"
    );
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let resp = post_import(&app, &biz.ctx.jwt, backup.clone()).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(lues(&pool, &colonnes).await, avant, "aller-retour");

    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    let noms = manifest["tables"]["invoices"]["columnNames"].to_string();
    assert!(!noms.contains("lease_rent_key"), "{noms}");
    for (table, colonne) in colonnes {
        recrire_table(&mut manifest, &mut data, table, |o| {
            assert!(o.remove(colonne).is_some(), "montage : {table}.{colonne}");
        });
        strip_column(&mut manifest, table, colonne);
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let apres = lues(&pool, &colonnes).await;
    assert!(
        apres
            .iter()
            .all(|v| !v.is_empty() && v.iter().all(|x| x == "<NULL>")),
        "{apres:?}"
    );
}

// ---------------------------------------------------------------------------
// Story 80-4a (AC-14) — les immeubles et leurs objets à l'import
// ---------------------------------------------------------------------------

/// Pose par SQL direct un immeuble et un objet, tous les champs remplis, et un
/// second immeuble archivé, sans objet.
async fn poser_immeubles(pool: &MySqlPool, company_id: i64) {
    let lac = sqlx::query(
        "INSERT INTO buildings (company_id, name, address, version) \
         VALUES (?, 'Lac 4', 'Rue du Lac 4', 3)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query("INSERT INTO buildings (company_id, name, active) VALUES (?, 'Gare 1', FALSE)")
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO building_units (building_id, label, unit_usage, description, floor_area, \
         volume, active, version) \
         VALUES (?, 'Rez', 'commercial', 'deux places de parc', 85.50, 213.75, FALSE, 2)",
    )
    .bind(lac)
    .execute(pool)
    .await
    .unwrap();
}

/// Les immeubles et les objets, chaque ligne en JSON (tous les champs, sauf les
/// horodatages).
async fn immeubles_en_base(pool: &MySqlPool) -> (Vec<String>, Vec<String>) {
    let immeubles = sqlx::query_scalar(
        "SELECT CAST(JSON_OBJECT('id', id, 'company_id', company_id, 'name', name, \
         'address', address, 'active', active, 'version', version) AS CHAR) \
         FROM buildings ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let objets = sqlx::query_scalar(
        "SELECT CAST(JSON_OBJECT('id', id, 'building_id', building_id, 'label', label, \
         'unit_usage', unit_usage, 'description', description, 'floor_area', floor_area, \
         'volume', volume, 'active', active, 'version', version) AS CHAR) \
         FROM building_units ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    (immeubles, objets)
}

/// Une sauvegarde de la dernière version publiée (v0.29.0) ne porte aucune des
/// quatre tables de la migration des baux : elle s'importe, et les immeubles
/// posés entre-temps disparaissent (mutation M4).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_buildings_leaves_them_empty(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Sans immeubles").await;
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    manifest["keshVersion"] = Value::from("0.29.0");
    for table in [
        "leases",
        "lease_amounts",
        "lease_parties",
        "buildings",
        "building_units",
    ] {
        assert!(
            manifest["tables"]
                .as_object_mut()
                .unwrap()
                .remove(table)
                .is_some(),
            "la sauvegarde courante porte {table}"
        );
        data.remove(table);
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);

    poser_immeubles(&pool, biz.ctx.company_id).await;
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(immeubles_en_base(&pool).await, (Vec::new(), Vec::new()));
}

/// Une sauvegarde qui porte immeubles et objets les rend à l'identique.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_buildings_and_units(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Avec immeubles").await;
    poser_immeubles(&pool, biz.ctx.company_id).await;
    let avant = immeubles_en_base(&pool).await;
    assert_eq!((avant.0.len(), avant.1.len()), (2, 1), "{avant:?}");
    let backup = export_backup(&app, &biz.ctx.jwt).await;

    sqlx::query("DELETE FROM building_units")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE buildings SET name = CONCAT(name, ' bis'), address = NULL")
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(immeubles_en_base(&pool).await, avant);
}

// ---------------------------------------------------------------------------
// Story 80-6, lot B (AC-11) — la case « Gérer des loyers et des baux »
// ---------------------------------------------------------------------------

/// `companies.manages_leases`, lue en base.
async fn case_des_loyers(pool: &MySqlPool, company_id: i64) -> bool {
    sqlx::query_scalar("SELECT manages_leases FROM companies WHERE id = ?")
        .bind(company_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Pose la case en SQL direct.
async fn poser_la_case(pool: &MySqlPool, company_id: i64, valeur: bool) {
    sqlx::query("UPDATE companies SET manages_leases = ? WHERE id = ?")
        .bind(valeur)
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Une sauvegarde antérieure, sans la colonne, s'importe : la case revient **décochée**, même
/// si elle était cochée dans l'installation remplacée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_the_leases_setting_leaves_it_off(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Avant la case").await;
    let c = biz.ctx.company_id;
    poser_la_case(&pool, c, true).await;
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    recrire_table(&mut manifest, &mut data, "companies", |o| {
        o.remove("manages_leases")
            .expect("montage : la sauvegarde porte la colonne");
    });
    strip_column(&mut manifest, "companies", "manages_leases");
    let resp = post_import(&app, &biz.ctx.jwt, rezip_tout(&manifest, &data, &fichiers)).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert!(!case_des_loyers(&pool, c).await);
}

/// Aller-retour : cochée à l'export, la case revient cochée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_leases_setting(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Aller-retour de la case").await;
    let c = biz.ctx.company_id;
    poser_la_case(&pool, c, true).await;
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    poser_la_case(&pool, c, false).await;
    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert!(case_des_loyers(&pool, c).await);
}

// ---------------------------------------------------------------------------
// Story 116-3 (AC-9) — les personnes du bail à l'import
// ---------------------------------------------------------------------------

/// Pose par SQL les baux de [`poser_baux`] et un troisième, trois personnes sur le
/// premier, et les trois états de la solidarité.
async fn poser_personnes(pool: &MySqlPool, biz: &Business) {
    poser_baux(pool, biz).await;
    sqlx::query(
        "INSERT INTO leases (company_id, contact_id, unit_id, start_date, rent_account_id, active) \
         SELECT company_id, contact_id, unit_id, '2023-01-01', rent_account_id, FALSE \
         FROM leases ORDER BY id LIMIT 1",
    )
    .execute(pool)
    .await
    .unwrap();
    let baux: Vec<i64> = sqlx::query_scalar("SELECT id FROM leases ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap();
    for (bail, solidaire) in baux.iter().zip([Some(true), Some(false), None]) {
        sqlx::query("UPDATE leases SET family_home = ?, joint_liability = ? WHERE id = ?")
            .bind(solidaire == Some(true))
            .bind(solidaire)
            .bind(bail)
            .execute(pool)
            .await
            .unwrap();
    }
    for (nom, role) in [
        ("Anne Exemple", "tenant"),
        ("Garant SA", "guarantor"),
        ("Luc Exemple", "occupant"),
    ] {
        let contact = sqlx::query(
            "INSERT INTO contacts (company_id, contact_type, name) VALUES (?, 'Personne', ?)",
        )
        .bind(biz.ctx.company_id)
        .bind(nom)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id();
        sqlx::query("INSERT INTO lease_parties (lease_id, contact_id, role) VALUES (?, ?, ?)")
            .bind(baux[0])
            .bind(contact)
            .bind(role)
            .execute(pool)
            .await
            .unwrap();
    }
}

type Aides = Vec<(i64, bool, Option<bool>)>;

/// Les personnes, et les deux aide-mémoire de chaque bail.
async fn personnes_en_base(pool: &MySqlPool) -> (Vec<(i64, i64, i64, String)>, Aides) {
    (
        sqlx::query_as("SELECT id, lease_id, contact_id, role FROM lease_parties ORDER BY id")
            .fetch_all(pool)
            .await
            .unwrap(),
        sqlx::query_as("SELECT id, family_home, joint_liability FROM leases ORDER BY id")
            .fetch_all(pool)
            .await
            .unwrap(),
    )
}

/// Aller-retour à l'identique : trois personnes, trois états de la solidarité.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_round_trip_keeps_the_lease_parties(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Personnes").await;
    poser_personnes(&pool, &biz).await;
    let avant = personnes_en_base(&pool).await;
    assert_eq!(avant.0.len(), 3, "montage : {avant:?}");
    let etats: Vec<Option<bool>> = avant.1.iter().map(|a| a.2).collect();
    assert_eq!(etats, [Some(true), Some(false), None], "montage");
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    sqlx::query("DELETE FROM lease_parties")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE leases SET family_home = NOT family_home, joint_liability = TRUE")
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_import(&app, &biz.ctx.jwt, backup).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    assert_eq!(personnes_en_base(&pool).await, avant);
}

/// Une sauvegarde qui porte les baux, mais ni la table ni les deux colonnes : elle
/// s'importe, ses fiches sans personne et les aide-mémoire vides.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_import_of_a_backup_without_lease_parties_leaves_them_empty(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let biz = seed_business(&pool, "Sans personnes").await;
    poser_personnes(&pool, &biz).await;
    let backup = export_backup(&app, &biz.ctx.jwt).await;
    let (mut manifest, mut data, fichiers) = ouvrir_tout(&backup);
    assert!(
        manifest["tables"]
            .as_object_mut()
            .unwrap()
            .remove("lease_parties")
            .is_some(),
        "montage"
    );
    data.remove("lease_parties");
    for colonne in ["family_home", "joint_liability"] {
        recrire_table(&mut manifest, &mut data, "leases", |o| {
            assert!(o.remove(colonne).is_some(), "montage : {colonne}");
        });
        strip_column(&mut manifest, "leases", colonne);
    }
    let ancienne = rezip_tout(&manifest, &data, &fichiers);
    let resp = post_import(&app, &biz.ctx.jwt, ancienne).await;
    assert_eq!(resp.status(), 200, "{}", resp.text().await.unwrap());
    let (personnes, aides) = personnes_en_base(&pool).await;
    assert!(personnes.is_empty(), "{personnes:?}");
    assert_eq!(aides.len(), 3, "les baux, eux, reviennent");
    assert!(aides.iter().all(|a| !a.1 && a.2.is_none()), "{aides:?}");
}
