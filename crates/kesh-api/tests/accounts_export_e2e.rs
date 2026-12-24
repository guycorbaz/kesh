//! Tests E2E HTTP Story 100-1 (#2056) — le plan comptable imprimé (PDF) et
//! exporté (CSV) : `GET /api/v1/accounts/export?format=pdf|csv&includeArchived=…`.
//!
//! Couvre : le filtre des comptes archivés (PDF et CSV, même filtre), les droits
//! (tous rôles, clé d'API en lecture, 401, société isolée), les refus de forme,
//! les en-têtes et le nom du fichier (slug localisé, jour de Zurich), la langue
//! du PDF (`accounting_language`, pied « page » français), l'absence de trace
//! d'audit, et la non-régression de `GET /accounts` et `PUT /accounts/{id}`.
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une base éphémère par test).

mod common;

use kesh_db::entities::Acteur;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::horloge::HorlogeFixe;
use kesh_db::entities::account::AccountType;
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{Language, NewAccount, NewCompany, NewUser, OrgType, Role};
use kesh_db::repositories::{accounts, companies, users};
use kesh_report::texte_pdf;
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

async fn spawn_app_a(pool: MySqlPool, instant: Option<&str>) -> TestApp {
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
    let mut state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);
    if let Some(i) = instant {
        let t = DateTime::parse_from_rfc3339(i).unwrap().with_timezone(&Utc);
        state.horloge = Arc::new(HorlogeFixe(t));
    }
    let app = build_router(state.clone(), "nonexistent-static-dir".to_string());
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

async fn spawn_app(pool: MySqlPool) -> TestApp {
    spawn_app_a(pool, None).await
}

fn forge_jwt(user_id: i64, role: Role, company_id: i64) -> String {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: user_id.to_string(),
        role: match role {
            Role::Admin => "Admin",
            Role::Comptable => "Comptable",
            Role::Consultation => "Consultation",
        }
        .to_string(),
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
    company_id: i64,
    user_id: i64,
    jwt: String,
}

