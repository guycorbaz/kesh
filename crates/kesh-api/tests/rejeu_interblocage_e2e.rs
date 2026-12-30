//! Rejeu sur interblocage — Story 15-5e1 (AC4, tests 1 à 5 et 7 ; #463, #491,
//! #536 pour la validation) ; Story 15-12a (tests 9 et 10 : clôture et création
//! d'un exercice ; #543).
//!
//! Chaque test « route victime » monte un interblocage **déterministe** sur le
//! patron de `accept_replays_the_batch_when_it_is_the_deadlock_victim`
//! (`reconciliation_e2e.rs`) :
//!
//! 1. une transaction de test s'**alourdit** (500 lignes insérées dans une
//!    table de lest : InnoDB choisit pour victime la transaction la plus
//!    légère), puis tient la ressource que la route demandera **en second** ;
//! 2. la route, lancée en tâche, est vue en attente sur cette ressource
//!    (`kesh_db::test_fixtures::attendre_une_requete_en_cours`) ;
//! 3. la transaction de test demande la ressource que la route tient **déjà** :
//!    cycle, InnoDB annule la route — et la transaction de test **doit** obtenir
//!    son verrou (`.expect`), sinon c'est elle la victime et le test ne prouve
//!    rien ;
//! 4. la transaction de test annule ; la route rejoue et réussit.
//!
//! **Le témoin du rejeu** (choix C74) : le code de retour et les comptes ne
//! départagent pas « annulée puis rejouée » de « réussie du premier coup ».
//! Chaque test exige donc l'événement `warn!` de `kesh_db::retry` qui porte le
//! nom de l'opération (`common::capture_rejeu`).
//!
//! ⚠️ **Harnais recopié** (`test_config`, `spawn_app`, `forge_jwt`), comme
//! dans chacun des fichiers E2E de ce répertoire : copie assumée (choix C70) —
//! factoriser le harnais de tous les fichiers est une dette antérieure.

mod common;

use kesh_db::entities::Acteur;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use chrono::{NaiveDate, TimeDelta, Utc};
use common::capture_rejeu::CaptureRejeu;
use common::interblocage::transaction_lourde;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::errors::AppError;
use kesh_api::{AppState, build_router};
use kesh_db::entities::{ContactType, NewContact};
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::contacts;
use kesh_db::test_fixtures::{
    SeededCompany, attendre_une_requete_en_cours, designate_rounding_account,
    disable_rounding_to_5_centimes, seed_accounting_company,
};
use serde_json::{Value, json};
use sqlx::{Connection, MySql, MySqlPool, Transaction};

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

// ============================================================
// Harnais (recopié — patron reconciliation_e2e.rs)
// ============================================================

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
            Err(e) => panic!("test server did not become ready within 2s: {e}"),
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

// ============================================================
// Montage commun
// ============================================================

/// Une société de `seed_accounting_company` (réglages de facturation, quatre
/// taux de TVA, cinq comptes, exercice 2020-2030, deux `Admin`), le serveur et
/// un JWT `Admin`.
struct Contexte {
    app: Arc<TestApp>,
    jwt: String,
    societe: SeededCompany,
}

impl Contexte {
    fn company_id(&self) -> i64 {
        self.societe.company_id
    }

    fn compte(&self, numero: &str) -> i64 {
        self.societe.accounts[numero]
    }
}

async fn monter(pool: &MySqlPool) -> Contexte {
    let societe = seed_accounting_company(pool)
        .await
        .expect("seed_accounting_company");
    let app = Arc::new(spawn_app(pool.clone()).await);
    let jwt = forge_jwt(societe.admin_user_id, "Admin", societe.company_id);
    Contexte { app, jwt, societe }
}

fn aujourd_hui() -> NaiveDate {
    // Story 35-5a — le jour du serveur (horloge de test, jour suisse).
    crate::common::jour::aujourd_hui_test()
}

/// L'exercice **ouvert qui couvre aujourd'hui**, créé s'il manque — sans date
/// codée en dur (patron `ensure_fiscal_year_today`) : l'exercice 2020-2030 de
/// `seed_accounting_company` cessera de couvrir aujourd'hui en 2031.
async fn exercice_du_jour(pool: &MySqlPool, company_id: i64) -> i64 {
    let today = aujourd_hui();
    let couvrant: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM fiscal_years WHERE company_id = ? AND start_date <= ? \
         AND end_date >= ? AND status = 'Open' LIMIT 1",
    )
    .bind(company_id)
    .bind(today)
    .bind(today)
    .fetch_optional(pool)
    .await
    .unwrap();
    if let Some(id) = couvrant {
        return id;
    }
    let year = chrono::Datelike::year(&today);
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, ?, ?, ?, 'Open')",
    )
    .bind(company_id)
    .bind(format!("Exercice {year} (rejeu)"))
    .bind(NaiveDate::from_ymd_opt(year, 1, 1).unwrap())
    .bind(NaiveDate::from_ymd_opt(year, 12, 31).unwrap())
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Lance une requête en tâche ; rend `(statut, corps)`.
fn requete_en_tache(
    ctx: &Contexte,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> tokio::task::JoinHandle<(u16, Value)> {
    let app = ctx.app.clone();
    let jwt = ctx.jwt.clone();
    let url = app.url(chemin);
    tokio::spawn(async move {
        let mut req = app.client.request(methode, url).bearer_auth(jwt);
        if let Some(c) = corps {
            req = req.json(&c);
        }
        let resp = req.send().await.unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    })
}

async fn requete(
    ctx: &Contexte,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    requete_en_tache(ctx, methode, chemin, corps).await.unwrap()
}

/// Un contact client (semé par le dépôt).
async fn contact(pool: &MySqlPool, ctx: &Contexte, nom: &str, fournisseur: bool) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(ctx.societe.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: ctx.company_id(),
            contact_type: ContactType::Entreprise,
            name: nom.into(),
            first_name: None,
            last_name: None,
            is_client: !fournisseur,
            is_supplier: fournisseur,
            address: None,
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .expect("contact")
    .id
}

/// Une facture client brouillon, **par la route** `POST /api/v1/invoices`,
/// datée du jour, une ligne à 8,1 %. Aide locale passant par les routes — ce
/// n'est pas une copie de `seed_validated_invoice`.
async fn facture_brouillon(pool: &MySqlPool, ctx: &Contexte, prix_ht: &str) -> i64 {
    let client = contact(pool, ctx, "Client du rejeu", false).await;
    let (status, corps) = requete(
        ctx,
        reqwest::Method::POST,
        "/api/v1/invoices",
        Some(json!({
            "contactId": client,
            "date": aujourd_hui().to_string(),
            "lines": [
                {"description": "Conseil", "quantity": "1", "unitPrice": prix_ht, "vatRate": "8.10"}
            ]
        })),
    )
    .await;
    assert_eq!(status, 201, "création de la facture : {corps}");
    corps["id"].as_i64().unwrap()
}

/// Une facture client validée par les routes (création puis validation).
async fn facture_validee(pool: &MySqlPool, ctx: &Contexte, prix_ht: &str) -> i64 {
    let id = facture_brouillon(pool, ctx, prix_ht).await;
    let (status, corps) = requete(
        ctx,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{id}/validate"),
        None,
    )
    .await;
    assert_eq!(status, 200, "validation : {corps}");
    id
}

async fn compter(pool: &MySqlPool, sql: &str, id: i64) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Les étapes 2 à 4 du patron : attendre la route sur `motifs`, fermer le cycle
/// par `fermeture` (la ressource que la route tient déjà), annuler la
/// transaction de test, rendre la réponse de la route.
async fn victime(
    pool: &MySqlPool,
    mut lourde: Transaction<'static, MySql>,
    route: tokio::task::JoinHandle<(u16, Value)>,
    motifs: &[&str],
    fermeture: &str,
    id_ferme: i64,
) -> (u16, Value) {
    let bloquee = attendre_une_requete_en_cours(pool, motifs, || route.is_finished()).await;
    assert!(
        bloquee,
        "la route devait attendre sur {motifs:?} — le montage ne prouve rien sinon"
    );
    sqlx::query(sqlx::AssertSqlSafe(fermeture))
        .bind(id_ferme)
        .fetch_all(&mut *lourde)
        .await
        .expect("la transaction de test doit survivre à l'interblocage");
    lourde.rollback().await.unwrap();
    route.await.unwrap()
}

// ============================================================
// Test 1 — le prédicat et l'enveloppe AppError, sur une vraie 1213
// ============================================================

/// Provoque une **vraie** 1213 sur une table sentinelle, par deux connexions
/// dédiées, et rend l'erreur de la victime passée par `map_db_error`.
async fn provoquer_un_interblocage(pool: &MySqlPool) -> DbError {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS sentinelle_rejeu (id BIGINT PRIMARY KEY, v INT) ENGINE=InnoDB",
    )
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("INSERT IGNORE INTO sentinelle_rejeu (id, v) VALUES (1, 0), (2, 0)")
        .execute(pool)
        .await
        .unwrap();
    let mut lourde = transaction_lourde(pool).await;
    sqlx::query("SELECT id FROM sentinelle_rejeu WHERE id = 1 FOR UPDATE")
        .fetch_one(&mut *lourde)
        .await
        .unwrap();
    let mut legere = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM sentinelle_rejeu WHERE id = 2 FOR UPDATE")
        .fetch_one(&mut *legere)
        .await
        .unwrap();
    let attente = tokio::spawn(async move {
        let r = sqlx::query("SELECT id FROM sentinelle_rejeu WHERE id = 1 FOR UPDATE /* legere */")
            .fetch_one(&mut *legere)
            .await;
        let _ = legere.rollback().await;
        r.map(|_| ())
    });
    let vue = attendre_une_requete_en_cours(pool, &["sentinelle_rejeu", "legere"], || {
        attente.is_finished()
    })
    .await;
    assert!(vue, "la transaction légère devait attendre la ligne 1");
    sqlx::query("SELECT id FROM sentinelle_rejeu WHERE id = 2 FOR UPDATE")
        .fetch_one(&mut *lourde)
        .await
        .expect("la transaction lourde doit survivre à l'interblocage");
    lourde.rollback().await.unwrap();
    let erreur = attente
        .await
        .unwrap()
        .expect_err("la transaction légère devait être la victime");
    map_db_error(erreur)
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn the_predicates_and_the_app_envelope_recognise_a_real_deadlock(pool: MySqlPool) {
    // (a) Le prédicat, sur une vraie 1213 passée par `map_db_error`.
    let erreur = provoquer_un_interblocage(&pool).await;
    assert!(
        kesh_db::retry::is_deadlock_error(&erreur),
        "une 1213 doit rester `DbError::Sqlx` et être reconnue : {erreur:?}"
    );
    let app_err = AppError::Database(erreur);
    assert!(kesh_api::retry::is_app_deadlock(&app_err));

    // (b) Négatif : un dépassement d'attente (1205).
    let mut tient = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM sentinelle_rejeu WHERE id = 1 FOR UPDATE")
        .fetch_one(&mut *tient)
        .await
        .unwrap();
    // ⚠️ Le délai d'une seconde est une variable de SESSION : un `ROLLBACK` ne
    // la remet pas. Rendue au pool, cette connexion pourrait servir de
    // transaction légère à (d), où une attente de plus d'une seconde finirait
    // en 1205 au lieu de la 1213 attendue (revue P1, B-1). La connexion est
    // donc DÉTACHÉE du pool et fermée après usage.
    let mut attend = pool.acquire().await.unwrap();
    sqlx::query("SET SESSION innodb_lock_wait_timeout = 1")
        .execute(&mut *attend)
        .await
        .unwrap();
    sqlx::query("START TRANSACTION")
        .execute(&mut *attend)
        .await
        .unwrap();
    let delai = sqlx::query("SELECT id FROM sentinelle_rejeu WHERE id = 1 FOR UPDATE")
        .fetch_one(&mut *attend)
        .await
        .expect_err("l'attente devait dépasser une seconde");
    sqlx::query("ROLLBACK").execute(&mut *attend).await.unwrap();
    attend.detach().close().await.unwrap();
    tient.rollback().await.unwrap();
    let delai = map_db_error(delai);
    assert!(
        !kesh_db::retry::is_deadlock_error(&delai),
        "un 1205 n'est pas un interblocage : {delai:?}"
    );
    assert!(!kesh_api::retry::is_app_deadlock(&AppError::Database(
        delai
    )));

    // (c) Négatif : une erreur métier.
    assert!(!kesh_db::retry::is_deadlock_error(
        &DbError::OptimisticLockConflict
    ));
    assert!(!kesh_api::retry::is_app_deadlock(&AppError::Database(
        DbError::OptimisticLockConflict
    )));

    // (d) L'enveloppe : une vraie 1213 au premier appel, `Ok` au second.
    let appels = Arc::new(AtomicU32::new(0));
    let resultat = kesh_api::retry::retry_app_on_deadlock("test::rejeu", || {
        let appels = appels.clone();
        let pool = pool.clone();
        async move {
            if appels.fetch_add(1, Ordering::SeqCst) == 0 {
                Err(AppError::Database(provoquer_un_interblocage(&pool).await))
            } else {
                Ok(42)
            }
        }
    })
    .await;
    assert_eq!(resultat.ok(), Some(42), "la 1213 doit être rejouée");
    assert_eq!(
        appels.load(Ordering::SeqCst),
        2,
        "deux appels : la victime, le rejeu"
    );

    // (e) L'enveloppe : une erreur métier n'est pas rejouée — ni rejeu ni
    // épuisement journalisés.
    let capture = CaptureRejeu::installer();
    let appels = Arc::new(AtomicU32::new(0));
    let resultat: Result<(), AppError> =
        kesh_api::retry::retry_app_on_deadlock("test::rejeu", || {
            let appels = appels.clone();
            async move {
                appels.fetch_add(1, Ordering::SeqCst);
                Err(AppError::Database(DbError::OptimisticLockConflict))
            }
        })
        .await;
    assert!(matches!(
        resultat,
        Err(AppError::Database(DbError::OptimisticLockConflict))
    ));
    assert_eq!(
        appels.load(Ordering::SeqCst),
        1,
        "une erreur métier : un seul appel"
    );
    assert!(capture.operations().is_empty() && capture.epuisements().is_empty());

    // (f) L'enveloppe épuisée (revue P1, E-3) : une vraie 1213 à chacune des
    // trois tentatives → deux `warn!` de rejeu, puis un `error!` qui nomme
    // l'opération, et l'erreur remonte telle quelle.
    let appels = Arc::new(AtomicU32::new(0));
    let resultat: Result<(), AppError> =
        kesh_api::retry::retry_app_on_deadlock("test::epuise", || {
            let appels = appels.clone();
            let pool = pool.clone();
            async move {
                appels.fetch_add(1, Ordering::SeqCst);
                Err(AppError::Database(provoquer_un_interblocage(&pool).await))
            }
        })
        .await;
    assert!(
        matches!(&resultat, Err(e) if kesh_api::retry::is_app_deadlock(e)),
        "la dernière 1213 remonte : {resultat:?}"
    );
    assert_eq!(appels.load(Ordering::SeqCst), 3, "trois tentatives");
    assert_eq!(capture.operations(), vec!["test::epuise"; 2]);
    assert_eq!(
        capture.epuisements(),
        vec!["test::epuise"],
        "l'épuisement du rejeu doit être journalisé avec le nom de l'opération"
    );
}

// ============================================================
// Test 2 — règlement client victime (#491)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn settlement_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    disable_rounding_to_5_centimes(&pool, ctx.company_id())
        .await
        .unwrap();
    let capture = CaptureRejeu::installer();
    let facture = facture_validee(&pool, &ctx, "100.00").await;
    let exercice = exercice_du_jour(&pool, ctx.company_id()).await;
    let ecritures_avant = compter(
        &pool,
        "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
        ctx.company_id(),
    )
    .await;

    // (1) La transaction de test : lourde, puis l'exercice.
    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(exercice)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    // (2) Le règlement par compte interne : facture, compte, puis l'exercice.
    //     Story 34-5 (#951) : avec la version de la facture, lue avant l'envoi
    //     par une lecture ordinaire, que le verrou de la lourde ne bloque pas.
    //     La tentative annulée laisse la version intacte : le rejeu passe.
    let version = common::invoice_version(&pool, facture).await;
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{facture}/settlements"),
        Some(json!({
            "settlementType": "internal_account",
            "accountId": ctx.compte("1000"),
            "amount": "108.10",
            "settledOn": aujourd_hui().to_string(),
            "version": version,
        })),
    );
    // (3) La facture, que tient la route.
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["fiscal_years", "FOR UPDATE"],
        "SELECT id FROM invoices WHERE id = ? FOR UPDATE",
        facture,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = ?",
            facture
        )
        .await,
        1,
        "un seul règlement"
    );
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        ecritures_avant + 1,
        "une seule écriture de règlement"
    );
    capture.exiger_un_rejeu("invoices::settle");
}

