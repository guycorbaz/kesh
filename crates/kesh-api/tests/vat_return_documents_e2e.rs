//! Story 84-6a — les pièces d'un décompte de TVA déposé, côté serveur, **par
//! HTTP** : `POST|GET /api/v1/vat-returns/{id}/documents`,
//! `GET /api/v1/vat-returns/{id}/documents/{docId}`, l'absence de suppression
//! et la sauvegarde complète (tests prescrits 1 à 12 de la fiche).
//!
//! Montage : `common::tva` (société seedée, comptes de TVA, inscription et
//! année 2025 trimestrielle), un dossier des documents et un dossier de
//! sauvegarde temporaires **propres au test**, l'horloge arrêtée sur
//! [`INSTANT`]. Les décomptes sont créés et déposés par l'API (le XML de
//! l'instantané et son empreinte sont ceux du dépôt réel). Fixtures fictives.
//! Pré-requis : MariaDB démarré.

mod common;

use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;

use kesh_api::AppState;
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use kesh_db::test_fixtures::{mark_onboarding_complete, seed_accounting_company};
use reqwest::multipart;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

use common::audit_traces::create_key_via_http;
use common::tva::{
    bundle, code, code_erreur, compte, d, effective_trimestrielle, forge_jwt, inscrire, instant,
    servir, test_config,
};

/// Les deux premiers trimestres 2025 sont terminés.
const INSTANT: &str = "2025-07-15T10:00:00Z";
/// L'instant [`INSTANT`] tel que `DATETIME(3)` le relit.
const INSTANT_SQL: &str = "2025-07-15 10:00:00.000";
/// L'instant [`INSTANT`] tel que la réponse le rend.
const INSTANT_JSON: &str = "2025-07-15T10:00:00";
/// La borne de la fiche (AC-2) : 10 Mio.
const MAX: usize = 10 * 1024 * 1024;

const PDF: &[u8] = b"%PDF-1.4\n% confirmation de depot fictive 84-6a\n%%EOF\n";
const PNG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];

/// Le contexte d'un test.
struct App {
    base_url: String,
    client: reqwest::Client,
    /// Jeton de session de l'administrateur.
    admin: String,
    company_id: i64,
    admin_user_id: i64,
    docs: tempfile::TempDir,
    backup: tempfile::TempDir,
}

/// L'état de test : dossier des documents et de sauvegarde donnés, horloge
/// arrêtée sur [`INSTANT`].
fn etat(pool: &MySqlPool, docs: &Path, backup: &Path) -> AppState {
    let mut config = test_config();
    config.documents_dir = docs.to_string_lossy().to_string();
    config.admin_backup_dir = backup.to_string_lossy().to_string();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = bundle();
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
    common::horloge::avec_horloge(state, instant(INSTANT))
}

async fn monter(pool: &MySqlPool) -> App {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    let cid = seeded.company_id;
    compte(pool, cid, "2200", "Liability", "VatPayable").await;
    compte(pool, cid, "1170", "Asset", "VatRecoverable").await;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    common::xml_tva::uid_valide(pool, cid).await;
    code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let docs = tempfile::tempdir().unwrap();
    let backup = tempfile::tempdir().unwrap();
    let base_url = servir(etat(pool, docs.path(), backup.path())).await;
    let client = reqwest::Client::new();
    let body: Value = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": common::tva::TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let admin = body["accessToken"].as_str().expect("jeton").to_string();
    App {
        base_url,
        client,
        admin,
        company_id: cid,
        admin_user_id: seeded.admin_user_id,
        docs,
        backup,
    }
}

async fn reponse(r: reqwest::RequestBuilder) -> (u16, Value) {
    let resp = r.send().await.unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    (
        status,
        serde_json::from_str(&text).unwrap_or(Value::String(text)),
    )
}

async fn post_json(a: &App, chemin: &str, corps: Value) -> (u16, Value) {
    reponse(
        a.client
            .post(format!("{}{chemin}", a.base_url))
            .bearer_auth(&a.admin)
            .json(&corps),
    )
    .await
}

async fn get_avec(a: &App, jeton: &str, chemin: &str) -> (u16, Value) {
    reponse(
        a.client
            .get(format!("{}{chemin}", a.base_url))
            .bearer_auth(jeton),
    )
    .await
}

/// Le brouillon initial d'une période ; rend `(id, version)`.
async fn brouillon(a: &App, period: u32) -> (i64, i64) {
    let (s, b) = post_json(
        a,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": period }),
    )
    .await;
    assert_eq!(s, 201, "création : {b}");
    (b["id"].as_i64().unwrap(), b["version"].as_i64().unwrap())
}

