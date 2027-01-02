//! Story 115-1 (#1609) — le PDF d'origine d'une facture, **par HTTP** : joindre,
//! servir, envoyer ; les gels, l'audit, les droits, la dévalidation, les courses.
//!
//! Montage : `common::tva` (société seedée, exercice 2020-2030), un dossier des
//! documents temporaire **propre au test**, l'horloge arrêtée sur [`INSTANT`], un
//! `MockMailer`. Fixtures fictives. Pré-requis : MariaDB démarré.
//!
//! Le PDF rendu par Kesh est à `invoice_frozen_pdf_e2e.rs` ; la sauvegarde et la
//! restauration d'un original, à `admin_full_import_e2e.rs`.

mod common;

use std::sync::Arc;

use chrono::NaiveDate;
use kesh_api::AppState;
use kesh_api::mail::MockMailer;
use kesh_api::routes::issued_invoice_pdf::{self, IssuedPdf, PdfContext, PoseOutcome, Usage};
use kesh_api::routes::journal_entry_documents::{MAX_BYTES, MAX_PER_ENTRY};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::credit_note::NewCreditNote;
use kesh_db::entities::invoice::{Invoice, NewInvoice, NewInvoiceLine, PdfOrigin};
use kesh_db::entities::{Language, NewUser, Role, SettlementChoice};
use kesh_db::repositories::{
    bank_accounts, companies, contacts, credit_notes, invoices, journal_entries, users,
};
use kesh_db::test_fixtures::attendre_des_requetes_en_cours;
use reqwest::Method;
use reqwest::multipart::{Form, Part};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;

use common::audit_traces::{create_key_via_http, max_audit_id};
use common::tva::{Ctx, bundle, code_erreur, d, forge_jwt, instant, setup_sur, test_config};
use common::{audit_actions, audit_details, decompte_tva};

/// Après minuit à Zurich, la veille en UTC : le 15.03.2026 des livres.
const INSTANT: &str = "2026-03-14T23:30:00Z";
const ACTION: &str = "invoice.original_pdf_attached";

const ORIGINAL: &[u8] = b"%PDF-1.4\n% facture fictive 115-1\n%%EOF\n";
const AUTRE: &[u8] = b"%PDF-1.4\n% une autre facture fictive\n%%EOF\n";
const PNG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

struct App {
    c: Ctx,
    docs: tempfile::TempDir,
    mailer: MockMailer,
    contact_id: i64,
}

/// L'état d'un serveur sur le dossier `docs`.
fn etat(pool: &MySqlPool, docs: &std::path::Path, mailer: &MockMailer) -> AppState {
    let mut config = test_config();
    config.documents_dir = docs.to_string_lossy().to_string();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = bundle();
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let mut state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
    state.mailer = Arc::new(mailer.clone());
    state.smtp_ready = true;
    common::horloge::avec_horloge(state, instant(INSTANT))
}

/// Société, banque principale et client dont Kesh peut rendre la facture.
async fn monter(pool: &MySqlPool) -> App {
    let docs = tempfile::tempdir().unwrap();
    let mailer = MockMailer::new();
    let c = setup_sur(pool, etat(pool, docs.path(), &mailer)).await;
    bank_accounts::upsert_primary(
        pool,
        NewBankAccount {
            company_id: c.seeded.company_id,
            bank_name: "Banque fictive".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: Some("CH4431999123000889012".into()),
            is_primary: true,
        },
    )
    .await
    .unwrap();
    let contact = contacts::create(
        pool,
        Acteur::utilisateur(c.seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: c.seeded.company_id,
            contact_type: ContactType::Personne,
            name: "Cliente Fictive".into(),
            first_name: Some("Cliente".into()),
            last_name: Some("Fictive".into()),
            is_client: true,
            is_supplier: false,
            address: None,
            address_street: Some("Rue fictive".into()),
            address_building: Some("3".into()),
            address_postal_code: Some("1000".into()),
            address_city: Some("Lausanne".into()),
            address_country: Some("CH".into()),
            email: Some("cliente@example.ch".into()),
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: Some(Language::De),
            salutation: Salutation::Neutre,
        },
    )
    .await
    .unwrap();
    App {
        c,
        docs,
        mailer,
        contact_id: contact.id,
    }
}

impl App {
    fn pool(&self) -> &MySqlPool {
        &self.c.pool
    }

    fn acteur(&self) -> Acteur {
        Acteur::utilisateur(self.c.seeded.admin_user_id)
    }

    fn requete(&self, jeton: &str, m: Method, chemin: &str) -> reqwest::RequestBuilder {
        self.c
            .client
            .request(m, format!("{}/api/v1/invoices/{chemin}", self.c.base_url))
            .bearer_auth(jeton)
    }

    fn requete_joindre(&self, jeton: &str, id: i64, form: Form) -> reqwest::RequestBuilder {
        self.requete(jeton, Method::PUT, &format!("{id}/original-pdf"))
            .multipart(form)
    }

    async fn joindre(&self, id: i64, octets: &[u8]) -> (u16, Value) {
        lire(self.requete_joindre(&self.c.admin, id, formulaire("facture.pdf", octets))).await
    }

    async fn remplacer(&self, id: i64, octets: &[u8]) -> (u16, Value) {
        lire(
            self.requete_joindre(&self.c.admin, id, formulaire("facture.pdf", octets))
                .query(&[("replace", "true")]),
        )
        .await
    }

    /// Joint l'original (`200` exigé, sans doublon).
    async fn joint(&self, id: i64, octets: &[u8]) {
        let (s, b) = self.joindre(id, octets).await;
        assert_eq!((s, b["duplicate"].clone()), (200, json!(false)), "{b}");
    }

    /// Le téléchargement : statut et octets.
    async fn pdf(&self, id: i64) -> (u16, Vec<u8>) {
        let r = self
            .requete(&self.c.admin, Method::GET, &format!("{id}/pdf"))
            .send()
            .await
            .unwrap();
        (r.status().as_u16(), r.bytes().await.unwrap().to_vec())
    }

    fn api(&self, m: Method, chemin: &str) -> reqwest::RequestBuilder {
        self.c
            .client
            .request(m, format!("{}/api/v1/{chemin}", self.c.base_url))
            .bearer_auth(&self.c.admin)
    }

    /// Les pièces de l'écriture de vente : `(id, nom, taille, empreinte)`.
    async fn pieces(&self, id: i64) -> Vec<(i64, String, i64, String)> {
        let entry = self.facture(id).await.journal_entry_id.unwrap();
        sqlx::query_as(
            "SELECT id, original_filename, size_bytes, sha256 FROM journal_entry_documents \
             WHERE journal_entry_id = ? ORDER BY id",
        )
        .bind(entry)
        .fetch_all(self.pool())
        .await
        .unwrap()
    }

