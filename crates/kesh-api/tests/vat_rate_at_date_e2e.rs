//! Story tva1-2a (#395) — le taux de TVA contrôlé à la date, par les routes.
//!
//! Factures (création, modification, validation), articles, avoirs : un taux qui
//! n'est pas en vigueur à la date du document (de la facture créditée pour un
//! avoir ; non échu au jour pour un article) est refusé en
//! `400 VAT_RATE_NOT_VALID_AT_DATE`, `details { date, rates, basis }`. Les
//! factures fournisseur le sont depuis la Story 85-7a (TVA-5.5, #396 a), à
//! l'enregistrement et à la validation.
//!
//! Montage `seed_accounting_company` (taux 2024 : 8,10, 3,80, 2,60, 0,00 ;
//! exercice 2020-2030), horloge arrêtée au 2026-06-15 (jour de Zurich). Les taux
//! d'avant 2024 sont posés par le test (`INSERT` direct).

mod common;

use kesh_db::entities::Acteur;
use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::horloge::HorlogeFixe;
use kesh_db::entities::invoice::{InvoiceUpdate, NewInvoice, NewInvoiceLine};
use kesh_db::repositories::invoices;
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const ADMIN_PASSWORD: &str = "admin123";
const AUJOURD_HUI: &str = "2026-06-15";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
    token: String,
}

impl TestApp {
    async fn send(&self, method: reqwest::Method, path: &str, body: Value) -> (u16, Value) {
        let resp = self
            .client
            .request(method, format!("{}{path}", self.base_url))
            .bearer_auth(&self.token)
            .json(&body)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }
    async fn post(&self, path: &str, body: Value) -> (u16, Value) {
        self.send(reqwest::Method::POST, path, body).await
    }
    async fn put(&self, path: &str, body: Value) -> (u16, Value) {
        self.send(reqwest::Method::PUT, path, body).await
    }
}

fn d(a: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, j).unwrap()
}

async fn spawn_app(pool: &MySqlPool) -> TestApp {
    let config = Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        ADMIN_PASSWORD.to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    );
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
    let mut state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
    let maintenant: DateTime<Utc> = DateTime::parse_from_rfc3339("2026-06-15T10:00:00Z")
        .unwrap()
        .with_timezone(&Utc);
    state.horloge = Arc::new(HorlogeFixe(maintenant));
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
    let base_url = format!("http://{addr}");
    let client = reqwest::Client::new();
    let body: Value = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let token = body["accessToken"].as_str().unwrap().to_string();
    TestApp {
        base_url,
        client,
        token,
    }
}

/// Société, serveur, et un tiers client et fournisseur.
async fn setup(pool: &MySqlPool) -> (TestApp, SeededCompany, i64) {
    let seeded = seed_accounting_company(pool).await.unwrap();
    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, seeded.company_id)
        .await
        .unwrap();
    let app = spawn_app(pool).await;
    let (status, contact) = app
        .post(
            "/api/v1/contacts",
            json!({
                "contactType": "Entreprise",
                "name": "Tiers daté SA",
                "isClient": true,
                "isSupplier": true,
            }),
        )
        .await;
    assert_eq!(status, 201, "contact : {contact}");
    (app, seeded, contact["id"].as_i64().unwrap())
}

/// Pose un taux pour la société, par `INSERT` direct ; rend son id.
async fn poser_taux(
    pool: &MySqlPool,
    company_id: i64,
    category: &str,
    rate: Decimal,
    valid_from: NaiveDate,
    valid_to: Option<NaiveDate>,
    active: bool,
) -> i64 {
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to, active) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(category)
    .bind(format!("test-{category}-{rate}"))
    .bind(rate)
    .bind(valid_from)
    .bind(valid_to)
    .bind(active)
    .execute(pool)
    .await
    .expect("insert vat_rate")
    .last_insert_id() as i64
}

