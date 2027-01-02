//! Story 80-5b (#223) — le PDF réuni des loyers d'un mois, à travers la frontière HTTP :
//! le sommaire (`GET /api/v1/leases/invoices/pdf/contents`), qui nomme ce qui manque, et le
//! fichier (`GET /api/v1/leases/invoices/pdf`).
//!
//! L'enjeu : une facture absente sans être dite n'est pas payée ; présente deux fois, elle
//! l'est deux fois. Chaque test lit donc les numéros **dans le fichier rendu**.
//!
//! L'horloge est arrêtée au 24 décembre 2026.

mod common;

use std::path::{Path, PathBuf};

use common::loyers::*;
use common::tva::{code_erreur, d, envoyer, get, get_avec};
use kesh_qrbill::empreinte::{operations_par_page, textes_par_page};
use reqwest::Method;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::MySqlPool;
use tempfile::TempDir;

const SOMMAIRE: &str = "/api/v1/leases/invoices/pdf/contents";
const FICHIER: &str = "/api/v1/leases/invoices/pdf";
const DECEMBRE: &str = "2026-12";
const QR_IBAN: &str = "CH4431999123000889012";

/// Le montage, avec un compte bancaire et un dossier de documents propre au test.
async fn montage(pool: &MySqlPool) -> (M, TempDir) {
    let dossier = tempfile::tempdir().unwrap();
    let m = monter_avec_documents(pool, dossier.path()).await;
    compte_bancaire(&m, Some(QR_IBAN)).await;
    (m, dossier)
}

/// Un bail mensuel de `contact` dès décembre 2026, sa facture de décembre validée :
/// `(bail, facture)`.
async fn loyer_valide(m: &M, contact: i64, objet: &str) -> (i64, i64) {
    let bail = bail_de(m, contact, objet, champs(m, d(2026, 12, 1)))
        .await
        .lease
        .id;
    let facture = facture_preparee(m, DECEMBRE, bail).await;
    valider_seule(m, facture).await;
    (bail, facture)
}

/// Un autre locataire, à l'adresse complète, et sa facture de décembre validée.
async fn autre_locataire(m: &M, nom: &str) -> (i64, i64, i64) {
    let contact = locataire(&m.c.pool, m.c.seeded.company_id, nom).await;
    let (bail, facture) = loyer_valide(m, contact, &format!("Objet de {nom}")).await;
    (contact, bail, facture)
}

async fn ordre_permanent(m: &M, bail: i64) {
    sql(
        &m.c.pool,
        &format!("UPDATE leases SET standing_order = TRUE WHERE id = {bail}"),
    )
    .await;
}

async fn sommaire(m: &M, mois: &str) -> Value {
    let (st, b) = get(&m.c, &format!("{SOMMAIRE}?month={mois}")).await;
    assert_eq!(st, 200, "{b}");
    b
}

struct Fichier {
    nom: String,
    octets: Vec<u8>,
}

async fn fichier(m: &M, mois: &str) -> Fichier {
    let r =
        m.c.client
            .get(format!("{}{FICHIER}?month={mois}", m.c.base_url))
            .bearer_auth(&m.c.admin)
            .send()
            .await
            .unwrap();
    let entete = |nom: &str| {
        let valeur = r.headers().get(nom).map(|v| v.to_str().unwrap());
        valeur.unwrap_or_default().to_string()
    };
    let (statut, genre, nom) = (
        r.status().as_u16(),
        entete("content-type"),
        entete("content-disposition"),
    );
    let octets = r.bytes().await.unwrap().to_vec();
    assert_eq!(statut, 200, "{}", String::from_utf8_lossy(&octets));
    assert_eq!(genre, "application/pdf");
    Fichier { nom, octets }
}

/// Le refus de la route du fichier : `(statut, code)`.
async fn fichier_refuse(m: &M, mois: &str) -> (u16, String) {
    let (st, b) = get(&m.c, &format!("{FICHIER}?month={mois}")).await;
    (st, code_erreur(&b).to_string())
}

async fn numero(m: &M, facture: i64) -> String {
    sqlx::query_scalar("SELECT invoice_number FROM invoices WHERE id = ?")
        .bind(facture)
        .fetch_one(&m.c.pool)
        .await
        .unwrap()
}

/// Le numéro de la facture de chaque page : aucune page blanche n'est admise.
async fn numeros_du_fichier(m: &M, octets: &[u8]) -> Vec<String> {
    pages_du_fichier(m, octets)
        .await
        .into_iter()
        .map(|page| page.expect("page sans texte"))
        .collect()
}

