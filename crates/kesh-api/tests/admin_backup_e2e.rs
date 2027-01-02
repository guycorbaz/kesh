//! Tests E2E HTTP Story 17-3e — Round-trip d'intégration export ↔ import
//! complet d'installation (`.keshbackup`).
//!
//! **Périmètre (delta, pas duplication)** : ce fichier couvre le round-trip
//! **exhaustif sur données riches multi-tables** (équivalence per-table après
//! export→remplacement→import, login admin source, intégrité FK, audit
//! préservé). Les cas de **refus** (409 version / 400 SHA tamper / 400 format /
//! 400 schema-mismatch) et de **rollback transactionnel** sont déjà couverts par
//! `admin_full_import_e2e.rs` (Story 17-3c) et ne sont **pas ré-implémentés** ici.
//! La structure ZIP / manifest / SHA / streaming est couverte par
//! `admin_full_export_e2e.rs` (Story 17-3a).
//!
//! Le test Playwright double-instance Docker (use-case migration cross-instance)
//! est une **dette v0.3 documentée** — trop lourd pour le MVP ; ce test
//! d'intégration Rust couvre l'équivalence fonctionnelle de bout en bout.
//!
//! Pré-requis : MariaDB démarré (sqlx::test crée une DB éphémère par test).

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::backup::TABLES_TO_TRUNCATE;
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{
    Language, McpScope, McpScopes, McpServerSettingsUpdate, NewCompany, NewMcpKey, OrgType,
    SendValidation,
};
use kesh_db::repositories::{companies, mcp_keys, mcp_server_settings};
use kesh_db::test_fixtures::seed_accounting_company;
use reqwest::multipart;
use serde_json::Value;
use sqlx::MySqlPool;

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
    let config = test_config();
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

/// `COUNT(*)` par table applicative — **toutes** celles de `TABLES_TO_TRUNCATE`.
///
/// ⚠️ Ce commentaire annonçait « les 23 » alors que la liste en portait **38**.
/// Aucun test n'assertant ce nombre, la déclaration a dérivé de quinze sans que
/// rien ne rougisse. Elle ne porte plus de chiffre : la boucle parcourt la liste,
/// et c'est la liste qui fait foi. *(Relevé à la Story 25-2-c, qui y ajoute une
/// 39ᵉ table.)*
async fn table_counts(pool: &MySqlPool) -> BTreeMap<&'static str, i64> {
    let mut counts = BTreeMap::new();
    for &table in TABLES_TO_TRUNCATE {
        let c: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM `{table}`"
        )))
        .fetch_one(pool)
        .await
        .unwrap_or_else(|e| panic!("count {table}: {e}"));
        counts.insert(table, c);
    }
    counts
}

/// Story 32-5a (AC-a7) — peuple les deux tables du serveur MCP : une clé
/// active (dispensée, deux portées, dernière utilisation à la milliseconde),
/// une clé révoquée, et des réglages **serveur activé** aux trois listes non
/// vides. Écrit par les dépôts, puis horodaté à la main (`last_used_at`,
/// `revoked_at`) pour éprouver la milliseconde.
async fn seed_mcp(pool: &MySqlPool, company_id: i64, user_id: i64) {
    let mut tx = pool.begin().await.unwrap();
    let active = mcp_keys::create_in_tx(
        &mut tx,
        NewMcpKey {
            company_id,
            created_by_user_id: user_id,
            name: "Agent comptable".into(),
            key_hash: "a".repeat(64),
            scopes: McpScopes::new([McpScope::DocumentsRead, McpScope::BooksRead]).unwrap(),
            send_validation: SendValidation::Exempt,
            expires_at: Some(
                chrono::NaiveDate::from_ymd_opt(2999, 1, 1)
                    .unwrap()
                    .and_hms_milli_opt(12, 0, 0, 250)
                    .unwrap(),
            ),
        },
    )
    .await
    .unwrap();
    let revoked = mcp_keys::create_in_tx(
        &mut tx,
        NewMcpKey {
            company_id,
            created_by_user_id: user_id,
            name: "Ancienne clé".into(),
            key_hash: "b".repeat(64),
            scopes: McpScopes::new([McpScope::PromptsWrite]).unwrap(),
            send_validation: SendValidation::Required,
            expires_at: None,
        },
    )
    .await
    .unwrap();
    mcp_server_settings::save_in_tx(
        &mut tx,
        company_id,
        0,
        &McpServerSettingsUpdate {
            enabled: true,
            address_filter_enabled: false,
            allowed_networks: vec!["10.0.0.0/8".into(), "fd00::/8".into()],
            trusted_proxies: vec!["192.168.1.1/32".into()],
            allowed_origins: vec!["http://nas.local:3000".into()],
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    sqlx::query("UPDATE mcp_keys SET last_used_at = '2026-10-20 10:11:12.345' WHERE id = ?")
        .bind(active.id)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE mcp_keys SET revoked_at = '2026-10-21 08:09:10.678', version = version + 1 \
         WHERE id = ?",
    )
    .bind(revoked.id)
    .execute(pool)
    .await
    .unwrap();
}

/// Story tva1-3 (AC-14) — peuple les deux tables des réglages TVA : deux
/// inscriptions (l'une close, l'autre en cours) et deux années (l'une en mode
/// reçu avec son autorisation et ses deux conventions, l'autre en TDFN).
async fn seed_vat_settings(pool: &MySqlPool, company_id: i64) {
    sqlx::query(
        "INSERT INTO vat_registrations (company_id, registered_from, registered_to, vat_number, \
         version) VALUES (?, '2020-03-01', '2023-06-30', 'CHE109322551', 2), \
         (?, '2024-01-01', NULL, 'CHE109322551', 0)",
    )
    .bind(company_id)
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration, \
         received_authorized_on, afc_reference, prices_include_vat, round_payable_to_5ct, version) \
         VALUES (?, 2024, 'effective', 'quarterly', 'received', '2023-11-15', 'AFC-2023-77', \
         TRUE, TRUE, 3), \
         (?, 2025, 'net_tax_rate', 'half_yearly', 'agreed', NULL, NULL, FALSE, FALSE, 0)",
    )
    .bind(company_id)
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
}

