//! Tests E2E — Story 49-4a (#1364) : **la capacité du PDF se contrôle à la validation**.
//!
//! Le PDF a autant de pages qu'il en faut (fix-1374, #1374) ; une facture dont **une ligne**
//! est plus haute qu'une page est refusée par `POST /api/v1/invoices/{id}/validate`
//! (`400 INVOICE_LINES_DO_NOT_FIT_PDF`, avec le rang de la ligne, son extrait et ses nombres,
//! et `details { line, rowsNeeded, rowsAvailable }`), **sans rien écrire** — ni statut, ni
//! numéro, ni écriture, ni version, ni compteur de numérotation —, au lieu d'être validée puis
//! refusée au premier téléchargement. Les seuils exacts passent, et leur PDF se rend.
//!
//! Les brouillons se créent **par le dépôt** (`invoices::create`), qui accepte les lignes de
//! commentaire (l'API ne les ouvre qu'avec la 49-1c) ; la validation, elle, passe **par la
//! route**. La pièce (e), validée par le dépôt — sans contrôle —, montre au `GET /pdf` le
//! refus que la validation devance.

mod common;

use kesh_db::entities::Acteur;
use std::net::SocketAddr;
use std::sync::Arc;

use chrono::TimeDelta;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::entities::contact::{ContactType, NewContact};
use kesh_db::entities::invoice::{InvoiceUpdate, NewInvoice, NewInvoiceLine};
use kesh_db::repositories::{bank_accounts, contacts, invoices};
use kesh_db::test_fixtures::{designate_rounding_account, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::json;
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "admin123";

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
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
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

async fn login(app: &TestApp) -> String {
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "login");
    let body: serde_json::Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

/// Société comptablement complète, un client à l'adresse structurée et un compte principal à
/// QR-IBAN : tout ce qu'il faut pour que le `GET /pdf` d'une pièce validée rende `200`.
/// Rend `(admin_id, company_id, contact_id)`.
async fn seed(pool: &MySqlPool) -> (i64, i64, i64) {
    let seeded = seed_accounting_company(pool)
        .await
        .expect("seed_accounting_company");
    let (admin_id, company_id) = (seeded.admin_user_id, seeded.company_id);
    let contact_id = contacts::create(
        pool,
        Acteur::utilisateur(admin_id),
        NewContact {
            vat_number: None,
            company_id,
            contact_type: ContactType::Personne,
            name: "Pia Rutschmann".into(),
            first_name: None,
            last_name: None,
            is_client: true,
            is_supplier: false,
            address: None,
            address_street: Some("Marktgasse".into()),
            address_building: Some("28".into()),
            address_postal_code: Some("9400".into()),
            address_city: Some("Rorschach".into()),
            address_country: Some("CH".into()),
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: Some("30 jours net".into()),
            default_payment_terms_days: None,
            language: None,
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .unwrap()
    .id;
    bank_accounts::upsert_primary(
        pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: Some("CH4431999123000889012".into()),
            is_primary: true,
        },
    )
    .await
    .unwrap();
    (admin_id, company_id, contact_id)
}

/// Une ligne chiffrée d'une unité.
fn chiffree(prix: Decimal, taux: Decimal) -> NewInvoiceLine {
    NewInvoiceLine {
        vat_code_id: None,
        price_type: Default::default(),
        revenue_account_id: None,
        line_type: kesh_db::entities::LineType::Priced,
        description: "Prestation".into(),
        quantity: dec!(1),
        unit_price: prix,
        vat_rate: taux,
    }
}

/// `n` lignes chiffrées de 100.00 sans TVA : total rond aux 5 centimes, **aucun
/// récapitulatif** (place 8).
fn sans_recap(n: usize) -> Vec<NewInvoiceLine> {
    (0..n).map(|_| chiffree(dec!(100.00), dec!(0))).collect()
}

/// Une ligne de commentaire, aux valeurs neutres (`chk_invoice_lines_unpriced_neutral`).
fn commentaire(texte: &str) -> NewInvoiceLine {
    NewInvoiceLine {
        vat_code_id: None,
        price_type: Default::default(),
        revenue_account_id: None,
        line_type: kesh_db::entities::LineType::Comment,
        description: texte.into(),
        quantity: dec!(0),
        unit_price: dec!(0),
        vat_rate: dec!(0),
    }
}

/// Crée un **brouillon** aux lignes données, par le dépôt.
async fn brouillon(
    pool: &MySqlPool,
    (admin_id, company_id, contact_id): (i64, i64, i64),
    lines: Vec<NewInvoiceLine>,
) -> i64 {
    let (inv, _) = invoices::create(
        pool,
        Acteur::utilisateur(admin_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id,
            contact_id,
            date: common::jour::aujourd_hui_test(),
            due_date: None,
            payment_terms: Some("30 jours net".into()),
            lines,
            project_id: None,
        },
    )
    .await
    .unwrap();
    inv.id
}

async fn valider(app: &TestApp, token: &str, id: i64) -> reqwest::Response {
    app.client
        .post(app.url(&format!("/api/v1/invoices/{id}/validate")))
        .bearer_auth(token)
        .send()
        .await
        .unwrap()
}

async fn pdf(app: &TestApp, token: &str, id: i64) -> reqwest::Response {
    app.client
        .get(app.url(&format!("/api/v1/invoices/{id}/pdf")))
        .bearer_auth(token)
        .send()
        .await
        .unwrap()
}

/// `(statut, numéro, version, écriture)` de la facture.
type Etat = (String, Option<String>, i32, Option<i64>);

async fn etat(pool: &MySqlPool, id: i64) -> Etat {
    sqlx::query_as(
        "SELECT status, invoice_number, version, journal_entry_id FROM invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn compteur(pool: &MySqlPool, company_id: i64) -> Option<i64> {
    sqlx::query_scalar("SELECT next_number FROM invoice_number_sequences WHERE company_id = ?")
        .bind(company_id)
        .fetch_optional(pool)
        .await
        .unwrap()
}

async fn ecritures(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// La phrase fr-CH du refus (catalogue `error-invoice-lines-do-not-fit-pdf`, fix-1374 D11).
fn phrase(ligne: usize, extrait: &str, besoin: usize, place: usize) -> String {
    format!(
        "La ligne {ligne} de cette facture (« {extrait} ») ne tient pas sur une page de son PDF : elle demande {besoin} lignes imprimées, une page en offre {place}. Raccourcissez-la, ou répartissez son texte sur plusieurs lignes de commentaire. La facture reste un brouillon."
    )
}

/// Un commentaire de `rangees` lignes imprimées : « Début », des lignes vides intérieures,
/// « Fin » (D9 : le cas qui rend une ligne plus haute qu'une page).
fn commentaire_haut(rangees: usize) -> NewInvoiceLine {
    commentaire(&format!("Début{}Fin", "\n".repeat(rangees - 1)))
}

/// Les lignes imprimées qu'offre une page de suite vide (fix-1374, D4 : de 244 à 29 mm).
const PLACE: usize = 44;

/// Valide par la route une pièce dont une ligne ne tient pas sur une page :
/// `400 INVOICE_LINES_DO_NOT_FIT_PDF`, et **rien d'écrit** (état de la facture, écritures,
/// compteur). Vérifie la phrase (rang, extrait « Début », nombres) et rend
/// `(ligne, besoin, place)` lus dans `details`.
async fn refusee(
    app: &TestApp,
    token: &str,
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    cas: &str,
) -> (usize, usize, usize) {
    let avant = etat(pool, id).await;
    let (ecritures_avant, compteur_avant) =
        (ecritures(pool).await, compteur(pool, company_id).await);
    let resp = valider(app, token, id).await;
    assert_eq!(resp.status(), 400, "{cas} : statut");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(
        body["error"]["code"], "INVOICE_LINES_DO_NOT_FIT_PDF",
        "{cas} : {body}"
    );
    let message = body["error"]["message"].as_str().unwrap().to_string();
    assert_eq!(etat(pool, id).await, avant, "{cas} : la facture a bougé");
    assert_eq!(avant.0, "draft", "{cas}");
    assert_eq!(
        ecritures(pool).await,
        ecritures_avant,
        "{cas} : une écriture"
    );
    assert_eq!(
        compteur(pool, company_id).await,
        compteur_avant,
        "{cas} : le compteur de numérotation a bougé"
    );
    let details = &body["error"]["details"];
    let lu = |champ: &str| {
        details[champ]
            .as_u64()
            .unwrap_or_else(|| panic!("{cas} : {body}")) as usize
    };
    let (ligne, besoin, place) = (lu("line"), lu("rowsNeeded"), lu("rowsAvailable"));
    assert_eq!(message, phrase(ligne, "Début", besoin, place), "{cas}");
    (ligne, besoin, place)
}

/// Valide par la route une pièce qui tient : `200`, puis son PDF : `200`.
async fn acceptee(app: &TestApp, token: &str, pool: &MySqlPool, id: i64, cas: &str) {
    let resp = valider(app, token, id).await;
    let code = resp.status();
    let corps = resp.text().await.unwrap_or_default();
    assert_eq!(code, 200, "{cas} : validation : {corps}");
    let (statut, numero, _, ecriture) = etat(pool, id).await;
    assert_eq!(statut, "validated", "{cas}");
    assert!(numero.is_some() && ecriture.is_some(), "{cas}");
    let resp = pdf(app, token, id).await;
    assert_eq!(resp.status(), 200, "{cas} : PDF");
    assert!(resp.bytes().await.unwrap().starts_with(b"%PDF-1."), "{cas}");
}

/// **T1 (AC1 de la 49-4a, AC-11 de fix-1374)** — la validation ne refuse plus qu'une ligne
/// plus haute qu'une page (D9), avec son rang, son extrait et ses nombres, sans rien écrire ;
/// le compteur de numérotation n'a pas bougé. Les pièces que la 49-4a refusait faute de place
/// se valident désormais, et leur PDF se rend. La pièce refusée, validée sans contrôle par le
/// dépôt, est refusée au rendu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_validation_refuse_une_facture_qui_ne_tient_pas(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ids = seed(&pool).await;
    let (admin_id, company_id, _) = ids;
    let token = login(&app).await;

    // Une première pièce qui tient : le compteur part.
    let premiere = brouillon(&pool, ids, sans_recap(1)).await;
    acceptee(&app, &token, &pool, premiere, "première").await;
    let numero_premiere = etat(&pool, premiere).await.1.unwrap();
    let compteur_initial = compteur(&pool, company_id).await;

    // Un commentaire de 45 lignes imprimées, en deuxième ligne : refusé, rang 2.
    let lignes_trop_hautes = vec![
        chiffree(dec!(100.00), dec!(8.10)),
        commentaire_haut(PLACE + 1),
    ];
    let a = brouillon(&pool, ids, lignes_trop_hautes.clone()).await;
    assert_eq!(
        refusee(&app, &token, &pool, company_id, a, "(a)").await,
        (2, PLACE + 1, PLACE)
    );
    // Deux lignes trop hautes : la première est nommée.
    let b = brouillon(
        &pool,
        ids,
        vec![
            commentaire_haut(PLACE + 3),
            chiffree(dec!(100.00), dec!(0)),
            commentaire_haut(PLACE + 1),
        ],
    )
    .await;
    assert_eq!(
        refusee(&app, &token, &pool, company_id, b, "(b)").await,
        (1, PLACE + 3, PLACE)
    );

    // Le compteur n'a pas bougé : la pièce suivante qui tient prend le numéro qui suit.
    assert_eq!(compteur(&pool, company_id).await, compteur_initial);
    let suivante = brouillon(&pool, ids, sans_recap(2)).await;
    acceptee(&app, &token, &pool, suivante, "suivante").await;
    let numero_suivante = etat(&pool, suivante).await.1.unwrap();
    assert_ne!(numero_suivante, numero_premiere);
    assert_eq!(
        compteur(&pool, company_id).await,
        compteur_initial.map(|n| n + 1),
        "un seul numéro tiré pour la pièce suivante, aucun pour les refus"
    );

    // Les pièces que la 49-4a refusait se valident, et leur PDF se rend (plusieurs pages). La
    // pièce « arrondi » garde son arrondi (récapitulatif « sous-total, arrondi ») : un compte de
    // différences d'arrondi est désigné.
    designate_rounding_account(&pool, company_id)
        .await
        .expect("compte d'arrondi");
    let mille: String = "Commentaire de mille caracteres. ".repeat(30);
    let mille = format!("{mille}{}", "x".repeat(1000 - mille.chars().count()));
    let mut deux_taux: Vec<_> = (0..4).map(|_| chiffree(dec!(100.00), dec!(8.10))).collect();
    deux_taux.extend((0..4).map(|_| chiffree(dec!(100.00), dec!(2.60))));
    let mut omegas = sans_recap(8);
    omegas.insert(3, commentaire("Ω"));
    omegas.push(commentaire("Ω"));
    for (cas, lignes) in [
        (
            "mille caractères",
            vec![chiffree(dec!(100.00), dec!(8.10)), commentaire(&mille)],
        ),
        ("deux taux", deux_taux),
        (
            "arrondi",
            (0..7).map(|_| chiffree(dec!(10.02), dec!(0))).collect(),
        ),
        ("neuf lignes", sans_recap(9)),
        ("dix lignes de la pièce", omegas),
        ("douze lignes", sans_recap(12)),
        ("quarante lignes", sans_recap(40)),
        ("cent cinquante lignes", sans_recap(150)),
    ] {
        let id = brouillon(&pool, ids, lignes).await;
        acceptee(&app, &token, &pool, id, cas).await;
    }

    // La pièce refusée, validée par le dépôt (sans contrôle), est refusée au rendu : c'est le
    // refus que la validation devance.
    let sans_controle = brouillon(&pool, ids, lignes_trop_hautes).await;
    invoices::validate_invoice(
        &pool,
        company_id,
        sans_controle,
        Acteur::utilisateur(admin_id),
    )
    .await
    .expect("validate_invoice par le dépôt");
    let resp = pdf(&app, &token, sans_controle).await;
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVOICE_TOO_MANY_LINES_FOR_PDF");
}

/// **T1 (AC2 de la 49-4a, D9 de fix-1374)** — les seuils exacts passent, et leur PDF se rend :
/// (a) huit lignes chiffrées sans récapitulatif ; (b) cinq lignes chiffrées et un récapitulatif
/// de **quatre** lignes, puis six (désormais deux pages) ; un commentaire d'exactement une page
/// (44 lignes imprimées) passe, un de 45 est refusé ; (c) cinq lignes chiffrées et un
/// commentaire de trois lignes imprimées.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_seuils_exacts_passent_et_le_pdf_se_rend(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ids = seed(&pool).await;
    let company_id = ids.1;
    let token = login(&app).await;

    let a = brouillon(&pool, ids, sans_recap(8)).await;
    acceptee(&app, &token, &pool, a, "(a)").await;

    // Trois taux, total 525.20 (rond aux 5 centimes) : récapitulatif de quatre lignes.
    let trois_taux = || {
        vec![
            chiffree(dec!(100.00), dec!(8.10)),
            chiffree(dec!(100.00), dec!(2.60)),
            chiffree(dec!(100.00), dec!(3.80)),
            chiffree(dec!(100.00), dec!(8.10)),
            chiffree(dec!(100.00), dec!(2.60)),
        ]
    };
    let b = brouillon(&pool, ids, trois_taux()).await;
    acceptee(&app, &token, &pool, b, "(b)").await;
    let mut six = trois_taux();
    six.push(chiffree(dec!(100.00), dec!(3.80)));
    let b6 = brouillon(&pool, ids, six).await;
    acceptee(&app, &token, &pool, b6, "(b) + 1").await;

    // D9 : la frontière d'une page de suite vide, derrière une ligne chiffrée (une facture à
    // zéro ne se valide pas).
    let avec = |k: usize| vec![chiffree(dec!(100.00), dec!(0)), commentaire_haut(k)];
    let page = brouillon(&pool, ids, avec(PLACE)).await;
    acceptee(&app, &token, &pool, page, "une page juste").await;
    let plus_une = brouillon(&pool, ids, avec(PLACE + 1)).await;
    assert_eq!(
        refusee(&app, &token, &pool, company_id, plus_une, "une page + 1").await,
        (2, PLACE + 1, PLACE)
    );

    let mut lignes_c = sans_recap(5);
    lignes_c.insert(
        2,
        commentaire("Premier paragraphe\nDeuxième paragraphe\nTroisième"),
    );
    let c = brouillon(&pool, ids, lignes_c).await;
    acceptee(&app, &token, &pool, c, "(c)").await;
}

/// **T1 (AC2)** — une facture dévalidée puis complétée d'une ligne plus haute qu'une page est
/// refusée à la revalidation, sans rien écrire : elle reste un brouillon, garde le numéro qu'elle porte,
/// sans écriture, à la même version ; le compteur ne bouge pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_revalidation_d_une_facture_devalidee_est_controlee(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ids = seed(&pool).await;
    let (admin_id, company_id, contact_id) = ids;
    let token = login(&app).await;

    let id = brouillon(&pool, ids, sans_recap(8)).await;
    acceptee(&app, &token, &pool, id, "validation").await;
    let (_, numero, version, _) = etat(&pool, id).await;
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/invoices/{id}/unvalidate")))
        .bearer_auth(&token)
        .json(&json!({ "version": version }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "dévalidation");
    let (_, _, version, _) = etat(&pool, id).await;
    invoices::update(
        &pool,
        company_id,
        id,
        version,
        Acteur::utilisateur(admin_id),
        InvoiceUpdate {
            contact_id,
            date: common::jour::aujourd_hui_test(),
            due_date: None,
            payment_terms: Some("30 jours net".into()),
            project_id: None,
            reverse_charge: None,
            lines: {
                let mut lignes = sans_recap(8);
                lignes.push(commentaire_haut(PLACE + 1));
                lignes
            },
        },
    )
    .await
    .expect("brouillon allongé");

    assert_eq!(
        refusee(&app, &token, &pool, company_id, id, "revalidation").await,
        (9, PLACE + 1, PLACE)
    );
    let (statut, numero_apres, _, ecriture) = etat(&pool, id).await;
    assert_eq!(statut, "draft");
    assert_eq!(
        numero_apres, numero,
        "le numéro gardé par la dévalidation reste"
    );
    assert!(ecriture.is_none());
}

/// **E-1 (revue P1)** — le contrôle ne s'exécute que sur un **brouillon existant** : une pièce
/// déjà validée (une ligne plus haute qu'une page, validée par le dépôt, sans contrôle) rend
/// `409 ILLEGAL_STATE_TRANSITION`, un identifiant inconnu `404`, comme avant la 49-4a — jamais
/// `400 INVOICE_LINES_DO_NOT_FIT_PDF`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_controle_ne_masque_ni_le_409_ni_le_404(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ids = seed(&pool).await;
    let (admin_id, company_id, _) = ids;
    let token = login(&app).await;

    let id = brouillon(
        &pool,
        ids,
        vec![chiffree(dec!(100.00), dec!(0)), commentaire_haut(PLACE + 1)],
    )
    .await;
    invoices::validate_invoice(&pool, company_id, id, Acteur::utilisateur(admin_id))
        .await
        .expect("validate_invoice par le dépôt");
    let avant = etat(&pool, id).await;
    let resp = valider(&app, &token, id).await;
    assert_eq!(resp.status(), 409, "pièce déjà validée");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "ILLEGAL_STATE_TRANSITION", "{body}");
    assert_eq!(etat(&pool, id).await, avant);

    let resp = valider(&app, &token, id + 9999).await;
    assert_eq!(resp.status(), 404, "identifiant inconnu");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_ne!(body["error"]["code"], "INVOICE_LINES_DO_NOT_FIT_PDF");
}