/// Le numéro de la facture de chaque page, lu dans son texte, parmi **tous** ceux de la
/// base : une facture en trop ou en double se voit. `None` pour une page sans texte.
async fn pages_du_fichier(m: &M, octets: &[u8]) -> Vec<Option<String>> {
    let connus: Vec<String> =
        sqlx::query_scalar("SELECT invoice_number FROM invoices WHERE invoice_number IS NOT NULL")
            .fetch_all(&m.c.pool)
            .await
            .unwrap();
    textes_par_page(octets)
        .into_iter()
        .map(|page| {
            if page.is_empty() {
                return None;
            }
            let lus: Vec<&String> = connus
                .iter()
                .filter(|n| page.iter().any(|(_, _, t)| t.contains(n.as_str())))
                .collect();
            assert_eq!(lus.len(), 1, "numéros d'une page : {lus:?}");
            Some(lus[0].clone())
        })
        .collect()
}

async fn numeros(m: &M, factures: &[i64]) -> Vec<String> {
    let mut lus = Vec::new();
    for f in factures {
        lus.push(numero(m, *f).await);
    }
    lus
}

/// Les identifiants des imprimables du sommaire, dans son ordre.
fn imprimables(s: &Value) -> Vec<i64> {
    ids(&s["printable"])
}

fn ids(liste: &Value) -> Vec<i64> {
    liste
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["invoiceId"].as_i64().unwrap())
        .collect()
}

/// L'absente `facture` du sommaire : sa raison, son code, son message.
fn absente(s: &Value, facture: i64) -> (String, String, String) {
    let a = s["absent"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["invoiceId"] == json!(facture))
        .unwrap_or_else(|| panic!("facture {facture} : {s}"));
    let texte = |cle: &str| a[cle].as_str().unwrap_or_default().to_string();
    (texte("reason"), texte("errorCode"), texte("message"))
}

/// Exige un sommaire et un fichier faits des seules `factures`, dans cet ordre.
async fn exiger(m: &M, mois: &str, factures: &[i64]) -> (Value, Fichier) {
    let s = sommaire(m, mois).await;
    assert_eq!(imprimables(&s), factures, "{s}");
    let f = fichier(m, mois).await;
    assert_eq!(
        numeros_du_fichier(m, &f.octets).await,
        numeros(m, factures).await
    );
    (s, f)
}

/// Exige un mois sans aucune facture à imprimer ni absente.
async fn exiger_vide(m: &M, mois: &str) {
    assert_eq!(
        sommaire(m, mois).await,
        json!({ "month": mois, "complete": true, "printable": [], "absent": [] })
    );
    assert_eq!(
        fichier_refuse(m, mois).await,
        (409, "LEASE_BATCH_PDF_EMPTY".into())
    );
}

/// `(chemin, empreinte)` du PDF figé ; `None` s'il ne l'est pas.
async fn fige(m: &M, facture: i64) -> Option<(String, String)> {
    let lu: (Option<String>, Option<String>) =
        sqlx::query_as("SELECT pdf_storage_path, pdf_sha256 FROM invoices WHERE id = ?")
            .bind(facture)
            .fetch_one(&m.c.pool)
            .await
            .unwrap();
    lu.0.zip(lu.1)
}

async fn chemin_fige(m: &M, dossier: &Path, facture: i64) -> PathBuf {
    dossier.join(fige(m, facture).await.expect("figée").0)
}

async fn pdf_seul(m: &M, facture: i64) -> Vec<u8> {
    let r =
        m.c.client
            .get(format!("{}/api/v1/invoices/{facture}/pdf", m.c.base_url))
            .bearer_auth(&m.c.admin)
            .send()
            .await
            .unwrap();
    assert_eq!(r.status(), 200);
    r.bytes().await.unwrap().to_vec()
}

// ---------------------------------------------------------------------------
// Ce qui y est
// ---------------------------------------------------------------------------

/// Les validées du mois, par identifiant de facture croissant, même quand l'ordre des baux
/// en diffère ; chaque page est celle du PDF de la facture seule.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn pdf_du_mois_assemble_les_validees(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    // Le premier bail, archivé le temps de préparer le second, a la seconde facture.
    let premier = bail(&m, "Appartement 1", champs(&m, d(2026, 12, 1))).await;
    sql(&pool, "UPDATE leases SET active = FALSE").await;
    let (_, _, a) = autre_locataire(&m, "Léa Modèle").await;
    sql(&pool, "UPDATE leases SET active = TRUE").await;
    let b = facture_preparee(&m, DECEMBRE, premier).await;
    valider_seule(&m, b).await;
    assert!(a < b);

    let s = sommaire(&m, DECEMBRE).await;
    assert_eq!(
        s,
        json!({
            "month": DECEMBRE, "complete": true,
            "printable": [
                { "invoiceId": a, "invoiceNumber": numero(&m, a).await },
                { "invoiceId": b, "invoiceNumber": numero(&m, b).await },
            ],
            "absent": [],
        })
    );
    let (_, f) = exiger(&m, DECEMBRE, &[a, b]).await;
    assert_eq!(f.nom, "inline; filename=\"loyers-2026-12.pdf\"");
    let dessin = |octets: &[u8]| format!("{:?}", operations_par_page(octets));
    let (seule_a, seule_b) = (pdf_seul(&m, a).await, pdf_seul(&m, b).await);
    let separes: Vec<String> = [&seule_a, &seule_b].map(|o| dessin(o)).into();
    let reunis: Vec<String> = operations_par_page(&f.octets)
        .into_iter()
        .map(|page| format!("{:?}", [page]))
        .collect();
    assert_eq!(reunis, separes);
}

