//! Story 85-4a — articles et factures client codés, **par HTTP** (AC-1 à AC-14,
//! tests prescrits d'AC-17) : proposition du code d'une ligne (article,
//! compte, compatibilité avec le taux envoyé), taux recalculé depuis le code,
//! contrôles du brouillon et de la validation sur les positions, écriture
//! codée (bases par compte et code, TVA par code, groupes), années non servies,
//! gel, pays et numéro TVA figés, article, contact, réglage et route de
//! proposition. Codes créés par genre, chiffre et catégorie (jamais par un nom
//! du jeu suisse). Fixtures fictives. Pré-requis : MariaDB démarré.

mod common;

use std::collections::HashMap;

use chrono::NaiveDateTime;
use common::tva::*;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{
    CHIFFRE_CONTRE_PRESTATIONS, EntreeFormulaire, PeriodeCalendaire, calculer_formulaire,
};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_returns::{
    EnteteFige, InstantaneDecompte, LigneInstantanee, VatReturnKind, instantane_du_formulaire,
};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use kesh_db::repositories::vat_returns as vr;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

/// Les codes de fixture : vente normale (deux, même catégorie), vente réduite,
/// exportation (220), achat, diminution (235), hors champ.
struct Codes {
    normal: i64,
    normal_bis: i64,
    reduit: i64,
    export: i64,
    achat: i64,
    diminution: i64,
}

struct M {
    c: Ctx,
    codes: Codes,
    client: i64,
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

async fn put(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::PUT, chemin, corps).await
}

/// Un contact client, pays d'adresse et numéro TVA donnés.
async fn client(pool: &MySqlPool, cid: i64, pays: Option<&str>, numero: Option<&str>) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, \
         address_country, vat_number) VALUES (?, 'Entreprise', 'Client fictif SA', TRUE, \
         FALSE, ?, ?) RETURNING id",
    )
    .bind(cid)
    .bind(pays)
    .bind(numero)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Société assujettie en méthode effective, convenu, de 2024 à 2026 ; TVA due
/// désignée sur `2200` (`VatPayable`) ; arrondi à 5 centimes désactivé.
async fn monter(pool: &MySqlPool) -> M {
    let c = setup(pool).await;
    let cid = c.seeded.company_id;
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
    inscrire(
        pool,
        cid,
        d(2024, 1, 1),
        &[
            effective_trimestrielle(2024),
            effective_trimestrielle(2025),
            effective_trimestrielle(2026),
        ],
    )
    .await;
    let codes = Codes {
        normal: code(pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await,
        normal_bis: code(pool, cid, ("VN2", "CH"), "sale", None, Some("normal")).await,
        reduit: code(pool, cid, ("VR", "CH"), "sale", None, Some("reduced")).await,
        export: code(pool, cid, ("EX", "CH"), "sale", Some(220), None).await,
        achat: code(
            pool,
            cid,
            ("AC", "CH"),
            "purchase",
            Some(400),
            Some("normal"),
        )
        .await,
        diminution: code(pool, cid, ("DI", "CH"), "sale", Some(235), Some("normal")).await,
    };
    let client = client(pool, cid, None, None).await;
    M { c, codes, client }
}

fn ligne(desc: &str, prix: &str, taux: &str) -> Value {
    json!({ "description": desc, "quantity": "1", "unitPrice": prix, "vatRate": taux })
}

fn facture(m: &M, date: &str, lignes: Vec<Value>) -> Value {
    json!({ "contactId": m.client, "date": date, "lines": lignes })
}

async fn defaut_du_compte(pool: &MySqlPool, compte: i64, code: Option<i64>) {
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(code)
        .bind(compte)
        .execute(pool)
        .await
        .unwrap();
}

async fn creer(m: &M, corps: Value) -> Value {
    let (s, b) = post(&m.c, "/api/v1/invoices", corps).await;
    assert_eq!(s, 201, "{b}");
    b
}

async fn valider(m: &M, id: i64) -> (u16, Value) {
    post(&m.c, &format!("/api/v1/invoices/{id}/validate"), json!({})).await
}

/// Les lignes d'une écriture : `(compte, débit, crédit, code, rôle, groupe)`.
type LigneEcriture = (
    i64,
    Decimal,
    Decimal,
    Option<i64>,
    Option<String>,
    Option<i16>,
);

async fn lignes_ecriture(pool: &MySqlPool, entry_id: i64) -> Vec<LigneEcriture> {
    sqlx::query_as(
        "SELECT account_id, debit, credit, vat_code_id, vat_role, vat_group \
         FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(entry_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn trace(pool: &MySqlPool, action: &str, entity_id: i64) -> Value {
    let raw: Vec<u8> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = ? AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(action)
    .bind(entity_id)
    .fetch_one(pool)
    .await
    .unwrap();
    serde_json::from_slice(&raw).unwrap()
}

// ---------------------------------------------------------------------------
// Proposition et écriture codée (AC-3, AC-4, AC-6, AC-8)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_proposition_du_compte_est_posee_et_la_validation_ecrit_des_lignes_codees(
    pool: MySqlPool,
) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    defaut_du_compte(&pool, a["3000"], Some(m.codes.normal)).await;
    let b = creer(
        &m,
        facture(
            &m,
            "2025-03-10",
            vec![ligne("A", "100", "8.1"), ligne("B", "50", "8.1")],
        ),
    )
    .await;
    assert_eq!(b["lines"][0]["vatCodeId"], json!(m.codes.normal), "{b}");
    assert_eq!(b["lines"][0]["vatCodeSource"], "account");
    assert_eq!(b["lines"][0]["priceType"], "net");
    assert_eq!(b["warnings"], json!([]));
    let id = b["id"].as_i64().unwrap();
    // `GET` : ni `warnings` ni `vatCodeSource`.
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert!(g.get("warnings").is_none(), "{g}");
    assert!(g["lines"][0].get("vatCodeSource").is_none(), "{g}");
    assert_eq!(g["lines"][0]["vatCodeId"], json!(m.codes.normal));

    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(
        v["warnings"],
        json!([]),
        "aucun VAT_AMOUNT_DEVIATION (M9) : {v}"
    );
    let je = v["journalEntryId"].as_i64().unwrap();
    let l = lignes_ecriture(&pool, je).await;
    assert_eq!(
        l,
        vec![
            (a["1100"], dec!(162.15), dec!(0), None, None, None),
            (
                a["3000"],
                dec!(0),
                dec!(150),
                Some(m.codes.normal),
                Some("base".into()),
                Some(1)
            ),
            (
                m.c.tva_due,
                dec!(0),
                dec!(12.15),
                Some(m.codes.normal),
                Some("tax".into()),
                Some(1)
            ),
        ]
    );
    let audit = trace(&pool, "invoice.validated", id).await;
    assert!(audit.get("vatWarnings").is_none(), "{audit}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trois_lignes_deux_comptes_deux_codes_et_le_formulaire(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    let cid = m.c.seeded.company_id;
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '3400', 'Ventes export fictives', 'Revenue') RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let b = creer(
        &m,
        facture(
            &m,
            "2025-02-10",
            vec![
                json!({ "description": "A", "quantity": "1", "unitPrice": "100", "vatRate": "8.1",
                    "vatCodeId": m.codes.normal }),
                json!({ "description": "B", "quantity": "1", "unitPrice": "200", "vatRate": "0",
                    "vatCodeId": m.codes.export, "revenueAccountId": autre }),
                json!({ "description": "C", "quantity": "1", "unitPrice": "50", "vatRate": "8.1",
                    "vatCodeId": m.codes.normal, "revenueAccountId": autre }),
            ],
        ),
    )
    .await;
    let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{v}");
    let l = lignes_ecriture(&pool, v["journalEntryId"].as_i64().unwrap()).await;
    // Groupes dans l'ordre des identifiants de code (normal < export).
    let (gn, ge) = if m.codes.normal < m.codes.export {
        (1, 2)
    } else {
        (2, 1)
    };
    let mut bases: Vec<_> = l[1..4].to_vec();
    bases.sort_by_key(|x| (x.0, x.3));
    let mut attendu = vec![
        (
            a["3000"],
            dec!(0),
            dec!(100),
            Some(m.codes.normal),
            Some("base".to_string()),
            Some(gn),
        ),
        (
            autre,
            dec!(0),
            dec!(200),
            Some(m.codes.export),
            Some("base".to_string()),
            Some(ge),
        ),
        (
            autre,
            dec!(0),
            dec!(50),
            Some(m.codes.normal),
            Some("base".to_string()),
            Some(gn),
        ),
    ];
    attendu.sort_by_key(|x| (x.0, x.3));
    assert_eq!(bases, attendu);
    assert_eq!(l[0], (a["1100"], dec!(362.15), dec!(0), None, None, None));
    // Une seule ligne de TVA (l'exportation n'en a pas), créance première.
    assert_eq!(
        l[4],
        (
            m.c.tva_due,
            dec!(0),
            dec!(12.15),
            Some(m.codes.normal),
            Some("tax".into()),
            Some(gn)
        )
    );
    assert_eq!(l.len(), 5);
    // Le formulaire de l'Epic 83 compte la facture sans recodage.
    let (s, f) = get(&m.c, "/api/v1/vat-periods/2025/1/form").await;
    assert_eq!(s, 200, "{f}");
    let chiffre = |b: u16| {
        f["figures"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["box"] == json!(b))
            .map(|x| dec_de(&x["amount"]))
            .unwrap_or_else(|| panic!("chiffre {b} absent : {f}"))
    };
    assert_eq!(chiffre(CHIFFRE_CONTRE_PRESTATIONS), dec!(350), "{f}");
    assert_eq!(chiffre(220), dec!(200), "{f}");
    assert_eq!(chiffre(299), dec!(150), "{f}");
    assert_eq!(chiffre(500), dec!(12.15), "{f}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_proposition_incompatible_n_est_pas_posee_et_la_validation_l_exige(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    defaut_du_compte(&pool, a["3000"], Some(m.codes.reduit)).await;
    let b = creer(
        &m,
        facture(&m, "2025-03-10", vec![ligne("A", "100", "8.1")]),
    )
    .await;
    // M10 : la proposition au taux réduit n'est pas posée ; taux et montant gardés.
    assert!(b["lines"][0]["vatCodeId"].is_null(), "{b}");
    assert_eq!(dec_de(&b["lines"][0]["vatRate"]), dec!(8.1));
    let w = &b["warnings"][0];
    assert_eq!(w["code"], "VAT_CODE_PROPOSAL_NOT_APPLIED", "{b}");
    assert_eq!(w["line"], 1);
    assert_eq!(w["details"]["proposedVatCodeId"], json!(m.codes.reduit));
    assert_eq!(w["details"]["source"], "account");
    assert_eq!(w["details"]["sent"], json!(8.1));
    assert_eq!(w["details"]["codeRate"], json!(2.6));
    let id = b["id"].as_i64().unwrap();
    let audit = trace(&pool, "invoice.created", id).await;
    assert_eq!(
        audit["vatWarnings"][0]["code"],
        "VAT_CODE_PROPOSAL_NOT_APPLIED"
    );
    // M3 : la validation refuse la ligne sans code, avec la proposition.
    let (s, v) = valider(&m, id).await;
    assert_eq!((s, code_erreur(&v)), (400, "VAT_CODE_REQUIRED"), "{v}");
    assert_eq!(
        v["error"]["details"]["lines"],
        json!([{ "position": 1, "proposedVatCodeId": m.codes.reduit, "proposedSource": "account" }])
    );
    // Rien n'est consommé : la facture reste un brouillon sans numéro.
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(g["status"], "draft");
    assert!(g["invoiceNumber"].is_null());
    // Taux égal : posée sans avertissement.
    let b2 = creer(
        &m,
        facture(&m, "2025-03-10", vec![ligne("A", "100", "2.6")]),
    )
    .await;
    assert_eq!(b2["lines"][0]["vatCodeId"], json!(m.codes.reduit));
    assert_eq!(b2["warnings"], json!([]));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aucune_proposition_refusee_en_effective_acceptee_hors_assujettissement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = creer(
        &m,
        facture(&m, "2025-03-10", vec![ligne("A", "100", "8.1")]),
    )
    .await;
    assert!(b["lines"][0]["vatCodeId"].is_null());
    let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!((s, code_erreur(&v)), (400, "VAT_CODE_REQUIRED"), "{v}");
    assert_eq!(
        v["error"]["details"]["lines"],
        json!([{ "position": 1, "proposedVatCodeId": null, "proposedSource": null }])
    );
    // Date non assujettie (2023) : aucune exigence, écriture actuelle ; la TVA facturée
    // hors inscription est signalée (Story 87-8).
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to) \
         VALUES (?, 'normal', 'Taux fictif', '7.70', '2018-01-01', '2024-01-01')",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let b = creer(
        &m,
        facture(&m, "2023-06-10", vec![ligne("A", "100", "7.7")]),
    )
    .await;
    let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(
        v["warnings"],
        json!([avis_tva("not_registered", 2023, "7.70")])
    );
    let l = lignes_ecriture(&pool, v["journalEntryId"].as_i64().unwrap()).await;
    assert!(l.iter().all(|x| x.3.is_none()), "{l:?}");
    // Une ligne chiffrée à zéro n'est pas comptée.
    let b = creer(
        &m,
        facture(
            &m,
            "2025-03-10",
            vec![
                json!({ "description": "A", "quantity": "1", "unitPrice": "100", "vatRate": "8.1",
                    "vatCodeId": m.codes.normal }),
                ligne("Gratuit", "0", "8.1"),
            ],
        ),
    )
    .await;
    let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{v}");
}