/// Le 7,70 normal de 2018-2023, échu au 2024-01-01.
async fn poser_770_historique(pool: &MySqlPool, company_id: i64) -> i64 {
    poser_taux(
        pool,
        company_id,
        "normal",
        dec!(7.70),
        d(2018, 1, 1),
        Some(d(2024, 1, 1)),
        true,
    )
    .await
}

fn corps_facture(contact_id: i64, date: &str, taux: &[&str]) -> Value {
    let lignes: Vec<Value> = taux
        .iter()
        .map(|t| {
            json!({
                "description": "Prestation",
                "quantity": "1",
                "unitPrice": "100.00",
                "vatRate": t,
            })
        })
        .collect();
    json!({ "contactId": contact_id, "date": date, "lines": lignes })
}

/// Le message fr-CH du refus d'un document (`documentDate`). Le taux s'y écrit à la
/// virgule, sans zéro final (`taux_court`) ; `details.rates` garde la forme de l'API.
fn message_document(date: &str, taux: &str) -> String {
    format!(
        "Taux de TVA hors vigueur au {date} : {taux} %. Choisissez un taux valide à cette date ; pour une date de 2018 à 2023, l’administrateur installe le jeu suisse de codes TVA (Paramètres → Codes TVA → Installer le jeu suisse), qui en pose les taux ; sinon (dont une date d’avant 2018, que le jeu ne couvre pas) il saisit le taux daté (Paramètres → Taux de TVA), sous une catégorie que ce taux ne chevauche pas."
    )
}

/// Le message fr-CH du refus d'un article (`today`).
fn message_article(taux: &str) -> String {
    format!(
        "Taux de TVA non valable : {taux} % (échu, désactivé ou inconnu de la société). Un article ne peut porter qu’un taux valide aujourd’hui ou plus tard ; choisissez un taux en vigueur."
    )
}

/// Le message fr-CH du refus d'un avoir (`invoiceDate`).
fn message_avoir(date: &str, taux: &str) -> String {
    format!(
        "L’avoir reprend les taux de la facture du {date}. Taux refusés : {taux} % (non en vigueur à cette date, ou désactivés depuis). Pour une date de 2018 à 2023, l’administrateur installe le jeu suisse de codes TVA (Paramètres → Codes TVA → Installer le jeu suisse), qui en pose les taux ; pour une date d’avant 2018 ou un taux jamais défini, il saisit le taux daté (Paramètres → Taux de TVA), sous une catégorie que ce taux ne chevauche pas ; un taux désactivé ne se réactive pas depuis l’écran : seule une requête d’Administrateur en session à l’API le rétablit (PUT sur /api/v1/vat-rates/ suivi de l’identifiant du taux, actif à vrai, en renvoyant son libellé, sa fin de validité et sa version actuels)."
    )
}

/// Le refus attendu : `400`, code, `details` exacts.
fn refus(status: u16, body: &Value, date: &str, rates: &[&str], basis: &str) {
    assert_eq!(status, 400, "{body}");
    assert_eq!(
        body["error"]["code"], "VAT_RATE_NOT_VALID_AT_DATE",
        "{body}"
    );
    assert_eq!(
        body["error"]["details"],
        json!({ "date": date, "rates": rates, "basis": basis }),
        "{body}"
    );
}

/// Un brouillon d'une ligne à 100.– au taux donné, **par le dépôt** (sans contrôle
/// de taux), comme un brouillon enregistré avant la mise à jour.
async fn brouillon_par_le_depot(
    pool: &MySqlPool,
    s: &SeededCompany,
    contact_id: i64,
    date: NaiveDate,
    lines: Vec<NewInvoiceLine>,
) -> i64 {
    invoices::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: s.company_id,
            contact_id,
            date,
            due_date: None,
            payment_terms: None,
            lines,
            project_id: None,
        },
    )
    .await
    .unwrap()
    .0
    .id
}

