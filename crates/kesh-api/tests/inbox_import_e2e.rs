//! Tests E2E HTTP — Story 12.5c : import répertoire de factures (#194).
//!
//! Couvre AC2-AC11 :
//! - import inbox : staging + archivage + rapport ; échecs par catégorie
//!   (type/magic, symlink, doublon scopé, réactivation `discarded`, taille,
//!   répertoire ignoré, FIELD_TOO_LONG D2) ; verrou de run (409).
//! - complétion atomique DC6 : succès, exercice fermé (reste `to_complete`),
//!   réconciliation montant (exact + sous-centime F-OPUS-2), devise CHF-only
//!   (F-OPUS-1), routage QR-IBAN⇔QRR, statut non-pending (409).
//! - `discard` ; liste (validation `status` D1) ; download (404/410, anti-IDOR).
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une DB éphémère par test) +
//! `libpdfium.so` pour les fixtures PDF (aucune ici — fixtures PNG via rxing).
#![allow(clippy::too_many_arguments)]

use kesh_db::entities::Acteur;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::contact::{ContactType, NewContact};
use kesh_db::entities::imported_supplier_invoice::NewImportedSupplierInvoice;
use kesh_db::entities::{Language, NewCompany, NewUser, OrgType, Role};
use kesh_db::repositories::{companies, contacts, imported_supplier_invoices, users};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use kesh_qrbill::{Address, AddressType, Currency, QrBillData, Reference, build_payload};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

// ============================================================
// Harness
// ============================================================

struct TestApp {
    base_url: String,
    client: reqwest::Client,
    inbox: PathBuf,
    documents: PathBuf,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

fn unique_dir(prefix: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kesh-{prefix}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn test_config(inbox: &Path, documents: &Path, max_file_bytes: u64) -> Config {
    let mut config = Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "e2e-test-admin-password".to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    );
    config.inbox_dir = inbox.to_string_lossy().to_string();
    config.documents_dir = documents.to_string_lossy().to_string();
    config.inbox_max_file_bytes = max_file_bytes;
    config
}

async fn spawn_app(pool: MySqlPool, max_file_bytes: u64) -> TestApp {
    spawn_app_with(pool, max_file_bytes, |_| {}).await
}

/// [`spawn_app`] dont la configuration se règle avant le démarrage — Story 34-9
/// (#974, AC-3) : la limite de fichiers par import, abaissée pour la troncature.
async fn spawn_app_with(
    pool: MySqlPool,
    max_file_bytes: u64,
    adjust: impl FnOnce(&mut Config),
) -> TestApp {
    let inbox = unique_dir("inbox");
    let documents = unique_dir("documents");
    let mut config = test_config(&inbox, &documents, max_file_bytes);
    adjust(&mut config);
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
            Err(e) => panic!("test server not ready in 2s: {e}"),
        }
    }
    TestApp {
        base_url: format!("http://{}", addr),
        client: reqwest::Client::new(),
        inbox,
        documents,
    }
}

fn forge_jwt(user_id: i64, company_id: i64) -> String {
    forge_jwt_role(user_id, company_id, "Comptable")
}

/// JWT d'un rôle donné — Story 30-2c (AC22 : le rôle Consultation lit le
/// document d'une facture).
fn forge_jwt_role(user_id: i64, company_id: i64, role: &str) -> String {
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
    seeded: SeededCompany,
    supplier_id: i64,
    jwt: String,
}

async fn setup(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.unwrap();
    // Le seed pose default_receivable/revenue (ventes) mais PAS le compte
    // créanciers (achats) — requis par create_in_tx (cf. supplier_invoices repo test).
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(seeded.accounts["2000"])
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .unwrap();
    let supplier_id = contacts::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: "Fournisseur SA".into(),
            first_name: None,
            last_name: None,
            is_client: false,
            is_supplier: true,
            address: Some("Rue 2\n1000 Lausanne".into()),
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: Some("30".into()),
            default_payment_terms_days: None,
            language: None,
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .expect("create supplier")
    .id;
    let jwt = forge_jwt(seeded.admin_user_id, seeded.company_id);
    Ctx {
        seeded,
        supplier_id,
        jwt,
    }
}

/// Crée une **2e** company + user (username unique) et renvoie son JWT — pour les
/// tests anti-IDOR (`seed_accounting_company` hardcode le username `admin`, unique
/// global, donc non rappelable).
async fn other_company_jwt(pool: &MySqlPool) -> String {
    let company_id = companies::create(
        pool,
        NewCompany {
            name: "Autre SA".into(),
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
    let username = format!("other-{}", uuid::Uuid::new_v4().simple());
    let user_id = users::create(
        pool,
        NewUser {
            username,
            password_hash: hash_password("password123").unwrap(),
            role: Role::Comptable,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    forge_jwt(user_id, company_id)
}

// ============================================================
// Fixtures QR (rxing writer — pas d'accès au helper #[cfg(test)] de la lib)
// ============================================================

/// Rasterise un payload SPC en PNG via le writer rxing (dép runtime kesh-api).
///
/// Story 30-2a (P4, F6) — le payload est encodé en **UTF-8 avec ECI** : sans
/// l'indication `CharacterSet`, un nom accentué serait relu en Latin-1 ou en
/// Shift_JIS, et le test du nom de 70 caractères accentués rougirait pour une
/// mauvaise raison.
fn qr_png_from_payload(payload: &str) -> Vec<u8> {
    use rxing::{BarcodeFormat, EncodeHints, Writer};
    let writer = rxing::qrcode::QRCodeWriter {};
    let hints = EncodeHints {
        CharacterSet: Some("UTF-8".to_string()),
        ..EncodeHints::default()
    };
    let matrix = writer
        .encode_with_hints(payload, &BarcodeFormat::QR_CODE, 512, 512, &hints)
        .expect("encode QR");
    let w = matrix.getWidth();
    let h = matrix.getHeight();
    let img = image::GrayImage::from_fn(w, h, |x, y| {
        if matrix.get(x, y) {
            image::Luma([0u8])
        } else {
            image::Luma([255u8])
        }
    });
    let mut png = Vec::new();
    image::DynamicImage::ImageLuma8(img)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    png
}

// Index des lignes du payload SPC 0200 que les tests substituent (ordre SIX,
// identique aux constantes privées `L_*` de `kesh-qrbill/src/parser.rs`).
const SPC_LINE_IBAN: usize = 3;
const SPC_LINE_NAME: usize = 5;
const SPC_LINE_COUNTRY: usize = 10;
const SPC_LINE_AMOUNT: usize = 18;
const SPC_LINE_CURRENCY: usize = 19;
const SPC_LINE_EPD: usize = 30;

/// PNG d'une facture QR standard (IBAN non-QR, référence None, montant `amount`).
/// `name` permet d'injecter un nom créancier sur-long pour le test D2.
fn qr_invoice_png(amount: Decimal, name: &str) -> Vec<u8> {
    let amount = amount.to_string();
    qr_invoice_png_with(&[(SPC_LINE_AMOUNT, &amount), (SPC_LINE_NAME, name)])
}

/// PNG d'une facture QR dont des lignes du payload sont **substituées après**
/// `build_payload` — Story 30-2a (AC2), généralisation de la substitution du
/// nom (`NAMEPLACEHOLDER`) à toute ligne : montant, pays, devise, IBAN, trailer.
/// `build_payload` validerait ces valeurs et refuserait de générer ; le parseur
/// 12-5a, lui, ne borne ni les longueurs, ni le montant, ni le pays, ni la
/// devise — c'est exactement ce que le contrôle pur de l'import doit rattraper.
fn qr_invoice_png_with(overrides: &[(usize, &str)]) -> Vec<u8> {
    qr_invoice_png_with_sep(overrides, "\n")
}

/// Comme [`qr_invoice_png_with`], les lignes du payload jointes par `sep` —
/// Story v0171 (#854) : `"\r\n"` fabrique une QR-facture à lignes CR+LF, forme
/// que la norme SIX admet et que le générateur de Kesh n'émet pas.
fn qr_invoice_png_with_sep(overrides: &[(usize, &str)], sep: &str) -> Vec<u8> {
    let data = QrBillData {
        creditor_iban: "CH9300762011623852957".into(),
        creditor: Address {
            address_type: AddressType::Combined,
            name: "NAMEPLACEHOLDER".into(),
            line1: "Rue du Lac 1268".into(),
            line2: "2501 Biel".into(),
            postal_code: String::new(),
            town: String::new(),
            country: "CH".into(),
        },
        ultimate_debtor: None,
        amount: Some(dec!(20.00)),
        currency: Currency::Chf,
        reference: Reference::None,
        unstructured_message: Some("Facture test".into()),
        billing_information: None,
    };
    // build_payload valide les longueurs (nom ≤ 70) ; on génère avec un token
    // court puis on substitue les lignes demandées dans le payload.
    let payload = build_payload(&data).unwrap();
    let mut lines: Vec<String> = payload.split('\n').map(str::to_string).collect();
    for (index, value) in overrides {
        lines[*index] = (*value).to_string();
    }
    qr_png_from_payload(&lines.join(sep))
}

/// PDF minimal d'une page de texte, écrit à la main, **sans** QR (Story 30-2a,
/// fixture synthétique). Selon la présence de pdfium sur la station, l'import
/// le lit sans QR (`none`) ou ne peut le rendre (`unreadable`,
/// `PDF_RENDER_ERROR`) : les deux sont une acceptation sans données QR.
const PDF_SANS_QR: &[u8] = b"%PDF-1.4\n\
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Contents 4 0 R \
/Resources << /Font << /F1 5 0 R >> >> >> endobj\n\
4 0 obj << /Length 44 >> stream\n\
BT /F1 12 Tf 20 50 Td (Pas une facture) Tj ET\n\
endstream endobj\n\
5 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n\
trailer << /Root 1 0 R >>\n\
%%EOF\n";

/// PNG blanc 64×64 sans aucun QR.
fn blank_png() -> Vec<u8> {
    let img =
        image::DynamicImage::ImageLuma8(image::GrayImage::from_pixel(64, 64, image::Luma([255u8])));
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    png
}

// ============================================================
// Seed direct d'un staging (pour les tests complétion / download)
// ============================================================

#[allow(clippy::too_many_arguments)]
async fn seed_staging(
    pool: &MySqlPool,
    company_id: i64,
    currency: &str,
    is_qr_iban: bool,
    reference_type: &str,
    reference_value: Option<&str>,
    amount: Option<Decimal>,
    name: &str,
    storage_path: &str,
) -> i64 {
    let new = NewImportedSupplierInvoice {
        company_id,
        file_hash: format!("hash-{}", uuid::Uuid::new_v4().simple()),
        storage_path: storage_path.to_string(),
        original_filename: "facture.png".into(),
        mime_type: "image/png".into(),
        byte_size: 1234,
        creditor_iban: Some("CH9300762011623852957".into()),
        is_qr_iban: Some(is_qr_iban),
        creditor_address_type: Some("K".into()),
        creditor_name: Some(name.into()),
        creditor_line1: Some("Rue du Lac 1268".into()),
        creditor_line2: Some("2501 Biel".into()),
        creditor_postal_code: None,
        creditor_town: None,
        creditor_country: Some("CH".into()),
        reference_type: Some(reference_type.into()),
        reference_value: reference_value.map(|s| s.to_string()),
        amount,
        currency: Some(currency.into()),
        unstructured_message: None,
        billing_information: None,
    };
    imported_supplier_invoices::create(pool, &new)
        .await
        .expect("seed staging")
        .id
}

async fn staging_status(pool: &MySqlPool, id: i64) -> String {
    sqlx::query_scalar::<_, String>("SELECT status FROM imported_supplier_invoices WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn supplier_invoice_count(pool: &MySqlPool, company_id: i64) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM supplier_invoices WHERE company_id = ?")
        .bind(company_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

// ============================================================
// A. Import inbox
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_creates_staging_and_archives(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    std::fs::write(
        app.inbox.join("facture1.png"),
        qr_invoice_png(dec!(100.00), "Robert SA"),
    )
    .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["accepted"].as_array().unwrap().len(), 1);
    assert!(body["failed"].as_array().unwrap().is_empty());

    // Staging créé `to_complete`.
    let items =
        imported_supplier_invoices::list_by_status(&pool, ctx.seeded.company_id, "to_complete")
            .await
            .unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].currency.as_deref(), Some("CHF"));
    assert_eq!(items[0].amount, Some(dec!(100.00)));
    // Fichier inbox supprimé, justificatif archivé présent.
    assert!(!app.inbox.join("facture1.png").exists());
    assert!(app.documents.join(&items[0].storage_path).exists());
}

/// Lance un run d'import et rend le rapport (HTTP 200 exigé).
async fn run_import(app: &TestApp, jwt: &str) -> Value {
    let resp = app
        .client
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "un run d'import rend toujours 200");
    resp.json().await.unwrap()
}

/// L'entrée `accepted[]` d'un fichier, désignée par son nom (identifiant
/// business, jamais un index) ; échoue en citant le rapport si elle manque.
fn accepted_entry<'a>(report: &'a Value, file_name: &str) -> &'a Value {
    report["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["fileName"] == file_name)
        .unwrap_or_else(|| panic!("{file_name} absent de accepted[] : {report}"))
}

/// Détails JSON de la dernière trace `action` d'une pièce importée.
async fn audit_details(pool: &MySqlPool, entity_id: i64, action: &str) -> Value {
    let raw: Option<Vec<u8>> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type = 'imported_supplier_invoice' \
         AND entity_id = ? AND action = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(entity_id)
    .bind(action)
    .fetch_one(pool)
    .await
    .unwrap_or_else(|e| panic!("trace {action} absente pour {entity_id} : {e}"));
    serde_json::from_slice(&raw.expect("détails présents")).expect("json valide")
}

/// Les sept colonnes QR « tout ou rien » d'une ligne de staging, lues en SQL
/// brut (indépendamment de l'entité) : `true` si toutes sont `NULL`.
async fn qr_columns_all_null(pool: &MySqlPool, id: i64) -> bool {
    let n: i64 = sqlx::query_scalar(
        "SELECT (creditor_iban IS NULL) + (is_qr_iban IS NULL) + \
         (creditor_address_type IS NULL) + (creditor_name IS NULL) + \
         (creditor_country IS NULL) + (reference_type IS NULL) + (currency IS NULL) \
         FROM imported_supplier_invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();
    n == 7
}

/// Story 30-2a (AC1, AC3) — sens changé : le PNG **sans** QR n'est plus un
/// échec, il entre dans la liste sans données QR. Les deux refus de type
/// (extension hors liste blanche, octets magiques incohérents) restent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_rejects_unsupported_type_and_accepts_no_qr(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    // (a) Extension hors liste blanche → UNSUPPORTED_FILE_TYPE (check extension).
    std::fs::write(app.inbox.join("notes.txt"), b"pas une image").unwrap();
    // (b) Image PNG valide mais sans QR → ACCEPTÉE, `qr: "none"` (AC1).
    std::fs::write(app.inbox.join("blank.png"), blank_png()).unwrap();
    // (c) Extension permise (.pdf) MAIS magic bytes incohérents (contenu PNG) →
    //     UNSUPPORTED_FILE_TYPE via `magic_matches` (AA1 — chemin magic-bytes testé).
    std::fs::write(app.inbox.join("fake.pdf"), blank_png()).unwrap();

    let body = run_import(&app, &ctx.jwt).await;

    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 2, "{body}");
    assert!(
        failed
            .iter()
            .all(|f| f["errorCode"] == "UNSUPPORTED_FILE_TYPE"),
        "{body}"
    );
    // Le magic-mismatch est bien rattaché au bon fichier (identifiant business).
    let fake = failed
        .iter()
        .find(|f| f["fileName"] == "fake.pdf")
        .expect("fake.pdf dans failed[]");
    assert_eq!(fake["errorCode"], "UNSUPPORTED_FILE_TYPE");
    // Le PNG sans QR est accepté, sans code d'erreur QR.
    let blank = accepted_entry(&body, "blank.png");
    assert_eq!(blank["qr"], "none", "{body}");
    assert!(blank.get("qrError").is_none(), "{body}");
    // Seuls les deux refus sont déplacés dans failed/.
    assert_eq!(
        std::fs::read_dir(app.inbox.join("failed")).unwrap().count(),
        2
    );
}

/// Story 30-2a (AC1) — un PNG sans QR entre en `to_complete`, les sept colonnes
/// QR à `NULL` ; il est archivé et quitte le dossier ; la trace de création a
/// la même forme qu'avec QR, ses clés présentes à `null`, `iban_present: false`
/// (tue M-a1 et M-a15).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_accepts_png_without_qr(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = blank_png();
    std::fs::write(app.inbox.join("ticket.png"), &png).unwrap();

    let body = run_import(&app, &ctx.jwt).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    let entry = accepted_entry(&body, "ticket.png");
    assert_eq!(entry["qr"], "none");
    assert!(entry.get("qrError").is_none(), "{body}");
    let id = entry["importedSupplierInvoiceId"].as_i64().unwrap();

    assert_eq!(staging_status(&pool, id).await, "to_complete");
    assert!(
        qr_columns_all_null(&pool, id).await,
        "sept colonnes QR à NULL"
    );
    let (amount_null, reference_null, line1_null): (bool, bool, bool) = sqlx::query_as(
        "SELECT amount IS NULL, reference_value IS NULL, creditor_line1 IS NULL \
         FROM imported_supplier_invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(amount_null && reference_null && line1_null);

    // Archivé sous son empreinte, supprimé du dossier d'entrée.
    use sha2::Digest;
    let archived = app
        .documents
        .join(format!("{:x}.png", sha2::Sha256::digest(&png)));
    assert!(archived.exists(), "document archivé");
    assert!(!app.inbox.join("ticket.png").exists(), "dossier vidé");

    let details = audit_details(&pool, id, "imported_supplier_invoice.created").await;
    assert_eq!(details["qr_present"], json!(false), "{details}");
    assert_eq!(details["iban_present"], json!(false), "{details}");
    for key in [
        "creditor_name",
        "amount",
        "currency",
        "reference_type",
        "is_qr_iban",
    ] {
        assert!(
            details.get(key).is_some_and(Value::is_null),
            "clé {key} présente à null : {details}"
        );
    }
    assert_eq!(details["original_filename"], "ticket.png");
}