/// Une ligne chiffrée de désignation donnée.
fn chiffree_designee(designation: &str) -> NewInvoiceLine {
    NewInvoiceLine {
        description: designation.into(),
        ..chiffree(dec!(100.00), dec!(0))
    }
}

/// **106-2 (#1363, AC-6)** — la désignation d'une ligne chiffrée se compte en lignes imprimées :
/// 44 tiennent (la validation passe, le PDF se rend), 45 sont refusées
/// (`400 INVOICE_LINES_DO_NOT_FIT_PDF`, rien d'écrit) ; 35 mots de 27 `@` séparés par une espace,
/// **sans aucun saut de ligne**, en font 70 et sont refusés aussi ; 1000 caractères de texte
/// ordinaire tiennent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_designation_se_compte_en_lignes_imprimees(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let ids = seed(&pool).await;
    let company_id = ids.1;
    let token = login(&app).await;

    let a_44 = brouillon(
        &pool,
        ids,
        vec![chiffree_designee(&format!(
            "Début{}Fin",
            "\n".repeat(PLACE - 1)
        ))],
    )
    .await;
    acceptee(&app, &token, &pool, a_44, "désignation de 44 lignes").await;

    let a_45 = brouillon(
        &pool,
        ids,
        vec![chiffree_designee(&format!(
            "Début{}Fin",
            "\n".repeat(PLACE)
        ))],
    )
    .await;
    assert_eq!(
        refusee(
            &app,
            &token,
            &pool,
            company_id,
            a_45,
            "désignation de 45 lignes"
        )
        .await,
        (1, PLACE + 1, PLACE)
    );

    // Des mots très larges, aucun saut de ligne : 70 lignes imprimées.
    let larges = vec!["@".repeat(27); 35].join(" ");
    let id = brouillon(&pool, ids, vec![chiffree_designee(&larges)]).await;
    let avant = etat(&pool, id).await;
    let resp = valider(&app, &token, id).await;
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INVOICE_LINES_DO_NOT_FIT_PDF");
    assert_eq!(
        body["error"]["details"],
        serde_json::json!({ "line": 1, "rowsNeeded": 70, "rowsAvailable": PLACE })
    );
    assert_eq!(etat(&pool, id).await, avant);
    assert_eq!(avant.0, "draft");

    // 1000 caractères de texte ordinaire : une vingtaine de lignes, la validation passe.
    let mille = "Entretien annuel de la chaudière ".repeat(30);
    assert!(mille.chars().count() <= 1000);
    let id = brouillon(&pool, ids, vec![chiffree_designee(&mille)]).await;
    acceptee(&app, &token, &pool, id, "désignation de 1000 caractères").await;
}