fn ligne(taux: Decimal) -> NewInvoiceLine {
    NewInvoiceLine {
        vat_code_id: None,
        price_type: Default::default(),
        revenue_account_id: None,
        line_type: kesh_db::entities::LineType::Priced,
        description: "Prestation".into(),
        quantity: dec!(1),
        unit_price: dec!(100.00),
        vat_rate: taux,
    }
}

/// `(statut, numéro, version, écriture)` de la facture, écritures et compteur.
type Etat = (String, Option<String>, i32, Option<i64>, i64, Option<i64>);

async fn etat(pool: &MySqlPool, company_id: i64, id: i64) -> Etat {
    let (s, n, v, e): (String, Option<String>, i32, Option<i64>) = sqlx::query_as(
        "SELECT status, invoice_number, version, journal_entry_id FROM invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();
    let ecritures: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
            .bind(company_id)
            .fetch_one(pool)
            .await
            .unwrap();
    let compteur: Option<i64> =
        sqlx::query_scalar("SELECT next_number FROM invoice_number_sequences WHERE company_id = ?")
            .bind(company_id)
            .fetch_optional(pool)
            .await
            .unwrap();
    (s, n, v, e, ecritures, compteur)
}

// ---------------------------------------------------------------------------
// AC-4 — factures : création et modification du brouillon
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_jugee_a_sa_date(pool: MySqlPool) {
    let (app, s, contact) = setup(&pool).await;
    poser_770_historique(&pool, s.company_id).await;

    // 2023-06-30 à 7,70 : acceptée.
    let (status, body) = app
        .post(
            "/api/v1/invoices",
            corps_facture(contact, "2023-06-30", &["7.70"]),
        )
        .await;
    assert_eq!(status, 201, "{body}");

    // 2023-06-30 à 8,10 : refusée.
    let (status, body) = app
        .post(
            "/api/v1/invoices",
            corps_facture(contact, "2023-06-30", &["8.10"]),
        )
        .await;
    refus(status, &body, "2023-06-30", &["8.10"], "documentDate");
    assert_eq!(
        body["error"]["message"],
        message_document("30.06.2023", "8,1")
    );

    // 2026 à 7,70 (échu) : refusée, code, détails, message.
    let (status, body) = app
        .post(
            "/api/v1/invoices",
            corps_facture(contact, "2026-01-10", &["7.70", "8.10"]),
        )
        .await;
    refus(status, &body, "2026-01-10", &["7.70"], "documentDate");
    assert_eq!(
        body["error"]["message"],
        message_document("10.01.2026", "7,7")
    );

    // Normalisation : `8.1` sur 2023 s'écrit `8.10` ; `8.101` tel quel.
    let (status, body) = app
        .post(
            "/api/v1/invoices",
            corps_facture(contact, "2023-06-30", &["8.1"]),
        )
        .await;
    refus(status, &body, "2023-06-30", &["8.10"], "documentDate");
    let (status, body) = app
        .post(
            "/api/v1/invoices",
            corps_facture(contact, "2026-01-10", &["8.101"]),
        )
        .await;
    refus(status, &body, "2026-01-10", &["8.101"], "documentDate");
}

/// Échu, désactivé et inconnu : trois cas distincts, un même code (et non plus
/// `400 VALIDATION_ERROR` pour l'inconnu).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn echu_desactive_et_inconnu_sont_refuses(pool: MySqlPool) {
    let (app, s, contact) = setup(&pool).await;
    poser_770_historique(&pool, s.company_id).await;
    poser_taux(
        &pool,
        s.company_id,
        "custom",
        dec!(4.20),
        d(2020, 1, 1),
        None,
        false,
    )
    .await;

    for taux in ["7.70", "4.20", "8.05"] {
        let (status, body) = app
            .post(
                "/api/v1/invoices",
                corps_facture(contact, AUJOURD_HUI, &[taux]),
            )
            .await;
        refus(status, &body, AUJOURD_HUI, &[taux], "documentDate");
    }
    // L'inconnu sur un article.
    let (status, body) = app
        .post(
            "/api/v1/products",
            json!({ "name": "Inconnu", "unitPrice": "10.00", "vatRate": "8.05" }),
        )
        .await;
    refus(status, &body, AUJOURD_HUI, &["8.05"], "today");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_put_juge_a_la_nouvelle_date(pool: MySqlPool) {
    let (app, s, contact) = setup(&pool).await;
    poser_770_historique(&pool, s.company_id).await;
    let (status, inv) = app
        .post(
            "/api/v1/invoices",
            corps_facture(contact, "2023-06-30", &["7.70"]),
        )
        .await;
    assert_eq!(status, 201, "{inv}");
    let id = inv["id"].as_i64().unwrap();
    let version = inv["version"].as_i64().unwrap();

    // Déplacée en 2026 : refusée, à la nouvelle date.
    let mut corps = corps_facture(contact, "2026-01-10", &["7.70"]);
    corps["version"] = json!(version);
    let (status, body) = app.put(&format!("/api/v1/invoices/{id}"), corps).await;
    refus(status, &body, "2026-01-10", &["7.70"], "documentDate");

    // Déplacée dans 2023 : acceptée.
    let mut corps = corps_facture(contact, "2023-01-10", &["7.70"]);
    corps["version"] = json!(version);
    let (status, body) = app.put(&format!("/api/v1/invoices/{id}"), corps).await;
    assert_eq!(status, 200, "{body}");
}

/// Une facture faite de commentaires seuls ne porte aucun taux appliqué : elle
/// n'est pas contrôlée, même à une date où aucun taux n'est valide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_de_commentaires_n_est_pas_controlee(pool: MySqlPool) {
    let (app, _s, contact) = setup(&pool).await;
    let (status, body) = app
        .post(
            "/api/v1/invoices",
            json!({
                "contactId": contact,
                "date": "2010-01-10",
                "lines": [{ "lineType": "comment", "description": "Note" }],
            }),
        )
        .await;
    assert_eq!(status, 201, "{body}");
}