// ---------------------------------------------------------------------------
// Taux depuis le code (AC-5)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_taux_d_une_ligne_codee_vient_du_code_a_la_date(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let b = creer(
        &m,
        facture(
            &m,
            "2025-03-10",
            vec![
                json!({ "description": "A", "quantity": "1", "unitPrice": "100",
                "vatRate": "7.7", "vatCodeId": m.codes.normal }),
            ],
        ),
    )
    .await;
    assert_eq!(dec_de(&b["lines"][0]["vatRate"]), dec!(8.1), "{b}");
    assert_eq!(b["lines"][0]["vatCodeSource"], "entered");
    assert_eq!(
        b["warnings"],
        json!([{ "code": "VAT_RATE_FROM_CODE", "line": 1,
            "details": { "sent": 7.7, "applied": 8.1, "vatCodeId": m.codes.normal } }])
    );
    // Facture de 2023 : le taux de 2023.
    taux_2018_2023(&pool, cid).await;
    sqlx::query("UPDATE vat_registrations SET registered_from = '2023-01-01' WHERE company_id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_year_in_tx(
        &mut tx,
        cid,
        &ReglageAnnee {
            year: 2023,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let b = creer(
        &m,
        facture(
            &m,
            "2023-03-10",
            vec![
                json!({ "description": "A", "quantity": "1", "unitPrice": "100",
                "vatRate": "8.1", "vatCodeId": m.codes.normal }),
            ],
        ),
    )
    .await;
    assert_eq!(dec_de(&b["lines"][0]["vatRate"]), dec!(7.7), "{b}");
    // Catégorie sans taux à la date : le taux envoyé reste, avertissement.
    let sans = code(
        &pool,
        cid,
        ("SX", "CH"),
        "sale",
        None,
        Some("special_fictive"),
    )
    .await;
    let b = creer(
        &m,
        facture(
            &m,
            "2025-03-10",
            vec![
                json!({ "description": "A", "quantity": "1", "unitPrice": "100",
                "vatRate": "8.1", "vatCodeId": sans }),
            ],
        ),
    )
    .await;
    assert_eq!(dec_de(&b["lines"][0]["vatRate"]), dec!(8.1));
    assert_eq!(
        b["warnings"],
        json!([{ "code": "VAT_RATE_MISSING_AT_DATE", "line": 1, "category": "special_fictive" }])
    );
}

// ---------------------------------------------------------------------------
// L'article sur la ligne (AC-3, AC-4)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_article_l_emporte_et_un_article_inconnu_est_refuse_sans_fuite(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    defaut_du_compte(&pool, a["3000"], Some(m.codes.normal)).await;
    let (s, p) = post(
        &m.c,
        "/api/v1/products",
        json!({ "name": "Livre", "unitPrice": "20", "vatRate": "2.6", "vatCodeId": m.codes.reduit }),
    )
    .await;
    assert_eq!(s, 201, "{p}");
    assert_eq!(p["vatCodeId"], json!(m.codes.reduit));
    assert_eq!(p["priceType"], "net");
    let pid = p["id"].as_i64().unwrap();
    let b = creer(
        &m,
        facture(
            &m,
            "2025-03-10",
            vec![
                json!({ "description": "Livre", "quantity": "1", "unitPrice": "20",
                "vatRate": "2.6", "productId": pid }),
            ],
        ),
    )
    .await;
    assert_eq!(b["lines"][0]["vatCodeId"], json!(m.codes.reduit), "{b}");
    assert_eq!(b["lines"][0]["vatCodeSource"], "article");
    // `productId` ne change pas le compte (aucun compte posé).
    assert!(b["lines"][0]["revenueAccountId"].is_null());
    // `productId` inconnu, puis d'une autre société : même refus.
    let autre_societe: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let etranger: i64 = sqlx::query_scalar(
        "INSERT INTO products (company_id, name, unit_price, vat_rate) \
         VALUES (?, 'Autre', '1', '8.10') RETURNING id",
    )
    .bind(autre_societe)
    .fetch_one(&pool)
    .await
    .unwrap();
    for inconnu in [etranger, 999_999_999] {
        let (s, e) = post(
            &m.c,
            "/api/v1/invoices",
            facture(
                &m,
                "2025-03-10",
                vec![
                    ligne("A", "1", "8.1"),
                    json!({ "description": "B", "quantity": "1", "unitPrice": "1",
                        "vatRate": "8.1", "productId": inconnu }),
                ],
            ),
        )
        .await;
        assert_eq!(
            (s, code_erreur(&e)),
            (400, "INVOICE_LINE_PRODUCT_NOT_FOUND"),
            "{e}"
        );
        assert_eq!(
            e["error"]["details"],
            json!({ "line": 2, "productId": inconnu })
        );
    }
    // Un `priceType` envoyé l'emporte ; `gross` refusé.
    let (s, e) = post(
        &m.c,
        "/api/v1/invoices",
        facture(
            &m,
            "2025-03-10",
            vec![
                json!({ "description": "B", "quantity": "1", "unitPrice": "1",
                "vatRate": "8.1", "priceType": "gross" }),
            ],
        ),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (400, "PRICE_TYPE_NOT_SERVED"), "{e}");
    assert_eq!(e["error"]["details"]["line"], 1);
}

