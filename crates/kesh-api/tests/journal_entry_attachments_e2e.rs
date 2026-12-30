//! Story 41-4a (#235) — les pièces jointes à une écriture, **par HTTP** :
//! joindre, lire, lister les pièces à rattacher, rattacher, effacer ; les gels,
//! l'audit, les droits, les courses.
//!
//! Montage : `common::tva` (société seedée, exercice 2020-2030), un dossier des
//! documents temporaire **propre au test**, l'horloge arrêtée sur [`INSTANT`].
//! Fixtures fictives. Pré-requis : MariaDB démarré.
//!
//! Les justificatifs (`GET /journal-entries/{id}/documents`) sont à
//! `journal_entry_documents_e2e.rs`.

mod common;

use std::path::Path;

use chrono::NaiveDate;
use kesh_api::routes::journal_entry_documents::{MAX_BYTES, MAX_PER_ENTRY};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{NewJournalEntry, NewJournalEntryLine, NewUser, Role};
use kesh_db::repositories::{journal_entries, journal_entry_documents, users};
use kesh_db::test_fixtures::attendre_des_requetes_en_cours;
use reqwest::Method;
use reqwest::multipart::{Form, Part};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

use common::audit_traces::create_key_via_http;
use common::decompte_tva;
use common::tva::{Ctx, code_erreur, d, forge_jwt, instant, setup_avec_documents};

const INSTANT: &str = decompte_tva::INSTANT;

const PDF: &[u8] = b"%PDF-1.4\n% recu fictif 41-4a\n%%EOF\n";
const PNG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0, 16, 0x4A, 0x46, 0x49, 0x46];

/// Le contexte d'un test.
struct App {
    c: Ctx,
    docs: tempfile::TempDir,
}

async fn monter(pool: &MySqlPool) -> App {
    let docs = tempfile::tempdir().unwrap();
    let c = setup_avec_documents(pool, instant(INSTANT), docs.path()).await;
    App { c, docs }
}

impl App {
    fn pool(&self) -> &MySqlPool {
        &self.c.pool
    }

    /// Une requête JSON (sans corps si `Null`) au jeton donné.
    async fn req(&self, jeton: &str, m: Method, chemin: &str, corps: Value) -> (u16, Value) {
        let mut r = self
            .c
            .client
            .request(m, format!("{}/api/v1{chemin}", self.c.base_url))
            .bearer_auth(jeton);
        if !corps.is_null() {
            r = r.json(&corps);
        }
        lire(r).await
    }

    async fn joindre_avec(&self, jeton: &str, entry: i64, form: Form) -> (u16, Value) {
        lire(requete_joindre(&self.c, jeton, entry).multipart(form)).await
    }

    async fn joindre(&self, entry: i64, nom: &str, octets: &[u8]) -> (u16, Value) {
        self.joindre_avec(&self.c.admin, entry, formulaire(nom, octets))
            .await
    }

    /// Joint et rend l'identifiant de la pièce (`201` exigé).
    async fn jointe(&self, entry: i64, nom: &str, octets: &[u8]) -> i64 {
        let (s, b) = self.joindre(entry, nom, octets).await;
        assert_eq!(s, 201, "{b}");
        b["document"]["id"].as_i64().unwrap()
    }

    async fn rattacher(&self, doc: i64, entry: i64) -> (u16, Value) {
        self.req(
            &self.c.admin,
            Method::POST,
            &format!("/journal-entry-documents/{doc}/attach"),
            json!({ "journalEntryId": entry }),
        )
        .await
    }

    async fn effacer(&self, doc: i64) -> (u16, Value) {
        self.req(
            &self.c.admin,
            Method::DELETE,
            &format!("/journal-entry-documents/{doc}"),
            Value::Null,
        )
        .await
    }

    async fn a_rattacher(&self) -> Value {
        let (s, b) = self
            .req(
                &self.c.admin,
                Method::GET,
                "/journal-entry-documents",
                Value::Null,
            )
            .await;
        assert_eq!(s, 200, "{b}");
        b
    }

    /// L'`editPermission` d'une écriture.
    async fn permission(&self, entry: i64) -> Value {
        let (s, b) = self
            .req(
                &self.c.admin,
                Method::GET,
                &format!("/journal-entries/{entry}"),
                Value::Null,
            )
            .await;
        assert_eq!(s, 200, "{b}");
        b["editPermission"].clone()
    }

    /// Une écriture de deux lignes, `1000` à `3000`.
    async fn ecriture(&self, date: NaiveDate, description: &str) -> i64 {
        ecriture_entre(self, date, description, "1000", "3000").await
    }

    /// Une pièce à rattacher : jointe à une écriture que la route supprime.
    async fn orpheline(&self, description: &str, octets: &[u8]) -> i64 {
        let e = self.ecriture(d(2026, 2, 10), description).await;
        let doc = self.jointe(e, "recu.pdf", octets).await;
        self.supprimer_l_ecriture(e).await;
        doc
    }

    async fn supprimer_l_ecriture(&self, entry: i64) {
        let (s, b) = self
            .req(
                &self.c.admin,
                Method::DELETE,
                &format!("/journal-entries/{entry}"),
                Value::Null,
            )
            .await;
        assert_eq!(s, 204, "{b}");
    }
}

/// Une requête de joindre, sans son corps.
fn requete_joindre(c: &Ctx, jeton: &str, entry: i64) -> reqwest::RequestBuilder {
    c.client
        .post(format!(
            "{}/api/v1/journal-entries/{entry}/documents",
            c.base_url
        ))
        .bearer_auth(jeton)
}

async fn lire(r: reqwest::RequestBuilder) -> (u16, Value) {
    let resp = r.send().await.unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    (
        status,
        serde_json::from_str(&text).unwrap_or(Value::String(text)),
    )
}

fn formulaire(nom: &str, octets: &[u8]) -> Form {
    Form::new().part(
        "file",
        Part::bytes(octets.to_vec()).file_name(nom.to_string()),
    )
}

async fn ecriture_entre(
    a: &App,
    date: NaiveDate,
    description: &str,
    debit: &str,
    credit: &str,
) -> i64 {
    let s = &a.c.seeded;
    let ligne = |compte: &str, debit: Decimal, credit: Decimal| NewJournalEntryLine {
        account_id: s.accounts[compte],
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat: None,
    };
    let fy: i64 = sqlx::query_scalar(
        "SELECT id FROM fiscal_years WHERE company_id = ? AND ? BETWEEN start_date AND end_date",
    )
    .bind(s.company_id)
    .bind(date)
    .fetch_one(a.pool())
    .await
    .unwrap();
    journal_entries::create(
        a.pool(),
        fy,
        Acteur::utilisateur(s.admin_user_id),
        NewJournalEntry {
            company_id: s.company_id,
            entry_date: date,
            journal: Journal::OD,
            description: description.into(),
            project_id: None,
            lines: vec![
                ligne(debit, dec!(70), Decimal::ZERO),
                ligne(credit, Decimal::ZERO, dec!(70)),
            ],
        },
    )
    .await
    .unwrap()
    .entry
    .id
}

fn sha(octets: &[u8]) -> String {
    format!("{:x}", Sha256::digest(octets))
}

/// Les fichiers du dossier des documents (temporaires compris).
fn fichiers(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    v.sort();
    v
}

/// Une ligne de la table : `(id, écriture, nom, ancien numéro)`.
type Ligne = (i64, Option<i64>, String, Option<i64>);

