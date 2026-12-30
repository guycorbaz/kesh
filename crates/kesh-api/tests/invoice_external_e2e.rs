//! Story 115-3b (#1609) — une facture **émise ailleurs**, créée, reprise et
//! validée **par HTTP** : `external` de `POST /invoices`, la répétition d'un
//! envoi, la suite des numéros de Kesh, les écarts de TVA et de total, l'original
//! joint au brouillon, l'écriture.
//!
//! Montage : `common::tva` (société seedée, un exercice 2020-2030 : les numéros de
//! Kesh sont `F-2020-0001`, `F-2020-0002`…), un compte d'arrondi, un client, un
//! dossier des documents propre au test, l'horloge arrêtée au 15.03.2026. L'arrondi
//! à 5 centimes de la société est actif, comme par défaut. Fixtures fictives.
//! Pré-requis : MariaDB démarré.

mod common;

use std::sync::Arc;

use kesh_api::AppState;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_core::text::repli_de_la_base;
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use kesh_db::test_fixtures::{
    attendre_des_requetes_en_cours, designate_rounding_account, disable_rounding_to_5_centimes,
};
use reqwest::Method;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::audit_traces::{create_key_via_http, max_audit_id};
use common::tva::{
    Ctx, bundle, code, code_erreur, compte, d, dec_de, effective_trimestrielle, forge_jwt, get,
    inscrire, instant, setup_sur, test_config,
};
use common::{audit_actions, audit_details, decompte_tva, tdfn};

const ORIGINAL: &[u8] = b"%PDF-1.4\n% facture fictive 115-3b\n%%EOF\n";
const AUTRE: &[u8] = b"%PDF-1.4\n% une autre facture fictive\n%%EOF\n";

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

struct App {
    c: Ctx,
    docs: tempfile::TempDir,
    client: i64,
}

fn etat(pool: &MySqlPool, docs: &std::path::Path) -> AppState {
    let mut config = test_config();
    config.documents_dir = docs.to_string_lossy().to_string();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = bundle();
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
    common::horloge::avec_horloge(state, instant("2026-03-15T10:00:00Z"))
}

/// Le montage sans compte d'arrondi désigné.
async fn monter_sans_compte_d_arrondi(pool: &MySqlPool) -> App {
    let docs = tempfile::tempdir().unwrap();
    let c = setup_sur(pool, etat(pool, docs.path())).await;
    let client = client(pool, c.seeded.company_id, "Client fictif SA").await;
    App { c, docs, client }
}

async fn monter(pool: &MySqlPool) -> App {
    let a = monter_sans_compte_d_arrondi(pool).await;
    designate_rounding_account(pool, a.cid()).await.unwrap();
    a
}

async fn client(pool: &MySqlPool, company_id: i64, nom: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', ?, TRUE, FALSE) RETURNING id",
    )
    .bind(company_id)
    .bind(nom)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une ligne hors taxe, quantité 1.
fn ligne(prix: &str, taux: &str) -> Value {
    json!({ "description": "Prestation fictive", "quantity": "1", "unitPrice": prix, "vatRate": taux })
}

/// `external` : le numéro et les montants de l'original.
fn externe(numero: &str, total: &str, tva: &str) -> Value {
    json!({ "number": numero, "totalInclVat": total, "vatTotal": tva })
}

/// Les codes d'avertissement propres aux factures émises ailleurs.
fn codes(b: &Value) -> Vec<&str> {
    b["warnings"]
        .as_array()
        .unwrap_or_else(|| panic!("avertissements attendus : {b}"))
        .iter()
        .map(|w| w["code"].as_str().unwrap())
        .filter(|c| c.starts_with("INVOICE_"))
        .collect()
}

fn id_de(b: &Value) -> i64 {
    b["id"].as_i64().unwrap_or_else(|| panic!("facture : {b}"))
}

fn message(b: &Value) -> &str {
    b["error"]["message"].as_str().unwrap()
}

/// Une ligne d'écriture : compte, débit, crédit, code TVA, rôle, groupe, base.
type LigneEcrite = (
    i64,
    Decimal,
    Decimal,
    Option<i64>,
    Option<String>,
    Option<i16>,
    Option<Decimal>,
);

impl App {
    fn pool(&self) -> &MySqlPool {
        &self.c.pool
    }

    fn cid(&self) -> i64 {
        self.c.seeded.company_id
    }

    async fn requete(
        &self,
        jeton: &str,
        m: Method,
        chemin: &str,
        corps: Option<&Value>,
    ) -> (u16, Value) {
        let mut r = self
            .c
            .client
            .request(m, format!("{}/api/v1/{chemin}", self.c.base_url))
            .bearer_auth(jeton);
        if let Some(corps) = corps {
            r = r.json(corps);
        }
        lire_reponse(r).await
    }

    async fn poster(&self, chemin: &str, corps: &Value) -> (u16, Value) {
        self.requete(&self.c.admin, Method::POST, chemin, Some(corps))
            .await
    }

    /// Une demande datée du 10.02.2026.
    fn demande(&self, external: Value, lignes: Value) -> Value {
        json!({ "contactId": self.client, "date": "2026-02-10", "lines": lignes,
                "external": external })
    }

    /// 100.00 à 8,1 % : 108.10, dont 8.10 de TVA, sans aucun écart.
    fn simple(&self, numero: &str) -> Value {
        self.demande(
            externe(numero, "108.10", "8.10"),
            json!([ligne("100.00", "8.10")]),
        )
    }

    /// Crée (`201` exigé, `alreadyRecorded` absent) ; rend la facture.
    async fn creee(&self, corps: &Value) -> Value {
        let (s, b) = self.poster("invoices", corps).await;
        assert_eq!(s, 201, "{b}");
        assert!(b.get("alreadyRecorded").is_none(), "{b}");
        b
    }

    /// La même demande : `200`, `alreadyRecorded`, la facture `id`, rien d'écrit.
    async fn deja(&self, corps: &Value, id: i64, cas: &str) -> Value {
        let avant = self.photo().await;
        let (s, b) = self.poster("invoices", corps).await;
        assert_eq!(s, 200, "{cas} : {b}");
        assert_eq!(b["alreadyRecorded"], json!(true), "{cas} : {b}");
        assert_eq!(id_de(&b), id, "{cas}");
        assert_eq!(self.photo().await, avant, "{cas} : rien ne s'écrit");
        b
    }

    /// Une création refusée : rien n'est créé, ni tracé.
    async fn refusee(&self, corps: &Value, statut: u16, attendu: &str, cas: &str) -> Value {
        let avant = self.photo().await;
        let (s, b) = self.poster("invoices", corps).await;
        assert_eq!((s, code_erreur(&b)), (statut, attendu), "{cas} : {b}");
        assert_eq!(self.photo().await, avant, "{cas} : rien ne s'écrit");
        b
    }

    /// Ce qu'une requête sans écriture ne change pas.
    async fn photo(&self) -> (i64, i64, Option<i64>) {
        let factures = sqlx::query_scalar("SELECT COUNT(*) FROM invoices")
            .fetch_one(self.pool())
            .await
            .unwrap();
        (
            factures,
            max_audit_id(self.pool()).await,
            self.compteur().await,
        )
    }

    /// Le prochain rang de Kesh ; `None` tant qu'aucun numéro n'est sorti.
    async fn compteur(&self) -> Option<i64> {
        sqlx::query_scalar("SELECT next_number FROM invoice_number_sequences WHERE company_id = ?")
            .bind(self.cid())
            .fetch_optional(self.pool())
            .await
            .unwrap()
    }