// ---------------------------------------------------------------------------
// Refus du brouillon (AC-3)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_d_une_ligne_de_brouillon(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cas = [
        (m.codes.achat, "VAT_SALE_CODE_EXPECTED"),
        (m.codes.diminution, "VAT_SALE_CODE_EXPECTED"),
        (999_999_999, "VAT_CODE_NOT_FOUND"),
    ];
    for (code_id, attendu) in cas {
        let (s, e) = post(
            &m.c,
            "/api/v1/invoices",
            facture(
                &m,
                "2025-03-10",
                vec![
                    ligne("A", "1", "8.1"),
                    json!({ "description": "B", "quantity": "1", "unitPrice": "1",
                        "vatRate": "8.1", "vatCodeId": code_id }),
                ],
            ),
        )
        .await;
        assert_eq!((s, code_erreur(&e)), (400, attendu), "{e}");
        assert_eq!(e["error"]["details"]["line"], 2, "{e}");
        assert_eq!(e["error"]["details"]["vatCodeId"], json!(code_id), "{e}");
    }
    // Un commentaire ne porte ni code ni article.
    for champ in ["vatCodeId", "productId"] {
        let mut commentaire = json!({ "lineType": "comment", "description": "Note" });
        commentaire[champ] = json!(m.codes.normal);
        let (s, e) = post(
            &m.c,
            "/api/v1/invoices",
            facture(&m, "2025-03-10", vec![ligne("A", "1", "8.1"), commentaire]),
        )
        .await;
        assert_eq!((s, code_erreur(&e)), (400, "VALIDATION_ERROR"), "{e}");
        assert_eq!(e["error"]["details"], json!({ "line": 2, "field": champ }));
    }
    // Un code inactif est accepté au brouillon (l'activité se juge à la validation).
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(m.codes.normal_bis)
        .execute(&pool)
        .await
        .unwrap();
    let b = creer(
        &m,
        facture(
            &m,
            "2025-03-10",
            vec![
                json!({ "description": "A", "quantity": "1", "unitPrice": "1", "vatRate": "8.1",
                    "vatCodeId": m.codes.normal }),
                json!({ "description": "B", "quantity": "1", "unitPrice": "1", "vatRate": "8.1",
                    "vatCodeId": m.codes.normal_bis }),
                json!({ "description": "C", "quantity": "1", "unitPrice": "1", "vatRate": "8.1",
                    "vatCodeId": m.codes.normal }),
            ],
        ),
    )
    .await;
    // M6 : le refus de la validation nomme la POSITION 2 de la facture.
    let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!((s, code_erreur(&v)), (400, "VAT_CODE_INACTIVE"), "{v}");
    assert_eq!(v["error"]["details"]["line"], 2, "{v}");
}

// ---------------------------------------------------------------------------
// Le comparateur du PUT (C-4a-21)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_put_qui_ne_change_que_le_code_est_enregistre_un_put_identique_est_un_no_op(
    pool: MySqlPool,
) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    defaut_du_compte(&pool, a["3000"], Some(m.codes.normal)).await;
    let b = creer(
        &m,
        facture(&m, "2025-03-10", vec![ligne("A", "100", "8.1")]),
    )
    .await;
    let id = b["id"].as_i64().unwrap();
    let v0 = b["version"].as_i64().unwrap();
    // Mêmes lignes, sans code : re-proposées au même code → no-op (M12).
    let mut corps = facture(&m, "2025-03-10", vec![ligne("A", "100", "8.1")]);
    corps["version"] = json!(v0);
    let (s, r) = put(&m.c, &format!("/api/v1/invoices/{id}"), corps.clone()).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["version"].as_i64().unwrap(), v0, "{r}");
    assert_eq!(r["lines"][0]["vatCodeId"], json!(m.codes.normal));
    // Seul le code change (même catégorie) : version incrémentée, valeur relue.
    corps["lines"][0]["vatCodeId"] = json!(m.codes.normal_bis);
    let (s, r) = put(&m.c, &format!("/api/v1/invoices/{id}"), corps).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["version"].as_i64().unwrap(), v0 + 1, "{r}");
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(g["lines"][0]["vatCodeId"], json!(m.codes.normal_bis));
    assert_eq!(g["lines"][0]["priceType"], "net");
}

// ---------------------------------------------------------------------------
// Années non servies (AC-9)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_annees_non_servies_gardent_l_ecriture_actuelle_avec_un_avertissement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    // Story 86-4a (AC-2, test 13) : la TDFN et le forfait convenus sont servis
    // (`documents_tdfn_e2e.rs`) ; en reçu, la raison est `received` pour toutes
    // les méthodes (mutation 5).
    for (methode, mode, raison) in [
        // Story 87-1a (AC-8) : la méthode effective en reçu est servie (codée,
        // puis différée) — `vat_received_e2e.rs`.
        (
            VatMethod::NetTaxRate,
            VatConsideration::Received,
            "received",
        ),
        (VatMethod::FlatRate, VatConsideration::Received, "received"),
    ] {
        sqlx::query(
            "UPDATE vat_years SET method = ?, consideration = ?, received_authorized_on = ?, \
             afc_reference = ? WHERE company_id = ? AND year = 2026",
        )
        .bind(methode.as_str())
        .bind(mode.as_str())
        .bind((mode == VatConsideration::Received).then(|| d(2025, 12, 1)))
        .bind((mode == VatConsideration::Received).then_some("Décision fictive"))
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
        let b = creer(
            &m,
            facture(
                &m,
                "2026-03-10",
                vec![
                    json!({ "description": "A", "quantity": "1", "unitPrice": "100",
                    "vatRate": "8.1", "vatCodeId": m.codes.normal }),
                ],
            ),
        )
        .await;
        let id = b["id"].as_i64().unwrap();
        let (s, v) = valider(&m, id).await;
        assert_eq!(s, 200, "{methode:?} {mode:?} : {v}");
        // M4 : aucune ligne codée en année non servie.
        let l = lignes_ecriture(&pool, v["journalEntryId"].as_i64().unwrap()).await;
        assert!(l.iter().all(|x| x.3.is_none()), "{l:?}");
        assert_eq!(
            v["warnings"],
            json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": raison } }])
        );
        let audit = trace(&pool, "invoice.validated", id).await;
        assert_eq!(audit["vatWarnings"], v["warnings"], "{audit}");
        // Le code est gardé sur la ligne.
        assert_eq!(v["lines"][0]["vatCodeId"], json!(m.codes.normal));
    }
    // Un code sain est exigé même en année non servie.
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(m.codes.normal_bis)
        .execute(&pool)
        .await
        .unwrap();
    let b = creer(
        &m,
        facture(
            &m,
            "2026-03-10",
            vec![
                json!({ "description": "A", "quantity": "1", "unitPrice": "100",
                "vatRate": "8.1", "vatCodeId": m.codes.normal_bis }),
            ],
        ),
    )
    .await;
    let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!((s, code_erreur(&v)), (400, "VAT_CODE_INACTIVE"), "{v}");
}