/// Story 30-2a (AC1, AC2) — un document avec QR garde exactement son
/// comportement : `qr: "present"`, données stockées, trace `qr_present: true`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_with_qr_reports_present(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    std::fs::write(
        app.inbox.join("qr.png"),
        qr_invoice_png(dec!(100.00), "Robert SA"),
    )
    .unwrap();
    let body = run_import(&app, &ctx.jwt).await;
    let entry = accepted_entry(&body, "qr.png");
    assert_eq!(entry["qr"], "present", "{body}");
    assert!(entry.get("qrError").is_none(), "{body}");
    let id = entry["importedSupplierInvoiceId"].as_i64().unwrap();
    let details = audit_details(&pool, id, "imported_supplier_invoice.created").await;
    assert_eq!(details["qr_present"], json!(true), "{details}");
    assert_eq!(details["iban_present"], json!(true), "{details}");
    assert_eq!(details["creditor_name"], "Robert SA");
}

/// Story v0171 (#854, AC-5) — une QR-facture dont les lignes sont séparées par
/// CR+LF entre `present`, IBAN, montant et créancier lus — et non plus `none`
/// (« Aucune QR-facture exploitable »), l'ancien comportement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_crlf_qr_reports_present(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    std::fs::write(
        app.inbox.join("crlf.png"),
        qr_invoice_png_with_sep(
            &[(SPC_LINE_AMOUNT, "100.00"), (SPC_LINE_NAME, "Commune CRLF")],
            "\r\n",
        ),
    )
    .unwrap();
    let body = run_import(&app, &ctx.jwt).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    let entry = accepted_entry(&body, "crlf.png");
    assert_eq!(entry["qr"], "present", "{body}");
    assert!(entry.get("qrError").is_none(), "{body}");
    let id = entry["importedSupplierInvoiceId"].as_i64().unwrap();
    let (iban, amount, name): (Option<String>, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT creditor_iban, CAST(amount AS CHAR), creditor_name \
         FROM imported_supplier_invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(iban.as_deref(), Some("CH9300762011623852957"));
    // `amount` est `DECIMAL(19,4)`.
    assert_eq!(amount.as_deref(), Some("100.0000"));
    assert_eq!(name.as_deref(), Some("Commune CRLF"));
    for v in [&iban, &amount, &name] {
        assert!(!v.as_deref().unwrap_or("").contains('\r'), "{v:?}");
    }
}

/// Story 30-2a (AC1) — un PDF sans QR entre lui aussi, sans données QR. Selon
/// pdfium, le rapport dit `none` ou `unreadable` (`PDF_RENDER_ERROR`) : le test
/// n'exige que l'acceptation et l'absence de données QR.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_accepts_pdf_without_qr(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    std::fs::write(app.inbox.join("lettre.pdf"), PDF_SANS_QR).unwrap();
    let body = run_import(&app, &ctx.jwt).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    let entry = accepted_entry(&body, "lettre.pdf");
    match entry["qr"].as_str() {
        Some("none") => assert!(entry.get("qrError").is_none(), "{body}"),
        Some("unreadable") => assert_eq!(entry["qrError"], "PDF_RENDER_ERROR", "{body}"),
        other => panic!("qr inattendu {other:?} : {body}"),
    }
    let id = entry["importedSupplierInvoiceId"].as_i64().unwrap();
    assert!(qr_columns_all_null(&pool, id).await);
}

/// Story 30-2a (AC2) — un QR décodé mais inexploitable (payload SPC invalide,
/// IBAN invalide) n'empêche pas l'entrée : `unreadable`, code d'origine en
/// `qrError`, aucune donnée QR stockée (tue M-a2).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_unreadable_qr_is_accepted_without_qr_data(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    std::fs::write(
        app.inbox.join("spc.png"),
        qr_invoice_png_with(&[(SPC_LINE_EPD, "XXX")]),
    )
    .unwrap();
    std::fs::write(
        app.inbox.join("iban.png"),
        qr_invoice_png_with(&[(SPC_LINE_IBAN, "CH0000000000000000000")]),
    )
    .unwrap();
    let body = run_import(&app, &ctx.jwt).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    for (file, code) in [
        ("spc.png", "INVALID_SPC_PAYLOAD"),
        ("iban.png", "INVALID_IBAN"),
    ] {
        let entry = accepted_entry(&body, file);
        assert_eq!(entry["qr"], "unreadable", "{body}");
        assert_eq!(entry["qrError"], code, "{body}");
        let id = entry["importedSupplierInvoiceId"].as_i64().unwrap();
        assert!(qr_columns_all_null(&pool, id).await, "{file}");
    }
}

/// Story 30-2a (AC2) — longueurs comptées en **caractères** : un nom accentué
/// de 70 caractères entre avec ses données, nom stocké égal (tue M-a12) ; de 71,
/// il entre sans (`FIELD_TOO_LONG`, tue M-a4) ; un pays de trois lettres aussi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_field_too_long_is_accepted_without_qr_data(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let name70 = "é".repeat(70);
    let name71 = "é".repeat(71);
    std::fs::write(
        app.inbox.join("n70.png"),
        qr_invoice_png(dec!(20.00), &name70),
    )
    .unwrap();
    std::fs::write(
        app.inbox.join("n71.png"),
        qr_invoice_png(dec!(21.00), &name71),
    )
    .unwrap();
    std::fs::write(
        app.inbox.join("pays.png"),
        qr_invoice_png_with(&[(SPC_LINE_COUNTRY, "CHE")]),
    )
    .unwrap();
    std::fs::write(
        app.inbox.join("devise.png"),
        qr_invoice_png_with(&[(SPC_LINE_CURRENCY, "CHFX")]),
    )
    .unwrap();

    let resp = app
        .client
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        200,
        "succès partiel reste HTTP 200 (PAS 500)"
    );
    let body: Value = resp.json().await.unwrap();
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");

    let n70 = accepted_entry(&body, "n70.png");
    assert_eq!(n70["qr"], "present", "{body}");
    let id70 = n70["importedSupplierInvoiceId"].as_i64().unwrap();
    let stored: Option<String> =
        sqlx::query_scalar("SELECT creditor_name FROM imported_supplier_invoices WHERE id = ?")
            .bind(id70)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored.as_deref(), Some(name70.as_str()), "nom stocké égal");

    for file in ["n71.png", "pays.png", "devise.png"] {
        let entry = accepted_entry(&body, file);
        assert_eq!(entry["qr"], "unreadable", "{file} : {body}");
        assert_eq!(entry["qrError"], "FIELD_TOO_LONG", "{file} : {body}");
        let id = entry["importedSupplierInvoiceId"].as_i64().unwrap();
        assert!(qr_columns_all_null(&pool, id).await, "{file}");
    }
}

/// Story 30-2a (AC2) — le montant du QR est borné par le contrôle pur :
/// `amount_min..=amount_max`, deux décimales significatives. Hors bornes, le
/// document entre sans ses données (`QR_AMOUNT_OUT_OF_RANGE`, tue M-a11 par ses
/// deux volets) ; `20.000` et un montant vide gardent leurs données.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_amount_out_of_range_is_accepted_without_qr_data(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let cases_out = [
        ("seize.png", "1234567890123456.00"),
        ("negatif.png", "-5.00"),
        ("nul.png", "0.00"),
        ("decimales.png", "20.005"),
    ];
    for (file, amount) in cases_out {
        std::fs::write(
            app.inbox.join(file),
            qr_invoice_png_with(&[(SPC_LINE_AMOUNT, amount), (SPC_LINE_NAME, file)]),
        )
        .unwrap();
    }
    std::fs::write(
        app.inbox.join("trois-zeros.png"),
        qr_invoice_png_with(&[(SPC_LINE_AMOUNT, "20.000")]),
    )
    .unwrap();
    std::fs::write(
        app.inbox.join("ouvert.png"),
        qr_invoice_png_with(&[(SPC_LINE_AMOUNT, ""), (SPC_LINE_NAME, "Ouvert SA")]),
    )
    .unwrap();

    let body = run_import(&app, &ctx.jwt).await;
    assert!(body["failed"].as_array().unwrap().is_empty(), "{body}");
    for (file, _) in cases_out {
        let entry = accepted_entry(&body, file);
        assert_eq!(entry["qr"], "unreadable", "{file} : {body}");
        assert_eq!(
            entry["qrError"], "QR_AMOUNT_OUT_OF_RANGE",
            "{file} : {body}"
        );
        let id = entry["importedSupplierInvoiceId"].as_i64().unwrap();
        assert!(qr_columns_all_null(&pool, id).await, "{file}");
    }
    let zeros = accepted_entry(&body, "trois-zeros.png");
    assert_eq!(zeros["qr"], "present", "{body}");
    let open = accepted_entry(&body, "ouvert.png");
    assert_eq!(open["qr"], "present", "{body}");
    let open_id = open["importedSupplierInvoiceId"].as_i64().unwrap();
    let (amount_null, name): (bool, Option<String>) = sqlx::query_as(
        "SELECT amount IS NULL, creditor_name FROM imported_supplier_invoices WHERE id = ?",
    )
    .bind(open_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(amount_null, "montant ouvert : NULL, données gardées");
    assert_eq!(name.as_deref(), Some("Ouvert SA"));
}

/// Story 30-2a (prérequis des copies E2E) — un PNG à QR suffixé d'octets
/// après son bloc `IEND` reste décodé : les copies uniques des parcours E2E
/// reposent sur ce suffixe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_png_with_suffix_after_iend_still_decoded(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let mut png = qr_invoice_png(dec!(30.00), "Suffixe SA");
    png.extend_from_slice(b"kesh-e2e-copie-0123456789abcdef");
    std::fs::write(app.inbox.join("suffixe.png"), &png).unwrap();
    let body = run_import(&app, &ctx.jwt).await;
    let entry = accepted_entry(&body, "suffixe.png");
    assert_eq!(entry["qr"], "present", "{body}");
}

/// Story 30-2a (AC3) — une image aux octets magiques valides mais au corps
/// tronqué reste refusée (`UNSUPPORTED_FILE_TYPE`, dans `failed/`) : tue M-a3.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_corrupt_png_is_still_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = blank_png();
    std::fs::write(app.inbox.join("casse.png"), &png[..png.len() / 2]).unwrap();
    let body = run_import(&app, &ctx.jwt).await;
    assert!(body["accepted"].as_array().unwrap().is_empty(), "{body}");
    assert_eq!(body["failed"][0]["fileName"], "casse.png", "{body}");
    assert_eq!(body["failed"][0]["errorCode"], "UNSUPPORTED_FILE_TYPE");
    assert_eq!(
        std::fs::read_dir(app.inbox.join("failed")).unwrap().count(),
        1
    );
}

/// Story 30-2a (AC3) — un document sans QR déposé deux fois est un doublon ;
/// retiré puis redéposé, il est réactivé avec `qr: "none"`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_no_qr_duplicate_and_reactivation(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = blank_png();
    std::fs::write(app.inbox.join("a.png"), &png).unwrap();
    let b1 = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&b1, "a.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();

    std::fs::write(app.inbox.join("b.png"), &png).unwrap();
    let b2 = run_import(&app, &ctx.jwt).await;
    assert_eq!(b2["failed"][0]["fileName"], "b.png", "{b2}");
    assert_eq!(b2["failed"][0]["errorCode"], "DUPLICATE", "{b2}");

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{id}/discard")))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204);

    std::fs::write(app.inbox.join("c.png"), &png).unwrap();
    let b3 = run_import(&app, &ctx.jwt).await;
    let entry = accepted_entry(&b3, "c.png");
    assert_eq!(entry["importedSupplierInvoiceId"].as_i64(), Some(id));
    assert_eq!(entry["qr"], "none", "{b3}");
    assert_eq!(staging_status(&pool, id).await, "to_complete");
    // Story v017-5 (AC-8) : la ligne sans QR a été relue, la trace le dit.
    let trace = audit_details(&pool, id, "imported_supplier_invoice.reactivated").await;
    assert_eq!(trace["qr"], "none", "{trace}");
    assert_eq!(trace["qr_reread"], true, "{trace}");
}

// ============================================================
// Story v017-5 (#854, AC-8, AC-9) — relire une pièce à sa réactivation
// ============================================================