    /// Les octets d'une pièce.
    async fn piece(&self, id: &Value) -> Vec<u8> {
        let r = self
            .api(Method::GET, &format!("journal-entry-documents/{id}"))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 200);
        r.bytes().await.unwrap().to_vec()
    }

    /// Le refus d'un téléchargement.
    async fn pdf_refuse(&self, id: i64) -> (u16, Value) {
        lire(self.requete(&self.c.admin, Method::GET, &format!("{id}/pdf"))).await
    }

    async fn refiger(&self, id: i64) -> (u16, Value) {
        lire(self.requete(&self.c.admin, Method::POST, &format!("{id}/pdf/refreeze"))).await
    }

    async fn envoyer(&self, id: i64) -> (u16, Value) {
        lire(
            self.requete(&self.c.admin, Method::POST, &format!("{id}/send-email"))
                .json(&json!({ "subject": "Facture", "body": "Bonjour" })),
        )
        .await
    }

    async fn facture_json(&self, id: i64) -> Value {
        let (s, b) = lire(self.requete(&self.c.admin, Method::GET, &id.to_string())).await;
        assert_eq!(s, 200, "{b}");
        b
    }

    async fn facture(&self, id: i64) -> Invoice {
        invoices::find_by_id(self.pool(), self.c.seeded.company_id, id)
            .await
            .unwrap()
            .unwrap()
    }

    async fn brouillon(&self, date: NaiveDate) -> i64 {
        self.brouillon_taxe(date, dec!(0)).await
    }

    /// Un brouillon d'une ligne de 100.00 hors taxe, au taux donné.
    async fn brouillon_taxe(&self, date: NaiveDate, taux: Decimal) -> i64 {
        invoices::create(
            self.pool(),
            self.acteur(),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id: self.c.seeded.company_id,
                contact_id: self.contact_id,
                date,
                due_date: None,
                payment_terms: None,
                lines: vec![NewInvoiceLine {
                    vat_code_id: None,
                    price_type: Default::default(),
                    revenue_account_id: None,
                    line_type: kesh_db::entities::LineType::Priced,
                    description: "Prestation fictive".into(),
                    quantity: dec!(1),
                    unit_price: dec!(100.00),
                    vat_rate: taux,
                }],
                project_id: None,
            },
        )
        .await
        .unwrap()
        .0
        .id
    }

    /// `PUT /invoices/{id}` : le brouillon de [`App::brouillon_taxe`] à 8,1 %,
    /// `ecart` posé par-dessus.
    async fn corriger(&self, id: i64, ecart: &Value) {
        let mut corps = json!({
            "contactId": self.contact_id, "date": "2026-02-10",
            "version": self.facture(id).await.version,
            "lines": [ligne("Prestation fictive", "100.00", "8.1")],
        });
        for (cle, valeur) in ecart.as_object().unwrap() {
            corps[cle] = valeur.clone();
        }
        let (s, b) = lire(
            self.requete(&self.c.admin, Method::PUT, &id.to_string())
                .json(&corps),
        )
        .await;
        assert_eq!(s, 200, "{ecart} : {b}");
    }

    async fn valider(&self, id: i64) {
        invoices::validate_invoice(self.pool(), self.c.seeded.company_id, id, self.acteur())
            .await
            .expect("validation");
    }

    /// Une facture validée, à la date donnée.
    async fn validee_au(&self, date: NaiveDate) -> i64 {
        let id = self.brouillon(date).await;
        self.valider(id).await;
        id
    }

    async fn validee(&self) -> i64 {
        self.validee_au(d(2026, 2, 10)).await
    }

    async fn devalider(&self, id: i64) {
        let version = self.facture(id).await.version;
        invoices::unvalidate(
            self.pool(),
            self.c.seeded.company_id,
            id,
            self.acteur(),
            version,
        )
        .await
        .expect("dévalidation");
    }

    async fn annuler(&self, id: i64) {
        credit_notes::create_credit_note(
            self.pool(),
            NewCreditNote {
                company_id: self.c.seeded.company_id,
                invoice_id: id,
                date: d(2026, 2, 20),
            },
            self.acteur(),
        )
        .await
        .expect("avoir");
    }

    fn fichiers(&self) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(self.docs.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        v.sort();
        v
    }

    fn chemin(&self, octets: &[u8]) -> std::path::PathBuf {
        self.docs.path().join(format!("{}.pdf", sha(octets)))
    }

    /// Ce qu'un refus sans écriture ne change pas : les fichiers, la facture, le
    /// dernier identifiant d'audit.
    async fn photo(&self, id: i64) -> (Vec<String>, Trace, i64) {
        (
            self.fichiers(),
            self.trace(id).await,
            max_audit_id(self.pool()).await,
        )
    }

    async fn trace(&self, id: i64) -> Trace {
        let f = self.facture(id).await;
        (f.pdf_sha256, f.pdf_origin, f.version, f.status)
    }
}

/// Empreinte, origine, version, statut.
type Trace = (Option<String>, PdfOrigin, i32, String);

/// Une ligne chiffrée du corps d'un `PUT`.
fn ligne(libelle: &str, prix: &str, taux: &str) -> Value {
    json!({ "description": libelle, "quantity": "1", "unitPrice": prix, "vatRate": taux })
}

async fn lire(r: reqwest::RequestBuilder) -> (u16, Value) {
    let resp = r.send().await.unwrap();
    let status = resp.status().as_u16();
    let octets = resp.bytes().await.unwrap();
    (
        status,
        serde_json::from_slice(&octets)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&octets).into())),
    )
}

fn formulaire(nom: &str, octets: &[u8]) -> Form {
    Form::new().part(
        "file",
        Part::bytes(octets.to_vec()).file_name(nom.to_string()),
    )
}

fn sha(octets: &[u8]) -> String {
    format!("{:x}", Sha256::digest(octets))
}

fn exiger_refus((s, b): &(u16, Value), statut: u16, code: &str, cas: &str) {
    assert_eq!((*s, code_erreur(b)), (statut, code), "{cas} : {b}");
}

fn message(b: &Value) -> &str {
    b["error"]["message"].as_str().unwrap()
}

async fn executer(pool: &MySqlPool, sql: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(pool)
        .await
        .unwrap();
}

/// L'écriture de la facture et ses lignes, en texte.
async fn ecriture(a: &App, id: i64) -> String {
    let entry = a.facture(id).await.journal_entry_id.unwrap();
    let e = journal_entries::find_by_id(a.pool(), a.c.seeded.company_id, entry)
        .await
        .unwrap()
        .unwrap();
    format!("{e:?}")
}

// ---------------------------------------------------------------------------
// Joindre et rendre
// ---------------------------------------------------------------------------

/// AC1, AC10, AC11 — les octets reçus reviennent au téléchargement, à l'envoi et
/// après un redémarrage ; ni la version, ni l'écriture et sa TVA ne changent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_original_est_servi_et_envoye_tel_quel(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.brouillon_taxe(d(2026, 2, 10), dec!(8.1)).await;
    a.valider(id).await;
    let temoin = a.validee().await;
    let (avant, ecriture_avant) = (a.facture(id).await, ecriture(&a, id).await);
    assert!(
        ecriture_avant.contains("8.10"),
        "montage : {ecriture_avant}"
    );

    let (s, b) = a.joindre(id, ORIGINAL).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        b,
        json!({ "invoiceId": id, "sha256": sha(ORIGINAL), "sizeBytes": ORIGINAL.len(),
                "duplicate": false, "replaced": false, "replacedDocumentId": null })
    );
    assert_eq!(a.pdf(id).await, (200, ORIGINAL.to_vec()));

    let apres = a.facture(id).await;
    assert_eq!(apres.version, avant.version);
    assert_eq!(apres.total_amount, avant.total_amount);
    assert_eq!(ecriture(&a, id).await, ecriture_avant);
    assert_eq!(apres.pdf_origin, PdfOrigin::External);
    assert!(apres.pdf_frozen_at.is_some());
    // La langue du client, faute de lire le PDF.
    assert_eq!(apres.pdf_language.as_deref(), Some("DE"));
    let json = a.facture_json(id).await;
    assert_eq!(json["pdfOrigin"], "external");
    assert_eq!(a.facture_json(temoin).await["pdfOrigin"], "kesh");

    let (s, b) = a.envoyer(id).await;
    assert_eq!(s, 200, "{b}");
    let envois = a.mailer.sent_emails();
    assert_eq!(envois.len(), 1);
    assert_eq!(envois[0].attachment_bytes, ORIGINAL);

    // Un second serveur sur la même base et le même dossier : un redémarrage.
    let neuf = common::tva::servir(etat(&pool, a.docs.path(), &a.mailer)).await;
    let r =
        a.c.client
            .get(format!("{neuf}/api/v1/invoices/{id}/pdf"))
            .bearer_auth(&a.c.admin)
            .send()
            .await
            .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.bytes().await.unwrap(), ORIGINAL);
}