/// Un `PUT` sur une facture validée à un taux hors de sa date rend le refus du
/// taux (contrôlé avant le statut), non `409`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_put_d_une_facture_validee_hors_date_rend_le_refus_du_taux(pool: MySqlPool) {
    let (app, _s, contact) = setup(&pool).await;
    let (status, inv) = app
        .post(
            "/api/v1/invoices",
            corps_facture(contact, AUJOURD_HUI, &["8.10"]),
        )
        .await;
    assert_eq!(status, 201, "{inv}");
    let id = inv["id"].as_i64().unwrap();
    let (status, val) = app
        .post(&format!("/api/v1/invoices/{id}/validate"), json!({}))
        .await;
    assert_eq!(status, 200, "{val}");
    let mut corps = corps_facture(contact, "2023-06-30", &["8.10"]);
    corps["version"] = val["version"].clone();
    let (status, body) = app.put(&format!("/api/v1/invoices/{id}"), corps).await;
    refus(status, &body, "2023-06-30", &["8.10"], "documentDate");
}

// ---------------------------------------------------------------------------
// AC-5 — validation
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_validation_refuse_un_brouillon_hors_date_sans_rien_ecrire(pool: MySqlPool) {
    let (app, s, contact) = setup(&pool).await;
    let id =
        brouillon_par_le_depot(&pool, &s, contact, d(2026, 4, 14), vec![ligne(dec!(7.70))]).await;
    let avant = etat(&pool, s.company_id, id).await;
    let (status, body) = app
        .post(&format!("/api/v1/invoices/{id}/validate"), json!({}))
        .await;
    refus(status, &body, "2026-04-14", &["7.70"], "documentDate");
    assert_eq!(
        body["error"]["message"],
        message_document("14.04.2026", "7,7")
    );
    assert_eq!(etat(&pool, s.company_id, id).await, avant, "rien d'écrit");
}