async fn deposer(a: &App, id: i64, version: i64) -> i64 {
    let (s, b) = post_json(
        a,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": version, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "dépôt : {b}");
    b["vatReturn"]["version"].as_i64().unwrap()
}

/// Un décompte initial déposé ; rend `(id, version)`.
async fn depose(a: &App, period: u32) -> (i64, i64) {
    let (id, v) = brouillon(a, period).await;
    (id, deposer(a, id, v).await)
}

/// Le formulaire d'une pièce.
fn formulaire(kind: &str, nom: &str, octets: &[u8]) -> multipart::Form {
    multipart::Form::new().text("kind", kind.to_string()).part(
        "file",
        multipart::Part::bytes(octets.to_vec()).file_name(nom.to_string()),
    )
}

async fn poster_avec(a: &App, jeton: &str, id: i64, form: multipart::Form) -> (u16, Value) {
    reponse(
        a.client
            .post(format!("{}/api/v1/vat-returns/{id}/documents", a.base_url))
            .bearer_auth(jeton)
            .multipart(form),
    )
    .await
}

async fn poster(a: &App, id: i64, kind: &str, nom: &str, octets: &[u8]) -> (u16, Value) {
    poster_avec(a, &a.admin, id, formulaire(kind, nom, octets)).await
}

fn sha(octets: &[u8]) -> String {
    format!("{:x}", Sha256::digest(octets))
}

async fn nombre_de_pieces(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM vat_return_documents")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Les traces `vat_return.document_added` : `(actor_type, details)`.
async fn traces(pool: &MySqlPool) -> Vec<(String, Value)> {
    let lignes: Vec<(String, Vec<u8>)> = sqlx::query_as(
        "SELECT actor_type, details_json FROM audit_log \
         WHERE action = 'vat_return.document_added' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .into_iter()
        .map(|(t, d)| (t, serde_json::from_slice(&d).unwrap()))
        .collect()
}

/// Les fichiers du dossier des documents (temporaires compris).
fn fichiers(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|it| {
            it.map(|e| e.unwrap().file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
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

// ---------------------------------------------------------------------------
// 1. Le dépôt d'une pièce, sa ligne, son fichier, son audit
// ---------------------------------------------------------------------------

/// Test 1 (AC-5, AC-8, mutation 9) — `portal_pdf` sur un décompte `filed` →
/// `201`, l'enveloppe, le fichier `{sha}.pdf` aux octets identiques, la ligne
/// (`uploaded_at` = l'horloge arrêtée, jamais l'heure système ni le défaut
/// SQL), le décompte inchangé dans ses colonnes de paiement, l'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn piece_du_portail_jointe_a_un_depot(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let (s, b) = poster(&a, id, "portal_pdf", "Confirmation été.pdf", PDF).await;
    assert_eq!(s, 201, "{b}");
    let h = sha(PDF);
    assert_eq!(b["duplicate"], false);
    assert_eq!(b["xmlMatchesSnapshot"], Value::Null);
    assert_eq!(b["warnings"], json!([]));
    let doc = &b["document"];
    assert_eq!(doc["kind"], "portal_pdf");
    assert_eq!(doc["originalFilename"], "Confirmation été.pdf");
    assert_eq!(doc["mimeType"], "application/pdf");
    assert_eq!(doc["sizeBytes"], PDF.len());
    assert_eq!(doc["sha256"], h);
    assert_eq!(doc["uploadedAt"], INSTANT_JSON);
    assert_eq!(doc["uploadedBy"]["id"], a.admin_user_id);
    assert_eq!(doc["uploadedBy"]["username"], "admin");
    assert_eq!(doc["xmlMatchesSnapshot"], Value::Null);
    assert!(doc.get("storagePath").is_none(), "aucun chemin : {doc}");
    let chemin = format!("{h}.pdf");
    assert_eq!(fichiers(a.docs.path()), vec![chemin.clone()]);
    assert_eq!(std::fs::read(a.docs.path().join(&chemin)).unwrap(), PDF);
    let (kind, stockage, mime, taille, empreinte, quand, auteur, cid): (
        String,
        String,
        String,
        i64,
        String,
        String,
        i64,
        i64,
    ) = sqlx::query_as(
        "SELECT kind, storage_path, mime_type, size_bytes, sha256, \
         CAST(uploaded_at AS CHAR), uploaded_by, company_id FROM vat_return_documents \
         WHERE vat_return_id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (kind.as_str(), stockage, mime.as_str(), taille, empreinte),
        (
            "portal_pdf",
            chemin,
            "application/pdf",
            PDF.len() as i64,
            h.clone()
        )
    );
    assert_eq!(
        quand, INSTANT_SQL,
        "uploaded_at vient de l'horloge injectable"
    );
    assert_eq!((auteur, cid), (a.admin_user_id, a.company_id));
    let (rf, montant): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT rf_reference, CAST(amount_due AS CHAR) FROM vat_returns WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((rf, montant), (None, None));
    let t = traces(&pool).await;
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].0, "user");
    assert_eq!(
        t[0].1,
        json!({
            "document_id": doc["id"],
            "kind": "portal_pdf",
            "original_filename": "Confirmation été.pdf",
            "sha256": h,
            "size_bytes": PDF.len(),
            "mime_type": "application/pdf",
        })
    );
    let (entite, cible): (String, i64) = sqlx::query_as(
        "SELECT entity_type, entity_id FROM audit_log WHERE action = 'vat_return.document_added'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((entite.as_str(), cible), ("vat_return", id));
}

/// Story 120-10 (#2284, #2287) — le nom d'une pièce : à la réponse, à la liste
/// et à la trace, ni caractère invisible ni sens d'écriture ; un nom long se
/// raccourcit avant son extension.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_nom_d_une_piece_dit_sa_vraie_extension(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let long = format!("{}.png", "é".repeat(200));
    let attendus = [
        "quittancelmx.pdf".to_string(),
        format!("{}.png", "é".repeat(125)),
    ];
    let (s, b) = poster(
        &a,
        id,
        "portal_pdf",
        "quittance\u{202E}lmx\u{200B}.pdf",
        PDF,
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["document"]["originalFilename"], attendus[0]);
    let (s, b) = poster(&a, id, "other", &long, PNG).await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["document"]["originalFilename"], attendus[1]);

    let (s, liste) = get_avec(&a, &a.admin, &format!("/api/v1/vat-returns/{id}/documents")).await;
    assert_eq!(s, 200, "{liste}");
    let traces = traces(&pool).await;
    assert_eq!(traces.len(), 2);
    for (i, attendu) in attendus.iter().enumerate() {
        assert_eq!(liste[i]["originalFilename"], *attendu);
        assert_eq!(traces[i].1["original_filename"], *attendu);
    }
}

/// Le nom que porte l'en-tête de téléchargement d'une pièce (`filename*`), et
/// ses octets.
async fn telecharger(a: &App, id: i64, doc: i64) -> (String, Vec<u8>) {
    let resp = a
        .client
        .get(format!(
            "{}/api/v1/vat-returns/{id}/documents/{doc}",
            a.base_url
        ))
        .bearer_auth(&a.admin)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let cd = resp.headers()[reqwest::header::CONTENT_DISPOSITION]
        .to_str()
        .unwrap()
        .to_string();
    let nom = cd.split("filename*=UTF-8''").nth(1).unwrap().to_string();
    (nom, resp.bytes().await.unwrap().to_vec())
}

/// Le nom d'une pièce finit par l'extension du type reconnu, à la réponse, en
/// base, à la trace, à la liste et au téléchargement ; les octets ne changent
/// pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_nom_finit_par_l_extension_du_type_reconnu(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let (s, b) = poster(&a, id, "portal_pdf", "quittance.txt", PDF).await;
    assert_eq!(s, 201, "{b}");
    let attendu = "quittance.txt.pdf";
    assert_eq!(b["document"]["originalFilename"], attendu);
    assert_eq!(b["document"]["sha256"], sha(PDF));
    let en_base: String = sqlx::query_scalar("SELECT original_filename FROM vat_return_documents")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(en_base, attendu);
    assert_eq!(traces(&pool).await[0].1["original_filename"], attendu);
    let doc = b["document"]["id"].as_i64().unwrap();
    assert_eq!(
        telecharger(&a, id, doc).await,
        (attendu.to_string(), PDF.to_vec())
    );
}

/// Une pièce enregistrée sous un autre nom se lit sous le nom complété, à la
/// liste comme au téléchargement ; la ligne en base ne change pas. Un type
/// inconnu n'ajoute rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_piece_deja_enregistree_se_lit_sous_le_nom_complete(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let (s, b) = poster(&a, id, "portal_pdf", "a.pdf", PDF).await;
    assert_eq!(s, 201, "{b}");
    let doc = b["document"]["id"].as_i64().unwrap();
    for (enregistre, mime, attendu) in [
        ("quittance.txt", "application/pdf", "quittance.txt.pdf"),
        ("x.pdf\u{200B}", "application/pdf", "x.pdf"),
        (
            "quittance\u{202E}fdp.txt",
            "application/pdf",
            "quittancefdp.txt.pdf",
        ),
        ("Scan.JPEG", "image/jpeg", "Scan.JPEG"),
        ("note.txt", "application/octet-stream", "note.txt"),
    ] {
        sqlx::query(
            "UPDATE vat_return_documents SET original_filename = ?, mime_type = ? WHERE id = ?",
        )
        .bind(enregistre)
        .bind(mime)
        .bind(doc)
        .execute(&pool)
        .await
        .unwrap();
        let (s, liste) =
            get_avec(&a, &a.admin, &format!("/api/v1/vat-returns/{id}/documents")).await;
        assert_eq!(s, 200, "{liste}");
        assert_eq!(liste[0]["originalFilename"], attendu, "{enregistre:?}");
        assert_eq!(telecharger(&a, id, doc).await.0, attendu, "{enregistre:?}");
        let en_base: String =
            sqlx::query_scalar("SELECT original_filename FROM vat_return_documents")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(en_base, enregistre);
    }
}