/// Les quinze colonnes QR d'une ligne de staging, lues en SQL brut (texte).
async fn quinze_colonnes(pool: &MySqlPool, id: i64) -> Vec<Option<String>> {
    use sqlx::Row;
    let ligne = sqlx::query(
        "SELECT creditor_iban, CAST(is_qr_iban AS CHAR), creditor_address_type, creditor_name, \
         creditor_line1, creditor_line2, creditor_postal_code, creditor_town, creditor_country, \
         reference_type, reference_value, CAST(amount AS CHAR), currency, unstructured_message, \
         billing_information FROM imported_supplier_invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();
    (0..15)
        .map(|i| ligne.try_get::<Option<String>, _>(i).unwrap())
        .collect()
}

/// Vide les quinze colonnes QR d'une ligne et la passe `discarded` — l'état d'une
/// pièce importée sans QR lisible, puis retirée de la liste.
async fn vider_qr_et_retirer(pool: &MySqlPool, id: i64) {
    sqlx::query(
        "UPDATE imported_supplier_invoices SET status = 'discarded', creditor_iban = NULL, \
         is_qr_iban = NULL, creditor_address_type = NULL, creditor_name = NULL, \
         creditor_line1 = NULL, creditor_line2 = NULL, creditor_postal_code = NULL, \
         creditor_town = NULL, creditor_country = NULL, reference_type = NULL, \
         reference_value = NULL, amount = NULL, currency = NULL, unstructured_message = NULL, \
         billing_information = NULL WHERE id = ?",
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

/// PNG d'une QR-facture dont les **quinze** colonnes sont non `NULL` : adresse
/// structurée (code postal, localité), QR-IBAN et référence QRR, message,
/// information de facturation. Données d'exemple SIX, noms fictifs.
fn qr_invoice_png_quinze_colonnes() -> Vec<u8> {
    let data = QrBillData {
        creditor_iban: "CH4431999123000889012".into(),
        creditor: Address {
            address_type: AddressType::Structured,
            name: "Commune fictive de Valbois".into(),
            line1: "Place de la Maison de Commune".into(),
            line2: "12".into(),
            postal_code: "1999".into(),
            town: "Valbois-sur-Exemple".into(),
            country: "CH".into(),
        },
        ultimate_debtor: None,
        amount: Some(dec!(1234.55)),
        currency: Currency::Chf,
        reference: Reference::Qrr("210000000003139471430009017".into()),
        unstructured_message: Some("Facture synthetique de test".into()),
        billing_information: Some("//S1/10/10201409/11/260131".into()),
    };
    qr_png_from_payload(&build_payload(&data).unwrap())
}

/// T6 (AC-8) — une pièce dont les colonnes QR sont vides, retirée puis redéposée,
/// est **relue** : `present`, ses quinze colonnes égales aux valeurs d'origine,
/// trace `"qr": "present"`, `"qr_reread": true`. Variante : une QR-facture
/// inexploitable relue → `unreadable` / `FIELD_TOO_LONG`, colonnes `NULL`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivation_rereads_a_document_without_qr_data(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = qr_invoice_png_quinze_colonnes();
    std::fs::write(app.inbox.join("t6.png"), &png).unwrap();
    let b1 = run_import(&app, &ctx.jwt).await;
    let entry = accepted_entry(&b1, "t6.png");
    assert_eq!(entry["qr"], "present", "{b1}");
    let id = entry["importedSupplierInvoiceId"].as_i64().unwrap();
    let releve = quinze_colonnes(&pool, id).await;
    // Les quinze valeurs relevées sont toutes présentes (anti-test-muet).
    assert_eq!(releve.len(), 15);
    for (rang, v) in releve.iter().enumerate() {
        assert!(v.is_some(), "colonne {rang} vide à l'import : {releve:?}");
    }

    vider_qr_et_retirer(&pool, id).await;
    assert!(qr_columns_all_null(&pool, id).await);
    std::fs::write(app.inbox.join("t6-bis.png"), &png).unwrap();
    let b2 = run_import(&app, &ctx.jwt).await;
    let entry = accepted_entry(&b2, "t6-bis.png");
    assert_eq!(
        entry["importedSupplierInvoiceId"].as_i64(),
        Some(id),
        "{b2}"
    );
    assert_eq!(entry["qr"], "present", "{b2}");
    assert!(entry.get("qrError").is_none(), "{b2}");
    assert_eq!(staging_status(&pool, id).await, "to_complete");
    assert_eq!(quinze_colonnes(&pool, id).await, releve);
    let trace = audit_details(&pool, id, "imported_supplier_invoice.reactivated").await;
    assert_eq!(trace["qr"], "present", "{trace}");
    assert_eq!(trace["qr_reread"], true, "{trace}");

    // Variante : une QR-facture inexploitable (nom de 71 caractères).
    let trop_long = qr_invoice_png_with(&[(SPC_LINE_NAME, &"N".repeat(71))]);
    std::fs::write(app.inbox.join("long.png"), &trop_long).unwrap();
    let b3 = run_import(&app, &ctx.jwt).await;
    let id2 = accepted_entry(&b3, "long.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    sqlx::query("UPDATE imported_supplier_invoices SET status = 'discarded' WHERE id = ?")
        .bind(id2)
        .execute(&pool)
        .await
        .unwrap();
    std::fs::write(app.inbox.join("long-bis.png"), &trop_long).unwrap();
    let b4 = run_import(&app, &ctx.jwt).await;
    let entry = accepted_entry(&b4, "long-bis.png");
    assert_eq!(
        entry["importedSupplierInvoiceId"].as_i64(),
        Some(id2),
        "{b4}"
    );
    assert_eq!(entry["qr"], "unreadable", "{b4}");
    assert_eq!(entry["qrError"], "FIELD_TOO_LONG", "{b4}");
    assert!(qr_columns_all_null(&pool, id2).await);
    let trace = audit_details(&pool, id2, "imported_supplier_invoice.reactivated").await;
    assert_eq!(trace["qr"], "unreadable", "{trace}");
    assert_eq!(trace["qr_reread"], true, "{trace}");
}

/// T7 (AC-8, AC-9) — rien d'autre n'est relu ni réécrit : une ligne `discarded`
/// qui porte un QR est réactivée **sans** relecture (son `creditor_name`, changé
/// en SQL, reste) ; une ligne `to_complete` sans QR redéposée reste un doublon.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivation_never_rewrites_stored_qr_and_duplicates_stay(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = qr_invoice_png_quinze_colonnes();
    std::fs::write(app.inbox.join("t7.png"), &png).unwrap();
    let b1 = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&b1, "t7.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    sqlx::query(
        "UPDATE imported_supplier_invoices SET status = 'discarded', \
         creditor_name = 'Ancien nom' WHERE id = ?",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    std::fs::write(app.inbox.join("t7-bis.png"), &png).unwrap();
    let b2 = run_import(&app, &ctx.jwt).await;
    let entry = accepted_entry(&b2, "t7-bis.png");
    assert_eq!(entry["qr"], "present", "{b2}");
    let nom: Option<String> =
        sqlx::query_scalar("SELECT creditor_name FROM imported_supplier_invoices WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(nom.as_deref(), Some("Ancien nom"));
    let trace = audit_details(&pool, id, "imported_supplier_invoice.reactivated").await;
    assert_eq!(trace["qr_reread"], false, "{trace}");

    // Une ligne `to_complete` sans QR, redéposée : doublon, colonnes inchangées.
    let blanc = blank_png();
    std::fs::write(app.inbox.join("blanc.png"), &blanc).unwrap();
    let b3 = run_import(&app, &ctx.jwt).await;
    let id2 = accepted_entry(&b3, "blanc.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    std::fs::write(app.inbox.join("blanc-bis.png"), &blanc).unwrap();
    let b4 = run_import(&app, &ctx.jwt).await;
    assert_eq!(b4["failed"][0]["fileName"], "blanc-bis.png", "{b4}");
    assert_eq!(b4["failed"][0]["errorCode"], "DUPLICATE", "{b4}");
    assert!(qr_columns_all_null(&pool, id2).await);
    assert_eq!(staging_status(&pool, id2).await, "to_complete");
}

/// Story 30-2a (AC2) — la réactivation d'un document avec QR dit `present`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_reactivation_with_qr_reports_present(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = qr_invoice_png(dec!(40.00), "Reactive SA");
    std::fs::write(app.inbox.join("r1.png"), &png).unwrap();
    let b1 = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&b1, "r1.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    sqlx::query("UPDATE imported_supplier_invoices SET status='discarded' WHERE id=?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    std::fs::write(app.inbox.join("r2.png"), &png).unwrap();
    let b2 = run_import(&app, &ctx.jwt).await;
    let entry = accepted_entry(&b2, "r2.png");
    assert_eq!(entry["qr"], "present", "{b2}");
}

/// Story 30-2a (AC4, AC5) — la liste rend les champs QR d'un document sans QR
/// à `null`, sans 500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn list_returns_nulls_for_document_without_qr(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    std::fs::write(app.inbox.join("liste.png"), blank_png()).unwrap();
    run_import(&app, &ctx.jwt).await;
    let resp = app
        .client
        .get(app.url("/api/v1/imported-supplier-invoices?status=to_complete"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let items: Value = resp.json().await.unwrap();
    let item = items
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["originalFilename"] == "liste.png")
        .unwrap_or_else(|| panic!("liste.png absent : {items}"));
    for key in [
        "creditorIban",
        "isQrIban",
        "creditorAddressType",
        "creditorName",
        "creditorCountry",
        "referenceType",
        "currency",
        "amount",
    ] {
        assert!(item[key].is_null(), "{key} à null : {item}");
    }
}

/// Story 30-2a (AC7) — un document sans QR se complète : ni contrôle de devise
/// (tue M-a7), ni routage IBAN, ni contrôle de montant ; sans coordonnées dans
/// le corps, facture sans IBAN, ni référence, ni montant attendu (la 30-2b les
/// prend dans le corps : `complete_without_qr_takes_payment_details_and_project_from_body`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_document_without_qr(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    std::fs::write(app.inbox.join("sansqr.png"), blank_png()).unwrap();
    let report = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&report, "sansqr.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();

    let resp = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{id}/complete")))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(1),
            dec!(73.40),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let body: Value = resp.json().await.unwrap();
    assert_eq!(status, 200, "{body}");
    assert!(body["creditorIban"].is_null(), "{body}");
    assert!(body["creditorQrIban"].is_null(), "{body}");
    assert!(body["paymentReference"].is_null(), "{body}");
    assert!(body["expectedPaymentAmount"].is_null(), "{body}");
    assert_eq!(body["totalAmount"], "73.4000");
    assert_eq!(staging_status(&pool, id).await, "completed");
}

/// Story 30-2a (AC7) — le retrait d'un document sans QR trace
/// `iban_present: false` (le test historique ne vérifiait que la présence de
/// la clé) : tue M-a6.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn discard_document_without_qr_traces_iban_absent(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    std::fs::write(app.inbox.join("retrait.png"), blank_png()).unwrap();
    let report = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&report, "retrait.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{id}/discard")))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204);
    let details = audit_details(&pool, id, "imported_supplier_invoice.discarded").await;
    assert_eq!(details["iban_present"], json!(false), "{details}");
    assert!(details["creditor_name"].is_null(), "{details}");
    assert_eq!(details["original_filename"], "retrait.png");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_symlink_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    // Cible hors inbox + symlink dans l'inbox avec extension permise.
    let target = unique_dir("symtarget").join("real.pdf");
    std::fs::write(&target, b"%PDF-1.4 fake").unwrap();
    std::os::unix::fs::symlink(&target, app.inbox.join("link.pdf")).unwrap();

    let body: Value = app
        .client
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0]["errorCode"], "SYMLINK_REJECTED");
    // La cible n'a jamais été suivie/ouverte.
    assert!(target.exists());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_duplicate_scoped_and_reactivates_discarded(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = qr_invoice_png(dec!(50.00), "Dup SA");

    // 1er import → accepté.
    std::fs::write(app.inbox.join("dup.png"), &png).unwrap();
    let b1: Value = app
        .client
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(b1["accepted"].as_array().unwrap().len(), 1);
    let staging_id = b1["accepted"][0]["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();

    // 2e import du même contenu → DUPLICATE.
    std::fs::write(app.inbox.join("dup2.png"), &png).unwrap();
    let b2: Value = app
        .client
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(b2["failed"][0]["errorCode"], "DUPLICATE");

    // On écarte la row, puis on ré-importe → réactivation `to_complete`.
    sqlx::query("UPDATE imported_supplier_invoices SET status='discarded' WHERE id=?")
        .bind(staging_id)
        .execute(&pool)
        .await
        .unwrap();
    std::fs::write(app.inbox.join("dup3.png"), &png).unwrap();
    let b3: Value = app
        .client
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        b3["accepted"][0]["importedSupplierInvoiceId"]
            .as_i64()
            .unwrap(),
        staging_id
    );
    assert_eq!(staging_status(&pool, staging_id).await, "to_complete");

    // ⛔ Story 25-1b (AC 3) — LE CHEMIN LE PLUS SÉVÈRE DE LA STORY, et il n'avait
    // aucun test avant la passe 1 de revue de code.
    //
    // La réactivation rend `Accepted` SANS rien créer. Sans sa propre trace, la
    // piste garderait `discarded` pour DERNIÈRE trace d'une pièce redevenue
    // `to_complete` : elle dirait le contraire de la base. C'est cet ordre-là
    // qu'on vérifie, pas seulement la présence des actions.
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit_log WHERE entity_type = 'imported_supplier_invoice' \
         AND entity_id = ? ORDER BY id",
    )
    .bind(staging_id)
    .fetch_all(&pool)
    .await
    .expect("lecture des actions");
    assert_eq!(
        actions,
        vec![
            "imported_supplier_invoice.created".to_string(),
            "imported_supplier_invoice.reactivated".to_string(),
        ],
        "l'entrée initiale puis la réactivation — et la DERNIÈRE trace doit \
         concorder avec le statut `to_complete`, non le démentir. Le doublon \
         rejeté entre les deux n'écrit rien : trois imports, deux traces."
    );
}

/// Importe `octets` sous `nom`, puis retire le document de la liste par l'API.
/// Rend son identifiant et le chemin du fichier archivé.
async fn importer_puis_ecarter(
    app: &TestApp,
    pool: &MySqlPool,
    jwt: &str,
    nom: &str,
    octets: &[u8],
) -> (i64, PathBuf) {
    std::fs::write(app.inbox.join(nom), octets).unwrap();
    let report = run_import(app, jwt).await;
    let id = accepted_entry(&report, nom)["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{id}/discard")))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204, "retrait de la liste");
    let storage_path: String =
        sqlx::query_scalar("SELECT storage_path FROM imported_supplier_invoices WHERE id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap();
    let archive = app.documents.join(storage_path);
    assert_eq!(
        std::fs::read(&archive).unwrap(),
        octets,
        "montage : archivé"
    );
    (id, archive)
}

/// Nombre de traces `imported_supplier_invoice.reactivated` d'un document.
async fn reactivations_tracees(pool: &MySqlPool, id: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'imported_supplier_invoice' \
         AND entity_id = ? AND action = 'imported_supplier_invoice.reactivated'",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Story 120-7c (#2283, § 2) — redéposer un document écarté dont la copie
/// archivée est **altérée** la rétablit avant d'effacer le fichier déposé :
/// jusque-là, la seule copie saine disparaissait.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivation_repairs_an_altered_archived_file(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let original = qr_invoice_png(dec!(50.00), "Altere SA");
    let (id, archive) = importer_puis_ecarter(&app, &pool, &ctx.jwt, "altere.png", &original).await;

    std::fs::write(&archive, b"OCTETS ALTERES").unwrap();
    std::fs::write(app.inbox.join("redepot.png"), &original).unwrap();
    let report = run_import(&app, &ctx.jwt).await;

    assert_eq!(
        accepted_entry(&report, "redepot.png")["importedSupplierInvoiceId"],
        json!(id)
    );
    assert_eq!(staging_status(&pool, id).await, "to_complete");
    assert_eq!(
        std::fs::read(&archive).unwrap(),
        original,
        "la copie archivée a de nouveau les octets d'origine"
    );
    assert!(inbox_files(&app).is_empty(), "le fichier déposé est effacé");
}

/// Story 120-7c (#2283, § 2) — même geste, copie archivée **absente**, et
/// redépôt sous l'autre extension du même type (`.jpeg`, puis `.jpg`) : le
/// fichier renaît sous le `storage_path` de la ligne, et sous lui seul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivation_rewrites_a_missing_archived_file_under_its_own_name(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let mut original = Vec::new();
    image::DynamicImage::ImageLuma8(image::GrayImage::from_pixel(64, 64, image::Luma([255u8])))
        .write_to(
            &mut std::io::Cursor::new(&mut original),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
    let (id, archive) = importer_puis_ecarter(&app, &pool, &ctx.jwt, "photo.jpeg", &original).await;
    assert_eq!(archive.extension().unwrap(), "jpeg", "montage");

    std::fs::remove_file(&archive).unwrap();
    std::fs::write(app.inbox.join("photo.jpg"), &original).unwrap();
    let report = run_import(&app, &ctx.jwt).await;

    assert_eq!(
        accepted_entry(&report, "photo.jpg")["importedSupplierInvoiceId"],
        json!(id)
    );
    assert_eq!(staging_status(&pool, id).await, "to_complete");
    assert_eq!(
        std::fs::read(&archive).expect("le fichier archivé renaît sous son nom"),
        original
    );
    assert_eq!(
        std::fs::read_dir(&app.documents).unwrap().count(),
        1,
        "aucun second fichier sous l'autre extension"
    );
    assert!(inbox_files(&app).is_empty(), "le fichier déposé est effacé");
}

/// Story 120-7c (#2283, § 2) — la copie archivée ne peut pas être rétablie (un
/// dossier non vide tient sa place : aucun droit d'accès en jeu) : le document
/// reste écarté, rien n'est tracé, et l'original est gardé dans `failed/`. Une
/// fois l'obstacle levé, le même fichier redéposé répare tout.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivation_keeps_the_dropped_file_when_the_archive_cannot_be_repaired(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let original = qr_invoice_png(dec!(50.00), "Bloque SA");
    let (id, archive) = importer_puis_ecarter(&app, &pool, &ctx.jwt, "bloque.png", &original).await;

    std::fs::remove_file(&archive).unwrap();
    std::fs::create_dir(&archive).unwrap();
    std::fs::write(archive.join("occupant"), b"x").unwrap();
    std::fs::write(app.inbox.join("redepot.png"), &original).unwrap();
    let report = run_import(&app, &ctx.jwt).await;

    let entry = failed_entry(&report, "redepot.png");
    assert_eq!(entry["errorCode"], "FILE_READ_ERROR", "{report}");
    assert_eq!(
        entry["details"]["keepFile"],
        json!(true),
        "le rapport dit de garder le fichier déposé : {report}"
    );
    let moved = assert_moved_to(
        &app,
        entry,
        "redepot.png",
        Some(&sha256_hex(&original)[..8]),
    );
    let garde = app.inbox.join("failed").join(moved);
    assert_eq!(
        std::fs::read(&garde).unwrap(),
        original,
        "l'original est gardé, intact, dans failed/"
    );
    assert_eq!(staging_status(&pool, id).await, "discarded");
    assert_eq!(reactivations_tracees(&pool, id).await, 0);
    assert_eq!(
        std::fs::read_dir(&app.documents).unwrap().count(),
        1,
        "aucun fichier temporaire abandonné"
    );

    std::fs::remove_dir_all(&archive).unwrap();
    std::fs::rename(&garde, app.inbox.join("redepot.png")).unwrap();
    let report = run_import(&app, &ctx.jwt).await;
    accepted_entry(&report, "redepot.png");
    assert_eq!(staging_status(&pool, id).await, "to_complete");
    assert_eq!(reactivations_tracees(&pool, id).await, 1);
    assert_eq!(std::fs::read(&archive).unwrap(), original);
}

/// Story 120-7c (#2283, § 2) — témoin : copie archivée **intacte**, elle n'est
/// pas réécrite (même inode), et la réactivation se fait comme avant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivation_leaves_an_intact_archived_file_alone(pool: MySqlPool) {
    use std::os::unix::fs::MetadataExt;
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let original = qr_invoice_png(dec!(50.00), "Intact SA");
    let (id, archive) = importer_puis_ecarter(&app, &pool, &ctx.jwt, "intact.png", &original).await;
    let inode = std::fs::metadata(&archive).unwrap().ino();

    std::fs::write(app.inbox.join("redepot.png"), &original).unwrap();
    let report = run_import(&app, &ctx.jwt).await;

    accepted_entry(&report, "redepot.png");
    assert_eq!(staging_status(&pool, id).await, "to_complete");
    assert_eq!(std::fs::read(&archive).unwrap(), original);
    assert_eq!(
        std::fs::metadata(&archive).unwrap().ino(),
        inode,
        "une copie intacte n'est pas réécrite"
    );
    assert!(inbox_files(&app).is_empty(), "le fichier déposé est effacé");
}

/// Dépose `octets` sous `nom` et importe pendant que le dossier des documents
/// **ne peut pas être synchronisé** : inscriptible et traversable, mais
/// illisible (`0o300`), on y écrit et renomme, tandis que l'ouvrir pour le
/// synchroniser échoue. Les droits sont rendus avant le retour.
async fn importer_sans_synchronisation(
    app: &TestApp,
    jwt: &str,
    nom: &str,
    octets: &[u8],
) -> Value {
    use std::os::unix::fs::PermissionsExt;
    let droits = |mode| {
        std::fs::set_permissions(&app.documents, std::fs::Permissions::from_mode(mode)).unwrap()
    };
    std::fs::create_dir_all(&app.documents).unwrap();
    std::fs::write(app.inbox.join(nom), octets).unwrap();
    droits(0o300);
    let refuse = std::fs::File::open(&app.documents).is_err();
    let report = if refuse {
        Some(run_import(app, jwt).await)
    } else {
        None
    };
    droits(0o700);
    report.expect("montage : sous root, les droits ne refusent rien, le test ne prouverait rien")
}

/// Le fichier importé sans synchronisation est gardé dans `failed/`, intact, et
/// le rapport dit sous quel nom.
fn assert_garde(app: &TestApp, report: &Value, nom: &str, octets: &[u8]) {
    let moved = accepted_entry(report, nom)["movedTo"]
        .as_str()
        .unwrap_or_else(|| panic!("`movedTo` attendu : {report}"))
        .to_string();
    assert_eq!(
        std::fs::read(app.inbox.join("failed").join(&moved)).unwrap(),
        octets,
        "le fichier déposé est gardé, intact, dans failed/"
    );
    assert!(inbox_files(app).is_empty(), "il a quitté le dossier");
}