/// Les pièces, et le dernier identifiant d'audit : ce qu'un refus ne change pas.
async fn photo(pool: &MySqlPool) -> (Vec<Ligne>, i64) {
    let lignes = sqlx::query_as(
        "SELECT id, journal_entry_id, original_filename, former_entry_number \
         FROM journal_entry_documents ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    (lignes, common::audit_traces::max_audit_id(pool).await)
}

/// Sème `n` pièces sur une écriture, sans fichier.
async fn semer(pool: &MySqlPool, company_id: i64, entry: i64, user: i64, n: i64) {
    for i in 0..n {
        let h = sha(format!("semee-{entry}-{i}").as_bytes());
        sqlx::query(
            "INSERT INTO journal_entry_documents (company_id, journal_entry_id, storage_path, \
             original_filename, size_bytes, sha256, uploaded_at, uploaded_by) \
             VALUES (?, ?, CONCAT(?, '.bin'), 'semee.bin', 1, ?, NOW(3), ?)",
        )
        .bind(company_id)
        .bind(entry)
        .bind(&h)
        .bind(&h)
        .bind(user)
        .execute(pool)
        .await
        .unwrap();
    }
}

async fn nombre_sur(pool: &MySqlPool, entry: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entry_documents WHERE journal_entry_id = ?")
        .bind(entry)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn executer(pool: &MySqlPool, sql: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(pool)
        .await
        .unwrap();
}

/// Un exercice 2026 de statut donné après celui du montage, ramené à 2025.
async fn exercice_2026(a: &App, statut: &str) {
    let cid = a.c.seeded.company_id;
    executer(
        a.pool(),
        &format!(
            "UPDATE fiscal_years SET end_date = '2025-12-31' WHERE id = {}; \
             INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
             VALUES ({cid}, 'Exercice 2026', '2026-01-01', '2026-12-31', '{statut}')",
            a.c.seeded.fiscal_year_id
        ),
    )
    .await;
}

// ---------------------------------------------------------------------------
// Joindre et lire
// ---------------------------------------------------------------------------

/// AC1, AC4 — le contenu décide du stockage et du type rendu, quels que soient
/// le nom et le type annoncés ; les octets reviennent, en `attachment` et
/// `nosniff`. Tue M1 (`detect_content_kind`, qui reconnaît le XML) et M2 (type
/// tiré du nom).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn tout_type_se_joint_et_le_contenu_decide_du_type_rendu(pool: MySqlPool) {
    let a = monter(&pool).await;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    let html: &[u8] = b"<!doctype html><script>alert(1)</script>";
    let xml: &[u8] = b"<?xml version=\"1.0\"?><racine/>";
    let svg: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
    const BRUT: &str = "application/octet-stream";
    for (nom, annonce, octets, ext, attendu) in [
        (
            "reçu été.pdf",
            "application/pdf",
            PDF,
            "pdf",
            "application/pdf",
        ),
        ("image.txt", "text/plain", PNG, "png", "image/png"),
        ("photo.html", "text/html", JPEG, "jpg", "image/jpeg"),
        ("faux.pdf", "application/pdf", html, "bin", BRUT),
        ("lettre.xml", "application/xml", xml, "bin", BRUT),
        ("logo.svg", "image/svg+xml", svg, "bin", BRUT),
    ] {
        let part = Part::bytes(octets.to_vec())
            .file_name(nom)
            .mime_str(annonce)
            .unwrap();
        let (s, b) = a
            .joindre_avec(&a.c.admin, e, Form::new().part("file", part))
            .await;
        assert_eq!(s, 201, "{nom} : {b}");
        let doc = &b["document"];
        let id = doc["id"].as_i64().unwrap();
        assert_eq!(
            b,
            json!({
                "document": {
                    "id": id,
                    "journalEntryId": e,
                    "fileName": nom,
                    "sizeBytes": octets.len(),
                    "contentType": attendu,
                    "sha256": sha(octets),
                    "uploadedAt": "2026-03-15T10:00:00",
                    "formerEntry": null,
                },
                "duplicate": false,
            }),
            "{nom}"
        );
        let fichier = a.docs.path().join(format!("{}.{ext}", sha(octets)));
        assert_eq!(std::fs::read(&fichier).unwrap(), octets, "{nom}");

        let r =
            a.c.client
                .get(format!(
                    "{}/api/v1/journal-entry-documents/{id}",
                    a.c.base_url
                ))
                .bearer_auth(&a.c.admin)
                .send()
                .await
                .unwrap();
        assert_eq!(r.status(), 200, "{nom}");
        let en_tete = |n: &str| r.headers()[n].to_str().unwrap().to_string();
        assert_eq!(en_tete("content-type"), attendu, "{nom}");
        assert_eq!(en_tete("x-content-type-options"), "nosniff", "{nom}");
        let disposition = en_tete("content-disposition");
        assert!(disposition.starts_with("attachment"), "{disposition}");
        if nom.is_ascii() {
            assert!(disposition.contains(nom), "{disposition}");
        }
        assert_eq!(r.bytes().await.unwrap().as_ref(), octets, "{nom}");
    }
    assert_eq!(fichiers(a.docs.path()).len(), 6);
}

/// AC2 — une requête refusée n'écrit ni ligne, ni fichier, ni trace. Tue M3 (le
/// fichier écrit avant la lecture préalable de l'écriture).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_requete_refusee_n_ecrit_rien(pool: MySqlPool) {
    let a = monter(&pool).await;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    let doc = a.orpheline("Écriture disparue", PNG).await;
    let avant = (photo(&pool).await, fichiers(a.docs.path()));
    let part = || Part::bytes(PDF.to_vec()).file_name("a.pdf");
    let brut = |type_: &'static str, corps: &'static str| {
        requete_joindre(&a.c, &a.c.admin, e)
            .header("content-type", type_)
            .body(corps)
    };
    let form = |f: Form| requete_joindre(&a.c, &a.c.admin, e).multipart(f);
    const M: &str = "multipart/form-data; boundary=x";
    for (cas, requete, champ) in [
        (
            "sans en-tête multipart",
            brut("application/json", "{}"),
            json!(null),
        ),
        (
            "sans délimiteur",
            brut("multipart/form-data", "a"),
            json!(null),
        ),
        ("illisible", brut(M, "--x\r\nsans fin"), json!(null)),
        ("aucun champ", brut(M, "--x--\r\n"), json!("file")),
        (
            "fichier vide",
            form(formulaire("a.pdf", b"")),
            json!("file"),
        ),
        (
            "champ répété",
            form(Form::new().part("file", part()).part("file", part())),
            json!("file"),
        ),
        (
            "champ inconnu",
            form(Form::new().part("file", part()).text("kind", "other")),
            json!("kind"),
        ),
    ] {
        let (s, b) = lire(requete).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "JOURNAL_ENTRY_DOCUMENT_INVALID"),
            "{cas} : {b}"
        );
        assert_eq!(b["error"]["details"], json!({ "field": champ }), "{cas}");
        let message = b["error"]["message"].as_str().unwrap();
        assert!(!message.contains("error-"), "{cas} : {message}");
    }

    // Le corps d'`attach`.
    for corps in [json!({}), json!({ "journalEntryId": "x" }), json!([])] {
        let (s, b) = a
            .req(
                &a.c.admin,
                Method::POST,
                &format!("/journal-entry-documents/{doc}/attach"),
                corps.clone(),
            )
            .await;
        assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{corps}");
    }

    // Une écriture inconnue.
    let (s, b) = a.joindre(e + 9999, "a.pdf", PDF).await;
    assert_eq!((s, code_erreur(&b)), (404, "NOT_FOUND"), "{b}");
    let (s, b) = a.rattacher(doc, e + 9999).await;
    assert_eq!((s, code_erreur(&b)), (404, "NOT_FOUND"), "{b}");

    assert_eq!((photo(&pool).await, fichiers(a.docs.path())), avant);
}

/// AC2 — la borne de 10 Mio, vue par le handler puis par la couche de la route.
/// Tue M19 (retirer `DefaultBodyLimit` : la limite d'axum, 2 Mo, s'applique).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn dix_mio_passent_un_octet_de_plus_non(pool: MySqlPool) {
    let a = monter(&pool).await;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    for taille in [MAX_BYTES + 1, MAX_BYTES + 200 * 1024] {
        let (s, b) = a.joindre(e, "gros.bin", &vec![7; taille]).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (413, "JOURNAL_ENTRY_DOCUMENT_TOO_LARGE"),
            "{taille} : {b}"
        );
        assert_eq!(b["error"]["details"], json!({ "maxBytes": MAX_BYTES }));
        assert!(b["error"]["message"].as_str().unwrap().contains("10 Mio"));
    }
    assert_eq!(nombre_sur(&pool, e).await, 0);
    assert_eq!(fichiers(a.docs.path()), Vec::<String>::new());

    let (s, b) = a.joindre(e, "juste.bin", &vec![7; MAX_BYTES]).await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["document"]["sizeBytes"], MAX_BYTES);
}

/// AC4 — fichier retiré, puis altéré : `410` ; le même fichier joint de nouveau
/// le répare et rend `200`. Tue M5 (retirer la comparaison d'empreinte).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_fichier_absent_ou_altere_rend_410_et_se_repare(pool: MySqlPool) {
    let a = monter(&pool).await;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    let doc = a.jointe(e, "recu.pdf", PDF).await;
    let chemin = a.docs.path().join(format!("{}.pdf", sha(PDF)));
    let lecture = || async {
        a.req(
            &a.c.admin,
            Method::GET,
            &format!("/journal-entry-documents/{doc}"),
            Value::Null,
        )
        .await
    };
    for altere in [false, true] {
        if altere {
            std::fs::write(&chemin, b"%PDF-1.4 autre").unwrap();
        } else {
            std::fs::remove_file(&chemin).unwrap();
        }
        let (s, b) = lecture().await;
        assert_eq!(
            (s, code_erreur(&b)),
            (410, "JOURNAL_ENTRY_DOCUMENT_GONE"),
            "altéré : {altere} : {b}"
        );
        assert_eq!(b["error"]["details"], json!({ "documentId": doc }));
        // Story 120-7c (#2317) — qui peut agir, sans ordre donné à tous.
        let texte = b["error"]["message"].as_str().unwrap();
        assert!(
            texte.contains("un comptable ou un administrateur peut joindre de nouveau")
                && !texte.contains("restaurez"),
            "{texte}"
        );

        let (s, b) = a.joindre(e, "autre-nom.pdf", PDF).await;
        assert_eq!((s, b["duplicate"].clone()), (200, json!(true)), "{b}");
        assert_eq!(b["document"]["id"], doc);
        assert_eq!(b["document"]["fileName"], "recu.pdf");
        assert_eq!(std::fs::read(&chemin).unwrap(), PDF);
        assert_eq!(lecture().await.0, 200);
    }
}

// ---------------------------------------------------------------------------
// Les gels
// ---------------------------------------------------------------------------

/// Une écriture sous un gel : ses pièces de départ et le code attendu pour
/// joindre et pour effacer (`None` : permis).
struct Cas {
    nom: &'static str,
    entry: i64,
    jointe: i64,
    joindre: Option<&'static str>,
    effacer: Option<&'static str>,
    /// Ce que dit le message d'effacement refusé.
    dit: &'static str,
}

/// Chaque geste rend ce qu'annonce `editPermission` de la même écriture ; un
/// refus ne change rien. `orpheline` se rattache à l'écriture.
async fn verifier(a: &App, cas: &Cas, orpheline: i64, octets: &[u8]) {
    let nom = cas.nom;
    let p = a.permission(cas.entry).await;
    let avant = photo(a.pool()).await;

    let refus = |geste: &str, (s, b): (u16, Value), code: &str| {
        assert_eq!(
            (s, code_erreur(&b)),
            (409, "JOURNAL_ENTRY_DOCUMENT_FROZEN"),
            "{nom}, {geste} : {b}"
        );
        assert_eq!(p[geste]["verdict"], "refused", "{nom} : {p}");
        assert_eq!(p[geste]["cause"]["code"], code, "{nom} : {p}");
        assert_eq!(
            b["error"]["details"],
            json!({ "cause": p[geste]["cause"] }),
            "{nom}, {geste}"
        );
        b["error"]["message"].as_str().unwrap().to_string()
    };
    if let Some(code) = cas.joindre {
        let message = refus(
            "attachDocument",
            a.joindre(cas.entry, "n.bin", octets).await,
            code,
        );
        assert!(message.contains("ne se joint"), "{nom} : {message}");
        // Rattacher est jugé comme joindre, sur la cible.
        refus(
            "attachDocument",
            a.rattacher(orpheline, cas.entry).await,
            code,
        );
    }
    if let Some(code) = cas.effacer {
        let message = refus("deleteDocument", a.effacer(cas.jointe).await, code);
        assert!(
            message.contains("ne s’efface plus") && message.contains(cas.dit),
            "{nom} : {message}"
        );
    }
    assert_eq!(photo(a.pool()).await, avant, "{nom} : un refus change tout");

    if cas.joindre.is_none() {
        assert_eq!(p["attachDocument"]["verdict"], "allowed", "{nom} : {p}");
        let (s, b) = a.joindre(cas.entry, "n.bin", octets).await;
        assert_eq!(s, 201, "{nom} : {b}");
        let (s, b) = a.rattacher(orpheline, cas.entry).await;
        assert_eq!(s, 200, "{nom} : {b}");
    }
    if cas.effacer.is_none() {
        assert_eq!(p["deleteDocument"]["verdict"], "allowed", "{nom} : {p}");
        let (s, b) = a.effacer(cas.jointe).await;
        assert_eq!(s, 204, "{nom} : {b}");
    }
}

