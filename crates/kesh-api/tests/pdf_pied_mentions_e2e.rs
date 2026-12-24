//! Story 85-6 — la facture et l'avoir imprimés, **par la base et le HTTP** : le pied, les
//! mentions de TVA appelées par le chiffre des codes des lignes (sans autoliquidation), les
//! numéros TVA (société, client) et le pays, la date lue (celle de la facture, celle de
//! l'avoir), la réserve prudente des mentions à la validation, et le PDF figé servi tel
//! quel. Codes créés par genre et chiffre (jamais par un nom du jeu suisse). Fixtures
//! fictives. Pré-requis : MariaDB démarré.

mod common;

use std::sync::Arc;

use common::tva::*;
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::repositories::bank_accounts;
use serde_json::{Value, json};
use sqlx::MySqlPool;

/// Le montage : société seedée (sans IDE), TVA due désignée, banque principale à QR-IBAN,
/// arrondi aux 5 centimes désactivé, codes de vente — imposable normal, prestation à
/// l'étranger (221), exportation (220) —, un client allemand qui a un numéro TVA, adresse
/// structurée complète. **Aucune inscription** : chaque test pose la sienne.
struct M {
    c: Ctx,
    /// Le dossier des documents du serveur (le gel y écrit) ; retiré à la fin du test.
    _documents: tempfile::TempDir,
    normal: i64,
    etranger: i64,
    export: i64,
    /// Story 85-6b1 — services à un assujetti de l'UE : 221 **à l'attribut**
    /// d'autoliquidation.
    dedie: i64,
    client_de: i64,
}