/// Story 120-7c (revue P1, M1) — réactivation, copie archivée **intacte**, puis
/// **altérée** : tant que le dossier des documents n'a pas pu être synchronisé,
/// le fichier déposé n'est pas effacé. La réactivation reste acquise.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivation_without_directory_sync_keeps_the_dropped_file(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    for (nom, alterer) in [("intact.png", false), ("altere.png", true)] {
        let original = qr_invoice_png(dec!(50.00), nom);
        let (id, archive) = importer_puis_ecarter(&app, &pool, &ctx.jwt, nom, &original).await;
        if alterer {
            std::fs::write(&archive, b"OCTETS ALTERES").unwrap();
        }

        let report = importer_sans_synchronisation(&app, &ctx.jwt, nom, &original).await;

        assert_garde(&app, &report, nom, &original);
        assert_eq!(staging_status(&pool, id).await, "to_complete", "{nom}");
        assert_eq!(reactivations_tracees(&pool, id).await, 1, "{nom}");
        assert_eq!(std::fs::read(&archive).unwrap(), original, "{nom}");
    }
}

/// Story 120-7c (revue P1, M1) — import **neuf** : même règle. Témoin : une fois
/// le dossier synchronisable, un autre import efface son fichier sans `movedTo`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn new_import_without_directory_sync_keeps_the_dropped_file(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let original = qr_invoice_png(dec!(50.00), "Neuf SA");

    let report = importer_sans_synchronisation(&app, &ctx.jwt, "neuf.png", &original).await;

    assert_garde(&app, &report, "neuf.png", &original);
    let id = accepted_entry(&report, "neuf.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    assert_eq!(staging_status(&pool, id).await, "to_complete");

    std::fs::write(
        app.inbox.join("temoin.png"),
        qr_invoice_png(dec!(51.00), "Temoin SA"),
    )
    .unwrap();
    let report = run_import(&app, &ctx.jwt).await;
    assert!(
        accepted_entry(&report, "temoin.png")
            .get("movedTo")
            .is_none(),
        "{report}"
    );
    assert!(inbox_files(&app).is_empty());
}

/// Story 120-7c (revue P1, M1, L3) — import neuf impossible à enregistrer (un
/// dossier non vide tient la place du fichier) : refusé, et le rapport dit de
/// garder le fichier déposé, seule copie.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn new_import_that_cannot_be_stored_says_to_keep_the_file(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let original = qr_invoice_png(dec!(50.00), "Bloque SA");
    let place = app.documents.join(format!("{}.png", sha256_hex(&original)));
    std::fs::create_dir_all(&place).unwrap();
    std::fs::write(place.join("occupant"), b"x").unwrap();
    std::fs::write(app.inbox.join("bloque.png"), &original).unwrap();

    let report = run_import(&app, &ctx.jwt).await;

    let entry = failed_entry(&report, "bloque.png");
    assert_eq!(entry["errorCode"], "FILE_READ_ERROR", "{report}");
    assert_eq!(entry["details"]["keepFile"], json!(true), "{report}");
    let moved = assert_moved_to(&app, entry, "bloque.png", Some(&sha256_hex(&original)[..8]));
    assert_eq!(
        std::fs::read(app.inbox.join("failed").join(moved)).unwrap(),
        original
    );
}

/// Story 120-7c (revue P3, L3) — un fichier que Kesh n'a pas pu **lire** (droits
/// retirés) peut être sain, et la seule copie : le rapport dit de le garder.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn an_unreadable_file_says_to_keep_it(pool: MySqlPool) {
    use std::os::unix::fs::PermissionsExt;
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let depose = app.inbox.join("ferme.png");
    std::fs::write(&depose, qr_invoice_png(dec!(50.00), "Ferme SA")).unwrap();
    std::fs::set_permissions(&depose, std::fs::Permissions::from_mode(0o000)).unwrap();
    assert!(
        std::fs::read(&depose).is_err(),
        "montage : sous root, les droits ne refusent rien, le test ne prouverait rien"
    );

    let report = run_import(&app, &ctx.jwt).await;

    let entry = failed_entry(&report, "ferme.png");
    assert_eq!(entry["errorCode"], "FILE_READ_ERROR", "{report}");
    assert_eq!(entry["details"]["keepFile"], json!(true), "{report}");
    let nom = entry["details"]["movedTo"].as_str().expect("movedTo");
    assert!(app.inbox.join("failed").join(nom).is_file());
}

/// Story 120-7c (revue P1, L4) — un **autre** fichier prend le même nom pendant
/// le traitement : il n'est ni effacé ni déplacé, et s'importe au passage
/// suivant. Montage sans crochet de production : le verrou de ligne du test
/// retient l'`UPDATE` de la réactivation, le temps du remplacement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a_file_replaced_during_the_import_is_left_for_the_next_run(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let original = qr_invoice_png(dec!(50.00), "Premier SA");
    let autre = qr_invoice_png(dec!(75.00), "Second SA");
    let (id, _) = importer_puis_ecarter(&app, &pool, &ctx.jwt, "scan.png", &original).await;

    let mut verrou = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM imported_supplier_invoices WHERE id = ? FOR UPDATE")
        .bind(id)
        .execute(&mut *verrou)
        .await
        .unwrap();
    std::fs::write(app.inbox.join("scan.png"), &original).unwrap();
    let import = spawn_import(&app, &ctx.jwt);
    attendre_requete_bloquee(&pool, "UPDATE imported_supplier_invoices").await;
    std::fs::write(app.inbox.join("scan.png"), &autre).unwrap();
    verrou.rollback().await.unwrap();
    let report = import.await.unwrap();

    assert!(
        accepted_entry(&report, "scan.png").get("movedTo").is_none(),
        "{report}"
    );
    assert_eq!(staging_status(&pool, id).await, "to_complete");
    assert_eq!(
        std::fs::read(app.inbox.join("scan.png")).expect("le second fichier reste en place"),
        autre
    );

    let report = run_import(&app, &ctx.jwt).await;
    assert_ne!(
        accepted_entry(&report, "scan.png")["importedSupplierInvoiceId"],
        json!(id),
        "le second fichier est un document à part : {report}"
    );
    assert!(inbox_files(&app).is_empty());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_file_too_large_and_directory_ignored(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    // Cap minuscule (10 octets) → tout PNG dépasse.
    let app = spawn_app(pool.clone(), 10).await;
    std::fs::write(
        app.inbox.join("big.png"),
        qr_invoice_png(dec!(10.00), "Big SA"),
    )
    .unwrap();
    // Un sous-répertoire dans l'inbox doit être ignoré (ni accepted ni failed).
    std::fs::create_dir_all(app.inbox.join("subdir")).unwrap();

    let body: Value = app
        .client
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(body["accepted"].as_array().unwrap().is_empty());
    let failed = body["failed"].as_array().unwrap();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0]["errorCode"], "FILE_TOO_LARGE");
    assert_eq!(failed[0]["fileName"], "big.png");
    // Story 34-9 (AC-2, AC-3, M6) — `movedTo` se FUSIONNE dans le `details` du
    // refus : la taille et la limite restent, à côté du nom rangé (suffixe aléa).
    let size = qr_invoice_png(dec!(10.00), "Big SA").len() as u64;
    assert_eq!(
        failed[0]["details"]["byteSize"].as_u64(),
        Some(size),
        "{body}"
    );
    assert_eq!(
        failed[0]["details"]["maxBytes"].as_u64(),
        Some(10),
        "{body}"
    );
    assert_moved_to(&app, &failed[0], "big.png", None);
}

// ============================================================
// Story 34-9 (#969, #974) — le rapport nomme chaque fichier
// ============================================================

/// SHA-256 hexadécimal des octets — l'empreinte qui suffixe le nom rangé dans
/// `failed/` d'un échec survenu après le hachage.
fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// L'entrée `failed[]` d'un fichier, désignée par son nom (jamais un index).
fn failed_entry<'a>(report: &'a Value, file_name: &str) -> &'a Value {
    report["failed"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["fileName"] == file_name)
        .unwrap_or_else(|| panic!("{file_name} absent de failed[] : {report}"))
}

/// AC-2 — `details.movedTo` est un nom de fichier seul (aucun chemin), de la
/// forme `{stem}_{8 caractères}.{ext}`, **présent** dans `<inbox>/failed/`. Avec
/// `hash8`, le suffixe est exactement celui de l'empreinte. Rend le nom.
fn assert_moved_to(app: &TestApp, entry: &Value, file_name: &str, hash8: Option<&str>) -> String {
    let moved = entry["details"]["movedTo"]
        .as_str()
        .unwrap_or_else(|| panic!("details.movedTo absent : {entry}"))
        .to_string();
    assert!(!moved.contains('/'), "movedTo sans chemin : {moved}");
    let p = Path::new(file_name);
    let stem = p.file_stem().unwrap().to_str().unwrap();
    let ext = p.extension().unwrap().to_str().unwrap();
    let suffix = moved
        .strip_prefix(&format!("{stem}_"))
        .and_then(|s| s.strip_suffix(&format!(".{ext}")))
        .unwrap_or_else(|| panic!("movedTo hors de la forme {stem}_XXXXXXXX.{ext} : {moved}"));
    assert_eq!(suffix.len(), 8, "suffixe de 8 caractères : {moved}");
    if let Some(h) = hash8 {
        assert_eq!(suffix, h, "suffixe = 8 caractères de l'empreinte : {moved}");
    }
    assert!(
        app.inbox.join("failed").join(&moved).is_file(),
        "{moved} absent de failed/"
    );
    assert!(
        !app.inbox.join(file_name).exists(),
        "{file_name} est resté dans le dossier"
    );
    moved
}

/// Attend qu'une autre connexion de la base du test exécute une requête qui
/// porte `debut` — c'est-à-dire, dans les montages de course ci-dessous,
/// qu'elle soit bloquée sur le verrou de ligne tenu par le test. Délègue à la
/// sonde partagée `kesh_db::test_fixtures::attendre_une_requete_en_cours`
/// (#1580). Deux écarts avec la copie qu'elle remplace, sans effet ici : le
/// motif est cherché **dans** le texte (non plus en tête), ce qu'aucune autre
/// requête de la base du test ne porte ; l'attente panique au bout de **dix**
/// secondes, non trente — les trente secondes datent de l'écriture de la copie
/// (Story 34-9), sans besoin constaté depuis (`git log -L`).
async fn attendre_requete_bloquee(pool: &MySqlPool, debut: &str) {
    kesh_db::test_fixtures::attendre_une_requete_en_cours(pool, &[debut], || false).await;
}

/// Lance un import dans une tâche à part (le test garde la main pour libérer un
/// verrou pendant que l'import l'attend) ; rend la poignée du rapport.
fn spawn_import(app: &TestApp, jwt: &str) -> tokio::task::JoinHandle<Value> {
    let client = app.client.clone();
    let url = app.url("/api/v1/inbox-import");
    let jwt = jwt.to_string();
    tokio::spawn(async move {
        let resp = client.post(url).bearer_auth(jwt).send().await.unwrap();
        assert_eq!(resp.status(), 200);
        resp.json().await.unwrap()
    })
}

/// Les trois champs du document existant d'un doublon (AC-1).
fn assert_existing(entry: &Value, id: i64, status: &str, invoice: Option<i64>) {
    assert_eq!(entry["errorCode"], "DUPLICATE", "{entry}");
    let d = &entry["details"];
    assert_eq!(d["existingDocumentId"].as_i64(), Some(id), "{entry}");
    assert_eq!(d["existingStatus"], status, "{entry}");
    // La clé est présente, à `null` quand le document n'a pas de facture.
    assert_eq!(
        d.get("supplierInvoiceId"),
        Some(&invoice.map(Value::from).unwrap_or(Value::Null)),
        "{entry}"
    );
}

/// AC-1, AC-3 (site `to_complete`) — un doublon d'un document en attente dit
/// lequel, et où le fichier a été rangé. Le rapport porte aussi `skipped: []` et
/// `truncatedAt: null` (AC-2-bis).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn duplicate_names_the_pending_document(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = blank_png();
    std::fs::write(app.inbox.join("a.png"), &png).unwrap();
    let b1 = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&b1, "a.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();

    std::fs::write(app.inbox.join("b.png"), &png).unwrap();
    let b2 = run_import(&app, &ctx.jwt).await;
    let entry = failed_entry(&b2, "b.png");
    assert_existing(entry, id, "to_complete", None);
    assert_moved_to(&app, entry, "b.png", Some(&sha256_hex(&png)[..8]));
    assert_eq!(b2["skipped"], json!([]), "{b2}");
    assert!(b2["truncatedAt"].is_null(), "{b2}");
    assert!(
        b2.get("truncatedAt").is_some(),
        "la clé est toujours là : {b2}"
    );
}

/// AC-1, AC-3 (site `completed`) — un doublon d'un document transformé en
/// facture donne l'identifiant de la facture (tue M1 et M2).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn duplicate_names_the_invoice_of_a_completed_document(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = blank_png();
    std::fs::write(app.inbox.join("c.png"), &png).unwrap();
    let b1 = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&b1, "c.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    let (status, invoice) = post_complete(
        &app,
        &ctx.jwt,
        id,
        &complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(1),
            dec!(42.00),
            dec!(0),
        ),
    )
    .await;
    assert_eq!(status, 200, "{invoice}");
    let invoice_id = invoice["id"].as_i64().unwrap();

    std::fs::write(app.inbox.join("c-bis.png"), &png).unwrap();
    let b2 = run_import(&app, &ctx.jwt).await;
    let entry = failed_entry(&b2, "c-bis.png");
    assert_existing(entry, id, "completed", Some(invoice_id));
    assert_moved_to(&app, entry, "c-bis.png", Some(&sha256_hex(&png)[..8]));
}

/// Story 120-7c (revue P2, M1) — redéposer l'original d'un document **non
/// écarté** dont la copie archivée est altérée ou absente reste un doublon, sans
/// réparation ; mais le rapport dit de garder le fichier : c'est peut-être la
/// seule copie saine. Témoin : copie intacte, rien à garder.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn duplicate_of_a_damaged_document_says_to_keep_the_file(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = qr_invoice_png(dec!(50.00), "Doublon SA");
    std::fs::write(app.inbox.join("d.png"), &png).unwrap();
    let report = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&report, "d.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    let archive = app.documents.join(format!("{}.png", sha256_hex(&png)));
    assert!(archive.is_file(), "montage : archivé");

    for (nom, etat) in [
        ("intacte.png", "intacte"),
        ("alteree.png", "altérée"),
        ("absente.png", "absente"),
    ] {
        match etat {
            "altérée" => std::fs::write(&archive, b"OCTETS ALTERES").unwrap(),
            "absente" => std::fs::remove_file(&archive).unwrap(),
            _ => {}
        }
        std::fs::write(app.inbox.join(nom), &png).unwrap();
        let report = run_import(&app, &ctx.jwt).await;
        let entry = failed_entry(&report, nom);
        assert_existing(entry, id, "to_complete", None);
        assert_moved_to(&app, entry, nom, Some(&sha256_hex(&png)[..8]));
        let garder = entry["details"].get("keepFile") == Some(&json!(true));
        assert_eq!(garder, etat != "intacte", "copie {etat} : {report}");
    }
    assert!(!archive.exists(), "aucune réparation d'office");
}

/// AC-1, AC-3 (course au site de la réactivation manquée, tue M7) — la ligne est
/// `discarded` quand l'import la lit, mais une transaction concurrente la tient
/// verrouillée et la repasse `to_complete` : la réactivation de l'import attend,
/// puis ne change rien. Le doublon rend l'état **relu** après la course
/// (`to_complete`), jamais le `discarded` lu avant. Montage sans crochet de
/// production : le verrou de ligne du test, libéré une fois l'`UPDATE` de
/// l'import en attente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn duplicate_after_a_missed_reactivation_reports_the_reread_state(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = blank_png();
    std::fs::write(app.inbox.join("r.png"), &png).unwrap();
    let b1 = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&b1, "r.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    sqlx::query("UPDATE imported_supplier_invoices SET status = 'discarded' WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    let mut concurrente = pool.begin().await.unwrap();
    sqlx::query("UPDATE imported_supplier_invoices SET status = 'to_complete' WHERE id = ?")
        .bind(id)
        .execute(&mut *concurrente)
        .await
        .unwrap();
    std::fs::write(app.inbox.join("r-bis.png"), &png).unwrap();
    let import = spawn_import(&app, &ctx.jwt);
    attendre_requete_bloquee(&pool, "UPDATE imported_supplier_invoices").await;
    concurrente.commit().await.unwrap();
    let report = import.await.unwrap();

    let entry = failed_entry(&report, "r-bis.png");
    assert_existing(entry, id, "to_complete", None);
    assert_moved_to(&app, entry, "r-bis.png", Some(&sha256_hex(&png)[..8]));
    // Aucune réactivation tracée : la course l'a emporté.
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'imported_supplier_invoice' \
         AND entity_id = ? AND action = 'imported_supplier_invoice.reactivated'",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0, "{report}");
}

/// AC-1, AC-3 (course sur `UNIQUE (company_id, file_hash)`) — une transaction
/// concurrente insère le même contenu sans valider : l'import ne la voit pas à
/// sa recherche, puis son `INSERT` attend et échoue en doublon une fois la
/// transaction validée. Le document est relu par son empreinte après le
/// `rollback`. Montage sans crochet de production.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn duplicate_on_the_unique_race_names_the_winning_document(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = blank_png();
    let hash = sha256_hex(&png);
    let mut concurrente = pool.begin().await.unwrap();
    let gagnante = imported_supplier_invoices::create_in_tx(
        &mut concurrente,
        &NewImportedSupplierInvoice {
            company_id: ctx.seeded.company_id,
            file_hash: hash.clone(),
            storage_path: format!("{hash}.png"),
            original_filename: "autre-session.png".into(),
            mime_type: "image/png".into(),
            byte_size: png.len() as i64,
            creditor_iban: None,
            is_qr_iban: None,
            creditor_address_type: None,
            creditor_name: None,
            creditor_line1: None,
            creditor_line2: None,
            creditor_postal_code: None,
            creditor_town: None,
            creditor_country: None,
            reference_type: None,
            reference_value: None,
            amount: None,
            currency: None,
            unstructured_message: None,
            billing_information: None,
        },
    )
    .await
    .unwrap();

    std::fs::write(app.inbox.join("u.png"), &png).unwrap();
    let import = spawn_import(&app, &ctx.jwt);
    attendre_requete_bloquee(&pool, "INSERT INTO imported_supplier_invoices").await;
    concurrente.commit().await.unwrap();
    let report = import.await.unwrap();

    let entry = failed_entry(&report, "u.png");
    assert_existing(entry, gagnante.id, "to_complete", None);
    assert_moved_to(&app, entry, "u.png", Some(&hash[..8]));
}