// ---------------------------------------------------------------------------
// 2. Pièce identique, décompte inconnu
// ---------------------------------------------------------------------------

/// Test 2 (AC-6, AC-8) — le même fichier rejoué → `200 duplicate`, une ligne,
/// une trace ; les mêmes octets XML en `xml_sent` puis en `other` → `200`,
/// `kind` existant, avertissement `VAT_DOCUMENT_ALREADY_ATTACHED` ; un décompte
/// inconnu → `404` et aucun fichier écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn piece_identique_et_decompte_inconnu(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let (s, premier) = poster(&a, id, "portal_pdf", "a.pdf", PDF).await;
    assert_eq!(s, 201, "{premier}");
    let (s, b) = poster(&a, id, "portal_pdf", "autre-nom.pdf", PDF).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["duplicate"], true);
    assert_eq!(b["document"]["id"], premier["document"]["id"]);
    assert_eq!(b["document"]["originalFilename"], "a.pdf");
    assert_eq!(b["warnings"], json!([]));
    let xml = b"<racine><e>texte</e></racine>";
    let (s, b) = poster(&a, id, "xml_sent", "envoi.xml", xml).await;
    assert_eq!(s, 201, "{b}");
    let (s, b) = poster(&a, id, "other", "copie.xml", xml).await;
    assert_eq!(s, 200, "jamais 500 : {b}");
    assert_eq!(b["duplicate"], true);
    assert_eq!(b["document"]["kind"], "xml_sent");
    // La pièce existante est un `xml_sent` qui n'est pas le XML de l'instantané :
    // le doublon suit son genre (AC-7) et porte aussi `VAT_XML_SENT_DIFFERS`.
    assert_eq!(b["xmlMatchesSnapshot"], false);
    assert_eq!(
        b["warnings"],
        json!([
            {
                "code": "VAT_DOCUMENT_ALREADY_ATTACHED",
                "message": b["warnings"][0]["message"],
                "details": { "existingKind": "xml_sent", "requestedKind": "other" },
            },
            {
                "code": "VAT_XML_SENT_DIFFERS",
                "message": b["warnings"][1]["message"],
            },
        ])
    );
    assert!(b["warnings"][0]["message"].as_str().unwrap().len() > 10);
    assert_eq!(nombre_de_pieces(&pool).await, 2);
    assert_eq!(traces(&pool).await.len(), 2);
    // Décompte inconnu : 404, et aucun fichier neuf dans le dossier.
    let avant = fichiers(a.docs.path());
    let (s, b) = poster(&a, id + 1000, "other", "n.png", PNG).await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"), "{b}");
    assert_eq!(b["error"]["details"]["vatReturnId"], id + 1000);
    assert_eq!(fichiers(a.docs.path()), avant);
}