/// AC5 — une case par gel et par geste, hors décomptes de TVA. Tue M6 (effacer
/// demande `AttachDocument`) et M20 (`attach` ne juge pas les gels).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chaque_gel_refuse_ce_qu_annonce_edit_permission(pool: MySqlPool) {
    struct Prevu {
        nom: &'static str,
        gel: &'static str,
        joindre: Option<&'static str>,
        effacer: Option<&'static str>,
        dit: &'static str,
    }
    let a = monter(&pool).await;
    exercice_2026(&a, "Open").await;
    let e = a.ecriture(d(2025, 5, 5), "Achat de 2025").await;
    let cid = a.c.seeded.company_id;
    let [caisse, fy] = [a.c.seeded.accounts["1000"], a.c.seeded.fiscal_year_id];
    let lever = format!(
        "UPDATE accounts SET frozen_full_through = NULL, frozen_amounts_through = NULL \
         WHERE id = {caisse}; \
         UPDATE companies SET books_locked_through = NULL WHERE id = {cid}; \
         UPDATE fiscal_years SET status = 'Open' WHERE company_id = {cid}"
    );
    let gels = [
        Prevu {
            nom: "aucun gel",
            gel: "SELECT 1",
            joindre: None,
            effacer: None,
            dit: "",
        },
        Prevu {
            nom: "exercice clos",
            gel: "UPDATE fiscal_years SET status = 'Closed' WHERE id = FY",
            joindre: None,
            effacer: Some("FISCAL_YEAR_CLOSED"),
            dit: "« Exercice CI 2020-2030 »",
        },
        Prevu {
            nom: "exercice postérieur clos",
            gel: "UPDATE fiscal_years SET status = 'Closed' WHERE name = 'Exercice 2026'",
            joindre: None,
            effacer: Some("LATER_FISCAL_YEAR_CLOSED"),
            dit: "« Exercice 2026 », exercice postérieur",
        },
        Prevu {
            nom: "période verrouillée, borne incluse",
            gel: "UPDATE companies SET books_locked_through = '2025-05-05' WHERE id = CID",
            joindre: None,
            effacer: Some("PERIOD_LOCKED"),
            dit: "05.05.2025",
        },
        Prevu {
            nom: "gel complet, borne incluse",
            gel: "UPDATE accounts SET frozen_full_through = '2025-05-05' WHERE id = CAISSE",
            joindre: Some("ACCOUNT_FROZEN_FULL"),
            effacer: Some("ACCOUNT_FROZEN_FULL"),
            dit: "Le compte 1000 est gelé complètement jusqu’au 05.05.2025",
        },
        Prevu {
            nom: "gel des montants",
            gel: "UPDATE accounts SET frozen_amounts_through = '2025-12-31' WHERE id = CAISSE",
            joindre: None,
            effacer: None,
            dit: "",
        },
    ];
    for (i, g) in gels.iter().enumerate() {
        let jointe = a.jointe(e, "j.bin", format!("jointe {i}").as_bytes()).await;
        let orpheline = a
            .orpheline(
                &format!("Disparue {i}"),
                format!("orpheline {i}").as_bytes(),
            )
            .await;
        executer(
            &pool,
            &g.gel
                .replace("CAISSE", &caisse.to_string())
                .replace("CID", &cid.to_string())
                .replace("FY", &fy.to_string()),
        )
        .await;
        let cas = Cas {
            nom: g.nom,
            entry: e,
            jointe,
            joindre: g.joindre,
            effacer: g.effacer,
            dit: g.dit,
        };
        verifier(&a, &cas, orpheline, format!("neuve {i}").as_bytes()).await;
        executer(&pool, &lever).await;
    }
}

/// AC5 — un décompte de TVA déposé ne porte pas sur les pièces : une écriture
/// comptée, et une écriture sans TVA datée de sa période, les laissent libres.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_decompte_de_tva_depose_laisse_les_pieces_libres(pool: MySqlPool) {
    let docs = tempfile::tempdir().unwrap();
    let c = setup_avec_documents(&pool, instant(INSTANT), docs.path()).await;
    let m = decompte_tva::monter_sur(&pool, c).await;
    decompte_tva::vente_et_achat(&m, ("2025-02-10", "2025-02-12")).await;
    let comptee: i64 =
        sqlx::query_scalar("SELECT MIN(id) FROM journal_entries WHERE entry_date = '2025-02-10'")
            .fetch_one(&pool)
            .await
            .unwrap();
    let a = App { c: m.c, docs };
    let sans_tva = a.ecriture(d(2025, 2, 20), "Sans TVA").await;
    let mut cas = Vec::new();
    for (nom, entry) in [("comptée", comptee), ("dans la période", sans_tva)] {
        let jointe = a.jointe(entry, "j.bin", nom.as_bytes()).await;
        let orpheline = a
            .orpheline(nom, format!("orpheline {nom}").as_bytes())
            .await;
        cas.push((
            Cas {
                nom,
                entry,
                jointe,
                joindre: None,
                effacer: None,
                dit: "",
            },
            orpheline,
        ));
    }
    decompte_tva::deposer_initial(&a.c, 1).await;
    for ((cas, orpheline), gel) in cas.iter().zip(["VAT_RETURN_FROZEN", "VAT_PERIOD_FILED"]) {
        let p = a.permission(cas.entry).await;
        assert_eq!(p["freezes"][0]["code"], gel, "montage : {p}");
        verifier(&a, cas, *orpheline, format!("neuve {}", cas.nom).as_bytes()).await;
    }
}

/// AC5 — une pièce à rattacher s'efface toujours, même si l'écriture disparue
/// était dans un exercice clos ou sous le verrou. Tue M7 (juger
/// `former_entry_date`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_piece_a_rattacher_s_efface_toujours(pool: MySqlPool) {
    let a = monter(&pool).await;
    let close = a.orpheline("Exercice clos", b"a").await;
    let verrou = a.orpheline("Sous le verrou", b"b").await;
    executer(
        &pool,
        "UPDATE companies SET books_locked_through = '2026-02-28'",
    )
    .await;
    assert_eq!(a.effacer(verrou).await.0, 204);
    executer(&pool, "UPDATE fiscal_years SET status = 'Closed'").await;
    let (s, b) = a.effacer(close).await;
    assert_eq!(s, 204, "{b}");
    assert_eq!(a.a_rattacher().await, json!([]));
}

// ---------------------------------------------------------------------------
// Les pièces et un décompte de TVA déposé (41-8)
// ---------------------------------------------------------------------------

/// Une société dont le premier trimestre 2025 porte une écriture **comptée** au
/// décompte et une écriture sans code TVA.
struct Trimestre {
    a: App,
    /// Code de vente au taux normal.
    normal: i64,
    comptee: i64,
    sans_tva: i64,
}

async fn trimestre(pool: &MySqlPool) -> Trimestre {
    let docs = tempfile::tempdir().unwrap();
    let c = setup_avec_documents(pool, instant(INSTANT), docs.path()).await;
    let m = decompte_tva::monter_sur(pool, c).await;
    let corps = common::tva::vente(&m.c, "2025-02-10", m.normal, "1000.00", "81.00");
    let comptee = common::tva::saisir(&m.c, corps).await;
    let a = App { c: m.c, docs };
    let sans_tva = a.ecriture(d(2025, 2, 20), "Sans TVA").await;
    Trimestre {
        a,
        normal: m.normal,
        comptee,
        sans_tva,
    }
}

impl App {
    /// `GET` de l'administrateur, `200` exigé : le corps tel qu'il arrive.
    async fn brut(&self, chemin: &str) -> Vec<u8> {
        let r = self
            .c
            .client
            .get(format!("{}/api/v1{chemin}", self.c.base_url))
            .bearer_auth(&self.c.admin)
            .send()
            .await
            .unwrap();
        let (s, b) = (r.status().as_u16(), r.bytes().await.unwrap());
        assert_eq!(s, 200, "{chemin} : {}", String::from_utf8_lossy(&b));
        b.to_vec()
    }

    /// Un `POST` de l'administrateur au statut attendu ; rend le corps.
    async fn poster(&self, chemin: &str, corps: Value, attendu: u16) -> Value {
        let (s, b) = self.req(&self.c.admin, Method::POST, chemin, corps).await;
        assert_eq!(s, attendu, "{chemin} : {b}");
        b
    }

    /// Les justificatifs d'une écriture : `(genre, identifiant, nom)`.
    async fn justificatifs(&self, entry: i64) -> Vec<(String, i64, String)> {
        let b: Value = serde_json::from_slice(
            &self
                .brut(&format!("/journal-entries/{entry}/documents"))
                .await,
        )
        .unwrap();
        let texte = |v: &Value| v.as_str().unwrap().to_string();
        b.as_array()
            .unwrap()
            .iter()
            .map(|j| {
                (
                    texte(&j["kind"]),
                    j["id"].as_i64().unwrap(),
                    texte(&j["fileName"]),
                )
            })
            .collect()
    }

    /// Joint, relit (liste et octets), efface, relit : les deux gestes et les
    /// deux lectures, tous permis.
    async fn joindre_relire_effacer(&self, entry: i64, nom: &str, octets: &[u8]) {
        let avant = self.justificatifs(entry).await;
        let doc = self.jointe(entry, nom, octets).await;
        let neuve = ("entryDocument".to_string(), doc, nom.to_string());
        assert!(self.justificatifs(entry).await.contains(&neuve), "{nom}");
        assert_eq!(
            self.brut(&format!("/journal-entry-documents/{doc}")).await,
            octets,
            "{nom}"
        );
        let (s, b) = self.effacer(doc).await;
        assert_eq!(s, 204, "{nom} : {b}");
        assert_eq!(self.justificatifs(entry).await, avant, "{nom}");
    }