async fn seed_societe(
    pool: &MySqlPool,
    label: &str,
    nom: &str,
    role: Role,
    comptable: Language,
    instance: Language,
) -> Ctx {
    let company_id = companies::create(
        pool,
        NewCompany {
            name: nom.into(),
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
            accounting_language: comptable,
            instance_language: instance,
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
        company_id,
        user_id,
        jwt: forge_jwt(user_id, role, company_id),
    }
}

/// Ajoute un utilisateur d'un autre rôle à la société du contexte.
async fn autre_role(pool: &MySqlPool, ctx: &Ctx, label: &str, role: Role) -> String {
    let user_id = users::create(
        pool,
        NewUser {
            username: format!("{label}_user"),
            password_hash: hash_password("password123").unwrap(),
            role,
            active: true,
            company_id: ctx.company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    forge_jwt(user_id, role, ctx.company_id)
}

async fn compte(
    pool: &MySqlPool,
    ctx: &Ctx,
    numero: &str,
    nom: &str,
    t: AccountType,
    parent: Option<i64>,
) -> i64 {
    accounts::create(
        pool,
        Acteur::utilisateur(ctx.user_id),
        NewAccount {
            company_id: ctx.company_id,
            number: numero.into(),
            name: nom.into(),
            account_type: t,
            parent_id: parent,
            role: None,
            postable: true,
            currency: None,
            own_fx_accounts: None,
            mirror_account_id: None,
            default_vat_code_id: None,
        },
    )
    .await
    .unwrap()
    .id
}

/// Un plan synthétique : classe 1 > 1000 Caisse, 1090 Ancien (archivé) ; classe 3.
/// Rend l'identifiant du compte archivé.
async fn seed_plan(pool: &MySqlPool, ctx: &Ctx) -> i64 {
    let classe1 = compte(pool, ctx, "1", "Actifs", AccountType::Asset, None).await;
    compte(
        pool,
        ctx,
        "1000",
        "Caisse",
        AccountType::Asset,
        Some(classe1),
    )
    .await;
    let ancien = compte(
        pool,
        ctx,
        "1090",
        "Ancien",
        AccountType::Asset,
        Some(classe1),
    )
    .await;
    compte(pool, ctx, "3", "Produits", AccountType::Revenue, None).await;
    let a = accounts::find_by_id(pool, ancien).await.unwrap().unwrap();
    accounts::archive(pool, ancien, a.version, Acteur::utilisateur(ctx.user_id))
        .await
        .unwrap();
    ancien
}

async fn get_export(
    app: &TestApp,
    jwt: &str,
    requete: &str,
) -> (reqwest::StatusCode, reqwest::header::HeaderMap, Vec<u8>) {
    let r = app
        .client
        .get(app.url(&format!("/api/v1/accounts/export{requete}")))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap();
    let s = r.status();
    let h = r.headers().clone();
    (s, h, r.bytes().await.unwrap().to_vec())
}

fn csv_texte(corps: &[u8]) -> String {
    assert_eq!(&corps[..3], &[0xEF, 0xBB, 0xBF], "BOM UTF-8");
    String::from_utf8(corps[3..].to_vec()).unwrap()
}

async fn nb_audit(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(pool)
        .await
        .unwrap()
}

// ---------------------------------------------------------------------------
// Le filtre des archivés — PDF et CSV, même filtre
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sans_archives_le_compte_archive_n_y_est_pas(pool: MySqlPool) {
    let ctx = seed_societe(
        &pool,
        "a",
        "Plan SA",
        Role::Comptable,
        Language::Fr,
        Language::Fr,
    )
    .await;
    seed_plan(&pool, &ctx).await;
    let app = spawn_app(pool.clone()).await;

    let (s, _, pdf) = get_export(&app, &ctx.jwt, "?format=pdf").await;
    assert_eq!(s, 200);
    assert_eq!(&pdf[..5], b"%PDF-");
    let l = texte_pdf::lignes(&pdf);
    assert!(l.iter().any(|x| x == "1000 Caisse Actif"), "{l:?}");
    assert!(!l.iter().any(|x| x.starts_with("1090")), "{l:?}");
    assert!(l.iter().any(|x| x == "Comptes actifs seulement"));
    assert!(
        l.iter()
            .any(|x| *x == format!("Imprimé le {}", jour_suisse_test()))
    );

    let (s, _, csv) = get_export(&app, &ctx.jwt, "?format=csv&includeArchived=false").await;
    assert_eq!(s, 200);
    let c = csv_texte(&csv);
    assert!(c.contains("1000;Caisse;actif;ouvert"), "{c}");
    assert!(!c.contains("1090"), "{c}");
}

fn jour_suisse_test() -> String {
    common::jour::aujourd_hui_test()
        .format("%d.%m.%Y")
        .to_string()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avec_archives_le_compte_y_est_marque_a_sa_place(pool: MySqlPool) {
    let ctx = seed_societe(
        &pool,
        "a",
        "Plan SA",
        Role::Comptable,
        Language::Fr,
        Language::Fr,
    )
    .await;
    seed_plan(&pool, &ctx).await;
    let app = spawn_app(pool.clone()).await;

    let (_, _, pdf) = get_export(&app, &ctx.jwt, "?format=pdf&includeArchived=true").await;
    let l = texte_pdf::lignes(&pdf);
    let i_caisse = l.iter().position(|x| x == "1000 Caisse Actif").unwrap();
    let i_ancien = l
        .iter()
        .position(|x| x == "1090 Ancien (archivé) Actif")
        .unwrap_or_else(|| panic!("{l:?}"));
    let i_produits = l.iter().position(|x| x == "3 Produits Produit").unwrap();
    assert!(
        i_caisse < i_ancien && i_ancien < i_produits,
        "ordre d'arbre"
    );
    assert!(l.iter().any(|x| x == "Comptes actifs et archivés"));

    let (_, _, csv) = get_export(&app, &ctx.jwt, "?format=csv&includeArchived=true").await;
    let c = csv_texte(&csv);
    assert_eq!(
        c,
        "Niveau;NumeroCompte;NomCompte;Type;Etat\r\n\
         0;1;Actifs;actif;ouvert\r\n\
         1;1000;Caisse;actif;ouvert\r\n\
         1;1090;Ancien;actif;archive\r\n\
         0;3;Produits;produit;ouvert\r\n"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_actif_sous_un_parent_archive_exclu_remonte_en_racine(pool: MySqlPool) {
    let ctx = seed_societe(
        &pool,
        "a",
        "Plan SA",
        Role::Comptable,
        Language::Fr,
        Language::Fr,
    )
    .await;
    let parent = compte(&pool, &ctx, "10", "Groupe", AccountType::Asset, None).await;
    compte(
        &pool,
        &ctx,
        "1000",
        "Caisse",
        AccountType::Asset,
        Some(parent),
    )
    .await;
    // L'application refuse d'archiver un parent qui a des sous-comptes actifs :
    // la situation ne naît que de données anciennes — ici, par SQL.
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(parent)
        .execute(&pool)
        .await
        .unwrap();
    let app = spawn_app(pool.clone()).await;
    let (_, _, csv) = get_export(&app, &ctx.jwt, "?format=csv").await;
    assert_eq!(
        csv_texte(&csv),
        "Niveau;NumeroCompte;NomCompte;Type;Etat\r\n0;1000;Caisse;actif;ouvert\r\n"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn plan_vide_en_tete_seul_et_message(pool: MySqlPool) {
    let ctx = seed_societe(
        &pool,
        "a",
        "Vide SA",
        Role::Comptable,
        Language::Fr,
        Language::Fr,
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let (s, _, csv) = get_export(&app, &ctx.jwt, "?format=csv").await;
    assert_eq!(s, 200);
    assert_eq!(
        csv_texte(&csv),
        "Niveau;NumeroCompte;NomCompte;Type;Etat\r\n"
    );
    let (s, _, pdf) = get_export(&app, &ctx.jwt, "?format=pdf").await;
    assert_eq!(s, 200);
    assert!(texte_pdf::lignes(&pdf).iter().any(|x| x == "Aucun compte."));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_nom_de_formule_est_neutralise_au_csv(pool: MySqlPool) {
    let ctx = seed_societe(
        &pool,
        "a",
        "Plan SA",
        Role::Comptable,
        Language::Fr,
        Language::Fr,
    )
    .await;
    compte(&pool, &ctx, "1000", "=2+3", AccountType::Asset, None).await;
    let app = spawn_app(pool.clone()).await;
    let (_, _, csv) = get_export(&app, &ctx.jwt, "?format=csv").await;
    let c = csv_texte(&csv);
    assert!(c.contains("'=2+3"), "{c}");
}

// ---------------------------------------------------------------------------
// Droits
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn tous_les_roles_et_la_cle_d_api_en_lecture_y_accedent(pool: MySqlPool) {
    let ctx = seed_societe(
        &pool,
        "adm",
        "Plan SA",
        Role::Admin,
        Language::Fr,
        Language::Fr,
    )
    .await;
    seed_plan(&pool, &ctx).await;
    let comptable = autre_role(&pool, &ctx, "cpt", Role::Comptable).await;
    let consultation = autre_role(&pool, &ctx, "cons", Role::Consultation).await;
    let app = spawn_app(pool.clone()).await;
    let (_, cle) =
        common::create_key_via_http(&app.client, &app.base_url, &ctx.jwt, "lecture", "read").await;

    for jwt in [&ctx.jwt, &comptable, &consultation, &cle] {
        for f in ["pdf", "csv"] {
            let (s, _, _) = get_export(&app, jwt, &format!("?format={f}")).await;
            assert_eq!(s, 200, "{f}");
        }
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sans_jeton_401(pool: MySqlPool) {
    let app = spawn_app(pool).await;
    let r = app
        .client
        .get(app.url("/api/v1/accounts/export?format=pdf"))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_societe_est_isolee(pool: MySqlPool) {
    let a = seed_societe(
        &pool,
        "a",
        "Alpha SA",
        Role::Comptable,
        Language::Fr,
        Language::Fr,
    )
    .await;
    let b = seed_societe(
        &pool,
        "b",
        "Beta SA",
        Role::Comptable,
        Language::Fr,
        Language::Fr,
    )
    .await;
    compte(&pool, &a, "1000", "Caisse Alpha", AccountType::Asset, None).await;
    compte(
        &pool,
        &b,
        "2000",
        "Dette Beta",
        AccountType::Liability,
        None,
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let (_, _, csv) = get_export(&app, &a.jwt, "?format=csv&includeArchived=true").await;
    let c = csv_texte(&csv);
    assert!(c.contains("Caisse Alpha") && !c.contains("Beta"), "{c}");
}

// ---------------------------------------------------------------------------
// Refus de forme
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn format_absent_ou_invalide_400_validation(pool: MySqlPool) {
    let ctx = seed_societe(
        &pool,
        "a",
        "Plan SA",
        Role::Consultation,
        Language::Fr,
        Language::Fr,
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    for q in ["", "?format=PDF", "?format=xml", "?format="] {
        let (s, _, corps) = get_export(&app, &ctx.jwt, q).await;
        assert_eq!(s, 400, "{q}");
        let v: serde_json::Value = serde_json::from_slice(&corps).unwrap();
        assert_eq!(v["error"]["code"], "VALIDATION_ERROR", "{q}");
    }
    // Un include_archived mal formé : le 400 en texte brut de l'extracteur.
    let (s, h, corps) = get_export(&app, &ctx.jwt, "?format=pdf&includeArchived=oui").await;
    assert_eq!(s, 400);
    assert!(
        serde_json::from_slice::<serde_json::Value>(&corps).is_err(),
        "texte brut, non JSON : {}",
        String::from_utf8_lossy(&corps)
    );
    assert!(
        h.get("content-type")
            .is_none_or(|v| !v.to_str().unwrap().contains("json"))
    );
}

// ---------------------------------------------------------------------------
// En-têtes, nom du fichier, langue
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn en_tetes_et_nom_du_fichier_au_jour_de_zurich(pool: MySqlPool) {
    let ctx = seed_societe(
        &pool,
        "a",
        "Plan SA",
        Role::Comptable,
        Language::Fr,
        Language::Fr,
    )
    .await;
    seed_plan(&pool, &ctx).await;
    // 23 h 30 UTC le 10 décembre : le 11 à Zurich.
    let app = spawn_app_a(pool.clone(), Some("2026-12-10T23:30:00Z")).await;

    let (s, h, pdf) = get_export(&app, &ctx.jwt, "?format=pdf").await;
    assert_eq!(s, 200);
    assert_eq!(h["content-type"], "application/pdf");
    let cd = h["content-disposition"].to_str().unwrap();
    assert!(cd.starts_with("attachment;"), "{cd}");
    assert!(
        cd.contains("filename=\"kesh-plan-comptable-plan-sa-2026-12-11.pdf\""),
        "{cd}"
    );
    assert!(
        cd.contains("filename*=UTF-8'fr-CH'kesh-plan-comptable-plan-sa-2026-12-11.pdf"),
        "{cd}"
    );
    assert!(
        texte_pdf::lignes(&pdf)
            .iter()
            .any(|x| x == "Imprimé le 11.12.2026")
    );

    let (_, h, _) = get_export(&app, &ctx.jwt, "?format=csv").await;
    assert_eq!(h["content-type"], "text/csv; charset=utf-8");
    assert!(
        h["content-disposition"]
            .to_str()
            .unwrap()
            .contains("kesh-plan-comptable-plan-sa-2026-12-11.csv")
    );
}

/// (langue, titre, « imprimé le », filtre, en-têtes de colonnes, type du compte
/// d'actif, slug du nom de fichier, tag de langue).
type Langue = (
    Language,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

/// Par langue (même ordre que `langues`) : passif, produit, charge, filtre avec
/// archivés, marque d'archivage.
const AUTRES: [(&str, &str, &str, &str, &str); 4] = [
    (
        "Passif",
        "Produit",
        "Charge",
        "Comptes actifs et archivés",
        "(archivé)",
    ),
    (
        "Passiv",
        "Ertrag",
        "Aufwand",
        "Aktive und archivierte Konten",
        "(archiviert)",
    ),
    (
        "Passivo",
        "Ricavo",
        "Costo",
        "Conti attivi e archiviati",
        "(archiviato)",
    ),
    (
        "Liability",
        "Revenue",
        "Expense",
        "Active and archived accounts",
        "(archived)",
    ),
];

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_pdf_suit_la_langue_comptable_et_le_pied_reste_francais(pool: MySqlPool) {
    let langues: [Langue; 4] = [
        (
            Language::Fr,
            "Plan comptable",
            "Imprimé le",
            "Comptes actifs seulement",
            "Numéro Libellé Type",
            "Actif",
            "plan-comptable",
            "fr-CH",
        ),
        (
            Language::De,
            "Kontenplan",
            "Gedruckt am",
            "Nur aktive Konten",
            "Nummer Bezeichnung Typ",
            "Aktiv",
            "kontenplan",
            "de-CH",
        ),
        (
            Language::It,
            "Piano dei conti",
            "Stampato il",
            "Solo conti attivi",
            "Numero Denominazione Tipo",
            "Attivo",
            "piano-dei-conti",
            "it-CH",
        ),
        (
            Language::En,
            "Chart of accounts",
            "Printed on",
            "Active accounts only",
            "Number Name Type",
            "Asset",
            "chart-of-accounts",
            "en-CH",
        ),
    ];
    for (i, (langue, titre, imprime, filtre, colonnes, actif, slug, tag)) in
        langues.into_iter().enumerate()
    {
        // `instance_language` diffère de `accounting_language` : le PDF suit la langue
        // comptable (le français est la langue des documents remis à un tiers).
        let instance = if langue == Language::Fr {
            Language::De
        } else {
            Language::Fr
        };
        let ctx = seed_societe(
            &pool,
            &format!("l{i}"),
            &format!("Societe {i}"),
            Role::Comptable,
            langue,
            instance,
        )
        .await;
        // Le nom du compte, saisi en neutre, sort tel quel.
        compte(&pool, &ctx, "1000", "XYZ", AccountType::Asset, None).await;
        // Revue P1 (M1, L12) : un compte de chaque autre type et un compte archivé.
        compte(&pool, &ctx, "2000", "PAS", AccountType::Liability, None).await;
        compte(&pool, &ctx, "3000", "PRO", AccountType::Revenue, None).await;
        compte(&pool, &ctx, "4000", "CHA", AccountType::Expense, None).await;
        let ancien = compte(&pool, &ctx, "1090", "ANC", AccountType::Asset, None).await;
        let a = accounts::find_by_id(&pool, ancien).await.unwrap().unwrap();
        accounts::archive(&pool, ancien, a.version, Acteur::utilisateur(ctx.user_id))
            .await
            .unwrap();
        let app = spawn_app(pool.clone()).await;
        let (passif, produit, charge, filtre_archives, marque) = AUTRES[i];
        let (_, _, pdf_a) = get_export(&app, &ctx.jwt, "?format=pdf&includeArchived=true").await;
        let la = texte_pdf::lignes(&pdf_a);
        assert_eq!(la[3], filtre_archives, "{la:?}");
        for attendu in [
            format!("2000 PAS {passif}"),
            format!("3000 PRO {produit}"),
            format!("4000 CHA {charge}"),
            format!("1090 ANC {marque} {actif}"),
        ] {
            assert!(la.contains(&attendu), "{attendu} : {la:?}");
        }
        let (_, h, pdf) = get_export(&app, &ctx.jwt, "?format=pdf").await;
        let l = texte_pdf::lignes(&pdf);
        assert_eq!(l[1], titre, "{l:?}");
        assert!(l[2].starts_with(imprime), "{l:?}");
        assert_eq!(l[3], filtre, "{l:?}");
        assert_eq!(l[4], colonnes, "{l:?}");
        assert_eq!(l[5], format!("1000 XYZ {actif}"), "{l:?}");
        assert_eq!(l.last().unwrap(), "page 1 / 1", "le pied reste français");
        let cd = h["content-disposition"].to_str().unwrap();
        assert!(cd.contains(&format!("kesh-{slug}-")), "{cd}");
        assert!(cd.contains(&format!("filename*=UTF-8'{tag}'")), "{cd}");
        // Aucun libellé fr-CH dans une autre langue, hors valeurs identiques (mots entiers).
        if langue != Language::Fr {
            let fr = [
                "Plan comptable",
                "Imprimé",
                "Comptes",
                "actifs",
                "seulement",
                "Numéro",
                "Libellé",
                "Actif",
            ];
            let mots: Vec<&str> = l.iter().flat_map(|x| x.split_whitespace()).collect();
            for m in fr {
                assert!(!mots.contains(&m), "mot français « {m} » dans {l:?}");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Aucune trace d'audit ; non-régression
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aucune_trace_d_audit(pool: MySqlPool) {
    let ctx = seed_societe(
        &pool,
        "a",
        "Plan SA",
        Role::Comptable,
        Language::Fr,
        Language::Fr,
    )
    .await;
    seed_plan(&pool, &ctx).await;
    let app = spawn_app(pool.clone()).await;
    let avant = nb_audit(&pool).await;
    for q in [
        "?format=pdf",
        "?format=csv",
        "?format=pdf&includeArchived=true",
    ] {
        let (s, _, _) = get_export(&app, &ctx.jwt, q).await;
        assert_eq!(s, 200);
    }
    assert_eq!(
        nb_audit(&pool).await,
        avant,
        "l'export du plan n'écrit rien"
    );
    let exporte: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'report.exported'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(exporte, 0);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_liste_et_la_modification_d_un_compte_sont_inchangees(pool: MySqlPool) {
    let ctx = seed_societe(
        &pool,
        "a",
        "Plan SA",
        Role::Comptable,
        Language::Fr,
        Language::Fr,
    )
    .await;
    let id = compte(&pool, &ctx, "1000", "Caisse", AccountType::Asset, None).await;
    let app = spawn_app(pool.clone()).await;
    let r = app
        .client
        .get(app.url("/api/v1/accounts"))
        .header("Authorization", format!("Bearer {}", ctx.jwt))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let liste: serde_json::Value = r.json().await.unwrap();
    assert_eq!(liste.as_array().unwrap().len(), 1);
    // Non-régression : `PUT /accounts/{id}` répond toujours après l'ajout de la route.
    let r = app
        .client
        .put(app.url(&format!("/api/v1/accounts/{id}")))
        .header("Authorization", format!("Bearer {}", ctx.jwt))
        .json(&serde_json::json!({
            "name": "Caisse 2",
            "accountType": "Asset",
            "role": null,
            "postable": true,
            "version": 1
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200, "{}", r.text().await.unwrap());
}