// ---------------------------------------------------------------------------
// 3. Le XML envoyé contre l'instantané
// ---------------------------------------------------------------------------

/// Test 3 (AC-7, mutations 4 et 5) — `xml_sent` identique au XML de
/// l'instantané → `xmlMatchesSnapshot: true`, aucun avertissement ; un octet
/// changé → `false`, `VAT_XML_SENT_DIFFERS`, pièce enregistrée (jamais
/// refusée), audit `matches_snapshot: false`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn xml_envoye_compare_a_l_instantane(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let resp = a
        .client
        .get(format!("{}/api/v1/vat-returns/{id}/xml", a.base_url))
        .bearer_auth(&a.admin)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let xml = resp.bytes().await.unwrap().to_vec();
    let (s, b) = poster(&a, id, "xml_sent", "envoi.xml", &xml).await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["xmlMatchesSnapshot"], true);
    assert_eq!(b["document"]["xmlMatchesSnapshot"], true);
    assert_eq!(b["document"]["mimeType"], "application/xml");
    assert_eq!(b["warnings"], json!([]));
    // Un octet changé (un blanc ajouté avant la fin) : toujours bien formé.
    let mut autre = xml.clone();
    autre.push(b'\n');
    let (s, b) = poster(&a, id, "xml_sent", "envoi-corrige.xml", &autre).await;
    assert_eq!(s, 201, "signalé, jamais refusé : {b}");
    assert_eq!(b["xmlMatchesSnapshot"], false);
    assert_eq!(b["warnings"][0]["code"], "VAT_XML_SENT_DIFFERS");
    assert_eq!(b["warnings"].as_array().unwrap().len(), 1);
    let t = traces(&pool).await;
    assert_eq!(t[0].1["matches_snapshot"], true);
    assert_eq!(t[1].1["matches_snapshot"], false);
    // La liste recalcule la concordance.
    let (s, liste) = get_avec(&a, &a.admin, &format!("/api/v1/vat-returns/{id}/documents")).await;
    assert_eq!(s, 200);
    assert_eq!(liste[0]["xmlMatchesSnapshot"], true);
    assert_eq!(liste[1]["xmlMatchesSnapshot"], false);
}

// ---------------------------------------------------------------------------
// 4. Les types
// ---------------------------------------------------------------------------

/// Test 4 (AC-3, mutations 1 et 7) — le type se juge au contenu : refus et
/// `details.detected` ; un `x.pdf` qui contient un PNG, en `other`, est admis
/// comme `image/png` ; aucun fichier écrit par un refus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn types_controles_par_le_contenu(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    for (kind, nom, octets, detecte) in [
        ("xml_sent", "envoi.xml", PDF, "pdf"),
        ("portal_pdf", "x.pdf", &b"<r/>"[..], "xml"),
        ("other", "note.txt", &b"texte brut"[..], "unknown"),
        ("xml_sent", "envoi.xml", &b"<r><e></r>"[..], "unknown"),
        ("xml_sent", "envoi.xml", &b"<!DOCTYPE r><r/>"[..], "unknown"),
        ("xml_sent", "envoi.xml", &b"<r><e>"[..], "unknown"),
        (
            "xml_sent",
            "envoi.xml",
            &b"<r>&inconnue;</r>"[..],
            "unknown",
        ),
        ("portal_pdf", "x.pdf", PNG, "png"),
    ] {
        let (s, b) = poster(&a, id, kind, nom, octets).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "VAT_DOCUMENT_INVALID_TYPE"),
            "{kind} {}",
            String::from_utf8_lossy(octets)
        );
        assert_eq!(
            b["error"]["details"],
            json!({ "kind": kind, "detected": detecte })
        );
    }
    assert!(fichiers(a.docs.path()).is_empty(), "aucun fichier écrit");
    let (s, b) = poster(&a, id, "other", "x.pdf", PNG).await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["document"]["mimeType"], "image/png");
    assert_eq!(b["document"]["originalFilename"], "x.pdf.png");
    assert_eq!(fichiers(a.docs.path()), vec![format!("{}.png", sha(PNG))]);
    let (s, b) = poster(&a, id, "other", "copie.pdf", b"<r>&amp;</r>").await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["document"]["mimeType"], "application/xml");
    assert_eq!(b["document"]["originalFilename"], "copie.pdf.xml");
}

// ---------------------------------------------------------------------------
// 5. La taille
// ---------------------------------------------------------------------------