    /// Les gels d'une écriture, par leur code, du plus strict au moins strict.
    async fn gels(&self, entry: i64) -> Vec<String> {
        self.permission(entry).await["freezes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["code"].as_str().unwrap().to_string())
            .collect()
    }
}

/// Les sommes de contrôle des tables données : toutes les lignes, toutes les
/// colonnes, horodatages compris.
async fn sommes(pool: &MySqlPool, tables: &[&str]) -> Vec<(String, Vec<u8>)> {
    use sqlx::Row;
    let mut v = Vec::new();
    for t in tables {
        let ligne = sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CHECKSUM TABLE {t}")))
            .fetch_one(pool)
            .await
            .unwrap();
        let somme: Option<i64> = ligne.try_get_unchecked(1).unwrap();
        let somme = somme.unwrap_or_else(|| panic!("{t} : aucune somme"));
        v.push((format!("table {t}"), somme.to_string().into_bytes()));
    }
    v
}

/// Tout ce qu'un décompte déposé fixe, à l'octet près : ses tables, et ce que
/// l'API en rend — le détail et ses chiffres, l'instantané, le XML déposé, la
/// concordance de la période et son formulaire.
async fn depot(a: &App, decompte: i64) -> Vec<(String, Vec<u8>)> {
    let mut v = sommes(
        a.pool(),
        &[
            "vat_returns",
            "vat_return_lines",
            "vat_return_documents",
            "vat_return_settlement_cancellations",
        ],
    )
    .await;
    for chemin in [
        format!("/vat-returns/{decompte}"),
        format!("/vat-returns/{decompte}/lines"),
        format!("/vat-returns/{decompte}/xml"),
        format!("/vat-returns/{decompte}/documents"),
        "/vat-periods/2025/1/concordance".to_string(),
        "/vat-periods/2025/1/form".to_string(),
    ] {
        let corps = a.brut(&chemin).await;
        v.push((chemin, corps));
    }
    v
}

/// Les écritures, à l'octet près : leurs tables et le détail de chacune.
async fn livres(a: &App, entries: &[i64]) -> Vec<(String, Vec<u8>)> {
    let mut v = sommes(a.pool(), &["journal_entries", "journal_entry_lines"]).await;
    for e in entries {
        let chemin = format!("/journal-entries/{e}");
        let corps = a.brut(&chemin).await;
        v.push((chemin, corps));
    }
    v
}

/// Compare deux relevés, en nommant ce qui diffère.
fn inchange(avant: &[(String, Vec<u8>)], apres: &[(String, Vec<u8>)], quand: &str) {
    for ((nom, x), (_, y)) in avant.iter().zip(apres) {
        assert!(
            x == y,
            "{quand} : {nom} a changé\n{}\n{}",
            String::from_utf8_lossy(x),
            String::from_utf8_lossy(y)
        );
    }
    assert_eq!(avant.len(), apres.len());
}

/// Rouvre un décompte, saisit une vente de plus, dépose le rectificatif ; rend
/// son identifiant. `entre` se joue tant que la période est rouverte.
async fn rectifier(t: &Trimestre, id: i64, entre: impl AsyncFnOnce()) -> i64 {
    let a = &t.a;
    let v = decompte_tva::version(&a.c, id).await;
    let b = a
        .poster(
            &format!("/vat-returns/{id}/reopen"),
            json!({ "version": v, "motif": "Vente oubliée" }),
            200,
        )
        .await;
    entre().await;
    let corps = common::tva::vente(&a.c, "2025-03-05", t.normal, "500.00", "40.50");
    common::tva::saisir(&a.c, corps).await;
    let r = a
        .poster(
            &format!("/vat-returns/{id}/corrections"),
            json!({ "version": b["version"] }),
            201,
        )
        .await;
    let neuf = r["id"].as_i64().unwrap();
    a.poster(
        &format!("/vat-returns/{neuf}/file"),
        json!({ "version": r["version"], "acknowledgeStale": true }),
        200,
    )
    .await;
    neuf
}

/// 41-8 — joindre, relire et effacer dans une période déposée, sur l'écriture
/// comptée comme sur l'écriture sans code TVA, ne changent pas un octet du
/// décompte, de son instantané, de ses chiffres, de son XML ni de sa
/// concordance, ni de l'écriture. Sonde : la réouverture, elle, se voit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_pieces_ne_changent_ni_le_decompte_depose_ni_l_ecriture(pool: MySqlPool) {
    let t = trimestre(&pool).await;
    let a = &t.a;
    let entries = [t.comptee, t.sans_tva];
    let id = decompte_tva::deposer_initial(&a.c, 1).await;
    assert_eq!(
        a.gels(t.comptee).await,
        ["VAT_RETURN_FROZEN", "VAT_PERIOD_FILED"]
    );
    assert_eq!(a.gels(t.sans_tva).await, ["VAT_PERIOD_FILED"]);
    let (depose, ecritures) = (depot(a, id).await, livres(a, &entries).await);

    for (quand, entry) in [("comptée", t.comptee), ("sans code TVA", t.sans_tva)] {
        // La pièce présente, puis effacée : les deux états se comparent.
        let doc = a.jointe(entry, "recu.pdf", quand.as_bytes()).await;
        inchange(&depose, &depot(a, id).await, &format!("jointe, {quand}"));
        inchange(
            &ecritures,
            &livres(a, &entries).await,
            &format!("jointe, {quand}"),
        );
        a.joindre_relire_effacer(entry, "releve.pdf", PDF).await;
        assert_eq!(a.effacer(doc).await.0, 204, "{quand}");
        inchange(&depose, &depot(a, id).await, &format!("effacée, {quand}"));
        inchange(
            &ecritures,
            &livres(a, &entries).await,
            &format!("effacée, {quand}"),
        );
    }

    let v = decompte_tva::version(&a.c, id).await;
    a.poster(
        &format!("/vat-returns/{id}/reopen"),
        json!({ "version": v, "motif": "Sonde" }),
        200,
    )
    .await;
    let rouvert = depot(a, id).await;
    assert_ne!(
        rouvert[0], depose[0],
        "la somme de vat_returns ne voit rien"
    );
    assert_ne!(rouvert[4], depose[4], "le détail ne voit rien");
}

/// 41-8 — la réouverture et le rectificatif laissent les pièces en place et
/// les mêmes droits ; joindre et effacer ne changent pas le rectificatif.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_pieces_survivent_au_rectificatif(pool: MySqlPool) {
    let t = trimestre(&pool).await;
    let a = &t.a;
    let entries = [t.comptee, t.sans_tva];
    let mut avant_depot = Vec::new();
    for e in entries {
        avant_depot.push(
            a.jointe(e, "avant.pdf", format!("avant {e}").as_bytes())
                .await,
        );
    }
    let initial = decompte_tva::deposer_initial(&a.c, 1).await;
    for e in entries {
        a.jointe(e, "depose.pdf", format!("depose {e}").as_bytes())
            .await;
    }
    let pieces = photo(&pool).await.0;
    assert_eq!(pieces.len(), 4);

    let rectificatif = rectifier(&t, initial, async || {
        for e in entries {
            assert_eq!(a.gels(e).await, Vec::<String>::new());
            a.joindre_relire_effacer(e, "rouvert.pdf", b"periode rouverte")
                .await;
        }
    })
    .await;
    assert_eq!(photo(&pool).await.0, pieces, "aucune pièce ne bouge");
    let b: Value =
        serde_json::from_slice(&a.brut(&format!("/vat-returns/{rectificatif}")).await).unwrap();
    assert_eq!(
        (&b["kind"], &b["status"]),
        (&json!("correction"), &json!("filed"))
    );

    let (depose, ecritures) = (depot(a, rectificatif).await, livres(a, &entries).await);
    for (e, doc) in entries.into_iter().zip(avant_depot) {
        assert!(a.gels(e).await.contains(&"VAT_PERIOD_FILED".to_string()));
        a.joindre_relire_effacer(e, "apres.pdf", b"apres le rectificatif")
            .await;
        // Celle d'avant le premier dépôt s'efface encore.
        assert_eq!(
            a.brut(&format!("/journal-entry-documents/{doc}")).await,
            format!("avant {e}").as_bytes()
        );
        assert_eq!(a.effacer(doc).await.0, 204);
    }
    inchange(&depose, &depot(a, rectificatif).await, "rectificatif");
    inchange(&ecritures, &livres(a, &entries).await, "rectificatif");
}

/// 41-8 — sur l'écriture de décompte, la pièce du dépôt et la pièce jointe à
/// l'écriture se distinguent, même de contenu et d'identifiant égaux : effacer
/// la seconde laisse la première, à la liste comme au téléchargement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_piece_du_depot_n_est_pas_la_piece_de_l_ecriture(pool: MySqlPool) {
    let t = trimestre(&pool).await;
    let a = &t.a;
    let id = decompte_tva::deposer_initial(&a.c, 1).await;
    let (s, b) = lire(
        a.c.client
            .post(format!(
                "{}/api/v1/vat-returns/{id}/documents",
                a.c.base_url
            ))
            .bearer_auth(&a.c.admin)
            .multipart(formulaire("quittance.pdf", PDF).text("kind", "portal_pdf")),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let du_depot = b["document"]["id"].as_i64().unwrap();
    let e = decompte_tva::comptabiliser(&a.c, id, "2025-03-31").await;
    let (depose, ecritures) = (depot(a, id).await, livres(a, &[e]).await);
    let quittance = (
        "vatReturnDocument".to_string(),
        du_depot,
        "quittance.pdf".to_string(),
    );
    assert_eq!(a.justificatifs(e).await, std::slice::from_ref(&quittance));
    // La pièce du dépôt n'est pas une pièce d'écriture.
    let (s, b) = a.effacer(du_depot).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (404, "JOURNAL_ENTRY_DOCUMENT_NOT_FOUND"),
        "{b}"
    );

    let jointe = a.jointe(e, "jointe.pdf", PDF).await;
    assert_eq!(
        jointe, du_depot,
        "montage : le même identifiant des deux côtés"
    );
    assert_eq!(
        a.justificatifs(e).await,
        [
            quittance.clone(),
            (
                "entryDocument".to_string(),
                jointe,
                "jointe.pdf".to_string()
            )
        ]
    );
    inchange(&depose, &depot(a, id).await, "jointe");
    assert_eq!(a.effacer(jointe).await.0, 204);
    assert_eq!(a.justificatifs(e).await, [quittance]);
    assert_eq!(
        a.brut(&format!("/vat-returns/{id}/documents/{du_depot}"))
            .await,
        PDF
    );
    inchange(&depose, &depot(a, id).await, "effacée");
    inchange(&ecritures, &livres(a, &[e]).await, "effacée");
}