/// AC1, AC3, AC5 — un brouillon est refusé sans rien écrire ; une facture annulée
/// jamais figée reçoit son original.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_brouillon_est_refuse_une_annulee_acceptee(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.brouillon(d(2026, 2, 10)).await;
    let avant = a.photo(id).await;
    let r = a.joindre(id, ORIGINAL).await;
    exiger_refus(&r, 400, "INVOICE_NOT_VALIDATED", "brouillon");
    assert!(message(&r.1).contains("facture validée"), "{}", r.1);
    assert_eq!(a.photo(id).await, avant);

    a.valider(id).await;
    a.annuler(id).await;
    exiger_refus(
        &a.pdf_refuse(id).await,
        400,
        "INVOICE_NOT_VALIDATED",
        "annulée sans PDF",
    );
    a.joint(id, ORIGINAL).await;
    assert_eq!(a.pdf(id).await, (200, ORIGINAL.to_vec()));
}

/// AC5 — un autre PDF déjà présent, de Kesh ou d'origine : refusé, rien ne change.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_autre_pdf_ne_se_remplace_pas(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (de_kesh, externe) = (a.validee().await, a.validee().await);
    assert_eq!(a.pdf(de_kesh).await.0, 200);
    a.joint(externe, ORIGINAL).await;
    for (id, origine) in [(de_kesh, PdfOrigin::Kesh), (externe, PdfOrigin::External)] {
        let (avant, audit) = (a.trace(id).await, max_audit_id(&pool).await);
        assert_eq!(avant.1, origine, "montage");
        exiger_refus(
            &a.joindre(id, AUTRE).await,
            409,
            "INVOICE_ORIGINAL_PDF_DIFFERENT",
            &format!("{origine:?}"),
        );
        assert_eq!(a.trace(id).await, avant);
        assert_eq!(max_audit_id(&pool).await, audit);
    }
}

/// AC2, AC3 — une requête refusée avant la transaction n'écrit ni fichier, ni
/// ligne, ni trace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_requete_refusee_n_ecrit_rien(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    let avant = a.photo(id).await;
    let mut trop = ORIGINAL.to_vec();
    trop.resize(MAX_BYTES + 1, b' ');
    let decale = [b" ", ORIGINAL].concat();
    let cas: [(&str, Form, u16, &str); 6] = [
        (
            "PNG nommé .pdf",
            formulaire("facture.pdf", PNG),
            400,
            "INVOICE_ORIGINAL_PDF_INVALID",
        ),
        (
            "octet parasite en tête",
            formulaire("facture.pdf", &decale),
            400,
            "INVOICE_ORIGINAL_PDF_INVALID",
        ),
        (
            "fichier vide",
            formulaire("facture.pdf", b""),
            400,
            "JOURNAL_ENTRY_DOCUMENT_INVALID",
        ),
        (
            "deux fichiers",
            formulaire("a.pdf", ORIGINAL).part("file", Part::bytes(AUTRE.to_vec())),
            400,
            "JOURNAL_ENTRY_DOCUMENT_INVALID",
        ),
        (
            "champ inconnu",
            Form::new().text("autre", "x"),
            400,
            "JOURNAL_ENTRY_DOCUMENT_INVALID",
        ),
        (
            "10 Mio et un octet",
            formulaire("facture.pdf", &trop),
            413,
            "JOURNAL_ENTRY_DOCUMENT_TOO_LARGE",
        ),
    ];
    for (nom, form, statut, code) in cas {
        let r = lire(a.requete_joindre(&a.c.admin, id, form)).await;
        exiger_refus(&r, statut, code, nom);
        assert_eq!(a.photo(id).await, avant, "{nom}");
    }
    let r = a.joindre(id + 1000, ORIGINAL).await;
    exiger_refus(&r, 404, "NOT_FOUND", "facture inconnue");
    assert_eq!(a.photo(id).await, avant);

    // Dix Mio juste : accepté.
    trop.truncate(MAX_BYTES);
    a.joint(id, &trop).await;
}

/// AC4 — le même PDF deux fois : un seul audit ; le fichier perdu, puis altéré,
/// est rétabli.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_meme_pdf_est_un_doublon_qui_repare(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    a.joint(id, ORIGINAL).await;
    let (trace, audit) = (a.trace(id).await, max_audit_id(&pool).await);
    let gele = a.facture(id).await.pdf_frozen_at;
    let fichier = a.chemin(ORIGINAL);
    for cas in ["intact", "perdu", "altéré"] {
        match cas {
            "perdu" => std::fs::remove_file(&fichier).unwrap(),
            "altéré" => std::fs::write(&fichier, b"%PDF-1.4 autre").unwrap(),
            _ => {}
        }
        let (s, b) = a.joindre(id, ORIGINAL).await;
        assert_eq!(
            (s, b["duplicate"].clone()),
            (200, json!(true)),
            "{cas} : {b}"
        );
        assert_eq!(a.trace(id).await, trace, "{cas}");
        assert_eq!(a.facture(id).await.pdf_frozen_at, gele, "{cas}");
        assert_eq!(max_audit_id(&pool).await, audit, "{cas} : aucun audit");
        assert_eq!(a.pdf(id).await, (200, ORIGINAL.to_vec()), "{cas}");
    }
}

/// AC4 — le contenu que Kesh a figé, joint à son tour : l'origine reste `kesh`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_pdf_de_kesh_rejoint_reste_de_kesh(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    let (s, rendu) = a.pdf(id).await;
    assert_eq!(s, 200);
    let avant = a.photo(id).await;
    let (s, b) = a.joindre(id, &rendu).await;
    assert_eq!((s, b["duplicate"].clone()), (200, json!(true)), "{b}");
    assert_eq!(a.photo(id).await, avant);
    assert_eq!(a.facture(id).await.pdf_origin, PdfOrigin::Kesh);
}

// ---------------------------------------------------------------------------
// Droits et audit
// ---------------------------------------------------------------------------

/// Les droits : Consultation, clé `read` et autre société n'écrivent rien ; un
/// Comptable joint.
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
    let (_, lecture) =
        create_key_via_http(&a.c.client, &a.c.base_url, &a.c.admin, "lecture", "read").await;
    executer(
        &pool,
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société fictive', 'Rue fictive 2', 'Pme', 'FR', 'FR')",
    )
    .await;
    let autre_id: i64 = sqlx::query_scalar("SELECT MAX(id) FROM companies")
        .fetch_one(&pool)
        .await
        .unwrap();
    let autre = forge_jwt(
        creer("ailleurs", Role::Admin, autre_id).await,
        "Admin",
        autre_id,
    );

    let id = a.validee().await;
    let avant = a.photo(id).await;
    for (qui, jeton, statut) in [
        ("consultation", &consultation, 403),
        ("clé read", &lecture, 403),
        ("autre société", &autre, 404),
    ] {
        let (s, b) = lire(a.requete_joindre(jeton, id, formulaire("facture.pdf", ORIGINAL))).await;
        assert_eq!(s, statut, "{qui} : {b}");
        assert_eq!(a.photo(id).await, avant, "{qui}");
    }
    let (s, b) = lire(a.requete_joindre(&comptable, id, formulaire("facture.pdf", ORIGINAL))).await;
    assert_eq!(s, 200, "{b}");
}