/// Test 5 (AC-2) — au-delà de la borne d'un octet → `413`, aucun fichier ni
/// ligne ; exactement la borne → `201`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn taille_bornee(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let mut trop = PDF.to_vec();
    trop.resize(MAX + 1, b' ');
    let (s, b) = poster(&a, id, "other", "gros.pdf", &trop).await;
    assert_eq!((s, code_erreur(&b)), (413, "VAT_DOCUMENT_TOO_LARGE"), "{b}");
    assert_eq!(b["error"]["details"]["maxBytes"], MAX);
    // Revue P1, L3 : la borne du message vient de la constante, par la variable
    // Fluent `{ $maxMib }` résolue (jamais laissée brute).
    let message = b["error"]["message"].as_str().unwrap();
    assert_eq!(
        message, "La pièce dépasse la taille maximale de 10 Mio.",
        "{b}"
    );
    assert!(!message.contains('{') && !message.contains('$'), "{b}");
    assert!(fichiers(a.docs.path()).is_empty());
    assert_eq!(nombre_de_pieces(&pool).await, 0);
    // Bien au-delà de l'enveloppe : la couche `DefaultBodyLimit` refuse aussi.
    let mut tres = PDF.to_vec();
    tres.resize(MAX + 200 * 1024, b' ');
    let (s, b) = poster(&a, id, "other", "tres-gros.pdf", &tres).await;
    assert_eq!((s, code_erreur(&b)), (413, "VAT_DOCUMENT_TOO_LARGE"), "{b}");
    assert!(fichiers(a.docs.path()).is_empty());
    let mut juste = PDF.to_vec();
    juste.resize(MAX, b' ');
    let (s, b) = poster(&a, id, "other", "juste.pdf", &juste).await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["document"]["sizeBytes"], MAX);
}

// ---------------------------------------------------------------------------
// 6. Le statut du décompte
// ---------------------------------------------------------------------------

/// Test 6 (AC-4, C-6a-3) — un brouillon → `409 VAT_RETURN_NOT_FILED`, aucun
/// fichier ; une version rouverte, puis remplacée par un rectificatif déposé →
/// `201`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn statut_du_decompte(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (b2, _) = brouillon(&a, 2).await;
    let (s, b) = poster(&a, b2, "portal_pdf", "a.pdf", PDF).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_NOT_FILED"), "{b}");
    // Le message de la pièce ne parle pas de comptabilisation (revue P2, L4) et
    // nomme la pièce : il n'est pas celui du paiement (revue d'intégration de
    // tva4b-3, L3).
    let message = b["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("brouillon")
            && message.contains("pièce")
            && !message.contains("comptabilise"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "vatReturnId": b2, "status": "draft" })
    );
    assert!(
        fichiers(a.docs.path()).is_empty(),
        "aucun fichier pour un brouillon"
    );
    let (r1, v1) = depose(&a, 1).await;
    let (s, b) = post_json(
        &a,
        &format!("/api/v1/vat-returns/{r1}/reopen"),
        json!({ "version": v1, "motif": "Erreur de saisie fictive" }),
    )
    .await;
    assert_eq!(s, 200, "réouverture : {b}");
    let (s, b) = poster(&a, r1, "other", "lettre.pdf", PDF).await;
    assert_eq!(s, 201, "rouvert : {b}");
    let (s, b) = post_json(
        &a,
        &format!("/api/v1/vat-returns/{r1}/corrections"),
        json!({ "version": v1 + 1 }),
    )
    .await;
    assert_eq!(s, 201, "rectificatif : {b}");
    let r2 = b["id"].as_i64().unwrap();
    deposer(&a, r2, b["version"].as_i64().unwrap()).await;
    let statut: String = sqlx::query_scalar("SELECT status FROM vat_returns WHERE id = ?")
        .bind(r1)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(statut, "superseded");
    let (s, b) = poster(&a, r1, "other", "lettre.png", PNG).await;
    assert_eq!(s, 201, "remplacé : {b}");
    let (s, b) = poster(&a, r2, "portal_pdf", "rectificatif.pdf", PDF).await;
    assert_eq!(s, 201, "rectificatif déposé : {b}");
}

/// La concordance annuelle (période 0) porte aussi ses pièces : la route vaut
/// pour tout genre de décompte (reprise croisée de 84-5). La concordance est
/// posée par SQL, déposée, à partir d'une version déposée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concordance_annuelle_porte_ses_pieces(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (r1, _) = depose(&a, 1).await;
    sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, filed_at, \
         filed_by, version, created_by) \
         SELECT company_id, year, 0, '2025-01-01', '2025-12-31', 'annual', 1, 'filed', method, \
         periodicity, consideration, figures, rounding_5ct, '2026-02-01 10:00:00', created_by, \
         1, created_by FROM vat_returns WHERE id = ?",
    )
    .bind(r1)
    .execute(&pool)
    .await
    .unwrap();
    let annuelle: i64 = sqlx::query_scalar("SELECT id FROM vat_returns WHERE kind = 'annual'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (s, b) = poster(&a, annuelle, "portal_pdf", "concordance.pdf", PDF).await;
    assert_eq!(s, 201, "{b}");
    let (s, liste) = get_avec(
        &a,
        &a.admin,
        &format!("/api/v1/vat-returns/{annuelle}/documents"),
    )
    .await;
    assert_eq!(s, 200);
    assert_eq!(liste.as_array().unwrap().len(), 1);
}

// ---------------------------------------------------------------------------
// 7. Le formulaire multipart
// ---------------------------------------------------------------------------