// ============================================================
// Test 3 — annulation d'un règlement victime (#463)
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn settlement_cancellation_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    disable_rounding_to_5_centimes(&pool, ctx.company_id())
        .await
        .unwrap();
    let capture = CaptureRejeu::installer();
    let facture = facture_validee(&pool, &ctx, "100.00").await;
    let (status, corps) = requete(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{facture}/settlements"),
        Some(json!({
            "settlementType": "internal_account",
            "accountId": ctx.compte("1000"),
            "amount": "108.10",
            "settledOn": aujourd_hui().to_string(),
            "version": common::invoice_version(&pool, facture).await,
        })),
    )
    .await;
    assert_eq!(status, 200, "règlement préalable : {corps}");
    let reglement: i64 =
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE invoice_id = ?")
            .bind(facture)
            .fetch_one(&pool)
            .await
            .unwrap();
    let exercice = exercice_du_jour(&pool, ctx.company_id()).await;
    let ecritures_avant = compter(
        &pool,
        "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
        ctx.company_id(),
    )
    .await;

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(exercice)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    // La route tient la facture et le règlement, puis attend l'exercice de
    // l'écriture de règlement (étape (2-bis) de `cancel_settlement_in_tx`).
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{facture}/settlements/{reglement}/cancel"),
        None,
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["JOIN fiscal_years fy", "FOR UPDATE"],
        "SELECT id FROM invoices WHERE id = ? FOR UPDATE",
        facture,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = ?",
            facture
        )
        .await,
        0,
        "le règlement est retiré, une fois"
    );
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        ecritures_avant + 1,
        "une seule contre-passation"
    );
    capture.exiger_un_rejeu("invoices::cancel_settlement");
}

// ============================================================
// Test 4 — validation victime : le cycle de #536
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn validation_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    // L'arrondi reste ACTIF, exprès : HT 100.10 à 8,1 % → TTC 108.21, arrondi à
    // 108.20 — la validation prend le compte d'arrondi (étape (2 bis')).
    let arrondi = designate_rounding_account(&pool, ctx.company_id())
        .await
        .unwrap();
    let designe: Option<i64> = sqlx::query_scalar(
        "SELECT default_rounding_account_id FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(ctx.company_id())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        designe,
        Some(arrondi),
        "le compte d'arrondi doit être désigné (la ligne des réglages existe)"
    );
    let capture = CaptureRejeu::installer();
    let facture = facture_brouillon(&pool, &ctx, "100.10").await;
    let exercice = exercice_du_jour(&pool, ctx.company_id()).await;

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(exercice)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{facture}/validate"),
        None,
    );
    // Le compte d'arrondi, que tient la route — l'ordre exercice → arrondi du
    // lot de rapprochement.
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["fiscal_years", "FOR UPDATE"],
        "SELECT id FROM accounts WHERE id = ? FOR UPDATE",
        arrondi,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["status"], "validated", "{corps}");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        1,
        "une seule écriture de vente"
    );
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM journal_entry_lines WHERE account_id = ?",
            arrondi
        )
        .await,
        1,
        "l'écart d'arrondi est passé"
    );
    capture.exiger_un_rejeu("invoices::validate");
}

// ============================================================
// Test 5 — validation d'une facture fournisseur victime (choix C66 ;
// Story v017-4a, #849 : la saisie crée un brouillon sans écriture, c'est la
// VALIDATION qui prend l'ordre de l'AC5 — le montage est le même)
// ============================================================

/// Un brouillon de facture fournisseur créé par la route (aucune écriture) ;
/// rend `(id, version)`.
async fn brouillon_fournisseur(ctx: &Contexte, fournisseur: i64, charge: i64) -> (i64, i64) {
    let (status, corps) = requete(
        ctx,
        reqwest::Method::POST,
        "/api/v1/supplier-invoices",
        Some(json!({
            "contactId": fournisseur,
            "invoiceDate": aujourd_hui().to_string(),
            "lines": [{
                "description": "Fournitures",
                "quantity": "1",
                "unitPrice": "50.00",
                "vatRate": "0",
                "expenseAccountId": charge,
            }],
        })),
    )
    .await;
    assert_eq!(status, 201, "brouillon : {corps}");
    assert_eq!(corps["status"], "draft", "{corps}");
    (
        corps["id"].as_i64().unwrap(),
        corps["version"].as_i64().unwrap(),
    )
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn supplier_invoice_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let fournisseur = contact(&pool, &ctx, "Fournisseur du rejeu", true).await;
    // Le compte créanciers, exigé après l'exercice.
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(ctx.compte("2000"))
    .bind(ctx.company_id())
    .execute(&pool)
    .await
    .unwrap();
    let charge = ctx.compte("4000");
    let exercice = exercice_du_jour(&pool, ctx.company_id()).await;
    let (facture, version) = brouillon_fournisseur(&ctx, fournisseur, charge).await;
    let capture = CaptureRejeu::installer();

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(exercice)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    // La route tient la facture, la ligne des réglages et le compte de charge
    // (ordre de l'AC5), puis attend l'exercice.
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/supplier-invoices/{facture}/validate"),
        Some(json!({ "version": version })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["fiscal_years", "FOR UPDATE"],
        "SELECT id FROM accounts WHERE id = ? FOR UPDATE",
        charge,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["status"], "open", "{corps}");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM supplier_invoices WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        1,
        "une seule facture fournisseur"
    );
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        1,
        "une seule écriture d'achat"
    );
    capture.exiger_un_rejeu("supplier_invoices::validate");
}

/// Story v017-4a (#849) — la **dévalidation** d'une facture fournisseur,
/// victime : la route tient la facture (`FOR UPDATE`, puis l'`UPDATE` qui la
/// ramène au brouillon) et attend l'écriture d'achat et son exercice
/// (`delete_in_tx`, étape 2), que tient la transaction lourde ; celle-ci
/// demande alors la facture — cycle. La route rejouée aboutit : brouillon,
/// écriture supprimée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn supplier_invoice_unvalidation_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let fournisseur = contact(&pool, &ctx, "Fournisseur du rejeu", true).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(ctx.compte("2000"))
    .bind(ctx.company_id())
    .execute(&pool)
    .await
    .unwrap();
    let charge = ctx.compte("4000");
    let exercice = exercice_du_jour(&pool, ctx.company_id()).await;
    let (facture, version) = brouillon_fournisseur(&ctx, fournisseur, charge).await;
    let (status, validee) = requete(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/supplier-invoices/{facture}/validate"),
        Some(json!({ "version": version })),
    )
    .await;
    assert_eq!(status, 200, "{validee}");
    let capture = CaptureRejeu::installer();

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(exercice)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/supplier-invoices/{facture}/unvalidate"),
        Some(json!({ "version": validee["version"] })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["fiscal_year_id", "FOR UPDATE"],
        "SELECT id FROM supplier_invoices WHERE id = ? FOR UPDATE",
        facture,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["status"], "draft", "{corps}");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        0,
        "l'écriture d'achat est supprimée"
    );
    capture.exiger_un_rejeu("supplier_invoices::unvalidate");
}

// ============================================================
// Test 7 — enregistrement des réglages de facturation victime (choix C70, C74)
// ============================================================