/// M8 (D9) — janvier à mars : la facture n'est qu'au mois où sa période commence, même si
/// le bail change ensuite de périodicité.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trimestre_imprime_une_seule_fois(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let id = bail(&m, "Appartement 1", trimestre(&m)).await;
    let f = facture_preparee(&m, "2026-01", id).await;
    valider_seule(&m, f).await;
    for periodicite in [3, 1] {
        sql(
            &pool,
            &format!("UPDATE leases SET billing_months = {periodicite}"),
        )
        .await;
        exiger(&m, "2026-01", &[f]).await;
        exiger_vide(&m, "2026-02").await;
        exiger_vide(&m, "2026-03").await;
    }
}

/// Un bail archivé, ou dont la fin est passée depuis, a encore sa facture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_archive_ou_termine_present(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (archive, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    let (termine, b) = loyer_valide(&m, m.contact, "Appartement 2").await;
    archiver(&m, archive).await;
    sql(
        &pool,
        &format!(
            "UPDATE leases SET start_date = '2026-01-01', end_date = '2026-06-30' WHERE id = {termine}"
        ),
    )
    .await;
    exiger(&m, DECEMBRE, &[a, b]).await;
}

/// Un brouillon n'est pas émis ; une annulée ne se paie pas, son PDF fût-il déjà émis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn brouillon_et_annulee_absents(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (_, validee) = loyer_valide(&m, m.contact, "Appartement 1").await;
    let (_, annulee) = loyer_valide(&m, m.contact, "Appartement 2").await;
    let (_, emise) = loyer_valide(&m, m.contact, "Appartement 3").await;
    pdf_seul(&m, emise).await;
    for f in [annulee, emise] {
        annuler_par_avoir(&m, f, "2026-12-01").await;
    }
    let brouillon = bail(&m, "Appartement 4", champs(&m, d(2026, 12, 1))).await;
    facture_preparee(&m, DECEMBRE, brouillon).await;
    let (s, _) = exiger(&m, DECEMBRE, &[validee]).await;
    assert_eq!((&s["complete"], &s["absent"]), (&json!(true), &json!([])));
}

// ---------------------------------------------------------------------------
// Ce qui n'y est pas
// ---------------------------------------------------------------------------

/// M1 — le locataire par ordre permanent ne reçoit pas de bulletin ; sa facture n'est ni
/// rendue ni figée, et le lot reste complet.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ordre_permanent_absent(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (permanent, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    let (_, b) = loyer_valide(&m, m.contact, "Appartement 2").await;
    ordre_permanent(&m, permanent).await;
    let (s, f) = exiger(&m, DECEMBRE, &[b]).await;
    assert_eq!(s["complete"], true);
    assert_eq!(
        s["absent"],
        json!([{
            "invoiceId": a, "invoiceNumber": numero(&m, a).await, "leaseId": permanent,
            "reason": "standingOrder", "errorCode": null, "message": null,
        }])
    );
    assert_eq!(f.nom, "inline; filename=\"loyers-2026-12.pdf\"");
    assert_eq!(fige(&m, a).await, None);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn adresse_incomplete_absente(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (bail, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    let (_, _, b) = autre_locataire(&m, "Léa Modèle").await;
    ville(&m, "").await;
    let (s, _) = exiger(&m, DECEMBRE, &[b]).await;
    assert_eq!(s["complete"], false);
    let (raison, code, message) = absente(&s, a);
    assert_eq!(
        (raison.as_str(), code.as_str()),
        ("notPrintable", "INVOICE_NOT_PDF_READY")
    );
    assert!(!message.is_empty());
    assert_eq!(s["absent"][0]["leaseId"], json!(bail));
    assert_eq!(s["absent"][0]["invoiceNumber"], json!(numero(&m, a).await));
    // L'adresse complétée, elle s'imprime.
    ville(&m, "Wil").await;
    let (s, _) = exiger(&m, DECEMBRE, &[a, b]).await;
    assert_eq!(s["complete"], true);
}

/// M2 — le PDF émis s'imprime tel quel, quelle que soit l'adresse d'aujourd'hui.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn adresse_effacee_apres_emission_presente(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (_, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    pdf_seul(&m, a).await;
    ville(&m, "").await;
    let (s, _) = exiger(&m, DECEMBRE, &[a]).await;
    assert_eq!((&s["complete"], &s["absent"]), (&json!(true), &json!([])));
}