/// AC2, AC10 — une clé `read-write` : **une** trace, à la clé, avec le nom
/// nettoyé, la taille et l'empreinte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_trace_nomme_la_cle_et_le_fichier(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (cle_id, cle) = create_key_via_http(
        &a.c.client,
        &a.c.base_url,
        &a.c.admin,
        "écriture",
        "read-write",
    )
    .await;
    let id = a.validee().await;
    let nom = "fac\u{202e}ture\u{200b} été.pdf";
    let (s, b) = lire(a.requete_joindre(&cle, id, formulaire(nom, ORIGINAL))).await;
    assert_eq!(s, 200, "{b}");
    let (acteur, par_cle, _) = common::audit_actor_unique(&pool, ACTION, "invoice", id).await;
    assert_eq!((acteur.as_str(), par_cle), ("api_key", Some(cle_id)));
    assert_eq!(
        audit_details(&pool, "invoice", id, ACTION).await.unwrap(),
        json!({ "fileName": "facture été.pdf", "sizeBytes": ORIGINAL.len(),
                "pdfSha256": sha(ORIGINAL) })
    );
}

// ---------------------------------------------------------------------------
// Les gels et l'envoi
// ---------------------------------------------------------------------------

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

/// Les trois gels qui laissent joindre mais non remplacer : `(cause, poser, lever)`.
fn gels(a: &App) -> [(&'static str, String, String); 3] {
    let (cid, fy) = (a.c.seeded.company_id, a.c.seeded.fiscal_year_id);
    let lever = format!(
        "UPDATE companies SET books_locked_through = NULL WHERE id = {cid}; \
         UPDATE fiscal_years SET status = 'Open' WHERE company_id = {cid}"
    );
    [
        (
            "FISCAL_YEAR_CLOSED",
            format!("UPDATE fiscal_years SET status = 'Closed' WHERE id = {fy}"),
        ),
        (
            "LATER_FISCAL_YEAR_CLOSED",
            format!(
                "UPDATE fiscal_years SET status = 'Closed' WHERE company_id = {cid} AND id <> {fy}"
            ),
        ),
        (
            "PERIOD_LOCKED",
            format!("UPDATE companies SET books_locked_through = '2025-12-31' WHERE id = {cid}"),
        ),
    ]
    .map(|(code, gel)| (code, gel, lever.clone()))
}

/// La première cause de gel qu'annonce l'écriture de la facture : le montage.
async fn gel_de(a: &App, id: i64) -> Value {
    let entry = a.facture(id).await.journal_entry_id.unwrap();
    let (s, b) = common::tva::get(&a.c, &format!("/api/v1/journal-entries/{entry}")).await;
    assert_eq!(s, 200, "{b}");
    b["editPermission"]["freezes"][0]["code"].clone()
}

/// AC5 — les gels qui laissent joindre : exercice clos, postérieur clos, période
/// verrouillée. Tue « juger par `DeleteDocument` ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_gels_d_exercice_et_de_periode_laissent_joindre(pool: MySqlPool) {
    let a = monter(&pool).await;
    exercice_2026(&a, "Open").await;
    let ids = [
        a.validee_au(d(2025, 5, 5)).await,
        a.validee_au(d(2025, 5, 6)).await,
        a.validee_au(d(2025, 5, 7)).await,
    ];
    for (id, (code, gel, lever)) in ids.into_iter().zip(gels(&a)) {
        executer(&pool, &gel).await;
        assert_eq!(gel_de(&a, id).await, code, "montage");
        a.joint(id, ORIGINAL).await;
        executer(&pool, &lever).await;
    }
}

/// AC5 — un décompte de TVA déposé laisse joindre et remplacer (AC9).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_decompte_de_tva_depose_laisse_joindre(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee_au(d(2025, 2, 10)).await;
    let App {
        c,
        docs,
        mailer,
        contact_id,
    } = a;
    let m = decompte_tva::monter_sur(&pool, c).await;
    decompte_tva::vente_et_achat(&m, ("2025-02-10", "2025-02-12")).await;
    decompte_tva::deposer_initial(&m.c, 1).await;
    let a = App {
        c: m.c,
        docs,
        mailer,
        contact_id,
    };
    assert_eq!(gel_de(&a, id).await, "VAT_PERIOD_FILED", "montage");
    a.joint(id, ORIGINAL).await;
    let (s, b) = a.remplacer(id, AUTRE).await;
    assert_eq!((s, b["replaced"].clone()), (200, json!(true)), "{b}");
}

/// AC5 — un compte de l'écriture gelé complètement : refusé, sa cause en détail,
/// le PDF déjà présent compris (le gel passe avant le doublon).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_compte_gele_completement_refuse(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (vierge, jointe) = (a.validee().await, a.validee().await);
    a.joint(jointe, ORIGINAL).await;
    executer(
        &pool,
        &format!(
            "UPDATE accounts SET frozen_full_through = '2026-02-10' WHERE id = {}",
            a.c.seeded.accounts["1100"]
        ),
    )
    .await;
    for id in [vierge, jointe] {
        let (trace, audit) = (a.trace(id).await, max_audit_id(&pool).await);
        let r = a.joindre(id, ORIGINAL).await;
        exiger_refus(&r, 409, "JOURNAL_ENTRY_DOCUMENT_FROZEN", "gel complet");
        assert_eq!(
            r.1["error"]["details"]["cause"]["code"],
            "ACCOUNT_FROZEN_FULL"
        );
        assert!(message(&r.1).contains("ni à sa facture"), "{}", r.1);
        assert_eq!(a.trace(id).await, trace);
        assert_eq!(max_audit_id(&pool).await, audit);
    }
}

/// AC5 — envoyée par Kesh, avec son PDF figé, puis sans (un envoi d'avant le gel
/// des PDF, posé en SQL) : refusée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_envoyee_par_kesh_est_refusee(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (figee, sans_pdf) = (a.validee().await, a.validee().await);
    let (s, b) = a.envoyer(figee).await;
    assert_eq!(s, 200, "{b}");
    executer(
        &pool,
        &format!(
            "UPDATE invoices SET emailed_at = NOW(6), emailed_to = 'cliente@example.ch' \
             WHERE id = {sans_pdf}"
        ),
    )
    .await;
    assert!(a.facture(figee).await.pdf_sha256.is_some(), "montage");
    assert!(a.facture(sans_pdf).await.pdf_sha256.is_none(), "montage");
    for id in [figee, sans_pdf] {
        let (trace, audit) = (a.trace(id).await, max_audit_id(&pool).await);
        exiger_refus(
            &a.joindre(id, ORIGINAL).await,
            409,
            "INVOICE_ORIGINAL_PDF_EMAILED",
            "envoyée",
        );
        assert_eq!(a.trace(id).await, trace);
        assert_eq!(max_audit_id(&pool).await, audit);
    }
}

// ---------------------------------------------------------------------------
// Remplacer
// ---------------------------------------------------------------------------