/// ⚠️ **Le cycle de ce montage est celui de MariaDB 10.11, la version
/// épinglée** : un `S` tenu par le test, l'`X` de la route en attente — depuis
/// la Story 15-6c, celui du `SELECT … FOR UPDATE` de `before`, et non plus de
/// l'`UPDATE` —, le test qui demande l'`X`. Sur MySQL ≥ 8.0.18 et MariaDB ≥ 11.4.5
/// (MDEV-34877), le détenteur du `S` reçoit l'`X` sans attendre ; le cycle ne
/// s'y forme que par le verrou partagé que l'`INSERT IGNORE` de la route pose
/// sur la ligne existante (R3-7, mesurée vraie sur 10.11.16 — Story 15-5e1,
/// T0). Un rouge du **témoin** après une montée de version dit que le montage
/// ne forme plus son cycle, non que le rejeu est cassé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn invoice_settings_update_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    // La ligne des réglages existe (semée) ; la version courante, lue avant la
    // transaction de test.
    let (status, mut corps) = requete(
        &ctx,
        reqwest::Method::GET,
        "/api/v1/company/invoice-settings",
        None,
    )
    .await;
    assert_eq!(status, 200, "{corps}");
    let version = corps["version"].as_i64().unwrap();
    // Un corps qui CHANGE un réglage : un corps identique est un no-op
    // court-circuité avant l'UPDATE, et la route n'attendrait rien.
    corps["invoiceNumberFormat"] = json!("R-{YEAR}-{SEQ:04}");
    let audits_avant: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'company_invoice_settings.updated'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query(
        "SELECT company_id FROM company_invoice_settings WHERE company_id = ? LOCK IN SHARE MODE",
    )
    .bind(ctx.company_id())
    .fetch_one(&mut *lourde)
    .await
    .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::PUT,
        "/api/v1/company/invoice-settings",
        Some(corps),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        // Story 15-6c (AC2) : `before` est lu en `FOR UPDATE` — c'est là, et non
        // plus à l'`UPDATE`, que la route attend le `S` du test (promotion S → X
        // après son `INSERT IGNORE`). Même cycle, autre point d'attente : le motif
        // suit la forme du verrou.
        &["FROM company_invoice_settings", "FOR UPDATE"],
        "SELECT company_id FROM company_invoice_settings WHERE company_id = ? FOR UPDATE",
        ctx.company_id(),
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(
        corps["version"].as_i64(),
        Some(version + 1),
        "la version incrémentée une seule fois"
    );
    assert_eq!(corps["invoiceNumberFormat"], "R-{YEAR}-{SEQ:04}");
    let audits_apres: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'company_invoice_settings.updated'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audits_apres, audits_avant + 1, "une seule entrée d'audit");
    capture.exiger_un_rejeu("company_invoice_settings::update");
}

// ============================================================
// Test 8 — rapprochement manuel victime (Story 15-5e2, AC2 ; choix C86)
// ============================================================

/// Un compte bancaire lié au compte de grand livre `1100` de la société, et
/// une transaction bancaire `pending` datée du jour, de `montant` CHF.
async fn transaction_bancaire_en_attente(
    pool: &MySqlPool,
    ctx: &Contexte,
    montant: &str,
) -> (i64, i64) {
    use kesh_db::entities::{
        BankImportSourceFormat, NewBankAccount, NewBankImport, NewBankTransaction,
    };
    use kesh_db::repositories::{bank_accounts, bank_imports};
    use std::str::FromStr;

    let compte_bancaire = bank_accounts::create(
        pool,
        NewBankAccount {
            company_id: ctx.company_id(),
            bank_name: "UBS".into(),
            iban: "CH4431999123000889013".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .expect("compte bancaire")
    .id;
    sqlx::query(
        "UPDATE bank_accounts SET journal_account_id = ?, version = version + 1 WHERE id = ?",
    )
    .bind(ctx.compte("1100"))
    .bind(compte_bancaire)
    .execute(pool)
    .await
    .unwrap();

    let jour = aujourd_hui();
    let montant = rust_decimal::Decimal::from_str(montant).unwrap();
    let mut tx = pool.begin().await.unwrap();
    let (_, inserees) = bank_imports::create_with_transactions(
        &mut tx,
        NewBankImport {
            company_id: ctx.company_id(),
            bank_account_id: compte_bancaire,
            filename: "releve.xml".into(),
            file_hash: format!("{:0>64}", "rejeu-manuel"),
            source_format: BankImportSourceFormat::Camt053V04,
            statement_id: Some("REJEU-8".into()),
            period_from: jour,
            period_to: jour,
            opening_balance: None,
            closing_balance: None,
            transaction_count: 1,
            imported_by_user_id: ctx.societe.admin_user_id,
        },
        vec![NewBankTransaction {
            company_id: ctx.company_id(),
            bank_account_id: compte_bancaire,
            booking_date: jour,
            value_date: Some(jour),
            amount: montant,
            currency: "CHF".into(),
            reference: Some("REJEU-MANUEL".into()),
            details: "Frais du rejeu".into(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: None,
            counterparty_email: None,
            provider_type: None,
        }],
    )
    .await
    .expect("import bancaire");
    tx.commit().await.unwrap();
    (compte_bancaire, inserees[0].id)
}

/// ⛔ **Le seul test dynamique de la famille `AppError` avec verrou nommé**
/// (Story 15-5e2, finding F6-1) : 1213 levé sous le verrou nommé du compte
/// bancaire, `rollback` puis `RELEASE_LOCK` par `with_account_lock_past_commit`,
/// converti par le `match` de `post_manual_once`, nouvelle tentative.
///
/// Montage **avec projet** : la route prend l'exercice `FOR UPDATE` (étape 6)
/// **puis** la sentinelle `companies` (étape 6bis, `validate_taggable_in_tx`).
/// La transaction de test, lourde, tient la sentinelle ; la route bloque sur
/// elle ; la transaction de test demande l'exercice : cycle, la route est la
/// victime. Le verrou nommé, hors du graphe d'InnoDB, ne participe pas au
/// cycle — la transaction de test ne le demande pas. Cycle formé à la main
/// sur MariaDB 10.11.16 en T0 (Dev Agent Record de la 15-5e2).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn manual_match_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let exercice = exercice_du_jour(&pool, ctx.company_id()).await;
    let (compte_bancaire, transaction) =
        transaction_bancaire_en_attente(&pool, &ctx, "-150.00").await;
    let projet = sqlx::query(
        "INSERT INTO projects (company_id, parent_id, code, name, archived) \
         VALUES (?, NULL, 'REJEU-8', 'Projet du rejeu', FALSE)",
    )
    .bind(ctx.company_id())
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let ecritures_avant = compter(
        &pool,
        "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
        ctx.company_id(),
    )
    .await;
    let capture = CaptureRejeu::installer();

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM companies WHERE id = ? FOR UPDATE")
        .bind(ctx.company_id())
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    // La route tient l'exercice (étape 6), puis attend la sentinelle (6bis).
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/reconciliation/manual",
        Some(json!({
            "bankAccountId": compte_bancaire,
            "bankTransactionId": transaction,
            "counterpartyAccountId": ctx.compte("4000"),
            "description": "Frais du rejeu",
            "projectId": projet,
        })),
    );
    // Revue P1 de la 15-5e2 (L-1/B-2) : la route a fait ses pré-lectures et
    // attend la sentinelle ; on marque la transaction bancaire comme rejetée
    // (validée, hors de toute transaction tenue) AVANT de fermer le cycle. La
    // tentative rejouée doit lire cette valeur — l'audit en écrivait une
    // pré-lue, périmée, tant qu'elle était capturée avant la première
    // tentative.
    assert!(
        attendre_une_requete_en_cours(&pool, &["companies", "FOR UPDATE"], || route.is_finished())
            .await,
        "la route devait attendre la sentinelle"
    );
    sqlx::query("UPDATE bank_transactions SET auto_match_rejected_at = NOW(3) WHERE id = ?")
        .bind(transaction)
        .execute(&pool)
        .await
        .unwrap();
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["companies", "FOR UPDATE"],
        "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE",
        exercice,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        ecritures_avant + 1,
        "une seule écriture créée"
    );
    let (statut, rapprochee_par): (String, Option<i64>) =
        sqlx::query_as("SELECT status, matched_entry_id FROM bank_transactions WHERE id = ?")
            .bind(transaction)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        statut, "reconciled",
        "la transaction bancaire est rapprochée"
    );
    assert_eq!(
        rapprochee_par,
        corps["journalEntryId"].as_i64(),
        "rapprochée une seule fois, par l'écriture rendue"
    );
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM audit_log WHERE action = 'reconciliation.manual_matched' \
             AND entity_id = ?",
            transaction
        )
        .await,
        1,
        "une seule entrée d'audit"
    );
    let rejetee_avant: Option<String> = sqlx::query_scalar(
        "SELECT CAST(JSON_EXTRACT(details_json, '$.was_previously_rejected') AS CHAR) FROM audit_log \
         WHERE action = 'reconciliation.manual_matched' AND entity_id = ?",
    )
    .bind(transaction)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        rejetee_avant.as_deref(),
        Some("true"),
        "⛔ l'audit écrit ce que la tentative rejouée a lu, pas une pré-lecture périmée"
    );
    capture.exiger_un_rejeu("reconciliation::manual");
}

// ============================================================
// Story 15-6a (test 15) — l'avoir victime sur l'attente neuve de ses comptes
// ============================================================

/// Le rejeu de `POST /api/v1/credit-notes` (posé par la Story 15-5e2) couvre
/// l'attente **neuve** que la Story 15-6a crée : le verrou partagé des comptes
/// de l'avoir, pris avant l'exercice (AC6).
///
/// Montage déterministe (patron du fichier) : la transaction de test, alourdie
/// (table de lest hors de tout flux métier — un lest dans une table applicative
/// poserait des verrous de clé étrangère sur `accounts` et changerait le cycle),
/// tient la créance 1100 en exclusif ; l'avoir, qui tient déjà la facture et les
/// réglages, est vu en attente de son `LOCK IN SHARE MODE` sur `accounts` ; la
/// transaction de test demande alors la facture → cycle, InnoDB annule l'avoir
/// (la plus légère), la transaction de test annule, et le rejeu repart à neuf :
/// 201, un seul avoir, facture annulée, premier numéro d'avoir.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn credit_note_route_replays_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    disable_rounding_to_5_centimes(&pool, ctx.company_id())
        .await
        .unwrap();
    let capture = CaptureRejeu::installer();
    let facture = facture_validee(&pool, &ctx, "100.00").await;

    // (1) La transaction de test : lourde, puis la créance de la vente.
    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM accounts WHERE id = ? FOR UPDATE")
        .bind(ctx.compte("1100"))
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    // (2) L'avoir : facture, réglages, puis le verrou partagé de ses comptes.
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/credit-notes",
        Some(json!({ "invoiceId": facture, "date": aujourd_hui().to_string() })),
    );
    // (3) La facture, que tient l'avoir.
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["FROM accounts", "LOCK IN SHARE MODE"],
        "SELECT id FROM invoices WHERE id = ? FOR UPDATE",
        facture,
    )
    .await;

    assert_eq!(status, 201, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM credit_notes WHERE invoice_id = ?",
            facture
        )
        .await,
        1,
        "un seul avoir"
    );
    let statut: String = sqlx::query_scalar("SELECT status FROM invoices WHERE id = ?")
        .bind(facture)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(statut, "cancelled");
    // Premier numéro : la tentative annulée n'a rien consommé (le compteur se
    // rembobine au rollback), la séquence n'a servi qu'une fois.
    assert_eq!(
        compter(
            &pool,
            "SELECT CAST(COALESCE(SUM(next_number - 1), 0) AS SIGNED) FROM credit_note_number_sequences \
             WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        1,
        "un seul numéro d'avoir tiré : {corps}"
    );
    capture.exiger_un_rejeu("credit_notes::create");
}

// ============================================================
// Tests 9 et 10 — clôture et création d'un exercice victimes (Story 15-12a,
// AC 6 ; #543)
// ============================================================