/// 41-8 — la période déposée ne masque pas un autre gel : verrou de période,
/// exercice clos, les deux, gel complet d'un compte. Le refus le plus fort
/// gagne, avec sa cause ; le décompte ne change pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sous_une_periode_deposee_le_refus_le_plus_fort_gagne(pool: MySqlPool) {
    let t = trimestre(&pool).await;
    let a = &t.a;
    exercice_2026(a, "Open").await;
    let fy = a.c.seeded.fiscal_year_id;
    let id = decompte_tva::deposer_initial(&a.c, 1).await;
    let depose = depot(a, id).await;

    let geler = [
        "UPDATE accounts SET frozen_full_through = '2025-12-31' WHERE number = '3000'",
        "UPDATE accounts SET frozen_full_through = NULL",
    ];
    // (nom, cause pour joindre, cause pour effacer, ce que dit le message)
    let cas = [
        (
            "déposée et verrouillée",
            None,
            Some("PERIOD_LOCKED"),
            "31.03.2025",
        ),
        (
            "déposée, verrouillée et close",
            None,
            Some("FISCAL_YEAR_CLOSED"),
            "« Exercice CI 2020-2030 »",
        ),
        (
            "déposée et close",
            None,
            Some("FISCAL_YEAR_CLOSED"),
            "« Exercice CI 2020-2030 »",
        ),
        ("déposée seule", None, None, ""),
        (
            "déposée et gel complet",
            Some("ACCOUNT_FROZEN_FULL"),
            Some("ACCOUNT_FROZEN_FULL"),
            "Le compte 3000",
        ),
    ];
    for (i, (nom, joindre, effacer, dit)) in cas.into_iter().enumerate() {
        let mut montages = Vec::new();
        for (j, entry) in [t.comptee, t.sans_tva].into_iter().enumerate() {
            if i == 0 {
                a.jointe(entry, "j.bin", b"de depart").await;
            }
            let jointe: i64 = sqlx::query_scalar(
                "SELECT MIN(id) FROM journal_entry_documents WHERE journal_entry_id = ?",
            )
            .bind(entry)
            .fetch_one(&pool)
            .await
            .unwrap();
            let orpheline = a
                .orpheline(nom, format!("orpheline {i} {j}").as_bytes())
                .await;
            montages.push((entry, jointe, orpheline));
        }
        match i {
            0 => {
                a.poster(
                    "/companies/current/books-lock",
                    json!({ "through": "2025-03-31" }),
                    200,
                )
                .await;
            }
            1 => {
                a.poster(&format!("/fiscal-years/{fy}/close"), Value::Null, 200)
                    .await;
            }
            2 => {
                a.poster(
                    "/companies/current/books-lock/release",
                    json!({ "through": null, "motif": "Levée du verrou" }),
                    200,
                )
                .await;
            }
            3 => {
                a.poster(
                    &format!("/fiscal-years/{fy}/reopen"),
                    json!({ "motif": "Réouverture de test" }),
                    200,
                )
                .await;
            }
            _ => executer(&pool, geler[0]).await,
        }
        for (j, (entry, jointe, orpheline)) in montages.into_iter().enumerate() {
            let gels = a.gels(entry).await;
            assert!(
                gels.contains(&"VAT_PERIOD_FILED".to_string()),
                "{nom} : {gels:?}"
            );
            let cas = Cas {
                nom,
                entry,
                jointe,
                joindre,
                effacer,
                dit,
            };
            verifier(a, &cas, orpheline, format!("neuve {i} {j}").as_bytes()).await;
        }
        inchange(&depose, &depot(a, id).await, nom);
    }
    executer(&pool, geler[1]).await;
}

/// 41-8 — l'écriture sans code TVA d'une période déposée se supprime : sa pièce
/// passe à rattacher, se rejoint à une écriture comptée, et s'efface, attachée
/// ou à rattacher. L'écriture comptée, elle, ne se supprime pas et garde ses
/// pièces. Le décompte ne change pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_piece_d_une_ecriture_supprimee_d_une_periode_deposee(pool: MySqlPool) {
    let t = trimestre(&pool).await;
    let a = &t.a;
    let id = decompte_tva::deposer_initial(&a.c, 1).await;
    let depose = depot(a, id).await;
    let gardee = a.jointe(t.comptee, "vente.pdf", b"vente").await;
    let rejointe = a.jointe(t.sans_tva, "bail.pdf", PDF).await;
    let laissee = a.jointe(t.sans_tva, "note.png", PNG).await;

    let (s, b) = a
        .req(
            &a.c.admin,
            Method::DELETE,
            &format!("/journal-entries/{}", t.comptee),
            Value::Null,
        )
        .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_FROZEN"), "{b}");
    assert_eq!(a.justificatifs(t.comptee).await.len(), 1);
    assert_eq!(a.a_rattacher().await, json!([]));

    a.supprimer_l_ecriture(t.sans_tva).await;
    let liste = a.a_rattacher().await;
    let vues: Vec<_> = liste
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["id"].as_i64().unwrap(),
                p["formerEntry"]["date"].as_str().unwrap(),
                p["formerEntry"]["description"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        vues,
        [
            (rejointe, "2025-02-20", "Sans TVA"),
            (laissee, "2025-02-20", "Sans TVA")
        ]
    );
    inchange(&depose, &depot(a, id).await, "écriture supprimée");

    // Vers une autre écriture, comptée au même décompte ; puis effacée.
    let (s, b) = a.rattacher(rejointe, t.comptee).await;
    assert_eq!(s, 200, "{b}");
    let entree = |doc, nom: &str| ("entryDocument".to_string(), doc, nom.to_string());
    assert_eq!(
        a.justificatifs(t.comptee).await,
        [entree(gardee, "vente.pdf"), entree(rejointe, "bail.pdf")]
    );
    assert_eq!(a.effacer(rejointe).await.0, 204);
    assert_eq!(a.effacer(laissee).await.0, 204);
    assert_eq!(a.a_rattacher().await, json!([]));
    assert_eq!(
        a.justificatifs(t.comptee).await,
        [entree(gardee, "vente.pdf")]
    );
    inchange(&depose, &depot(a, id).await, "rejointe puis effacée");
}

// ---------------------------------------------------------------------------
// La borne, le doublon, l'ordre des réponses
// ---------------------------------------------------------------------------

/// AC6, AC7-bis — à cinquante pièces, un fichier de plus est refusé et un
/// doublon rend `200` ; sous gel complet, un doublon rend `409` ; joindre et
/// rattacher. Tue M8 (compter avant de chercher le doublon) et M10 (ne pas le
/// chercher au rattachement).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cinquante_pieces_puis_le_doublon_puis_le_gel(pool: MySqlPool) {
    let a = monter(&pool).await;
    let s = &a.c.seeded;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    let premiere = a.jointe(e, "recu.pdf", PDF).await;
    let neuve = a.orpheline("Contenu neuf", PNG).await;
    let meme = a.orpheline("Même contenu", PDF).await;
    semer(&pool, s.company_id, e, s.admin_user_id, MAX_PER_ENTRY - 2).await;
    // La cinquantième passe.
    let cinquantieme = a.jointe(e, "50.bin", b"cinquante").await;
    let plein = photo(&pool).await;

    for (geste, (statut, b)) in [
        ("joindre", a.joindre(e, "51.bin", b"cinquante et un").await),
        ("rattacher", a.rattacher(neuve, e).await),
    ] {
        assert_eq!(
            (statut, code_erreur(&b)),
            (409, "JOURNAL_ENTRY_DOCUMENT_LIMIT"),
            "{geste} : {b}"
        );
        assert_eq!(b["error"]["details"], json!({ "limit": 50 }), "{geste}");
        assert!(
            b["error"]["message"]
                .as_str()
                .unwrap()
                .contains("50 pièces"),
            "{b}"
        );
    }

    // Sous gel complet, le gel parle avant le doublon.
    executer(
        &pool,
        &format!(
            "UPDATE accounts SET frozen_full_through = '2026-02-28' WHERE id = {}",
            s.accounts["1000"]
        ),
    )
    .await;
    for (geste, (statut, b)) in [
        ("joindre", a.joindre(e, "recu.pdf", PDF).await),
        ("rattacher", a.rattacher(meme, e).await),
    ] {
        assert_eq!(
            (statut, code_erreur(&b)),
            (409, "JOURNAL_ENTRY_DOCUMENT_FROZEN"),
            "{geste} : {b}"
        );
    }
    assert_eq!(photo(&pool).await, plein, "aucun refus n'écrit");
    executer(&pool, "UPDATE accounts SET frozen_full_through = NULL").await;

    // Le doublon, à la borne : ni ligne ni trace de plus.
    let (statut, b) = a.joindre(e, "autre.pdf", PDF).await;
    assert_eq!((statut, b["duplicate"].clone()), (200, json!(true)), "{b}");
    assert_eq!(b["document"]["id"], premiere);
    assert_eq!(photo(&pool).await, plein);
    let (statut, b) = a.rattacher(meme, e).await;
    assert_eq!((statut, b["duplicate"].clone()), (200, json!(true)), "{b}");
    assert_eq!(b["document"]["id"], premiere);
    assert_eq!(nombre_sur(&pool, e).await, MAX_PER_ENTRY);

    // Une place se libère.
    assert_eq!(a.effacer(cinquantieme).await.0, 204);
    assert_eq!(a.rattacher(neuve, e).await.0, 200);
}

// ---------------------------------------------------------------------------
// Rattacher, effacer
// ---------------------------------------------------------------------------

/// AC7 — la pièce d'une écriture supprimée se liste avec son contexte, se lit,
/// se rattache ; le contexte est vidé. Un doublon disparaît, la pièce de
/// l'écriture reste. Tue M9 (ne pas vider `former_…`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rattacher_vide_le_contexte_et_absorbe_le_doublon(pool: MySqlPool) {
    let a = monter(&pool).await;
    let disparue = a.ecriture(d(2026, 2, 10), "Loyer de février").await;
    let numero: i64 = sqlx::query_scalar("SELECT entry_number FROM journal_entries WHERE id = ?")
        .bind(disparue)
        .fetch_one(&pool)
        .await
        .unwrap();
    let doc = a.jointe(disparue, "bail.pdf", PDF).await;
    assert_eq!(a.a_rattacher().await, json!([]));
    a.supprimer_l_ecriture(disparue).await;
    let autre = a.orpheline("Une autre", PNG).await;

    let liste = a.a_rattacher().await;
    assert_eq!(
        liste[0],
        json!({
            "id": doc,
            "journalEntryId": null,
            "fileName": "bail.pdf",
            "sizeBytes": PDF.len(),
            "contentType": "application/pdf",
            "sha256": sha(PDF),
            "uploadedAt": "2026-03-15T10:00:00",
            "formerEntry": {
                "number": numero,
                "date": "2026-02-10",
                "description": "Loyer de février",
            },
        })
    );
    assert_eq!(liste[1]["id"], autre, "par identifiant");
    assert_eq!(liste.as_array().unwrap().len(), 2);
    let lue = a
        .req(
            &a.c.admin,
            Method::GET,
            &format!("/journal-entry-documents/{doc}"),
            Value::Null,
        )
        .await;
    assert_eq!(lue.0, 200, "une pièce à rattacher se lit");

    let e = a.ecriture(d(2026, 3, 1), "Loyer corrigé").await;
    let (s, b) = a.rattacher(doc, e).await;
    assert_eq!((s, b["duplicate"].clone()), (200, json!(false)), "{b}");
    assert_eq!(b["document"]["journalEntryId"], e);
    assert_eq!(b["document"]["formerEntry"], Value::Null);
    let contexte: (Option<i64>, Option<NaiveDate>, Option<String>) = sqlx::query_as(
        "SELECT former_entry_number, former_entry_date, former_entry_description \
         FROM journal_entry_documents WHERE id = ?",
    )
    .bind(doc)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(contexte, (None, None, None));

    // Déjà rattachée : `409`, avant le gel et avant le doublon ; vers une
    // écriture inconnue, `404` d'abord ; pièce inconnue.
    let (s, b) = a.rattacher(doc, e).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "documentId": doc, "journalEntryId": e })
    );
    let (s, b) = a.rattacher(doc, e + 9999).await;
    assert_eq!((s, code_erreur(&b)), (404, "NOT_FOUND"), "{b}");
    let (s, b) = a.rattacher(doc + 9999, e).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (404, "JOURNAL_ENTRY_DOCUMENT_NOT_FOUND"),
        "{b}"
    );
    assert_eq!(b["error"]["details"], json!({ "documentId": doc + 9999 }));

    // Le doublon.
    let meme = a.orpheline("Même contenu", PDF).await;
    let (s, b) = a.rattacher(meme, e).await;
    assert_eq!((s, b["duplicate"].clone()), (200, json!(true)), "{b}");
    assert_eq!(b["document"]["id"], doc);
    assert_eq!(nombre_sur(&pool, e).await, 1);
    let reste = a.a_rattacher().await;
    assert_eq!(reste.as_array().unwrap().len(), 1, "{reste}");
    assert_eq!(reste[0]["id"], autre);
    assert!(
        a.docs.path().join(format!("{}.pdf", sha(PDF))).exists(),
        "le fichier reste"
    );
}