/// Un numéro de facture peut porter des `/` : la pièce qui garde le PDF remplacé n'en a aucun dans son nom.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_piece_gardee_ne_porte_aucun_separateur(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    sqlx::query("UPDATE invoices SET invoice_number = 'F/2026/17' WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(a.pdf(id).await.0, 200);
    let (s, b) = a.remplacer(id, ORIGINAL).await;
    assert_eq!((s, b["replaced"].clone()), (200, json!(true)), "{b}");
    let noms: Vec<String> = a.pieces(id).await.into_iter().map(|p| p.1).collect();
    assert_eq!(noms, ["Facture F_2026_17 - PDF remplacé le 15.03.2026.pdf"]);
}

/// AC9 — `replace=true` remplace le PDF de Kesh, puis un original ; l'audit porte
/// les deux empreintes et l'ancienne origine ; l'ancien PDF devient une pièce de
/// l'écriture de vente, nommée et tracée. Rien à remplacer, ou le même PDF : `replaced: false`. Envoyée par Kesh : refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn remplacer_un_pdf_trace_les_deux(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    let (s, rendu) = a.pdf(id).await;
    assert_eq!(s, 200);
    let f = a.facture(id).await;
    let (version, entry) = (f.version, f.journal_entry_id.unwrap());
    let nom = format!(
        "Facture {} - PDF remplacé le 15.03.2026.pdf",
        f.invoice_number.unwrap()
    );
    for (nouveau, ancien, origine) in [
        (ORIGINAL, rendu.as_slice(), "kesh"),
        (AUTRE, ORIGINAL, "external"),
    ] {
        let pieces = a.pieces(id).await.len();
        let (s, b) = a.remplacer(id, nouveau).await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(
            (b["duplicate"].clone(), b["replaced"].clone()),
            (json!(false), json!(true))
        );
        let liste = a.pieces(id).await;
        assert_eq!(liste.len(), pieces + 1);
        assert_eq!(
            liste.last().unwrap(),
            &(
                b["replacedDocumentId"].as_i64().unwrap(),
                nom.clone(),
                ancien.len() as i64,
                sha(ancien)
            )
        );
        assert_eq!(a.piece(&b["replacedDocumentId"]).await, ancien);
        assert_eq!(
            audit_details(
                &pool,
                "journal_entry_document",
                b["replacedDocumentId"].as_i64().unwrap(),
                "journal_entry.document_added",
            )
            .await
            .unwrap(),
            json!({ "original_filename": nom, "size_bytes": ancien.len(),
                    "sha256": sha(ancien), "journal_entry_id": entry })
        );
        assert_eq!(
            audit_details(&pool, "invoice", id, ACTION).await.unwrap(),
            json!({ "fileName": "facture.pdf", "sizeBytes": nouveau.len(),
                    "pdfSha256": sha(nouveau), "oldPdfSha256": sha(ancien),
                    "oldPdfOrigin": origine,
                    "replacedDocumentId": b["replacedDocumentId"] })
        );
        assert_eq!(a.pdf(id).await, (200, nouveau.to_vec()));
        let f = a.facture(id).await;
        assert_eq!((f.pdf_origin, f.version), (PdfOrigin::External, version));
    }
    let (s, b) = a.remplacer(id, AUTRE).await;
    assert_eq!(
        (s, b["duplicate"].clone(), b["replaced"].clone()),
        (200, json!(true), json!(false))
    );
    assert_eq!(b["replacedDocumentId"], Value::Null);
    let trace = a.trace(id).await;
    let r = lire(
        a.requete_joindre(&a.c.admin, id, formulaire("facture.pdf", ORIGINAL))
            .query(&[("replace", "1")]),
    )
    .await;
    exiger_refus(&r, 400, "VALIDATION_ERROR", "replace=1");
    assert_eq!(a.trace(id).await, trace);

    let vierge = a.validee().await;
    let (s, b) = a.remplacer(vierge, ORIGINAL).await;
    assert_eq!((s, b["replaced"].clone()), (200, json!(false)), "{b}");

    let (s, b) = a.envoyer(id).await;
    assert_eq!(s, 200, "{b}");
    exiger_refus(
        &a.remplacer(id, ORIGINAL).await,
        409,
        "INVOICE_ORIGINAL_PDF_EMAILED",
        "envoyée",
    );
}

/// Amendement P-1 — remplacer A par B, B par A, puis A par B : chaque PDF n'est
/// gardé qu'une fois. Dévalider la facture laisse les pièces « à rattacher » avec
/// leur contexte ; elles se rattachent à la nouvelle écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_pdf_remplaces_se_gardent_une_fois_et_survivent(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    a.joint(id, ORIGINAL).await;
    let mut gardes = Vec::new();
    for nouveau in [AUTRE, ORIGINAL, AUTRE] {
        let (s, b) = a.remplacer(id, nouveau).await;
        assert_eq!((s, b["replaced"].clone()), (200, json!(true)), "{b}");
        gardes.push(b["replacedDocumentId"].clone());
    }
    assert_eq!(gardes[0], gardes[2], "le même contenu, la même pièce");
    assert_eq!(a.pieces(id).await.len(), 2);

    a.devalider(id).await;
    let (s, b) = lire(a.api(Method::GET, "journal-entry-documents")).await;
    let a_rattacher = b.as_array().unwrap_or_else(|| panic!("{s} : {b}"));
    assert_eq!(a_rattacher.len(), 2, "{b}");
    assert!(
        a_rattacher
            .iter()
            .all(|p| p["formerEntry"]["number"].is_i64())
    );
    a.valider(id).await;
    let entry = a.facture(id).await.journal_entry_id.unwrap();
    let (s, b) = lire(
        a.api(
            Method::POST,
            &format!("journal-entry-documents/{}/attach", gardes[0]),
        )
        .json(&json!({ "journalEntryId": entry })),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(a.pieces(id).await.len(), 1);
    assert_eq!(a.piece(&gardes[0]).await, ORIGINAL);
}

/// Amendement P-1 — à 50 pièces, remplacer est refusé et rien ne change ; à 49,
/// il passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn remplacer_respecte_la_borne_des_pieces(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    a.joint(id, ORIGINAL).await;
    let entry = a.facture(id).await.journal_entry_id.unwrap();
    for n in 0..MAX_PER_ENTRY {
        sqlx::query(
            "INSERT INTO journal_entry_documents (company_id, journal_entry_id, storage_path, \
             original_filename, size_bytes, sha256, uploaded_at, uploaded_by) \
             VALUES (?, ?, CONCAT(LPAD(?, 64, '0'), '.pdf'), 'x.pdf', 1, LPAD(?, 64, '0'), \
             NOW(3), ?)",
        )
        .bind(a.c.seeded.company_id)
        .bind(entry)
        .bind(n)
        .bind(n)
        .bind(a.c.seeded.admin_user_id)
        .execute(&pool)
        .await
        .unwrap();
    }
    let (trace, audit) = (a.trace(id).await, max_audit_id(&pool).await);
    exiger_refus(
        &a.remplacer(id, AUTRE).await,
        409,
        "JOURNAL_ENTRY_DOCUMENT_LIMIT",
        "50 pièces",
    );
    assert_eq!(
        (a.trace(id).await, max_audit_id(&pool).await),
        (trace, audit)
    );
    assert_eq!(a.pdf(id).await, (200, ORIGINAL.to_vec()));

    executer(
        &pool,
        "DELETE FROM journal_entry_documents ORDER BY id LIMIT 1",
    )
    .await;
    let (s, b) = a.remplacer(id, AUTRE).await;
    assert_eq!(s, 200, "{b}");
    let garde = b["replacedDocumentId"].clone();
    assert!(garde.is_i64(), "{b}");

    // De nouveau 50 pièces : un PDF déjà gardé ne demande pas de place.
    executer(
        &pool,
        "DELETE FROM journal_entry_documents ORDER BY id LIMIT 1",
    )
    .await;
    let (s, b) = a.remplacer(id, ORIGINAL).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(a.pieces(id).await.len() as i64, MAX_PER_ENTRY);
    let (s, b) = a.remplacer(id, AUTRE).await;
    assert_eq!((s, b["replacedDocumentId"].clone()), (200, garde), "{b}");
}