/// AC-2-bis, AC-3 (#974) — un fichier en cours d'écriture pendant le délai de
/// stabilité est **non traité** : `skipped[]` le nomme avec le motif `UNSTABLE`,
/// `warnings[]` garde son message (compatibilité), le fichier reste en place.
/// Montage sans crochet : un fil y ajoute un octet chaque milliseconde pendant
/// l'import, si bien que sa taille change entre les deux lectures (25 ms).
///
/// Revue de code P1 (E-4 ≈ B-4) : le fil est arrêté par un garde, même si
/// l'import panique ; et, sur un poste assez chargé pour que le fil manque toute
/// la fenêtre de 25 ms, le fichier paraîtrait stable et serait importé — l'essai
/// est alors repris avec un fichier neuf, cinq fois au plus. Un rapport qui
/// nomme le fichier instable est toujours asserté en entier : aucun passage à
/// vide (le test échoue si aucun essai n'exerce l'instabilité).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn unstable_file_is_skipped_with_its_reason(pool: MySqlPool) {
    use std::io::Write;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Fil qui écrit dans le fichier tant qu'il vit ; arrêté et rejoint à sa
    /// destruction, panique comprise.
    struct Ecrivain {
        stop: Arc<AtomicBool>,
        fil: Option<std::thread::JoinHandle<()>>,
    }
    impl Ecrivain {
        fn demarrer(path: PathBuf) -> Self {
            let stop = Arc::new(AtomicBool::new(false));
            let arret = stop.clone();
            let fil = std::thread::spawn(move || {
                while !arret.load(Ordering::Relaxed) {
                    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&path) {
                        let _ = f.write_all(b"x");
                    }
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            });
            Self {
                stop,
                fil: Some(fil),
            }
        }
    }
    impl Drop for Ecrivain {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(fil) = self.fil.take() {
                let _ = fil.join();
            }
        }
    }

    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    for essai in 0..5u64 {
        let name = format!("en-cours-{essai}.png");
        let path = app.inbox.join(&name);
        // Contenu distinct à chaque essai : un essai importé ne fait pas du
        // suivant un doublon.
        std::fs::write(&path, noise_png(64, 100 + essai)).unwrap();
        let report = {
            let _ecrivain = Ecrivain::demarrer(path.clone());
            run_import(&app, &ctx.jwt).await
        };
        if report["skipped"].as_array().unwrap().is_empty() {
            eprintln!("essai {essai} : le fil n'a pas écrit dans la fenêtre — {report}");
            continue;
        }
        assert_eq!(
            report["skipped"],
            json!([{ "fileName": name, "reason": "UNSTABLE" }]),
            "{report}"
        );
        let warnings = report["warnings"].as_array().unwrap();
        assert_eq!(warnings.len(), 1, "{report}");
        assert!(warnings[0].as_str().unwrap().contains(&name), "{report}");
        assert!(
            report["accepted"].as_array().unwrap().is_empty(),
            "{report}"
        );
        assert!(report["failed"].as_array().unwrap().is_empty(), "{report}");
        assert!(path.exists(), "le fichier instable reste dans le dossier");
        return;
    }
    panic!("aucun des cinq essais n'a exercé l'instabilité");
}

/// AC-2-bis, AC-3 (#974) — la limite par import atteinte se dit par
/// `truncatedAt` (la limite), et `warnings[]` garde son message.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn truncation_reports_the_limit(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app_with(pool.clone(), 25 * 1024 * 1024, |c| {
        c.inbox_max_files_per_run = 1;
    })
    .await;
    std::fs::write(app.inbox.join("un.png"), blank_png()).unwrap();
    std::fs::write(app.inbox.join("deux.png"), noise_png(64, 7)).unwrap();
    let report = run_import(&app, &ctx.jwt).await;
    assert_eq!(report["truncatedAt"].as_u64(), Some(1), "{report}");
    assert_eq!(report["accepted"].as_array().unwrap().len(), 1, "{report}");
    assert_eq!(report["skipped"], json!([]), "{report}");
    let warnings = report["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{report}");
    assert!(warnings[0].as_str().unwrap().contains('1'), "{report}");
    assert_eq!(
        inbox_files(&app).len(),
        1,
        "un fichier reste pour le prochain import"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_already_running_returns_409(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;

    // On tient le verrou de run sur une connexion dédiée (même clé namespacée DB).
    let mut held = pool.acquire().await.unwrap();
    let db: Option<String> = sqlx::query_scalar("SELECT DATABASE()")
        .fetch_one(&mut *held)
        .await
        .unwrap();
    let key = format!("kesh_inbox_import:{}", db.unwrap_or_default());
    let got: Option<i64> = sqlx::query_scalar("SELECT GET_LOCK(?, 0)")
        .bind(&key)
        .fetch_one(&mut *held)
        .await
        .unwrap();
    assert_eq!(got, Some(1));

    let resp = app
        .client
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "INBOX_IMPORT_ALREADY_RUNNING");

    let _: Option<i64> = sqlx::query_scalar("SELECT RELEASE_LOCK(?)")
        .bind(&key)
        .fetch_one(&mut *held)
        .await
        .unwrap();
}

// ============================================================
// B. Complétion atomique (DC6)
// ============================================================

fn complete_body(
    supplier_id: i64,
    expense_account_id: i64,
    qty: Decimal,
    unit: Decimal,
    vat: Decimal,
) -> Value {
    // Story 48-12a (#975) : un numéro du fournisseur par corps — la règle anti-doublon
    // refuse le même numéro du même fournisseur dans la même année.
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(100);
    let numero = format!(
        "FF-2026-{}",
        N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    json!({
        "contactId": supplier_id,
        "invoiceDate": "2026-06-15",
        "supplierInvoiceNumber": numero,
        "dueDate": "2026-07-15",
        "lines": [{
            "description": "Prestation",
            "quantity": qty,
            "unitPrice": unit,
            "vatRate": vat,
            "expenseAccountId": expense_account_id,
        }]
    })
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_creates_invoice_and_marks_completed(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let staging_id = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "Robert SA",
        "x.png",
    )
    .await;

    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{staging_id}/complete"
        )))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(1),
            dec!(100.00),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let body: Value = resp.json().await.unwrap();
    assert_eq!(status, 200, "completion body: {body}");
    // Story v017-4a (#849, AC-7) : la complétion crée un BROUILLON, sans
    // écriture d'achat.
    assert_eq!(body["status"], "draft");
    assert_eq!(body.get("purchaseJournalEntryId"), Some(&Value::Null));
    assert_eq!(body["totalAmount"], "100.0000");
    assert_eq!(body["creditorIban"], "CH9300762011623852957");

    assert_eq!(staging_status(&pool, staging_id).await, "completed");
    assert_eq!(
        supplier_invoice_count(&pool, ctx.seeded.company_id).await,
        1
    );

    // Story 25-1b (AC 3) — la transition de la PIÈCE porte sa propre trace.
    // ⚠️ Son absence était une ASYMÉTRIE : le cycle de vie disait
    // `created → discarded` quand une pièce est rejetée, et `created → rien`
    // quand elle aboutit. Deux traces s'écrivent ici, dans la même transaction :
    // celle de la facture créée et celle de la pièce.
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit_log WHERE entity_type = 'imported_supplier_invoice' \
         AND entity_id = ? ORDER BY id",
    )
    .bind(staging_id)
    .fetch_all(&pool)
    .await
    .expect("lecture des actions");
    assert_eq!(
        actions,
        vec!["imported_supplier_invoice.completed".to_string()],
        "la pièce a été semée directement en base, d'où l'absence de `.created`"
    );

    // La facture fournisseur créée est tracée de son côté — la trace de la
    // pièce ne la remplace pas, elle la complète.
    let invoice_traces: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'supplier_invoice.created'",
    )
    .fetch_one(&pool)
    .await
    .expect("comptage");
    assert_eq!(invoice_traces, 1, "les deux traces coexistent");
}

/// ⚠️ *Story v017-4a (#849, AC-6, AC-7) — le nom date d'avant la 0.17.0* : la
/// complétion créait la facture **et** son écriture, et refusait une date hors
/// de tout exercice ouvert (`400`, document resté à traiter). Depuis, elle crée
/// un **brouillon**, accepté hors exercice ; c'est sa **validation** qui rend
/// `400 FISCAL_YEAR_INVALID` et n'écrit rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_closed_fiscal_year_keeps_to_complete(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let staging_id = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "Robert SA",
        "x.png",
    )
    .await;

    // Date hors de tout exercice ouvert (le seed couvre 2020-2030).
    // Story 85-7a (#396 a) : le taux se contrôle à la date de la pièce ; le
    // taux 0 de 2015 est déclaré (le semis ne pose que ceux de 2024).
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to) \
         VALUES (?, 'custom', 'test-custom', 0, '2010-01-01', NULL)",
    )
    .bind(ctx.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let mut body = complete_body(
        ctx.supplier_id,
        ctx.seeded.accounts["4000"],
        dec!(1),
        dec!(100.00),
        dec!(0),
    );
    body["invoiceDate"] = json!("2015-01-01");

    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{staging_id}/complete"
        )))
        .bearer_auth(&ctx.jwt)
        .json(&body)
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        200,
        "un brouillon s'enregistre hors exercice"
    );
    let brouillon: Value = resp.json().await.unwrap();
    assert_eq!(brouillon["status"], "draft");
    assert_eq!(staging_status(&pool, staging_id).await, "completed");
    assert_eq!(
        supplier_invoice_count(&pool, ctx.seeded.company_id).await,
        1
    );
    // La validation, elle, exige l'exercice — et n'écrit rien.
    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/supplier-invoices/{}/validate",
            brouillon["id"]
        )))
        .bearer_auth(&ctx.jwt)
        .json(&json!({ "version": brouillon["version"] }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let e: Value = resp.json().await.unwrap();
    assert_eq!(e["error"]["code"], "FISCAL_YEAR_INVALID", "{e}");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
        .bind(ctx.seeded.company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "aucune écriture");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_amount_mismatch_and_sub_centime_blocked(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;

    // (a) Montant simple non concordant.
    let s1 = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "A",
        "x.png",
    )
    .await;
    let r1 = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{s1}/complete")))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(1),
            dec!(99.00),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 400);
    let b1: Value = r1.json().await.unwrap();
    assert_eq!(b1["error"]["code"], "AMOUNT_MISMATCH");

    // (b) Sous-centime : 3 × 33.3333 = 99.9999 ≠ 100.00 (égalité EXACTE, F-OPUS-2).
    let s2 = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "B",
        "y.png",
    )
    .await;
    let r2 = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{s2}/complete")))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(3),
            dec!(33.3333),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 400);
    let b2: Value = r2.json().await.unwrap();
    // Story v017-3b (#687, AC-6) : la garde de ligne passe AVANT `AMOUNT_MISMATCH`
    // — la ligne sous le centime est nommée, non l'écart au QR. Tue M5.
    assert_eq!(b2["error"]["code"], "SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES");
    assert_eq!(b2["error"]["details"]["line"], 1);
    assert_eq!(b2["error"]["details"]["lineTotal"], "99.9999");
    assert_eq!(staging_status(&pool, s2).await, "to_complete");

    // (c) Story v017-3b (AC-6, validation P2, R2) — la complétion passe par la
    // MÊME passe de forme que la saisie : une quantité négative (produit négatif
    // et sous le centime) y reçoit le refus de positivité, comme
    // `POST /supplier-invoices`. Tue M13. Story 111-1 : le plancher est en tête
    // de route, donc 400 `VALIDATION_ERROR` qui nomme la ligne (non plus 409).
    let s3 = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "C",
        "z.png",
    )
    .await;
    let r3 = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{s3}/complete")))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(-1),
            dec!(33.3333),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r3.status(), 400);
    let b3: Value = r3.json().await.unwrap();
    assert_eq!(b3["error"]["code"], "VALIDATION_ERROR");
    assert_eq!(
        b3["error"]["message"],
        "Ligne 1 : la quantité doit être strictement positive"
    );
    assert_eq!(staging_status(&pool, s3).await, "to_complete");
    assert_eq!(
        supplier_invoice_count(&pool, ctx.seeded.company_id).await,
        0
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_currency_eur_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let staging_id = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "EUR",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "Euro SA",
        "x.png",
    )
    .await;

    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{staging_id}/complete"
        )))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(1),
            dec!(100.00),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "CURRENCY_NOT_SUPPORTED");
    // Story 30-2c (AC23) : le message dit l'autre issue — la facture sans
    // document, puis le document joint.
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("créez la facture sans document puis joignez-le"),
        "{body}"
    );
    assert_eq!(staging_status(&pool, staging_id).await, "to_complete");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_iban_reference_consistency(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;

    // QR-IBAN sans QRR → rejet.
    let s1 = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        true,
        "NON",
        None,
        Some(dec!(100.00)),
        "A",
        "x.png",
    )
    .await;
    let r1 = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{s1}/complete")))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(1),
            dec!(100.00),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 400);
    assert_eq!(
        r1.json::<Value>().await.unwrap()["error"]["code"],
        "IBAN_REFERENCE_MISMATCH"
    );

    // IBAN normal + QRR → rejet inverse.
    let s2 = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "QRR",
        Some("210000000003139471430009017"),
        Some(dec!(100.00)),
        "B",
        "y.png",
    )
    .await;
    let r2 = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{s2}/complete")))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(1),
            dec!(100.00),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 400);
    assert_eq!(
        r2.json::<Value>().await.unwrap()["error"]["code"],
        "IBAN_REFERENCE_MISMATCH"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_not_pending_returns_409(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let staging_id = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "A",
        "x.png",
    )
    .await;
    sqlx::query("UPDATE imported_supplier_invoices SET status='discarded' WHERE id=?")
        .bind(staging_id)
        .execute(&pool)
        .await
        .unwrap();

    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{staging_id}/complete"
        )))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(1),
            dec!(100.00),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "IMPORT_NOT_PENDING_COMPLETION");
    assert_eq!(body["error"]["details"]["currentStatus"], "discarded");

    // Id inexistant → 404 IMPORTED_INVOICE_NOT_FOUND (code distinct du download,
    // code-review 12-5c EC1/BH2/AA4).
    let r404 = app
        .client
        .post(app.url("/api/v1/imported-supplier-invoices/999999/complete"))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(1),
            dec!(100.00),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(r404.status(), 404);
    assert_eq!(
        r404.json::<Value>().await.unwrap()["error"]["code"],
        "IMPORTED_INVOICE_NOT_FOUND"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn discard_marks_discarded(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let staging_id = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        None,
        "A",
        "x.png",
    )
    .await;

    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{staging_id}/discard"
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204);
    assert_eq!(staging_status(&pool, staging_id).await, "discarded");

    // Story 25-1b (AC 3, 10) — le rejet laisse une trace, et l'IBAN n'y figure
    // JAMAIS : seule sa présence est journalisée (convention du dépôt).
    let row: (String, Option<Vec<u8>>) = sqlx::query_as(
        "SELECT action, details_json FROM audit_log          WHERE entity_type = 'imported_supplier_invoice' AND entity_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(staging_id)
    .fetch_one(&pool)
    .await
    .expect("une trace de rejet");
    assert_eq!(row.0, "imported_supplier_invoice.discarded");
    let details: serde_json::Value =
        serde_json::from_slice(&row.1.expect("détails présents")).expect("json valide");
    assert!(
        details.get("iban_present").is_some(),
        "la présence de l'IBAN est journalisée"
    );
    assert!(
        details.get("creditor_iban").is_none(),
        "⛔ l'IBAN lui-même ne doit JAMAIS figurer dans la piste"
    );
    // Le détail nomme la pièce : une trace qui ne dit pas ce qui a été rejeté
    // ne répond à personne.
    assert!(details.get("original_filename").is_some());
}