    async fn facture(&self, id: i64) -> Value {
        let (s, b) = get(&self.c, &format!("/api/v1/invoices/{id}")).await;
        assert_eq!(s, 200, "{b}");
        assert!(b.get("alreadyRecorded").is_none(), "{b}");
        b
    }

    async fn valider(&self, id: i64) -> (u16, Value) {
        self.requete(
            &self.c.admin,
            Method::POST,
            &format!("invoices/{id}/validate"),
            None,
        )
        .await
    }

    async fn validee(&self, id: i64) -> Value {
        let (s, b) = self.valider(id).await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(b["status"], "validated");
        b
    }

    async fn devalidee(&self, id: i64) {
        let version = self.facture(id).await["version"].clone();
        let (s, b) = self
            .poster(
                &format!("invoices/{id}/unvalidate"),
                &json!({ "version": version }),
            )
            .await;
        assert_eq!(s, 200, "{b}");
    }

    /// `PUT` : `date` et `lignes` ; rend la réponse.
    async fn corriger(&self, id: i64, date: &str, lignes: Value) -> (u16, Value) {
        let corps = json!({ "contactId": self.client, "date": date, "lines": lignes,
                            "version": self.facture(id).await["version"],
                            // Ignoré par la route, comme tout champ inconnu.
                            "external": { "number": "IGNORE" } });
        self.requete(
            &self.c.admin,
            Method::PUT,
            &format!("invoices/{id}"),
            Some(&corps),
        )
        .await
    }

    async fn supprimer(&self, id: i64) {
        let (s, b) = self
            .requete(
                &self.c.admin,
                Method::DELETE,
                &format!("invoices/{id}"),
                None,
            )
            .await;
        assert_eq!(s, 204, "{b}");
    }

    /// Une facture de Kesh, brouillon.
    async fn de_kesh(&self, date: &str, lignes: Value) -> i64 {
        let b = self
            .creee(&json!({ "contactId": self.client, "date": date, "lines": lignes }))
            .await;
        assert!(b.get("external").is_none(), "{b}");
        id_de(&b)
    }

    /// Une facture de Kesh validée ; rend son numéro.
    async fn numero_de_kesh(&self) -> String {
        let id = self
            .de_kesh("2026-02-10", json!([ligne("100.00", "8.10")]))
            .await;
        self.validee(id).await["invoiceNumber"]
            .as_str()
            .unwrap()
            .to_string()
    }

    async fn joindre_a(
        &self,
        jeton: &str,
        id: i64,
        octets: &[u8],
        remplacer: bool,
    ) -> (u16, Value) {
        let suite = if remplacer { "?replace=true" } else { "" };
        let part = reqwest::multipart::Part::bytes(octets.to_vec()).file_name("facture.pdf");
        lire_reponse(
            self.c
                .client
                .put(format!(
                    "{}/api/v1/invoices/{id}/original-pdf{suite}",
                    self.c.base_url
                ))
                .bearer_auth(jeton)
                .multipart(reqwest::multipart::Form::new().part("file", part)),
        )
        .await
    }

    async fn joindre(&self, id: i64, octets: &[u8]) -> (u16, Value) {
        self.joindre_a(&self.c.admin, id, octets, false).await
    }

    fn fichiers(&self) -> usize {
        std::fs::read_dir(self.docs.path()).unwrap().count()
    }

    /// Les lignes de l'écriture de vente, dans l'ordre.
    async fn ecriture(&self, id: i64) -> Vec<LigneEcrite> {
        let lignes: Vec<LigneEcrite> = sqlx::query_as(
            "SELECT l.account_id, l.debit, l.credit, l.vat_code_id, l.vat_role, l.vat_group, \
             l.vat_base_amount FROM journal_entry_lines l JOIN invoices i \
             ON i.journal_entry_id = l.entry_id WHERE i.id = ? ORDER BY l.line_order",
        )
        .bind(id)
        .fetch_all(self.pool())
        .await
        .unwrap();
        assert!(!lignes.is_empty(), "la facture {id} a son écriture");
        lignes
    }

    /// Le solde (débit moins crédit) d'un compte dans l'écriture.
    async fn solde(&self, id: i64, compte: i64) -> Decimal {
        self.ecriture(id)
            .await
            .iter()
            .filter(|l| l.0 == compte)
            .map(|l| l.1 - l.2)
            .sum::<Decimal>()
            .normalize()
    }

    async fn compte_d_arrondi(&self) -> i64 {
        sqlx::query_scalar(
            "SELECT default_rounding_account_id FROM company_invoice_settings WHERE company_id = ?",
        )
        .bind(self.cid())
        .fetch_one(self.pool())
        .await
        .unwrap()
    }

    async fn sql(&self, requete: &str) {
        sqlx::raw_sql(sqlx::AssertSqlSafe(requete))
            .execute(self.pool())
            .await
            .unwrap_or_else(|e| panic!("{requete} : {e}"));
    }

    async fn format(&self, format: &str) {
        self.sql(&format!(
            "UPDATE company_invoice_settings SET invoice_number_format = '{format}'"
        ))
        .await;
    }

    /// La ligne de `GET /invoices` d'une facture.
    async fn ligne_de_liste(&self, id: i64) -> Value {
        let (s, b) = get(&self.c, "/api/v1/invoices?limit=100").await;
        assert_eq!(s, 200, "{b}");
        b["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == json!(id))
            .unwrap_or_else(|| panic!("facture {id} absente : {b}"))
            .clone()
    }
}

async fn lire_reponse(r: reqwest::RequestBuilder) -> (u16, Value) {
    let resp = r.send().await.unwrap();
    let status = resp.status().as_u16();
    let texte = resp.text().await.unwrap();
    (
        status,
        serde_json::from_str(&texte).unwrap_or(Value::String(texte)),
    )
}

// ---------------------------------------------------------------------------
// Créer, joindre, valider
// ---------------------------------------------------------------------------

/// AC2, AC8, AC11, AC13 — les trois gestes, par une clé `read-write` : le numéro et
/// le total de l'original, une écriture juste, les octets rendus tels quels.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_cle_cree_joint_et_valide(pool: MySqlPool) {
    let a = monter(&pool).await;
    let (_, cle) = create_key_via_http(
        &a.c.client,
        &a.c.base_url,
        &a.c.admin,
        "outil de facturation",
        "read-write",
    )
    .await;
    let mut demande = a.simple("WEB-1042");
    demande["external"]["paymentReference"] = json!("RF18539007547034");
    demande["external"]["vatRounding"] = json!("per_line");

    let (s, b) = a
        .requete(&cle, Method::POST, "invoices", Some(&demande))
        .await;
    assert_eq!(s, 201, "{b}");
    let id = id_de(&b);
    assert_eq!(b["invoiceNumber"], "WEB-1042");
    assert_eq!(b["status"], "draft");
    assert_eq!(b["pdfOrigin"], "external");
    assert_eq!(b["vatRounding"], "per_line");
    assert_eq!(b["external"]["paymentReference"], "RF18539007547034");
    for (champ, attendu) in [
        ("totalInclVat", dec!(108.1)),
        ("vatTotal", dec!(8.1)),
        ("totalDifference", dec!(0)),
        ("vatDifference", dec!(0)),
    ] {
        assert_eq!(dec_de(&b["external"][champ]), attendu, "{champ}");
    }
    assert!(codes(&b).is_empty(), "{b}");
    let trace = audit_details(&pool, "invoice", id, "invoice.created")
        .await
        .unwrap();
    assert!(
        trace.to_string().contains("RF18539007547034"),
        "la trace porte l'original : {trace}"
    );