/// Insère un exercice `année` (1er janvier – 31 décembre) de statut `statut`,
/// par SQL : le montage pose un état, il ne teste pas la création.
async fn exercice_sql(pool: &MySqlPool, company_id: i64, annee: i32, statut: &str) -> i64 {
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(format!("Exercice {annee} (rejeu)"))
    .bind(NaiveDate::from_ymd_opt(annee, 1, 1).unwrap())
    .bind(NaiveDate::from_ymd_opt(annee, 12, 31).unwrap())
    .bind(statut)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Test 9 — `POST /fiscal-years/{N}/close`, victime, est **rejouée**.
///
/// Montage : M **clos**, N **ouvert**, M < N (antérieurs à l'exercice
/// 2020-2030 du semis). La transaction lourde tient N ; la clôture, lancée en
/// tâche, verrouille M **par sa clé primaire** à l'étape (b') — explicitement,
/// quel que soit son statut — puis est vue en attente de N à l'étape (c)
/// (motif de `LOCK_IN_COMPANY_SQL` ; l'exécution étant séquentielle, voir (c)
/// en cours prouve que (b') a rendu et tient M). La transaction demande M :
/// cycle ; InnoDB annule la clôture, plus légère ; la transaction obtient M
/// (`.expect`), annule ; la route rejoue et rend **200**, N clos.
///
/// ⛔ **Tue la mutation (ix)** (appeler `fiscal_years::close` hors de son
/// enveloppe dans la route) : 500, et pas de témoin de rejeu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiscal_year_close_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    let m = exercice_sql(&pool, ctx.company_id(), 2010, "Closed").await;
    let n = exercice_sql(&pool, ctx.company_id(), 2015, "Open").await;

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(n)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/fiscal-years/{n}/close"),
        None,
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["SELECT id, company_id", "WHERE id = ", "FOR UPDATE"],
        "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE",
        m,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["status"], "Closed");
    let audits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'fiscal_year.closed' AND entity_id = ?",
    )
    .bind(n)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audits, 1, "une seule entrée d'audit");
    capture.exiger_un_rejeu("fiscal_years::close");
}

/// Test 10 — `POST /fiscal-years`, victime, est **rejouée**.
///
/// Montage (mesuré en T0, Story 15-12a) : M **clos**, Y **ouvert**, M < X < Y.
/// La transaction lourde tient Y ; la création de X, lancée en tâche, lit — donc
/// verrouille — M dans son pré-contrôle de chevauchement, et bute sur Y (borne
/// de ce parcours, ou sa garde `find_later_closed_in_tx` : le motif tolère les
/// deux, seule la création s'exécute pendant l'attente). La transaction demande
/// M : cycle ; la création, plus légère, est annulée ; la transaction obtient M,
/// annule ; la route rejoue et rend **201**.
///
/// ⛔ **Tue la mutation (x)** (appeler `fiscal_years::create` hors de son
/// enveloppe dans la route) : 500, et pas de témoin de rejeu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiscal_year_creation_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    let m = exercice_sql(&pool, ctx.company_id(), 2010, "Closed").await;
    let y = exercice_sql(&pool, ctx.company_id(), 2015, "Open").await;

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(y)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/fiscal-years",
        Some(json!({
            "name": "Exercice 2012",
            "startDate": "2012-01-01",
            "endDate": "2012-12-31"
        })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["fiscal_years", "FOR UPDATE"],
        "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE",
        m,
    )
    .await;

    assert_eq!(status, 201, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["name"], "Exercice 2012");
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM fiscal_years WHERE company_id = ? AND name = 'Exercice 2012'",
    )
    .bind(ctx.company_id())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 1, "un seul exercice créé");
    capture.exiger_un_rejeu("fiscal_years::create");
}

// ============================================================
// Story 15-1a2-i (#518) — AC15 (c) : rapprochement ‖ annulation d'un
// règlement de la même facture
// ============================================================

#[path = "../../kesh-db/tests/support/lettering_documents.rs"]
mod lettering_support;

/// Un compte bancaire lié à un compte de banque (1020, distinct de la
/// créance) et une transaction en attente par montant, datées du jour.
async fn transactions_en_attente(
    pool: &MySqlPool,
    ctx: &Contexte,
    reference: &str,
    montants: &[&str],
) -> (i64, Vec<i64>) {
    use kesh_db::entities::{
        BankImportSourceFormat, NewBankAccount, NewBankImport, NewBankTransaction,
    };
    use kesh_db::repositories::{bank_accounts, bank_imports};
    use std::str::FromStr;

    let banque = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '1020', 'Banque du rapprochement', 'Asset')",
    )
    .bind(ctx.company_id())
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let compte_bancaire = bank_accounts::create(
        pool,
        NewBankAccount {
            company_id: ctx.company_id(),
            bank_name: "UBS".into(),
            iban: "CH4431999123000889013".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .expect("compte bancaire")
    .id;
    sqlx::query(
        "UPDATE bank_accounts SET journal_account_id = ?, version = version + 1 WHERE id = ?",
    )
    .bind(banque)
    .bind(compte_bancaire)
    .execute(pool)
    .await
    .unwrap();
    let jour = aujourd_hui();
    let mut tx = pool.begin().await.unwrap();
    let (_, inserees) = bank_imports::create_with_transactions(
        &mut tx,
        NewBankImport {
            company_id: ctx.company_id(),
            bank_account_id: compte_bancaire,
            filename: "releve.xml".into(),
            file_hash: format!("{:0>64}", "lettrage-course"),
            source_format: BankImportSourceFormat::Camt053V04,
            statement_id: Some("LETTRAGE".into()),
            period_from: jour,
            period_to: jour,
            opening_balance: None,
            closing_balance: None,
            transaction_count: montants.len() as i32,
            imported_by_user_id: ctx.societe.admin_user_id,
        },
        montants
            .iter()
            .map(|m| NewBankTransaction {
                company_id: ctx.company_id(),
                bank_account_id: compte_bancaire,
                booking_date: jour,
                value_date: Some(jour),
                amount: rust_decimal::Decimal::from_str(m).unwrap(),
                currency: "CHF".into(),
                reference: Some(reference.into()),
                details: "Encaissement".into(),
                end_to_end_id: None,
                transaction_id: None,
                counterparty_iban: None,
                counterparty_name: Some("Client du rejeu".into()),
                counterparty_email: None,
                provider_type: None,
            })
            .collect(),
    )
    .await
    .expect("import bancaire");
    tx.commit().await.unwrap();
    (compte_bancaire, inserees.iter().map(|t| t.id).collect())
}

/// Une facture validée de 100.— HT (108.10 TTC) réglée de 60.— en espèces par
/// la route ; rend `(facture, règlement)`. Le rapprochement de 48.10 la
/// soldera.
async fn facture_reglee_de_60(pool: &MySqlPool, ctx: &Contexte) -> (i64, i64) {
    let facture = facture_validee(pool, ctx, "100.00").await;
    let (status, corps) = requete(
        ctx,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{facture}/settlements"),
        Some(json!({
            "settlementType": "internal_account",
            "accountId": ctx.compte("1000"),
            "amount": "60.00",
            "settledOn": aujourd_hui().to_string(),
            "version": common::invoice_version(pool, facture).await,
        })),
    )
    .await;
    assert_eq!(status, 200, "règlement partiel : {corps}");
    let reglement: i64 =
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE invoice_id = ?")
            .bind(facture)
            .fetch_one(pool)
            .await
            .unwrap();
    (facture, reglement)
}

fn accepter(
    ctx: &Contexte,
    compte_bancaire: i64,
    tx_id: i64,
    facture: i64,
) -> tokio::task::JoinHandle<(u16, Value)> {
    requete_en_tache(
        ctx,
        reqwest::Method::POST,
        "/api/v1/reconciliation/accept",
        Some(json!({
            "bankAccountId": compte_bancaire,
            "proposals": [{ "type": "invoice", "bankTransactionId": tx_id, "invoiceId": facture }],
        })),
    )
}

/// L'issue d'un `accept` : `true` accepté, `false` refusé per-proposal — et
/// jamais un code d'erreur de lettrage (un refus per-proposal est toujours un
/// refus du rapprochement, jamais `INTERNAL_ERROR`).
fn issue_du_rapprochement(status: u16, corps: &Value) -> bool {
    assert_eq!(status, 200, "pattern batch : {corps}");
    let acceptes = corps["accepted"].as_array().map(Vec::len).unwrap_or(0);
    let refuses = corps["failed"].as_array().cloned().unwrap_or_default();
    assert_eq!(acceptes + refuses.len(), 1, "{corps}");
    for f in &refuses {
        assert_ne!(f["errorCode"], "INTERNAL_ERROR", "{corps}");
    }
    acceptes == 1
}

/// AC15 (c) — entrelacement *rapprochement ‖ annulation d'un règlement de la
/// même facture* : (1) déterministe — le rapprochement attend sur `contacts`
/// (avant toute écriture) pendant que l'annulation valide, puis reprend sur un
/// reste périmé ; (2) cinq courses libres. Les deux gestes finissent toujours
/// (succès, refus per-proposal, refus de la file ou rejeu), et l'état final
/// satisfait AC5 sur toute la société.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn accept_and_settlement_cancel_interleave(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    disable_rounding_to_5_centimes(&pool, ctx.company_id())
        .await
        .unwrap();
    let _ = exercice_du_jour(&pool, ctx.company_id()).await;
    // Six factures entrelacées, plus une septième, TÉMOIN : rapprochée seule,
    // elle doit être acceptée et lettrée — sans quoi un rapprochement toujours
    // refusé (score, fenêtre) laisserait ce test vert à vide.
    let n = 7;
    let factures_reglements = {
        let mut v = Vec::new();
        for _ in 0..n {
            v.push(facture_reglee_de_60(&pool, &ctx).await);
        }
        v
    };
    let (compte_bancaire, txs) =
        transactions_en_attente(&pool, &ctx, "REJEU", &vec!["48.10"; n]).await;

    // (1) Déterministe.
    let (facture, reglement) = factures_reglements[0];
    let mut verrou = pool.acquire().await.unwrap().detach();
    sqlx::query("LOCK TABLES contacts WRITE")
        .execute(&mut verrou)
        .await
        .unwrap();
    let rapprochement = accepter(&ctx, compte_bancaire, txs[0], facture);
    let attend =
        attendre_une_requete_en_cours(&pool, &["FROM contacts"], || rapprochement.is_finished())
            .await;
    assert!(attend, "le rapprochement devait attendre sur `contacts`");
    let (status, corps) = requete(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{facture}/settlements/{reglement}/cancel"),
        None,
    )
    .await;
    assert_eq!(
        status, 200,
        "l'annulation passe pendant l'attente : {corps}"
    );
    sqlx::query("UNLOCK TABLES")
        .execute(&mut verrou)
        .await
        .unwrap();
    drop(verrou);
    let (status, corps) = rapprochement.await.unwrap();
    assert!(
        !issue_du_rapprochement(status, &corps),
        "reste périmé : refusé per-proposal ({corps})"
    );

    // Témoin.
    let (temoin, _) = factures_reglements[n - 1];
    let (status, corps) = accepter(&ctx, compte_bancaire, txs[n - 1], temoin)
        .await
        .unwrap();
    assert!(
        issue_du_rapprochement(status, &corps),
        "témoin accepté : {corps}"
    );
    assert!(
        lettering_support::lettree_document(&pool, temoin).await,
        "témoin lettré par le rapprochement"
    );
    // … puis l'annulation de son règlement de 60.— DISSOUT le groupe posé par le
    // rapprochement (revue P2, A2-7 : la partie déterministe ne passait pas par
    // la dissolution).
    let (_, reglement_temoin) = factures_reglements[n - 1];
    let (status, corps) = requete(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{temoin}/settlements/{reglement_temoin}/cancel"),
        None,
    )
    .await;
    assert_eq!(status, 200, "annulation après le rapprochement : {corps}");
    assert!(
        !lettering_support::lettree_document(&pool, temoin).await,
        "le groupe du témoin est dissous"
    );
    let dissous: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'lettering.removed' \
         AND JSON_EXTRACT(details_json, '$.documentId') = ?",
    )
    .bind(temoin)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(dissous, 1, "une dissolution tracée pour le témoin");

    // (2) Courses libres.
    for (i, (facture, reglement)) in factures_reglements.iter().enumerate().take(n - 1).skip(1) {
        let rapprochement = accepter(&ctx, compte_bancaire, txs[i], *facture);
        let annulation = requete_en_tache(
            &ctx,
            reqwest::Method::POST,
            &format!("/api/v1/invoices/{facture}/settlements/{reglement}/cancel"),
            None,
        );
        let (s1, c1) = rapprochement.await.unwrap();
        let (s2, c2) = annulation.await.unwrap();
        issue_du_rapprochement(s1, &c1);
        assert!(
            s2 == 200 || s2 == 409,
            "l'annulation finit (succès, ou refusée parce que le règlement est rapproché \
             ou retiré) : {s2} {c2}"
        );
    }

    let fautes = lettering_support::divergences_ac5(&pool, ctx.company_id(), &[]).await;
    assert!(
        fautes.is_empty(),
        "⛔ AC5 après les entrelacements :\n{}",
        fautes.join("\n")
    );
}