// ============================================================
// C. Liste (validation status D1) + download
// ============================================================

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn list_validates_status_d1(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        None,
        "A",
        "x.png",
    )
    .await;

    // Status invalide → 400.
    let r1 = app
        .client
        .get(app.url("/api/v1/imported-supplier-invoices?status=invalid"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 400);
    // Sans status → 400.
    let r2 = app
        .client
        .get(app.url("/api/v1/imported-supplier-invoices"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 400);
    // Status valide → 200 + liste scopée.
    let r3 = app
        .client
        .get(app.url("/api/v1/imported-supplier-invoices?status=to_complete"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(r3.status(), 200);
    assert_eq!(
        r3.json::<Value>().await.unwrap().as_array().unwrap().len(),
        1
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn download_source_document_404_410_and_idor(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;

    // (a) Justificatif présent → 200 + Content-Disposition.
    let bytes = qr_invoice_png(dec!(10.00), "A");
    std::fs::write(app.documents.join("present.png"), &bytes).unwrap();
    let ok_id = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        None,
        "A",
        "present.png",
    )
    .await;
    poser_l_empreinte_reelle(&app, &pool, ok_id, "present.png").await;
    let r_ok = app
        .client
        .get(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{ok_id}/source-document"
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(r_ok.status(), 200);
    assert!(
        r_ok.headers()
            .get("content-disposition")
            .unwrap()
            .to_str()
            .unwrap()
            .contains("attachment")
    );

    // (b) Métadonnée présente mais fichier disque absent → 410 Gone.
    let gone_id = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        None,
        "A",
        "missing.png",
    )
    .await;
    let r_gone = app
        .client
        .get(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{gone_id}/source-document"
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(r_gone.status(), 410);

    // (c) Row inexistante → 404.
    let r_404 = app
        .client
        .get(app.url("/api/v1/imported-supplier-invoices/999999/source-document"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(r_404.status(), 404);

    // (d) Anti-IDOR : un user d'une autre company ne voit pas le justificatif.
    let other_jwt = other_company_jwt(&pool).await;
    let r_idor = app
        .client
        .get(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{ok_id}/source-document"
        )))
        .bearer_auth(&other_jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(r_idor.status(), 404);
}

/// Pose sur la ligne l'empreinte réelle du fichier archivé : `seed_staging` en
/// écrit une factice, sous laquelle un fichier intact passerait déjà pour altéré.
async fn poser_l_empreinte_reelle(app: &TestApp, pool: &MySqlPool, id: i64, file: &str) {
    let octets = std::fs::read(app.documents.join(file)).unwrap();
    sqlx::query("UPDATE imported_supplier_invoices SET file_hash = ? WHERE id = ?")
        .bind(sha256_hex(&octets))
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
}

/// Story 41-1 (#235, AC3, AC4, M2, M3) — les **deux** routes du document
/// fournisseur (document à traiter et facture) portent
/// `X-Content-Type-Options: nosniff`. Story 120-7c (#2283) — intact, le document
/// est rendu octet pour octet ; **altéré** sur disque, il n'est servi par
/// aucune des deux : `410 SOURCE_DOCUMENT_GONE`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn source_document_nosniff_et_fichier_altere_refuse_sur_les_deux_routes(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;

    // (a) Document à traiter : 200 + nosniff.
    std::fs::write(
        app.documents.join("a-traiter.png"),
        qr_invoice_png(dec!(10.00), "A"),
    )
    .unwrap();
    let staged = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        None,
        "A",
        "a-traiter.png",
    )
    .await;
    poser_l_empreinte_reelle(&app, &pool, staged, "a-traiter.png").await;
    let r = app
        .client
        .get(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{staged}/source-document"
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(
        r.headers().get("x-content-type-options").unwrap(),
        "nosniff",
        "le document à traiter porte nosniff"
    );
    assert_eq!(
        r.bytes().await.unwrap().as_ref(),
        std::fs::read(app.documents.join("a-traiter.png")).unwrap()
    );

    // (b) Document d'une facture, rattaché : 200 + nosniff.
    let inv = invoice_without_document(&app, &ctx).await;
    let inv_id = inv["id"].as_i64().unwrap();
    let doc = staged_document(&app, &pool, &ctx, "joint.png").await;
    let (s, b) = post_attach(&app, &ctx.jwt, inv_id, doc).await;
    assert_eq!(s, 200, "{b}");
    let r2 = app
        .client
        .get(app.url(&format!(
            "/api/v1/supplier-invoices/{inv_id}/source-document"
        )))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(r2.status(), 200);
    assert_eq!(
        r2.headers().get("x-content-type-options").unwrap(),
        "nosniff",
        "le document de la facture porte nosniff"
    );
    assert_eq!(
        r2.bytes().await.unwrap().as_ref(),
        std::fs::read(app.documents.join("joint.png")).unwrap()
    );

    // (c) Fichiers altérés sur disque : aucune des deux routes ne les sert.
    for (fichier, route) in [
        (
            "a-traiter.png",
            format!("/api/v1/imported-supplier-invoices/{staged}/source-document"),
        ),
        (
            "joint.png",
            format!("/api/v1/supplier-invoices/{inv_id}/source-document"),
        ),
    ] {
        std::fs::write(
            app.documents.join(fichier),
            b"OCTETS ALTERES, PLUS LE DOCUMENT",
        )
        .unwrap();
        let (statut, corps) = get_json(&app, &ctx.jwt, &route).await;
        assert_eq!(statut, 410, "{route} sert un document altéré");
        assert_eq!(corps["error"]["code"], "SOURCE_DOCUMENT_GONE", "{corps}");
    }
}

// ============================================================
// Story 15-5d (#429) — la garde À L'USAGE à la complétion
// ============================================================

/// La complétion d'une facture importée crée la facture fournisseur par le
/// même chemin que la saisie (`supplier_invoices::create_in_tx`) : un compte
/// créanciers désigné **devenu non imputable** la refuse en 400
/// `ACCOUNT_NOT_POSTABLE` ; rollback total — le staging reste `to_complete`,
/// aucune facture fournisseur n'est créée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_refuses_a_designated_payable_made_non_postable(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let staging_id = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "Robert SA",
        "x.png",
    )
    .await;
    // Le compte créanciers, désigné par `setup`, puis rendu non imputable.
    let payable = ctx.seeded.accounts["2000"];
    sqlx::query("UPDATE accounts SET postable = FALSE WHERE id = ?")
        .bind(payable)
        .execute(&pool)
        .await
        .unwrap();

    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{staging_id}/complete"
        )))
        .bearer_auth(&ctx.jwt)
        .json(&complete_body(
            ctx.supplier_id,
            ctx.seeded.accounts["4000"],
            dec!(1),
            dec!(100.00),
            dec!(0),
        ))
        .send()
        .await
        .unwrap();
    // Story v017-4a (#849) : la complétion crée un brouillon, sans écriture —
    // le compte créanciers n'y est pas encore écrit. C'est la VALIDATION qui le
    // refuse, en nommant le compte, et qui n'écrit rien.
    let status = resp.status();
    let brouillon: Value = resp.json().await.unwrap();
    assert_eq!(status, 200, "{brouillon}");
    assert_eq!(brouillon["status"], "draft");
    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/supplier-invoices/{}/validate",
            brouillon["id"]
        )))
        .bearer_auth(&ctx.jwt)
        .json(&json!({ "version": brouillon["version"] }))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let body: Value = resp.json().await.unwrap();
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["error"]["code"], "ACCOUNT_NOT_POSTABLE", "{body}");
    assert_eq!(
        body["error"]["details"]["rejected"],
        json!([{ "accountId": payable, "accountNumber": "2000" }]),
        "{body}"
    );
    let statut: String = sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
        .bind(brouillon["id"].as_i64().unwrap())
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(statut, "draft", "la validation refusée n'écrit rien");
}

// ============================================================
// C. Story 30-2b (#685) — un seul corps, coordonnées de paiement validées,
//    fournisseurs proposés par IBAN
// ============================================================

/// IBAN suisse ordinaire, synthétique et valide (MOD-97).
const IBAN_CH: &str = "CH9300762011623852957";
/// QR-IBAN synthétique valide (QR-IID 31999).
const QR_IBAN_CH: &str = "CH4431999123000889012";
/// IBAN allemand valide : un IBAN étranger d'un pays de la table reste accepté.
const IBAN_DE: &str = "DE89370400440532013000";
/// QRR valide (somme de contrôle modulo 10 récursive).
const QRR_OK: &str = "210000000003139471430009017";

/// Corps de `POST /supplier-invoices` (ou de la complétion) : `complete_body`
/// complété des champs de paiement donnés.
fn body_with(ctx: &Ctx, extra: Value) -> Value {
    let mut body = complete_body(
        ctx.supplier_id,
        ctx.seeded.accounts["4000"],
        dec!(1),
        dec!(100.00),
        dec!(0),
    );
    for (k, v) in extra.as_object().unwrap() {
        body[k] = v.clone();
    }
    body
}

async fn post_supplier_invoice(app: &TestApp, jwt: &str, body: &Value) -> (u16, Value) {
    let resp = app
        .client
        .post(app.url("/api/v1/supplier-invoices"))
        .bearer_auth(jwt)
        .json(body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap())
}

async fn post_complete(app: &TestApp, jwt: &str, id: i64, body: &Value) -> (u16, Value) {
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{id}/complete")))
        .bearer_auth(jwt)
        .json(body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap())
}

/// AC12-bis — un cas par motif de refus, sur `POST /supplier-invoices` ; aucun
/// ne crée de facture. Tue M-b10 (validation retirée de la conversion commune).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_refuses_each_invalid_payment_detail(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let ref_65 = "R".repeat(65);
    let cases: Vec<(Value, &str, &str)> = vec![
        (
            json!({ "creditorIban": "CH9300762011623852958" }),
            "creditorIban",
            "INVALID_IBAN",
        ),
        (
            json!({ "creditorIban": QR_IBAN_CH }),
            "creditorIban",
            "QR_IBAN_IN_IBAN_FIELD",
        ),
        (
            json!({ "creditorQrIban": IBAN_CH, "paymentReference": QRR_OK }),
            "creditorQrIban",
            "NOT_A_QR_IBAN",
        ),
        (
            json!({ "creditorQrIban": "CH00 PAS UN IBAN", "paymentReference": QRR_OK }),
            "creditorQrIban",
            "INVALID_IBAN",
        ),
        (
            json!({ "creditorIban": IBAN_CH, "creditorQrIban": QR_IBAN_CH, "paymentReference": QRR_OK }),
            "creditorIban",
            "BOTH_IBANS",
        ),
        (
            json!({ "creditorQrIban": QR_IBAN_CH }),
            "paymentReference",
            "QRR_REQUIRED",
        ),
        // Revue P1, E3 : une référence BLANCHE avec un QR-IBAN vaut absente — et non
        // une QRR invalide (tue M-b23 : `reference` lu brut, sans `present()`).
        (
            json!({ "creditorQrIban": QR_IBAN_CH, "paymentReference": " \u{00A0}\u{200B}" }),
            "paymentReference",
            "QRR_REQUIRED",
        ),
        (
            json!({ "creditorQrIban": QR_IBAN_CH, "paymentReference": "210000000003139471430009018" }),
            "paymentReference",
            "INVALID_QRR",
        ),
        (
            json!({ "creditorIban": IBAN_CH, "paymentReference": ref_65 }),
            "paymentReference",
            "REFERENCE_TOO_LONG",
        ),
        // Revue P1, E2 : la limite se compte en CARACTÈRES — 65 « é » (130 octets).
        (
            json!({ "creditorIban": IBAN_CH, "paymentReference": "é".repeat(65) }),
            "paymentReference",
            "REFERENCE_TOO_LONG",
        ),
    ];
    for (extra, field, reason) in cases {
        let (status, body) =
            post_supplier_invoice(&app, &ctx.jwt, &body_with(&ctx, extra.clone())).await;
        assert_eq!(status, 400, "{extra} → {body}");
        assert_eq!(
            body["error"]["code"], "INVALID_PAYMENT_DETAILS",
            "{extra} → {body}"
        );
        assert_eq!(body["error"]["details"]["field"], field, "{extra} → {body}");
        assert_eq!(
            body["error"]["details"]["reason"], reason,
            "{extra} → {body}"
        );
    }
    assert_eq!(
        supplier_invoice_count(&pool, ctx.seeded.company_id).await,
        0,
        "aucun refus ne crée de facture"
    );
}

/// AC12-bis — ce qui reste accepté, et la forme enregistrée : IBAN étranger,
/// blancs Unicode retirés (la même liste qu'au Vitest de `iban.ts`), référence
/// libre et ancienne référence de 27 chiffres avec un IBAN ordinaire, QRR en
/// groupes de cinq avec un QR-IBAN, chaîne vide = absente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_accepts_and_normalizes_payment_details(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;

    // IBAN allemand, saisi en groupes de quatre.
    let (s, b) = post_supplier_invoice(
        &app,
        &ctx.jwt,
        &body_with(
            &ctx,
            json!({ "creditorIban": "DE89 3704 0044 0532 0130 00" }),
        ),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["creditorIban"], IBAN_DE);

    // IBAN suisse truffé des sept blancs de l'ensemble écrit (AC12-bis) :
    // U+0020, U+0009, U+00A0, U+202F, U+0085, U+200B, U+FEFF.
    let blanc = "CH93\u{0020}0076\u{0009}2011\u{00A0}6238\u{202F}5295\u{0085}7\u{200B}\u{FEFF}";
    let (s, b) = post_supplier_invoice(
        &app,
        &ctx.jwt,
        &body_with(
            &ctx,
            json!({ "creditorIban": blanc, "paymentReference": "Facture E2E" }),
        ),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["creditorIban"], IBAN_CH, "blancs retirés");
    assert_eq!(
        b["paymentReference"], "Facture E2E",
        "référence libre gardée"
    );

    // Ancienne référence BVR/ESR (27 chiffres) avec un IBAN ordinaire : acceptée.
    let (s, b) = post_supplier_invoice(
        &app,
        &ctx.jwt,
        &body_with(
            &ctx,
            json!({ "creditorIban": IBAN_CH, "paymentReference": QRR_OK }),
        ),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["paymentReference"], QRR_OK);
    assert!(b["creditorQrIban"].is_null());

    // Référence libre rognée, 64 caractères tout juste.
    let ref_64 = "R".repeat(64);
    let (s, b) = post_supplier_invoice(
        &app,
        &ctx.jwt,
        &body_with(
            &ctx,
            json!({ "creditorIban": IBAN_CH, "paymentReference": format!("  {ref_64}  ") }),
        ),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["paymentReference"], ref_64);

    // Revue P1, E2 : 64 caractères non ASCII (128 octets) sont acceptés — la limite
    // se compte en caractères, comme la colonne `VARCHAR(64)` (tue M-b21 : `.len()`).
    let ref_64_e = "é".repeat(64);
    let (s, b) = post_supplier_invoice(
        &app,
        &ctx.jwt,
        &body_with(
            &ctx,
            json!({ "creditorIban": IBAN_CH, "paymentReference": ref_64_e }),
        ),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["paymentReference"], ref_64_e);

    // Revue P1, B3 : 64 caractères visibles suivis d'un U+200B et précédés d'un
    // U+FEFF (copier-coller d'un PDF) — rognés comme les autres blancs, ni stockés
    // ni comptés (tue M-b22 : rognage `trim()` seul).
    let (s, b) = post_supplier_invoice(
        &app,
        &ctx.jwt,
        &body_with(
            &ctx,
            json!({ "creditorIban": IBAN_CH, "paymentReference": format!("\u{FEFF}{ref_64}\u{200B}") }),
        ),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["paymentReference"], ref_64);

    // QR-IBAN + QRR en groupes de cinq : stockée sans blancs.
    let (s, b) = post_supplier_invoice(
        &app,
        &ctx.jwt,
        &body_with(
            &ctx,
            json!({ "creditorQrIban": "CH44 3199 9123 0008 8901 2", "paymentReference": "21 00000 00003 13947 14300 09017" }),
        ),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["creditorQrIban"], QR_IBAN_CH);
    assert!(b["creditorIban"].is_null());
    assert_eq!(b["paymentReference"], QRR_OK);

    // Chaînes vides ou blanches = absentes.
    let (s, b) = post_supplier_invoice(
        &app,
        &ctx.jwt,
        &body_with(
            &ctx,
            json!({ "creditorIban": "", "creditorQrIban": " \u{00A0}", "paymentReference": "" }),
        ),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert!(b["creditorIban"].is_null(), "{b}");
    assert!(b["creditorQrIban"].is_null(), "{b}");
    assert!(b["paymentReference"].is_null(), "{b}");
}

/// AC12, AC13 — la complétion d'un document sans QR prend IBAN, référence,
/// montant attendu et projet dans le corps, validés et normalisés par la
/// conversion commune ; la réponse est relue par la fonction du GET (ses champs
/// calculés ne sont pas `null`). Tue M-b3 (projet ignoré).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_without_qr_takes_payment_details_and_project_from_body(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let project_id: i64 = sqlx::query(
        "INSERT INTO projects (company_id, parent_id, code, name, archived) VALUES (?, NULL, 'P302B', 'Projet 30-2b', FALSE)",
    )
    .bind(ctx.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    std::fs::write(app.inbox.join("sansqr.png"), blank_png()).unwrap();
    let report = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&report, "sansqr.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();

    // Un IBAN faux est refusé, et le document reste à traiter.
    let (s, b) = post_complete(
        &app,
        &ctx.jwt,
        id,
        &body_with(&ctx, json!({ "creditorIban": "CH9300762011623852958" })),
    )
    .await;
    assert_eq!(s, 400, "{b}");
    assert_eq!(b["error"]["code"], "INVALID_PAYMENT_DETAILS");
    assert_eq!(b["error"]["details"]["reason"], "INVALID_IBAN");
    assert_eq!(staging_status(&pool, id).await, "to_complete");

    let (s, b) = post_complete(
        &app,
        &ctx.jwt,
        id,
        &body_with(
            &ctx,
            json!({
                "creditorIban": "CH93 0076 2011 6238 5295 7",
                "paymentReference": " Facture 4711 ",
                "expectedPaymentAmount": "100.00",
                "projectId": project_id,
            }),
        ),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["creditorIban"], IBAN_CH);
    assert_eq!(b["paymentReference"], "Facture 4711");
    assert_eq!(b["expectedPaymentAmount"], "100.0000");
    assert_eq!(b["projectId"], project_id, "projet honoré à la complétion");
    // Story v017-4a (#849) : la facture créée est un brouillon — la fonction du
    // GET le dit (`cancelBlockedBy`), ce qui prouve la relecture.
    assert_eq!(
        b["cancelBlockedBy"], "SUPPLIER_INVOICE_DRAFT",
        "réponse relue par la fonction du GET : {b}"
    );
    assert_eq!(staging_status(&pool, id).await, "completed");
}