    let (s, j) = a.joindre_a(&cle, id, ORIGINAL, false).await;
    assert_eq!(
        (s, j["duplicate"].clone(), j["replaced"].clone()),
        (200, json!(false), json!(false)),
        "{j}"
    );

    // Le geste du guide : sans corps.
    let (s, v) = a
        .requete(&cle, Method::POST, &format!("invoices/{id}/validate"), None)
        .await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["invoiceNumber"], "WEB-1042");
    assert_eq!(dec_de(&v["footer"]["total"]), dec!(108.1));
    assert!(codes(&v).is_empty(), "l'original est joint : {v}");
    assert_eq!(a.compteur().await, None, "le compteur de Kesh ne sert pas");

    let comptes = &a.c.seeded.accounts;
    assert_eq!(a.solde(id, comptes["1100"]).await, dec!(108.1));
    assert_eq!(a.solde(id, comptes["3000"]).await, dec!(-100));
    assert_eq!(a.solde(id, comptes["2000"]).await, dec!(-8.1));
    assert_eq!(a.ecriture(id).await.len(), 3, "sans ligne d'arrondi");

    let r =
        a.c.client
            .get(format!("{}/api/v1/invoices/{id}/pdf", a.c.base_url))
            .bearer_auth(&cle)
            .send()
            .await
            .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.bytes().await.unwrap().to_vec(), ORIGINAL);
}

/// [P-4] AC8 — valider sans l'original est permis et averti ; les rapports disent
/// l'original manquant, puis figé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn valider_sans_l_original_avertit(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = id_de(&a.creee(&a.simple("WEB-1")).await);
    let v = a.validee(id).await;
    assert_eq!(codes(&v), ["INVOICE_ORIGINAL_PDF_MISSING"]);
    let justificatifs = format!(
        "/api/v1/journal-entries/{}/documents",
        v["journalEntryId"].as_i64().unwrap()
    );
    let etat = |b: Value| {
        b.as_array()
            .unwrap_or_else(|| panic!("liste : {b}"))
            .iter()
            .find(|e| e["kind"] == "invoice")
            .unwrap()["pdfStatus"]
            .clone()
    };
    assert_eq!(etat(get(&a.c, &justificatifs).await.1), "missing");
    let (s, b) = a.joindre(id, ORIGINAL).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(etat(get(&a.c, &justificatifs).await.1), "frozen");
}

/// AC11 — seul un brouillon créé comme externe reçoit un original.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_brouillon_de_kesh_ne_recoit_pas_d_original(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = a
        .de_kesh("2026-02-10", json!([ligne("100.00", "8.10")]))
        .await;
    for remplacer in [false, true] {
        let (s, b) = a.joindre_a(&a.c.admin, id, ORIGINAL, remplacer).await;
        assert_eq!((s, code_erreur(&b)), (400, "INVOICE_NOT_VALIDATED"), "{b}");
    }
    assert_eq!(a.fichiers(), 0);
}

/// Sur un brouillon, le PDF présent ne se remplace pas : le garder demande
/// l'écriture de vente. Validée, la facture le remplace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sur_un_brouillon_l_original_ne_se_remplace_pas(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = id_de(&a.creee(&a.simple("WEB-1")).await);
    let (s, b) = a.joindre(id, ORIGINAL).await;
    assert_eq!(s, 200, "{b}");
    let empreinte = |f: Value| (f["pdfFrozenAt"].clone(), f["version"].clone());
    let avant = (
        empreinte(a.facture(id).await),
        a.photo().await,
        a.fichiers(),
    );
    for remplacer in [false, true] {
        let (s, b) = a.joindre_a(&a.c.admin, id, AUTRE, remplacer).await;
        assert_eq!((s, code_erreur(&b)), (400, "INVOICE_NOT_VALIDATED"), "{b}");
        assert!(
            !message(&b).to_lowercase().contains("rempla"),
            "le refus n'invite pas à remplacer : {b}"
        );
        assert_eq!(
            (
                empreinte(a.facture(id).await),
                a.photo().await,
                a.fichiers()
            ),
            avant
        );
    }
    for remplacer in [false, true] {
        let (s, b) = a.joindre_a(&a.c.admin, id, ORIGINAL, remplacer).await;
        assert_eq!((s, b["duplicate"].clone()), (200, json!(true)), "{b}");
    }
    a.validee(id).await;
    let (s, b) = a.joindre_a(&a.c.admin, id, AUTRE, true).await;
    assert_eq!((s, b["replaced"].clone()), (200, json!(true)), "{b}");
}

// ---------------------------------------------------------------------------
// [P-2] Répéter un envoi
// ---------------------------------------------------------------------------

/// AC3 — la même demande rend la facture dans son état du moment, sans rien écrire :
/// après une correction, un client archivé, la validation, un avoir.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_meme_demande_ne_cree_rien(pool: MySqlPool) {
    let a = monter(&pool).await;
    let demande = a.simple("WEB-1");
    let id = id_de(&a.creee(&demande).await);
    let b = a.deja(&demande, id, "tout de suite").await;
    assert_eq!(b["status"], "draft");

    let (s, b) = a
        .corriger(id, "2026-02-11", json!([ligne("100.01", "8.10")]))
        .await;
    assert_eq!(s, 200, "{b}");
    let b = a.deja(&demande, id, "brouillon corrigé").await;
    assert_eq!(b["date"], "2026-02-11", "l'état du moment");

    a.sql(&format!(
        "UPDATE contacts SET active = FALSE WHERE id = {}",
        a.client
    ))
    .await;
    a.deja(&demande, id, "client archivé").await;
    a.sql(&format!(
        "UPDATE contacts SET active = TRUE WHERE id = {}",
        a.client
    ))
    .await;

    a.validee(id).await;
    let b = a.deja(&demande, id, "validée").await;
    assert_eq!(b["status"], "validated");

    let (s, b) = a
        .poster(
            "credit-notes",
            &json!({ "invoiceId": id, "date": "2026-02-20" }),
        )
        .await;
    assert_eq!(s, 201, "{b}");
    let b = a.deja(&demande, id, "annulée par un avoir").await;
    assert_eq!(b["status"], "cancelled");
    assert_eq!(
        audit_actions(&pool, "invoice", id)
            .await
            .iter()
            .filter(|x| *x == "invoice.created")
            .count(),
        1
    );
}

/// AC3 — le numéro d'une facture de Kesh est pris, à montants égaux aussi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_numero_d_une_facture_de_kesh_est_pris(pool: MySqlPool) {
    let a = monter(&pool).await;
    let numero = a.numero_de_kesh().await;
    assert_eq!(numero, "F-2020-0001", "montage");
    let b = a
        .refusee(
            &a.simple(&numero),
            409,
            "INVOICE_EXTERNAL_NUMBER_TAKEN",
            "numéro de Kesh",
        )
        .await;
    let kesh: i64 = sqlx::query_scalar("SELECT id FROM invoices")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(b["error"]["details"], json!({ "invoiceId": kesh }));
}