/// Colonnes de `vat_registrations`, pour l'instantané.
const VAT_REGISTRATIONS_COLUMNS: [&str; 8] = [
    "id",
    "company_id",
    "registered_from",
    "registered_to",
    "vat_number",
    "version",
    "created_at",
    "updated_at",
];

/// Colonnes de `vat_years`, pour l'instantané.
const VAT_YEARS_COLUMNS: [&str; 13] = [
    "id",
    "company_id",
    "year",
    "method",
    "periodicity",
    "consideration",
    "received_authorized_on",
    "afc_reference",
    "prices_include_vat",
    "round_payable_to_5ct",
    "version",
    "created_at",
    "updated_at",
];

/// Instantané colonne par colonne d'une table, chaque cellule rendue en texte
/// par MariaDB (`CAST(… AS CHAR)` : les `DATETIME(3)` gardent leurs
/// millisecondes, les `JSON` leur texte exact).
async fn column_snapshot(
    pool: &MySqlPool,
    table: &str,
    columns: &[&str],
    order_by: &str,
) -> Vec<Vec<Option<String>>> {
    use sqlx::Row;
    let select = columns
        .iter()
        .map(|c| format!("CAST(`{c}` AS CHAR)"))
        .collect::<Vec<_>>()
        .join(", ");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {select} FROM `{table}` ORDER BY {order_by}"
    )))
    .fetch_all(pool)
    .await
    .unwrap_or_else(|e| panic!("instantané {table}: {e}"))
    .iter()
    .map(|row| {
        (0..columns.len())
            .map(|i| row.get::<Option<String>, _>(i))
            .collect()
    })
    .collect()
}

const MCP_KEYS_COLUMNS: [&str; 13] = [
    "id",
    "company_id",
    "created_by_user_id",
    "name",
    "key_hash",
    "scopes",
    "send_validation",
    "expires_at",
    "last_used_at",
    "revoked_at",
    "version",
    "created_at",
    "updated_at",
];

const MCP_SERVER_SETTINGS_COLUMNS: [&str; 8] = [
    "company_id",
    "enabled",
    "address_filter_enabled",
    "allowed_networks",
    "trusted_proxies",
    "allowed_origins",
    "version",
    "updated_at",
];

/// Export d'installation par HTTP ; rend les octets du `.keshbackup`.
async fn export_backup(app: &TestApp, jwt: &str) -> Vec<u8> {
    let resp = app
        .client
        .get(app.url("/api/v1/admin/full-export"))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "export → 200");
    resp.bytes().await.unwrap().to_vec()
}

/// Import d'installation par HTTP ; exige un 200.
async fn import_backup(app: &TestApp, jwt: &str, bytes: Vec<u8>) {
    let form = multipart::Form::new().part(
        "file",
        multipart::Part::bytes(bytes)
            .file_name("installation.keshbackup")
            .mime_str("application/octet-stream")
            .unwrap(),
    );
    let resp = app
        .client
        .post(app.url("/api/v1/admin/full-import"))
        .header("Authorization", format!("Bearer {jwt}"))
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "import → 200");
}