// ============================================================
// Story 29-4a (#651, AC4) — clore, rouvrir et lier un compte bancaire
// ============================================================

/// Un compte bancaire **non principal** de la société (un principal ne se clôt
/// pas), l'onboarding terminé (la clôture et la réouverture l'exigent,
/// `assert_onboarding_complete`) ; rend `(id, version)`.
async fn compte_bancaire(pool: &MySqlPool, ctx: &Contexte) -> (i64, i32) {
    kesh_db::test_fixtures::mark_onboarding_complete(pool)
        .await
        .expect("onboarding");
    let compte = kesh_db::repositories::bank_accounts::create(
        pool,
        kesh_db::entities::NewBankAccount {
            company_id: ctx.company_id(),
            bank_name: "Banque du rejeu".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: false,
        },
    )
    .await
    .expect("compte bancaire");
    (compte.id, compte.version)
}

/// Le **cycle à trois par la file d'attente** de T29a-4 et T29a-9 : `route`
/// (la clôture ou la réouverture de `compte`, lancée par l'appelant après que
/// `t1` a pris son partagé) est une demande exclusive **en attente** — elle ne
/// tient rien.
///
/// 1. (appelant) `t1` (alourdie) tient la ligne du compte en partagé ;
/// 2. la route est vue en attente sur son `FOR UPDATE` ;
/// 3. `t2` (alourdie) tient la ligne `companies` (`R`) en exclusif, puis
///    demande la ligne du compte en partagé, **en tâche** : elle attend
///    derrière la demande exclusive de la route (file InnoDB) ;
/// 4. `t1` demande `R`, en tâche : cycle `t1 → t2 → route → t1` ;
/// 5. l'événement de rejeu `operation` est attendu (sondage borné à 10 s) —
///    c'est l'**issue** qui établit l'attente de `t2` ;
/// 6. la demande partagée de `t2` est accordée ; `t2` annule et libère `R` ;
/// 7. `t1` a obtenu `R` (`.expect`) — elle n'était pas la victime ;
/// 8. `t1` annule ; la route rejouée obtient sa ligne et répond.
///
/// ⚠️ Deux contingences (fiche, AC4) : si `t2` n'attend pas derrière la route
/// (prémisse « file InnoDB » fausse), l'étape (3) échoue (revue de code P1,
/// B-7 ; l'étape (5) n'est plus que le filet) ; si InnoDB désigne `t1` ou `t2`
/// au lieu de la route, l'une rend `1213` et l'étape (5) échoue sur sa borne —
/// son message nomme les deux cas.
///
/// En production, `t2` est la route de gestion `M` (`PUT`, archivage) qui tient
/// la sentinelle `companies` et demande la ligne du compte — en exclusif, non
/// en partagé comme ici : la file la fait attendre de même derrière la route.
async fn cycle_a_trois_par_la_file(
    pool: &MySqlPool,
    ctx: &Contexte,
    capture: &CaptureRejeu,
    mut t1: Transaction<'static, MySql>,
    compte: i64,
    route: tokio::task::JoinHandle<(u16, Value)>,
    operation: &str,
) -> (u16, Value) {
    // (2)
    let vue = attendre_une_requete_en_cours(
        pool,
        &["FROM bank_accounts", "archived = FALSE FOR UPDATE"],
        || route.is_finished(),
    )
    .await;
    assert!(vue, "la route devait attendre sur la ligne du compte");

    // (3)
    let mut t2 = transaction_lourde(pool).await;
    sqlx::query("SELECT id FROM companies WHERE id = ? FOR UPDATE")
        .bind(ctx.company_id())
        .fetch_all(&mut *t2)
        .await
        .unwrap();
    let t2 = tokio::spawn(async move {
        let r = sqlx::query("SELECT id FROM bank_accounts WHERE id = ? LOCK IN SHARE MODE")
            .bind(compte)
            .fetch_all(&mut *t2)
            .await
            .map(|_| ());
        (t2, r)
    });
    // Revue de code P1 (B-7) : l'attente de `t2` est exigée ici, pour que la
    // prémisse « file InnoDB » fausse se diagnostique à cette étape et non à
    // la borne de l'étape (5).
    let t2_attend = attendre_une_requete_en_cours(
        pool,
        &["FROM bank_accounts WHERE id = ? LOCK IN SHARE MODE"],
        || t2.is_finished(),
    )
    .await;
    assert!(
        t2_attend,
        "⛔ t2 devait attendre derrière la demande exclusive de la route (prémisse « file \
         InnoDB ») — elle a fini sans attendre"
    );

    // (4)
    let societe = ctx.company_id();
    let t1_attend = tokio::spawn(async move {
        let r = sqlx::query("SELECT id FROM companies WHERE id = ? FOR UPDATE")
            .bind(societe)
            .fetch_all(&mut *t1)
            .await
            .map(|_| ());
        (t1, r)
    });

    // (5)
    let debut = std::time::Instant::now();
    while !capture.operations().iter().any(|o| o == operation) {
        assert!(
            debut.elapsed() < std::time::Duration::from_secs(10),
            "⛔ aucun rejeu de {operation:?} en 10 s — ou bien la demande partagée de t2 n'a pas \
             attendu derrière la demande exclusive de la route (prémisse « file InnoDB » fausse), \
             ou bien InnoDB a désigné t1 ou t2 pour victime (fiche, AC4 : consigner la victime \
             observée et la remonter). t2 fini : {}, t1 fini : {}",
            t2.is_finished(),
            t1_attend.is_finished()
        );
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    capture.exiger_un_rejeu(operation);

    // (6)
    let (t2, r2) = t2.await.unwrap();
    r2.expect("t2 ne doit pas être la victime : sa demande partagée est accordée");
    t2.rollback().await.unwrap();

    // (7) et (8)
    let (t1, r1) = t1_attend.await.unwrap();
    r1.expect("t1 doit obtenir R : la victime était la route");
    t1.rollback().await.unwrap();
    route.await.unwrap()
}

/// T29a-4 (Story 29-4a, #651, AC4) — **la clôture, victime d'un cycle à trois
/// par la file d'attente, est rejouée**. Sans tenir aucun verrou, sa demande
/// exclusive en attente fait attendre la demande partagée de `t2` derrière
/// elle ; InnoDB annule la plus légère — la clôture —, qui rejoue et rend
/// `200`. Tue M29-4 (enveloppe retirée : `500`, pas de témoin de rejeu).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn closing_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (compte, version) = compte_bancaire(&pool, &ctx).await;
    let capture = CaptureRejeu::installer();

    // (1)
    let mut t1 = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM bank_accounts WHERE id = ? LOCK IN SHARE MODE")
        .bind(compte)
        .fetch_all(&mut *t1)
        .await
        .unwrap();
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/bank-accounts/{compte}/close"),
        Some(json!({ "version": version, "closedOn": "2026-01-31" })),
    );
    let (status, corps) = cycle_a_trois_par_la_file(
        &pool,
        &ctx,
        &capture,
        t1,
        compte,
        route,
        "bank_accounts::close",
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["closedOn"], "2026-01-31");
    let audits = compter(
        &pool,
        "SELECT COUNT(*) FROM audit_log WHERE action = 'bank_account.closed' AND entity_id = ?",
        compte,
    )
    .await;
    assert_eq!(audits, 1, "une seule entrée d'audit");
}

/// T29a-9 (Story 29-4a, #651, AC4) — **la réouverture, victime du même cycle,
/// est rejouée** : la séquence de T29a-4, sur un compte clos au montage
/// (`closed_on` posé par SQL), la réouverture à la place de la clôture (même
/// `FOR UPDATE`, `lock_for_closure`). Le cycle à quatre de la fiche n'est pas
/// monté : le cycle à trois suffit à prouver que la réouverture, victime, est
/// rejouée. Tue M29-20.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reopening_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (compte, version) = compte_bancaire(&pool, &ctx).await;
    sqlx::query("UPDATE bank_accounts SET closed_on = '2026-01-31' WHERE id = ?")
        .bind(compte)
        .execute(&pool)
        .await
        .unwrap();
    let capture = CaptureRejeu::installer();

    // (1)
    let mut t1 = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM bank_accounts WHERE id = ? LOCK IN SHARE MODE")
        .bind(compte)
        .fetch_all(&mut *t1)
        .await
        .unwrap();
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/bank-accounts/{compte}/reopen"),
        Some(json!({ "version": version })),
    );
    let (status, corps) = cycle_a_trois_par_la_file(
        &pool,
        &ctx,
        &capture,
        t1,
        compte,
        route,
        "bank_accounts::reopen",
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert!(corps["closedOn"].is_null(), "{corps}");
    let audits = compter(
        &pool,
        "SELECT COUNT(*) FROM audit_log WHERE action = 'bank_account.reopened' AND entity_id = ?",
        compte,
    )
    .await;
    assert_eq!(audits, 1, "une seule entrée d'audit");
}

/// T29a-10 (Story 29-4a, #651, AC4) — **le `PATCH` du compte, victime, est
/// rejoué**. Patron `victime()` tel quel : le `PATCH` **tient** la ressource
/// que la transaction de test demandera — les partagés de
/// `company_invoice_settings` (`claims_for_target`, un `journalAccountId` est
/// envoyé), première instruction —, puis attend la ligne du compte que tient
/// la transaction de test en exclusif ; elle demande les réglages en
/// exclusif : cycle à deux, le `PATCH`, plus léger, est annulé et rejoué,
/// `200`. Précondition : la ligne `company_invoice_settings` existe
/// (`seed_accounting_company` l'insère) — sans elle, les deux verrous seraient
/// d'intervalle, compatibles, et aucun cycle ne se formerait. Tue M29-21.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bank_link_patch_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (compte, version) = compte_bancaire(&pool, &ctx).await;
    let banque = compte_de_banque_imputable(&pool, &ctx).await;
    let capture = CaptureRejeu::installer();

    let lourde = lourde_tenant_le_compte(&pool, compte).await;
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::PATCH,
        &format!("/api/v1/bank-accounts/{compte}"),
        Some(json!({ "journalAccountId": banque, "version": version })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["FROM bank_accounts", "archived = FALSE FOR UPDATE"],
        "SELECT company_id FROM company_invoice_settings WHERE company_id = ? FOR UPDATE",
        ctx.company_id(),
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["journalAccountId"], banque);
    capture.exiger_un_rejeu("bank_accounts::patch");
}