/// AC11 — avec QR, le corps ne porte aucune coordonnée de paiement : `400
/// QR_FIELDS_FROM_DOCUMENT` pour chacun des quatre champs, le document reste à
/// traiter ; une chaîne vide vaut absente, et un client actuel (sans ces
/// champs) reste accepté, les valeurs venant du document. Tue M-b1.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn complete_with_qr_refuses_payment_fields_in_body(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let staging_id = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "Robert SA",
        "x.png",
    )
    .await;
    for extra in [
        json!({ "creditorIban": IBAN_DE }),
        json!({ "creditorQrIban": QR_IBAN_CH }),
        json!({ "paymentReference": "Autre" }),
        json!({ "expectedPaymentAmount": "100.00" }),
    ] {
        let (s, b) =
            post_complete(&app, &ctx.jwt, staging_id, &body_with(&ctx, extra.clone())).await;
        assert_eq!(s, 400, "{extra} → {b}");
        assert_eq!(
            b["error"]["code"], "QR_FIELDS_FROM_DOCUMENT",
            "{extra} → {b}"
        );
        assert_eq!(staging_status(&pool, staging_id).await, "to_complete");
    }

    let (s, b) = post_complete(
        &app,
        &ctx.jwt,
        staging_id,
        &body_with(&ctx, json!({ "creditorIban": "", "paymentReference": " " })),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["creditorIban"], IBAN_CH, "l'IBAN vient du document");
    assert_eq!(b["expectedPaymentAmount"], "100.0000");
}

// --- AC14 : fournisseurs proposés par IBAN ---

async fn make_contact(pool: &MySqlPool, ctx: &Ctx, name: &str) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: ctx.seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: name.into(),
            first_name: None,
            last_name: None,
            is_client: false,
            is_supplier: true,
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
    .expect("create contact")
    .id
}

/// Une facture fournisseur du contact, à la date donnée, portant `IBAN_CH`
/// (forme normalisée : la validation l'exige), réécrite ensuite en SQL brut si
/// `stored` est donné (une facture antérieure à la validation peut porter des
/// espaces).
async fn invoice_with_iban(
    app: &TestApp,
    pool: &MySqlPool,
    ctx: &Ctx,
    contact_id: i64,
    date: &str,
    stored: Option<(&str, &str)>,
) -> i64 {
    let mut body = body_with(ctx, json!({ "creditorIban": IBAN_CH, "invoiceDate": date }));
    body["contactId"] = json!(contact_id);
    let (s, b) = post_supplier_invoice(app, &ctx.jwt, &body).await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    // Story v017-4a (#849) : la saisie crée un brouillon ; validée ici, comme la
    // créait la rc1 (le test annule ensuite l'une d'elles en base).
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/supplier-invoices/{id}/validate")))
        .bearer_auth(&ctx.jwt)
        .json(&json!({ "version": b["version"] }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "validation");
    if let Some((column, value)) = stored {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE supplier_invoices SET creditor_iban = NULL, {column} = ? WHERE id = ?"
        )))
        .bind(value)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    }
    id
}

async fn get_candidates(app: &TestApp, jwt: &str, id: i64) -> (u16, Value) {
    let resp = app
        .client
        .get(app.url(&format!(
            "/api/v1/imported-supplier-invoices/{id}/supplier-candidates"
        )))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap())
}

/// AC14 — `supplier-candidates` : IBAN lu sur le document, comparé normalisé
/// (espaces et insécables en base retrouvés), dans `creditor_iban` comme dans
/// `creditor_qr_iban` ; factures annulées, contacts archivés ou non
/// fournisseurs, autre société exclus ; ordre `MAX(invoice_date) DESC` puis
/// `contacts.id` ; trois au plus ; vide sans QR ; 404 inconnu ou autre société ;
/// l'IBAN ne sort pas dans la réponse. Tue M-b13 côté serveur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn supplier_candidates_by_iban(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    // Document avec QR (IBAN_CH, cf. `seed_staging`).
    let doc = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "Robert SA",
        "x.png",
    )
    .await;

    let a = make_contact(&pool, &ctx, "Alpha espaces").await;
    let g = make_contact(&pool, &ctx, "Gamma récent").await;
    let b = make_contact(&pool, &ctx, "Beta QR").await;
    let h = make_contact(&pool, &ctx, "Hors plafond").await;
    let annulee = make_contact(&pool, &ctx, "Annulée").await;
    let archive = make_contact(&pool, &ctx, "Archivé").await;
    let client = make_contact(&pool, &ctx, "Plus fournisseur").await;
    let ailleurs = make_contact(&pool, &ctx, "Facture ailleurs").await;
    let sans = make_contact(&pool, &ctx, "Autre IBAN").await;

    invoice_with_iban(
        &app,
        &pool,
        &ctx,
        a,
        "2026-05-01",
        Some(("creditor_iban", "ch93 0076\u{00A0}2011\u{202F}6238 5295 7")),
    )
    .await;
    invoice_with_iban(&app, &pool, &ctx, g, "2026-05-01", None).await;
    invoice_with_iban(
        &app,
        &pool,
        &ctx,
        b,
        "2026-04-01",
        Some(("creditor_qr_iban", IBAN_CH)),
    )
    .await;
    invoice_with_iban(&app, &pool, &ctx, h, "2026-02-01", None).await;
    let inv_annulee = invoice_with_iban(&app, &pool, &ctx, annulee, "2026-06-01", None).await;
    sqlx::query("UPDATE supplier_invoices SET status = 'cancelled' WHERE id = ?")
        .bind(inv_annulee)
        .execute(&pool)
        .await
        .unwrap();
    invoice_with_iban(&app, &pool, &ctx, archive, "2026-06-01", None).await;
    sqlx::query("UPDATE contacts SET active = FALSE WHERE id = ?")
        .bind(archive)
        .execute(&pool)
        .await
        .unwrap();
    invoice_with_iban(&app, &pool, &ctx, client, "2026-06-01", None).await;
    sqlx::query("UPDATE contacts SET is_supplier = FALSE, is_client = TRUE WHERE id = ?")
        .bind(client)
        .execute(&pool)
        .await
        .unwrap();
    let inv_ailleurs = invoice_with_iban(&app, &pool, &ctx, ailleurs, "2026-06-01", None).await;
    let other_company = companies::create(
        &pool,
        NewCompany {
            name: "Ailleurs SA".into(),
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
    sqlx::query("UPDATE supplier_invoices SET company_id = ? WHERE id = ?")
        .bind(other_company)
        .bind(inv_ailleurs)
        .execute(&pool)
        .await
        .unwrap();
    // Revue P1, E4 — la portée société côté CONTACT : une facture de la société
    // courante, la plus récente de toutes et au bon IBAN, mais dont le contact
    // appartient à une autre société (état incohérent posé en SQL). Il ne sort pas
    // (tue M-b24 : `contacts.company_id = ?` retiré).
    let contact_ailleurs = make_contact(&pool, &ctx, "Contact ailleurs").await;
    invoice_with_iban(&app, &pool, &ctx, contact_ailleurs, "2026-07-01", None).await;
    sqlx::query("UPDATE contacts SET company_id = ? WHERE id = ?")
        .bind(other_company)
        .bind(contact_ailleurs)
        .execute(&pool)
        .await
        .unwrap();
    let mut autre = body_with(
        &ctx,
        json!({ "creditorIban": IBAN_DE, "invoiceDate": "2026-06-01" }),
    );
    autre["contactId"] = json!(sans);
    assert_eq!(post_supplier_invoice(&app, &ctx.jwt, &autre).await.0, 201);

    let (s, body) = get_candidates(&app, &ctx.jwt, doc).await;
    assert_eq!(s, 200, "{body}");
    let ids: Vec<i64> = body["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![a, g, b], "ordre, filtres et plafond : {body}");
    // 72-6a (AC 8) : le décompte de factures émises n'existe que sur les contacts
    // du carnet ; il est absent des candidats fournisseur.
    for c in body["candidates"].as_array().unwrap() {
        assert!(
            c.get("clientInvoiceCount").is_none(),
            "clientInvoiceCount absent des candidats : {body}"
        );
    }
    assert!(
        !body.to_string().contains("CH93") && !body.to_string().contains("ch93"),
        "l'IBAN ne sort pas dans la réponse : {body}"
    );

    // Document sans QR : liste vide.
    std::fs::write(app.inbox.join("sansqr.png"), blank_png()).unwrap();
    let report = run_import(&app, &ctx.jwt).await;
    let sans_qr = accepted_entry(&report, "sansqr.png")["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    let (s, body) = get_candidates(&app, &ctx.jwt, sans_qr).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(body["candidates"], json!([]));

    // Inconnu, puis autre société : le même 404.
    let (s, body) = get_candidates(&app, &ctx.jwt, doc + 1000).await;
    assert_eq!(s, 404, "{body}");
    assert_eq!(body["error"]["code"], "IMPORTED_INVOICE_NOT_FOUND");
    let other_jwt = other_company_jwt(&pool).await;
    let (s, body) = get_candidates(&app, &other_jwt, doc).await;
    assert_eq!(s, 404, "{body}");
    assert_eq!(body["error"]["code"], "IMPORTED_INVOICE_NOT_FOUND");
}

// ============================================================
// Story 30-2c (#685) — joindre un document après coup, le détacher,
// le consulter depuis la facture et l'écriture
// ============================================================

/// `POST /supplier-invoices/{id}/source-document` (AC19).
async fn post_attach(app: &TestApp, jwt: &str, invoice: i64, doc: i64) -> (u16, Value) {
    let resp = app
        .client
        .post(app.url(&format!(
            "/api/v1/supplier-invoices/{invoice}/source-document"
        )))
        .bearer_auth(jwt)
        .json(&json!({ "importedSupplierInvoiceId": doc }))
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

/// `DELETE /supplier-invoices/{id}/source-document` (AC24).
async fn delete_attach(app: &TestApp, jwt: &str, invoice: i64) -> (u16, Value) {
    let resp = app
        .client
        .delete(app.url(&format!(
            "/api/v1/supplier-invoices/{invoice}/source-document"
        )))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

async fn get_json(app: &TestApp, jwt: &str, path: &str) -> (u16, Value) {
    let resp = app
        .client
        .get(app.url(path))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

/// Statut HTTP de la lecture du document d'une facture (AC22).
async fn invoice_document_status(app: &TestApp, jwt: &str, invoice: i64) -> u16 {
    app.client
        .get(app.url(&format!(
            "/api/v1/supplier-invoices/{invoice}/source-document"
        )))
        .bearer_auth(jwt)
        .send()
        .await
        .unwrap()
        .status()
        .as_u16()
}

/// Un document à traiter dont le fichier existe sous `KESH_DOCUMENTS_DIR`, avec
/// son empreinte réelle (Story 120-7c : sans elle, il passerait pour altéré). Le
/// nom du fichier suit les octets de l'image : l'empreinte est unique par
/// société, et deux documents d'un même test se heurteraient.
async fn staged_document(app: &TestApp, pool: &MySqlPool, ctx: &Ctx, file: &str) -> i64 {
    let mut octets = blank_png();
    octets.extend_from_slice(file.as_bytes());
    std::fs::write(app.documents.join(file), octets).unwrap();
    let id = seed_staging(
        pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "Joint SA",
        file,
    )
    .await;
    poser_l_empreinte_reelle(app, pool, id, file).await;
    id
}

/// Une facture fournisseur validée (`open`), créée par l'API (sans document) —
/// Story v017-4a (#849) : la création rend un brouillon, validé ici. La
/// réponse de la **création** est rendue (son `sourceDocument` est absent).
async fn invoice_without_document(app: &TestApp, ctx: &Ctx) -> Value {
    let (s, b) = post_supplier_invoice(app, &ctx.jwt, &body_with(ctx, json!({}))).await;
    assert_eq!(s, 201, "{b}");
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/supplier-invoices/{}/validate", b["id"])))
        .bearer_auth(&ctx.jwt)
        .json(&json!({ "version": b["version"] }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "validation");
    b
}

/// L'objet `sourceDocument` attendu d'un document semé par `staged_document`.
fn expected_source_document() -> Value {
    json!({ "originalFilename": "facture.png", "mimeType": "image/png", "byteSize": 1234 })
}

/// Les trois champs d'origine (Story 30-2c) d'un `sourceDocument` — la Story
/// v017-4a (#849, C-v017-4-30) en a ajouté trois (`importedSupplierInvoiceId`,
/// `linkOrigin`, `qr`), éprouvés par `supplier_invoice_draft_e2e.rs`.
fn champs_30_2c(source_document: &Value) -> Value {
    json!({
        "originalFilename": source_document["originalFilename"],
        "mimeType": source_document["mimeType"],
        "byteSize": source_document["byteSize"],
    })
}

/// AC18 — `sourceDocument` à trois états : **absent** de la réponse de `POST
/// /supplier-invoices` (non calculé), `null` au GET d'une facture sans document,
/// l'objet dans la réponse de la complétion et au GET d'une facture qui en a un.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn source_document_has_three_states(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;

    let created = invoice_without_document(&app, &ctx).await;
    assert!(
        created.get("sourceDocument").is_none(),
        "création : champ absent (non calculé) : {created}"
    );
    let id = created["id"].as_i64().unwrap();
    let (s, got) = get_json(&app, &ctx.jwt, &format!("/api/v1/supplier-invoices/{id}")).await;
    assert_eq!(s, 200);
    assert_eq!(got["sourceDocument"], Value::Null, "{got}");
    assert!(
        got.get("sourceDocument").is_some(),
        "GET : champ présent, null"
    );

    let doc = staged_document(&app, &pool, &ctx, "complete-302c.png").await;
    let (s, done) = post_complete(&app, &ctx.jwt, doc, &body_with(&ctx, json!({}))).await;
    assert_eq!(s, 200, "{done}");
    assert_eq!(
        champs_30_2c(&done["sourceDocument"]),
        expected_source_document(),
        "{done}"
    );
    assert_eq!(done["sourceDocument"]["linkOrigin"], "completion", "{done}");
    let completed = done["id"].as_i64().unwrap();
    let (_, got) = get_json(
        &app,
        &ctx.jwt,
        &format!("/api/v1/supplier-invoices/{completed}"),
    )
    .await;
    assert_eq!(
        champs_30_2c(&got["sourceDocument"]),
        expected_source_document()
    );
}

/// AC19 — joindre après coup : `200` et la facture relue (`sourceDocument`
/// calculé), audit `imported_supplier_invoice.attached` ; les refus `404` ×2,
/// `409 IMPORT_NOT_PENDING_COMPLETION`, `409 SOURCE_DOCUMENT_ALREADY_ATTACHED`,
/// autre société des deux côtés. Tue M-c1 (traduction de l'unicité retirée :
/// 500 au lieu de 409).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn attach_route_refuses_then_attaches(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let inv = invoice_without_document(&app, &ctx).await["id"]
        .as_i64()
        .unwrap();
    let doc = staged_document(&app, &pool, &ctx, "attach-302c.png").await;

    let (s, b) = post_attach(&app, &ctx.jwt, inv, 999_999).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (404, Some("IMPORTED_INVOICE_NOT_FOUND"))
    );
    let (s, b) = post_attach(&app, &ctx.jwt, 999_999, doc).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (404, Some("NOT_FOUND")),
        "{b}"
    );
    // Autre société : ni notre document, ni notre facture.
    let other_jwt = other_company_jwt(&pool).await;
    let (s, b) = post_attach(&app, &other_jwt, inv, doc).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (404, Some("IMPORTED_INVOICE_NOT_FOUND"))
    );
    assert_eq!(staging_status(&pool, doc).await, "to_complete");

    let (s, b) = post_attach(&app, &ctx.jwt, inv, doc).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["id"], json!(inv));
    assert_eq!(
        champs_30_2c(&b["sourceDocument"]),
        expected_source_document(),
        "{b}"
    );
    assert_eq!(b["sourceDocument"]["linkOrigin"], "attachment", "{b}");
    assert_eq!(b["status"], "open", "la facture ne change pas");
    assert_eq!(staging_status(&pool, doc).await, "completed");
    let details = audit_details(&pool, doc, "imported_supplier_invoice.attached").await;
    assert_eq!(details["supplier_invoice_id"], json!(inv));
    assert_eq!(details["original_filename"], "facture.png");
    assert_eq!(invoice_document_status(&app, &ctx.jwt, inv).await, 200);

    // Le même document une seconde fois : il n'est plus à traiter.
    let inv2 = invoice_without_document(&app, &ctx).await["id"]
        .as_i64()
        .unwrap();
    let (s, b) = post_attach(&app, &ctx.jwt, inv2, doc).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (409, Some("IMPORT_NOT_PENDING_COMPLETION"))
    );
    // Un autre document vers la facture qui en a déjà un.
    let doc2 = staged_document(&app, &pool, &ctx, "attach-302c-2.png").await;
    let (s, b) = post_attach(&app, &ctx.jwt, inv, doc2).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (409, Some("SOURCE_DOCUMENT_ALREADY_ATTACHED")),
        "{b}"
    );
    assert_eq!(staging_status(&pool, doc2).await, "to_complete");
}