/// Amendement P-1 — l'ancien fichier manque, ou est altéré : rien à garder, le
/// remplacement passe et l'audit le dit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn remplacer_un_pdf_perdu_ne_garde_rien(pool: MySqlPool) {
    let a = monter(&pool).await;
    for altere in [false, true] {
        let id = a.validee().await;
        a.joint(id, ORIGINAL).await;
        if altere {
            std::fs::write(a.chemin(ORIGINAL), b"%PDF-1.4 autre").unwrap();
        } else {
            std::fs::remove_file(a.chemin(ORIGINAL)).unwrap();
        }
        let (s, b) = a.remplacer(id, AUTRE).await;
        assert_eq!((s, b["replaced"].clone()), (200, json!(true)), "{b}");
        assert_eq!(b["replacedDocumentId"], Value::Null, "{b}");
        assert!(a.pieces(id).await.is_empty());
        let details = audit_details(&pool, "invoice", id, ACTION).await.unwrap();
        assert_eq!(details["oldPdfSha256"], sha(ORIGINAL));
        assert!(
            details
                .as_object()
                .unwrap()
                .contains_key("replacedDocumentId")
        );
        assert_eq!(details["replacedDocumentId"], Value::Null);
        assert_eq!(a.pdf(id).await, (200, AUTRE.to_vec()));
    }
}

/// AC9 — remplacer est jugé comme effacer une pièce : refusé sous exercice clos,
/// postérieur clos et période verrouillée. Tue « juger par `AttachDocument` ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_gels_refusent_de_remplacer(pool: MySqlPool) {
    let a = monter(&pool).await;
    exercice_2026(&a, "Open").await;
    let id = a.validee_au(d(2025, 5, 5)).await;
    a.joint(id, ORIGINAL).await;
    let trace = a.trace(id).await;
    let audit = max_audit_id(&pool).await;
    for (code, gel, lever) in gels(&a) {
        executer(&pool, &gel).await;
        let r = a.remplacer(id, AUTRE).await;
        exiger_refus(&r, 409, "JOURNAL_ENTRY_DOCUMENT_FROZEN", code);
        assert_eq!(r.1["error"]["details"]["cause"]["code"], code);
        assert!(message(&r.1).contains("ni ne se remplace"), "{}", r.1);
        assert_eq!(a.trace(id).await, trace, "{code}");
        assert_eq!(max_audit_id(&pool).await, audit, "{code}");
        executer(&pool, &lever).await;
    }
    let (s, b) = a.remplacer(id, AUTRE).await;
    assert_eq!((s, b["replaced"].clone()), (200, json!(true)), "{b}");
}

// ---------------------------------------------------------------------------
// Kesh ne rend jamais une facture `external`
// ---------------------------------------------------------------------------

/// AC6 — le fichier perdu, facture validée puis annulée : `410` et son message,
/// « Refiger » refusé, aucun fichier neuf ; rejoint, il est rétabli. Intact ou
/// altéré : les réponses d'aujourd'hui.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_original_perdu_ne_se_refige_pas(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    a.joint(id, ORIGINAL).await;
    let fichier = a.chemin(ORIGINAL);
    exiger_refus(&a.refiger(id).await, 409, "INVOICE_PDF_PRESENT", "intact");
    std::fs::write(&fichier, b"%PDF-1.4 autre").unwrap();
    exiger_refus(&a.refiger(id).await, 409, "INVOICE_PDF_INTEGRITY", "altéré");

    for statut in ["validated", "cancelled"] {
        if statut == "cancelled" {
            a.annuler(id).await;
        }
        assert_eq!(a.facture(id).await.status, statut, "montage");
        std::fs::remove_file(&fichier).unwrap();
        let fichiers = a.fichiers();
        let trace = a.trace(id).await;

        let r = a.pdf_refuse(id).await;
        exiger_refus(&r, 410, "INVOICE_PDF_GONE", statut);
        let texte = message(&r.1);
        assert!(
            texte.contains("PDF d’origine")
                // Story 120-7c (#2317) — le message dit qui peut agir, et n'ordonne
                // à personne un geste que son rôle ne permet pas.
                && texte.contains("Un administrateur peut le restaurer")
                && texte.contains(
                    "un comptable ou un administrateur peut aussi joindre de nouveau"
                )
                && !texte.contains("Restaurez")
                && !texte.contains("joignez")
                && texte.contains(&format!("{}.pdf", sha(ORIGINAL)))
                && !texte.contains("refiger")
                && !texte.contains(['\u{2068}', '\u{2069}']),
            "{statut} : {texte}"
        );
        exiger_refus(
            &a.refiger(id).await,
            409,
            "INVOICE_ORIGINAL_PDF_MISSING",
            statut,
        );
        assert_eq!(a.fichiers(), fichiers, "{statut} : aucun fichier neuf");
        assert_eq!(a.trace(id).await, trace, "{statut}");

        let (s, b) = a.joindre(id, ORIGINAL).await;
        assert_eq!((s, b["duplicate"].clone()), (200, json!(true)), "{b}");
        assert_eq!(a.pdf(id).await, (200, ORIGINAL.to_vec()));
    }
}

/// AC6 — une facture `external` sans PDF (posée en SQL) : ni téléchargement, ni
/// envoi, ni fichier ; en brouillon, la réponse d'aujourd'hui.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_externe_sans_pdf_n_est_pas_rendue(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (validee, brouillon) = (a.validee().await, a.brouillon(d(2026, 2, 10)).await);
    executer(&pool, "UPDATE invoices SET pdf_origin = 'external'").await;
    for (id, statut, code) in [
        (validee, 409, "INVOICE_ORIGINAL_PDF_MISSING"),
        (brouillon, 400, "INVOICE_NOT_VALIDATED"),
    ] {
        exiger_refus(&a.pdf_refuse(id).await, statut, code, "téléchargement");
        exiger_refus(&a.envoyer(id).await, statut, code, "envoi");
        assert!(a.facture(id).await.pdf_sha256.is_none());
        exiger_refus(
            &a.refiger(id).await,
            409,
            "INVOICE_ORIGINAL_PDF_MISSING",
            "refiger",
        );
    }
    assert_eq!(a.fichiers(), Vec::<String>::new());
    assert!(a.mailer.sent_emails().is_empty());
}

// ---------------------------------------------------------------------------
// Dévalider
// ---------------------------------------------------------------------------