/// Un compte de banque **imputable** de la société, ni débiteurs ni créanciers
/// désigné — la cible d'un `journalAccountId` ; vérifie au passage que la ligne
/// `company_invoice_settings` existe (`seed_accounting_company` l'insère) :
/// sans elle, les verrous des réglages seraient d'intervalle, compatibles, et
/// aucun cycle ne se formerait.
async fn compte_de_banque_imputable(pool: &MySqlPool, ctx: &Contexte) -> i64 {
    let reglages = compter(
        pool,
        "SELECT COUNT(*) FROM company_invoice_settings WHERE company_id = ?",
        ctx.company_id(),
    )
    .await;
    assert_eq!(reglages, 1, "précondition : la ligne des réglages existe");
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '1020', 'Banque', 'Asset', 1, 1) RETURNING id",
    )
    .bind(ctx.company_id())
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une transaction de test alourdie qui tient la ligne du compte `compte` en
/// **exclusif**.
async fn lourde_tenant_le_compte(pool: &MySqlPool, compte: i64) -> Transaction<'static, MySql> {
    let mut lourde = transaction_lourde(pool).await;
    sqlx::query("SELECT id FROM bank_accounts WHERE id = ? FOR UPDATE")
        .bind(compte)
        .fetch_all(&mut *lourde)
        .await
        .unwrap();
    lourde
}

/// La fermeture des trois tests des routes de gestion : la transaction de test
/// demande la sentinelle `companies`, que la route tient déjà.
const FERMETURE_PAR_LA_SENTINELLE: &str = "SELECT id FROM companies WHERE id = ? FOR UPDATE";

/// T29a-13 (Story 29-4a, revue de code P1, E-1, #651) — **le `PUT` d'un compte
/// bancaire, victime, est rejoué**. Patron `victime()` : le `PUT` tient la
/// sentinelle `companies` en exclusif (`acquire_company_sentinel_lock`), puis
/// attend la ligne du compte (`update_for_company`, `FOR UPDATE`) que tient la
/// transaction de test ; elle demande la sentinelle : cycle à deux, le `PUT`,
/// plus léger, est annulé et rejoué, `200`. C'est la forme `I ↔ M` du cycle
/// préexistant (un import qui tient le compte par son `INSERT` et attend
/// `companies`), qui rendait `500` sur la route de gestion. Tue M29-26.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bank_account_update_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (compte, version) = compte_bancaire(&pool, &ctx).await;
    let capture = CaptureRejeu::installer();

    let lourde = lourde_tenant_le_compte(&pool, compte).await;
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::PUT,
        &format!("/api/v1/bank-accounts/{compte}"),
        Some(json!({
            "bankName": "Banque renommée",
            "iban": "CH4431999123000889012",
            "isPrimary": false,
            "version": version,
        })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["FROM bank_accounts", "archived = FALSE FOR UPDATE"],
        FERMETURE_PAR_LA_SENTINELLE,
        ctx.company_id(),
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["bankName"], "Banque renommée");
    capture.exiger_un_rejeu("bank_accounts::update");
    let audits = compter(
        &pool,
        "SELECT COUNT(*) FROM audit_log WHERE action = 'bank_account.updated' AND entity_id = ?",
        compte,
    )
    .await;
    assert_eq!(audits, 1, "une seule entrée d'audit");
}

/// T29a-14 (Story 29-4a, revue de code P1, E-1, #651) — **l'archivage d'un
/// compte bancaire, victime, est rejoué**. Même séquence que T29a-13 : la
/// route tient la sentinelle, attend la ligne du compte (`FOR UPDATE` de
/// `primary_flag_locked_in_tx` depuis la 29-4b, R-2 — auparavant celui
/// d'`archive_for_company`, qui le redemande ensuite), la transaction de test
/// demande la sentinelle ; l'archivage, plus léger, rejoue et rend `200`. Le pré-vol
/// (`find_by_id_for_company`, sur le pool, sans verrou) reste devant
/// l'enveloppe. Tue M29-27.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bank_account_archive_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (compte, version) = compte_bancaire(&pool, &ctx).await;
    let capture = CaptureRejeu::installer();

    let lourde = lourde_tenant_le_compte(&pool, compte).await;
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::DELETE,
        &format!("/api/v1/bank-accounts/{compte}"),
        Some(json!({ "version": version })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["FROM bank_accounts", "archived = FALSE FOR UPDATE"],
        FERMETURE_PAR_LA_SENTINELLE,
        ctx.company_id(),
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["archived"], true, "{corps}");
    capture.exiger_un_rejeu("bank_accounts::archive");
    let audits = compter(
        &pool,
        "SELECT COUNT(*) FROM audit_log WHERE action = 'bank_account.archived' AND entity_id = ?",
        compte,
    )
    .await;
    assert_eq!(audits, 1, "une seule entrée d'audit");
}

/// T29a-15 (Story 29-4a, revue de code P1, E-1, #651) — **la création d'un
/// compte bancaire, victime, est rejouée**. La route tient la sentinelle
/// `companies`, puis demande les partagés de `company_invoice_settings`
/// (`claim_accounts_in_share_mode` : un `journalAccountId` est envoyé), que
/// la transaction de test tient en exclusif ; elle demande la sentinelle :
/// cycle à deux, la création, plus légère, rejoue et rend `201` — un seul
/// compte créé, une seule entrée d'audit. Tue M29-28.
///
/// ⚠️ **Cycle synthétique** (Story 29-4b, T6-bis, R-1 de la passe ciblée P2
/// de la 29-4a) : aucune route réelle ne tient `company_invoice_settings` en
/// exclusif puis demande `companies` (`update_invoice_settings` ne prend pas
/// la sentinelle). Le test prouve la **mécanique** de rejeu de l'enveloppe de
/// la création — partagée, réelle —, non le cycle que décrit le doc-comment de
/// `create_bank_account` (un import qui tient la ligne de l'ancien principal,
/// contre sa démotion par `flip_primary_off_for_company`) : **la démotion
/// n'est pas jouée**.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bank_account_creation_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    kesh_db::test_fixtures::mark_onboarding_complete(&pool)
        .await
        .expect("onboarding");
    let banque = compte_de_banque_imputable(&pool, &ctx).await;
    let capture = CaptureRejeu::installer();

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT company_id FROM company_invoice_settings WHERE company_id = ? FOR UPDATE")
        .bind(ctx.company_id())
        .fetch_all(&mut *lourde)
        .await
        .unwrap();
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/bank-accounts",
        Some(json!({
            "bankName": "Banque neuve",
            "iban": "CH9300762011623852957",
            "isPrimary": false,
            "journalAccountId": banque,
        })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["FROM company_invoice_settings", "LOCK IN SHARE MODE"],
        FERMETURE_PAR_LA_SENTINELLE,
        ctx.company_id(),
    )
    .await;

    assert_eq!(status, 201, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["journalAccountId"], banque, "{corps}");
    capture.exiger_un_rejeu("bank_accounts::create");
    let cree = corps["id"].as_i64().expect("id du compte créé");
    let audits = compter(
        &pool,
        "SELECT COUNT(*) FROM audit_log WHERE action = 'bank_account.created' AND entity_id = ?",
        cree,
    )
    .await;
    assert_eq!(audits, 1, "une seule entrée d'audit");
    let comptes = compter(
        &pool,
        "SELECT COUNT(*) FROM bank_accounts WHERE company_id = ? AND iban = 'CH9300762011623852957'",
        ctx.company_id(),
    )
    .await;
    assert_eq!(comptes, 1, "un seul compte créé");
}

// ============================================================
// Story 29-4b (#651, AC8) — le cycle neuf des annulations
// ============================================================

/// T29b-3 (Story 29-4b, #651, AC8) — **le cycle que la revérification des
/// annulations crée est détecté (`1213`, non `1205`) et rejoué**. Patron
/// `victime()` : la transaction de test (alourdie) tient la ligne du compte
/// bancaire en exclusif — ce que fait `settle_invoice` (W8) à son étape (3) ;
/// l'annulation d'un règlement **par virement** vers ce compte
/// (`POST /invoices/{id}/settlements/{sid}/cancel`) tient la facture, le
/// règlement et l'exercice de son écriture (2-bis), contre-passe, puis attend
/// la ligne du compte sur sa revérification (`LOCK IN SHARE MODE`, dernière
/// acquisition) ; la transaction de test demande l'exercice en exclusif :
/// cycle compte → exercice / exercice → compte. L'annulation, plus légère
/// (quelques lignes écrites contre 500 de lest), est la victime ; la
/// transaction de test **doit** obtenir l'exercice (`victime()`), puis
/// annule ; l'annulation rejouée rend `200`, une seule contre-passation.
/// ⚠️ Cette victime tient au montage, qui alourdit le partenaire : contre un
/// `settle_invoice` réel, qui n'a rien écrit quand il demande l'exercice, la
/// victime attendue est `settle_invoice`, rejoué lui aussi (raisonné). Le test
/// établit la détection du cycle et le rejeu de l'annulation, non la victime
/// du cas réel.
///
/// **Rouge au sol** : sans revérification, l'annulation n'attend jamais la
/// ligne du compte — `victime()` échoue sur son montage. Trois des quatre
/// autres annulations (W9, W28, W29) ferment le même cycle avec des
/// partenaires rejoués (fiche, § *Cycles*) : un test chacune n'est pas exigé
/// (C-29-4-12). La quatrième, la suppression d'import (W24), ne tient ni
/// exercice ni `companies` et ne ferme pas ce cycle ; le sien passe par la
/// file d'attente de la clôture (résidu (a), C-29-4-7).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn settlement_cancellation_recheck_cycle_is_replayed(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    disable_rounding_to_5_centimes(&pool, ctx.company_id())
        .await
        .unwrap();
    let (compte, _) = compte_bancaire(&pool, &ctx).await;
    let banque = compte_de_banque_imputable(&pool, &ctx).await;
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(banque)
        .bind(compte)
        .execute(&pool)
        .await
        .unwrap();
    let capture = CaptureRejeu::installer();
    let facture = facture_validee(&pool, &ctx, "100.00").await;
    let (status, corps) = requete(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{facture}/settlements"),
        Some(json!({
            "settlementType": "bank_transfer",
            "bankAccountId": compte,
            "amount": "108.10",
            "settledOn": aujourd_hui().to_string(),
            "version": common::invoice_version(&pool, facture).await,
        })),
    )
    .await;
    assert_eq!(status, 200, "règlement préalable par virement : {corps}");
    let (reglement, exercice): (i64, i64) = sqlx::query_as(
        "SELECT s.id, je.fiscal_year_id FROM invoice_settlements s \
         JOIN journal_entries je ON je.id = s.journal_entry_id WHERE s.invoice_id = ?",
    )
    .bind(facture)
    .fetch_one(&pool)
    .await
    .unwrap();
    let ecritures_avant = compter(
        &pool,
        "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
        ctx.company_id(),
    )
    .await;

    let lourde = lourde_tenant_le_compte(&pool, compte).await;
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{facture}/settlements/{reglement}/cancel"),
        None,
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["SELECT closed_on FROM bank_accounts", "LOCK IN SHARE MODE"],
        "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE",
        exercice,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    capture.exiger_un_rejeu("invoices::cancel_settlement");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = ?",
            facture
        )
        .await,
        0,
        "le règlement est retiré, une fois"
    );
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        ecritures_avant + 1,
        "une seule contre-passation"
    );
}

// ============================================================
// Story 30-1a (#686, AC-a8) — la création d'un lot de paiement
// ============================================================