async fn monter(pool: &MySqlPool) -> M {
    let mut c = setup(pool).await;
    let cid = c.seeded.company_id;
    // Le serveur du montage commun écrit ses PDF figés dans un dossier partagé : celui-ci
    // a le sien.
    let documents = tempfile::Builder::new()
        .prefix("kesh-pdf-85-6-")
        .tempdir()
        .expect("dossier des documents");
    let mut state = etat(pool, None);
    let mut config = (*state.config).clone();
    config.documents_dir = documents.path().to_string_lossy().to_string();
    state.config = Arc::new(config);
    c.base_url = servir(state).await;
    let resp = c
        .client
        .post(format!("{}/api/v1/auth/login", c.base_url))
        .json(&json!({ "username": "admin", "password": TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap();
    let corps: Value = resp.json().await.unwrap();
    c.admin = corps["accessToken"].as_str().expect("jeton").to_string();

    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, cid)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    bank_accounts::upsert_primary(
        pool,
        NewBankAccount {
            company_id: cid,
            bank_name: "Banque fictive".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: Some("CH4431999123000889012".into()),
            is_primary: true,
        },
    )
    .await
    .unwrap();
    let client_de: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, \
         address_street, address_building, address_postal_code, address_city, \
         address_country, vat_number) VALUES (?, 'Entreprise', 'Kunde Fiktiv GmbH', TRUE, \
         FALSE, 'Hauptstrasse', '1', '10115', 'Berlin', 'DE', 'DE123456789') RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    M {
        normal: code(pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await,
        etranger: code(pool, cid, ("ET", "CH"), "sale", Some(221), None).await,
        export: code(pool, cid, ("EX", "CH"), "sale", Some(220), None).await,
        dedie: {
            let id = code(pool, cid, ("UE", "CH"), "sale", Some(221), None).await;
            sqlx::query("UPDATE vat_codes SET reverse_charge = TRUE WHERE id = ?")
                .bind(id)
                .execute(pool)
                .await
                .unwrap();
            id
        },
        client_de,
        c,
        _documents: documents,
    }
}

/// Inscrit la société du `du` au `au` (années 2025 à 2027 réglées, méthode effective), au
/// numéro `CHE-109.322.551` (une clé de contrôle juste : il s'imprime mis en forme).
async fn inscrire_du_au(m: &M, du: chrono::NaiveDate, au: Option<chrono::NaiveDate>) {
    let cid = m.c.seeded.company_id;
    inscrire(
        &m.c.pool,
        cid,
        du,
        &[
            effective_trimestrielle(2025),
            effective_trimestrielle(2026),
            effective_trimestrielle(2027),
        ],
    )
    .await;
    sqlx::query(
        "UPDATE vat_registrations SET vat_number = 'CHE109322551', registered_to = ? \
         WHERE company_id = ?",
    )
    .bind(au)
    .bind(cid)
    .execute(&m.c.pool)
    .await
    .unwrap();
}

/// Une ligne codée : description, prix, taux envoyé, code.
fn ligne(desc: &str, prix: &str, taux: &str, code: i64) -> Value {
    json!({ "description": desc, "quantity": "1", "unitPrice": prix, "vatRate": taux,
        "vatCodeId": code })
}

/// Crée la facture au client allemand, sans conditions de paiement ; rend son identifiant.
async fn creer(m: &M, date: &str, lignes: Vec<Value>) -> i64 {
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::POST,
        "/api/v1/invoices",
        json!({ "contactId": m.client_de, "date": date, "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    b["id"].as_i64().unwrap()
}

async fn valider(m: &M, id: i64) -> (u16, Value) {
    envoyer(
        &m.c,
        reqwest::Method::POST,
        &format!("/api/v1/invoices/{id}/validate"),
        json!({}),
    )
    .await
}

/// Les octets d'un PDF servi (200 exigé).
async fn pdf(m: &M, chemin: &str) -> Vec<u8> {
    let resp =
        m.c.client
            .get(format!("{}{chemin}", m.c.base_url))
            .bearer_auth(&m.c.admin)
            .send()
            .await
            .unwrap();
    let statut = resp.status();
    let octets = resp.bytes().await.unwrap().to_vec();
    assert_eq!(
        statut,
        200,
        "GET {chemin} : {}",
        String::from_utf8_lossy(&octets)
    );
    octets
}

/// Le texte d'un PDF, chaque texte dessiné séparé par « | » (les tests cherchent des
/// textes entiers).
fn texte(octets: &[u8]) -> String {
    kesh_qrbill::empreinte::textes(octets)
        .into_iter()
        .map(|(_, _, t)| t)
        .collect::<Vec<_>>()
        .join("|")
}

const MENTION_ETRANGER: &str = "Prestation fournie à l'étranger, non soumise à la TVA suisse";
const MENTION_AUTOLIQUIDATION: &str = "Autoliquidation";
const MENTION_EXPORT: &str = "Prestation exonérée de la TVA suisse (art. 23 ou 107 LTVA)";
const NUMERO_SOCIETE: &str = "N° TVA: CHE-109.322.551 TVA";

/// **AC-2, AC-7, AC-10, AC-11 ; revue P1, M-2** — une facture codée d'une société assujettie
/// à sa date, à un client allemand qui a un numéro TVA : le pied (net, TVA par taux avec sa
/// base, brut), la mention de la prestation à l'étranger — **sans** autoliquidation (son
/// déclenchement est retiré, Q-6-1) —, le N° TVA du client et son pays, le N° TVA de la
/// société dans le bloc de droite (elle n'a pas d'IDE). L'avoir (daté dans l'inscription)
/// reprend le pays et le numéro de sa facture, et ses mentions.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_et_avoir_codes_portent_pied_mentions_et_numeros(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let id = creer(
        &m,
        "2026-03-10",
        vec![
            ligne("Conseil", "1000.00", "8.1", m.normal),
            ligne("Conseil à l'étranger", "500.00", "0", m.etranger),
        ],
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    for attendu in [
        "Net",
        "TVA 8,1 % sur CHF 1'000.00",
        "Brut",
        MENTION_ETRANGER,
        "N° TVA client: DE123456789",
        "Pays: DE",
        NUMERO_SOCIETE,
        "8,1 %",
        "0 %",
    ] {
        assert!(
            facture.split('|').any(|t| t == attendu),
            "facture : « {attendu} » absent de {facture}"
        );
    }
    assert!(!facture.contains(MENTION_EXPORT), "aucun code 220");
    assert!(
        !facture.contains(MENTION_AUTOLIQUIDATION),
        "autoliquidation non déclenchée"
    );

    let (s, cn) = envoyer(
        &m.c,
        reqwest::Method::POST,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": "2026-03-20" }),
    )
    .await;
    assert!(s == 200 || s == 201, "avoir : {cn}");
    let avoir_id = cn["id"].as_i64().unwrap();
    let avoir = texte(&pdf(&m, &format!("/api/v1/credit-notes/{avoir_id}/pdf")).await);
    for attendu in [
        MENTION_ETRANGER,
        "N° TVA client: DE123456789",
        "Pays: DE",
        NUMERO_SOCIETE,
    ] {
        assert!(
            avoir.split('|').any(|t| t == attendu),
            "avoir : « {attendu} » absent de {avoir}"
        );
    }
    assert!(!avoir.contains(MENTION_AUTOLIQUIDATION));
}

/// **AC-8, C-6-13** — la date lue est celle du document : une facture datée dans
/// l'inscription porte ses mentions et le N° TVA de la société ; son avoir, daté après la
/// fin de l'inscription, n'en porte aucun — mais garde le N° TVA et le pays du client
/// (identification, sans effet de TVA).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_avoir_lit_l_assujettissement_a_sa_propre_date(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), Some(d(2026, 3, 31))).await;
    let id = creer(
        &m,
        "2026-03-10",
        vec![ligne("Conseil à l'étranger", "500.00", "0", m.etranger)],
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    assert!(facture.contains(MENTION_ETRANGER), "{facture}");
    assert!(facture.contains(NUMERO_SOCIETE), "{facture}");

    let (s, cn) = envoyer(
        &m.c,
        reqwest::Method::POST,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": "2026-04-10" }),
    )
    .await;
    assert!(s == 200 || s == 201, "avoir : {cn}");
    let avoir = texte(
        &pdf(
            &m,
            &format!("/api/v1/credit-notes/{}/pdf", cn["id"].as_i64().unwrap()),
        )
        .await,
    );
    assert!(!avoir.contains(MENTION_ETRANGER), "{avoir}");
    assert!(!avoir.contains(MENTION_AUTOLIQUIDATION), "{avoir}");
    assert!(!avoir.contains("N° TVA: "), "{avoir}");
    assert!(avoir.contains("N° TVA client: DE123456789"), "{avoir}");
    assert!(avoir.contains("Pays: DE"), "{avoir}");
}

/// **AC-3, AC-16** — un PDF figé est servi tel quel : après son gel, ce qui changerait son
/// rendu (l'inscription retirée : ni mention ni N° TVA de la société) ne le réécrit pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_pdf_fige_est_servi_tel_quel(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let id = creer(
        &m,
        "2026-03-10",
        vec![ligne("Machine", "900.00", "0", m.export)],
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let chemin = format!("/api/v1/invoices/{id}/pdf");
    let premier = pdf(&m, &chemin).await;
    assert!(texte(&premier).contains(MENTION_EXPORT));
    sqlx::query("DELETE FROM vat_registrations WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let second = pdf(&m, &chemin).await;
    assert_eq!(
        kesh_qrbill::empreinte::empreinte(&premier),
        kesh_qrbill::empreinte::empreinte(&second),
        "le PDF figé ne se réécrit pas"
    );
}

// ---------------------------------------------------------------------------
// Story 85-6b1 — la mention d'autoliquidation suit la case
// ---------------------------------------------------------------------------

/// Un client allemand à numéro TVA, adresse complète, dans la langue `langue`
/// (`FR`, `DE`, `IT`, `EN`).
async fn client_de_en(m: &M, langue: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, \
         address_street, address_building, address_postal_code, address_city, \
         address_country, vat_number, language) VALUES (?, 'Entreprise', 'Kunde Fiktiv GmbH', \
         TRUE, FALSE, 'Hauptstrasse', '1', '10115', 'Berlin', 'DE', 'DE123456789', ?) \
         RETURNING id",
    )
    .bind(m.c.seeded.company_id)
    .bind(langue)
    .fetch_one(&m.c.pool)
    .await
    .unwrap()
}

/// Crée une facture au contact `contact`, la case à `case` (`None` : champ absent).
async fn creer_pour(
    m: &M,
    contact: i64,
    date: &str,
    lignes: Vec<Value>,
    case: Option<bool>,
) -> i64 {
    let mut corps = json!({ "contactId": contact, "date": date, "lines": lignes });
    if let Some(c) = case {
        corps["reverseCharge"] = json!(c);
    }
    let (s, b) = envoyer(&m.c, reqwest::Method::POST, "/api/v1/invoices", corps).await;
    assert_eq!(s, 201, "{b}");
    b["id"].as_i64().unwrap()
}

/// Crée l'avoir total de la facture `id` au jour `date` ; rend le texte de son PDF.
async fn avoir_de(m: &M, id: i64, date: &str) -> String {
    let (s, cn) = envoyer(
        &m.c,
        reqwest::Method::POST,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": date }),
    )
    .await;
    assert!(s == 200 || s == 201, "avoir : {cn}");
    texte(
        &pdf(
            m,
            &format!("/api/v1/credit-notes/{}/pdf", cn["id"].as_i64().unwrap()),
        )
        .await,
    )
}

/// **Story 85-6b1, AC-10, AC-11, AC-9 (mutation M6)** — la case figée cochée (proposée :
/// code à l'attribut, client allemand à numéro) imprime la mention dans la langue du
/// document, après celle du chiffre 221 : les quatre langues pour la facture ; l'avoir
/// et le rappel la reprennent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_case_cochee_imprime_l_autoliquidation_dans_la_langue_du_document(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    for (langue, attendu, etranger) in [
        ("FR", "Autoliquidation", MENTION_ETRANGER),
        (
            "DE",
            "Steuerschuldnerschaft des Leistungsempfängers",
            "Im Ausland erbrachte Leistung",
        ),
        ("IT", "inversione contabile", "Prestazione"),
        ("EN", "Reverse charge", "Supply"),
    ] {
        let contact = client_de_en(&m, langue).await;
        let id = creer_pour(
            &m,
            contact,
            "2026-03-10",
            vec![ligne("Licence", "500.00", "0", m.dedie)],
            None,
        )
        .await;
        let (s, v) = valider(&m, id).await;
        assert_eq!(s, 200, "{v}");
        assert_eq!(v["reverseCharge"], true, "{v}");
        let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
        let textes: Vec<&str> = facture.split('|').collect();
        let i = textes
            .iter()
            .position(|t| *t == attendu)
            .unwrap_or_else(|| panic!("{langue} : « {attendu} » absent de {facture}"));
        let j = textes
            .iter()
            .position(|t| t.starts_with(etranger))
            .unwrap_or_else(|| panic!("{langue} : mention 221 absente de {facture}"));
        assert!(j < i, "{langue} : l'autoliquidation après la mention 221");
        if langue == "FR" {
            let avoir = avoir_de(&m, id, "2026-03-20").await;
            assert!(
                avoir.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
                "avoir : {avoir}"
            );
        }
    }
}