/// AC7 — l'original traverse la dévalidation, le PDF de Kesh se détache ;
/// l'instantané d'audit dit l'origine.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_original_traverse_la_devalidation(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (externe, de_kesh) = (a.validee().await, a.validee().await);
    a.joint(externe, ORIGINAL).await;
    assert_eq!(a.pdf(de_kesh).await.0, 200);
    let gele = a.facture(externe).await.pdf_frozen_at;
    for (id, origine) in [(externe, "external"), (de_kesh, "kesh")] {
        a.devalider(id).await;
        let details = audit_details(&pool, "invoice", id, "invoice.unvalidated")
            .await
            .unwrap();
        assert_eq!(details["pdfOrigin"], origine, "{details}");
        assert!(details["pdfSha256"].is_string(), "{details}");
        exiger_refus(
            &a.envoyer(id).await,
            400,
            "INVOICE_NOT_VALIDATED",
            "envoi en brouillon",
        );
    }
    let f = a.facture(externe).await;
    assert_eq!(
        (f.status.as_str(), f.pdf_sha256, f.pdf_frozen_at),
        ("draft", Some(sha(ORIGINAL)), gele)
    );
    assert_eq!(a.pdf(externe).await, (200, ORIGINAL.to_vec()));
    let f = a.facture(de_kesh).await;
    assert_eq!((f.pdf_sha256, f.pdf_storage_path), (None, None));
    assert_eq!((f.pdf_frozen_at, f.pdf_language), (None, None));

    a.valider(externe).await;
    a.valider(de_kesh).await;
    assert_eq!(a.pdf(externe).await, (200, ORIGINAL.to_vec()));
    let (s, octets) = a.pdf(de_kesh).await;
    assert_eq!(s, 200);
    assert_ne!(octets, ORIGINAL);
    assert_eq!(a.facture(de_kesh).await.pdf_origin, PdfOrigin::Kesh);
}

/// AC7-bis — corriger le client, la date ou un montant détache l'original : la
/// facture revalidée ne se télécharge, ne s'envoie ni ne se refige avant qu'on ait
/// joint le bon PDF, sans remplacement. L'audit garde l'empreinte détachée, le
/// fichier reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_correction_qui_contredit_l_original_le_detache(pool: MySqlPool) {
    let a = monter(&pool).await;
    let autre_client: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, email, \
         address_street, address_postal_code, address_city, address_country) \
         VALUES (?, 'Entreprise', 'Autre Client Fictif', TRUE, 'autre@example.ch', \
         'Rue fictive', '1000', 'Lausanne', 'CH') RETURNING id",
    )
    .bind(a.c.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    for (cas, ecart) in [
        ("client", json!({ "contactId": autre_client })),
        ("date", json!({ "date": "2026-02-11" })),
        (
            "prix",
            json!({ "lines": [ligne("Prestation fictive", "200.00", "8.1")] }),
        ),
        // Même total hors taxe : seule la TVA change.
        (
            "taux",
            json!({ "lines": [ligne("Prestation fictive", "100.00", "2.6")] }),
        ),
    ] {
        let id = a.brouillon_taxe(d(2026, 2, 10), dec!(8.1)).await;
        a.valider(id).await;
        a.joint(id, ORIGINAL).await;
        a.devalider(id).await;
        a.corriger(id, &ecart).await;

        let f = a.facture(id).await;
        assert_eq!((f.pdf_sha256, f.pdf_storage_path), (None, None), "{cas}");
        assert_eq!((f.pdf_frozen_at, f.pdf_language), (None, None), "{cas}");
        assert_eq!(f.pdf_origin, PdfOrigin::External, "{cas}");
        let details = audit_details(&pool, "invoice", id, "invoice.updated")
            .await
            .unwrap();
        assert_eq!(details["before"]["pdfSha256"], sha(ORIGINAL), "{cas}");
        assert_eq!(details["after"]["pdfSha256"], Value::Null, "{cas}");
        assert!(a.chemin(ORIGINAL).exists(), "{cas} : le fichier reste");

        a.valider(id).await;
        let fichiers = a.fichiers();
        for r in [
            a.pdf_refuse(id).await,
            a.envoyer(id).await,
            a.refiger(id).await,
        ] {
            exiger_refus(&r, 409, "INVOICE_ORIGINAL_PDF_MISSING", cas);
            // Story 120-7c (#2317) — qui peut agir, sans ordre donné à tous.
            let texte = message(&r.1);
            assert!(
                texte.contains("Un comptable ou un administrateur peut")
                    && !texte.contains("Joignez")
                    && !texte.contains("restaurez"),
                "{texte}"
            );
        }
        assert_eq!(a.fichiers(), fichiers, "{cas} : rien n'est rendu");
        assert!(a.mailer.sent_emails().is_empty(), "{cas}");

        a.joint(id, AUTRE).await;
        assert_eq!(a.pdf(id).await, (200, AUTRE.to_vec()), "{cas}");
    }
}

/// AC7-bis — une correction qui ne dit ni à qui, ni quand, ni combien garde
/// l'original ; une facture de Kesh corrigée se rend comme avant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_correction_sans_effet_garde_l_original(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.brouillon_taxe(d(2026, 2, 10), dec!(8.1)).await;
    a.valider(id).await;
    a.joint(id, ORIGINAL).await;
    a.devalider(id).await;
    let gele = a.facture(id).await.pdf_frozen_at;
    // Story 115-2a — un brouillon qui garde son original se lit sans figer.
    let r = a
        .requete(&a.c.admin, Method::GET, &format!("{id}/pdf?freeze=false"))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.bytes().await.unwrap().to_vec(), ORIGINAL);
    let mut compte = ligne("Prestation fictive", "100.00", "8.1");
    compte["revenueAccountId"] = json!(a.c.seeded.accounts["3000"]);
    for (cas, ecart) in [
        ("rien", json!({})),
        (
            "libellé",
            json!({ "lines": [ligne("Prestation renommée", "100.00", "8.1")] }),
        ),
        ("compte", json!({ "lines": [compte] })),
        (
            "échéance et conditions",
            json!({ "dueDate": "2026-04-30", "paymentTerms": "60 jours" }),
        ),
        (
            "ligne partagée",
            json!({ "lines": [ligne("Moitié", "50.00", "8.1"), ligne("Moitié", "50.00", "8.1")] }),
        ),
    ] {
        a.corriger(id, &ecart).await;
        let f = a.facture(id).await;
        assert_eq!(
            (f.pdf_sha256, f.pdf_frozen_at, f.pdf_origin),
            (Some(sha(ORIGINAL)), gele, PdfOrigin::External),
            "{cas}"
        );
    }
    a.valider(id).await;
    assert_eq!(a.pdf(id).await, (200, ORIGINAL.to_vec()));

    let de_kesh = a.brouillon_taxe(d(2026, 2, 10), dec!(8.1)).await;
    a.valider(de_kesh).await;
    assert_eq!(a.pdf(de_kesh).await.0, 200);
    a.devalider(de_kesh).await;
    a.corriger(
        de_kesh,
        &json!({ "lines": [ligne("Prestation fictive", "200.00", "8.1")] }),
    )
    .await;
    a.valider(de_kesh).await;
    assert_eq!(a.pdf(de_kesh).await.0, 200);
    assert_eq!(a.facture(de_kesh).await.pdf_origin, PdfOrigin::Kesh);
}

// ---------------------------------------------------------------------------
// Les courses
// ---------------------------------------------------------------------------