// ---------------------------------------------------------------------------
// Pièce `per_line` (C-4a-25) et arrondi (M13)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_piece_per_line_ecrit_une_base_par_ligne_sans_ecart_averti(pool: MySqlPool) {
    let m = monter(&pool).await;
    // Cinq lignes (la page du PDF d'une pièce codée en offre cinq avec le pied
    // complet — net, TVA, brut — depuis la Story 85-6 ; six avec l'ancien
    // récapitulatif) de 0.185 à 8,1 % : TVA par ligne 0.01 chacune, 0.05 en tout,
    // quand line_vat_amount (0.925, 8.1) vaut 0.07 — un écart de 0.02, au-delà
    // d'un centime : agrégées en une base, elles feraient avertir (M14).
    let lignes: Vec<Value> = (0..5)
        .map(|i| {
            json!({ "description": format!("L{i}"), "quantity": "1", "unitPrice": "0.185",
                "vatRate": "8.1", "vatCodeId": m.codes.normal })
        })
        .collect();
    let b = creer(&m, facture(&m, "2025-03-10", lignes)).await;
    let id = b["id"].as_i64().unwrap();
    sqlx::query("UPDATE invoices SET vat_rounding = 'per_line' WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["warnings"], json!([]), "{v}");
    let je = v["journalEntryId"].as_i64().unwrap();
    let l = lignes_ecriture(&pool, je).await;
    assert_eq!(
        l.iter().filter(|x| x.4.as_deref() == Some("base")).count(),
        5
    );
    assert_eq!(
        l.last().unwrap().2,
        dec!(0.05),
        "TVA par ligne sommée : {l:?}"
    );
    let audit = trace(&pool, "invoice.validated", id).await;
    assert!(audit.get("vatWarnings").is_none(), "{audit}");
    let audit_je = trace(&pool, "journal_entry.created", je).await;
    assert!(audit_je.get("vatWarnings").is_none(), "{audit_je}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_creance_codee_porte_le_total_arrondi(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    sqlx::query(
        "UPDATE company_invoice_settings SET round_to_5_centimes = TRUE WHERE company_id = ?",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let arrondi = kesh_db::test_fixtures::designate_rounding_account(&pool, cid)
        .await
        .unwrap();
    let b = creer(
        &m,
        facture(
            &m,
            "2025-03-10",
            vec![
                json!({ "description": "A", "quantity": "1", "unitPrice": "10.01",
                "vatRate": "8.1", "vatCodeId": m.codes.normal }),
            ],
        ),
    )
    .await;
    let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "{v}");
    let l = lignes_ecriture(&pool, v["journalEntryId"].as_i64().unwrap()).await;
    // Brut 10.82 (10.01 + 0.81), total 10.80 : créance première au total (M13).
    assert_eq!(l[0].1, dec!(10.80), "{l:?}");
    let last = l.last().unwrap();
    assert_eq!(
        (last.0, last.1, last.3),
        (arrondi, dec!(0.02), None),
        "{l:?}"
    );
    let debit: Decimal = l.iter().map(|x| x.1).sum();
    let credit: Decimal = l.iter().map(|x| x.2).sum();
    assert_eq!(debit, credit);
}