/// **Story 85-6b1, AC-10** — le rappel d'une facture cochée porte la mention (même rendu
/// que la facture, `render_document`, la case de la facture).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_rappel_d_une_facture_cochee_porte_la_mention(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let id = creer_pour(
        &m,
        m.client_de,
        "2026-03-10",
        vec![ligne("Licence", "500.00", "0", m.dedie)],
        Some(true),
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let company = kesh_db::repositories::companies::find_by_id(&pool, m.c.seeded.company_id)
        .await
        .unwrap()
        .unwrap();
    // Revue de code P1 (L-5) : dans les quatre langues (la langue du rappel est un
    // paramètre du rendu).
    for (locale, attendu) in [
        (kesh_i18n::Locale::FrCh, MENTION_AUTOLIQUIDATION),
        (
            kesh_i18n::Locale::DeCh,
            "Steuerschuldnerschaft des Leistungsempfängers",
        ),
        (kesh_i18n::Locale::ItCh, "inversione contabile"),
        (kesh_i18n::Locale::EnCh, "Reverse charge"),
    ] {
        let rappel = kesh_api::routes::invoice_pdf_service::render_document(
            &pool,
            &bundle(),
            locale,
            &company,
            id,
            kesh_api::routes::invoice_pdf_service::PdfDocument::Reminder(
                kesh_api::routes::invoice_pdf_service::ReminderAmounts {
                    amount_settled: rust_decimal::Decimal::ZERO,
                    amount_due: rust_decimal::Decimal::new(50000, 2),
                    fees: rust_decimal::Decimal::ZERO,
                    level_number: 1,
                },
            ),
        )
        .await
        .expect("rappel rendu");
        let texte_du_rappel = texte(&rappel.bytes);
        assert!(
            texte_du_rappel.split('|').any(|t| t == attendu),
            "{locale:?} : {texte_du_rappel}"
        );
    }
}

