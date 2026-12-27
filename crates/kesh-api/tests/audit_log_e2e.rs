//! Story 25-1c-a (#378) — tests HTTP des trois routes du journal d'audit.
//!
//! ⛔ **L'application est montée en `de-CH` et la société est en
//! `accounting_language` FRANÇAISE.** Ce n'est pas un détail de montage : c'est
//! le seul dispositif qui fasse rougir une implémentation qui lirait la langue
//! **comptable** au lieu de celle de l'interface. Les deux langues concordant,
//! le test passerait au vert sur un code faux.
//!
//! ⚠️ `init_error_i18n` écrit un état **global au processus** : tout test qui
//! monte une application prend `verrou_i18n()` d'abord.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::audit_labels::{ACTIONS, ENTITY_TYPES};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::{Language, NewCompany, NewUser, OrgType, Role};
use kesh_db::repositories::{audit_log, companies, users};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

static VERROU_I18N: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();

async fn verrou_i18n() -> tokio::sync::MutexGuard<'static, ()> {
    VERROU_I18N
        .get_or_init(|| tokio::sync::Mutex::new(()))
        .lock()
        .await
}

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    fn url(&self, chemin: &str) -> String {
        format!("{}{}", self.base_url, chemin)
    }

    /// `GET` avec le jeton porté en `Authorization: Bearer`.
    async fn get(&self, chemin: &str, jeton: &str) -> reqwest::Response {
        self.client
            .get(self.url(chemin))
            .header("Authorization", format!("Bearer {jeton}"))
            .send()
            .await
            .expect("requête")
    }

    /// `GET` sans aucun en-tête d'autorisation.
    async fn get_anonyme(&self, chemin: &str) -> reqwest::Response {
        self.client
            .get(self.url(chemin))
            .send()
            .await
            .expect("requête")
    }
}

/// Les trois routes, pour les boucles de refus — aucune n'a le droit d'être
/// oubliée : l'export et le vocabulaire sont des chemins d'extraction au même
/// titre que la liste.
const LES_TROIS_ROUTES: [&str; 3] = [
    "/api/v1/audit-log",
    "/api/v1/audit-log/vocabulary",
    "/api/v1/audit-log/export.csv",
];

fn config_de_test() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "admin123".to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

/// Monte l'application **en allemand**.
async fn spawn_app_de(pool: MySqlPool) -> TestApp {
    let config = config_de_test().with_locale(kesh_i18n::Locale::DeCh);
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = Arc::new(catalogues_charges());
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);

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

    TestApp {
        base_url: format!("http://{addr}"),
        client: reqwest::Client::new(),
    }
}

fn forge_jwt(user_id: i64, role: &str, company_id: i64) -> String {
    let maintenant = Utc::now().timestamp();
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        company_id,
        iat: maintenant,
        exp: maintenant + 3600,
    };
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
    )
    .unwrap()
}

fn role_str(role: Role) -> &'static str {
    match role {
        Role::Admin => "Admin",
        Role::Comptable => "Comptable",
        Role::Consultation => "Consultation",
    }
}

struct Ctx {
    company_id: i64,
    user_id: i64,
    jeton: String,
}

/// Société + utilisateur d'un rôle donné.
///
/// ⚠️ `accounting_language` est **française** à dessein, l'interface étant
/// allemande : c'est l'écart qui rend le test capable de détecter une lecture de
/// la mauvaise langue.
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

    Ctx {
        jeton: forge_jwt(user_id, role_str(role), company_id),
        company_id,
        user_id,
    }
}

/// Écrit une entrée par le chemin de production.
async fn ecrire_entree(pool: &MySqlPool, user_id: i64, action: &str, type_entite: &str, id: i64) {
    let mut tx = pool.begin().await.unwrap();
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::user(user_id, action, type_entite, id, None),
    )
    .await
    .expect("écriture d'une entrée d'audit");
    tx.commit().await.unwrap();
}

/// Pose `actor_label` — il n'est pas choisi par l'appelant en production (c'est
/// un sous-SELECT), mais le test doit pouvoir y placer une formule.
async fn poser_actor_label(pool: &MySqlPool, id_entree: i64, etiquette: &str) {
    sqlx::query("UPDATE audit_log SET actor_label = ? WHERE id = ?")
        .bind(etiquette)
        .bind(id_entree)
        .execute(pool)
        .await
        .unwrap();
}