/// M6 — un caractère que la QR-facture refuse n'écarte que sa facture, avec le message que
/// rend la route de la facture seule.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_non_imprimable_ecartee_et_nommee(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (_, _, a) = autre_locataire(&m, "Léa Modèle").await;
    let (malade, _, b) = autre_locataire(&m, "Noé Fictif").await;
    let (_, _, c) = autre_locataire(&m, "Zoé Témoin").await;
    sql(
        &pool,
        &format!("UPDATE contacts SET name = 'Noé 漢' WHERE id = {malade}"),
    )
    .await;
    let (s, _) = exiger(&m, DECEMBRE, &[a, c]).await;
    assert_eq!(s["complete"], false);
    assert_eq!(ids(&s["absent"]), [b]);
    let (st, seule) = get(&m.c, &format!("/api/v1/invoices/{b}/pdf")).await;
    assert_eq!(st, 400);
    assert_eq!(
        absente(&s, b),
        (
            "notPrintable".into(),
            code_erreur(&seule).into(),
            seule["error"]["message"].as_str().unwrap().into()
        )
    );
}

/// M7 — un PDF émis perdu ou altéré n'est ni refait ni servi ; la route de la facture seule
/// garde ses réponses.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fichier_fige_perdu_ou_altere_ecarte(pool: MySqlPool) {
    let (m, dossier) = montage(&pool).await;
    let mut factures = Vec::new();
    for objet in ["Appartement 1", "Appartement 2", "Appartement 3"] {
        factures.push(loyer_valide(&m, m.contact, objet).await.1);
    }
    let [perdue, alteree, bonne] = factures[..] else {
        unreachable!()
    };
    exiger(&m, DECEMBRE, &factures).await;
    let avant = fige(&m, perdue).await;
    std::fs::remove_file(chemin_fige(&m, dossier.path(), perdue).await).unwrap();
    std::fs::write(
        chemin_fige(&m, dossier.path(), alteree).await,
        b"%PDF-1.7 x",
    )
    .unwrap();
    let (s, _) = exiger(&m, DECEMBRE, &[bonne]).await;
    assert_eq!(s["complete"], false);
    for (f, code, statut_seule, code_seule) in [
        (perdue, "INVOICE_PDF_GONE", 410, "INVOICE_PDF_GONE"),
        (alteree, "INVOICE_PDF_INTEGRITY", 500, "INTERNAL_ERROR"),
    ] {
        let (raison, lu, message) = absente(&s, f);
        assert_eq!((raison.as_str(), lu.as_str()), ("notPrintable", code));
        assert!(!message.is_empty());
        let (st, b) = get(&m.c, &format!("/api/v1/invoices/{f}/pdf")).await;
        assert_eq!((st, code_erreur(&b)), (statut_seule, code_seule), "{b}");
    }
    assert_eq!(fige(&m, perdue).await, avant);
}

/// Joint `octets` à la `facture` comme PDF d'origine, à la place du sien.
async fn joindre(m: &M, facture: i64, octets: Vec<u8>) {
    let piece = reqwest::multipart::Part::bytes(octets)
        .file_name("facture.pdf")
        .mime_str("application/pdf")
        .unwrap();
    let r =
        m.c.client
            .put(format!(
                "{}/api/v1/invoices/{facture}/original-pdf?replace=true",
                m.c.base_url
            ))
            .bearer_auth(&m.c.admin)
            .multipart(reqwest::multipart::Form::new().part("file", piece))
            .send()
            .await
            .unwrap();
    assert_eq!(r.status().as_u16(), 200, "{}", r.text().await.unwrap());
}

/// Le PDF d'un autre outil, joint à un loyer validé, n'entre jamais au fichier : Kesh
/// l'écarte **sans l'analyser**, et le nomme. Un fichier fait pour épuiser le lecteur de PDF
/// (RUSTSEC-2026-0187) n'arrête donc pas le serveur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn original_joint_jamais_reuni(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let bonne = loyer_valide(&m, m.contact, "Appartement 1").await.1;
    let jointe = loyer_valide(&m, m.contact, "Appartement 2").await.1;
    for octets in [
        original("ORIGINAL LISIBLE"),
        b"%PDF-1.7\nillisible\n%%EOF\n".to_vec(),
        pdf_piege(),
    ] {
        joindre(&m, jointe, octets.clone()).await;
        let (s, f) = exiger(&m, DECEMBRE, &[bonne]).await;
        assert_eq!(s["complete"], false);
        let (raison, code, message) = absente(&s, jointe);
        assert_eq!(
            (raison.as_str(), code.as_str()),
            ("notPrintable", "LEASE_BATCH_PDF_EXTERNAL_ORIGINAL")
        );
        assert!(message.contains("autre outil"), "{message}");
        assert!(f.nom.contains("incomplet"), "{}", f.nom);
        let f = fichier_recto_verso(&m, DECEMBRE).await;
        let attendu = [Some(numero(&m, bonne).await)];
        assert_eq!(pages_du_fichier(&m, &f.octets).await, attendu);
        // Il se télécharge toujours depuis sa facture, tel quel.
        assert_eq!(pdf_seul(&m, jointe).await, octets);
    }
}