/// **Story 85-6b1, AC-10, C-6b-2 (mutations M5, M10)** — la mention suit la case seule :
/// cochée sur une exportation (220, sans code dédié) à une date **non assujettie**, elle
/// s'imprime (et la mention 220, soumise à l'assujettissement, non) ; décochée malgré le
/// code dédié, elle ne s'imprime pas, ni sur l'avoir.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_mention_suit_la_case_et_non_le_code_ni_l_assujettissement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = creer_pour(
        &m,
        m.client_de,
        "2026-03-10",
        vec![ligne("Machine", "900.00", "0", m.export)],
        Some(true),
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    assert!(
        facture.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
        "{facture}"
    );
    assert!(!facture.contains(MENTION_EXPORT), "{facture}");

    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let id = creer_pour(
        &m,
        m.client_de,
        "2026-03-10",
        vec![ligne("Licence", "500.00", "0", m.dedie)],
        Some(false),
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    assert!(facture.contains(MENTION_ETRANGER), "{facture}");
    assert!(
        !facture.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
        "{facture}"
    );
    let avoir = avoir_de(&m, id, "2026-03-20").await;
    assert!(
        !avoir.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
        "{avoir}"
    );
}

/// **Story 85-6b1, AC-9** — une facture validée avant la story (case `NULL`) : son avoir
/// n'imprime aucune mention d'autoliquidation, même au code dédié.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_avoir_d_une_facture_sans_case_n_imprime_rien(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let id = creer_pour(
        &m,
        m.client_de,
        "2026-03-10",
        vec![ligne("Licence", "500.00", "0", m.dedie)],
        None,
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    sqlx::query("UPDATE invoices SET reverse_charge = NULL WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let avoir = avoir_de(&m, id, "2026-03-20").await;
    assert!(avoir.contains(MENTION_ETRANGER), "{avoir}");
    assert!(
        !avoir.split('|').any(|t| t == MENTION_AUTOLIQUIDATION),
        "{avoir}"
    );
}