// ============================================================
// Story 32-5a (AC-a7) — les tables du serveur MCP font l'aller-retour
// ============================================================

/// Les deux lignes de chaque table MCP reviennent **identiques, colonne par
/// colonne** — portées, politique, `last_used_at` et `revoked_at` à la
/// milliseconde, listes JSON à l'identique — et un serveur **activé** dans la
/// sauvegarde l'est après l'import (hypothèse Q7, C-32-5-11). Entre l'export
/// et l'import, tout est altéré : clé active **révoquée** (revue P1, E2 — la
/// restauration rétablit l'état au moment de la sauvegarde, donc une clé
/// révoquée depuis redevient active, ce que le manuel dit), une clé créée
/// depuis, réglages vidés et désactivés ; l'import doit tout rendre, et la clé
/// créée depuis disparaît. Tue la mutation Ma6 (une colonne JSON rebindée mal
/// à l'import).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mcp_tables_roundtrip_column_by_column_and_enabled_server_stays_enabled(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    seed_mcp(&pool, seeded.company_id, seeded.admin_user_id).await;
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);

    let keys_before = column_snapshot(&pool, "mcp_keys", &MCP_KEYS_COLUMNS, "id").await;
    let settings_before = column_snapshot(
        &pool,
        "mcp_server_settings",
        &MCP_SERVER_SETTINGS_COLUMNS,
        "company_id",
    )
    .await;
    assert_eq!(keys_before.len(), 2, "deux clés au montage");
    assert_eq!(settings_before.len(), 1, "une ligne de réglages au montage");
    // Le montage porte bien ce que le test prétend éprouver (sans quoi la
    // comparaison passerait à vide sur ces valeurs).
    let active = &keys_before[0];
    assert_eq!(
        active[5].as_deref(),
        Some(r#"["books:read","documents:read"]"#),
        "portées stockées sous forme canonique"
    );
    assert_eq!(active[6].as_deref(), Some("exempt"));
    assert_eq!(active[8].as_deref(), Some("2026-10-20 10:11:12.345"));
    assert_eq!(
        keys_before[1][9].as_deref(),
        Some("2026-10-21 08:09:10.678")
    );
    assert_eq!(
        settings_before[0][1].as_deref(),
        Some("1"),
        "serveur activé"
    );
    assert!(
        settings_before[0][3]
            .as_deref()
            .unwrap()
            .contains("fd00::/8")
    );

    let backup = export_backup(&app, &jwt).await;

    // Altération entre l'export et l'import : la clé active est révoquée, une
    // clé neuve est créée.
    let revoked = sqlx::query(
        "UPDATE mcp_keys SET revoked_at = NOW(3), version = version + 1 WHERE key_hash = ?",
    )
    .bind("a".repeat(64))
    .execute(&pool)
    .await
    .unwrap()
    .rows_affected();
    assert_eq!(
        revoked, 1,
        "montage : la clé active est révoquée après l'export"
    );
    assert!(
        mcp_keys::find_active_auth_by_key_hash(&pool, &"a".repeat(64))
            .await
            .unwrap()
            .is_none(),
        "montage : la clé révoquée n'authentifie plus avant l'import"
    );
    sqlx::query(
        "INSERT INTO mcp_keys (company_id, created_by_user_id, name, key_hash, scopes) \
         VALUES (?, ?, 'créée depuis', ?, '[\"books:read\"]')",
    )
    .bind(seeded.company_id)
    .bind(seeded.admin_user_id)
    .bind("c".repeat(64))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE mcp_server_settings SET enabled = FALSE, allowed_networks = '[]', \
         trusted_proxies = '[]', allowed_origins = '[]', version = version + 1",
    )
    .execute(&pool)
    .await
    .unwrap();

    import_backup(&app, &jwt, backup).await;

    let keys_after = column_snapshot(&pool, "mcp_keys", &MCP_KEYS_COLUMNS, "id").await;
    let settings_after = column_snapshot(
        &pool,
        "mcp_server_settings",
        &MCP_SERVER_SETTINGS_COLUMNS,
        "company_id",
    )
    .await;
    assert_eq!(keys_after, keys_before, "mcp_keys : colonne par colonne");
    assert_eq!(
        settings_after, settings_before,
        "mcp_server_settings : colonne par colonne"
    );

    // Et par le dépôt : le serveur activé l'est encore (Q7), la clé active se
    // retrouve à l'authentification avec ses portées et sa politique.
    let settings = mcp_server_settings::get(&pool, seeded.company_id)
        .await
        .unwrap()
        .expect("réglages restaurés");
    assert!(
        settings.enabled,
        "un serveur activé dans la sauvegarde l'est après l'import"
    );
    let auth = mcp_keys::find_active_auth_by_key_hash(&pool, &"a".repeat(64))
        .await
        .unwrap()
        .expect("clé active restaurée");
    assert_eq!(
        auth.scopes.iter().collect::<Vec<_>>(),
        vec![McpScope::BooksRead, McpScope::DocumentsRead]
    );
    assert_eq!(auth.send_validation, SendValidation::Exempt);
    assert!(
        mcp_keys::find_active_auth_by_key_hash(&pool, &"b".repeat(64))
            .await
            .unwrap()
            .is_none(),
        "la clé révoquée avant l'export reste révoquée"
    );
    assert!(
        mcp_keys::find_active_auth_by_key_hash(&pool, &"c".repeat(64))
            .await
            .unwrap()
            .is_none(),
        "la clé créée après l'export disparaît avec l'import"
    );
}