/// Un original **perdu** ou **altéré** garde sa propre cause : « imprimez-le depuis la fiche »
/// enverrait vers un PDF qui n'est plus là.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn original_joint_perdu_ou_altere_garde_sa_cause(pool: MySqlPool) {
    let (m, dossier) = montage(&pool).await;
    let bonne = loyer_valide(&m, m.contact, "Appartement 1").await.1;
    let jointe = loyer_valide(&m, m.contact, "Appartement 2").await.1;
    joindre(&m, jointe, original("ORIGINAL")).await;
    let chemin = chemin_fige(&m, dossier.path(), jointe).await;
    std::fs::write(&chemin, b"%PDF-1.7 x").unwrap();
    let (s, _) = exiger(&m, DECEMBRE, &[bonne]).await;
    assert_eq!(absente(&s, jointe).1, "INVOICE_PDF_INTEGRITY");
    std::fs::remove_file(&chemin).unwrap();
    let (s, _) = exiger(&m, DECEMBRE, &[bonne]).await;
    assert_eq!(absente(&s, jointe).1, "INVOICE_PDF_GONE");
}

/// Un PDF bien formé, à ceci près qu'un objet imbrique 200 000 tableaux.
fn pdf_piege() -> Vec<u8> {
    let imbrique = ["[".repeat(200_000), "]".repeat(200_000)].concat();
    let corps = [
        "<</Type/Catalog/Pages 2 0 R>>",
        "<</Type/Pages/Kids[3 0 R]/Count 1>>",
        "<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/X 4 0 R>>",
        imbrique.as_str(),
    ];
    let mut pdf = String::from("%PDF-1.5\n");
    let mut table = String::from("xref\n0 5\n0000000000 65535 f \n");
    for (i, objet) in corps.iter().enumerate() {
        table += &format!("{:010} 00000 n \n", pdf.len());
        pdf += &format!("{} 0 obj\n{objet}\nendobj\n", i + 1);
    }
    let debut = pdf.len();
    pdf += &format!("{table}trailer\n<</Size 5/Root 1 0 R>>\nstartxref\n{debut}\n%%EOF\n");
    pdf.into_bytes()
}

/// Le PDF d'un autre outil : une page A4 qui ne porte que `texte`.
fn original(texte: &str) -> Vec<u8> {
    use printpdf::lopdf::{Document, Object, Stream, dictionary};
    let mut d = Document::with_version("1.7");
    let pages = d.new_object_id();
    let police = d.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
    });
    let contenu = format!("BT /F1 12 Tf 50 700 Td ({texte}) Tj ET");
    let contenu = d.add_object(Stream::new(dictionary! {}, contenu.into_bytes()));
    let page = d.add_object(dictionary! {
        "Type" => "Page", "Parent" => pages, "Contents" => contenu,
        "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        "Resources" => dictionary! { "Font" => dictionary! { "F1" => police } },
    });
    let arbre = dictionary! {
        "Type" => "Pages", "Kids" => vec![Object::Reference(page)], "Count" => 1,
    };
    d.objects.insert(pages, Object::Dictionary(arbre));
    let catalogue = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
    d.trailer.set("Root", catalogue);
    let mut octets = Vec::new();
    d.save_to(&mut octets).unwrap();
    octets
}

/// Un original joint à un loyer, puis **détaché** par une correction du prix : Kesh ne rend
/// rien à sa place. Le loyer manque au PDF du mois, et sa cause le dit : d'abord « à imprimer
/// depuis sa fiche », puis « sans original » jusqu'à ce qu'on joigne le bon (manuel, R1921).
///
/// À la main : l'original dit 1500.00 ; corrigé à 1600, le loyer validé dit 1600.00. Le
/// voisin, rendu par Kesh, reste au fichier à chaque étape.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn original_detache_absent_puis_remplace(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let voisin = loyer_valide(&m, m.contact, "Appartement 1").await.1;
    let corrige = loyer_valide(&m, m.contact, "Appartement 2").await.1;
    // L'original d'un autre outil : une page qui porte un texte à elle.
    let ancien = original("ANCIEN ORIGINAL 1500.00");
    joindre(&m, corrige, ancien.clone()).await;
    let cause = |s: &Value| absente(s, corrige).1;
    let (s, _) = exiger(&m, DECEMBRE, &[voisin]).await;
    assert_eq!(cause(&s), "LEASE_BATCH_PDF_EXTERNAL_ORIGINAL");

    let chemin = format!("/api/v1/invoices/{corrige}");
    let (_, lue) = get(&m.c, &chemin).await;
    let (st, brouillon) = envoyer(
        &m.c,
        Method::POST,
        &format!("{chemin}/unvalidate"),
        json!({ "version": lue["version"] }),
    )
    .await;
    assert_eq!(st, 200, "{brouillon}");
    let mut corps = corps_put(&get(&m.c, &chemin).await.1);
    corps["lines"][0]["unitPrice"] = json!("1600.00");
    let (st, b) = envoyer(&m.c, Method::PUT, &chemin, corps).await;
    assert_eq!(st, 200, "{b}");
    assert_eq!(fige(&m, corrige).await, None, "détaché");
    valider_seule(&m, corrige).await;

    let (s, f) = exiger(&m, DECEMBRE, &[voisin]).await;
    assert_eq!(s["complete"], false);
    assert_eq!(cause(&s), "INVOICE_ORIGINAL_PDF_MISSING");
    assert!(f.nom.contains("incomplet"), "{}", f.nom);

    let bon = original("BON ORIGINAL 1600.00");
    joindre(&m, corrige, bon.clone()).await;
    let (s, _) = exiger(&m, DECEMBRE, &[voisin]).await;
    assert_eq!(cause(&s), "LEASE_BATCH_PDF_EXTERNAL_ORIGINAL");
    assert_eq!(pdf_seul(&m, corrige).await, bon);
}