/// T-a14 (Story 30-1a, #686, AC-a8) — **la création d'un lot de paiement,
/// victime, est rejouée**. Patron `victime()` : la transaction de test
/// (alourdie) tient la ligne du compte bancaire source en exclusif ; la route
/// tient la facture (verrouillage de tête, ou lecture verrouillante de la
/// validation au sol), puis attend le compte sur l'`INSERT INTO
/// payment_batches` (clé étrangère) ; la transaction de test demande la
/// facture : cycle à deux, la création, plus légère, est annulée. Sans rejeu,
/// elle rend `500` ; rejouée, `200` — **un seul** lot, un seul article, une
/// seule entrée d'audit : une tentative ne rend `Err` qu'annulée, et le
/// fichier pain.001 n'est produit qu'au `GET`. Tue M-a8.
///
/// ⚠️ Cycle **synthétique**, comme T29a-15 : il prouve la mécanique du rejeu de
/// la création. Le cycle réel que la 30-1b ouvre (une acceptation de plusieurs
/// propositions contre une création de lot, AC-b10, C1) n'est pas joué ici.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn payment_batch_creation_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let fournisseur = contact(&pool, &ctx, "Fournisseur du lot", true).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(ctx.compte("2000"))
    .bind(ctx.company_id())
    .execute(&pool)
    .await
    .unwrap();
    let facture = kesh_db::repositories::supplier_invoices::create_validated(
        &pool,
        kesh_db::entities::NewSupplierInvoice {
            prices_include_vat: false,
            company_id: ctx.company_id(),
            contact_id: fournisseur,
            supplier_invoice_number: Some("FF-LOT".into()),
            invoice_date: aujourd_hui(),
            due_date: None,
            creditor_iban: Some("CH5604835012345678009".into()),
            creditor_qr_iban: None,
            payment_reference: None,
            expected_payment_amount: None,
            project_id: None,
            lines: vec![kesh_db::entities::NewSupplierInvoiceLine {
                vat_code_id: None,
                vat_amount: None,
                declared_base_amount: None,
                description: "Fournitures".into(),
                quantity: rust_decimal::Decimal::ONE,
                unit_price: rust_decimal::Decimal::new(5000, 2),
                vat_rate: rust_decimal::Decimal::ZERO,
                expense_account_id: ctx.compte("4000"),
            }],
        },
        Acteur::utilisateur(ctx.societe.admin_user_id),
    )
    .await
    .expect("facture fournisseur")
    .invoice
    .id;
    let (compte, _) = compte_bancaire(&pool, &ctx).await;
    let banque = compte_de_banque_imputable(&pool, &ctx).await;
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(banque)
        .bind(compte)
        .execute(&pool)
        .await
        .unwrap();
    let capture = CaptureRejeu::installer();

    let lourde = lourde_tenant_le_compte(&pool, compte).await;
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/payment-batches",
        Some(json!({
            "bankAccountId": compte,
            "requestedExecutionDate": aujourd_hui().to_string(),
            "supplierInvoiceIds": [facture],
        })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["INSERT INTO payment_batches"],
        "SELECT id FROM supplier_invoices WHERE id = ? FOR UPDATE",
        facture,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert!(corps["batch"].is_object(), "un lot créé : {corps}");
    capture.exiger_un_rejeu("payment_batches::create");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM payment_batches WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        1,
        "un seul lot"
    );
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM payment_batch_items WHERE supplier_invoice_id = ?",
            facture
        )
        .await,
        1,
        "un seul article"
    );
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM audit_log WHERE action = 'payment_batch.generated' \
             AND user_id = ?",
            ctx.societe.admin_user_id
        )
        .await,
        1,
        "une seule entrée d'audit"
    );
}

// ============================================================
// Test 33-1a — réouverture d'un exercice victime (Story 33-1a, AC12, #926)
// ============================================================

/// `POST /fiscal-years/{M}/reopen`, victime, est **rejouée**.
///
/// Montage : M **clos**, N **ouvert**, M < N. La transaction lourde tient N ; la
/// réouverture de M, lancée en tâche, tient M puis est vue en attente sur
/// `find_later_closed_in_tx` (motifs `ORDER BY start_date ASC` et `FOR UPDATE`), qui
/// parcourt les postérieurs. La transaction demande M : cycle ; InnoDB annule la
/// réouverture, plus légère ; la transaction obtient M, annule ; la route rejoue et
/// rend **200**, M rouvert, une seule entrée d'audit.
///
/// ⛔ **Tue la mutation M26** (appeler `fiscal_years::reopen` hors de son enveloppe
/// dans la route) : 500, et pas de témoin de rejeu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiscal_year_reopen_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    let m = exercice_sql(&pool, ctx.company_id(), 2010, "Closed").await;
    let n = exercice_sql(&pool, ctx.company_id(), 2015, "Open").await;

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(n)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        &format!("/api/v1/fiscal-years/{m}/reopen"),
        Some(json!({ "motif": "Correction d'une écriture" })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["ORDER BY start_date ASC", "FOR UPDATE"],
        "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE",
        m,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["status"], "Open");
    let audits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'fiscal_year.reopened' AND entity_id = ?",
    )
    .bind(m)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audits, 1, "une seule entrée d'audit");
    capture.exiger_un_rejeu("fiscal_years::reopen");
}

// ============================================================
// Test 37-1 — activation du multi-devises victime (Story 37-1, AC-3)
// ============================================================

/// `PUT /companies/current/currency-settings` (activation), victime, est
/// **rejouée** (Story 37-1, AC-3, 37-1-CR2-P1-1).
///
/// Montage : la transaction lourde tient l'exercice du semis (comme une saisie
/// d'écriture qui a pris son exercice `FOR UPDATE`) ; l'activation, lancée en
/// tâche, tient `companies` `FOR UPDATE` puis est vue en attente sur la lecture
/// verrouillante des exercices (motif `multi_currency FROM fiscal_years`). La
/// transaction demande la ligne `companies` : cycle ; InnoDB annule
/// l'activation, plus légère ; la transaction obtient `companies`, annule ; la
/// route rejoue et rend **200**, l'exercice multi-devises, une seule entrée
/// d'audit.
///
/// ⛔ Tue la mutation « appel hors de `retry_on_deadlock` » : 500, et pas de
/// témoin de rejeu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn currency_settings_activation_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    let company_id = ctx.company_id();
    let fy = ctx.societe.fiscal_year_id;
    let mut ids = Vec::new();
    for (numero, genre) in [("6950", "Expense"), ("1090", "Asset")] {
        let id = sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind(numero)
        .bind(format!("Compte {numero}"))
        .bind(genre)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        ids.push(id);
    }

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(fy)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::PUT,
        "/api/v1/companies/current/currency-settings",
        Some(json!({
            "multiCurrencyEnabled": true,
            "fxGainAccountId": ids[0],
            "fxLossAccountId": ids[0],
            "fxTransitAccountId": ids[1],
            "version": 1,
        })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["multi_currency FROM fiscal_years", "FOR UPDATE"],
        "SELECT id FROM companies WHERE id = ? FOR UPDATE",
        company_id,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["multiCurrencyEnabled"], true);
    let multi: bool = sqlx::query_scalar("SELECT multi_currency FROM fiscal_years WHERE id = ?")
        .bind(fy)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(multi, "l'exercice ouvert est passé en multi-devises");
    let audits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'company.currency_settings_updated' \
         AND entity_id = ?",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audits, 1, "une seule entrée d'audit");
    capture.exiger_un_rejeu("companies::update_currency_settings");
}

// ============================================================
// Tests 37-1 — comptes de différence propres, victimes (AC-4 bis)
// ============================================================

/// Active le multi-devises de la société par SQL et rend un compte de charge
/// valide pour les comptes propres.
async fn societe_multi_devises(pool: &MySqlPool, company_id: i64) -> i64 {
    let mut ids = Vec::new();
    for (numero, genre) in [("6950", "Expense"), ("1090", "Asset"), ("6970", "Expense")] {
        ids.push(
            sqlx::query(
                "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, ?)",
            )
            .bind(company_id)
            .bind(numero)
            .bind(format!("Compte {numero}"))
            .bind(genre)
            .execute(pool)
            .await
            .unwrap()
            .last_insert_id() as i64,
        );
    }
    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = TRUE, fx_gain_account_id = ?, \
         fx_loss_account_id = ?, fx_transit_account_id = ? WHERE id = ?",
    )
    .bind(ids[0])
    .bind(ids[0])
    .bind(ids[1])
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
    ids[2]
}

/// `PUT /accounts/{id}` qui rend un compte **encore CHF** en devise **avec** ses
/// comptes propres, victime, est **rejouée** (Story 37-1, AC-4 bis,
/// 37-1-CR3-P1-2).
///
/// Montage : la transaction lourde tient le compte en partage (comme une
/// écriture CHF qui a lu son compte) ; le `PUT`, lancé en tâche, tient
/// `companies` `FOR UPDATE` (il porte les comptes propres) puis est vu en
/// attente sur le `FOR UPDATE` du compte. La transaction demande `companies` en
/// partage (l'`INSERT` d'une écriture, par `fk_journal_entries_company`) :
/// cycle ; InnoDB annule le `PUT`, plus léger ; la route rejoue et rend 200.
///
/// ⛔ Tue la mutation « appel hors de `retry_app_on_deadlock` » : 500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn account_update_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    let company_id = ctx.company_id();
    let propre = societe_multi_devises(&pool, company_id).await;
    let compte = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, '1020', 'PayPal', 'Asset')",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM accounts WHERE id = ? LOCK IN SHARE MODE")
        .bind(compte)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::PUT,
        &format!("/api/v1/accounts/{compte}"),
        Some(json!({
            "name": "PayPal", "accountType": "Asset", "role": null, "postable": true,
            "version": 1, "currency": "USD",
            "fxGainAccountId": propre, "fxLossAccountId": propre,
        })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["FROM accounts WHERE id = ? FOR UPDATE"],
        "SELECT id FROM companies WHERE id = ? LOCK IN SHARE MODE",
        company_id,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["currency"], "USD");
    assert_eq!(corps["fxGainAccountId"], propre);
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM audit_log WHERE action = 'account.updated' AND entity_id = ?",
            compte,
        )
        .await,
        1,
        "une seule entrée d'audit"
    );
    capture.exiger_un_rejeu("accounts::update");
}

/// `POST /accounts` qui porte des comptes propres **et** un `parentId`, victime,
/// est **rejouée** (Story 37-1, AC-4 bis, 37-1-CR3-P2-1).
///
/// Montage : la transaction lourde tient le parent en partage (une écriture CHF
/// sur ce parent, imputable jusque-là) ; la création tient `companies`
/// `FOR UPDATE` puis attend le `FOR UPDATE` du parent (qu'elle passera non
/// imputable). La transaction demande `companies` en partage : cycle ; la
/// création, plus légère, est annulée puis rejouée : 201, parent non imputable.
///
/// ⛔ Tue la mutation « appel hors de `retry_app_on_deadlock` » : 500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn account_creation_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    let company_id = ctx.company_id();
    let propre = societe_multi_devises(&pool, company_id).await;
    let parent = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, '1020', 'Comptes de paiement', 'Asset')",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM accounts WHERE id = ? LOCK IN SHARE MODE")
        .bind(parent)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/accounts",
        Some(json!({
            "number": "1021", "name": "PayPal USD", "accountType": "Asset",
            "parentId": parent, "currency": "USD",
            "fxGainAccountId": propre, "fxLossAccountId": propre,
        })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["FROM accounts WHERE id = ? AND company_id = ? FOR UPDATE"],
        "SELECT id FROM companies WHERE id = ? LOCK IN SHARE MODE",
        company_id,
    )
    .await;

    assert_eq!(status, 201, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["currency"], "USD");
    let postable: bool = sqlx::query_scalar("SELECT postable FROM accounts WHERE id = ?")
        .bind(parent)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!postable, "le parent est devenu un compte de regroupement");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM accounts WHERE parent_id = ?",
            parent,
        )
        .await,
        1,
        "un seul compte créé"
    );
    capture.exiger_un_rejeu("accounts::create");
}

// ============================================================
// Test 34-7 — renommage d'un exercice victime (Story 34-7, #945)
// ============================================================

/// Compte les entrées d'audit `fiscal_year.updated` de l'exercice `id`.
async fn audits_renommage(pool: &MySqlPool, id: i64) -> i64 {
    compter(
        pool,
        "SELECT COUNT(*) FROM audit_log WHERE action = 'fiscal_year.updated' AND entity_id = ?",
        id,
    )
    .await
}