/// **Story 85-11 (AC-2, T6), par la base et le HTTP** — une facture validée à deux taux
/// positifs, autoliquidation cochée (le code de services à l'attribut, client allemand à
/// numéro TVA) et des conditions de paiement de trois lignes : sur la page qui porte la section
/// de paiement (repérée par son titre), aucun texte du bloc de fin (pied, total, conditions,
/// mentions) n'est sous 105 mm, le séparateur ; et le bloc de fin entier est sur une seule page.
/// De une à vingt-huit lignes, pour passer les cas (A), (B) et (C) de la pagination.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_bloc_de_fin_d_une_facture_validee_ne_recoupe_pas_la_section(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    let contact = client_de_en(&m, "FR").await;
    let conditions = "Payable dans les trente jours, net, par virement sur le compte indiqué \
                      ci-dessous ; passé ce délai, un intérêt moratoire de cinq pour cent l'an \
                      est dû.";
    let mut pages_vues = std::collections::BTreeSet::new();
    for n in [1usize, 4, 6, 12, 28] {
        let mut lignes = vec![
            ligne("Conseil", "1000.00", "8.1", m.normal),
            ligne("Licence", "500.00", "0", m.dedie),
        ];
        for k in 0..n.saturating_sub(2) {
            lignes.push(ligne(&format!("Prestation {k}"), "10.00", "8.1", m.normal));
        }
        let mut corps = json!({ "contactId": contact, "date": "2026-03-10", "lines": lignes,
            "paymentTerms": conditions });
        corps["reverseCharge"] = json!(true);
        let (s, b) = envoyer(&m.c, reqwest::Method::POST, "/api/v1/invoices", corps).await;
        assert_eq!(s, 201, "{b}");
        let id = b["id"].as_i64().unwrap();
        let (s, v) = valider(&m, id).await;
        assert_eq!(s, 200, "{v}");
        assert_eq!(v["reverseCharge"], true, "{v}");
        let octets = pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await;
        let pages = kesh_qrbill::empreinte::textes_par_page(&octets);
        pages_vues.insert(pages.len());
        let section = pages
            .iter()
            .position(|p| p.iter().any(|(_, _, t)| t == "Section paiement"))
            .unwrap_or_else(|| panic!("{n} lignes : section de paiement absente"));
        assert_eq!(section, pages.len() - 1, "la section sur la dernière page");
        let du_bloc = |t: &str| {
            t == "Net"
                || t == "Brut"
                || t.starts_with("TVA 8,1 % sur ")
                || t == "Total TTC"
                || t.starts_with("Conditions de paiement")
                || t == MENTION_AUTOLIQUIDATION
                || t.starts_with("Prestation fournie à l'étranger")
        };
        let page_du_total: Vec<usize> = (0..pages.len())
            .filter(|i| pages[*i].iter().any(|(_, _, t)| t == "Total TTC"))
            .collect();
        assert_eq!(page_du_total.len(), 1, "{n} lignes : un total");
        for (i, page) in pages.iter().enumerate() {
            for (x, y, t) in page.iter().filter(|(_, _, t)| du_bloc(t)) {
                assert_eq!(
                    i, page_du_total[0],
                    "{n} lignes : « {t} » hors de la page du bloc"
                );
                if i == section {
                    // La ligne de base à plus de 1 mm du séparateur : la boîte du texte (sa
                    // descendante, 0,228 em à 9 pt ≈ 0,72 mm) reste au-dessus.
                    assert!(
                        *y > 105.0 + 1.0,
                        "{n} lignes : « {t} » ({x}, {y}) sur la section de paiement"
                    );
                }
            }
        }
        for attendu in [MENTION_AUTOLIQUIDATION, "Net", "Brut", "Total TTC"] {
            assert!(
                pages.iter().flatten().any(|(_, _, t)| t == attendu),
                "{n} lignes : « {attendu} » absent"
            );
        }
    }
    assert!(
        pages_vues.iter().any(|p| *p >= 2),
        "aucune pièce de plusieurs pages : {pages_vues:?}"
    );
}