/// Test 7 (AC-1) — sans `kind`, `kind` inconnu, deux `file`, fichier vide, sans
/// `file`, champ inconnu → `400 VALIDATION_ERROR` qui nomme le champ.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn formulaire_multipart(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let fichier = || multipart::Part::bytes(PDF.to_vec()).file_name("a.pdf");
    let cas: Vec<(&str, multipart::Form)> = vec![
        ("kind", multipart::Form::new().part("file", fichier())),
        (
            "kind",
            multipart::Form::new()
                .text("kind", "payment")
                .part("file", fichier()),
        ),
        (
            "file",
            multipart::Form::new()
                .text("kind", "other")
                .part("file", fichier())
                .part("file", fichier()),
        ),
        (
            "file",
            multipart::Form::new().text("kind", "other").part(
                "file",
                multipart::Part::bytes(Vec::new()).file_name("vide.pdf"),
            ),
        ),
        ("file", multipart::Form::new().text("kind", "other")),
        (
            "note",
            multipart::Form::new()
                .text("kind", "other")
                .text("note", "x")
                .part("file", fichier()),
        ),
    ];
    for (champ, form) in cas {
        let (s, b) = poster_avec(&a, &a.admin, id, form).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "VALIDATION_ERROR"),
            "{champ} : {b}"
        );
        assert!(
            b["error"]["message"].as_str().unwrap().contains(champ),
            "le message nomme {champ} : {b}"
        );
    }
    // Revue P1, L6 : un champ sans nom (corps multipart écrit à la main,
    // `reqwest` nommant toujours ses parties) se dit « (sans nom) ».
    let corps = "--frontiere\r\nContent-Disposition: form-data\r\n\r\nx\r\n--frontiere--\r\n";
    let (s, b) = reponse(
        a.client
            .post(format!("{}/api/v1/vat-returns/{id}/documents", a.base_url))
            .bearer_auth(&a.admin)
            .header(
                reqwest::header::CONTENT_TYPE,
                "multipart/form-data; boundary=frontiere",
            )
            .body(corps),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("(sans nom) : champ inconnu"),
        "{b}"
    );
    assert_eq!(nombre_de_pieces(&pool).await, 0);
    assert!(fichiers(a.docs.path()).is_empty());
}

// ---------------------------------------------------------------------------
// 8. La liste et le téléchargement
// ---------------------------------------------------------------------------

/// Test 8 (AC-9, AC-10) — la liste en tableau nu, triée, sans chemin ; le
/// téléchargement et ses en-têtes (nom accentué) ; fichier supprimé du disque
/// ou altéré → `410 VAT_RETURN_DOCUMENT_GONE`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn liste_et_telechargement(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let (b2, _) = brouillon(&a, 2).await;
    let (s, vide) = get_avec(&a, &a.admin, &format!("/api/v1/vat-returns/{b2}/documents")).await;
    assert_eq!((s, vide), (200, json!([])), "un brouillon : liste vide");
    let (_, p1) = poster(&a, id, "portal_pdf", "Reçu été.pdf", PDF).await;
    let (_, p2) = poster(&a, id, "other", "image.png", PNG).await;
    let (s, liste) = get_avec(&a, &a.admin, &format!("/api/v1/vat-returns/{id}/documents")).await;
    assert_eq!(s, 200);
    let liste = liste.as_array().unwrap().clone();
    assert_eq!(
        liste.iter().map(|p| p["id"].clone()).collect::<Vec<_>>(),
        vec![p1["document"]["id"].clone(), p2["document"]["id"].clone()]
    );
    for p in &liste {
        let mut cles: Vec<&str> = p.as_object().unwrap().keys().map(String::as_str).collect();
        cles.sort_unstable();
        assert_eq!(
            cles,
            vec![
                "id",
                "kind",
                "mimeType",
                "originalFilename",
                "sha256",
                "sizeBytes",
                "uploadedAt",
                "uploadedBy",
                "xmlMatchesSnapshot",
            ]
        );
        assert_eq!(p["xmlMatchesSnapshot"], Value::Null);
        assert_eq!(
            p["uploadedBy"],
            json!({ "id": a.admin_user_id, "username": "admin" })
        );
    }
    let doc = p1["document"]["id"].as_i64().unwrap();
    let url = format!("{}/api/v1/vat-returns/{id}/documents/{doc}", a.base_url);
    let resp = a
        .client
        .get(&url)
        .bearer_auth(&a.admin)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let h = resp.headers();
    assert_eq!(h[reqwest::header::CONTENT_TYPE], "application/pdf");
    assert_eq!(h["x-content-type-options"], "nosniff");
    let cd = h[reqwest::header::CONTENT_DISPOSITION].to_str().unwrap();
    assert!(cd.starts_with("attachment;"), "{cd}");
    assert!(
        cd.contains("filename*=UTF-8''Re%C3%A7u%20%C3%A9t%C3%A9.pdf"),
        "{cd}"
    );
    assert_eq!(resp.bytes().await.unwrap().to_vec(), PDF);
    // Altéré : le fichier n'est plus la pièce conservée.
    let chemin = a.docs.path().join(format!("{}.pdf", sha(PDF)));
    let mut altere = PDF.to_vec();
    altere[10] ^= 1;
    std::fs::write(&chemin, &altere).unwrap();
    let (s, b) = get_avec(
        &a,
        &a.admin,
        &format!("/api/v1/vat-returns/{id}/documents/{doc}"),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (410, "VAT_RETURN_DOCUMENT_GONE"),
        "{b}"
    );
    // Absent.
    std::fs::remove_file(&chemin).unwrap();
    let (s, b) = get_avec(
        &a,
        &a.admin,
        &format!("/api/v1/vat-returns/{id}/documents/{doc}"),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (410, "VAT_RETURN_DOCUMENT_GONE"),
        "{b}"
    );
}

// ---------------------------------------------------------------------------
// 9. Multi-société
// ---------------------------------------------------------------------------