// ============================================================
// Story 32-10a-i (AC-i13) — les prompts et leur historique font l'aller-retour
// ============================================================

const MCP_PROMPTS_COLUMNS: [&str; 7] = [
    "id",
    "company_id",
    "name",
    "is_standard",
    "version",
    "created_at",
    "updated_at",
];

const MCP_PROMPT_VERSIONS_COLUMNS: [&str; 13] = [
    "id",
    "prompt_id",
    "number",
    "origin",
    "state",
    "nature",
    "description",
    "body",
    "author_user_id",
    "author_mcp_key_id",
    "decided_by_user_id",
    "decided_at",
    "created_at",
];

/// Les deux tables des prompts, colonne par colonne.
async fn prompts_snapshot(pool: &MySqlPool) -> [Vec<Vec<Option<String>>>; 2] {
    [
        column_snapshot(pool, "mcp_prompts", &MCP_PROMPTS_COLUMNS, "id").await,
        column_snapshot(
            pool,
            "mcp_prompt_versions",
            &MCP_PROMPT_VERSIONS_COLUMNS,
            "id",
        )
        .await,
    ]
}

/// Story tva1-3 (AC-14) — les réglages TVA font l'aller-retour **colonne par
/// colonne** (dates, booléens, jetons d'énumération, versions et horodatages à
/// la milliseconde). Entre l'export et l'import, une inscription et une année
/// sont modifiées et une année ajoutée : l'import rend l'état de la sauvegarde.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn vat_settings_roundtrip_column_by_column(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    seed_vat_settings(&pool, seeded.company_id).await;
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);
    let snapshot = |pool: MySqlPool| async move {
        (
            column_snapshot(&pool, "vat_registrations", &VAT_REGISTRATIONS_COLUMNS, "id").await,
            column_snapshot(&pool, "vat_years", &VAT_YEARS_COLUMNS, "id").await,
        )
    };
    let before = snapshot(pool.clone()).await;
    assert_eq!(before.0.len(), 2, "deux inscriptions au montage");
    assert_eq!(before.1.len(), 2, "deux années au montage");
    // Le montage porte bien ce que le test éprouve.
    assert_eq!(before.0[1][3], None, "inscription en cours");
    assert_eq!(before.1[0][5].as_deref(), Some("received"));
    assert_eq!(before.1[0][6].as_deref(), Some("2023-11-15"));
    assert_eq!(before.1[0][8].as_deref(), Some("1"));
    assert_eq!(before.1[1][3].as_deref(), Some("net_tax_rate"));

    let backup = export_backup(&app, &jwt).await;
    sqlx::query("UPDATE vat_registrations SET registered_to = '2030-12-31', version = version + 1")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE vat_years SET prices_include_vat = FALSE, version = version + 1")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
         VALUES (?, 2026, 'effective', 'monthly', 'agreed')",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();

    import_backup(&app, &jwt, backup).await;
    assert_eq!(
        snapshot(pool.clone()).await,
        before,
        "réglages TVA : colonne par colonne"
    );
}