/// AC8 — effacer supprime la ligne, jamais le fichier. Tue M21.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn effacer_retire_la_ligne_et_laisse_le_fichier(pool: MySqlPool) {
    let a = monter(&pool).await;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    let doc = a.jointe(e, "recu.pdf", PDF).await;
    let (s, b) = a.effacer(doc).await;
    assert_eq!((s, b), (204, json!("")));
    assert_eq!(nombre_sur(&pool, e).await, 0);
    assert_eq!(fichiers(a.docs.path()), vec![format!("{}.pdf", sha(PDF))]);
    for m in [Method::DELETE, Method::GET] {
        let (s, b) = a
            .req(
                &a.c.admin,
                m,
                &format!("/journal-entry-documents/{doc}"),
                Value::Null,
            )
            .await;
        assert_eq!(
            (s, code_erreur(&b)),
            (404, "JOURNAL_ENTRY_DOCUMENT_NOT_FOUND"),
            "{b}"
        );
    }
}

// ---------------------------------------------------------------------------
// L'audit, les droits
// ---------------------------------------------------------------------------

/// Une trace : `(action, acteur, clé, utilisateur, pièce, détail)`.
type TraceDePiece = (String, String, Option<i64>, i64, i64, Value);

/// Les traces de l'entité `journal_entry_document`, dans l'ordre.
async fn traces(pool: &MySqlPool) -> Vec<TraceDePiece> {
    sqlx::query_as::<_, (String, String, Option<i64>, i64, i64, Vec<u8>)>(
        "SELECT action, actor_type, actor_api_key_id, user_id, entity_id, details_json \
         FROM audit_log WHERE entity_type = 'journal_entry_document' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
    .into_iter()
    .map(|t| {
        (
            t.0,
            t.1,
            t.2,
            t.3,
            t.4,
            serde_json::from_slice(&t.5).unwrap(),
        )
    })
    .collect()
}

/// AC9 — chaque geste laisse sa trace, à l'utilisateur ou à la clé ; un doublon
/// joint n'en laisse pas, un doublon rattaché dit la pièce gardée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chaque_geste_laisse_sa_trace(pool: MySqlPool) {
    let a = monter(&pool).await;
    let user = a.c.seeded.admin_user_id;
    let (cle, jeton) = create_key_via_http(
        &a.c.client,
        &a.c.base_url,
        &a.c.admin,
        "pièces",
        "read-write",
    )
    .await;
    let e1 = a.ecriture(d(2026, 2, 10), "Première").await;
    let e2 = a.ecriture(d(2026, 2, 11), "Seconde").await;
    let numero: i64 = sqlx::query_scalar("SELECT entry_number FROM journal_entries WHERE id = ?")
        .bind(e1)
        .fetch_one(&pool)
        .await
        .unwrap();
    let doc = a.jointe(e1, "recu.pdf", PDF).await;
    assert_eq!(a.joindre(e1, "recu.pdf", PDF).await.0, 200);
    a.supprimer_l_ecriture(e1).await;
    // Par la clé : rattacher, joindre, effacer.
    let (s, b) = a
        .req(
            &jeton,
            Method::POST,
            &format!("/journal-entry-documents/{doc}/attach"),
            json!({ "journalEntryId": e2 }),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = a.joindre_avec(&jeton, e2, formulaire("i.png", PNG)).await;
    assert_eq!(s, 201, "{b}");
    let image = b["document"]["id"].as_i64().unwrap();
    let (s, b) = a
        .req(
            &jeton,
            Method::DELETE,
            &format!("/journal-entry-documents/{image}"),
            Value::Null,
        )
        .await;
    assert_eq!(s, 204, "{b}");

    let detail = |nom: &str, octets: &[u8], entry: i64| {
        json!({
            "original_filename": nom,
            "size_bytes": octets.len(),
            "sha256": sha(octets),
            "journal_entry_id": entry,
        })
    };
    let mut rattachee = detail("recu.pdf", PDF, e2);
    rattachee["former_entry"] =
        json!({ "number": numero, "date": "2026-02-10", "description": "Première" });
    let t = |action: &str, par_cle: bool, piece: i64, details: Value| {
        (
            format!("journal_entry.{action}"),
            if par_cle { "api_key" } else { "user" }.to_string(),
            par_cle.then_some(cle),
            user,
            piece,
            details,
        )
    };
    let attendues = vec![
        t("document_added", false, doc, detail("recu.pdf", PDF, e1)),
        t("document_attached", true, doc, rattachee),
        t("document_added", true, image, detail("i.png", PNG, e2)),
        t("document_deleted", true, image, detail("i.png", PNG, e2)),
    ];
    assert_eq!(traces(&pool).await, attendues);

    // Le doublon au rattachement, puis une pièce à rattacher effacée.
    let meme = a.orpheline("Même contenu", PDF).await;
    let seule = a.orpheline("Seule", JPEG).await;
    let avant = traces(&pool).await.len();
    assert_eq!(a.rattacher(meme, e2).await.0, 200);
    assert_eq!(a.effacer(seule).await.0, 204);
    let suite = traces(&pool).await.split_off(avant);
    assert_eq!(suite.len(), 2, "{suite:?}");
    assert_eq!(
        (suite[0].0.as_str(), suite[0].4),
        ("journal_entry.document_deleted", meme)
    );
    assert_eq!(suite[0].5["kept_document_id"], doc);
    assert_eq!(suite[0].5["journal_entry_id"], e2);
    assert_eq!(suite[0].5["former_entry"]["description"], "Même contenu");
    assert_eq!(
        (suite[1].0.as_str(), suite[1].4),
        ("journal_entry.document_deleted", seule)
    );
    assert_eq!(suite[1].5["journal_entry_id"], Value::Null);
    assert_eq!(suite[1].5["former_entry"]["description"], "Seule");
    assert!(suite[1].5.get("kept_document_id").is_none());
}

/// AC9 — l'audit en panne, rien ne change : la trace est dans la transaction.
/// Tue M11 (auditer après la validation).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sans_audit_rien_ne_change(pool: MySqlPool) {
    let a = monter(&pool).await;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    let jointe = a.jointe(e, "recu.pdf", PDF).await;
    let orpheline = a.orpheline("Disparue", PNG).await;
    let meme = a.orpheline("Même contenu", PDF).await;
    let avant = photo(&pool).await;
    common::panne_de_base::poser(
        &pool,
        "INSERT",
        "audit_log",
        "entity_type",
        "'journal_entry_document'",
    )
    .await;
    let reponses = [
        ("joindre", a.joindre(e, "n.bin", b"neuve").await),
        ("rattacher", a.rattacher(orpheline, e).await),
        ("rattacher un doublon", a.rattacher(meme, e).await),
        ("effacer", a.effacer(jointe).await),
    ];
    common::panne_de_base::retirer(&pool).await;
    for (geste, (s, b)) in reponses {
        assert_eq!(s, 500, "{geste} : {b}");
        assert!(
            !b.to_string().contains(common::panne_de_base::TEMOIN),
            "{geste} : {b}"
        );
    }
    assert_eq!(photo(&pool).await, avant);
}