// ---------------------------------------------------------------------------
// Pays et numéro figés (AC-12)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn pays_et_numero_figes_et_avertissements_pays(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let etranger = client(&pool, cid, Some("FR"), Some("FR12345678901")).await;
    let mut corps = facture(
        &m,
        "2025-03-10",
        vec![
            json!({ "description": "A", "quantity": "1", "unitPrice": "100",
            "vatRate": "8.1", "vatCodeId": m.codes.normal }),
        ],
    );
    corps["contactId"] = json!(etranger);
    let b = creer(&m, corps).await;
    let cas_b = json!([{ "code": "VAT_CODE_COUNTRY_MISMATCH", "line": 1,
        "details": { "case": "foreign_customer_with_vat_number" } }]);
    assert_eq!(b["warnings"], cas_b, "{b}");
    let id = b["id"].as_i64().unwrap();
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["warnings"], cas_b);
    assert_eq!(v["supplyCountry"], "FR");
    assert_eq!(v["customerVatNumber"], "FR12345678901");
    // Une modification du contact ne change pas la facture.
    sqlx::query("UPDATE contacts SET address_country = 'DE', vat_number = NULL WHERE id = ?")
        .bind(etranger)
        .execute(&pool)
        .await
        .unwrap();
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(
        (g["supplyCountry"].clone(), g["customerVatNumber"].clone()),
        (json!("FR"), json!("FR12345678901"))
    );
    // La dévalidation les efface (même `UPDATE`).
    let (s, u) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/unvalidate"),
        json!({ "version": g["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{u}");
    assert!(
        u["supplyCountry"].is_null() && u["customerVatNumber"].is_null(),
        "{u}"
    );

    // Contact sans pays : `NULL`, aucun avertissement (M5).
    let b = creer(
        &m,
        facture(
            &m,
            "2025-03-10",
            vec![
                json!({ "description": "E", "quantity": "1", "unitPrice": "100",
                "vatRate": "0", "vatCodeId": m.codes.export }),
            ],
        ),
    )
    .await;
    assert_eq!(b["warnings"], json!([]));
    let (_, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert!(v["supplyCountry"].is_null(), "{v}");
    assert_eq!(v["warnings"], json!([]));
    // Exportation pour un client suisse, puis liechtensteinois : cas (a).
    for pays in ["CH", "LI"] {
        let local = client(&pool, cid, Some(pays), None).await;
        let mut corps = facture(
            &m,
            "2025-03-10",
            vec![
                json!({ "description": "E", "quantity": "1", "unitPrice": "100",
                "vatRate": "0", "vatCodeId": m.codes.export }),
            ],
        );
        corps["contactId"] = json!(local);
        let b = creer(&m, corps).await;
        assert_eq!(
            b["warnings"][0]["details"]["case"], "domestic_customer",
            "{pays} {b}"
        );
    }
    // Client liechtensteinois avec numéro, ligne imposable : aucun avertissement.
    let li = client(&pool, cid, Some("LI"), Some("LI12345")).await;
    let mut corps = facture(
        &m,
        "2025-03-10",
        vec![
            json!({ "description": "A", "quantity": "1", "unitPrice": "100",
            "vatRate": "8.1", "vatCodeId": m.codes.normal }),
        ],
    );
    corps["contactId"] = json!(li);
    let b = creer(&m, corps).await;
    assert_eq!(b["warnings"], json!([]), "{b}");
}

// ---------------------------------------------------------------------------
// Le gel (AC-10)
// ---------------------------------------------------------------------------

fn instantane_t1_2026() -> InstantaneDecompte {
    let e = EntreeFormulaire {
        reglage: ReglageAnnee {
            year: 2026,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
        periode: PeriodeCalendaire {
            numero: 1,
            du: d(2026, 1, 1),
            au: d(2026, 3, 31),
        },
        inscriptions: vec![Inscription {
            id: None,
            du: d(2024, 1, 1),
            au: None,
        }],
        lignes: Vec::new(),
        codes: HashMap::new(),
        taux: HashMap::new(),
        historique_des_taux: Vec::new(),
        aujourd_hui: d(2027, 1, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    };
    let entete = EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    };
    instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete)
        .unwrap()
        .0
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_gel_des_periodes_deposees_tient(pool: MySqlPool) {
    let m = monter(&pool).await;
    let s = &m.c.seeded;
    let ligne_codee = || {
        vec![
            json!({ "description": "A", "quantity": "1", "unitPrice": "100",
            "vatRate": "8.1", "vatCodeId": m.codes.normal }),
        ]
    };
    let b = creer(&m, facture(&m, "2026-02-10", ligne_codee())).await;
    let id = b["id"].as_i64().unwrap();
    let (st, v) = valider(&m, id).await;
    assert_eq!(st, 200, "{v}");
    let je = v["journalEntryId"].as_i64().unwrap();
    // Le T1 2026 déposé, comptant l'écriture de la facture.
    let instant: NaiveDateTime = d(2027, 1, 10).and_hms_opt(10, 0, 0).unwrap();
    let ligne = LigneInstantanee {
        journal_entry_id: je,
        journal_entry_line_id: 1,
        entry_number: 1,
        entry_date: d(2026, 2, 10),
        account_id: s.accounts["3000"],
        account_number: "3000".into(),
        vat_code_id: m.codes.normal,
        vat_code: "VN".into(),
        rate_category: Some("normal".into()),
        vat_role: VatLineRole::Base,
        line_amount: dec!(100),
        form_box: Some(303),
        rate: Some(dec!(8.1)),
        amount: dec!(0),
        base_amount: dec!(100),
    };
    let mut tx = pool.begin().await.unwrap();
    let r = vr::create_draft_in_tx(
        &mut tx,
        s.company_id,
        s.admin_user_id,
        instant,
        VatReturnKind::Initial,
        None,
        &instantane_t1_2026(),
        &[ligne],
    )
    .await
    .unwrap();
    vr::lock_for_filing_in_tx(&mut tx, s.company_id, r.id, r.version)
        .await
        .unwrap();
    vr::mark_filed_in_tx(&mut tx, s.company_id, r.id, s.admin_user_id, instant, None)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    // Une facture codée datée de la période déposée est refusée.
    let b2 = creer(&m, facture(&m, "2026-03-01", ligne_codee())).await;
    let (st, e) = valider(&m, b2["id"].as_i64().unwrap()).await;
    assert_eq!((st, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
    // La facture comptée ne se dévalide pas ; rien ne bouge.
    let (st, e) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/unvalidate"),
        json!({ "version": v["version"] }),
    )
    .await;
    assert_eq!((st, code_erreur(&e)), (409, "VAT_RETURN_FROZEN"), "{e}");
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(g["status"], "validated");
    assert_eq!(g["invoiceNumber"], v["invoiceNumber"]);
    assert_eq!(g["journalEntryId"], json!(je));
}

// ---------------------------------------------------------------------------
// L'article (AC-1, AC-2)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_article_code_son_taux_et_son_put(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    // Taux remplacé par celui du code (jour de Zurich), avertissement.
    let (s, p) = post(
        &m.c,
        "/api/v1/products",
        json!({ "name": "Service", "unitPrice": "50", "vatRate": "2.6", "vatCodeId": m.codes.normal }),
    )
    .await;
    assert_eq!(s, 201, "{p}");
    assert_eq!(dec_de(&p["vatRate"]), dec!(8.1));
    assert_eq!(
        p["warnings"],
        json!([{ "code": "VAT_RATE_FROM_CODE",
            "details": { "sent": 2.6, "applied": 8.1, "vatCodeId": m.codes.normal } }])
    );
    let id = p["id"].as_i64().unwrap();
    let v0 = p["version"].as_i64().unwrap();
    // Refus de genre et code inconnu.
    for (code_id, attendu) in [
        (m.codes.achat, "VAT_SALE_CODE_EXPECTED"),
        (m.codes.diminution, "VAT_SALE_CODE_EXPECTED"),
        (999_999_999, "VAT_CODE_NOT_FOUND"),
    ] {
        let (s, e) = post(
            &m.c,
            "/api/v1/products",
            json!({ "name": format!("X{code_id}"), "unitPrice": "1", "vatRate": "8.1",
                "vatCodeId": code_id }),
        )
        .await;
        assert_eq!((s, code_erreur(&e)), (400, attendu), "{e}");
        assert_eq!(e["error"]["details"]["vatCodeId"], json!(code_id));
    }
    let (s, e) = post(
        &m.c,
        "/api/v1/products",
        json!({ "name": "Brut", "unitPrice": "1", "vatRate": "8.1", "priceType": "gross" }),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (400, "PRICE_TYPE_NOT_SERVED"), "{e}");
    // `PUT` qui ne change que le code (même catégorie) : version incrémentée, audit (M17).
    let corps = |code: Option<i64>, version: i64| {
        let mut b = json!({ "name": "Service", "unitPrice": "50", "vatRate": "8.1",
            "version": version });
        if let Some(c) = code {
            b["vatCodeId"] = json!(c);
        }
        b
    };
    let (s, r) = put(
        &m.c,
        &format!("/api/v1/products/{id}"),
        corps(Some(m.codes.normal_bis), v0),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["version"].as_i64().unwrap(), v0 + 1);
    assert_eq!(r["vatCodeId"], json!(m.codes.normal_bis));
    let audit = trace(&pool, "product.updated", id).await;
    assert_eq!(
        audit["after"]["vatCodeId"],
        json!(m.codes.normal_bis),
        "{audit}"
    );
    // `PUT` identique : no-op.
    let (s, r) = put(
        &m.c,
        &format!("/api/v1/products/{id}"),
        corps(Some(m.codes.normal_bis), v0 + 1),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["version"].as_i64().unwrap(), v0 + 1);
    // Code inchangé puis désactivé : accepté (patron D4).
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(m.codes.normal_bis)
        .execute(&pool)
        .await
        .unwrap();
    let mut b = corps(Some(m.codes.normal_bis), v0 + 1);
    b["name"] = json!("Service renommé");
    let (s, r) = put(&m.c, &format!("/api/v1/products/{id}"), b).await;
    assert_eq!(s, 200, "{r}");
    // `PUT` sans `vatCodeId` efface le code ; sans `priceType` garde le type.
    let mut b = corps(None, v0 + 2);
    b["name"] = json!("Service renommé");
    let (s, r) = put(&m.c, &format!("/api/v1/products/{id}"), b).await;
    assert_eq!(s, 200, "{r}");
    assert!(r["vatCodeId"].is_null(), "{r}");
    assert_eq!(r["priceType"], "net");
    // Catégorie dont le seul taux est désactivé (`SansTaux`) : un taux
    // désactivé renvoyé reste refusé (89-7) ; un taux actif d'une autre
    // catégorie est accepté avec `VAT_RATE_MISSING_AT_DATE`.
    let special = code(&pool, cid, ("SP", "CH"), "sale", None, Some("special")).await;
    sqlx::query(
        "UPDATE vat_rates SET active = FALSE WHERE company_id = ? AND category = 'special'",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let (s, e) = post(
        &m.c,
        "/api/v1/products",
        json!({ "name": "Hôtel", "unitPrice": "1", "vatRate": "3.8", "vatCodeId": special }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "VAT_RATE_NOT_VALID_AT_DATE"),
        "{e}"
    );
    let (s, p) = post(
        &m.c,
        "/api/v1/products",
        json!({ "name": "Hôtel", "unitPrice": "1", "vatRate": "8.1", "vatCodeId": special }),
    )
    .await;
    assert_eq!(s, 201, "{p}");
    assert_eq!(
        p["warnings"],
        json!([{ "code": "VAT_RATE_MISSING_AT_DATE", "category": "special" }])
    );
    // Changer le code d'un article ne touche aucune facture existante (AC-2).
}

// ---------------------------------------------------------------------------
// Le contact (AC-11) et le réglage (AC-13)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_numero_tva_d_un_contact(pool: MySqlPool) {
    let m = monter(&pool).await;
    let corps = |numero: &str| {
        json!({ "contactType": "Entreprise", "name": format!("Client {numero}"),
            "isClient": true, "isSupplier": false, "vatNumber": numero })
    };
    let (s, c) = post(&m.c, "/api/v1/contacts", corps("CHE-109.322.551 MWST")).await;
    assert_eq!(s, 201, "{c}");
    assert_eq!(c["vatNumber"], "CHE109322551");
    let audit = trace(&pool, "contact.created", c["id"].as_i64().unwrap()).await;
    assert_eq!(audit["vatNumber"], "CHE109322551", "{audit}");
    let (s, c) = post(&m.c, "/api/v1/contacts", corps("fr 123 456")).await;
    assert_eq!(s, 201, "{c}");
    assert_eq!(c["vatNumber"], "FR123456");
    for (faux, raison) in [
        ("CHE-109.322.552", "swiss_format"),
        (&"A".repeat(21), "foreign_format"),
        ("X", "foreign_format"),
    ] {
        let (s, e) = post(&m.c, "/api/v1/contacts", corps(faux)).await;
        assert_eq!(
            (s, code_erreur(&e)),
            (400, "CONTACT_VAT_NUMBER_INVALID"),
            "{faux} {e}"
        );
        assert_eq!(
            e["error"]["details"],
            json!({ "field": "vatNumber", "reason": raison })
        );
        // Revue de code P1 (M1) : le message est celui du catalogue de la
        // cause, sans texte de `kesh-core` réinjecté.
        let cle = if raison == "swiss_format" {
            "error-contact-vat-number-invalid-swiss"
        } else {
            "error-contact-vat-number-invalid-foreign"
        };
        assert_eq!(
            e["error"]["message"],
            bundle().format(&test_config().locale, cle, None),
            "{faux}"
        );
    }
}

// ---------------------------------------------------------------------------
// Revue de code P1 — H1 (Q-4a-3) et M2
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_compte_de_tva_due_sans_le_role_est_refuse_en_le_nommant(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = creer(
        &m,
        facture(
            &m,
            "2025-03-10",
            vec![
                json!({ "description": "A", "quantity": "1", "unitPrice": "100",
                "vatRate": "8.1", "vatCodeId": m.codes.normal }),
            ],
        ),
    )
    .await;
    let id = b["id"].as_i64().unwrap();
    for (role, attendu) in [
        (None, Value::Null),
        (Some("ForeignVatPayable"), json!("ForeignVatPayable")),
    ] {
        sqlx::query("UPDATE accounts SET role = ? WHERE id = ?")
            .bind(role)
            .bind(m.c.tva_due)
            .execute(&pool)
            .await
            .unwrap();
        let (s, e) = valider(&m, id).await;
        assert_eq!(
            (s, code_erreur(&e)),
            (400, "DESIGNATED_ACCOUNT_WRONG_TYPE"),
            "{e}"
        );
        let r = &e["error"]["details"]["rejected"][0];
        assert_eq!(r["accountNumber"], "2200", "{e}");
        assert_eq!(r["setting"], "vatPayable", "{e}");
        assert_eq!(r["expectedRole"], "VatPayable", "{e}");
        // Revue de code P3 (L-2) : la clé est présente, à `null` sans rôle (l'index
        // serde rendrait `Null` pour une clé absente aussi).
        assert_eq!(
            r.as_object().unwrap().get("actualRole"),
            Some(&attendu),
            "{e}"
        );
        let message = e["error"]["message"].as_str().unwrap();
        assert!(message.contains("2200"), "le message nomme le compte : {e}");
        // Story 85-8b (AC-2) — la phrase d'action d'un refus de rôle parle du
        // rôle, jamais du « type » : dernière phrase (celle qui commence par
        // « Rien n’a été enregistré »).
        let action = message
            .rfind("Rien n’a été enregistré")
            .map(|i| &message[i..])
            .unwrap_or_else(|| panic!("phrase d'action absente : {e}"));
        assert!(action.contains("rôle"), "phrase d'action de rôle : {e}");
        assert!(
            !message.contains("bon type") && !message.contains("type d’origine"),
            "aucun conseil de type pour un refus de rôle : {e}"
        );
        // Rien n'est écrit, aucun numéro consommé.
        let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
        assert_eq!(g["status"], "draft");
        assert!(
            g["invoiceNumber"].is_null() && g["journalEntryId"].is_null(),
            "{g}"
        );
    }
    // Rôle rendu : la validation passe.
    sqlx::query("UPDATE accounts SET role = 'VatPayable' WHERE id = ?")
        .bind(m.c.tva_due)
        .execute(&pool)
        .await
        .unwrap();
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
}

/// Revue de code P2 (M-2) — le contrôle du rôle de la TVA due ne joue que pour
/// une année **servie** dont la facture **écrit de la TVA** : une année non servie,
/// une date non assujettie et une facture codée sans TVA passent avec un compte de
/// TVA due sans rôle ; un compte archivé garde son refus existant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_controle_du_role_ne_joue_que_pour_une_tva_codee_ecrite(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    sqlx::query("UPDATE accounts SET role = NULL WHERE id = ?")
        .bind(m.c.tva_due)
        .execute(&pool)
        .await
        .unwrap();
    let codee = |date: &str, code: i64, taux: &str| {
        facture(
            &m,
            date,
            vec![
                json!({ "description": "A", "quantity": "1", "unitPrice": "100",
                "vatRate": taux, "vatCodeId": code }),
            ],
        )
    };
    // Facture codée sans TVA (exportation) d'une année servie : passe.
    let b = creer(&m, codee("2025-03-10", m.codes.export, "0")).await;
    let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "sans TVA : {v}");
    // Année non servie (TDFN reçue, la seule depuis 86-4a et 87-1a) : passe,
    // écriture sans code.
    sqlx::query(
        "UPDATE vat_years SET method = 'net_tax_rate', consideration = 'received', received_authorized_on = '2025-12-01', \
         afc_reference = 'Décision fictive' WHERE company_id = ? AND year = 2026",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let b = creer(&m, codee("2026-03-10", m.codes.normal, "8.1")).await;
    let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "année non servie : {v}");
    // Revue de code P3 (L-3 c) : l'écriture d'une année non servie n'est pas codée.
    let l = lignes_ecriture(&pool, v["journalEntryId"].as_i64().unwrap()).await;
    assert!(
        l.iter().all(|x| x.3.is_none()),
        "écriture sans code : {l:?}"
    );
    // Date non assujettie (2023, avant l'inscription), facture sans code : passe.
    taux_2018_2023(&pool, cid).await;
    let b = creer(
        &m,
        facture(&m, "2023-03-10", vec![ligne("A", "100", "7.7")]),
    )
    .await;
    let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!(s, 200, "non assujettie : {v}");
    // Compte de TVA due archivé : le refus existant le nomme, avant celui du rôle.
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(m.c.tva_due)
        .execute(&pool)
        .await
        .unwrap();
    let b = creer(&m, codee("2025-03-10", m.codes.normal, "8.1")).await;
    let (s, e) = valider(&m, b["id"].as_i64().unwrap()).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "INACTIVE_OR_INVALID_ACCOUNTS"),
        "{e}"
    );
}