/// Un commentaire de `rangees` lignes imprimées (« Début », lignes vides, « Fin »), aux
/// valeurs neutres (`chk_invoice_lines_unpriced_neutral`).
fn commentaire_haut(rangees: usize) -> NewInvoiceLine {
    NewInvoiceLine {
        vat_code_id: None,
        price_type: Default::default(),
        revenue_account_id: None,
        line_type: kesh_db::entities::LineType::Comment,
        description: format!("Début{}Fin", "\n".repeat(rangees - 1)),
        quantity: dec!(0),
        unit_price: dec!(0),
        vat_rate: dec!(0),
    }
}

/// Ordre des refus : la capacité du PDF d'abord, puis, la capacité rétablie, le
/// taux. Depuis #1374 le PDF se rend sur plusieurs pages : le seul refus de capacité
/// est une ligne plus haute qu'une page entière. La place d'une page est lue dans le
/// refus même du code (`rowsAvailable`), non écrite en dur.
///
/// Angle mort assumé : le test ne vérifie pas la valeur de la place, seulement que
/// le contrôle et le rapport s'accordent ; s'ils étaient faux de la même façon, il
/// resterait vert. La valeur est couverte par `invoice_validation_pdf_e2e`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_capacite_du_pdf_precede_le_taux(pool: MySqlPool) {
    let (app, s, contact) = setup(&pool).await;
    // Sonde : une ligne bien plus haute qu'une page, pour lire la place d'une page dans le refus.
    let lignes = vec![ligne(dec!(7.70)), commentaire_haut(200)];
    let id = brouillon_par_le_depot(&pool, &s, contact, d(2026, 4, 14), lignes).await;
    let (status, body) = app
        .post(&format!("/api/v1/invoices/{id}/validate"), json!({}))
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(
        body["error"]["code"], "INVOICE_LINES_DO_NOT_FIT_PDF",
        "{body}"
    );
    let place = body["error"]["details"]["rowsAvailable"].as_u64().unwrap() as usize;
    assert!(place > 0, "{body}");

    // Une ligne d'une rangée au-delà de la place : refus de capacité, au taux hors date.
    let version: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let mettre = |version: i32, lines: Vec<NewInvoiceLine>| {
        let pool = pool.clone();
        let (company_id, admin) = (s.company_id, s.admin_user_id);
        async move {
            invoices::update(
                &pool,
                company_id,
                id,
                version,
                Acteur::utilisateur(admin),
                InvoiceUpdate {
                    contact_id: contact,
                    date: d(2026, 4, 14),
                    due_date: None,
                    payment_terms: None,
                    project_id: None,
                    reverse_charge: None,
                    lines,
                },
            )
            .await
            .unwrap()
        }
    };
    mettre(
        version,
        vec![ligne(dec!(7.70)), commentaire_haut(place + 1)],
    )
    .await;
    let (status, body) = app
        .post(&format!("/api/v1/invoices/{id}/validate"), json!({}))
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(
        body["error"]["code"], "INVOICE_LINES_DO_NOT_FIT_PDF",
        "{body}"
    );

    // La capacité rétablie (la ligne tient à la rangée près), le taux est refusé.
    let version: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    mettre(version, vec![ligne(dec!(7.70)), commentaire_haut(place)]).await;
    let (status, body) = app
        .post(&format!("/api/v1/invoices/{id}/validate"), json!({}))
        .await;
    refus(status, &body, "2026-04-14", &["7.70"], "documentDate");
}