/// Les prompts et **tout leur historique** — une version `standard` amorcée,
/// une version d'administrateur, un retrait, une proposition d'agent à
/// valider, une refusée, une approuvée, toutes écrites par le dépôt —
/// reviennent **égaux ligne pour ligne, colonne pour colonne** (identifiants,
/// numéros, origines, états, natures, textes, auteurs, décisions, dates à la
/// milliseconde). Entre l'export et l'import, trois écritures par le dépôt —
/// une version d'administrateur ajoutée, la proposition à valider refusée, un
/// prompt neuf — doivent **disparaître**. L'import **n'amorce pas** : il
/// restaure (AC-i11, validation P4 H3). Tue la mutation Mi13 sous ses deux
/// formes (table sautée au vidage et à l'insertion, ou à l'insertion seule).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn prompts_roundtrip_ligne_pour_ligne(pool: MySqlPool) {
    use kesh_db::entities::mcp_prompt::{Contenu, PLAFOND_A_VALIDER};
    use kesh_db::entities::mcp_prompt_standards::STANDARDS;
    use kesh_db::repositories::mcp_prompts as depot;

    let app = spawn_app(pool.clone()).await;
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let (c, u) = (seeded.company_id, seeded.admin_user_id);
    let jwt = forge_jwt(u, "Admin", c);
    let mut tx = pool.begin().await.unwrap();
    let cle = mcp_keys::create_in_tx(
        &mut tx,
        NewMcpKey {
            company_id: c,
            created_by_user_id: u,
            name: "Agent rédacteur".into(),
            key_hash: "d".repeat(64),
            scopes: McpScopes::new([McpScope::PromptsWrite]).unwrap(),
            send_validation: SendValidation::Required,
            expires_at: None,
        },
    )
    .await
    .unwrap()
    .id;
    tx.commit().await.unwrap();

    // Montage, par le dépôt seul.
    depot::amorcer_standards(&pool, STANDARDS).await.unwrap();
    let standard: (i64, i32) = sqlx::query_as(
        "SELECT id, version FROM mcp_prompts WHERE name = 'kesh-assistant' AND company_id = ?",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    depot::ajouter_version_admin_in_tx(
        &mut tx,
        c,
        standard.0,
        standard.1,
        u,
        &Contenu::Texte {
            description: "Assistant de l'administrateur.".into(),
            texte: "PIEGE_ADMIN_3210A — « accents » et 🙂.".into(),
        },
    )
    .await
    .unwrap();
    let retire = depot::creer_prompt_admin_in_tx(&mut tx, c, u, "retire", "D.", "T.")
        .await
        .unwrap();
    depot::ajouter_version_admin_in_tx(&mut tx, c, retire.prompt_id, 1, u, &Contenu::Retrait)
        .await
        .unwrap();
    for (nom, texte) in [
        ("agent-attente", "PIEGE_PENDING_3210A"),
        ("agent-refuse", "Refusé."),
        ("agent-approuve", "Approuvé."),
    ] {
        depot::proposer_version_agent_in_tx(
            &mut tx,
            c,
            cle,
            nom,
            "Proposé.",
            texte,
            PLAFOND_A_VALIDER,
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
    for (nom, approuver) in [("agent-refuse", false), ("agent-approuve", true)] {
        let id: i64 =
            sqlx::query_scalar("SELECT id FROM mcp_prompts WHERE name = ? AND company_id = ?")
                .bind(nom)
                .bind(c)
                .fetch_one(&pool)
                .await
                .unwrap();
        let mut tx = pool.begin().await.unwrap();
        if approuver {
            depot::approuver_in_tx(&mut tx, c, id, 1, 1, u)
                .await
                .unwrap();
        } else {
            depot::refuser_in_tx(&mut tx, c, id, 1, 1, u).await.unwrap();
        }
        tx.commit().await.unwrap();
    }
    // Témoin : un second amorçage n'écrit rien.
    let avant_amorcage = prompts_snapshot(&pool).await;
    depot::amorcer_standards(&pool, STANDARDS).await.unwrap();
    assert_eq!(prompts_snapshot(&pool).await, avant_amorcage);

    let exporte = prompts_snapshot(&pool).await;
    let servis_avant = depot::en_vigueur_par_societe(&pool, c).await.unwrap();
    assert!(
        !exporte[0].is_empty() && !exporte[1].is_empty(),
        "montage peuplé"
    );
    let etats: std::collections::BTreeSet<_> = exporte[1]
        .iter()
        .map(|l| (l[3].clone(), l[4].clone(), l[5].clone()))
        .collect();
    for attendu in [
        ("standard", "approved", "text"),
        ("admin", "approved", "text"),
        ("admin", "approved", "withdrawal"),
        ("agent", "pending", "text"),
        ("agent", "refused", "text"),
        ("agent", "approved", "text"),
    ] {
        let a = (
            Some(attendu.0.to_string()),
            Some(attendu.1.to_string()),
            Some(attendu.2.to_string()),
        );
        assert!(etats.contains(&a), "montage : {attendu:?}");
    }

    let backup = export_backup(&app, &jwt).await;

    // Trois écritures par le dépôt entre l'export et l'import.
    let standard_v: i32 = sqlx::query_scalar("SELECT version FROM mcp_prompts WHERE id = ?")
        .bind(standard.0)
        .fetch_one(&pool)
        .await
        .unwrap();
    let attente: i64 =
        sqlx::query_scalar("SELECT id FROM mcp_prompts WHERE name = 'agent-attente'")
            .fetch_one(&pool)
            .await
            .unwrap();
    let mut tx = pool.begin().await.unwrap();
    depot::ajouter_version_admin_in_tx(
        &mut tx,
        c,
        standard.0,
        standard_v,
        u,
        &Contenu::Texte {
            description: "Après l'export.".into(),
            texte: "PIEGE_APRES_EXPORT_3210A".into(),
        },
    )
    .await
    .unwrap();
    depot::refuser_in_tx(&mut tx, c, attente, 1, 1, u)
        .await
        .unwrap();
    depot::creer_prompt_admin_in_tx(&mut tx, c, u, "neuf-apres-export", "D.", "T.")
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_ne!(
        prompts_snapshot(&pool).await,
        exporte,
        "témoin : l'état modifié diffère de l'état exporté"
    );

    import_backup(&app, &jwt, backup).await;

    let restaure = prompts_snapshot(&pool).await;
    assert_eq!(restaure[0], exporte[0], "mcp_prompts : ligne pour ligne");
    assert_eq!(
        restaure[1], exporte[1],
        "mcp_prompt_versions : ligne pour ligne"
    );
    assert_eq!(
        depot::en_vigueur_par_societe(&pool, c).await.unwrap(),
        servis_avant,
        "les versions en vigueur d'avant l'export"
    );
}

// ============================================================
// AC22 — round-trip exhaustif sur données riches
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_roundtrip_rich_dataset_preserves_all_tables(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;

    // 1. Seed riche multi-tables (companies/users/fiscal_years/accounts/
    //    company_invoice_settings/vat_rates + contacts/products).
    let seeded = seed_accounting_company(&pool)
        .await
        .expect("seed accounting");
    kesh_db::test_fixtures::seed_contact_and_product(&pool, seeded.company_id)
        .await
        .expect("seed contact+product");
    // Story 32-5a (AC-a7) : les deux tables du serveur MCP, peuplées, pour que
    // l'équivalence ne passe pas à vide sur elles.
    seed_mcp(&pool, seeded.company_id, seeded.admin_user_id).await;
    // Story tva1-3 (AC-14) : les deux tables des réglages TVA, peuplées.
    seed_vat_settings(&pool, seeded.company_id).await;

    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);

    // 2. Baseline : COUNT(*) par table AVANT export.
    let baseline = table_counts(&pool).await;
    // Sanity : plusieurs tables non vides (le round-trip est significatif).
    let populated = baseline.values().filter(|&&c| c > 0).count();
    assert!(
        populated >= 6,
        "le seed riche doit peupler ≥ 6 tables, got {populated} : {baseline:?}"
    );
    // Équivalence NON-TRIVIALE (review P1) : les 12 tables peuplées par le seed
    // (8, puis les deux du serveur MCP à la Story 32-5a, puis les deux des
    // réglages TVA à la Story tva1-3)
    // doivent avoir un baseline > 0, sinon `after == baseline` serait vacuement
    // `0 == 0`. Les autres tables (journal/bank/invoices) restent vides — leur
    // sérialisation par type est couverte par les tests unitaires de
    // `kesh-db/src/backup.rs` (peupler les 23 tables = enhancement v0.3).
    for t in [
        "companies",
        "users",
        "fiscal_years",
        "accounts",
        "company_invoice_settings",
        "vat_rates",
        "contacts",
        "products",
        "mcp_keys",
        "mcp_server_settings",
        "vat_registrations",
        "vat_years",
    ] {
        assert!(
            baseline[t] > 0,
            "le seed doit peupler '{t}' pour une équivalence non-triviale (baseline={})",
            baseline[t]
        );
    }
    // Fidélité de VALEUR (pas seulement de count, review P1) : snapshot des
    // DECIMAL `vat_rates.rate` avant export pour vérifier le round-trip EXACT
    // (anti-arrondi binaire — la régression classique du bind f64).
    let vat_before: Vec<String> =
        sqlx::query_scalar("SELECT CAST(rate AS CHAR) FROM vat_rates ORDER BY rate DESC, label")
            .fetch_all(&pool)
            .await
            .unwrap();

    // 3. Export via GET /admin/full-export (JWT admin seedé).
    let export_resp = app
        .client
        .get(app.url("/api/v1/admin/full-export"))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap();
    assert_eq!(export_resp.status(), 200, "export → 200");
    let backup_bytes = export_resp.bytes().await.unwrap().to_vec();
    assert_eq!(&backup_bytes[0..4], &[0x50, 0x4b, 0x03, 0x04], "ZIP valide");

    // 4. Mutation entre export et import : company « Ghost » (doit disparaître
    //    après le restore — preuve du remplacement).
    let ghost_id = companies::create(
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
    let ghost_present: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies WHERE id = ?")
        .bind(ghost_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(ghost_present, 1, "Ghost présente avant import");

    // 5. Import via POST /admin/full-import (multipart, JWT admin).
    let form = multipart::Form::new().part(
        "file",
        multipart::Part::bytes(backup_bytes)
            .file_name("installation.keshbackup")
            .mime_str("application/octet-stream")
            .unwrap(),
    );
    let import_resp = app
        .client
        .post(app.url("/api/v1/admin/full-import"))
        .header("Authorization", format!("Bearer {jwt}"))
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(import_resp.status(), 200, "import → 200");
    let body: Value = import_resp.json().await.unwrap();
    assert_eq!(body["sessionInvalidated"], true);
    assert_eq!(body["backupCreated"], true);

    // 6. Équivalence per-table : chaque COUNT == baseline (Ghost supprimée,
    //    tout restauré exactement, fidélité de sérialisation prouvée).
    let after = table_counts(&pool).await;
    for &table in TABLES_TO_TRUNCATE {
        // `audit_log` et `onboarding_state` ont des invariants DC dédiés
        // (vérifiés juste après) → exclues de l'équivalence stricte.
        if table == "audit_log" || table == "onboarding_state" {
            continue;
        }
        assert_eq!(
            after[table], baseline[table],
            "table '{table}' : {} après import != {} baseline (équivalence stricte)",
            after[table], baseline[table]
        );
    }
    // ⛔ `audit_log` : **FUSIONNÉE, non remplacée** — Story 25-1a (#376).
    //
    // L'ancienne assertion était `baseline + 1` : la table était effacée, celle du
    // backup restaurée, puis `admin.full_import` ajoutée. Elle rend désormais **2**,
    // et l'écart dit exactement ce que la story a changé : la trace de l'EXPORT —
    // `admin.full_export`, émise APRÈS que `baseline` a été relevé — **survit
    // maintenant à l'import**. Auparavant, importer effaçait la preuve qu'on avait
    // exporté.
    //
    // ⚠️ On assert les ACTIONS et non un compte : un compte se périme dès qu'une
    // opération tracée s'ajoute au scénario, et l'invariant à tenir n'est pas
    // « combien » mais « rien n'a disparu ».
    let actions: Vec<String> = sqlx::query_scalar("SELECT action FROM audit_log ORDER BY id")
        .fetch_all(&pool)
        .await
        .expect("actions audit après import");
    assert!(
        actions.iter().any(|a| a == "admin.full_export"),
        "la trace de l'export doit SURVIVRE à l'import — c'est le blanchiment que \
         la Story 25-1a ferme ; got {actions:?}"
    );
    assert!(
        actions.iter().any(|a| a == "admin.full_import"),
        "l'import doit se tracer lui-même ; got {actions:?}"
    );
    assert!(
        after["audit_log"] > baseline["audit_log"],
        "la piste ne DIMINUE jamais : {} après import, {} au baseline",
        after["audit_log"],
        baseline["audit_log"]
    );
    // `onboarding_state` (DC11) : exclue du restore puis **forcée à l'état
    // terminé** (`step_completed == 8`, valeur post-finalize) car le dataset
    // restauré est éligible (company non-stub + admin). La row est créée si
    // absente (seed = 0 row). On assert la valeur EXACTE (review P1 : `>= 7`
    // laisserait passer une régression mettant 7 = « finalize en cours »).
    let onb_step: Option<i32> =
        sqlx::query_scalar("SELECT step_completed FROM onboarding_state LIMIT 1")
            .fetch_optional(&pool)
            .await
            .unwrap();
    assert_eq!(
        onb_step,
        Some(8),
        "onboarding_state doit être forcée done (step_completed == 8, DC11), got {onb_step:?}"
    );

    // Fidélité DECIMAL end-to-end (review P1) : les taux TVA round-trippent
    // EXACTEMENT (mêmes strings « 8.10 »/« 0.00 » qu'avant export).
    let vat_after: Vec<String> =
        sqlx::query_scalar("SELECT CAST(rate AS CHAR) FROM vat_rates ORDER BY rate DESC, label")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        vat_after, vat_before,
        "round-trip DECIMAL vat_rates.rate doit être exact (anti-arrondi)"
    );
    let ghost_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies WHERE id = ?")
        .bind(ghost_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        ghost_after, 0,
        "Ghost doit avoir été supprimée par le restore"
    );
}

// ============================================================
// AC22 — login admin source possible après restore
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_roundtrip_source_admin_can_login_after_import(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);

    let export = app
        .client
        .get(app.url("/api/v1/admin/full-export"))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap();
    assert_eq!(export.status(), 200, "export → 200");
    let backup_bytes = export.bytes().await.unwrap().to_vec();

    let form = multipart::Form::new().part(
        "file",
        multipart::Part::bytes(backup_bytes)
            .file_name("installation.keshbackup")
            .mime_str("application/octet-stream")
            .unwrap(),
    );
    let import_resp = app
        .client
        .post(app.url("/api/v1/admin/full-import"))
        .header("Authorization", format!("Bearer {jwt}"))
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(import_resp.status(), 200);

    // Login avec les identifiants de l'admin SOURCE (admin/admin123, cf.
    // test_fixtures::ADMIN_PASSWORD_HASH) → prouve la fidélité de
    // users.password_hash + la restauration des users + FK users→companies.
    let login = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&serde_json::json!({ "username": "admin", "password": "admin123" }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        login.status(),
        200,
        "login admin source (admin/admin123) doit réussir après restore"
    );
}

// ============================================================
// AC22 — intégrité FK + audit préservé / entrée import présente
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn full_roundtrip_fk_integrity_and_audit_after_import(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let jwt = forge_jwt(seeded.admin_user_id, "Admin", seeded.company_id);

    let audit_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&pool)
        .await
        .unwrap();

    let export = app
        .client
        .get(app.url("/api/v1/admin/full-export"))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap();
    assert_eq!(export.status(), 200, "export → 200");
    let backup_bytes = export.bytes().await.unwrap().to_vec();
    let form = multipart::Form::new().part(
        "file",
        multipart::Part::bytes(backup_bytes)
            .file_name("installation.keshbackup")
            .mime_str("application/octet-stream")
            .unwrap(),
    );
    assert_eq!(
        app.client
            .post(app.url("/api/v1/admin/full-import"))
            .header("Authorization", format!("Bearer {jwt}"))
            .multipart(form)
            .send()
            .await
            .unwrap()
            .status(),
        200
    );

    // FK : company_invoice_settings.default_receivable_account_id pointe sur un
    // accounts.id réel restauré. On compare le COUNT joint au COUNT total de la
    // table → **TOUTES** les rows ont une FK valide (review P1 : le restore se
    // fait sous FOREIGN_KEY_CHECKS=0, donc une FK pendante pourrait commiter ;
    // `>= 1` la masquerait, `== total` la détecte).
    let settings_total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM company_invoice_settings")
        .fetch_one(&pool)
        .await
        .unwrap();
    let settings_fk_ok: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM company_invoice_settings cis \
         INNER JOIN accounts a ON a.id = cis.default_receivable_account_id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(settings_total >= 1, "le seed crée company_invoice_settings");
    assert_eq!(
        settings_fk_ok, settings_total,
        "TOUTES les company_invoice_settings.default_receivable_account_id doivent pointer sur un account restauré (pas de FK pendante)"
    );

    // FK : fiscal_years → companies (toutes les rows, pas seulement ≥ 1).
    let fy_total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM fiscal_years")
        .fetch_one(&pool)
        .await
        .unwrap();
    let fy_fk_ok: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM fiscal_years fy \
         INNER JOIN companies c ON c.id = fy.company_id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(fy_total >= 1, "le seed crée un fiscal_year");
    assert_eq!(
        fy_fk_ok, fy_total,
        "TOUS les fiscal_years.company_id doivent référencer une company restaurée"
    );

    // Audit : l'entrée admin.full_import (post-restore) est présente, et le
    // total a augmenté (historique source préservé + nouvelle entrée).
    let import_audit: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'admin.full_import' AND entity_type = 'installation'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        import_audit, 1,
        "une entrée audit admin.full_import attendue"
    );

    let audit_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(
        audit_after > audit_before,
        "audit_log post-import ({audit_after}) doit inclure l'entrée import (baseline {audit_before})"
    );
}