/// Une facture codée validée, son identifiant et sa version.
async fn codee_validee(m: &M, lignes: Vec<Value>, per_line: bool) -> (i64, Value) {
    let b = creer(m, facture(m, "2025-03-10", lignes)).await;
    let id = b["id"].as_i64().unwrap();
    if per_line {
        sqlx::query("UPDATE invoices SET vat_rounding = 'per_line' WHERE id = ?")
            .bind(id)
            .execute(&m.c.pool)
            .await
            .unwrap();
    }
    let (s, v) = valider(m, id).await;
    assert_eq!(s, 200, "{v}");
    assert!(
        lignes_ecriture(&m.c.pool, v["journalEntryId"].as_i64().unwrap())
            .await
            .iter()
            .any(|l| l.3.is_some()),
        "montage : écriture codée"
    );
    (id, v)
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_codee_se_regle_se_solde_s_avoue_et_se_devalide(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_discount_account_id = ? WHERE company_id = ?",
    )
    .bind(a["4000"])
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let normale = |prix: &str| {
        json!({ "description": "A", "quantity": "1", "unitPrice": prix, "vatRate": "8.1",
            "vatCodeId": m.codes.normal })
    };
    let export = json!({ "description": "E", "quantity": "1", "unitPrice": "50", "vatRate": "0",
        "vatCodeId": m.codes.export });
    let regler = |montant: &str, version: &Value| {
        json!({ "settlementType": "internal_account", "accountId": a["1000"],
            "amount": montant, "settledOn": "2025-04-15", "version": version })
    };

    let (normal, exp, tva_due) = (Some(m.codes.normal), Some(m.codes.export), m.c.tva_due);
    let base = |c: Option<i64>, g: i16| (c, Some("base".to_string()), Some(g));
    let impot = |c: Option<i64>, g: i16| (c, Some("tax".to_string()), Some(g));
    let sans = (None, None, None);
    // Revue de code P2 (M-1) : chaque écriture est lue — compte, débit, crédit,
    // code, rôle, groupe —, comparée en multiensemble (l'ordre est celui des
    // générateurs ; la créance première et l'arrondi dernier sont testés ailleurs).
    type Attendu = (
        i64,
        Decimal,
        Decimal,
        (Option<i64>, Option<String>, Option<i16>),
    );
    let ecriture = |je: i64| {
        let pool = pool.clone();
        async move {
            let mut l: Vec<Attendu> = lignes_ecriture(&pool, je)
                .await
                .into_iter()
                .map(|(c, d, k, code, role, g)| (c, d, k, (code, role, g)))
                .collect();
            l.sort();
            l
        }
    };
    let trie = |mut v: Vec<Attendu>| {
        v.sort();
        v
    };

    // Règlement partiel puis solde du reste (escompte, part de TVA).
    let (id, v) = codee_validee(&m, vec![normale("100")], false).await;
    assert_eq!(
        ecriture(v["journalEntryId"].as_i64().unwrap()).await,
        trie(vec![
            (a["1100"], dec!(108.10), dec!(0), sans.clone()),
            (a["3000"], dec!(0), dec!(100), base(normal, 1)),
            (tva_due, dec!(0), dec!(8.10), impot(normal, 1)),
        ]),
        "écriture de la vente"
    );
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        regler("90.00", &v["version"]),
    )
    .await;
    assert!(s == 200 || s == 201, "règlement : {r}");
    assert_eq!(
        ecriture(r["journalEntryId"].as_i64().unwrap()).await,
        trie(vec![
            (a["1000"], dec!(90), dec!(0), sans.clone()),
            (a["1100"], dec!(0), dec!(90), sans.clone()),
        ]),
        "écriture du règlement"
    );
    let (s, w) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/write-off"),
        json!({ "nature": "discount", "settledOn": "2025-04-16",
            "version": r["invoice"]["version"] }),
    )
    .await;
    assert_eq!(s, 200, "solde du reste : {w}");
    assert_eq!(dec_de(&w["invoice"]["amountDue"]), dec!(0), "{w}");
    // L'escompte de 18.10 TTC : la part de TVA (18.10 × 8,1 / 108,1 = 1.36) revient
    // au compte de TVA de la vente (85-1), le reste à la charge d'escompte. Story
    // 85-5 : la ligne de TVA hérite du code de la vente (base déclarée, groupe 1),
    // la nature reste sans code.
    assert_eq!(
        ecriture(w["journalEntryId"].as_i64().unwrap()).await,
        trie(vec![
            (a["4000"], dec!(16.74), dec!(0), sans.clone()),
            (tva_due, dec!(1.36), dec!(0), impot(normal, 1)),
            (a["1100"], dec!(0), dec!(18.10), sans.clone()),
        ]),
        "écriture du solde du reste"
    );

    // Avoir d'une facture à deux codes, puis d'une pièce `per_line`. Revue de code
    // P3 (L-3 a) : les lignes sont posées dans l'ordre INVERSE des identifiants
    // (exportation, puis normal) ; les groupes suivent les identifiants des codes.
    let cas = [
        (
            vec![export.clone(), normale("100")],
            false,
            trie(vec![
                (a["1100"], dec!(158.10), dec!(0), sans.clone()),
                (a["3000"], dec!(0), dec!(50), base(exp, 2)),
                (a["3000"], dec!(0), dec!(100), base(normal, 1)),
                (tva_due, dec!(0), dec!(8.10), impot(normal, 1)),
            ]),
        ),
        (
            vec![normale("0.185"), normale("0.185"), normale("0.185")],
            true,
            trie(vec![
                (a["1100"], dec!(0.585), dec!(0), sans.clone()),
                (a["3000"], dec!(0), dec!(0.185), base(normal, 1)),
                (a["3000"], dec!(0), dec!(0.185), base(normal, 1)),
                (a["3000"], dec!(0), dec!(0.185), base(normal, 1)),
                (tva_due, dec!(0), dec!(0.03), impot(normal, 1)),
            ]),
        ),
    ];
    // Groupes : un par code, dans l'ordre des identifiants (normal créé avant export).
    assert!(m.codes.normal < m.codes.export, "montage : ordre des codes");
    for (lignes, per_line, vente) in cas {
        let (id, v) = codee_validee(&m, lignes, per_line).await;
        let je_vente = v["journalEntryId"].as_i64().unwrap();
        assert_eq!(
            ecriture(je_vente).await,
            vente,
            "vente (per_line = {per_line})"
        );
        let (s, cn) = post(
            &m.c,
            "/api/v1/credit-notes",
            json!({ "invoiceId": id, "date": "2025-04-20" }),
        )
        .await;
        assert!(s == 200 || s == 201, "avoir (per_line = {per_line}) : {cn}");
        // L'avoir contre-passe la vente compte par compte (85-1) : chaque compte
        // de la vente est soldé par l'avoir ; les attributs de TVA de l'avoir
        // sont l'affaire de 85-5.
        let avoir = ecriture(cn["journalEntryId"].as_i64().unwrap()).await;
        let mut solde: std::collections::BTreeMap<i64, Decimal> = std::collections::BTreeMap::new();
        for (c, d, k, _) in vente.iter().chain(avoir.iter()) {
            *solde.entry(*c).or_default() += d - k;
        }
        assert!(
            solde.values().all(|s| s.is_zero()),
            "avoir (per_line = {per_line}) : {avoir:?} ne solde pas {vente:?}"
        );
    }

    // Règlement annulé, puis dévalidation.
    let (id, v) = codee_validee(&m, vec![normale("100")], false).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        regler("108.10", &v["version"]),
    )
    .await;
    assert!(s == 200 || s == 201, "règlement : {r}");
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
    let sid = liste[0]["id"].as_i64().unwrap();
    let (s, c) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "annulation du règlement : {c}");
    assert_eq!(
        ecriture(c["reversalJournalEntryId"].as_i64().unwrap()).await,
        trie(vec![
            (a["1000"], dec!(0), dec!(108.10), sans.clone()),
            (a["1100"], dec!(108.10), dec!(0), sans.clone()),
        ]),
        "contre-passation du règlement"
    );
    let je_vente = v["journalEntryId"].as_i64().unwrap();
    let (s, u) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/unvalidate"),
        json!({ "version": c["invoice"]["version"] }),
    )
    .await;
    assert_eq!(s, 200, "dévalidation : {u}");
    assert_eq!(u["status"], "draft");
    // L'écriture codée de la vente est supprimée, ses lignes avec elle.
    assert!(ecriture(je_vente).await.is_empty(), "écriture supprimée");
    // Le code reste posé sur la ligne du brouillon.
    assert_eq!(u["lines"][0]["vatCodeId"], json!(m.codes.normal));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_type_de_prix_par_defaut_des_reglages(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (s, g) = get(&m.c, "/api/v1/company/invoice-settings").await;
    assert_eq!(s, 200, "{g}");
    assert_eq!(g["defaultProductPriceType"], "net");
    let mut corps = g.clone();
    corps["defaultProductPriceType"] = json!("gross");
    let (s, e) = put(&m.c, "/api/v1/company/invoice-settings", corps).await;
    assert_eq!((s, code_erreur(&e)), (400, "PRICE_TYPE_NOT_SERVED"), "{e}");
    // Absent du corps : préservé.
    let mut corps = g.clone();
    corps
        .as_object_mut()
        .unwrap()
        .remove("defaultProductPriceType");
    corps["roundTo5Centimes"] = json!(true);
    let (s, r) = put(&m.c, "/api/v1/company/invoice-settings", corps).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["defaultProductPriceType"], "net");
}