// ---------------------------------------------------------------------------
// Story fix-2218 — la colonne TVA d'une société hors inscription
// ---------------------------------------------------------------------------

/// Un client suisse **sans N° TVA**, adresse structurée complète : son PDF ne porte aucun
/// « N° TVA client ».
async fn client_suisse_sans_numero(m: &M) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, \
         address_street, address_building, address_postal_code, address_city, \
         address_country) VALUES (?, 'Entreprise', 'Client Fictif SA', TRUE, FALSE, \
         'Rue des Essais', '7', '1000', 'Lausanne', 'CH') RETURNING id",
    )
    .bind(m.c.seeded.company_id)
    .fetch_one(&m.c.pool)
    .await
    .unwrap()
}

/// Une ligne **sans code** : description, prix, taux envoyé.
fn ligne_sans_code(desc: &str, prix: &str, taux: &str) -> Value {
    json!({ "description": desc, "quantity": "1", "unitPrice": prix, "vatRate": taux })
}

/// Crée et valide une facture au client suisse sans numéro ; rend son identifiant.
async fn facture_validee_ch(m: &M, date: &str, lignes: Vec<Value>) -> i64 {
    let client = client_suisse_sans_numero(m).await;
    let id = creer_pour(m, client, date, lignes, None).await;
    let (s, v) = valider(m, id).await;
    assert_eq!(s, 200, "{v}");
    id
}