/// AC4 — un seul champ changé, et c'est une autre demande ; la même, écrite
/// autrement, est la même.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_demande_se_compare_normalisee(pool: MySqlPool) {
    let a = monter(&pool).await;
    let mut base = a.simple("WEB-1");
    base["dueDate"] = json!("2026-03-12");
    base["paymentTerms"] = json!("30 jours net");
    base["external"]["paymentReference"] = json!("REF 1");
    let id = id_de(&a.creee(&base).await);

    let changer = |chemin: &str, valeur: Value| {
        let mut v = base.clone();
        *v.pointer_mut(chemin.rsplit_once('/').unwrap().0).unwrap() = {
            let (parent, cle) = chemin.rsplit_once('/').unwrap();
            let mut p = base.pointer(parent).unwrap().clone();
            p[cle] = valeur;
            p
        };
        v
    };
    for (chemin, valeur) in [
        ("/contactId", json!(a.client + 1)),
        ("/date", json!("2026-02-11")),
        ("/dueDate", json!("2026-03-13")),
        ("/dueDate", Value::Null),
        ("/paymentTerms", json!("10 jours net")),
        ("/projectId", json!(1)),
        ("/reverseCharge", json!(false)),
        ("/external/totalInclVat", json!("108.11")),
        ("/external/vatTotal", json!("8.11")),
        ("/external/paymentReference", json!("REF 2")),
        ("/external/vatRounding", json!("per_line")),
        ("/lines/0/description", json!("Autre prestation")),
        ("/lines/0/quantity", json!("2")),
        ("/lines/0/unitPrice", json!("100.01")),
        ("/lines/0/vatRate", json!("2.60")),
        ("/lines/0/revenueAccountId", json!(1)),
        ("/lines/0/vatCodeId", json!(1)),
        ("/lines/0/priceType", json!("net")),
        ("/lines/0/productId", json!(1)),
        ("/lines/0/lineType", json!("comment")),
        (
            "/lines",
            json!([ligne("100.00", "8.10"), ligne("0.00", "0.00")]),
        ),
    ] {
        a.refusee(
            &changer(chemin, valeur.clone()),
            409,
            "INVOICE_EXTERNAL_NUMBER_TAKEN",
            &format!("{chemin} = {valeur}"),
        )
        .await;
    }
    for (chemin, valeur) in [
        ("/external/number", json!("  WEB-1 ")),
        ("/external/totalInclVat", json!("108.1")),
        ("/external/vatTotal", json!("8.100")),
        ("/external/vatRounding", json!("per_rate")),
        ("/external/vatRounding", Value::Null),
        ("/external/paymentReference", json!(" REF 1 ")),
        ("/paymentTerms", json!(" 30 jours net ")),
        ("/projectId", Value::Null),
        ("/reverseCharge", Value::Null),
        ("/lines/0/description", json!(" Prestation fictive ")),
        ("/lines/0/quantity", json!("1.00")),
        ("/lines/0/unitPrice", json!("100.0")),
        ("/lines/0/vatRate", json!("8.1")),
        ("/lines/0/lineType", json!("priced")),
        ("/lines/0/vatCodeId", Value::Null),
    ] {
        a.deja(
            &changer(chemin, valeur.clone()),
            id,
            &format!("{chemin} = {valeur}"),
        )
        .await;
    }
}

/// AC3 — deux envois simultanés : un `201`, un `200`, une facture. Le test tient le
/// numéro dans sa propre transaction, si bien que les deux ont passé la recherche
/// et attendent leur `INSERT`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_envois_simultanes_donnent_une_facture(pool: MySqlPool) {
    let a = monter(&pool).await;
    let demande = a.simple("WEB-1");
    let mut tx = pool.begin().await.unwrap();
    sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, date, invoice_number) \
         VALUES (?, ?, '2026-02-10', 'WEB-1')",
    )
    .bind(a.cid())
    .bind(a.client)
    .execute(&mut *tx)
    .await
    .unwrap();
    let (un, deux, vus) = tokio::join!(
        a.poster("invoices", &demande),
        a.poster("invoices", &demande),
        async {
            let vus =
                attendre_des_requetes_en_cours(&pool, &["INSERT INTO invoices"], 2, || false).await;
            tx.rollback().await.unwrap();
            vus
        }
    );
    assert!(vus, "montage : les deux envois attendent leur INSERT");
    let mut reponses = [un, deux];
    reponses.sort_by_key(|r| r.0);
    let [(s_deja, deja), (s_cree, cree)] = reponses;
    assert_eq!((s_deja, s_cree), (200, 201), "{deja} / {cree}");
    assert_eq!(deja["alreadyRecorded"], json!(true));
    assert!(cree.get("alreadyRecorded").is_none());
    assert_eq!(id_de(&deja), id_de(&cree));
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM invoices")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

// ---------------------------------------------------------------------------
// AC10 — la suite des numéros de Kesh
// ---------------------------------------------------------------------------

/// Un numéro que Kesh attribuerait encore est refusé et nommé ; un rang dépassé et
/// libre, ou un autre préfixe, passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_numero_de_la_suite_de_kesh_est_refuse(pool: MySqlPool) {
    let a = monter(&pool).await;
    let refuser = async |numero: &str| {
        let b = a
            .refusee(
                &a.simple(numero),
                409,
                "INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE",
                numero,
            )
            .await;
        assert_eq!(
            b["error"]["details"],
            json!({ "number": numero, "format": "F-{YEAR}-{SEQ:04}" })
        );
        assert!(
            message(&b).contains(numero) && message(&b).contains("F-{YEAR}-{SEQ:04}"),
            "{b}"
        );
    };
    // Aucun compteur encore : dès le premier rang.
    refuser("F-2020-0001").await;
    refuser("f-2020-0312").await;
    a.numero_de_kesh().await;
    a.sql("UPDATE invoice_number_sequences SET next_number = 5")
        .await;
    refuser("F-2020-0005").await;
    refuser("F-2020-12345").await;
    for numero in ["F-2020-0004", "F-2020-5", "WEB-0005", "F-2019-0005"] {
        a.creee(&a.simple(numero)).await;
    }
}

/// Une date qu'aucun exercice ne couvre : l'année compte comme celle du futur
/// exercice.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_annee_sans_exercice_compte(pool: MySqlPool) {
    let a = monter(&pool).await;
    let mut demande = a.simple("F-2031-0001");
    demande["date"] = json!("2031-01-15");
    a.refusee(
        &demande,
        409,
        "INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE",
        "2031, sans exercice",
    )
    .await;
}

/// L'année d'après et celle d'avant comptent, si un exercice peut encore y
/// commencer ; une année entièrement couverte, ou plus lointaine, non.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_annees_voisines_comptent(pool: MySqlPool) {
    let a = monter(&pool).await;
    // Un exercice décalé : ses numéros portent 2025, le suivant commence en 2026.
    a.sql("UPDATE fiscal_years SET start_date = '2025-07-01', end_date = '2026-06-30'")
        .await;
    for numero in ["F-2025-0003", "F-2026-0003", "F-2027-0003"] {
        a.refusee(
            &a.simple(numero),
            409,
            "INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE",
            numero,
        )
        .await;
    }
    for numero in ["F-2024-0003", "F-2028-0003"] {
        a.creee(&a.simple(numero)).await;
    }
    // L'exercice d'après existe et a dépassé ce rang : 2026 est couverte, seul son
    // compteur parle.
    a.sql(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         SELECT company_id, '2026/2027', '2026-07-01', '2027-06-30', 'Open' FROM fiscal_years",
    )
    .await;
    a.sql(
        "INSERT INTO invoice_number_sequences (company_id, fiscal_year_id, next_number) \
         SELECT company_id, id, 5 FROM fiscal_years WHERE name = '2026/2027'",
    )
    .await;
    a.creee(&a.simple("F-2026-0003")).await;
    a.refusee(
        &a.simple("F-2026-0005"),
        409,
        "INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE",
        "le prochain rang de 2026",
    )
    .await;
}