// ---------------------------------------------------------------------------
// La route de proposition (AC-4)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_route_de_proposition_d_une_ligne_de_vente(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    defaut_du_compte(&pool, a["3000"], Some(m.codes.normal)).await;
    let (_, p) = post(
        &m.c,
        "/api/v1/products",
        json!({ "name": "Livre", "unitPrice": "20", "vatRate": "2.6", "vatCodeId": m.codes.reduit }),
    )
    .await;
    let pid = p["id"].as_i64().unwrap();
    let (s, r) = get(
        &m.c,
        &format!(
            "/api/v1/vat-codes/proposal?context=sale_document&productId={pid}&date=2025-03-10"
        ),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        (r["vatCodeId"].clone(), r["source"].clone()),
        (json!(m.codes.reduit), json!("article"))
    );
    // Sans `accountId` : le compte des réglages (3000) — même code que l'enregistrement.
    let (s, r) = get(
        &m.c,
        "/api/v1/vat-codes/proposal?context=sale_document&date=2025-03-10",
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        (r["vatCodeId"].clone(), r["source"].clone()),
        (json!(m.codes.normal), json!("account"))
    );
    let b = creer(
        &m,
        facture(&m, "2025-03-10", vec![ligne("A", "100", "8.1")]),
    )
    .await;
    assert_eq!(b["lines"][0]["vatCodeId"], r["vatCodeId"]);
    // Filtre de genre : un défaut d'achat n'est pas proposé en vente, il l'est sans contexte.
    defaut_du_compte(&pool, a["3000"], Some(m.codes.achat)).await;
    let (_, r) = get(
        &m.c,
        "/api/v1/vat-codes/proposal?context=sale_document&date=2025-03-10",
    )
    .await;
    assert!(r["vatCodeId"].is_null(), "{r}");
    let (_, r) = get(
        &m.c,
        &format!(
            "/api/v1/vat-codes/proposal?accountId={}&date=2025-03-10",
            a["3000"]
        ),
    )
    .await;
    assert_eq!(
        r["vatCodeId"],
        json!(m.codes.achat),
        "sans contexte, inchangé : {r}"
    );
    // Refus.
    for q in [
        format!("productId={pid}&accountId={}&date=2025-03-10", a["3000"]),
        "context=purchase_document&date=2025-03-10".to_string(),
        "date=2025-03-10".to_string(),
    ] {
        let (s, e) = get(&m.c, &format!("/api/v1/vat-codes/proposal?{q}")).await;
        assert_eq!((s, code_erreur(&e)), (400, "VALIDATION_ERROR"), "{q} {e}");
    }
    let (s, _) = get(
        &m.c,
        "/api/v1/vat-codes/proposal?context=sale_document&productId=999999999&date=2025-03-10",
    )
    .await;
    assert_eq!(s, 404);
}

// ---------------------------------------------------------------------------
// Story 87-8 — l'avis « statut TVA à confirmer » avant de valider
// ---------------------------------------------------------------------------

/// `POST …/validate` au corps brut, par l'administrateur ou par `cle`.
async fn valider_brut(m: &M, id: i64, corps: Option<&str>, cle: Option<&str>) -> (u16, Value) {
    let mut r =
        m.c.client
            .post(format!("{}/api/v1/invoices/{id}/validate", m.c.base_url))
            .bearer_auth(cle.unwrap_or(&m.c.admin));
    if let Some(corps) = corps {
        r = r
            .header("content-type", "application/json")
            .body(corps.to_string());
    }
    let r = r.send().await.unwrap();
    (r.status().as_u16(), r.json().await.unwrap())
}