/// Le texte d'un PDF porte-t-il un élément **entier** égal à `t` ? Jamais une sous-chaîne :
/// `NUMERO_SOCIETE` et « N° TVA client: … » contiennent « TVA » sans être la colonne.
fn porte(texte: &str, t: &str) -> bool {
    texte.split('|').any(|x| x == t)
}

/// Ni l'en-tête « TVA » de la colonne ni « 0 % » (textes entiers).
fn assert_sans_colonne(texte: &str, quoi: &str) {
    assert!(
        !porte(texte, "TVA"),
        "{quoi} : en-tête « TVA » dans {texte}"
    );
    assert!(!porte(texte, "0 %"), "{quoi} : « 0 % » dans {texte}");
}

/// **fix-2218, test 1 (critère 1)** — société sans inscription, client sans numéro, tout
/// à 0 % : ni « TVA » ni « 0 % » ; le total s'intitule « Total ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn hors_inscription_sans_taux_positif_aucune_tva(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_validee_ch(
        &m,
        "2026-03-10",
        vec![
            ligne_sans_code("Conseil", "1000.00", "0"),
            ligne_sans_code("Déplacement", "200.00", "0"),
        ],
    )
    .await;
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    assert_sans_colonne(&facture, "facture");
    assert!(porte(&facture, "Total"), "{facture}");
    assert!(porte(&facture, "Conseil"), "{facture}");
    assert!(facture.contains("1'200.00"), "{facture}");
}

/// **fix-2218, test 2 (critère 2)** — hors inscription, une ligne à 8,1 % (sans code) et une
/// à 0 % : la colonne et les taux de toutes les lignes s'impriment.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn hors_inscription_avec_taux_positif_garde_la_colonne(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_validee_ch(
        &m,
        "2026-03-10",
        vec![
            ligne_sans_code("Conseil", "1000.00", "8.1"),
            ligne_sans_code("Livre", "50.00", "0"),
        ],
    )
    .await;
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    for attendu in ["TVA", "8,1 %", "0 %"] {
        assert!(
            porte(&facture, attendu),
            "« {attendu} » absent de {facture}"
        );
    }
}

/// **fix-2218, test 3 (critère 3)** — société inscrite, tout à 0 % : la colonne reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn inscrite_a_zero_garde_la_colonne(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), None).await;
    // Année assujettie en méthode effective : la validation exige un code (exportation, 0 %).
    let id = facture_validee_ch(
        &m,
        "2026-03-10",
        vec![ligne("Machine", "900.00", "0", m.export)],
    )
    .await;
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    assert!(porte(&facture, "TVA"), "{facture}");
    assert!(porte(&facture, "0 %"), "{facture}");
}