/// Test 9 (AC-14, mutations 2 et 3) — un décompte et une pièce d'une société
/// B, vus depuis A → `404 VAT_RETURN_NOT_FOUND` sur les trois routes, aucun
/// fichier écrit ; un `docId` d'un autre décompte de A →
/// `404 VAT_RETURN_DOCUMENT_NOT_FOUND`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn multi_societe(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (r1, _) = depose(&a, 1).await;
    let (r2, _) = depose(&a, 2).await;
    let (_, p) = poster(&a, r1, "portal_pdf", "a.pdf", PDF).await;
    let doc = p["document"]["id"].as_i64().unwrap();
    // Société B : son administrateur voit la société B, jamais A.
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let autre = un_utilisateur(&pool, b_id, "autre", Role::Admin).await;
    let jwt_b = forge_jwt(autre, "Admin", b_id);
    let avant = fichiers(a.docs.path());
    let (s, b) = poster_avec(&a, &jwt_b, r1, formulaire("other", "b.png", PNG)).await;
    assert_eq!((s, code_erreur(&b)), (404, "VAT_RETURN_NOT_FOUND"), "{b}");
    assert_eq!(fichiers(a.docs.path()), avant, "aucun fichier écrit");
    for chemin in [
        format!("/api/v1/vat-returns/{r1}/documents"),
        format!("/api/v1/vat-returns/{r1}/documents/{doc}"),
    ] {
        let (s, b) = get_avec(&a, &jwt_b, &chemin).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (404, "VAT_RETURN_NOT_FOUND"),
            "{chemin}"
        );
    }
    // Un autre décompte de A : la pièce n'en est pas.
    let (s, b) = get_avec(
        &a,
        &a.admin,
        &format!("/api/v1/vat-returns/{r2}/documents/{doc}"),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (404, "VAT_RETURN_DOCUMENT_NOT_FOUND"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "vatReturnId": r2, "documentId": doc })
    );
    let (_, liste) = get_avec(&a, &a.admin, &format!("/api/v1/vat-returns/{r2}/documents")).await;
    assert_eq!(liste, json!([]));
}

// ---------------------------------------------------------------------------
// 10. Rôles et clés
// ---------------------------------------------------------------------------

/// Test 10 (AC-14) — Consultation : `403` au POST, `200` aux GET ; clé `read` :
/// `403 API_KEY_READ_ONLY` ; clé `read-write` : `201`, audit au nom de la clé ;
/// Comptable : `201`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn roles_et_cles(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let lecteur = un_utilisateur(&pool, a.company_id, "lecteur", Role::Consultation).await;
    let jwt_lecteur = forge_jwt(lecteur, "Consultation", a.company_id);
    let (s, _) = poster_avec(&a, &jwt_lecteur, id, formulaire("other", "a.pdf", PDF)).await;
    assert_eq!(s, 403);
    let (s, _) = get_avec(
        &a,
        &jwt_lecteur,
        &format!("/api/v1/vat-returns/{id}/documents"),
    )
    .await;
    assert_eq!(s, 200);
    let (_, lecture) =
        create_key_via_http(&a.client, &a.base_url, &a.admin, "Lecture", "read").await;
    let (s, b) = poster_avec(&a, &lecture, id, formulaire("other", "a.pdf", PDF)).await;
    assert_eq!((s, code_erreur(&b)), (403, "API_KEY_READ_ONLY"), "{b}");
    let (cle_id, ecriture) =
        create_key_via_http(&a.client, &a.base_url, &a.admin, "Écriture", "read-write").await;
    let (s, b) = poster_avec(&a, &ecriture, id, formulaire("other", "a.pdf", PDF)).await;
    assert_eq!(s, 201, "{b}");
    let doc = b["document"]["id"].as_i64().unwrap();
    let (s, _) = get_avec(&a, &lecture, &format!("/api/v1/vat-returns/{id}/documents")).await;
    assert_eq!(s, 200, "une clé `read` lit");
    let (s, _) = get_avec(
        &a,
        &jwt_lecteur,
        &format!("/api/v1/vat-returns/{id}/documents/{doc}"),
    )
    .await;
    assert_eq!(s, 200, "Consultation télécharge");
    let (acteur, cle): (String, Option<i64>) = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id FROM audit_log \
         WHERE action = 'vat_return.document_added'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((acteur.as_str(), cle), ("api_key", Some(cle_id)));
    let comptable = un_utilisateur(&pool, a.company_id, "comptable", Role::Comptable).await;
    let jwt_comptable = forge_jwt(comptable, "Comptable", a.company_id);
    let (s, b) = poster_avec(&a, &jwt_comptable, id, formulaire("other", "b.png", PNG)).await;
    assert_eq!(s, 201, "{b}");
}

// ---------------------------------------------------------------------------
// 11. Aucune suppression
// ---------------------------------------------------------------------------

/// Test 11 (AC-11, C-6a-4) — `DELETE …/documents/{docId}` → `405`, ligne et
/// fichier présents.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aucune_suppression(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let (_, p) = poster(&a, id, "portal_pdf", "a.pdf", PDF).await;
    let doc = p["document"]["id"].as_i64().unwrap();
    for url in [
        format!("{}/api/v1/vat-returns/{id}/documents/{doc}", a.base_url),
        format!("{}/api/v1/vat-returns/{id}/documents", a.base_url),
    ] {
        let resp = a
            .client
            .delete(&url)
            .bearer_auth(&a.admin)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 405, "{url}");
    }
    assert_eq!(nombre_de_pieces(&pool).await, 1);
    assert_eq!(fichiers(a.docs.path()), vec![format!("{}.pdf", sha(PDF))]);
}

// ---------------------------------------------------------------------------
// Mutation 8 — la sentinelle de société dans la transaction d'une pièce
// ---------------------------------------------------------------------------