const A_CONFIRMER: Option<&str> = Some(r#"{"acknowledgeVatStatus":false}"#);
const CONFIRME: Option<&str> = Some(r#"{"acknowledgeVatStatus":true}"#);

fn avis_tva(raison: &str, annee: i32, tva: &str) -> Value {
    json!({ "code": "VAT_STATUS_TO_CONFIRM",
        "details": { "reason": raison, "year": annee, "vatAmount": tva } })
}

/// La société n'est plus inscrite à la TVA, à aucune date.
async fn desinscrire(m: &M) {
    for table in ["vat_years", "vat_registrations"] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DELETE FROM {table} WHERE company_id = ?"
        )))
        .bind(m.c.seeded.company_id)
        .execute(&m.c.pool)
        .await
        .unwrap();
    }
}

async fn brouillon(m: &M, date: &str, taux: &str, code: Option<i64>) -> i64 {
    let mut l = ligne("A", "100", taux);
    l["vatCodeId"] = json!(code);
    creer(m, facture(m, date, vec![l])).await["id"]
        .as_i64()
        .unwrap()
}

/// Ce qu'un refus ne doit pas changer : la facture, ses comptes de ligne, le compteur
/// des numéros, les écritures et l'audit.
async fn etat_avant_validation(m: &M, id: i64) -> Value {
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    let n = async |sql: &str| -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(&m.c.pool)
            .await
            .unwrap()
    };
    json!([
        f["status"],
        f["version"],
        f["invoiceNumber"],
        f["lines"][0]["revenueAccountId"],
        n("SELECT CAST(COALESCE(SUM(next_number), 0) AS SIGNED) FROM invoice_number_sequences")
            .await,
        n("SELECT COUNT(*) FROM journal_entries").await,
        nombre_de_traces(&m.c.pool).await,
    ])
}

/// AC-0, AC-1, AC-3, AC-4 — TVA facturée hors inscription, puis année inscrite non
/// réglée (vente exclue, sans TVA, puis vente à 8,1 %) : `false` demande la
/// confirmation et n'écrit rien ; `true` valide, avertit et laisse sa trace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_statut_tva_se_confirme_avant_la_validation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let exclu = code(&pool, cid, ("EXCLU", "CH"), "sale", Some(230), None).await;
    let mut cas = vec![
        (
            brouillon(&m, "2027-03-10", "0", Some(exclu)).await,
            avis_tva("year_not_set", 2027, "0.00"),
        ),
        (
            brouillon(&m, "2027-03-11", "8.1", None).await,
            avis_tva("year_not_set", 2027, "8.10"),
        ),
    ];
    // Avant l'inscription de 2024.
    taux_2018_2023(&pool, cid).await;
    cas.push((
        brouillon(&m, "2023-03-10", "7.7", None).await,
        avis_tva("not_registered", 2023, "7.70"),
    ));
    for (id, avis) in cas {
        let avant = etat_avant_validation(&m, id).await;
        let (s, r) = valider_brut(&m, id, A_CONFIRMER, None).await;
        assert_eq!(
            (s, code_erreur(&r)),
            (409, "VAT_STATUS_TO_CONFIRM"),
            "{avis} : {r}"
        );
        assert_eq!(r["error"]["details"], avis["details"]);
        let (s, r) = valider_brut(&m, id, Some(r#"{"acknowledgeVatStatus":"oui"}"#), None).await;
        assert_eq!((s, code_erreur(&r)), (400, "VALIDATION_ERROR"), "{r}");
        assert_eq!(etat_avant_validation(&m, id).await, avant, "{avis}");
        let (s, v) = valider_brut(&m, id, CONFIRME, None).await;
        assert_eq!(s, 200, "{v}");
        assert_eq!(v["warnings"], json!([avis]));
        let audit = trace(&pool, "invoice.validated", id).await;
        assert_eq!(audit["vatWarnings"], json!([avis]), "{audit}");
        assert_eq!(audit["vatStatusAcknowledged"], true, "{audit}");
    }
}

/// AC-2, AC-4 — sans le booléen, rien n'est refusé : la facture se valide comme avant,
/// par une clé d'API aussi ; l'avis est à la réponse et à l'audit, sans accord.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sans_le_booleen_la_validation_avertit_seulement(pool: MySqlPool) {
    let m = monter(&pool).await;
    desinscrire(&m).await;
    let (cle, key_hash) = kesh_api::auth::api_key::generate_pat();
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::api_keys::create_in_tx(
        &mut tx,
        kesh_db::entities::NewApiKey {
            company_id: m.c.seeded.company_id,
            created_by_user_id: m.c.seeded.admin_user_id,
            name: "clé d'écriture".into(),
            key_hash,
            scope: kesh_db::entities::ApiKeyScope::ReadWrite,
            expires_at: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let avis = json!([avis_tva("not_registered", 2025, "8.10")]);
    let a = &m.c.seeded.accounts;
    for (corps, cle) in [
        (None, None),
        (Some(""), None),
        (Some("{}"), Some(cle.as_str())),
        (Some(r#"{"acknowledgeVatStatus":null}"#), None),
    ] {
        let id = brouillon(&m, "2025-03-10", "8.1", None).await;
        let (s, v) = valider_brut(&m, id, corps, cle).await;
        assert_eq!(s, 200, "{corps:?} : {v}");
        assert_eq!(v["warnings"], avis, "{corps:?}");
        let l = lignes_ecriture(&pool, v["journalEntryId"].as_i64().unwrap()).await;
        assert_eq!(
            l,
            vec![
                (a["1100"], dec!(108.10), dec!(0), None, None, None),
                (a["3000"], dec!(0), dec!(100), None, None, None),
                (m.c.tva_due, dec!(0), dec!(8.10), None, None, None),
            ]
        );
        let audit = trace(&pool, "invoice.validated", id).await;
        assert_eq!(audit["vatWarnings"], avis, "{audit}");
        assert!(audit.get("vatStatusAcknowledged").is_none(), "{audit}");
    }
}

/// AC-4, AC-6 — aucun avis ailleurs, et `true` n'y laisse aucune trace : société non
/// inscrite à 0 %, année réglée (effective, TDFN, reçu non servi). L'ordre des refus :
/// un code imposable hors inscription avant l'avis, l'exercice absent après lui.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aucun_avis_sans_objet_et_l_ordre_des_refus(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let sans_avis = async |id: i64, attendus: Value| {
        for corps in [A_CONFIRMER, CONFIRME] {
            let (s, v) = valider_brut(&m, id, corps, None).await;
            assert_eq!(s, 200, "{v}");
            assert_eq!(v["warnings"], attendus);
            let audit = trace(&pool, "invoice.validated", id).await;
            assert!(audit.get("vatStatusAcknowledged").is_none(), "{audit}");
            assert_eq!(
                audit.get("vatWarnings").is_some(),
                attendus != json!([]),
                "{audit}"
            );
            if corps == A_CONFIRMER {
                let (s, r) = post(
                    &m.c,
                    &format!("/api/v1/invoices/{id}/unvalidate"),
                    json!({ "version": v["version"] }),
                )
                .await;
                assert_eq!(s, 200, "{r}");
            }
        }
    };
    let id = brouillon(&m, "2025-03-10", "8.1", Some(m.codes.normal)).await;
    sans_avis(id, json!([])).await;
    passer_en_tdfn(&pool, cid, 2025).await;
    let id = brouillon(&m, "2025-03-11", "0", Some(m.codes.export)).await;
    sans_avis(id, json!([])).await;
    sqlx::query(
        "UPDATE vat_years SET consideration = 'received', received_authorized_on = '2024-12-01', \
         afc_reference = 'Décision fictive' WHERE company_id = ? AND year = 2025",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let id = brouillon(&m, "2025-03-12", "8.1", Some(m.codes.normal)).await;
    let non_codee =
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "received" } }]);
    sans_avis(id, non_codee).await;

    // Exercice absent (2035) : l'avis d'abord, le refus de l'exercice ensuite.
    let id = brouillon(&m, "2035-03-10", "0", None).await;
    for (corps, attendu) in [
        (A_CONFIRMER, (409, "VAT_STATUS_TO_CONFIRM")),
        (CONFIRME, (400, "FISCAL_YEAR_INVALID")),
    ] {
        let (s, r) = valider_brut(&m, id, corps, None).await;
        assert_eq!((s, code_erreur(&r)), attendu, "{r}");
    }

    let codee = brouillon(&m, "2025-03-10", "8.1", Some(m.codes.normal)).await;
    let a_zero = brouillon(&m, "2025-03-10", "0", None).await;
    desinscrire(&m).await;
    let (s, r) = valider_brut(&m, codee, A_CONFIRMER, None).await;
    assert_eq!(
        (s, code_erreur(&r)),
        (400, "VAT_CODE_NOT_REGISTERED"),
        "{r}"
    );
    sans_avis(a_zero, json!([])).await;
}