async fn dernier_id(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT MAX(id) FROM audit_log")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn compter_entrees(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM audit_log")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Une clé API `read` créée par un **Admin** : le cas le plus favorable au
/// refus qu'on veut prouver.
async fn cle_api_read(app: &TestApp, ctx: &Ctx) -> String {
    let resp = app
        .client
        .post(app.url("/api/v1/settings/api-keys"))
        .header("Authorization", format!("Bearer {}", ctx.jeton))
        .json(&json!({ "name": "clé de test", "scope": "read" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201, "création de la clé de test");
    let corps: Value = resp.json().await.unwrap();
    corps["key"].as_str().unwrap().to_string()
}

async fn code_erreur(resp: reqwest::Response) -> String {
    let statut = resp.status();
    let corps: Value = resp
        .json()
        .await
        .unwrap_or_else(|e| panic!("corps JSON attendu (statut {statut}) : {e}"));
    corps["error"]["code"]
        .as_str()
        .unwrap_or_else(|| panic!("error.code attendu, reçu {corps}"))
        .to_string()
}

// ===========================================================================
// Refus — sur les TROIS routes
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sans_jeton_les_trois_routes_repondent_401(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let app = spawn_app_de(pool).await;

    for route in LES_TROIS_ROUTES {
        let resp = app.get_anonyme(route).await;
        assert_eq!(resp.status(), 401, "{route} sans jeton");
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_role_consultation_est_refuse_sur_les_trois_routes(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "consult", Role::Consultation).await;
    let app = spawn_app_de(pool).await;

    for route in LES_TROIS_ROUTES {
        let resp = app.get(route, &ctx.jeton).await;
        assert_eq!(
            resp.status(),
            403,
            "{route} doit refuser le rôle Consultation"
        );
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_cle_api_est_refusee_sur_les_trois_routes(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "admin_pat", Role::Admin).await;
    let app = spawn_app_de(pool).await;
    let cle = cle_api_read(&app, &ctx).await;

    for route in LES_TROIS_ROUTES {
        let resp = app.get(route, &cle).await;
        assert_eq!(resp.status(), 403, "{route} doit refuser une clé API");
        assert_eq!(
            code_erreur(resp).await,
            "API_KEY_MANAGEMENT_FORBIDDEN",
            "{route} — le code du refus"
        );
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn comptable_et_admin_sont_acceptes_sur_les_trois_routes(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let comptable = seed_role(&pool, "comptable", Role::Comptable).await;
    let admin = seed_role(&pool, "admin", Role::Admin).await;
    let app = spawn_app_de(pool).await;

    for (nom, ctx) in [("Comptable", &comptable), ("Admin", &admin)] {
        for route in LES_TROIS_ROUTES {
            let resp = app.get(route, &ctx.jeton).await;
            assert_eq!(resp.status(), 200, "{nom} sur {route}");
        }
    }
}

// ===========================================================================
// Validation des paramètres
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_parametres_invalides_sont_refuses_en_400(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "valid", Role::Comptable).await;
    let app = spawn_app_de(pool).await;

    // ⛔ Le `+` est écrit `%2B`. Écrit en clair, `form_urlencoded` le décode en
    // ESPACE : la valeur échoue alors au FORMAT, et le test ne sonde plus la
    // PLAGE — il passerait au vert sans rien prouver de la borne.
    //
    // Story 31-5 (#469, AC12) — chaque cas porte la clé du refus attendu et ses
    // variables : le message rendu doit ÉGALER le rendu `de-CH` de la clé (langue
    // de l'installation) et DIFFÉRER du rendu `fr-CH` (une valeur allemande restée
    // copie du français serait attrapée). Valeurs calculées depuis le catalogue
    // chargé, marques d'isolation retirées — aucun texte allemand codé en dur.
    type Cas = (
        &'static str,
        &'static str,
        &'static [(&'static str, &'static str)],
    );
    const FORMAT: &str = "audit-log-query-error-date-invalid";
    const PLAGE: &str = "audit-log-query-error-date-out-of-range";
    let cas: [Cas; 12] = [
        ("?dateFrom=pas-une-date", FORMAT, &[("field", "dateFrom")]),
        // Story 32-1a (#716, E5) — deux dates invalides : l'ordre d'évaluation
        // est figé, `dateFrom` d'abord.
        (
            "?dateFrom=pas-une-date&dateTo=pas-une-date",
            FORMAT,
            &[("field", "dateFrom")],
        ),
        // Story 32-1a (#716, E5) — la borne d'`entityType` (32), distincte de
        // celle d'`action` (64) : 33 caractères sont refusés.
        (
            "?entityType=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "audit-log-query-error-code-too-long",
            &[("field", "entityType"), ("max", "32")],
        ),
        (
            "?dateFrom=2026-02-01&dateTo=2026-01-01",
            "audit-log-query-error-date-range-inverted",
            &[],
        ),
        (
            "?entityId=42",
            "audit-log-query-error-entity-id-without-type",
            &[],
        ),
        (
            "?entityType=contact&entityId=0",
            "audit-log-query-error-entity-id-not-positive",
            &[],
        ),
        (
            "?action=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "audit-log-query-error-code-too-long",
            &[("field", "action"), ("max", "64")],
        ),
        ("?dateTo=%2B262142-12-31", PLAGE, &[("field", "dateTo")]),
        ("?dateFrom=%2B262142-12-31", PLAGE, &[("field", "dateFrom")]),
        ("?dateFrom=-0001-01-01", PLAGE, &[("field", "dateFrom")]),
        ("?dateFrom=0999-12-31", PLAGE, &[("field", "dateFrom")]),
        ("?dateTo=0999-12-31", PLAGE, &[("field", "dateTo")]),
    ];
    let catalogues = catalogues_charges();
    let rendu = |locale: kesh_i18n::Locale, cle: &str, vars: &[(&str, &str)]| {
        let mut args = kesh_i18n::FluentArgs::new();
        for (nom, valeur) in vars {
            args.set(*nom, valeur.to_string());
        }
        let args = (!vars.is_empty()).then_some(&args);
        catalogues
            .format(&locale, cle, args)
            .replace(['\u{2068}', '\u{2069}'], "")
    };

    for (suffixe, cle, vars) in cas {
        let resp = app
            .get(&format!("/api/v1/audit-log{suffixe}"), &ctx.jeton)
            .await;
        assert_eq!(resp.status(), 400, "attendu 400 pour {suffixe}");
        let corps: Value = resp.json().await.unwrap();
        assert_eq!(
            corps["error"]["code"], "VALIDATION_ERROR",
            "code du refus pour {suffixe}"
        );
        let message = corps["error"]["message"].as_str().unwrap_or_default();
        let attendu_de = rendu(kesh_i18n::Locale::DeCh, cle, vars);
        let rendu_fr = rendu(kesh_i18n::Locale::FrCh, cle, vars);
        assert_eq!(
            message, attendu_de,
            "message de {suffixe} : clé {cle} en de-CH"
        );
        assert_ne!(
            message, rendu_fr,
            "message de {suffixe} : la valeur de-CH de {cle} n'est pas le français"
        );
    }
}

/// Les catalogues de l'application — le seul chargement du fichier : `spawn_app_de`
/// et les tests qui calculent un rendu attendu passent par lui (Story 32-1a, #716, B2).
fn catalogues_charges() -> kesh_i18n::I18nBundle {
    kesh_i18n::I18nBundle::load(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("kesh-i18n/locales")
            .as_path(),
    )
    .expect("charger les catalogues")
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_date_hors_plage_est_refusee_pour_la_plage_et_non_le_format(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "plage", Role::Comptable).await;
    let app = spawn_app_de(pool).await;

    // `0999-12-31` est une date PARFAITEMENT valide : si le refus parlait du
    // format, il porterait sur autre chose que ce qu'on veut interdire.
    let resp = app
        .get("/api/v1/audit-log?dateFrom=0999-12-31", &ctx.jeton)
        .await;
    assert_eq!(resp.status(), 400);
    let corps: Value = resp.json().await.unwrap();
    let message = corps["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("1000-01-01") && message.contains("9999-12-31"),
        "le message doit nommer la PLAGE, reçu : {message}"
    );
}

/// AC4 (Story 36-10, D3) — `dateTo=9999-12-31` borne au dernier instant du
/// 31 décembre 9999 **à Zurich**, `9999-12-31T22:59:59.999Z` : l'entrée de cet
/// instant est rendue, celle de `23:00:00.000` UTC — le `10000-01-01` à
/// Zurich — ne l'est plus (perte assumée, écrite au dépôt). Jusqu'à la 36-10,
/// la borne était le dernier instant du jour UTC et rendait les deux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_borne_haute_9999_est_acceptee_et_rend_bien_l_entree(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "borne", Role::Comptable).await;
    let rendue = entree_a(&pool, ctx.user_id, "9999-12-31 22:59:59.999").await;
    let _hors_du_jour = entree_a(&pool, ctx.user_id, "9999-12-31 23:00:00.000").await;
    let app = spawn_app_de(pool).await;

    // ⛔ Un 200 à liste vide masquerait exactement le défaut que la borne
    // inclusive supprime : la liste attendue est écrite entière.
    let (ids, total) = ids_filtres(&app, &ctx.jeton, "dateTo=9999-12-31").await;
    assert_eq!(
        ids,
        vec![rendue],
        "seule l'entrée du 31 décembre 9999 à Zurich"
    );
    assert_eq!(total, 1);
}

/// AC4 (Story 36-10, D3) — `dateFrom=1000-01-01` répond 200 et rend une entrée
/// posée à `1000-01-01 00:00:00.000` : la borne basse liée a pour plancher le
/// premier instant de `DATETIME` (le début du jour à Zurich, en heure locale
/// moyenne, tomberait au `0999-12-31`). Le plancher lui-même se constate sur la
/// valeur calculée, `bornes_du_filtre_jours_de_zurich_et_plafond` (`kesh-db`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_borne_basse_1000_est_acceptee_et_rend_bien_l_entree(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "borne_basse", Role::Comptable).await;
    let premiere = entree_a(&pool, ctx.user_id, "1000-01-01 00:00:00.000").await;
    let app = spawn_app_de(pool).await;

    let (ids, total) = ids_filtres(&app, &ctx.jeton, "dateFrom=1000-01-01&dateTo=1000-01-01").await;
    assert_eq!(ids, vec![premiere]);
    assert_eq!(total, 1);
}

// ===========================================================================
// Story 36-10 (#1147) — les filtres de date en jours de Zurich
// ===========================================================================

/// Pose une entrée d'audit à l'instant UTC donné (`AAAA-MM-JJ HH:MM:SS.mmm`,
/// la forme de la colonne `DATETIME(3)`) et rend son identifiant.
async fn entree_a(pool: &MySqlPool, user_id: i64, instant_utc: &str) -> i64 {
    ecrire_entree(pool, user_id, "contact.created", "contact", 1).await;
    let id = dernier_id(pool).await;
    sqlx::query("UPDATE audit_log SET created_at = ? WHERE id = ?")
        .bind(instant_utc)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    id
}

/// `GET /api/v1/audit-log?<filtres>` : les identifiants rendus, **triés**
/// croissants, et le `total` de la réponse.
async fn ids_filtres(app: &TestApp, jeton: &str, filtres: &str) -> (Vec<i64>, i64) {
    let resp = app
        .get(&format!("/api/v1/audit-log?{filtres}"), jeton)
        .await;
    assert_eq!(resp.status(), 200, "{filtres}");
    let corps: Value = resp.json().await.unwrap();
    let mut ids: Vec<i64> = corps["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_i64().unwrap())
        .collect();
    ids.sort_unstable();
    (ids, corps["total"].as_i64().unwrap())
}

/// Les cinq instants d'AC2 autour d'un jour de Zurich `j` : (instant UTC, le
/// jour à Zurich est-il `j` ?). `bascule` est l'heure UTC de minuit à Zurich
/// (`22` en été, `23` en hiver), `veille` et `jour` les deux jours UTC.
fn instants_de_nuit(veille: &str, jour: &str, bascule: u32) -> [(String, bool); 5] {
    let avant = bascule - 1;
    [
        (format!("{veille} {avant}:59:59.999"), false),
        (format!("{veille} {bascule}:00:00.000"), true),
        (format!("{veille} {bascule}:30:00.000"), true),
        (format!("{jour} {avant}:59:59.999"), true),
        (format!("{jour} {bascule}:00:00.000"), false),
    ]
}

/// AC2 (Story 36-10, #1147) — le filtre d'un jour rend les entrées dont le jour
/// **à Zurich** est ce jour : celles de `22:00` et `22:30` UTC la veille (minuit
/// et 0 h 30 à Zurich, en été), et non celle de `22:00` UTC le jour même. En
/// été (`2026-09-15`, CEST) puis en hiver (`2026-01-15`, CET). `dateFrom` seul
/// et `dateTo` seul bornent chacun leur côté ; le `total` suit les lignes.
/// Rouge sur le code d'avant : il rendait les deux entrées du jour UTC.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_filtre_d_un_jour_lit_le_jour_de_zurich_la_nuit(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "nuit", Role::Comptable).await;
    let saisons = [
        ("2026-09-14", "2026-09-15", 22, "été"),
        ("2026-01-14", "2026-01-15", 23, "hiver"),
    ];
    // (entrées posées : identifiant et « du jour à Zurich ? », jour, saison).
    type Saison<'a> = (Vec<(i64, bool)>, &'a str, &'a str);
    let mut poses: Vec<Saison> = Vec::new();
    for (veille, jour, bascule, saison) in saisons {
        let mut entrees = Vec::new();
        for (instant, du_jour) in instants_de_nuit(veille, jour, bascule) {
            entrees.push((entree_a(&pool, ctx.user_id, &instant).await, du_jour));
        }
        poses.push((entrees, jour, saison));
    }
    let app = spawn_app_de(pool).await;

    for (entrees, jour, saison) in &poses {
        let du_jour: Vec<i64> = entrees.iter().filter(|e| e.1).map(|e| e.0).collect();
        let (ids, total) =
            ids_filtres(&app, &ctx.jeton, &format!("dateFrom={jour}&dateTo={jour}")).await;
        assert_eq!(ids, du_jour, "{saison} : dateFrom=dateTo={jour}");
        assert_eq!(total, 3, "{saison} : total");

        // `dateFrom` seul : tout ce qui suit le début du jour à Zurich, dans
        // cette saison et la suivante (les entrées d'hiver précèdent l'été).
        let (ids_depuis, _) = ids_filtres(&app, &ctx.jeton, &format!("dateFrom={jour}")).await;
        for (id, du) in entrees {
            let premier = *id == entrees[0].0;
            assert_eq!(
                ids_depuis.contains(id),
                !premier,
                "{saison} : dateFrom={jour} seul, entrée {id} (du jour : {du})"
            );
        }
        // `dateTo` seul : tout ce qui précède la fin du jour à Zurich.
        let (ids_jusqu, _) = ids_filtres(&app, &ctx.jeton, &format!("dateTo={jour}")).await;
        for (id, du) in entrees {
            let dernier = *id == entrees[4].0;
            assert_eq!(
                ids_jusqu.contains(id),
                !dernier,
                "{saison} : dateTo={jour} seul, entrée {id} (du jour : {du})"
            );
        }
    }
}

/// AC3 (Story 36-10, #1147) — l'export suit le même filtre : les trois lignes du
/// 15 septembre à Zurich, chacune avec son instant UTC **au format inchangé**
/// (`AAAA-MM-JJ HH:MM:SS.mmm`, sans `T` ni `Z`), et l'en-tête de date inchangé
/// (`Datum (UTC)`, l'application étant montée en allemand).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_export_d_un_jour_suit_le_filtre_de_zurich(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "nuit_csv", Role::Comptable).await;
    for (instant, _) in instants_de_nuit("2026-09-14", "2026-09-15", 22) {
        entree_a(&pool, ctx.user_id, &instant).await;
    }
    let app = spawn_app_de(pool).await;

    let resp = app
        .get(
            "/api/v1/audit-log/export.csv?dateFrom=2026-09-15&dateTo=2026-09-15",
            &ctx.jeton,
        )
        .await;
    assert_eq!(resp.status(), 200);
    let octets = resp.bytes().await.unwrap();
    let texte = String::from_utf8(octets[3..].to_vec()).unwrap();
    let mut lignes = texte.lines();
    let entete = lignes.next().unwrap();
    assert_eq!(
        entete.split(';').nth(1),
        Some("Datum (UTC)"),
        "en-tête de date inchangé, reçu : {entete}"
    );
    let mut instants: Vec<&str> = lignes.map(|l| l.split(';').nth(1).unwrap()).collect();
    instants.sort_unstable();
    assert_eq!(
        instants,
        vec![
            "2026-09-14 22:00:00.000",
            "2026-09-14 22:30:00.000",
            "2026-09-15 21:59:59.999",
        ]
    );
}

// ===========================================================================
// Forme de la réponse, et langue
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_reponse_porte_le_code_de_base_et_jamais_la_societe(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "forme", Role::Comptable).await;
    ecrire_entree(&pool, ctx.user_id, "invoice.validated", "invoice", 7).await;
    let app = spawn_app_de(pool).await;

    let corps: Value = app
        .get("/api/v1/audit-log", &ctx.jeton)
        .await
        .json()
        .await
        .unwrap();
    let entree = &corps["items"][0];

    // ⛔ `ActorType` sérialiserait « User » ; la valeur de la base est « user »,
    // et c'est la seule stable.
    assert_eq!(entree["actorType"], "user");
    assert!(
        entree["createdAt"].as_str().unwrap().ends_with('Z'),
        "createdAt doit être un UTC explicite, reçu {}",
        entree["createdAt"]
    );
    assert!(
        entree.get("companyId").is_none(),
        "le filtre étant strict, companyId n'apprendrait rien"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_libelles_suivent_la_langue_de_l_interface_et_non_la_comptable(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "langue", Role::Comptable).await;
    ecrire_entree(&pool, ctx.user_id, "invoice.validated", "invoice", 7).await;
    let app = spawn_app_de(pool).await;

    let corps: Value = app
        .get("/api/v1/audit-log", &ctx.jeton)
        .await
        .json()
        .await
        .unwrap();
    let entree = &corps["items"][0];

    // La société est en FRANÇAIS, l'interface en ALLEMAND : une implémentation
    // qui lirait `accounting_language` rendrait « Facture validée » et rougirait.
    assert_eq!(entree["actionLabel"], "Rechnung validiert");
    assert_eq!(entree["entityTypeLabel"], "Rechnung");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_code_inconnu_sort_en_code_dans_la_liste_et_dans_le_csv(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "inconnu", Role::Comptable).await;
    ecrire_entree(&pool, ctx.user_id, "zz.unknown_code", "zz_unknown", 3).await;
    let app = spawn_app_de(pool).await;

    let corps: Value = app
        .get("/api/v1/audit-log", &ctx.jeton)
        .await
        .json()
        .await
        .unwrap();
    let entree = &corps["items"][0];
    assert_eq!(entree["actionLabel"], "zz.unknown_code");
    assert_eq!(entree["entityTypeLabel"], "zz_unknown");

    let csv = app
        .get("/api/v1/audit-log/export.csv", &ctx.jeton)
        .await
        .text()
        .await
        .unwrap();
    assert!(
        csv.contains("zz.unknown_code") && !csv.contains("audit-log-action-zz"),
        "le CSV doit porter le code, jamais la clé"
    );
}

// ===========================================================================
// Vocabulaire
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_vocabulaire_rend_les_deux_listes_completes_et_traduites(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "vocab", Role::Comptable).await;
    let app = spawn_app_de(pool).await;

    let corps: Value = app
        .get("/api/v1/audit-log/vocabulary", &ctx.jeton)
        .await
        .json()
        .await
        .unwrap();

    let types = corps["entityTypes"].as_array().unwrap();
    let actions = corps["actions"].as_array().unwrap();
    // ⛔ Les longueurs sont LUES du module, jamais recopiées : un nombre écrit
    // ici deviendrait faux en silence au premier code ajouté.
    assert_eq!(types.len(), ENTITY_TYPES.len());
    assert_eq!(actions.len(), ACTIONS.len());

    // L'ordre est celui des constantes, par code.
    assert_eq!(types[0]["code"], ENTITY_TYPES[0]);
    assert_eq!(actions[0]["code"], ACTIONS[0]);

    let facture = types
        .iter()
        .find(|t| t["code"] == "invoice")
        .expect("le type invoice");
    assert_eq!(facture["label"], "Rechnung", "libellé en allemand");
}

// ===========================================================================
// Export CSV
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_export_porte_son_bom_ses_entetes_traduits_et_son_nom_de_fichier(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "export", Role::Comptable).await;
    ecrire_entree(&pool, ctx.user_id, "invoice.validated", "invoice", 7).await;
    let app = spawn_app_de(pool).await;

    let resp = app.get("/api/v1/audit-log/export.csv", &ctx.jeton).await;
    assert_eq!(resp.status(), 200);
    assert_eq!(
        resp.headers().get("content-type").unwrap(),
        "text/csv; charset=utf-8"
    );
    let disposition = resp
        .headers()
        .get("content-disposition")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        disposition.contains("filename*=UTF-8'de-CH'"),
        "le tag de langue doit être celui de l'interface, reçu : {disposition}"
    );
    assert!(
        disposition.contains("kesh-journal-audit-"),
        "nom de fichier attendu, reçu : {disposition}"
    );

    let octets = resp.bytes().await.unwrap();
    assert_eq!(&octets[..3], &[0xEF, 0xBB, 0xBF], "BOM UTF-8 attendu");

    let texte = String::from_utf8(octets[3..].to_vec()).unwrap();
    let premiere = texte.lines().next().unwrap();
    assert_eq!(
        premiere.split(';').count(),
        10,
        "dix colonnes attendues, reçu : {premiere}"
    );
    assert!(
        premiere.starts_with("Nr.;"),
        "en-têtes en allemand attendus, reçu : {premiere}"
    );
    assert!(
        texte.contains("Rechnung validiert"),
        "la cellule action doit être traduite"
    );
    assert!(
        texte.contains("Benutzer"),
        "la cellule type d'auteur doit être traduite"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_export_neutralise_une_formule_dans_le_nom_de_l_auteur(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "inject", Role::Comptable).await;
    ecrire_entree(&pool, ctx.user_id, "contact.created", "contact", 1).await;
    let id = dernier_id(&pool).await;
    poser_actor_label(&pool, id, "=HYPERLINK(\"x\")").await;
    let app = spawn_app_de(pool).await;

    let octets = app
        .get("/api/v1/audit-log/export.csv", &ctx.jeton)
        .await
        .bytes()
        .await
        .unwrap();

    // ⛔ Relire par un VRAI lecteur CSV et comparer la CELLULE exacte. Le writer
    // double les guillemets (`"'=HYPERLINK(""x"")"`) : une assertion par
    // sous-chaîne rougirait à tort, et une assertion négative resterait verte
    // sous la mutation qu'on veut détecter.
    let mut lecteur = csv::ReaderBuilder::new()
        .delimiter(b';')
        .from_reader(&octets[3..]);
    let ligne = lecteur
        .records()
        .next()
        .expect("une ligne de données")
        .expect("ligne lisible");
    assert_eq!(
        &ligne[2], "'=HYPERLINK(\"x\")",
        "la cellule doit être préfixée d'une apostrophe"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn au_dela_du_plafond_l_export_refuse_en_allemand(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "plafond", Role::Comptable).await;

    // 10 001 entrées par UN SEUL INSERT — dix mille appels HTTP coûteraient des
    // minutes pour la même assertion.
    sqlx::query(
        "INSERT INTO audit_log \
         (user_id, actor_label, action, entity_type, entity_id, actor_type, company_id, created_at) \
         SELECT ?, 'CI', 'contact.created', 'contact', 1, 'user', ?, NOW(3) \
         FROM seq_1_to_10001",
    )
    .bind(ctx.user_id)
    .bind(ctx.company_id)
    .execute(&pool)
    .await
    .expect("semis des 10 001 entrées");

    let app = spawn_app_de(pool).await;
    let resp = app.get("/api/v1/audit-log/export.csv", &ctx.jeton).await;
    assert_eq!(resp.status(), 400);
    let corps: Value = resp.json().await.unwrap();
    assert_eq!(corps["error"]["code"], "RESULT_TOO_LARGE");
    let message = corps["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.starts_with("Zu viele Ergebnisse"),
        "le refus doit être dans la langue de l'interface, reçu : {message}"
    );
}

// ===========================================================================
// La lecture ne s'écrit pas elle-même
// ===========================================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn consulter_le_journal_n_y_ecrit_aucune_entree(pool: MySqlPool) {
    let _verrou = verrou_i18n().await;
    let ctx = seed_role(&pool, "silence", Role::Comptable).await;
    ecrire_entree(&pool, ctx.user_id, "contact.created", "contact", 1).await;
    let app = spawn_app_de(pool.clone()).await;

    let avant = compter_entrees(&pool).await;
    for route in LES_TROIS_ROUTES {
        let resp = app.get(route, &ctx.jeton).await;
        assert_eq!(resp.status(), 200, "{route}");
    }
    let apres = compter_entrees(&pool).await;

    // Chaque page d'écran en écrirait une, et le journal enflerait de sa propre
    // lecture jusqu'à devenir illisible.
    assert_eq!(avant, apres, "la consultation ne doit rien écrire");
}