/// `PUT /fiscal-years/{M}`, victime, est **rejoué** et rend le refus de son vrai
/// motif (AC-1 de la 34-7, #945).
///
/// Montage : M (2010) et N (2011), N nommé `"Exercice 2011 (rejeu)"`. La
/// transaction lourde tient N ; le renommage de M au nom de N, lancé en tâche,
/// tient M (`LOCK_IN_COMPANY_SQL`) puis est vu en attente sur sa lecture de
/// doublon (motifs `AND name = ?` et `FOR UPDATE`, index
/// `uq_fiscal_years_company_name`), qui demande N. La transaction demande M :
/// cycle ; InnoDB annule le renommage, plus léger ; la transaction obtient M,
/// annule ; la route rejoue, trouve l'homonyme et rend **400** « Un exercice avec
/// ce nom existe déjà », sans entrée d'audit.
///
/// ⛔ **Tue les mutations M1** (l'enveloppe retirée) **et M2** (une seule
/// tentative) : 500, et pas de témoin de rejeu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiscal_year_rename_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    let m = exercice_sql(&pool, ctx.company_id(), 2010, "Open").await;
    let n = exercice_sql(&pool, ctx.company_id(), 2011, "Open").await;

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(n)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::PUT,
        &format!("/api/v1/fiscal-years/{m}"),
        Some(json!({ "name": "Exercice 2011 (rejeu)" })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["AND name = ?", "FOR UPDATE"],
        "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE",
        m,
    )
    .await;

    assert_eq!(
        status, 400,
        "⛔ l'interblocage doit être rejoué, puis refusé pour son vrai motif : {corps}"
    );
    assert_eq!(corps["error"]["code"], "VALIDATION_ERROR", "{corps}");
    assert!(
        corps["error"]["message"]
            .as_str()
            .is_some_and(|msg| msg.contains("existe déjà")),
        "le refus nomme le doublon de nom : {corps}"
    );
    let nom: String = sqlx::query_scalar("SELECT name FROM fiscal_years WHERE id = ?")
        .bind(m)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(nom, "Exercice 2010 (rejeu)", "M n'est pas renommé");
    assert_eq!(audits_renommage(&pool, m).await, 0, "aucune entrée d'audit");
    capture.exiger_un_rejeu("fiscal_years::update_name");
}

/// `PUT /fiscal-years/{M}`, victime, est **rejoué** et un renommage valide
/// aboutit (AC-2 de la 34-7, #945).
///
/// Montage : M (2010) et N (2011). La transaction lourde **insère**, sans la
/// valider, une ligne au nom visé (`"Exercice libre (rejeu)"`, année 2012 : ni
/// le nom ni la date de début ne heurtent M ou N). Le renommage de M à ce nom,
/// lancé en tâche, tient M puis est vu en attente sur sa lecture de doublon, qui
/// demande le verrou de la ligne insérée dans `uq_fiscal_years_company_name`. La
/// transaction demande M : cycle ; InnoDB annule le renommage, plus léger ; la
/// transaction obtient M, annule (la ligne insérée disparaît) ; la route rejoue,
/// ne trouve plus d'homonyme et rend **200**, M renommé, une seule entrée
/// d'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiscal_year_valid_rename_succeeds_after_the_replay(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    let m = exercice_sql(&pool, ctx.company_id(), 2010, "Open").await;
    let _n = exercice_sql(&pool, ctx.company_id(), 2011, "Open").await;
    let vise = "Exercice libre (rejeu)";

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, ?, ?, ?, 'Open')",
    )
    .bind(ctx.company_id())
    .bind(vise)
    .bind(NaiveDate::from_ymd_opt(2012, 1, 1).unwrap())
    .bind(NaiveDate::from_ymd_opt(2012, 12, 31).unwrap())
    .execute(&mut *lourde)
    .await
    .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::PUT,
        &format!("/api/v1/fiscal-years/{m}"),
        Some(json!({ "name": vise })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["AND name = ?", "FOR UPDATE"],
        "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE",
        m,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["name"], vise, "{corps}");
    let homonymes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM fiscal_years WHERE company_id = ? AND name = ?")
            .bind(ctx.company_id())
            .bind(vise)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        homonymes, 1,
        "seul M porte le nom : la ligne insérée a disparu"
    );
    assert_eq!(
        audits_renommage(&pool, m).await,
        1,
        "une seule entrée d'audit"
    );
    capture.exiger_un_rejeu("fiscal_years::update_name");
}

// ============================================================
// Test 37-2 — saisie d'un cours retenu victime (Story 37-2, AC-5)
// ============================================================

/// `PUT /exchange-rates/rates` (remplacement d'une ligne `afc` copiée par
/// Kesh), victime, est **rejouée** (Story 37-2, AC-5).
///
/// Montage : la transaction lourde tient l'utilisateur `FOR UPDATE` ; le `PUT`,
/// lancé en tâche, tient la ligne `exchange_rates` `FOR UPDATE` puis est vu en
/// attente sur son `UPDATE` (le contrôle de la clé étrangère `updated_by`,
/// passée de `NULL` à l'utilisateur, demande la ligne `users` en partage). La
/// transaction demande la ligne de cours : cycle ; InnoDB annule le `PUT`, plus
/// léger ; la route rejoue et rend **200**, la ligne `manual` en version 2, une
/// seule entrée d'audit.
///
/// ⛔ Tue la mutation « appel hors de `retry_on_deadlock` » : 500, et pas de
/// témoin de rejeu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn exchange_rate_put_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    let company_id = ctx.company_id();
    societe_multi_devises(&pool, company_id).await;
    let ligne = sqlx::query(
        "INSERT INTO exchange_rates (company_id, currency, kind, rate_date, rate, source, \
             updated_by) VALUES (?, 'USD', 'month', '2026-01-01', 0.8800000000, 'afc', NULL)",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM users WHERE id = ? FOR UPDATE")
        .bind(ctx.societe.admin_user_id)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::PUT,
        "/api/v1/exchange-rates/rates",
        Some(json!({
            "currency": "USD",
            "kind": "month",
            "rateDate": "2026-01-01",
            "rate": "0.9100",
            "version": 1,
        })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["UPDATE exchange_rates SET rate"],
        "SELECT id FROM exchange_rates WHERE id = ? FOR UPDATE",
        ligne,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["source"], "manual", "{corps}");
    assert_eq!(corps["row"]["version"], 2, "{corps}");
    assert_eq!(corps["row"]["updatedByKesh"], false, "{corps}");
    let audits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'exchange_rate.updated' AND entity_id = ?",
    )
    .bind(ligne)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audits, 1, "une seule entrée d'audit");
    capture.exiger_un_rejeu("exchange_rates::put_rate");
}

// ============================================================
// Story 48-12a (#975, D3ter) — les factures client, victimes du verrou du
// fournisseur de la règle anti-doublon
// ============================================================

/// Un projet analytique de la société, posé par SQL.
async fn projet(pool: &MySqlPool, ctx: &Contexte, code: &str) -> i64 {
    sqlx::query("INSERT INTO projects (company_id, code, name) VALUES (?, ?, ?)")
        .bind(ctx.company_id())
        .bind(code)
        .bind(format!("Projet {code}"))
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
}

/// Une transaction lourde qui tient le contact `contact` comme la règle
/// anti-doublon le tient (`supplier_invoices::lock_supplier_in_tx`, exclusif) —
/// ce que font la création, la complétion et la modification d'une facture
/// fournisseur avant de demander `companies` ou le projet par leurs clés
/// étrangères.
async fn lourde_tenant_le_contact(
    pool: &MySqlPool,
    ctx: &Contexte,
    contact: i64,
) -> Transaction<'static, MySql> {
    let mut lourde = transaction_lourde(pool).await;
    assert!(
        kesh_db::repositories::supplier_invoices::lock_supplier_in_tx(
            &mut lourde,
            ctx.company_id(),
            contact
        )
        .await
        .unwrap(),
        "le contact existe"
    );
    lourde
}

/// D3ter (AC-14) — `POST /invoices` avec un projet tient la sentinelle
/// `companies` et le projet, puis attend le contact (clé étrangère de son
/// `INSERT`) que tient la transaction lourde ; celle-ci demande alors la
/// sentinelle : cycle, la route est la victime, rejoue et rend `201`. Sans
/// l'enveloppe, `500`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn invoice_create_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let client = contact(&pool, &ctx, "Client et fournisseur", false).await;
    let p = projet(&pool, &ctx, "R48").await;
    let capture = CaptureRejeu::installer();
    let lourde = lourde_tenant_le_contact(&pool, &ctx, client).await;
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/invoices",
        Some(json!({
            "contactId": client,
            "projectId": p,
            "date": aujourd_hui().to_string(),
            "lines": [
                {"description": "Conseil", "quantity": "1", "unitPrice": "100.00", "vatRate": "8.10"}
            ]
        })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["INSERT INTO invoices"],
        "SELECT id FROM companies WHERE id = ? FOR UPDATE",
        ctx.company_id(),
    )
    .await;
    assert_eq!(status, 201, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(
        compter(
            &pool,
            "SELECT COUNT(*) FROM invoices WHERE company_id = ?",
            ctx.company_id()
        )
        .await,
        1,
        "une seule facture"
    );
    capture.exiger_un_rejeu("invoices::create");
}

/// D3ter (AC-14) — `PUT /invoices/{id}` qui **pose un projet neuf** (le
/// brouillon d'origine n'en a pas) **et change le contact** : la route tient la
/// sentinelle, le projet et la facture, puis attend le nouveau contact (clé
/// étrangère de l'`UPDATE … contact_id`), que tient la transaction lourde ;
/// celle-ci demande la sentinelle : cycle, rejeu, `200`. Sans projet neuf, la
/// route ne prendrait pas la sentinelle et le test ne prouverait rien (V5-7).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn invoice_update_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let facture = facture_brouillon(&pool, &ctx, "100.00").await;
    let version: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(facture)
        .fetch_one(&pool)
        .await
        .unwrap();
    let nouveau = contact(&pool, &ctx, "Nouveau client", false).await;
    let p = projet(&pool, &ctx, "R48U").await;
    let capture = CaptureRejeu::installer();
    let lourde = lourde_tenant_le_contact(&pool, &ctx, nouveau).await;
    let route = requete_en_tache(
        &ctx,
        reqwest::Method::PUT,
        &format!("/api/v1/invoices/{facture}"),
        Some(json!({
            "contactId": nouveau,
            "projectId": p,
            "date": aujourd_hui().to_string(),
            "version": version,
            "lines": [
                {"description": "Conseil", "quantity": "1", "unitPrice": "100.00", "vatRate": "8.10"}
            ]
        })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["UPDATE invoices SET contact_id"],
        "SELECT id FROM companies WHERE id = ? FOR UPDATE",
        ctx.company_id(),
    )
    .await;
    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["contactId"], nouveau, "{corps}");
    capture.exiger_un_rejeu("invoices::update");
}

/// `PUT /accounts/{id}/reactivate`, victime, est **rejouée** (#1280).
///
/// Montage : la transaction lourde tient le parent en partage (comme une
/// écriture qui a lu ce compte) ; la réactivation tient `companies` en partage,
/// puis attend le `FOR UPDATE` du parent. La transaction demande `companies`
/// `FOR UPDATE` : cycle ; InnoDB annule la réactivation, plus légère ; la route
/// rejoue et rend 200.
///
/// ⛔ Tue la mutation « appel hors de `retry_app_on_deadlock` » : 500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn account_reactivation_is_replayed_when_it_is_the_deadlock_victim(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let capture = CaptureRejeu::installer();
    let company_id = ctx.company_id();
    let parent = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, '1020', 'Groupe', 'Asset')",
    )
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let compte = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, parent_id, active) \
         VALUES (?, '1021', 'Archivé', 'Asset', ?, FALSE)",
    )
    .bind(company_id)
    .bind(parent)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    let mut lourde = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM accounts WHERE id = ? LOCK IN SHARE MODE")
        .bind(parent)
        .fetch_one(&mut *lourde)
        .await
        .unwrap();

    let route = requete_en_tache(
        &ctx,
        reqwest::Method::PUT,
        &format!("/api/v1/accounts/{compte}/reactivate"),
        Some(json!({ "version": 1 })),
    );
    let (status, corps) = victime(
        &pool,
        lourde,
        route,
        &["SELECT active, number FROM accounts WHERE id = ? FOR UPDATE"],
        "SELECT id FROM companies WHERE id = ? FOR UPDATE",
        company_id,
    )
    .await;

    assert_eq!(status, 200, "⛔ l'interblocage doit être rejoué : {corps}");
    assert_eq!(corps["active"], true);
    assert_eq!(corps["version"], 2, "une seule réactivation : {corps}");
    capture.exiger_un_rejeu("accounts::reactivate");
}