/// AC24 — détacher : `200`, `sourceDocument: null`, le document revient « à
/// traiter », la lecture du document de la facture rend `404`, audit
/// `imported_supplier_invoice.detached` ; un second détachement et une autre
/// société : `404 SOURCE_DOCUMENT_NOT_FOUND` ; puis un autre document se joint.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn detach_route_restores_the_document(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let inv = invoice_without_document(&app, &ctx).await["id"]
        .as_i64()
        .unwrap();
    let doc = staged_document(&app, &pool, &ctx, "detach-302c.png").await;
    let (s, _) = post_attach(&app, &ctx.jwt, inv, doc).await;
    assert_eq!(s, 200);

    let other_jwt = other_company_jwt(&pool).await;
    let (s, b) = delete_attach(&app, &other_jwt, inv).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (404, Some("SOURCE_DOCUMENT_NOT_FOUND"))
    );

    let (s, b) = delete_attach(&app, &ctx.jwt, inv).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["sourceDocument"], Value::Null, "{b}");
    assert_eq!(b["status"], "open");
    assert_eq!(staging_status(&pool, doc).await, "to_complete");
    let details = audit_details(&pool, doc, "imported_supplier_invoice.detached").await;
    assert_eq!(details["supplier_invoice_id"], json!(inv));
    assert_eq!(details["original_filename"], "facture.png");
    assert_eq!(invoice_document_status(&app, &ctx.jwt, inv).await, 404);
    let (s, list) = get_json(
        &app,
        &ctx.jwt,
        "/api/v1/imported-supplier-invoices?status=to_complete",
    )
    .await;
    assert_eq!(s, 200);
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == json!(doc)),
        "le document revient dans la liste : {list}"
    );

    let (s, b) = delete_attach(&app, &ctx.jwt, inv).await;
    assert_eq!(
        (s, b["error"]["code"].as_str()),
        (404, Some("SOURCE_DOCUMENT_NOT_FOUND"))
    );

    let doc2 = staged_document(&app, &pool, &ctx, "detach-302c-2.png").await;
    let (s, b) = post_attach(&app, &ctx.jwt, inv, doc2).await;
    assert_eq!(
        s, 200,
        "après détachement, un autre document se joint : {b}"
    );
}

/// AC22 — la lecture du document d'une **facture** est ouverte à tout rôle
/// authentifié (Consultation compris) ; celle d'un document **à traiter**, le
/// rattachement et le détachement restent Comptable+ ; une autre société
/// reçoit `404`. Tue M-c6 (lecture restée Comptable+).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn source_document_read_is_open_to_every_role(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let inv = invoice_without_document(&app, &ctx).await["id"]
        .as_i64()
        .unwrap();
    let doc = staged_document(&app, &pool, &ctx, "role-302c.png").await;
    let (s, _) = post_attach(&app, &ctx.jwt, inv, doc).await;
    assert_eq!(s, 200);
    let pending = staged_document(&app, &pool, &ctx, "role-302c-2.png").await;

    let lecteur = forge_jwt_role(
        ctx.seeded.admin_user_id,
        ctx.seeded.company_id,
        "Consultation",
    );
    assert_eq!(invoice_document_status(&app, &lecteur, inv).await, 200);
    let (s, _) = get_json(
        &app,
        &lecteur,
        &format!("/api/v1/imported-supplier-invoices/{pending}/source-document"),
    )
    .await;
    assert_eq!(s, 403, "un document à traiter reste Comptable+");
    let (s, _) = post_attach(&app, &lecteur, inv, pending).await;
    assert_eq!(s, 403);
    let (s, _) = delete_attach(&app, &lecteur, inv).await;
    assert_eq!(s, 403);

    let other_jwt = other_company_jwt(&pool).await;
    assert_eq!(
        invoice_document_status(&app, &other_jwt, inv).await,
        404,
        "IDOR"
    );
}

/// AC21 — le détail d'une écriture d'**achat** et de **règlement** d'une facture
/// à document porte `sourceDocument` ; `null` pour une écriture d'une facture
/// sans document, et après détachement. Tue M-c5 (achat seul).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn journal_entry_detail_shows_the_document(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let created = invoice_without_document(&app, &ctx).await;
    let inv = created["id"].as_i64().unwrap();
    // Story v017-4a : la réponse de création est celle du brouillon ;
    // l'écriture d'achat, posée par la validation, se lit en base.
    let purchase: i64 =
        sqlx::query_scalar("SELECT purchase_journal_entry_id FROM supplier_invoices WHERE id = ?")
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap();
    let doc = staged_document(&app, &pool, &ctx, "entry-302c.png").await;
    let (s, _) = post_attach(&app, &ctx.jwt, inv, doc).await;
    assert_eq!(s, 200);
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/supplier-invoices/{inv}/pay")))
        .bearer_auth(&ctx.jwt)
        .json(&json!({
            "settlementType": "internal_account",
            "accountId": ctx.seeded.accounts["1000"],
            "paymentDate": "2026-06-20",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let paid: Value = resp.json().await.unwrap();
    let settlement = paid["settlementJournalEntryId"].as_i64().unwrap();
    assert_eq!(
        champs_30_2c(&paid["sourceDocument"]),
        expected_source_document(),
        "pay relit la facture"
    );

    // Story 48-12a (#975) : le numéro du fournisseur est unique par corps
    // (`complete_body`) — celui que la création a reçu, non un littéral.
    let attendu = json!({
        "supplierInvoiceId": inv,
        "supplierInvoiceNumber": created["supplierInvoiceNumber"],
        "internalNumber": "FF-2020-001",
        "originalFilename": "facture.png",
    });
    for entry in [purchase, settlement] {
        let (s, b) = get_json(&app, &ctx.jwt, &format!("/api/v1/journal-entries/{entry}")).await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(b["sourceDocument"], attendu, "écriture {entry} : {b}");
    }
    let other = invoice_without_document(&app, &ctx).await;
    let other_entry: i64 =
        sqlx::query_scalar("SELECT purchase_journal_entry_id FROM supplier_invoices WHERE id = ?")
            .bind(other["id"].as_i64().unwrap())
            .fetch_one(&pool)
            .await
            .unwrap();
    let (_, b) = get_json(
        &app,
        &ctx.jwt,
        &format!("/api/v1/journal-entries/{other_entry}"),
    )
    .await;
    assert_eq!(b["sourceDocument"], Value::Null);
    assert!(
        b.get("sourceDocument").is_some(),
        "champ présent, null : {b}"
    );

    let (s, _) = delete_attach(&app, &ctx.jwt, inv).await;
    assert_eq!(s, 200);
    let (_, b) = get_json(
        &app,
        &ctx.jwt,
        &format!("/api/v1/journal-entries/{purchase}"),
    )
    .await;
    assert_eq!(b["sourceDocument"], Value::Null, "après détachement : {b}");
}

// ============================================================
// Story v017-5 (#854) — AC-6-bis (T12) : l'abandon de la requête
// ============================================================

/// PNG de bruit `cote × cote`, sans QR, unique par `graine` — un fichier dont le
/// décodage prend du temps (rxing cherche un QR partout).
fn noise_png(cote: u32, graine: u64) -> Vec<u8> {
    let mut x = graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let img = image::GrayImage::from_fn(cote, cote, |_, _| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        image::Luma([(x & 0xFF) as u8])
    });
    let mut png = Vec::new();
    image::DynamicImage::ImageLuma8(img)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    png
}

/// Fichiers réguliers restés dans le dossier d'import (hors `failed/`).
fn inbox_files(app: &TestApp) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(&app.inbox)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    v.sort();
    v
}

/// Story v017-5 (AC-6-bis, T12) — le client abandonne l'import en cours de
/// passage (délai court) : une fois le passage terminé ou interrompu côté
/// serveur, (1) le verrou de run est libre, lu sur une connexion **neuve**
/// (`IS_FREE_LOCK`, un `GET_LOCK` étant ré-entrant pour sa session) ; (2) le
/// second import répond 200 ; (3) les fichiers non traités sont repris, sans
/// document en double.
///
/// ⚠️ Le serveur reçoit un pool **réglé comme celui de la production**
/// (`main.rs` : `max_connections(5)`, délais d'inactivité par défaut de `sqlx`,
/// dix minutes) — **sans** le crochet de remise à zéro de session que la
/// production pose depuis la 0.17.4 (#842), pour que ce test prouve la
/// fermeture de la connexion du verrou (`close_on_drop`) à elle seule —, et non
/// le pool de `#[sqlx::test]`, qui ferme toute connexion
/// inactive au bout d'**une seconde** (`idle_timeout`, `sqlx-mysql-0.9.1/src/
/// testing/mod.rs:173`) : avec lui, une connexion rendue au pool en tenant le
/// verrou était fermée avant la lecture d'`IS_FREE_LOCK`, et la fuite ne se
/// voyait pas (premier essai, vert à tort).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_abandoned_by_client_releases_run_lock(pool: MySqlPool) {
    use sqlx::{ConnectOptions, Connection};
    let ctx = setup(&pool).await;
    let pool_production = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(5)
        .connect_with((*pool.connect_options()).clone())
        .await
        .unwrap();
    let app = spawn_app(pool_production, 25 * 1024 * 1024).await;
    const N: u64 = 12;
    for i in 0..N {
        std::fs::write(
            app.inbox.join(format!("bruit-{i:02}.png")),
            noise_png(1500, i + 1),
        )
        .unwrap();
    }

    // (a) Un client qui abandonne au bout de deux secondes.
    let debut = std::time::Instant::now();
    let impatient = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(2))
        .build()
        .unwrap();
    let r = impatient
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await;
    assert!(
        r.as_ref().err().is_some_and(|e| e.is_timeout()),
        "le premier import aurait dû être abandonné par le client : {r:?}"
    );
    let restants_a_l_abandon = inbox_files(&app).len();

    // (b) Attendre la fin du passage côté serveur : dossier stable pendant 2 s.
    let mut dernier = inbox_files(&app);
    let mut stable_depuis = std::time::Instant::now();
    while stable_depuis.elapsed() < std::time::Duration::from_secs(2) {
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        let courant = inbox_files(&app);
        if courant != dernier {
            dernier = courant;
            stable_depuis = std::time::Instant::now();
        }
    }
    let restants = dernier.len();
    // Assertion de montage (revue de code P1, B-1 = E-4) : le passage a bien été
    // interrompu côté serveur — sans quoi aucun chemin de fuite n'est exercé.
    assert!(
        restants > 0,
        "le passage est allé au bout malgré l'abandon : le test n'exerce plus rien"
    );
    // Et il avait commencé (#864, P2-3) : un fichier traité prouve le verrou pris avant
    // l'abandon. Mesuré sous charge (Story 118-5) : 5 à 8 fichiers sur 12, dix passages.
    assert!(
        (restants as u64) < N,
        "aucun fichier traité à l'abandon : le verrou n'était peut-être pas pris"
    );
    let traites: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM imported_supplier_invoices WHERE company_id = ?")
            .bind(ctx.seeded.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    eprintln!(
        "T12 : abandon après {:?} ; {restants_a_l_abandon} fichier(s) dans le dossier à l'abandon, \
         {restants} après stabilisation ({:?}) ; {traites} document(s) dans la liste",
        std::time::Duration::from_secs(2),
        debut.elapsed()
    );

    // (1) Le verrou, lu sur une connexion neuve (hors du pool).
    let mut neuve = pool.connect_options().connect().await.unwrap();
    let db: Option<String> = sqlx::query_scalar("SELECT DATABASE()")
        .fetch_one(&mut neuve)
        .await
        .unwrap();
    let cle = format!("kesh_inbox_import:{}", db.unwrap_or_default());
    let libre: Option<i64> = sqlx::query_scalar("SELECT IS_FREE_LOCK(?)")
        .bind(&cle)
        .fetch_one(&mut neuve)
        .await
        .unwrap();
    eprintln!("T12 : IS_FREE_LOCK('{cle}') = {libre:?}");
    neuve.close().await.unwrap();

    // (2) Le second import répond 200 (non 409).
    let resp = app
        .client
        .post(app.url("/api/v1/inbox-import"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let statut = resp.status().as_u16();
    let corps: Value = resp.json().await.unwrap();
    eprintln!("T12 : second import → {statut} {corps}");
    assert_eq!(libre, Some(1), "le verrou de run a fui après l'abandon");
    assert_eq!(statut, 200, "{corps}");

    // (3) Tout est traité, sans document en double : N lignes, dossier vide.
    let lignes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM imported_supplier_invoices WHERE company_id = ?")
            .bind(ctx.seeded.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let doublons = corps["failed"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["errorCode"] == "DUPLICATE")
        .count() as i64;
    assert_eq!(lignes, N as i64, "{corps}");
    assert!(
        doublons <= 1,
        "au plus le fichier en cours à l'abandon : {corps}"
    );
    assert!(
        inbox_files(&app).is_empty(),
        "fichiers restés : {:?}",
        inbox_files(&app)
    );
}

// ============================================================
// Story 73-1b (#1404) — lecture d'un document par identifiant
// ============================================================

async fn get_imported_by_id(app: &TestApp, jwt: Option<&str>, id: i64) -> (u16, Value) {
    let req = app
        .client
        .get(app.url(&format!("/api/v1/imported-supplier-invoices/{id}")));
    let req = match jwt {
        Some(j) => req.bearer_auth(j),
        None => req,
    };
    let resp = req.send().await.unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

/// AC9 — `GET /imported-supplier-invoices/{id}` rend le document de la société sous la
/// forme d'un élément de la liste ; l'inconnu et l'autre société rendent le même 404,
/// **code vérifié dans le corps** (la route absente rend déjà un 404) ; Consultation
/// 403 ; sans session 401.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_imported_by_id_returns_the_document_or_404(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let id = seed_staging(
        &pool,
        ctx.seeded.company_id,
        "CHF",
        false,
        "NON",
        None,
        Some(dec!(100.00)),
        "Fournisseur SA",
        "docs/get.png",
    )
    .await;
    sqlx::query("UPDATE imported_supplier_invoices SET status = 'completed' WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    // 200 : le document `completed`, même forme qu'un élément de la liste.
    let (s, body) = get_imported_by_id(&app, Some(&ctx.jwt), id).await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(body["id"], json!(id));
    assert_eq!(body["status"], "completed");
    assert!(body.get("supplierInvoiceId").is_some(), "{body}");
    let resp = app
        .client
        .get(app.url("/api/v1/imported-supplier-invoices?status=completed"))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    let liste: Value = resp.json().await.unwrap();
    let element = liste
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == json!(id))
        .unwrap_or_else(|| panic!("absent de la liste : {liste}"));
    assert_eq!(&body, element, "même forme que la liste");

    // 404 IMPORTED_INVOICE_NOT_FOUND : identifiant inconnu.
    let (s, body) = get_imported_by_id(&app, Some(&ctx.jwt), id + 9999).await;
    assert_eq!(s, 404, "{body}");
    assert_eq!(
        body["error"]["code"], "IMPORTED_INVOICE_NOT_FOUND",
        "{body}"
    );

    // 404 IMPORTED_INVOICE_NOT_FOUND : le document d'une autre société (anti-IDOR).
    let autre = other_company_jwt(&pool).await;
    let (s, body) = get_imported_by_id(&app, Some(&autre), id).await;
    assert_eq!(s, 404, "{body}");
    assert_eq!(
        body["error"]["code"], "IMPORTED_INVOICE_NOT_FOUND",
        "{body}"
    );

    // 403 : Consultation.
    let consultation = forge_jwt_role(
        ctx.seeded.admin_user_id,
        ctx.seeded.company_id,
        "Consultation",
    );
    let (s, _) = get_imported_by_id(&app, Some(&consultation), id).await;
    assert_eq!(s, 403);

    // 401 : sans session.
    let (s, _) = get_imported_by_id(&app, None, id).await;
    assert_eq!(s, 401);
}

// ============================================================
// Story 120-7a (#2284) — un nom de fichier ne cache pas son extension
// ============================================================

/// Un nom à U+202E, d'extension réelle admise : nom rendu, nom enregistré et
/// traces (création, réactivation) ne le portent plus ; le fichier, lu et retiré
/// sous son nom brut, quitte le dossier. Un refus rend le nom nettoyé, et dans
/// `movedTo` le nom réel, à chercher dans `failed/`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_strips_direction_marks_from_the_file_name(pool: MySqlPool) {
    const BRUT: &str = "facture\u{202E}gpj.png";
    const NETTOYE: &str = "facturegpj.png";
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    let png = blank_png();

    // Accepté.
    std::fs::write(app.inbox.join(BRUT), &png).unwrap();
    let body = run_import(&app, &ctx.jwt).await;
    let id = accepted_entry(&body, NETTOYE)["importedSupplierInvoiceId"]
        .as_i64()
        .unwrap();
    assert_eq!(inbox_files(&app), Vec::<String>::new(), "fichier retiré");
    let nom: String =
        sqlx::query_scalar("SELECT original_filename FROM imported_supplier_invoices WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(nom, NETTOYE);
    let trace = audit_details(&pool, id, "imported_supplier_invoice.created").await;
    assert_eq!(trace["original_filename"], NETTOYE, "{trace}");

    // Refusé (doublon) : `movedTo` garde le nom réel.
    std::fs::write(app.inbox.join(BRUT), &png).unwrap();
    let body = run_import(&app, &ctx.jwt).await;
    let refus = failed_entry(&body, NETTOYE);
    assert_eq!(refus["errorCode"], "DUPLICATE", "{body}");
    assert_moved_to(&app, refus, BRUT, Some(&sha256_hex(&png)[..8]));

    // Réactivé.
    let resp = app
        .client
        .post(app.url(&format!("/api/v1/imported-supplier-invoices/{id}/discard")))
        .bearer_auth(&ctx.jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204);
    std::fs::write(app.inbox.join(BRUT), &png).unwrap();
    let body = run_import(&app, &ctx.jwt).await;
    accepted_entry(&body, NETTOYE);
    let trace = audit_details(&pool, id, "imported_supplier_invoice.reactivated").await;
    assert_eq!(trace["original_filename"], NETTOYE, "{trace}");
}

/// Un nom sans rien de visible ne laisse passer aucun caractère caché, pas même
/// par son « extension » ; un nom ordinaire est rendu tel quel.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn import_names_a_file_without_visible_name(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let app = spawn_app(pool.clone(), 25 * 1024 * 1024).await;
    std::fs::write(app.inbox.join("\u{200B}.\u{202E}"), b"x").unwrap();
    std::fs::write(app.inbox.join("Reçu n° 12 — été.png"), blank_png()).unwrap();
    let body = run_import(&app, &ctx.jwt).await;
    accepted_entry(&body, "Reçu n° 12 — été.png");
    assert_eq!(
        failed_entry(&body, "piece.bin")["errorCode"],
        "UNSUPPORTED_FILE_TYPE",
        "{body}"
    );
}