/// AC11 — rôles, clés, autre société, pour chaque route ; aucun geste ne touche
/// la `version` de l'écriture. Tue M12 (retirer le filtre de société d'une
/// lecture).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn droits_et_cloisonnement(pool: MySqlPool) {
    let a = monter(&pool).await;
    let cid = a.c.seeded.company_id;
    let creer = |nom: &'static str, role: Role, company_id: i64| {
        let pool = pool.clone();
        async move {
            users::create(
                &pool,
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
    };
    let consultation = forge_jwt(
        creer("lecteur", Role::Consultation, cid).await,
        "Consultation",
        cid,
    );
    let comptable = forge_jwt(
        creer("comptable", Role::Comptable, cid).await,
        "Comptable",
        cid,
    );
    let (_, cle_lecture) =
        create_key_via_http(&a.c.client, &a.c.base_url, &a.c.admin, "lecture", "read").await;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    let doc = a.jointe(e, "recu.pdf", PDF).await;
    let orpheline = a.orpheline("Disparue", PNG).await;
    let version = |id: i64| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i32>("SELECT version FROM journal_entries WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let v = version(e).await;
    let avant = photo(&pool).await;
    let lecture = format!("/journal-entry-documents/{doc}");
    let attach = format!("/journal-entry-documents/{orpheline}/attach");
    let corps = json!({ "journalEntryId": e });

    for (qui, jeton) in [("consultation", &consultation), ("clé read", &cle_lecture)] {
        for chemin in ["/journal-entry-documents", &lecture] {
            let (s, _) = a.req(jeton, Method::GET, chemin, Value::Null).await;
            assert_eq!(s, 200, "{qui} : GET {chemin}");
        }
        let refus = [
            a.joindre_avec(jeton, e, formulaire("n.bin", b"n")).await,
            a.req(jeton, Method::POST, &attach, corps.clone()).await,
            a.req(jeton, Method::DELETE, &lecture, Value::Null).await,
        ];
        for (s, b) in refus {
            assert_eq!(s, 403, "{qui} : {b}");
        }
    }

    // Une autre société : ni ses pièces, ni ses écritures.
    executer(
        &pool,
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société fictive', 'Rue fictive 2', 'Pme', 'FR', 'FR')",
    )
    .await;
    let autre: i64 = sqlx::query_scalar("SELECT MAX(id) FROM companies")
        .fetch_one(&pool)
        .await
        .unwrap();
    let etranger = forge_jwt(creer("voisin", Role::Admin, autre).await, "Admin", autre);
    let (s, b) = a
        .req(
            &etranger,
            Method::GET,
            "/journal-entry-documents",
            Value::Null,
        )
        .await;
    assert_eq!((s, b), (200, json!([])));
    for piece in [doc, orpheline] {
        let chemin = format!("/journal-entry-documents/{piece}");
        for m in [Method::GET, Method::DELETE] {
            let (s, b) = a.req(&etranger, m, &chemin, Value::Null).await;
            assert_eq!(
                (s, code_erreur(&b)),
                (404, "JOURNAL_ENTRY_DOCUMENT_NOT_FOUND"),
                "{b}"
            );
        }
    }
    let (s, b) = a
        .joindre_avec(&etranger, e, formulaire("n.bin", b"n"))
        .await;
    assert_eq!((s, code_erreur(&b)), (404, "NOT_FOUND"), "{b}");
    let (s, b) = a.req(&etranger, Method::POST, &attach, corps.clone()).await;
    assert_eq!((s, code_erreur(&b)), (404, "NOT_FOUND"), "{b}");
    // Son écriture à lui, notre pièce : inconnue ; notre pièce ne va pas chez lui.
    executer(
        &pool,
        &format!(
            "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
             VALUES ({autre}, 'Exercice voisin', '2026-01-01', '2026-12-31', 'Open'); \
             INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
             journal, description) \
             SELECT {autre}, id, 1, '2026-02-10', 'OD', 'Écriture voisine' FROM fiscal_years \
             WHERE company_id = {autre}"
        ),
    )
    .await;
    let voisine: i64 = sqlx::query_scalar("SELECT id FROM journal_entries WHERE company_id = ?")
        .bind(autre)
        .fetch_one(&pool)
        .await
        .unwrap();
    let (s, b) = a
        .req(
            &etranger,
            Method::POST,
            &attach,
            json!({ "journalEntryId": voisine }),
        )
        .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (404, "JOURNAL_ENTRY_DOCUMENT_NOT_FOUND"),
        "{b}"
    );
    for (s, b) in [
        a.rattacher(orpheline, voisine).await,
        a.joindre(voisine, "n.bin", b"n").await,
    ] {
        assert_eq!((s, code_erreur(&b)), (404, "NOT_FOUND"), "{b}");
    }
    assert_eq!(photo(&pool).await.0, avant.0, "aucun refus n'écrit");

    // Le Comptable fait les trois gestes.
    let (s, b) = a
        .joindre_avec(&comptable, e, formulaire("n.bin", b"n"))
        .await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(a.req(&comptable, Method::POST, &attach, corps).await.0, 200);
    assert_eq!(
        a.req(&comptable, Method::DELETE, &lecture, Value::Null)
            .await
            .0,
        204
    );
    assert_eq!(version(e).await, v, "l'écriture garde sa version");
}

// ---------------------------------------------------------------------------
// Les courses
// ---------------------------------------------------------------------------

/// Une requête lancée à part.
type Lancee = tokio::task::JoinHandle<(u16, Value)>;

fn lancer(r: reqwest::RequestBuilder) -> Lancee {
    tokio::spawn(lire(r))
}

fn lancer_effacer(a: &App, doc: i64) -> Lancee {
    lancer(
        a.c.client
            .delete(format!(
                "{}/api/v1/journal-entry-documents/{doc}",
                a.c.base_url
            ))
            .bearer_auth(&a.c.admin),
    )
}

fn lancer_rattacher(a: &App, doc: i64, entry: i64) -> Lancee {
    lancer(
        a.c.client
            .post(format!(
                "{}/api/v1/journal-entry-documents/{doc}/attach",
                a.c.base_url
            ))
            .bearer_auth(&a.c.admin)
            .json(&json!({ "journalEntryId": entry })),
    )
}

fn lancer_joindre(a: &App, entry: i64, octets: &[u8]) -> Lancee {
    lancer(requete_joindre(&a.c, &a.c.admin, entry).multipart(formulaire("n.bin", octets)))
}

const VERROU_ECRITURE: &[&str] = &["FROM journal_entries", "FOR UPDATE"];
const VERROU_EXERCICE: &[&str] = &["fiscal_years", "FOR UPDATE"];
/// L'exercice postérieur, et lui seul : la première requête du geste, qui
/// verrouille l'exercice de l'écriture, porte aussi les deux motifs du dessus.
const VERROU_EXERCICE_POSTERIEUR: &[&str] = &["start_date > ", "FOR UPDATE"];
const VERROU_PIECE: &[&str] = &["FROM journal_entry_documents", "FOR UPDATE"];

/// Attend que toutes les requêtes `lancees` soient en attente du verrou.
async fn toutes_attendent(pool: &MySqlPool, motifs: &[&str], lancees: &[&Lancee]) {
    let vu = attendre_des_requetes_en_cours(pool, motifs, lancees.len() as i64, || {
        lancees.iter().any(|l| l.is_finished())
    })
    .await;
    assert!(
        vu,
        "une requête a fini sans attendre : le montage ne prouve rien"
    );
}

/// Verrouille l'écriture dans la transaction et détache ses pièces.
async fn detacher_dans(a: &App, tx: &mut sqlx::Transaction<'static, sqlx::MySql>, entry: i64) {
    let e = journal_entries::find_by_id(a.pool(), a.c.seeded.company_id, entry)
        .await
        .unwrap()
        .unwrap()
        .entry;
    sqlx::query("SELECT id FROM journal_entries WHERE id = ? FOR UPDATE")
        .bind(entry)
        .fetch_all(&mut **tx)
        .await
        .unwrap();
    journal_entry_documents::detach_in_tx(tx, &e).await.unwrap();
}

/// Supprime l'écriture dans la transaction, après le détachement de ses pièces.
async fn supprimer_dans(a: &App, tx: &mut sqlx::Transaction<'static, sqlx::MySql>, entry: i64) {
    detacher_dans(a, tx, entry).await;
    for sql in [
        "DELETE FROM journal_entry_lines WHERE entry_id = ?",
        "DELETE FROM journal_entries WHERE id = ?",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(entry)
            .execute(&mut **tx)
            .await
            .unwrap();
    }
}

/// AC10 — effacer pendant que l'exercice se clôt : le gel est vu, la pièce
/// reste. Tue M13 (juger sur la lecture de l'écran, sans verrou).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_effacer_contre_la_cloture(pool: MySqlPool) {
    let a = monter(&pool).await;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    let doc = a.jointe(e, "recu.pdf", PDF).await;
    let avant = photo(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(a.c.seeded.fiscal_year_id)
        .execute(&mut *tx)
        .await
        .unwrap();
    let r = lancer_effacer(&a, doc);
    toutes_attendent(&pool, VERROU_EXERCICE, &[&r]).await;
    tx.commit().await.unwrap();
    let (s, b) = r.await.unwrap();
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "JOURNAL_ENTRY_DOCUMENT_FROZEN"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["cause"]["code"], "FISCAL_YEAR_CLOSED");
    assert_eq!(photo(&pool).await, avant);
}

/// AC10 — effacer pendant que l'écriture disparaît : la pièce, devenue à
/// rattacher, s'efface. Tue M14 (rendre `404`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_effacer_contre_la_suppression_de_l_ecriture(pool: MySqlPool) {
    let a = monter(&pool).await;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    let doc = a.jointe(e, "recu.pdf", PDF).await;
    let mut tx = pool.begin().await.unwrap();
    supprimer_dans(&a, &mut tx, e).await;
    let r = lancer_effacer(&a, doc);
    toutes_attendent(&pool, VERROU_ECRITURE, &[&r]).await;
    tx.commit().await.unwrap();
    let (s, b) = r.await.unwrap();
    assert_eq!(s, 204, "{b}");
    assert_eq!(photo(&pool).await.0, vec![]);
}

/// AC10 — effacer une pièce à rattacher pendant qu'on la rattache à une écriture
/// d'un exercice clos : le gel de cette écriture parle, la pièce reste. Tue M18
/// (ne pas comparer l'écriture relue à celle qui a été lue).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_effacer_contre_le_rattachement(pool: MySqlPool) {
    let a = monter(&pool).await;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    let doc = a.orpheline("Disparue", PDF).await;
    executer(&pool, "UPDATE fiscal_years SET status = 'Closed'").await;
    let mut tx = pool.begin().await.unwrap();
    journal_entry_documents::attach_in_tx(&mut tx, a.c.seeded.company_id, doc, e)
        .await
        .unwrap();
    let r = lancer_effacer(&a, doc);
    toutes_attendent(&pool, VERROU_PIECE, &[&r]).await;
    tx.commit().await.unwrap();
    let (s, b) = r.await.unwrap();
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "JOURNAL_ENTRY_DOCUMENT_FROZEN"),
        "{b}"
    );
    assert_eq!(nombre_sur(&pool, e).await, 1);
}

/// AC10 — une pièce rattachée à deux écritures à la fois : un `200`, un `409`.
/// Les deux écritures sont dans des exercices que rien ne met à la file (l'une
/// dans un exercice clos suivi d'un autre clos, l'autre dans l'exercice ouvert) :
/// seule la pièce les départage. Le montage suppose que la recherche d'un
/// exercice postérieur clos suit l'index `uq_fiscal_years_company_start_date` :
/// un autre plan verrouillerait aussi l'exercice ouvert, et le test échouerait
/// au bout de dix secondes, sans se taire. La pièce est tenue jusqu'à ce que
/// les deux gestes l'attendent, donc après leurs premières lectures ordinaires.
/// Tue M15 (la pièce lue sans verrou).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_deux_rattachements_de_la_meme_piece(pool: MySqlPool) {
    let a = monter(&pool).await;
    let cid = a.c.seeded.company_id;
    let e1 = a.ecriture(d(2026, 2, 10), "Première").await;
    let e2 = a.ecriture(d(2026, 2, 11), "Seconde").await;
    let doc = a.orpheline("Disparue", PDF).await;
    executer(
        &pool,
        &format!(
            "UPDATE fiscal_years SET start_date = '2026-01-01' WHERE id = {}; \
             INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) VALUES \
             ({cid}, 'Ancien', '2020-01-01', '2020-12-31', 'Closed'), \
             ({cid}, 'Suivant', '2021-01-01', '2021-12-31', 'Closed'); \
             UPDATE journal_entries SET entry_date = '2020-02-10', fiscal_year_id = \
             (SELECT id FROM fiscal_years WHERE company_id = {cid} AND name = 'Ancien') \
             WHERE id = {e1}",
            a.c.seeded.fiscal_year_id
        ),
    )
    .await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM journal_entry_documents WHERE id = ? FOR UPDATE")
        .bind(doc)
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    let (r1, r2) = (lancer_rattacher(&a, doc, e1), lancer_rattacher(&a, doc, e2));
    // Sans préciser l'instruction : sans la lecture verrouillée (M15), c'est la
    // mise à jour de la pièce qui attend, et le résultat final qui le dit.
    toutes_attendent(&pool, &["journal_entry_documents"], &[&r1, &r2]).await;
    tx.rollback().await.unwrap();
    let mut rs = [r1.await.unwrap(), r2.await.unwrap()];
    rs.sort_by_key(|r| r.0);
    assert_eq!([rs[0].0, rs[1].0], [200, 409], "{rs:?}");
    assert_eq!(
        code_erreur(&rs[1].1),
        "JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED"
    );
    assert_eq!(nombre_sur(&pool, e1).await + nombre_sur(&pool, e2).await, 1);
    let attachements = traces(&pool)
        .await
        .into_iter()
        .filter(|t| t.0 == "journal_entry.document_attached")
        .count();
    assert_eq!(attachements, 1);
}