/// **fix-2218, test 4 (critère 4)** — une inscription couvre la date, son année n'est pas
/// réglée (`AnneeNonReglee`) : société inscrite, la colonne reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annee_non_reglee_garde_la_colonne(pool: MySqlPool) {
    let m = monter(&pool).await;
    // 2026 n'est pas réglée : la facture du 2026-03-10 est « année non réglée ».
    inscrire(
        &pool,
        m.c.seeded.company_id,
        d(2025, 1, 1),
        &[effective_trimestrielle(2025), effective_trimestrielle(2027)],
    )
    .await;
    let id = facture_validee_ch(
        &m,
        "2026-03-10",
        vec![ligne_sans_code("Conseil", "1000.00", "0")],
    )
    .await;
    let facture = texte(&pdf(&m, &format!("/api/v1/invoices/{id}/pdf")).await);
    assert!(porte(&facture, "TVA"), "{facture}");
    assert!(porte(&facture, "0 %"), "{facture}");
}

/// **fix-2218, test 5 (critère 5)** — le rappel de la facture du test 1, rendu par la
/// fonction même que l'envoi appelle (`render_document`, `PdfDocument::Reminder`) : ni
/// « TVA » ni « 0 % ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rappel_hors_inscription_sans_colonne(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_validee_ch(
        &m,
        "2026-03-10",
        vec![ligne_sans_code("Conseil", "1000.00", "0")],
    )
    .await;
    let company = kesh_db::repositories::companies::find_by_id(&pool, m.c.seeded.company_id)
        .await
        .unwrap()
        .unwrap();
    let rappel = kesh_api::routes::invoice_pdf_service::render_document(
        &pool,
        &bundle(),
        kesh_i18n::Locale::FrCh,
        &company,
        id,
        kesh_api::routes::invoice_pdf_service::PdfDocument::Reminder(
            kesh_api::routes::invoice_pdf_service::ReminderAmounts {
                amount_settled: rust_decimal::Decimal::ZERO,
                amount_due: rust_decimal::Decimal::new(100000, 2),
                fees: rust_decimal::Decimal::ZERO,
                level_number: 1,
            },
        ),
    )
    .await
    .expect("rappel rendu");
    let texte_du_rappel = texte(&rappel.bytes);
    assert!(porte(&texte_du_rappel, "Conseil"), "{texte_du_rappel}");
    assert_sans_colonne(&texte_du_rappel, "rappel");
}

/// **fix-2218, test 6 (critère 5, règle 2)** — l'avoir lit la colonne au statut de la date
/// de la **facture créditée** : facture d'avant l'inscription, avoir daté pendant, tout à
/// 0 % → sans colonne ; le N° TVA de la société, lu à la date de l'avoir (C3), y est.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_lit_le_statut_a_la_date_de_la_facture(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2026, 4, 1), None).await;
    let id = facture_validee_ch(
        &m,
        "2026-03-10",
        vec![ligne_sans_code("Conseil", "1000.00", "0")],
    )
    .await;
    let avoir = avoir_de(&m, id, "2026-04-10").await;
    assert!(porte(&avoir, "Conseil"), "{avoir}");
    assert_sans_colonne(&avoir, "avoir");
    assert!(
        porte(&avoir, NUMERO_SOCIETE),
        "N° TVA de la société attendu : {avoir}"
    );
}

/// **fix-2218, test 7 (critère 5)** — facture datée pendant l'inscription, avoir daté après
/// sa fin, tout à 0 % : l'avoir garde sa colonne (statut de la date de la facture).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_apres_inscription_d_une_facture_inscrite_garde_la_colonne(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrire_du_au(&m, d(2025, 1, 1), Some(d(2026, 3, 31))).await;
    // Facture datée dans l'inscription : la validation exige un code (exportation, 0 %).
    let id = facture_validee_ch(
        &m,
        "2026-03-10",
        vec![ligne("Machine", "900.00", "0", m.export)],
    )
    .await;
    let avoir = avoir_de(&m, id, "2026-04-10").await;
    assert!(porte(&avoir, "TVA"), "{avoir}");
    assert!(porte(&avoir, "0 %"), "{avoir}");
}