// ---------------------------------------------------------------------------
// AC-6 — articles
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn articles_non_echus_au_jour(pool: MySqlPool) {
    let (app, s, _contact) = setup(&pool).await;
    poser_770_historique(&pool, s.company_id).await;
    poser_taux(
        &pool,
        s.company_id,
        "custom",
        dec!(9.00),
        d(2030, 1, 1),
        None,
        true,
    )
    .await;

    let article =
        |nom: &str, taux: &str| json!({ "name": nom, "unitPrice": "10.00", "vatRate": taux });
    let (status, body) = app.post("/api/v1/products", article("A", "8.10")).await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = app.post("/api/v1/products", article("Futur", "9.00")).await;
    assert_eq!(status, 201, "taux futur admis : {body}");
    let (status, body) = app.post("/api/v1/products", article("B", "7.70")).await;
    refus(status, &body, AUJOURD_HUI, &["7.70"], "today");
    assert_eq!(body["error"]["message"], message_article("7,7"));

    // Un article à un taux échu (posé par la base) : sa modification est refusée,
    // même pour un changement de nom.
    let pid: i64 = sqlx::query_scalar(
        "INSERT INTO products (company_id, name, unit_price, vat_rate) \
         VALUES (?, 'Ancien', 10.00, 7.70) RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    // Un article a toujours au moins une entrée d'historique de prix, comme en
    // pose la création par l'API et la reprise de la migration `product_prices`.
    // Date LITTÉRALE (garde `date_du_jour_garde.rs`), sans effet sur le prix.
    sqlx::query(
        "INSERT INTO product_prices (product_id, valid_from, unit_price) \
         VALUES (?, '2024-01-01', 10.00)",
    )
    .bind(pid)
    .execute(&pool)
    .await
    .unwrap();
    let version: i32 = sqlx::query_scalar("SELECT version FROM products WHERE id = ?")
        .bind(pid)
        .fetch_one(&pool)
        .await
        .unwrap();
    let (status, body) = app
        .put(
            &format!("/api/v1/products/{pid}"),
            json!({ "name": "Ancien renommé", "unitPrice": "10.00", "vatRate": "7.70", "version": version }),
        )
        .await;
    refus(status, &body, AUJOURD_HUI, &["7.70"], "today");
    let (status, body) = app
        .put(
            &format!("/api/v1/products/{pid}"),
            json!({ "name": "Ancien renommé", "unitPrice": "10.00", "vatRate": "8.10", "version": version }),
        )
        .await;
    assert_eq!(status, 200, "taux remplacé : {body}");
}

// ---------------------------------------------------------------------------
// AC-7 — avoirs
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoirs_juges_a_la_date_de_la_facture(pool: MySqlPool) {
    let (app, s, contact) = setup(&pool).await;
    let rate_id = poser_770_historique(&pool, s.company_id).await;

    let facture = |date: &'static str| {
        let app = &app;
        async move {
            let (status, inv) = app
                .post("/api/v1/invoices", corps_facture(contact, date, &["7.70"]))
                .await;
            assert_eq!(status, 201, "{inv}");
            let id = inv["id"].as_i64().unwrap();
            let (status, val) = app
                .post(&format!("/api/v1/invoices/{id}/validate"), json!({}))
                .await;
            assert_eq!(status, 200, "{val}");
            id
        }
    };
    // Avoir daté de 2024 sur une facture de 2023 à 7,70 : accepté.
    let a = facture("2023-06-30").await;
    let (status, body) = app
        .post(
            "/api/v1/credit-notes",
            json!({ "invoiceId": a, "date": "2024-03-01" }),
        )
        .await;
    assert_eq!(status, 201, "{body}");

    // Le taux de la facture désactivé depuis : refusé, jugé à la date de la facture.
    let b = facture("2023-05-15").await;
    sqlx::query("UPDATE vat_rates SET active = FALSE WHERE id = ?")
        .bind(rate_id)
        .execute(&pool)
        .await
        .unwrap();
    let (status, body) = app
        .post(
            "/api/v1/credit-notes",
            json!({ "invoiceId": b, "date": AUJOURD_HUI }),
        )
        .await;
    refus(status, &body, "2023-05-15", &["7.70"], "invoiceDate");
    assert_eq!(body["error"]["message"], message_avoir("15.05.2023", "7,7"));
    let avoirs: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM credit_notes WHERE invoice_id = ?")
        .bind(b)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(avoirs, 0, "rien d'écrit");
}