/// Un numéro que la base tient pour égal à un prochain numéro de Kesh est refusé :
/// casse, accent. Sinon, cette facture de Kesh ne se validerait
/// plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_numero_se_compare_comme_la_base(pool: MySqlPool) {
    let a = monter(&pool).await;
    // Le repli égale ce que la base égale, et rien d'autre.
    for (un, autre, attendu) in [
        ("Ｆ-1", "f-1", true),
        ("F\u{301}", "F", true),
        ("É", "e", true),
        ("œ", "OE", true),
        ("ß", "SS", true),
        ("F\u{A0}1", "F 1", true),
        ("æ", "ae", false),
        ("ø", "o", false),
        ("ł", "l", false),
        ("đ", "d", false),
        ("F–1", "F-1", false),
    ] {
        let egal: bool =
            sqlx::query_scalar("SELECT CONVERT(? USING utf8mb4) COLLATE utf8mb4_unicode_ci = ?")
                .bind(un)
                .bind(autre)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(egal, attendu, "la base : {un:?} / {autre:?}");
        assert_eq!(
            repli_de_la_base(un) == repli_de_la_base(autre),
            attendu,
            "le repli : {un:?} / {autre:?}"
        );
    }
    // Une lettre que la QR-facture refuse l'est avant toute comparaison.
    for numero in ["Ｆ-2020-0001", "F\u{301}-2020-0001"] {
        a.refusee(
            &a.simple(numero),
            400,
            "INVOICE_EXTERNAL_NUMBER_INVALID",
            numero,
        )
        .await;
    }
    a.format("E-{YEAR}-{SEQ:04}").await;
    for numero in ["e-2020-0001", "É-2020-0001", "E\u{301}-2020-0001"] {
        a.refusee(
            &a.simple(numero),
            409,
            "INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE",
            numero,
        )
        .await;
    }
}

/// Une société sans réglages : le format par défaut de la base vaut, et un refus
/// ne crée pas ces réglages.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_refus_ne_cree_pas_les_reglages(pool: MySqlPool) {
    let a = monter(&pool).await;
    a.sql("DELETE FROM company_invoice_settings").await;
    let b = a
        .refusee(
            &a.simple("F-2020-0001"),
            409,
            "INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE",
            "sans réglages",
        )
        .await;
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM company_invoice_settings")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
    let format: String = sqlx::query_scalar(
        "INSERT INTO company_invoice_settings (company_id) VALUES (?) \
         RETURNING invoice_number_format",
    )
    .bind(a.cid())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(b["error"]["details"]["format"], json!(format));
}

/// AC3, AC10 — le rejeu passe avant la suite de Kesh.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_format_change_ne_casse_pas_le_rejeu(pool: MySqlPool) {
    let a = monter(&pool).await;
    let demande = a.simple("WEB-0002");
    let id = id_de(&a.creee(&demande).await);
    a.format("WEB-{SEQ:04}").await;
    a.deja(&demande, id, "format changé").await;
    a.refusee(
        &a.simple("WEB-0003"),
        409,
        "INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE",
        "le nouveau format vaut",
    )
    .await;
}

/// AC10, le filet — Kesh arrive malgré tout sur un numéro externe : refus qui le
/// nomme, compteur intact ; un autre format, et la validation passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn kesh_arrive_sur_un_numero_externe(pool: MySqlPool) {
    let a = monter(&pool).await;
    a.creee(&a.simple("WEB-0002")).await;
    a.format("WEB-{SEQ:04}").await;
    assert_eq!(a.numero_de_kesh().await, "WEB-0001");
    let avant = a.compteur().await;
    let id = a
        .de_kesh("2026-02-10", json!([ligne("100.00", "8.10")]))
        .await;
    let (s, b) = a.valider(id).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "NUMBER_FORMAT_UNRENDERABLE"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["cause"], "duplicate");
    assert!(
        message(&b).contains("WEB-0002") && message(&b).contains("facture émise ailleurs"),
        "{b}"
    );
    assert_eq!(a.compteur().await, avant, "aucun numéro consommé");
    a.format("K-{SEQ:04}").await;
    assert_eq!(a.validee(id).await["invoiceNumber"], "K-0002");
}

/// AC10 — une facture externe entre deux factures de Kesh ne prend aucun rang.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_externe_ne_consomme_aucun_numero(pool: MySqlPool) {
    let a = monter(&pool).await;
    assert_eq!(a.numero_de_kesh().await, "F-2020-0001");
    let id = id_de(&a.creee(&a.simple("WEB-1")).await);
    a.validee(id).await;
    assert_eq!(a.numero_de_kesh().await, "F-2020-0002");
}

// ---------------------------------------------------------------------------
// [T1] [T2] Les écarts
// ---------------------------------------------------------------------------

/// AC5, AC6 — les bornes de TVA et de total, par la règle d'arrondi de l'original.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_ecarts_admis_et_refuses(pool: MySqlPool) {
    const VAT: Option<&str> = Some("INVOICE_EXTERNAL_VAT_MISMATCH");
    const TOTAL: Option<&str> = Some("INVOICE_EXTERNAL_TOTAL_MISMATCH");
    let a = monter(&pool).await;
    let trois = json!([
        ligne("10.10", "8.10"),
        ligne("10.10", "8.10"),
        ligne("10.10", "8.10")
    ]);
    let une_taxee = json!([
        ligne("10.00", "8.10"),
        ligne("10.00", "0.00"),
        ligne("10.00", "0.00"),
        ligne("10.00", "0.00")
    ]);
    let douze = Value::Array(vec![ligne("1.05", "8.10"); 12]);
    let cent = json!([ligne("100.00", "8.10")]);
    let zero = json!([ligne("100.00", "0.00")]);
    let fraction = json!([ligne("9.9951", "0.00")]);
    let cas = [
        ("per_line", &trois, "32.76", "2.46", None, false),
        ("per_rate", &trois, "32.76", "2.46", None, true),
        ("per_rate", &trois, "32.79", "2.49", VAT, false),
        ("per_rate", &une_taxee, "40.77", "0.77", VAT, false),
        ("per_rate", &zero, "100.01", "0.01", VAT, false),
        ("per_rate", &douze, "13.68", "1.08", VAT, false),
        ("per_line", &douze, "13.68", "1.08", None, false),
        ("per_rate", &cent, "108.15", "8.10", None, false),
        ("per_rate", &cent, "108.05", "8.10", None, false),
        ("per_rate", &cent, "108.16", "8.10", TOTAL, false),
        ("per_rate", &cent, "108.04", "8.10", TOTAL, false),
        ("per_rate", &fraction, "10.00", "0.00", None, false),
    ];
    for (n, (regle, lignes, total, tva, refus, averti)) in cas.into_iter().enumerate() {
        let mut demande = a.demande(externe(&format!("WEB-{n}"), total, tva), lignes.clone());
        demande["external"]["vatRounding"] = json!(regle);
        let nom = format!("cas {n} : {regle}, {total}, {tva}");
        let Some(code) = refus else {
            let b = a.creee(&demande).await;
            let attendus: &[&str] = if averti {
                &["INVOICE_EXTERNAL_VAT_DIFFERENCE"]
            } else {
                &[]
            };
            assert_eq!(codes(&b), attendus, "{nom}");
            assert_eq!(
                dec_de(&b["footer"]["total"]),
                total.parse::<Decimal>().unwrap().normalize(),
                "{nom}"
            );
            a.validee(id_de(&b)).await;
            continue;
        };
        let b = a.refusee(&demande, 400, code, &nom).await;
        let details = &b["error"]["details"];
        assert_eq!(details["totalInclVat"], total, "{nom}");
        assert_eq!(details["vatTotal"], tva, "{nom}");
        assert!(
            details["computedTotal"].is_string() && details["computedVat"].is_string(),
            "{nom} : {b}"
        );
        assert_eq!(
            message(&b).contains("vatRounding"),
            refus == VAT,
            "{nom} : {b}"
        );
    }
}