/// AC-4, mutation 8 — la transaction de la route
/// (`enregistrer_piece_in_tx`) tient la ligne `companies` en exclusif jusqu'au
/// commit : une sonde partagée échoue. Sans le rang 1, le seul verrou de clé
/// étrangère de l'`INSERT` (partagé) la laisserait passer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_transaction_d_une_piece_tient_la_sentinelle(pool: MySqlPool) {
    use kesh_api::middleware::auth::CurrentUser;
    use kesh_api::routes::vat_return_documents::enregistrer_piece_in_tx;
    use kesh_api::services::depots_tva::GenreDePiece;
    use kesh_core::horloge::HorlogeFixe;
    use kesh_db::test_fixtures::sonde_verrou_nowait;
    const SONDE: &str = "SELECT id FROM companies WHERE id = ? LOCK IN SHARE MODE NOWAIT";

    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let user = CurrentUser {
        user_id: a.admin_user_id,
        role: Role::Admin,
        company_id: a.company_id,
        exp: 0,
        api_key_id: None,
        idle_exp: None,
        remember: false,
    };
    let meta = kesh_api::document_storage::store_document(
        a.docs.path(),
        PDF,
        "pdf",
        "a.pdf",
        "application/pdf",
    )
    .unwrap();
    assert!(
        sonde_verrou_nowait(&pool, SONDE, a.company_id).await,
        "témoin"
    );
    let mut tx = pool.begin().await.unwrap();
    let r = enregistrer_piece_in_tx(
        &mut tx,
        &user,
        &HorlogeFixe(instant(INSTANT)),
        id,
        GenreDePiece::PdfDuPortail,
        &meta,
    )
    .await
    .unwrap();
    assert!(!r.doublon);
    assert!(
        !sonde_verrou_nowait(&pool, SONDE, a.company_id).await,
        "la sentinelle de société doit être tenue jusqu'au commit"
    );
    tx.commit().await.unwrap();
    assert!(sonde_verrou_nowait(&pool, SONDE, a.company_id).await);
}

// ---------------------------------------------------------------------------
// 12. La sauvegarde complète
// ---------------------------------------------------------------------------

/// Récrit l'archive en remplaçant le contenu de l'entrée `nom`.
fn archive_avec(octets: &[u8], nom: &str, contenu: &[u8]) -> Vec<u8> {
    let mut entree = zip::ZipArchive::new(std::io::Cursor::new(octets.to_vec())).unwrap();
    let mut sortie = std::io::Cursor::new(Vec::<u8>::new());
    {
        let mut zip = zip::ZipWriter::new(&mut sortie);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for i in 0..entree.len() {
            let mut e = entree.by_index(i).unwrap();
            let n = e.name().unwrap().to_string();
            if e.is_dir() {
                zip.add_directory(n, opts).unwrap();
                continue;
            }
            let mut buf = Vec::new();
            e.read_to_end(&mut buf).unwrap();
            zip.start_file(n.clone(), opts).unwrap();
            if n == nom {
                zip.write_all(contenu).unwrap();
            } else {
                zip.write_all(&buf).unwrap();
            }
        }
        zip.finish().unwrap();
    }
    sortie.into_inner()
}

async fn importer(
    base_url: &str,
    client: &reqwest::Client,
    jwt: &str,
    octets: Vec<u8>,
) -> (u16, Value) {
    reponse(
        client
            .post(format!("{base_url}/api/v1/admin/full-import"))
            .bearer_auth(jwt)
            .multipart(multipart::Form::new().part(
                "file",
                multipart::Part::bytes(octets).file_name("installation.keshbackup"),
            )),
    )
    .await
}

/// Test 12 (AC-13, mutation 6) — l'export emporte `files/{sha}.pdf` ; une
/// archive dont la pièce TVA est altérée est refusée, la pièce nommée ;
/// l'import dans une installation au dossier des documents vide restaure le
/// fichier, d'empreinte vérifiée, et le téléchargement rend `200`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sauvegarde_complete_emporte_les_pieces(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (id, _) = depose(&a, 1).await;
    let (_, p) = poster(&a, id, "portal_pdf", "confirmation.pdf", PDF).await;
    let doc = p["document"]["id"].as_i64().unwrap();
    let jwt = forge_jwt(a.admin_user_id, "Admin", a.company_id);
    let resp = a
        .client
        .get(format!("{}/api/v1/admin/full-export", a.base_url))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let archive = resp.bytes().await.unwrap().to_vec();
    let nom = format!("files/{}.pdf", sha(PDF));
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(archive.clone())).unwrap();
    let mut contenu = Vec::new();
    zip.by_name(&nom)
        .expect("la pièce TVA est dans l'archive")
        .read_to_end(&mut contenu)
        .unwrap();
    assert_eq!(contenu, PDF);

    // Une installation neuve : dossier des documents vide.
    let docs = tempfile::tempdir().unwrap();
    let neuve = servir(etat(&pool, docs.path(), a.backup.path())).await;
    // Pièce altérée (même taille) : refusée, la pièce nommée, rien d'écrit.
    let mut altere = PDF.to_vec();
    altere[10] ^= 1;
    let (s, b) = importer(
        &neuve,
        &a.client,
        &jwt,
        archive_avec(&archive, &nom, &altere),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "INVALID_BACKUP_STRUCTURE"),
        "{b}"
    );
    // Le refus est celui de l'import existant, au message générique : la pièce
    // n'est nommée qu'au journal du serveur (`verifier_piece`, « intégrité
    // SHA-256 invalide pour le fichier files/<empreinte>.pdf »).
    assert!(!b["error"]["message"].as_str().unwrap().is_empty(), "{b}");
    assert!(fichiers(docs.path()).is_empty());
    // L'archive intacte : la pièce est restaurée et se télécharge.
    let (s, b) = importer(&neuve, &a.client, &jwt, archive).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["filesMissing"], 0, "{b}");
    let restaure = std::fs::read(docs.path().join(format!("{}.pdf", sha(PDF)))).unwrap();
    assert_eq!(sha(&restaure), sha(PDF));
    let resp = a
        .client
        .get(format!("{neuve}/api/v1/vat-returns/{id}/documents/{doc}"))
        .bearer_auth(&jwt)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(resp.bytes().await.unwrap().to_vec(), PDF);
}