// ---------------------------------------------------------------------------
// AC-8 — factures fournisseur : contrôlées depuis la Story 85-7a (#396 a)
// ---------------------------------------------------------------------------

/// Story 85-7a (AC-4, réécrit pour rougir sur l'ancien comportement) : une
/// facture fournisseur à 7,70 datée de 2026 est refusée à l'enregistrement, et
/// un brouillon enregistré avant (taux posé en base) est refusé à sa
/// validation — `400 VAT_RATE_NOT_VALID_AT_DATE`, jugé à la date de la pièce.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_facture_fournisseur_est_controlee(pool: MySqlPool) {
    let (app, s, contact) = setup(&pool).await;
    let recuperable: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '1170', 'TVA récupérable', 'Asset') RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ?, \
         default_vat_recoverable_account_id = ? WHERE company_id = ?",
    )
    .bind(s.accounts["2000"])
    .bind(recuperable)
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let corps = |taux: &str| {
        json!({
            "contactId": contact,
            "supplierInvoiceNumber": "FF-TVA-1",
            "invoiceDate": "2026-04-14",
            "dueDate": null,
            "lines": [{
                "description": "Fourniture",
                "quantity": "1",
                "unitPrice": "100.00",
                "vatRate": taux,
                "expenseAccountId": s.accounts["4000"],
            }],
        })
    };
    let (status, body) = app.post("/api/v1/supplier-invoices", corps("7.70")).await;
    refus(status, &body, "2026-04-14", &["7.70"], "documentDate");
    // Un brouillon d'avant la 85-7a : enregistré à 8,10, puis 7,70 posé en base.
    let (status, inv) = app.post("/api/v1/supplier-invoices", corps("8.10")).await;
    assert_eq!(status, 201, "brouillon fournisseur : {inv}");
    sqlx::query("UPDATE supplier_invoice_lines SET vat_rate = 7.70 WHERE supplier_invoice_id = ?")
        .bind(inv["id"].as_i64().unwrap())
        .execute(&pool)
        .await
        .unwrap();
    let (status, body) = app
        .post(
            &format!("/api/v1/supplier-invoices/{}/validate", inv["id"]),
            json!({ "version": inv["version"] }),
        )
        .await;
    refus(status, &body, "2026-04-14", &["7.70"], "documentDate");
}

// ---------------------------------------------------------------------------
// Multi-société
// ---------------------------------------------------------------------------

/// Un taux d'une autre société n'est valide pour personne d'autre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_taux_d_une_autre_societe_n_est_pas_valide(pool: MySqlPool) {
    let (app, _s, contact) = setup(&pool).await;
    let autre = kesh_db::repositories::companies::create(
        &pool,
        kesh_db::entities::NewCompany {
            name: "Autre SA".into(),
            first_name: None,
            last_name: None,
            address_structured: kesh_db::entities::address::StructuredAddress {
                street: "Rue".into(),
                building: "2".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: kesh_db::entities::OrgType::Pme,
            accounting_language: kesh_db::entities::Language::Fr,
            instance_language: kesh_db::entities::Language::Fr,
        },
    )
    .await
    .unwrap();
    poser_taux(
        &pool,
        autre.id,
        "custom",
        dec!(4.20),
        d(2020, 1, 1),
        None,
        true,
    )
    .await;
    let (status, body) = app
        .post(
            "/api/v1/invoices",
            corps_facture(contact, AUJOURD_HUI, &["4.20"]),
        )
        .await;
    refus(status, &body, AUJOURD_HUI, &["4.20"], "documentDate");
    let (status, body) = app
        .post(
            "/api/v1/products",
            json!({ "name": "X", "unitPrice": "1.00", "vatRate": "4.20" }),
        )
        .await;
    refus(status, &body, AUJOURD_HUI, &["4.20"], "today");
}