/// AC5 — l'avertissement donne les deux montants, à la création et à la validation ;
/// l'écriture porte la TVA de Kesh, l'écart va à l'arrondi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_ecart_de_tva_est_averti_deux_fois(pool: MySqlPool) {
    let a = monter(&pool).await;
    let lignes = Value::Array(vec![ligne("10.10", "8.10"); 3]);
    let b = a
        .creee(&a.demande(externe("WEB-1", "32.76", "2.46"), lignes))
        .await;
    let id = id_de(&b);
    let v = a.validee(id).await;
    for r in [&b, &v] {
        let w = r["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["code"] == "INVOICE_EXTERNAL_VAT_DIFFERENCE")
            .unwrap_or_else(|| panic!("{r}"));
        assert_eq!(
            w["details"],
            json!({ "vatTotal": "2.46", "computedVat": "2.45" })
        );
        assert_eq!(dec_de(&r["external"]["vatDifference"]), dec!(0.01));
        assert_eq!(dec_de(&r["external"]["totalDifference"]), dec!(0.01));
    }
    let comptes = &a.c.seeded.accounts;
    assert_eq!(a.solde(id, comptes["1100"]).await, dec!(32.76));
    assert_eq!(a.solde(id, comptes["2000"]).await, dec!(-2.45));
    assert_eq!(
        a.solde(id, a.compte_d_arrondi().await).await,
        dec!(-0.01),
        "le client doit plus que le calcul : un produit d'arrondi"
    );
}

/// AC6 — sans compte d'arrondi, un écart arrête la validation ; sans écart, elle
/// passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_ecart_demande_le_compte_d_arrondi(pool: MySqlPool) {
    let a = monter_sans_compte_d_arrondi(&pool).await;
    let sans = id_de(&a.creee(&a.simple("WEB-1")).await);
    a.validee(sans).await;
    let fraction = a.demande(
        externe("WEB-2", "10.00", "0.00"),
        json!([ligne("9.9951", "0.00")]),
    );
    let id = id_de(&a.creee(&fraction).await);
    let avant = a.photo().await;
    let (s, b) = a.valider(id).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "ROUNDING_ACCOUNT_NOT_CONFIGURED"),
        "{b}"
    );
    assert!(message(&b).contains("émise ailleurs"), "{b}");
    assert_eq!(a.photo().await, avant);
    designate_rounding_account(&pool, a.cid()).await.unwrap();
    a.validee(id).await;
    assert_eq!(
        a.solde(id, a.compte_d_arrondi().await).await,
        dec!(-0.0049),
        "même une fraction de centime"
    );
}

/// AC6 — après un écart, le débiteur, le reste dû, la liste et l'avoir valent le
/// total de l'original.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_ecart_suit_la_facture_jusqu_a_l_avoir(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = id_de(
        &a.creee(&a.demande(
            externe("WEB-1", "108.13", "8.10"),
            json!([ligne("100.00", "8.10")]),
        ))
        .await,
    );
    let v = a.validee(id).await;
    let total = dec!(108.13);
    assert_eq!(a.solde(id, a.c.seeded.accounts["1100"]).await, total);
    assert_eq!(
        a.solde(id, a.compte_d_arrondi().await).await,
        dec!(-0.03),
        "le signe de l'écart"
    );
    assert_eq!(dec_de(&v["footer"]["total"]), total);
    assert_eq!(dec_de(&v["totalTtc"]), total);
    let f = a.facture(id).await;
    assert_eq!(dec_de(&f["amountDue"]), total, "{f}");
    assert_eq!(dec_de(&a.ligne_de_liste(id).await["totalTtc"]), total);
    let (s, avoir) = a
        .poster(
            "credit-notes",
            &json!({ "invoiceId": id, "date": "2026-02-20" }),
        )
        .await;
    assert_eq!(s, 201, "{avoir}");
    assert_eq!(dec_de(&avoir["footer"]["total"]), total);
}

/// AC8 — l'arrondi à 5 centimes, le montant minimum et la hauteur d'une page de
/// Kesh ne s'appliquent pas à une facture déjà émise.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_reglages_de_la_societe_ne_jouent_pas(pool: MySqlPool) {
    let a = monter(&pool).await;
    let longue = format!("Début{}fin", "\n".repeat(60));
    // Un réglage à la fois : `minimum`, et le code dont Kesh refuse la même facture ;
    // sans code, Kesh la valide, arrondie à 100.00.
    for (numero, minimum, refus, total, lignes) in [
        (
            "WEB-1",
            "NULL",
            None,
            "100.02",
            json!([ligne("100.02", "0.00")]),
        ),
        (
            "WEB-2",
            "500",
            Some("INVOICE_BELOW_MINIMUM"),
            "100.00",
            json!([ligne("100.00", "0.00")]),
        ),
        (
            "WEB-3",
            "NULL",
            Some("INVOICE_LINES_DO_NOT_FIT_PDF"),
            "50.00",
            json!([ligne("50.00", "0.00"), { "lineType": "comment", "description": longue }]),
        ),
    ] {
        a.sql(&format!(
            "UPDATE company_invoice_settings SET minimum_invoice_amount = {minimum}"
        ))
        .await;
        let kesh = a.de_kesh("2026-02-10", lignes.clone()).await;
        let (s, b) = a.valider(kesh).await;
        match refus {
            Some(code) => assert_eq!((s, code_erreur(&b)), (400, code), "montage, {numero} : {b}"),
            None => {
                assert_eq!(s, 200, "montage, {numero} : {b}");
                assert_eq!(
                    dec_de(&b["footer"]["total"]),
                    dec!(100),
                    "montage : arrondi"
                );
            }
        }
        let id = id_de(
            &a.creee(&a.demande(externe(numero, total, "0.00"), lignes))
                .await,
        );
        a.validee(id).await;
        assert_eq!(
            a.solde(id, a.c.seeded.accounts["1100"]).await,
            total.parse::<Decimal>().unwrap().normalize(),
            "{numero}"
        );
    }
}

// ---------------------------------------------------------------------------
// Corriger, dévalider, supprimer
// ---------------------------------------------------------------------------

/// AC7, AC11 — une correction qui écarte le total passe et se voit ; c'est la
/// validation qui la refuse.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_correction_se_juge_a_la_validation(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = id_de(&a.creee(&a.simple("WEB-1")).await);
    let (s, b) = a
        .corriger(id, "2026-02-10", json!([ligne("110.00", "8.10")]))
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["invoiceNumber"], "WEB-1", "external ignoré au PUT");
    for r in [b, a.facture(id).await] {
        assert_eq!(dec_de(&r["external"]["totalInclVat"]), dec!(108.1));
        assert_eq!(dec_de(&r["external"]["totalDifference"]), dec!(-10.81));
        assert_eq!(dec_de(&r["external"]["vatDifference"]), dec!(-0.81));
        assert_eq!(dec_de(&r["footer"]["total"]), dec!(118.91), "sans arrondi");
    }
    let avant = a.photo().await;
    let (s, b) = a.valider(id).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "INVOICE_EXTERNAL_VAT_MISMATCH"),
        "{b}"
    );
    assert_eq!(a.photo().await, avant, "rien ne s'écrit");
    assert_eq!(a.facture(id).await["status"], "draft");
}