/// AC10 — deux fichiers différents à la quarante-neuvième pièce : un `201`, un
/// `409`. Tue M16 (compter avant le verrou de l'écriture).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_deux_fichiers_pour_la_derniere_place(pool: MySqlPool) {
    let a = monter(&pool).await;
    let s = &a.c.seeded;
    let e = a.ecriture(d(2026, 2, 10), "Achat fictif").await;
    semer(&pool, s.company_id, e, s.admin_user_id, MAX_PER_ENTRY - 1).await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT entry_number FROM journal_entries WHERE id = ? FOR UPDATE")
        .bind(e)
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    let (r1, r2) = (lancer_joindre(&a, e, b"un"), lancer_joindre(&a, e, b"deux"));
    toutes_attendent(&pool, VERROU_ECRITURE, &[&r1, &r2]).await;
    tx.rollback().await.unwrap();
    let mut rs = [r1.await.unwrap(), r2.await.unwrap()];
    rs.sort_by_key(|r| r.0);
    assert_eq!([rs[0].0, rs[1].0], [201, 409], "{rs:?}");
    assert_eq!(code_erreur(&rs[1].1), "JOURNAL_ENTRY_DOCUMENT_LIMIT");
    assert_eq!(nombre_sur(&pool, e).await, MAX_PER_ENTRY);
}

/// AC10 — joindre, puis rattacher, pendant que l'écriture cible disparaît :
/// `404`, aucune pièce attachée. Tue M17 (`lock_entries_and_lines_in_tx` sans
/// lecture préalable, donc `500`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_joindre_et_rattacher_contre_la_suppression(pool: MySqlPool) {
    let a = monter(&pool).await;
    let doc = a.orpheline("Disparue", PDF).await;
    let avant = photo(&pool).await;
    for rattacher in [false, true] {
        let e = a.ecriture(d(2026, 2, 10), "Cible").await;
        let mut tx = pool.begin().await.unwrap();
        supprimer_dans(&a, &mut tx, e).await;
        let r = if rattacher {
            lancer_rattacher(&a, doc, e)
        } else {
            lancer_joindre(&a, e, b"neuve")
        };
        toutes_attendent(&pool, VERROU_ECRITURE, &[&r]).await;
        tx.commit().await.unwrap();
        let (s, b) = r.await.unwrap();
        assert_eq!((s, code_erreur(&b)), (404, "NOT_FOUND"), "{b}");
        assert_eq!(photo(&pool).await.0, avant.0, "rattacher : {rattacher}");
    }
}

/// AC10 (revue de code de la 41-3) — supprimer une écriture détache ses pièces,
/// même quand elle n'en a pas ; ce `UPDATE` peut tenir un intervalle qu'une
/// jonction à une **autre** écriture attend. Les deux aboutissent, sans `500` :
/// un détachement tenu ouvert, puis vingt suppressions contre autant de
/// jonctions, par les routes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_supprimer_une_ecriture_contre_joindre_a_une_autre(pool: MySqlPool) {
    let a = monter(&pool).await;
    let cible = a.ecriture(d(2026, 2, 10), "Cible").await;
    let sans_piece = a.ecriture(d(2026, 2, 11), "Sans pièce").await;
    let mut tx = pool.begin().await.unwrap();
    // Le détachement seul : les lignes d'une écriture supprimée font attendre
    // leurs voisines avant même l'insertion, comme pour tout autre geste.
    detacher_dans(&a, &mut tx, sans_piece).await;
    let r = lancer_joindre(&a, cible, b"pendant");
    // Elle aboutit aussitôt, ou attend l'intervalle ; le cas vu n'est pas jugé.
    attendre_des_requetes_en_cours(&pool, &["INSERT INTO journal_entry_documents"], 1, || {
        r.is_finished()
    })
    .await;
    tx.commit().await.unwrap();
    let (s, b) = r.await.unwrap();
    assert_eq!(s, 201, "{b}");

    let mut lancees = Vec::new();
    for i in 0..20 {
        let e = a.ecriture(d(2026, 2, 12), &format!("Éphémère {i}")).await;
        lancees.push((
            lancer(
                a.c.client
                    .delete(format!("{}/api/v1/journal-entries/{e}", a.c.base_url))
                    .bearer_auth(&a.c.admin),
            ),
            lancer_joindre(&a, cible, format!("pièce {i}").as_bytes()),
        ));
    }
    for (suppression, jonction) in lancees {
        let (s, b) = suppression.await.unwrap();
        assert_eq!(s, 204, "{b}");
        let (s, b) = jonction.await.unwrap();
        assert_eq!(s, 201, "{b}");
    }
    assert_eq!(nombre_sur(&pool, cible).await, 21);
}

/// Joindre à la **dernière** écriture, dans l'exercice 2025, pendant qu'une
/// création tient l'exercice qui commence le `debut` : tant qu'il attend cet
/// exercice, le geste ne tient aucune ligne, ni l'intervalle qui les suit, où la
/// création insère les siennes. Elles sont insérées ici par une autre connexion,
/// qui échouerait aussitôt sur un verrou. Rien n'est inséré puis effacé avant :
/// une ligne effacée et non purgée bornerait l'intervalle.
async fn joindre_pendant_une_creation(pool: MySqlPool, debut: &str) {
    let a = monter(&pool).await;
    exercice_2026(&a, "Open").await;
    let derniere = a.ecriture(d(2025, 12, 30), "Dernière").await;
    let (exercice, attendu): (i64, &[&str]) = if debut == "2026-01-01" {
        let id = sqlx::query_scalar("SELECT id FROM fiscal_years WHERE start_date = '2026-01-01'")
            .fetch_one(&pool)
            .await
            .unwrap();
        (id, VERROU_EXERCICE_POSTERIEUR)
    } else {
        (a.c.seeded.fiscal_year_id, VERROU_EXERCICE)
    };
    // L'en-tête de l'écriture qui se crée, sans ses lignes.
    let creee = sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) SELECT company_id, id, 900, end_date, 'OD', 'En cours' \
         FROM fiscal_years WHERE id = ?",
    )
    .bind(exercice)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(exercice)
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    let r = lancer_joindre(&a, derniere, b"pendant");
    toutes_attendent(&pool, attendu, &[&r]).await;
    let lignes = sqlx::query(
        "SET STATEMENT innodb_lock_wait_timeout = 0 FOR \
         INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
         VALUES (?, ?, 1, 70, 0), (?, ?, 2, 0, 70)",
    )
    .bind(creee)
    .bind(a.c.seeded.accounts["1000"])
    .bind(creee)
    .bind(a.c.seeded.accounts["3000"])
    .execute(&pool)
    .await;
    assert!(lignes.is_ok(), "{lignes:?}");
    tx.rollback().await.unwrap();
    let (s, b) = r.await.unwrap();
    assert_eq!(s, 201, "{b}");
}

/// AC10 (revue de code) — l'exercice de l'écriture se verrouille avant ses
/// lignes. Tue M25 (l'écriture seule verrouillée d'abord).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_joindre_pendant_une_creation_du_meme_exercice(pool: MySqlPool) {
    joindre_pendant_une_creation(pool, "celui de l'écriture").await;
}

/// AC10 (revue de code) — les exercices postérieurs aussi. Tue M26 (verrouillés
/// après les lignes).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_joindre_pendant_une_creation_de_l_exercice_suivant(pool: MySqlPool) {
    joindre_pendant_une_creation(pool, "2026-01-01").await;
}

/// AC10 (revue de code) — un geste ne verrouille que les lignes de **son**
/// écriture. La cible porte ici l'essentiel des lignes de la table, comme une
/// écriture d'ouverture dans des livres neufs : MariaDB y préfère le parcours de
/// la clé primaire, qui les verrouille toutes, ce que le montage constate par
/// `EXPLAIN` — sur une copie du texte de `project_reassignment.rs`, sans son
/// `FORCE INDEX` : si cette requête change, la copie est à reprendre. Tue M24 (sans `FORCE INDEX`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn joindre_ne_retient_pas_les_lignes_d_une_autre_ecriture(pool: MySqlPool) {
    let a = monter(&pool).await;
    let cible = a.ecriture(d(2026, 2, 10), "Cible").await;
    let autre = a.ecriture(d(2026, 2, 11), "Autre").await;
    executer(
        &pool,
        &format!(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             SELECT {cible}, {}, seq, 1, 0 FROM seq_3_to_40; ANALYZE TABLE journal_entry_lines",
            a.c.seeded.accounts["1000"]
        ),
    )
    .await;
    let plan = sqlx::query(
        "EXPLAIN SELECT id, entry_id, project_id, account_id, vat_code_id \
         FROM journal_entry_lines WHERE entry_id IN (?) ORDER BY id FOR UPDATE",
    )
    .bind(cible)
    .fetch_one(&pool)
    .await
    .unwrap();
    let index: Option<String> = sqlx::Row::get(&plan, "key");
    assert_eq!(
        index.as_deref(),
        Some("PRIMARY"),
        "le montage ne prouve rien"
    );
    // Les comptes se verrouillent après les lignes : le geste s'y arrête.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM accounts WHERE company_id = ? FOR UPDATE")
        .bind(a.c.seeded.company_id)
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    let r = lancer_joindre(&a, cible, b"pendant");
    toutes_attendent(&pool, &["FROM accounts", "LOCK IN SHARE MODE"], &[&r]).await;
    for (entry, libre) in [(cible, false), (autre, true)] {
        let lues = sqlx::query(
            "SELECT id FROM journal_entry_lines FORCE INDEX (uq_jel_entry_order) \
             WHERE entry_id = ? FOR UPDATE NOWAIT",
        )
        .bind(entry)
        .fetch_all(&pool)
        .await;
        assert_eq!(lues.is_ok(), libre, "écriture {entry} : {lues:?}");
    }
    tx.rollback().await.unwrap();
    let (s, b) = r.await.unwrap();
    assert_eq!(s, 201, "{b}");
}