/// AC8 — l'original posé entre le rendu de Kesh et sa pose : c'est lui qui reste
/// et qui est servi. Tue `freeze_pdf` sans ses gardes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_original_gagne_contre_un_rendu_en_cours(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    let company = companies::find_by_id(&pool, a.c.seeded.company_id)
        .await
        .unwrap()
        .unwrap();
    let i18n = bundle();
    let ctx = PdfContext {
        pool: &pool,
        i18n: &i18n,
        documents_dir: a.docs.path(),
        company: &company,
        user_id: a.c.seeded.admin_user_id,
        actor_api_key_id: None,
    };
    let version = a.facture(id).await.version;
    a.joint(id, ORIGINAL).await;
    let rendu = IssuedPdf {
        bytes: b"%PDF-1.7 rendu de Kesh".to_vec(),
        filename_base: "x".into(),
        origin: PdfOrigin::Kesh,
    };
    match issued_invoice_pdf::pose(&ctx, id, version, rendu, Language::Fr, Usage::Download)
        .await
        .unwrap()
    {
        // L'origine servie est celle de ses octets : le PDF des loyers du mois en dépend.
        PoseOutcome::Adopted(pdf) => {
            assert_eq!(pdf.bytes, ORIGINAL);
            assert_eq!(pdf.origin, PdfOrigin::External);
        }
        autre => panic!("attendu Adopted, obtenu {autre:?}"),
    }
    let f = a.facture(id).await;
    assert_eq!(
        (f.pdf_sha256, f.pdf_origin),
        (Some(sha(ORIGINAL)), PdfOrigin::External)
    );
}

type Lancee = tokio::task::JoinHandle<(u16, Value)>;

const VERROU_FACTURE: &[&str] = &["FROM invoices", "FOR UPDATE"];

fn lancer_joindre(a: &App, id: i64, octets: &[u8]) -> Lancee {
    tokio::spawn(lire(a.requete_joindre(
        &a.c.admin,
        id,
        formulaire("facture.pdf", octets),
    )))
}

/// La transaction du test, qui tient le verrou de la facture.
async fn tenir(pool: &MySqlPool, id: i64) -> sqlx::Transaction<'static, sqlx::MySql> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM invoices WHERE id = ? FOR UPDATE")
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx
}

async fn attendre(pool: &MySqlPool, combien: i64, mut finie: impl FnMut() -> bool) {
    let vu = attendre_des_requetes_en_cours(pool, VERROU_FACTURE, combien, &mut finie).await;
    assert!(
        vu,
        "une requête a fini sans attendre : le montage ne prouve rien"
    );
}

/// AC8 — deux originaux différents : un `200`, un `409`, une seule trace. Tue le
/// verrou de la facture retiré.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_deux_originaux(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    let tx = tenir(&pool, id).await;
    let un = lancer_joindre(&a, id, ORIGINAL);
    let deux = lancer_joindre(&a, id, AUTRE);
    attendre(&pool, 2, || un.is_finished() || deux.is_finished()).await;
    tx.commit().await.unwrap();
    let (un, deux) = (un.await.unwrap(), deux.await.unwrap());
    let (gagnant, perdant) = if un.0 == 200 {
        (ORIGINAL, &deux)
    } else {
        assert_eq!(deux.0, 200, "{} / {}", un.1, deux.1);
        (AUTRE, &un)
    };
    exiger_refus(perdant, 409, "INVOICE_ORIGINAL_PDF_DIFFERENT", "le second");
    assert_eq!(a.pdf(id).await, (200, gagnant.to_vec()));
    let traces = audit_actions(&pool, "invoice", id).await;
    assert_eq!(traces.iter().filter(|t| *t == ACTION).count(), 1);
}

/// Amendement P-1 — deux remplacements simultanés : les deux passent, et chaque
/// PDF remplacé est gardé une fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_deux_remplacements(pool: MySqlPool) {
    const TIERS: &[u8] = b"%PDF-1.4\n% une troisieme facture fictive\n%%EOF\n";
    let a = monter(&pool).await;
    let id = a.validee().await;
    a.joint(id, ORIGINAL).await;
    let tx = tenir(&pool, id).await;
    let lancer = |octets| {
        tokio::spawn(lire(
            a.requete_joindre(&a.c.admin, id, formulaire("facture.pdf", octets))
                .query(&[("replace", "true")]),
        ))
    };
    let (un, deux) = (lancer(AUTRE), lancer(TIERS));
    attendre(&pool, 2, || un.is_finished() || deux.is_finished()).await;
    tx.commit().await.unwrap();
    for r in [un.await.unwrap(), deux.await.unwrap()] {
        assert_eq!(
            (r.0, r.1["replaced"].clone()),
            (200, json!(true)),
            "{}",
            r.1
        );
    }
    let (_, reste) = a.pdf(id).await;
    let perdu = if reste == AUTRE { TIERS } else { AUTRE };
    let gardes: Vec<_> = a.pieces(id).await.into_iter().map(|p| p.3).collect();
    assert_eq!(gardes, [sha(ORIGINAL), sha(perdu)]);
    let traces = audit_actions(&pool, "invoice", id).await;
    assert_eq!(traces.iter().filter(|t| *t == ACTION).count(), 3);
}

/// AC8 — la facture redevient brouillon pendant que l'original attend : refusé,
/// rien n'est posé. Tue le verrou de la facture retiré (statut lu avant).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_contre_la_devalidation(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    let mut tx = tenir(&pool, id).await;
    let r = lancer_joindre(&a, id, ORIGINAL);
    attendre(&pool, 1, || r.is_finished()).await;
    sqlx::query("UPDATE invoices SET status = 'draft', journal_entry_id = NULL WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    exiger_refus(
        &r.await.unwrap(),
        400,
        "INVOICE_NOT_VALIDATED",
        "dévalidée entre-temps",
    );
    let f = a.facture(id).await;
    assert_eq!((f.pdf_sha256, f.pdf_origin), (None, PdfOrigin::Kesh));
    assert!(
        !audit_actions(&pool, "invoice", id)
            .await
            .contains(&ACTION.to_string())
    );
}

/// AC8 — contre un règlement : les deux aboutissent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_contre_un_reglement(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    let tx = tenir(&pool, id).await;
    let original = lancer_joindre(&a, id, ORIGINAL);
    let reglement = {
        let (pool, s) = (pool.clone(), &a.c.seeded);
        let (user, cid, caisse) = (s.admin_user_id, s.company_id, s.accounts["1000"]);
        tokio::spawn(async move {
            common::settle_at_current_version(
                &pool,
                user,
                cid,
                id,
                SettlementChoice::InternalAccount { account_id: caisse },
                dec!(100),
                d(2026, 2, 15),
            )
            .await
            .map(|_| ())
        })
    };
    attendre(&pool, 2, || {
        original.is_finished() || reglement.is_finished()
    })
    .await;
    tx.commit().await.unwrap();
    let (s, b) = original.await.unwrap();
    assert_eq!(s, 200, "{b}");
    reglement.await.unwrap().expect("règlement");
    let f = a.facture(id).await;
    assert!(f.paid_at.is_some());
    assert_eq!(f.pdf_origin, PdfOrigin::External);
}

// ---------------------------------------------------------------------------
// Le schéma
// ---------------------------------------------------------------------------

/// `pdf_origin` se compare en binaire : `External`, que Kesh ne lirait pas comme
/// externe, est refusé. Tue le `CHECK` sans `BINARY`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_schema_refuse_une_autre_graphie(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a.validee().await;
    for (valeur, admise) in [
        ("external", true),
        ("kesh", true),
        ("External", false),
        ("KESH", false),
        ("autre", false),
        ("", false),
    ] {
        let r = sqlx::query("UPDATE invoices SET pdf_origin = ? WHERE id = ?")
            .bind(valeur)
            .bind(id)
            .execute(&pool)
            .await;
        assert_eq!(r.is_ok(), admise, "{valeur:?}");
        if let Err(e) = r {
            assert!(e.to_string().contains("chk_invoices_pdf_origin"), "{e}");
        }
    }
}