/// AC11 — la date d'une externe change d'exercice ; celle d'une facture de Kesh
/// dévalidée, non.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_date_change_d_exercice_pour_l_externe_seule(pool: MySqlPool) {
    let a = monter(&pool).await;
    a.sql("UPDATE fiscal_years SET end_date = '2026-12-31'")
        .await;
    a.sql(&format!(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES ({}, '2027', '2027-01-01', '2027-12-31', 'Open')",
        a.cid()
    ))
    .await;
    let lignes = || json!([ligne("100.00", "8.10")]);
    let kesh = a.de_kesh("2026-02-10", lignes()).await;
    a.validee(kesh).await;
    a.devalidee(kesh).await;
    let (s, b) = a.corriger(kesh, "2027-01-10", lignes()).await;
    assert!((400..500).contains(&s), "facture de Kesh : {s} {b}");

    let id = id_de(&a.creee(&a.simple("WEB-1")).await);
    a.validee(id).await;
    a.devalidee(id).await;
    let (s, b) = a.corriger(id, "2027-01-10", lignes()).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(a.validee(id).await["invoiceNumber"], "WEB-1");
}

/// AC7, AC12 — dévalider garde le numéro, l'original et `external` ; supprimer le
/// brouillon libère le numéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn devalider_garde_supprimer_libere(pool: MySqlPool) {
    let a = monter(&pool).await;
    let demande = a.demande(
        externe("WEB-1", "108.13", "8.10"),
        json!([ligne("100.00", "8.10")]),
    );
    let id = id_de(&a.creee(&demande).await);
    a.joindre(id, ORIGINAL).await;
    let v = a.validee(id).await;
    let ecriture = a.ecriture(id).await;
    a.devalidee(id).await;
    let f = a.facture(id).await;
    assert_eq!(f["status"], "draft");
    assert_eq!(f["invoiceNumber"], "WEB-1");
    assert_eq!(f["external"], v["external"]);
    assert_eq!(dec_de(&f["footer"]["total"]), dec!(108.13));
    assert!(!f["pdfFrozenAt"].is_null(), "l'original reste : {f}");
    a.deja(&demande, id, "dévalidée").await;
    let v = a.validee(id).await;
    assert!(codes(&v).is_empty(), "{v}");
    assert_eq!(a.ecriture(id).await, ecriture);

    let brouillon = id_de(&a.creee(&a.simple("WEB-2")).await);
    a.supprimer(brouillon).await;
    assert_ne!(id_de(&a.creee(&a.simple("WEB-2")).await), brouillon);
}

// ---------------------------------------------------------------------------
// L'écriture, les gels
// ---------------------------------------------------------------------------

/// AC9 — à lignes égales, l'écriture d'une externe est celle de Kesh : non
/// assujettie (2025), effective (2026), TDFN (2027), contre-prestations reçues
/// (2028).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_meme_ecriture_que_kesh(pool: MySqlPool) {
    let a = monter(&pool).await;
    let cid = a.cid();
    disable_rounding_to_5_centimes(&pool, cid).await.unwrap();
    a.sql(&format!(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = {}",
        a.c.tva_due
    ))
    .await;
    compte(&pool, cid, "2202", "Liability", "VatPayableDeferred").await;
    inscrire(
        &pool,
        cid,
        d(2026, 1, 1),
        &[
            effective_trimestrielle(2026),
            tdfn::tdfn_semestrielle(2027),
            (
                2028,
                VatMethod::Effective,
                VatPeriodicity::Quarterly,
                VatConsideration::Received,
            ),
        ],
    )
    .await;
    let normal = code(&pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await;
    let activite = tdfn::activite(&a.c, "12345", "Activité fictive").await;
    let code_tdfn = tdfn::code_d_activite(&a.c, "ACT", activite).await;
    tdfn::taux_net(&a.c, activite, 2027, "net_tax_rate", "6.20").await;

    for (annee, code_tva, lignes_attendues) in [
        (2025, None, 3),
        (2026, Some(normal), 3),
        (2027, Some(code_tdfn), 2),
        (2028, Some(normal), 3),
    ] {
        let mut l = [ligne("80.00", "8.10"), ligne("20.00", "8.10")];
        for l in &mut l {
            if let Some(code) = code_tva {
                l["vatCodeId"] = json!(code);
            }
        }
        let date = format!("{annee}-02-10");
        let kesh = a.de_kesh(&date, json!(l)).await;
        a.validee(kesh).await;
        let mut demande = a.simple(&format!("WEB-{annee}"));
        demande["date"] = json!(date);
        demande["lines"] = json!(l);
        let id = id_de(&a.creee(&demande).await);
        a.validee(id).await;
        let attendue = a.ecriture(kesh).await;
        assert_eq!(attendue.len(), lignes_attendues, "{annee} : {attendue:?}");
        assert_eq!(
            attendue.iter().any(|x| x.3.is_some()),
            code_tva.is_some(),
            "montage {annee} : l'écriture est codée si l'année l'est"
        );
        assert_eq!(a.ecriture(id).await, attendue, "{annee}");
    }
}

/// AC8 — l'exercice clos et la période de TVA déposée refusent une externe comme
/// une facture de Kesh.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_gels_refusent_comme_pour_kesh(pool: MySqlPool) {
    let docs = tempfile::tempdir().unwrap();
    let c = setup_sur(&pool, etat(&pool, docs.path())).await;
    let m = decompte_tva::monter_sur(&pool, c).await;
    let normal = m.normal;
    let client = client(&pool, m.c.seeded.company_id, "Client fictif SA").await;
    let a = App {
        c: m.c,
        docs,
        client,
    };
    designate_rounding_account(&pool, a.cid()).await.unwrap();
    a.sql(&format!(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = {}",
        a.c.tva_due
    ))
    .await;
    let mut l = ligne("100.00", "8.10");
    l["vatCodeId"] = json!(normal);
    let kesh = a.de_kesh("2025-02-10", json!([l])).await;
    let mut demande = a.simple("WEB-1");
    demande["date"] = json!("2025-02-10");
    demande["lines"] = json!([l]);
    let id = id_de(&a.creee(&demande).await);

    let comparer = async |cas: &str| {
        let (s_kesh, b_kesh) = a.valider(kesh).await;
        assert!((400..500).contains(&s_kesh), "{cas} : {s_kesh} {b_kesh}");
        let (s, b) = a.valider(id).await;
        assert_eq!(
            (s, code_erreur(&b)),
            (s_kesh, code_erreur(&b_kesh)),
            "{cas} : {b}"
        );
        assert!(!code_erreur(&b).contains("EXTERNAL"), "{cas} : {b}");
        code_erreur(&b).to_string()
    };
    a.sql("UPDATE fiscal_years SET status = 'Closed'").await;
    let clos = comparer("exercice clos").await;
    a.sql("UPDATE fiscal_years SET status = 'Open'").await;
    decompte_tva::deposer_initial(&a.c, 1).await;
    let depose = comparer("période déposée").await;
    assert_ne!(clos, depose, "deux gels distincts");
}

// ---------------------------------------------------------------------------
// La liste, les droits, la forme, la base
// ---------------------------------------------------------------------------