/// Un mois où tout se mêle : les numéros lus dans le fichier sont ceux de `printable`, et
/// toute validée du mois est dans l'une des deux listes, une seule fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sommaire_et_fichier_concordent(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (_, _, a) = autre_locataire(&m, "Léa Modèle").await;
    let (permanent, b) = loyer_valide(&m, m.contact, "Appartement 1").await;
    let (_, c) = loyer_valide(&m, m.contact, "Appartement 2").await;
    let (_, _, e) = autre_locataire(&m, "Zoé Témoin").await;
    ordre_permanent(&m, permanent).await;
    ville(&m, "").await;
    let (s, _) = exiger(&m, DECEMBRE, &[a, e]).await;
    assert_eq!(ids(&s["absent"]), [b, c]);
    assert_eq!(absente(&s, b).0, "standingOrder");
    assert_eq!(absente(&s, c).0, "notPrintable");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_nom_du_fichier_dit_incomplet(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    loyer_valide(&m, m.contact, "Appartement 1").await;
    autre_locataire(&m, "Léa Modèle").await;
    ville(&m, "").await;
    assert_eq!(
        fichier(&m, DECEMBRE).await.nom,
        "inline; filename=\"loyers-2026-12-incomplet.pdf\""
    );
    ville(&m, "Wil").await;
    assert_eq!(
        fichier(&m, DECEMBRE).await.nom,
        "inline; filename=\"loyers-2026-12.pdf\""
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn toutes_non_imprimables_aucun_fichier(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (bail, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    ville(&m, "").await;
    let refus = (409, "LEASE_BATCH_PDF_EMPTY".to_string());
    let s = sommaire(&m, DECEMBRE).await;
    assert_eq!(
        (&s["complete"], &s["printable"]),
        (&json!(false), &json!([]))
    );
    assert_eq!(ids(&s["absent"]), [a]);
    assert_eq!(fichier_refuse(&m, DECEMBRE).await, refus);
    // Les seuls ordres permanents : rien ne manque, rien ne s'imprime.
    ordre_permanent(&m, bail).await;
    let s = sommaire(&m, DECEMBRE).await;
    assert_eq!(
        (&s["complete"], &s["printable"]),
        (&json!(true), &json!([]))
    );
    assert_eq!(fichier_refuse(&m, DECEMBRE).await, refus);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aucune_facture_a_imprimer(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    exiger_vide(&m, DECEMBRE).await;
    // Une facture faite à la main au même locataire n'est pas un loyer.
    let f = facture_a_la_main(&m, ("2026-12-01", None), m.contact, Some(m.loyers)).await;
    sql(
        &pool,
        "UPDATE invoice_lines SET unit_price = 1500, line_total = 1500",
    )
    .await;
    sql(&pool, "UPDATE invoices SET total_amount = 1500").await;
    valider_seule(&m, f).await;
    exiger_vide(&m, DECEMBRE).await;
    let (_, b) = get(&m.c, &format!("{FICHIER}?month={DECEMBRE}")).await;
    assert_eq!(
        b["error"]["message"],
        "Aucune facture de loyer à imprimer pour ce mois."
    );
}

// ---------------------------------------------------------------------------
// Les bornes, le figement, les pannes
// ---------------------------------------------------------------------------

/// Au-delà de 500, rien n'est rendu ni figé ; un ordre permanent ne compte pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn plus_de_500_factures_refusees(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (bail, facture) = loyer_valide(&m, m.contact, "Appartement 1").await;
    for copie in [
        format!(
            "INSERT INTO building_units (building_id, label) \
             SELECT {}, CONCAT('Copie ', seq) FROM seq_1_to_500",
            m.immeuble
        ),
        format!(
            "INSERT INTO leases (company_id, contact_id, unit_id, start_date, rent_account_id) \
             SELECT l.company_id, l.contact_id, u.id, l.start_date, l.rent_account_id \
             FROM leases l JOIN building_units u ON u.label LIKE 'Copie %' WHERE l.id = {bail}"
        ),
        format!(
            "INSERT INTO invoices (company_id, contact_id, date, due_date, status, \
             invoice_number, journal_entry_id, total_amount, lease_id, lease_kind, \
             lease_period_start, lease_period_end) \
             SELECT i.company_id, i.contact_id, i.date, i.due_date, i.status, \
             CONCAT('COPIE-', l.id), i.journal_entry_id, i.total_amount, l.id, 'rent', \
             i.lease_period_start, i.lease_period_end \
             FROM invoices i JOIN leases l ON l.id <> {bail} WHERE i.id = {facture}"
        ),
    ] {
        sql(&pool, &copie).await;
    }
    for chemin in [SOMMAIRE, FICHIER] {
        let (st, b) = get(&m.c, &format!("{chemin}?month={DECEMBRE}")).await;
        assert_eq!(
            (st, code_erreur(&b)),
            (400, "LEASE_BATCH_PDF_TOO_LARGE"),
            "{b}"
        );
        let message = b["error"]["message"].as_str().unwrap();
        assert!(message.contains("500 factures"), "{message}");
    }
    let figees: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM invoices WHERE pdf_storage_path IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(figees, 0);
    // Une de moins à rendre : admis. L'adresse incomplète épargne les 500 rendus.
    ordre_permanent(&m, bail).await;
    ville(&m, "").await;
    let s = sommaire(&m, DECEMBRE).await;
    assert_eq!(ids(&s["absent"]).len(), 501);
}

/// M3 — le lot sert les documents émis : le locataire renommé depuis garde son nom d'alors,
/// et les fichiers figés ne changent pas. Le sommaire fige déjà, sous le nom de l'acteur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn octets_figes_inchanges_apres_le_lot(pool: MySqlPool) {
    let (m, dossier) = montage(&pool).await;
    let (_, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    let (_, b) = loyer_valide(&m, m.contact, "Appartement 2").await;
    let octets_a = pdf_seul(&m, a).await;
    assert_eq!(fige(&m, b).await, None);
    sommaire(&m, DECEMBRE).await;
    let (action, ..) = common::tva::derniere_trace(&pool).await;
    assert_eq!(action, "invoice.pdf_frozen");
    let avant = (fige(&m, a).await, fige(&m, b).await.expect("figée"));
    let octets_b = std::fs::read(chemin_fige(&m, dossier.path(), b).await).unwrap();
    let traces = common::tva::nombre_de_traces(&pool).await;

    sql(
        &pool,
        &format!(
            "UPDATE contacts SET name = 'Renommé Depuis' WHERE id = {}",
            m.contact
        ),
    )
    .await;
    for _ in 0..2 {
        let (_, f) = exiger(&m, DECEMBRE, &[a, b]).await;
        for page in textes_par_page(&f.octets) {
            assert!(page.iter().any(|(_, _, t)| t.contains("Jean Exemple")));
            assert!(!page.iter().any(|(_, _, t)| t.contains("Renommé")));
        }
    }
    assert_eq!(
        (fige(&m, a).await, fige(&m, b).await.expect("figée")),
        avant
    );
    for (f, octets) in [(a, octets_a), (b, octets_b)] {
        let sur_disque = std::fs::read(chemin_fige(&m, dossier.path(), f).await).unwrap();
        assert!(sur_disque == octets);
        assert_eq!(
            fige(&m, f).await.unwrap().1,
            format!("{:x}", Sha256::digest(&sur_disque))
        );
    }
    assert_eq!(common::tva::nombre_de_traces(&pool).await, traces);
}

/// Le dossier des documents inaccessible n'est propre à aucune facture : ni sommaire, ni
/// fichier, plutôt qu'une liste où tout manquerait.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn dossier_des_documents_inaccessible_reste_global(pool: MySqlPool) {
    let dossier = tempfile::tempdir().unwrap();
    let obstacle = dossier.path().join("un-fichier");
    std::fs::write(&obstacle, b"x").unwrap();
    let m = monter_avec_documents(&pool, &obstacle).await;
    compte_bancaire(&m, Some(QR_IBAN)).await;
    loyer_valide(&m, m.contact, "Appartement 1").await;
    for chemin in [SOMMAIRE, FICHIER] {
        let (st, b) = get(&m.c, &format!("{chemin}?month={DECEMBRE}")).await;
        assert_eq!((st, code_erreur(&b)), (500, "INTERNAL_ERROR"), "{b}");
    }
}

// ---------------------------------------------------------------------------
// Les droits, le mois
// ---------------------------------------------------------------------------

/// M5 — une autre société ne voit ni ne fige les loyers de celle-ci.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn autre_societe_absente(pool: MySqlPool) {
    let (mut m, _dossier) = montage(&pool).await;
    let (_, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    let admin = std::mem::replace(&mut m.c.admin, autre_societe(&pool).await);
    exiger_vide(&m, DECEMBRE).await;
    assert_eq!(fige(&m, a).await, None);
    m.c.admin = admin;
    exiger(&m, DECEMBRE, &[a]).await;
}

/// Comme le PDF d'une facture : tout rôle et toute clé, jamais sans session.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn droits_et_cles_du_pdf_du_mois(pool: MySqlPool) {
    let (mut m, _dossier) = montage(&pool).await;
    let (_, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    for chemin in [SOMMAIRE, FICHIER] {
        let chemin = format!("{chemin}?month={DECEMBRE}");
        let (st, _) = get_avec(&m.c, &m.c.base_url, "faux", &chemin).await;
        assert_eq!(st, 401);
    }
    assert_eq!(fige(&m, a).await, None);
    for (nom, jeton, _) in jetons(&m).await {
        m.c.admin = jeton;
        let (s, _) = exiger(&m, DECEMBRE, &[a]).await;
        assert_eq!(s["complete"], true, "{nom}");
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mois_du_pdf_aux_bornes_de_l_etat(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    for chemin in [SOMMAIRE, FICHIER] {
        for requete in ["", "?month=", "?month=12.2026", "?month=2026-13"] {
            let (st, b) = get(&m.c, &format!("{chemin}{requete}")).await;
            assert_eq!(
                (st, code_erreur(&b)),
                (400, "VALIDATION_ERROR"),
                "{requete}"
            );
        }
        for mois in ["2027-02", "0999-12"] {
            let (st, b) = get(&m.c, &format!("{chemin}?month={mois}")).await;
            assert_eq!((st, code_erreur(&b)), (400, "LEASE_MONTH_NOT_ALLOWED"));
            assert_eq!(
                b["error"]["details"],
                json!({ "month": mois, "lastMonth": "2027-01" })
            );
        }
    }
    exiger_vide(&m, "2027-01").await;
}

// ---------------------------------------------------------------------------
// Story 80-7 (#223) — `doubleSided`
// ---------------------------------------------------------------------------

/// Le fichier demandé recto verso ; le nom ne change pas.
async fn fichier_recto_verso(m: &M, mois: &str) -> Fichier {
    fichier(m, &format!("{mois}&doubleSided=true")).await
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recto_verso_ajoute_les_pages_blanches(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (_, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    let (_, _, b) = autre_locataire(&m, "Léa Modèle").await;
    let f = fichier_recto_verso(&m, DECEMBRE).await;
    assert_eq!(f.nom, "inline; filename=\"loyers-2026-12.pdf\"");
    let attendu = [Some(numero(&m, a).await), None, Some(numero(&m, b).await)];
    assert_eq!(pages_du_fichier(&m, &f.octets).await, attendu);
}

/// M5 — absent ou `false`, rien ne change.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sans_le_parametre_rien_ne_change(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (_, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    let (_, _, b) = autre_locataire(&m, "Léa Modèle").await;
    let attendu = numeros(&m, &[a, b]).await;
    for requete in ["", "&doubleSided=false"] {
        let f = fichier(&m, &format!("{DECEMBRE}{requete}")).await;
        assert_eq!(
            numeros_du_fichier(&m, &f.octets).await,
            attendu,
            "{requete}"
        );
    }
}

/// Seuls `true` et `false` passent, et le refus précède tout rendu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recto_verso_illisible_refuse(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (_, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    for valeur in ["oui", "1", "", "TRUE"] {
        let chemin = format!("{FICHIER}?month={DECEMBRE}&doubleSided={valeur}");
        let (st, b) = get(&m.c, &chemin).await;
        assert_eq!((st, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{valeur}");
    }
    assert_eq!(fige(&m, a).await, None);
}

/// « La dernière » est la dernière facture **réunie** : la dernière du mois écartée, le
/// fichier ne finit pas sur une page blanche.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recto_verso_absente_ignoree(pool: MySqlPool) {
    let (m, _dossier) = montage(&pool).await;
    let (_, a) = loyer_valide(&m, m.contact, "Appartement 1").await;
    let (_, _, b) = autre_locataire(&m, "Léa Modèle").await;
    let (_, bail, c) = autre_locataire(&m, "Max Essai").await;
    assert!(a < b && b < c);
    ordre_permanent(&m, bail).await;
    let f = fichier_recto_verso(&m, DECEMBRE).await;
    let attendu = [Some(numero(&m, a).await), None, Some(numero(&m, b).await)];
    assert_eq!(pages_du_fichier(&m, &f.octets).await, attendu);
}