/// AC2 — `createdAsExternal` dit la création, non l'origine du PDF.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_liste_marque_l_externe(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = id_de(&a.creee(&a.simple("WEB-1")).await);
    let kesh = a
        .de_kesh("2026-02-10", json!([ligne("100.00", "8.10")]))
        .await;
    a.validee(kesh).await;
    let (s, b) = a.joindre(kesh, ORIGINAL).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(a.facture(kesh).await["pdfOrigin"], "external", "montage");
    assert_eq!(a.ligne_de_liste(id).await["createdAsExternal"], json!(true));
    assert!(
        a.ligne_de_liste(kesh)
            .await
            .get("createdAsExternal")
            .is_none()
    );
    assert!(a.facture(kesh).await.get("external").is_none());
}

/// AC13 — Comptable : oui ; Consultation et clé `read` : `403`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_droits(pool: MySqlPool) {
    let a = monter(&pool).await;
    let cid = a.cid();
    let creer = async |nom: &str, role: Role| {
        let texte = role.as_str().to_string();
        let u = users::create(
            &pool,
            NewUser {
                username: nom.into(),
                password_hash: "$argon2id$v=19$m=19456,t=2,p=1$fake$fake".into(),
                role,
                active: true,
                company_id: cid,
                email: None,
            },
        )
        .await
        .unwrap();
        forge_jwt(u.id, &texte, cid)
    };
    let consultation = creer("lecteur", Role::Consultation).await;
    let comptable = creer("comptable", Role::Comptable).await;
    let (_, lecture) =
        create_key_via_http(&a.c.client, &a.c.base_url, &a.c.admin, "lecture", "read").await;
    let demande = a.simple("WEB-1");
    for (qui, jeton, statut) in [
        ("consultation", &consultation, 403),
        ("clé read", &lecture, 403),
        ("comptable", &comptable, 201),
    ] {
        let (s, b) = a
            .requete(jeton, Method::POST, "invoices", Some(&demande))
            .await;
        assert_eq!(s, statut, "{qui} : {b}");
    }
}

/// AC13 — un champ d'`external` hors de sa règle : `400`, rien n'est créé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_forme_d_external(pool: MySqlPool) {
    let a = monter(&pool).await;
    let sans = |cle: &str| {
        let mut e = externe("WEB-1", "108.10", "8.10");
        e.as_object_mut().unwrap().remove(cle).unwrap();
        e
    };
    let avec = |cle: &str, v: Value| {
        let mut e = externe("WEB-1", "108.10", "8.10");
        e[cle] = v;
        e
    };
    for (cas, e) in [
        ("pas un objet", json!("WEB-1")),
        ("sans numéro", sans("number")),
        ("sans total", sans("totalInclVat")),
        ("sans TVA", sans("vatTotal")),
        ("numéro vide", avec("number", json!("  "))),
        ("numéro trop long", avec("number", json!("x".repeat(65)))),
        (
            "caractère de contrôle",
            avec("number", json!("WEB\u{0007}1")),
        ),
        (
            "caractère invisible",
            avec("number", json!("F-2020-0001\u{200B}")),
        ),
        (
            "chiffres en pleine chasse",
            avec("number", json!("F-2020-０００１")),
        ),
        (
            "signe refusé par la QR-facture",
            avec("number", json!("2026\u{2013}014")),
        ),
        ("total négatif", externe("WEB-1", "-1.00", "0.00")),
        ("TVA négative", externe("WEB-1", "108.10", "-0.01")),
        ("total sous le centime", externe("WEB-1", "108.101", "8.10")),
        ("TVA sous le centime", externe("WEB-1", "108.10", "8.101")),
        ("TVA au-delà du total", externe("WEB-1", "8.00", "8.10")),
        (
            "total trop grand",
            externe("WEB-1", "9999999999999999.00", "8.10"),
        ),
        (
            "référence trop longue",
            avec("paymentReference", json!("é".repeat(141))),
        ),
        (
            "référence, caractère de contrôle",
            avec("paymentReference", json!("RF18\n5390")),
        ),
        (
            "référence, caractère invisible",
            avec("paymentReference", json!("RF18\u{200B}5390")),
        ),
        (
            "règle d'arrondi inconnue",
            avec("vatRounding", json!("per_invoice")),
        ),
        ("champ inconnu", avec("paymentRef", json!("REF"))),
    ] {
        let mut demande = a.simple("WEB-1");
        demande["external"] = e;
        // L'écran montre le refus sous le champ du numéro : il a son code.
        let numero_en_cause = ["numéro", "signe", "caractère", "chiffres"]
            .iter()
            .any(|debut| cas.starts_with(debut));
        let code = if numero_en_cause {
            "INVOICE_EXTERNAL_NUMBER_INVALID"
        } else {
            "VALIDATION_ERROR"
        };
        a.refusee(&demande, 400, code, cas).await;
    }
    // Un numéro trop long : la phrase dit la borne.
    let b = a
        .refusee(
            &a.simple(&format!("RE-20260211007-{}", "x".repeat(50))),
            400,
            "INVOICE_EXTERNAL_NUMBER_INVALID",
            "65 caractères",
        )
        .await;
    assert!(message(&b).contains("1 à 64 caractères"), "{b}");
    // Un signe que la QR-facture refuse : la phrase le nomme et dit quoi écrire.
    let b = a
        .refusee(
            &a.simple("2026\u{2013}014"),
            400,
            "INVOICE_EXTERNAL_NUMBER_INVALID",
            "demi-cadratin",
        )
        .await;
    assert!(
        message(&b).contains("« \u{2013} » (U+2013)") && message(&b).contains("trait d’union"),
        "{b}"
    );
    // Des formes d'autres outils, gardées telles quelles.
    for numero in [
        "RE-20260211007",
        "RE-20260211007-Exemple-Épicéa-Chaise",
        "RE-20250304002-Muster-Söhne-Lampe",
        "3614208",
        "K7305914628840153",
    ] {
        assert_eq!(
            a.creee(&a.simple(numero)).await["invoiceNumber"],
            json!(numero)
        );
    }
    let numero = "é".repeat(64);
    let reference = "é".repeat(140);
    let mut demande = a.simple(&numero);
    // Gardée comme elle est comparée : rognée.
    demande["external"]["paymentReference"] = json!(format!(" {reference} "));
    let b = a.creee(&demande).await;
    assert_eq!(b["invoiceNumber"], json!(numero));
    assert_eq!(b["external"]["paymentReference"], json!(reference));
    // `null` vaut l'absence : une facture de Kesh.
    let mut demande = a.simple("WEB-2");
    demande["external"] = Value::Null;
    let b = a.creee(&demande).await;
    assert!(b["invoiceNumber"].is_null() && b.get("external").is_none());
}

/// Le `CHECK` de la migration refuse un état partiel.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_base_refuse_un_original_partiel(pool: MySqlPool) {
    let a = monter(&pool).await;
    let id = id_de(&a.creee(&a.simple("WEB-1")).await);
    let kesh = a
        .de_kesh("2026-02-10", json!([ligne("100.00", "8.10")]))
        .await;
    for (id, champ) in [
        (id, "external_request_sha256 = NULL"),
        (id, "external_total = NULL"),
        (id, "external_vat_total = NULL"),
        (id, "invoice_number = NULL"),
        (id, "pdf_origin = 'kesh'"),
        (kesh, "external_payment_reference = 'REF'"),
        (kesh, "external_total = 1"),
        (
            kesh,
            "external_request_sha256 = REPEAT('a', 64), external_total = 1, external_vat_total = 0",
        ),
    ] {
        let e = sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "UPDATE invoices SET {champ} WHERE id = {id}"
        )))
        .execute(&pool)
        .await
        .expect_err(champ);
        assert!(
            e.to_string().contains("chk_invoices_external"),
            "{champ} : {e}"
        );
    }
}
