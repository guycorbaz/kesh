//! Story 86-4a (Epic 86, TVA-6) — les documents d'une année au taux de la dette
//! fiscale nette (TDFN) ou au taux forfaitaire, **par HTTP** : facture écrite
//! TVA comprise contre son code d'activité, sans ligne de TVA (AC-3 à AC-8),
//! parité des totaux avec la méthode effective, ligne sans code refusée ; avoir
//! et solde selon la forme de la vente (AC-12 à AC-15) ; fiche d'une facture
//! validée (`saleForm`, `saleHasActivityCode`, AC-22) ; taux légal au PDF,
//! jamais le taux net (AC-10, test 28). Codes créés par genre, chiffre,
//! catégorie et activité (jamais par un nom du jeu suisse). Fixtures fictives.
//! Pré-requis : MariaDB démarré.

mod common;

use std::collections::BTreeMap;

use common::tva::*;
use kesh_core::accounting::vat_lines::{LangueTaux, format_vat_rate};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

/// Les codes : deux codes d'activité (normal, réduit ; méthodes TDFN et
/// forfait), deux codes de vente de la méthode effective seule, une
/// exportation (220, trois méthodes).
struct Codes {
    act_normal: i64,
    act_reduit: i64,
    eff_normal: i64,
    eff_reduit: i64,
    export: i64,
}

struct M {
    c: Ctx,
    codes: Codes,
    client: i64,
    activite: i64,
    /// Compte de produit des escomptes et pertes (`3800`, produit).
    nature: i64,
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

/// Un code de vente ; `activite` le fait code d'activité (méthodes TDFN et
/// forfait seulement), sinon il vaut pour `effective` seule, ou pour les trois
/// méthodes si `toutes`.
async fn code_de_vente(
    pool: &MySqlPool,
    cid: i64,
    nom: &str,
    categorie: Option<&str>,
    form_box: Option<i16>,
    activite: Option<i64>,
    toutes: bool,
) -> i64 {
    let (eff, tdfn) = match (activite, toutes) {
        (Some(_), _) => (false, true),
        (None, true) => (true, true),
        (None, false) => (true, false),
    };
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
         rate_category, valid_effective, valid_net_tax_rate, valid_flat_rate, activity_id) \
         VALUES (?, 'CH', ?, 'Libellé fictif', 'sale', ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(cid)
    .bind(nom)
    .bind(form_box)
    .bind(categorie)
    .bind(eff)
    .bind(tdfn)
    .bind(tdfn)
    .bind(activite)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Société assujettie dès 2024 : 2024 effective, **2025 en TDFN** (convenu,
/// semestriel), 2026 effective ; TVA due désignée ; arrondi à 5 centimes
/// désactivé ; escompte et perte sur un compte de produit `3800`.
async fn monter(pool: &MySqlPool) -> M {
    let c = setup(pool).await;
    let cid = c.seeded.company_id;
    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, cid)
        .await
        .unwrap();
    let nature: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '3800', 'Escomptes fictifs', 'Revenue') RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_discount_account_id = ?, default_bad_debt_account_id = ? WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(nature)
    .bind(nature)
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
            (
                2025,
                kesh_core::accounting::vat_codes::VatMethod::NetTaxRate,
                kesh_core::accounting::vat_settings::VatPeriodicity::HalfYearly,
                kesh_core::accounting::vat_settings::VatConsideration::Agreed,
            ),
            effective_trimestrielle(2026),
        ],
    )
    .await;
    let activite: i64 = sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '12345', 'Activité fictive') RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    let codes = Codes {
        act_normal: code_de_vente(pool, cid, "AN", Some("normal"), None, Some(activite), false)
            .await,
        act_reduit: code_de_vente(
            pool,
            cid,
            "AR",
            Some("reduced"),
            None,
            Some(activite),
            false,
        )
        .await,
        eff_normal: code_de_vente(pool, cid, "EN", Some("normal"), None, None, false).await,
        eff_reduit: code_de_vente(pool, cid, "ER", Some("reduced"), None, None, false).await,
        export: code_de_vente(pool, cid, "EX", None, Some(220), None, true).await,
    };
    let client: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Client fictif SA', TRUE, FALSE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    // Story 86-3 (AC-5) : le taux net de l'activité pour 2025 (6,2), sans quoi chaque
    // écriture d'activité de 2025 porterait `VAT_NET_RATE_MISSING`.
    sqlx::query(
        "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate) \
         VALUES (?, ?, 2025, 'net_tax_rate', 6.2)",
    )
    .bind(cid)
    .bind(activite)
    .execute(pool)
    .await
    .unwrap();
    M {
        c,
        codes,
        client,
        activite,
        nature,
    }
}

fn ligne(code: Option<i64>, prix: &str, taux: &str) -> Value {
    let mut l = json!({ "description": "Prestation fictive", "quantity": "1",
        "unitPrice": prix, "vatRate": taux });
    if let Some(c) = code {
        l["vatCodeId"] = json!(c);
    }
    l
}

async fn brouillon(m: &M, date: &str, lignes: Vec<Value>) -> i64 {
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": date, "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    b["id"].as_i64().unwrap()
}

async fn valider(m: &M, id: i64) -> (u16, Value) {
    post(&m.c, &format!("/api/v1/invoices/{id}/validate"), json!({})).await
}

/// Une facture créée et validée : `(id, réponse de la validation)`.
async fn facture(m: &M, date: &str, lignes: Vec<Value>) -> (i64, Value) {
    let id = brouillon(m, date, lignes).await;
    let (s, v) = valider(m, id).await;
    assert_eq!(s, 200, "{v}");
    (id, v)
}

async fn avoir(m: &M, id: i64, date: &str) -> (u16, Value) {
    post(
        &m.c,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": date }),
    )
    .await
}

async fn version(m: &M, id: i64) -> Value {
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    g["version"].clone()
}

async fn regler(m: &M, id: i64, montant: &str, date: &str) {
    let v = version(m, id).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": montant, "settledOn": date, "version": v }),
    )
    .await;
    assert!(s == 200 || s == 201, "règlement : {r}");
}

async fn solder(m: &M, id: i64, nature: &str, date: &str) -> (u16, Value) {
    let v = version(m, id).await;
    post(
        &m.c,
        &format!("/api/v1/invoices/{id}/write-off"),
        json!({ "nature": nature, "settledOn": date, "version": v }),
    )
    .await
}

/// Une ligne d'écriture : `(compte, débit, crédit, code, rôle, groupe)`.
type Ligne = (
    i64,
    Decimal,
    Decimal,
    Option<i64>,
    Option<String>,
    Option<i16>,
);

async fn lignes(pool: &MySqlPool, entry_id: i64) -> Vec<Ligne> {
    let brutes: Vec<Ligne> = sqlx::query_as(
        "SELECT account_id, debit, credit, vat_code_id, vat_role, vat_group \
         FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(entry_id)
    .fetch_all(pool)
    .await
    .unwrap();
    brutes
        .into_iter()
        .map(|(a, d, c, x, r, g)| (a, d.normalize(), c.normalize(), x, r, g))
        .collect()
}

fn je(v: &Value) -> i64 {
    v["journalEntryId"]
        .as_i64()
        .or_else(|| v["journalEntry"]["entry"]["id"].as_i64())
        .unwrap_or_else(|| panic!("écriture : {v}"))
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

fn soldes_par_compte_et_code(a: &[Ligne], b: &[Ligne]) -> BTreeMap<(i64, Option<i64>), Decimal> {
    let mut s = BTreeMap::new();
    for (compte, debit, credit, code, ..) in a.iter().chain(b) {
        *s.entry((*compte, *code)).or_insert(Decimal::ZERO) += debit - credit;
    }
    s.retain(|_, v| !v.is_zero());
    s
}

fn base(compte: i64, credit: Decimal, code: i64, groupe: i16) -> Ligne {
    (
        compte,
        Decimal::ZERO,
        credit,
        Some(code),
        Some("base".into()),
        Some(groupe),
    )
}

fn simple(compte: i64, debit: Decimal, credit: Decimal) -> Ligne {
    (compte, debit, credit, None, None, None)
}

async fn changer_annee(m: &M, year: i32, method: &str, consideration: &str) {
    let recu = consideration == "received";
    sqlx::query(
        "UPDATE vat_years SET method = ?, consideration = ?, received_authorized_on = ?, \
         afc_reference = ? WHERE company_id = ? AND year = ?",
    )
    .bind(method)
    .bind(consideration)
    .bind(recu.then(|| d(year - 1, 12, 1)))
    .bind(recu.then_some("Décision fictive"))
    .bind(m.c.seeded.company_id)
    .bind(year)
    .execute(&m.c.pool)
    .await
    .unwrap();
    // Story 86-3 (AC-5) : le taux net de l'année suit la méthode, faute de quoi
    // l'écriture porterait `VAT_NET_RATE_METHOD_MISMATCH`.
    if method != "effective" {
        sqlx::query("UPDATE vat_net_rates SET method = ? WHERE company_id = ? AND year = ?")
            .bind(method)
            .bind(m.c.seeded.company_id)
            .bind(year)
            .execute(&m.c.pool)
            .await
            .unwrap();
    }
}

// ---------------------------------------------------------------------------
// Facture (AC-3 à AC-8, AC-22 ; tests 7, 8, 9, 12)
// ---------------------------------------------------------------------------

/// Tests 7, 8, 9 et 12 ; mutations 1, 2, 4, 9 — la facture d'une année en TDFN
/// s'écrit TVA comprise contre ses codes d'activité, sans ligne de TVA ; la
/// créance est celle de la même facture en méthode effective ; aucun compte de
/// TVA due n'est exigé ; le taux forfaitaire suit la même branche. La fiche
/// rend `saleForm` et `saleHasActivityCode` (AC-22).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_tdfn_sans_ligne_de_tva_et_parite(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    let tdfn = vec![
        ligne(Some(m.codes.act_normal), "100", "8.1"),
        ligne(Some(m.codes.act_reduit), "50", "2.6"),
    ];
    let id_brouillon = brouillon(&m, "2025-03-10", tdfn.clone()).await;
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id_brouillon}")).await;
    assert!(g.get("saleForm").is_none(), "brouillon : {g}");
    assert!(g.get("saleHasActivityCode").is_none(), "brouillon : {g}");
    let (s, v) = valider(&m, id_brouillon).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["warnings"], json!([]), "{v}");
    let l = lignes(&pool, je(&v)).await;
    assert_eq!(
        l,
        vec![
            simple(a["1100"], dec!(159.4), dec!(0)),
            base(a["3000"], dec!(108.1), m.codes.act_normal, 1),
            base(a["3000"], dec!(51.3), m.codes.act_reduit, 2),
        ],
        "test 7 : bases TVA comprise, aucune ligne de TVA"
    );
    assert!(l.iter().all(|x| x.0 != m.c.tva_due));
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id_brouillon}")).await;
    assert_eq!(g["saleForm"], "tdfn", "{g}");
    assert_eq!(g["saleHasActivityCode"], true, "{g}");

    // Test 8 : la même facture en méthode effective (2024).
    let (id_eff, v_eff) = facture(
        &m,
        "2024-03-10",
        vec![
            ligne(Some(m.codes.eff_normal), "100", "8.1"),
            ligne(Some(m.codes.eff_reduit), "50", "2.6"),
        ],
    )
    .await;
    let l_eff = lignes(&pool, je(&v_eff)).await;
    assert_eq!(l_eff[0], l[0], "même créance");
    let (_, g_eff) = get(&m.c, &format!("/api/v1/invoices/{id_eff}")).await;
    for champ in ["totalTtc", "amountDue"] {
        assert_eq!(
            dec_de(&g_eff[champ]),
            dec_de(&g[champ]),
            "{champ} : {g_eff} / {g}"
        );
    }
    assert_eq!(g_eff["saleForm"], "separate_vat", "{g_eff}");
    assert_eq!(g_eff["saleHasActivityCode"], false, "{g_eff}");

    // Test 9 : aucun compte de TVA due désigné, la validation réussit.
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = NULL \
         WHERE company_id = ?",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let (_, v) = facture(&m, "2025-04-10", tdfn.clone()).await;
    assert_eq!(lignes(&pool, je(&v)).await.len(), 3);

    // Test 12 : le taux forfaitaire écrit la même facture (mutation 4).
    changer_annee(&m, 2025, "flat_rate", "agreed").await;
    let (_, v) = facture(&m, "2025-05-10", tdfn).await;
    assert_eq!(
        lignes(&pool, je(&v)).await,
        vec![
            simple(a["1100"], dec!(159.4), dec!(0)),
            base(a["3000"], dec!(108.1), m.codes.act_normal, 1),
            base(a["3000"], dec!(51.3), m.codes.act_reduit, 2),
        ]
    );
}

/// Tests 10 et 11 ; mutation 6 — à une date en TDFN, une ligne chiffrée sans
/// code est refusée à la validation (`VAT_CODE_REQUIRED`, ligne nommée, rien
/// d'écrit, brouillon libre) ; un code de la seule méthode effective est refusé
/// (`VAT_CODE_NOT_VALID_FOR_METHOD`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_tdfn_ligne_sans_code_ou_code_effective_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = brouillon(
        &m,
        "2025-03-10",
        vec![
            ligne(Some(m.codes.act_normal), "100", "8.1"),
            ligne(None, "20", "8.1"),
        ],
    )
    .await;
    let ecritures_avant: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (s, v) = valider(&m, id).await;
    assert_eq!((s, code_erreur(&v)), (400, "VAT_CODE_REQUIRED"), "{v}");
    assert_eq!(v["error"]["details"]["lines"][0]["position"], 2, "{v}");
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(g["status"], "draft");
    assert!(g["invoiceNumber"].is_null(), "aucun numéro consommé : {g}");
    let ecritures_apres: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(ecritures_avant, ecritures_apres);

    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": "2025-03-10",
            "lines": [ligne(Some(m.codes.eff_normal), "100", "8.1")] }),
    )
    .await;
    if s == 201 {
        let (s, v) = valider(&m, b["id"].as_i64().unwrap()).await;
        assert_eq!(
            (s, code_erreur(&v)),
            (400, "VAT_CODE_NOT_VALID_FOR_METHOD"),
            "{v}"
        );
    } else {
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "VAT_CODE_NOT_VALID_FOR_METHOD"),
            "{b}"
        );
    }
}

// ---------------------------------------------------------------------------
// Avoir (AC-12, AC-13 ; tests 15, 16, 17, 25)
// ---------------------------------------------------------------------------

/// Tests 15 et 16 ; mutations 1, 12, 16 — l'avoir d'une vente en TDFN daté de
/// l'année en TDFN : miroir ligne par ligne (codes recopiés, montants TVA
/// comprise relus), aucune ligne de TVA, aucun `SALE_VAT_NOT_FOUND` ; les deux
/// écritures s'annulent compte par compte et code par code. Contre-épreuve :
/// une base retouchée après coup (Σ des bases ≠ créance − arrondi) rend `409`.
/// (a') une vente d'exportations seules : miroir codé, aucun avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_tdfn_annule_compte_par_compte_et_code_par_code(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(
        &m,
        "2025-03-10",
        vec![
            ligne(Some(m.codes.act_normal), "100", "8.1"),
            ligne(Some(m.codes.act_reduit), "50", "2.6"),
        ],
    )
    .await;
    let vente = lignes(&pool, je(&v)).await;
    let (s, cn) = avoir(&m, id, "2025-04-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]), "{cn}");
    let ecriture = lignes(&pool, je(&cn)).await;
    assert!(soldes_par_compte_et_code(&vente, &ecriture).is_empty());
    assert!(
        ecriture
            .iter()
            .all(|l| l.4.as_deref() != Some("tax") && l.0 != m.c.tva_due)
    );
    assert!(ecriture.iter().any(|l| l.3 == Some(m.codes.act_normal)));

    // Contre-épreuve (test 16) : une base retouchée.
    let (id, v) = facture(
        &m,
        "2025-03-11",
        vec![ligne(Some(m.codes.act_normal), "100", "8.1")],
    )
    .await;
    sqlx::query(
        "UPDATE journal_entry_lines SET credit = credit + 1 WHERE entry_id = ? AND vat_role = 'base'",
    )
    .bind(je(&v))
    .execute(&pool)
    .await
    .unwrap();
    let (s, cn) = avoir(&m, id, "2025-04-20").await;
    assert_eq!((s, code_erreur(&cn)), (409, "SALE_VAT_NOT_FOUND"), "{cn}");

    // (a') Exportations seules (code sans catégorie, trois méthodes).
    let (id, v) = facture(
        &m,
        "2025-03-12",
        vec![ligne(Some(m.codes.export), "300", "0")],
    )
    .await;
    let vente = lignes(&pool, je(&v)).await;
    let (s, cn) = avoir(&m, id, "2025-04-21").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]), "{cn}");
    assert!(soldes_par_compte_et_code(&vente, &lignes(&pool, je(&cn)).await).is_empty());
    // La même vente, avoir daté d'une année effective : miroir codé de l'Epic 85.
    let (id, v) = facture(
        &m,
        "2025-03-13",
        vec![ligne(Some(m.codes.export), "300", "0")],
    )
    .await;
    let vente = lignes(&pool, je(&v)).await;
    let (s, cn) = avoir(&m, id, "2026-01-21").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]), "{cn}");
    assert!(soldes_par_compte_et_code(&vente, &lignes(&pool, je(&cn)).await).is_empty());
}

/// Tests 17 et 25 ; mutations 10, 20, 25 — la forme de la vente décide :
/// (b1) vente effective codée, avoir daté de l'année en TDFN : repli sans code,
/// TVA contre-passée, `sale_method_differs` (`separate_vat`) ; (b2) vente non
/// codée de l'année en TDFN : même repli, jamais un `500` ; (c) vente en TDFN à
/// code d'activité, avoir daté (i) d'une année effective (iii bis : en reçu),
/// (iii) d'une année en TDFN reçue, (ii) d'une date non assujettie : miroir des bases sans code, sans ligne
/// de TVA ; avertissement selon la sortie.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_vente_de_forme_differente(pool: MySqlPool) {
    let m = monter(&pool).await;
    // (b1)
    let (id, v) = facture(
        &m,
        "2024-11-10",
        vec![ligne(Some(m.codes.eff_normal), "100", "8.1")],
    )
    .await;
    let vente = lignes(&pool, je(&v)).await;
    let (s, cn) = avoir(&m, id, "2025-02-10").await;
    assert_eq!(s, 201, "{cn}");
    let attendu = json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": {
        "reason": "sale_method_differs", "documentMethod": "net_tax_rate",
        "saleForm": "separate_vat", "invoiceId": id } }]);
    assert_eq!(cn["warnings"], attendu, "{cn}");
    let audit = trace(&pool, "credit_note.created", cn["id"].as_i64().unwrap()).await;
    assert_eq!(audit["vatWarnings"], attendu, "{audit}");
    let ecriture = lignes(&pool, je(&cn)).await;
    assert!(ecriture.iter().all(|l| l.3.is_none()), "{ecriture:?}");
    let tva: Decimal = vente
        .iter()
        .chain(&ecriture)
        .filter(|l| l.0 == m.c.tva_due)
        .map(|l| l.1 - l.2)
        .sum();
    assert_eq!(tva, Decimal::ZERO, "compte de TVA due soldé");

    // (b2) Vente non codée validée dans l'année en TDFN (branche de l'Epic 85).
    let id = brouillon(&m, "2025-03-10", vec![ligne(None, "100", "8.1")]).await;
    valider_sans_codes(&pool, m.c.seeded.company_id, id, m.c.seeded.admin_user_id).await;
    let (s, cn) = avoir(&m, id, "2025-04-10").await;
    assert_eq!(s, 201, "(b2) : {cn}");
    assert_eq!(
        cn["warnings"][0]["details"]["reason"], "sale_method_differs",
        "{cn}"
    );

    // (c)(i) Vente en TDFN, avoir daté d'une année effective.
    let mut ventes = Vec::new();
    for jour in 10..15 {
        let (id, v) = facture(
            &m,
            &format!("2025-06-{jour}"),
            vec![ligne(Some(m.codes.act_normal), "100", "8.1")],
        )
        .await;
        ventes.push((id, lignes(&pool, je(&v)).await));
    }
    let attendu_c = |cn: &Value, vente: &[Ligne]| {
        assert!(
            vente.iter().all(|l| l.4.as_deref() != Some("tax")),
            "vente en TDFN"
        );
        cn["id"].as_i64().unwrap()
    };
    let (id, vente) = &ventes[0];
    let (s, cn) = avoir(&m, *id, "2026-01-15").await;
    assert_eq!(s, 201, "(c)(i) : {cn}");
    attendu_c(&cn, vente);
    assert_eq!(
        cn["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": {
            "reason": "sale_method_differs", "documentMethod": "effective",
            "saleForm": "tdfn", "invoiceId": id } }])
    );
    let ecriture = lignes(&pool, je(&cn)).await;
    assert!(ecriture.iter().all(|l| l.3.is_none()), "{ecriture:?}");
    assert!(ecriture.iter().all(|l| l.0 != m.c.tva_due));
    // Le miroir sans code annule la vente compte par compte (montants TVA
    // comprise relus).
    let comptes: BTreeMap<i64, Decimal> =
        vente
            .iter()
            .chain(&ecriture)
            .fold(BTreeMap::new(), |mut s, l| {
                *s.entry(l.0).or_default() += l.1 - l.2;
                s
            });
    assert!(comptes.values().all(|v| v.is_zero()), "{comptes:?}");

    // (c)(iii bis) Année effective en reçu, servie (87-1a) : comme en convenu.
    changer_annee(&m, 2026, "effective", "received").await;
    let (id, vente) = &ventes[4];
    let (s, cn) = avoir(&m, *id, "2026-01-16").await;
    assert_eq!(s, 201, "(c)(iii bis) : {cn}");
    attendu_c(&cn, vente);
    let raison = &cn["warnings"][0]["details"]["reason"];
    assert_eq!(raison, "sale_method_differs", "{cn}");

    // (c)(iii) TDFN reçue, non servie : la raison du reçu prime.
    changer_annee(&m, 2026, "net_tax_rate", "received").await;
    let (id, vente) = &ventes[1];
    let (s, cn) = avoir(&m, *id, "2026-01-16").await;
    assert_eq!(s, 201, "(c)(iii) : {cn}");
    attendu_c(&cn, vente);
    assert_eq!(
        cn["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "received" } }])
    );
    // Le solde du cas (c) (test 18, `solde_vente_de_forme_differente`) : aucune
    // correction de TVA, la nature au montant entier sans code.
    let (id, _) = &ventes[3];
    let (s, w) = solder(&m, *id, "discount", "2026-01-18").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"][0]["details"]["reason"], "received", "{w}");
    let l = lignes(&pool, je(&w)).await;
    assert!(
        l.iter().all(|x| x.3.is_none() && x.0 != m.c.tva_due),
        "{l:?}"
    );
    assert!(l.contains(&simple(m.nature, dec!(108.1), dec!(0))), "{l:?}");
    let audit = trace(&pool, "invoice.written_off", *id).await;
    assert_eq!(audit["write_off_vat"], json!([]), "{audit}");

    // (c)(ii) Date non assujettie : aucun avertissement (C-4a-13).
    changer_annee(&m, 2026, "effective", "agreed").await;
    sqlx::query("UPDATE vat_registrations SET registered_to = '2025-12-31' WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (id, vente) = &ventes[2];
    let (s, cn) = avoir(&m, *id, "2026-01-17").await;
    assert_eq!(s, 201, "(c)(ii) : {cn}");
    attendu_c(&cn, vente);
    assert_eq!(cn["warnings"], json!([]), "{cn}");
}

// ---------------------------------------------------------------------------
// Solde (AC-14 ; test 18)
// ---------------------------------------------------------------------------

/// Test 18 ; mutations 7, 15, 21 — l'escompte d'une vente en TDFN : le montant
/// soldé réparti entre les codes au prorata TVA comprise relu sur la vente (plus
/// fort reste), une ligne de débit par code sur la nature, aucune ligne de TVA,
/// `write_off_vat` = `[]` ; une nature de type charge : ligne sans code,
/// `expense_nature_account`, solde écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_tdfn_escompte_par_code_sans_tva(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    let lignes_tdfn = vec![
        ligne(Some(m.codes.act_normal), "100", "8.1"),
        ligne(Some(m.codes.act_reduit), "50", "2.6"),
    ];
    let (id, _) = facture(&m, "2025-03-10", lignes_tdfn.clone()).await;
    regler(&m, id, "59.40", "2025-04-01").await;
    let (s, w) = solder(&m, id, "discount", "2025-04-10").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]), "{w}");
    // 100 × 108.10 / 159.40 = 67.8168… ; 100 × 51.30 / 159.40 = 32.1832…
    assert_eq!(
        lignes(&pool, je(&w)).await,
        vec![
            (
                m.nature,
                dec!(67.82),
                dec!(0),
                Some(m.codes.act_normal),
                Some("base".into()),
                Some(1)
            ),
            (
                m.nature,
                dec!(32.18),
                dec!(0),
                Some(m.codes.act_reduit),
                Some("base".into()),
                Some(2)
            ),
            simple(a["1100"], dec!(0), dec!(100)),
        ]
    );
    let audit = trace(&pool, "invoice.written_off", id).await;
    assert_eq!(audit["write_off_vat"], json!([]), "C-4-7 : {audit}");

    // Nature de type charge.
    sqlx::query(
        "UPDATE company_invoice_settings SET default_discount_account_id = ? WHERE company_id = ?",
    )
    .bind(a["4000"])
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let (id, _) = facture(&m, "2025-03-11", lignes_tdfn).await;
    let (s, w) = solder(&m, id, "discount", "2025-04-11").await;
    assert_eq!(s, 200, "mutation 15 : {w}");
    assert_eq!(
        w["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED",
            "details": { "reason": "expense_nature_account" } }])
    );
    assert_eq!(
        lignes(&pool, je(&w)).await,
        vec![
            simple(a["4000"], dec!(159.4), dec!(0)),
            simple(a["1100"], dec!(0), dec!(159.4)),
        ]
    );
}

// ---------------------------------------------------------------------------
// Le taux légal, jamais le taux net (AC-6, AC-10 ; test 28)
// ---------------------------------------------------------------------------

/// Test 28 ; mutation 28 — le taux net de l'activité (6,2) existe pour l'année ;
/// la ligne, le pied et le PDF portent le taux légal (8,1), sous la forme du
/// formateur unique ; ni « TDFN » ni « taux net » sur le document remis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_tdfn_ligne_au_taux_legal_jamais_au_taux_net(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    // Le montage du PDF (patron de `pdf_pied_mentions_e2e.rs`) : un dossier des
    // documents, un compte bancaire principal, l'adresse du client.
    let documents = tempfile::Builder::new()
        .prefix("kesh-pdf-86-4a-")
        .tempdir()
        .expect("dossier des documents");
    let mut state = etat(&pool, None);
    let mut config = (*state.config).clone();
    config.documents_dir = documents.path().to_string_lossy().to_string();
    state.config = std::sync::Arc::new(config);
    m.c.base_url = servir(state).await;
    let corps: Value =
        m.c.client
            .post(format!("{}/api/v1/auth/login", m.c.base_url))
            .json(&json!({ "username": "admin", "password": TEST_ADMIN_PASSWORD }))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
    m.c.admin = corps["accessToken"].as_str().expect("jeton").to_string();
    kesh_db::repositories::bank_accounts::upsert_primary(
        &pool,
        kesh_db::entities::bank_account::NewBankAccount {
            company_id: m.c.seeded.company_id,
            bank_name: "Banque fictive".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: Some("CH4431999123000889012".into()),
            is_primary: true,
        },
    )
    .await
    .unwrap();
    sqlx::query(
        "UPDATE contacts SET address_street = 'Rue fictive', address_building = '1', \
         address_postal_code = '1000', address_city = 'Lausanne', address_country = 'CH' \
         WHERE id = ?",
    )
    .bind(m.client)
    .execute(&pool)
    .await
    .unwrap();
    // Le taux net 6,2 de 2025 est posé par le montage (Story 86-3).
    // Montants hors de la suite « 6,2 » : 1 000.00 et 81.00.
    let (id, v) = facture(
        &m,
        "2025-03-10",
        vec![ligne(Some(m.codes.act_normal), "1000", "8.1")],
    )
    .await;
    assert_eq!(dec_de(&v["lines"][0]["vatRate"]), dec!(8.1), "{v}");
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    for l in g["lines"].as_array().unwrap() {
        assert_ne!(dec_de(&l["vatRate"]), dec!(6.2), "{g}");
    }
    let par_taux = g["footer"]["vatByRate"].as_array().unwrap();
    assert_eq!(par_taux.len(), 1, "{g}");
    assert_eq!(dec_de(&par_taux[0]["rate"]), dec!(8.1), "{g}");
    let resp =
        m.c.client
            .get(format!("{}/api/v1/invoices/{id}/pdf", m.c.base_url))
            .bearer_auth(&m.c.admin)
            .send()
            .await
            .unwrap();
    let statut = resp.status();
    let octets = resp.bytes().await.unwrap().to_vec();
    assert_eq!(statut, 200, "{}", String::from_utf8_lossy(&octets));
    let texte = kesh_qrbill::empreinte::textes(&octets)
        .into_iter()
        .map(|(_, _, t)| t)
        .collect::<Vec<_>>()
        .join("|");
    let legal = format_vat_rate(&dec!(8.1), LangueTaux::Fr);
    assert!(texte.contains(&legal), "« {legal} » absent : {texte}");
    let net = format_vat_rate(&dec!(6.2), LangueTaux::Fr);
    assert!(!texte.contains(&net), "taux net imprimé : {texte}");
    assert!(
        !texte.contains("TDFN") && !texte.contains("taux net"),
        "{texte}"
    );
}

// ---------------------------------------------------------------------------
// La proposition (AC-9 ; test 6, non-régression de 85-4a)
// ---------------------------------------------------------------------------

/// Test 6 — à une date en TDFN, l'article au code de vente **réduit** (méthode
/// effective) propose l'équivalent réduit (source `article`), non le défaut du
/// compte au taux normal ; le défaut du compte est traduit (source
/// `equivalence`) ; sans équivalent, le rang article est sauté ; en méthode
/// effective, le code de l'article est rendu tel quel. Aucun code de
/// production n'est écrit pour ce test.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposition_article_en_tdfn(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    for (code, equivalent) in [
        (m.codes.eff_normal, m.codes.act_normal),
        (m.codes.eff_reduit, m.codes.act_reduit),
    ] {
        sqlx::query(
            "INSERT INTO vat_code_equivalences (code_id, method, equivalent_code_id) \
             VALUES (?, 'net_tax_rate', ?)",
        )
        .bind(code)
        .bind(equivalent)
        .execute(&pool)
        .await
        .unwrap();
    }
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(m.codes.eff_normal)
        .bind(a["3000"])
        .execute(&pool)
        .await
        .unwrap();
    let (s, p) = post(
        &m.c,
        "/api/v1/products",
        json!({ "name": "Livre", "unitPrice": "20", "vatRate": "2.6",
            "vatCodeId": m.codes.eff_reduit }),
    )
    .await;
    assert!(s == 200 || s == 201, "{p}");
    let pid = p["id"].as_i64().unwrap();
    let proposer = |date: &str, produit: Option<i64>| {
        let mut q = format!("/api/v1/vat-codes/proposal?context=sale_document&date={date}");
        if let Some(pid) = produit {
            q.push_str(&format!("&productId={pid}"));
        }
        q
    };
    let (s, r) = get(&m.c, &proposer("2025-03-10", Some(pid))).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        (r["vatCodeId"].clone(), r["source"].clone()),
        (json!(m.codes.act_reduit), json!("article")),
        "{r}"
    );
    let (_, r) = get(&m.c, &proposer("2025-03-10", None)).await;
    assert_eq!(
        (r["vatCodeId"].clone(), r["source"].clone()),
        (json!(m.codes.act_normal), json!("equivalence")),
        "{r}"
    );
    // Année effective : le code de l'article, tel quel.
    let (_, r) = get(&m.c, &proposer("2024-03-10", Some(pid))).await;
    assert_eq!(
        (r["vatCodeId"].clone(), r["source"].clone()),
        (json!(m.codes.eff_reduit), json!("article")),
        "{r}"
    );
    // Sans équivalent pour la méthode : le rang article est sauté.
    sqlx::query("DELETE FROM vat_code_equivalences WHERE code_id = ?")
        .bind(m.codes.eff_reduit)
        .execute(&pool)
        .await
        .unwrap();
    let (_, r) = get(&m.c, &proposer("2025-03-10", Some(pid))).await;
    assert_eq!(r["vatCodeId"], json!(m.codes.act_normal), "{r}");
}

// ---------------------------------------------------------------------------
// Revue de code P1 (HIGH-1, MEDIUM-2, LOW-5)
// ---------------------------------------------------------------------------

/// Revue de code P1, HIGH-1 — un repli de l'étape 4 (code d'activité désactivé
/// depuis la vente : `code_unusable`) sur l'avoir d'une vente en TDFN écrit le
/// miroir recoupé **sans code**, TVA comprise : la créance est créditée du brut,
/// la vente et l'avoir s'annulent compte par compte — jamais l'écriture hors taxe
/// d'avant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_tdfn_repli_de_l_etape_4_sans_code(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(
        &m,
        "2025-03-10",
        vec![ligne(Some(m.codes.act_normal), "100", "8.1")],
    )
    .await;
    let vente = lignes(&pool, je(&v)).await;
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(m.codes.act_normal)
        .execute(&pool)
        .await
        .unwrap();
    let (s, cn) = avoir(&m, id, "2025-04-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(
        cn["warnings"][0]["details"]["reason"], "code_unusable",
        "{cn}"
    );
    let ecriture = lignes(&pool, je(&cn)).await;
    assert!(ecriture.iter().all(|l| l.3.is_none()), "{ecriture:?}");
    let a = m.c.seeded.accounts.clone();
    assert!(
        ecriture.contains(&simple(a["1100"], dec!(0), dec!(108.1))),
        "créance créditée TVA comprise : {ecriture:?}"
    );
    let mut comptes: BTreeMap<i64, Decimal> = BTreeMap::new();
    for l in vente.iter().chain(&ecriture) {
        *comptes.entry(l.0).or_default() += l.1 - l.2;
    }
    assert!(comptes.values().all(|v| v.is_zero()), "{comptes:?}");
}

/// Test 22 (AC-25) — la méthode est celle de **la société du document** : une
/// autre société, inscrite en méthode effective la même année, ne change pas
/// l'écriture TDFN de la première ; un code d'activité de l'autre société est
/// introuvable dans la première (`VAT_CODE_NOT_FOUND`) ; inversement, la
/// première repassée en effective écrit sa TVA, quelle que soit l'autre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn multi_societe_methode_de_la_societe_du_document(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    inscrire(
        &pool,
        autre,
        d(2024, 1, 1),
        &[effective_trimestrielle(2025)],
    )
    .await;
    let activite_b: i64 = sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '54321', 'Activité fictive B') RETURNING id",
    )
    .bind(autre)
    .fetch_one(&pool)
    .await
    .unwrap();
    let code_b = code_de_vente(
        &pool,
        autre,
        "BN",
        Some("normal"),
        None,
        Some(activite_b),
        false,
    )
    .await;
    let (_, v) = facture(
        &m,
        "2025-03-10",
        vec![ligne(Some(m.codes.act_normal), "100", "8.1")],
    )
    .await;
    assert_eq!(
        lignes(&pool, je(&v)).await,
        vec![
            simple(a["1100"], dec!(108.1), dec!(0)),
            base(a["3000"], dec!(108.1), m.codes.act_normal, 1),
        ]
    );
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": "2025-03-10",
            "lines": [ligne(Some(code_b), "100", "8.1")] }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (400, "VAT_CODE_NOT_FOUND"), "{b}");
    // Revue de code P2, LOW-2 — cloisonnement : la facture de la première
    // société, demandée avec un jeton de l'autre, n'est pas rendue, et ni
    // `saleForm` ni `saleHasActivityCode` ne fuient.
    let id_a = v["id"].as_i64().unwrap();
    let jeton_b = forge_jwt(m.c.seeded.admin_user_id, "Admin", autre);
    let (s, r) = get_avec(
        &m.c,
        &m.c.base_url,
        &jeton_b,
        &format!("/api/v1/invoices/{id_a}"),
    )
    .await;
    // Revue de code P3, LOW-3 : la société vient du jeton (`Claims.company_id`),
    // la facture est lue sous elle — absente, donc `404 NOT_FOUND`.
    assert_eq!(s, 404, "{r}");
    assert!(
        r.get("saleForm").is_none() && r.get("saleHasActivityCode").is_none(),
        "{r}"
    );
    // La première société en méthode effective, l'autre en TDFN.
    changer_annee(&m, 2025, "effective", "agreed").await;
    sqlx::query(
        "UPDATE vat_years SET method = 'net_tax_rate', periodicity = 'half_yearly' \
         WHERE company_id = ? AND year = 2025",
    )
    .bind(autre)
    .execute(&pool)
    .await
    .unwrap();
    let (_, v) = facture(
        &m,
        "2025-03-11",
        vec![ligne(Some(m.codes.eff_normal), "100", "8.1")],
    )
    .await;
    let l = lignes(&pool, je(&v)).await;
    assert!(
        l.iter()
            .any(|x| x.0 == m.c.tva_due && x.4.as_deref() == Some("tax")),
        "{l:?}"
    );
}

/// Test 23 (AC-21 ; revue de code P2, LOW-1) — les documents validés avant la
/// TDFN (branche de l'Epic 85, sans code) ne sont ni relus ni réécrits : deux
/// factures F1 et F2 et une facture fournisseur G1 validées dans une année
/// encore non servie, puis l'année passée en TDFN ; l'avoir **de F1** et le solde
/// **de F2** (cas (b2)) écrivent leurs propres écritures, une facture fournisseur
/// G2 est validée en TDFN ; les écritures de F1, F2 et G1 sont identiques (en-tête,
/// lignes, attributs), aucune ligne ajoutée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn documents_valides_avant_inchanges(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    let cid = m.c.seeded.company_id;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ?, \
         default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(m.c.impot_prealable)
    .bind(a["2000"])
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let fournisseur: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Fournisseur fictif SA', FALSE, TRUE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let piece = |numero: &str, date: &str| {
        json!({ "contactId": fournisseur, "supplierInvoiceNumber": numero, "invoiceDate": date,
            "dueDate": null, "lines": [{ "description": "Fourniture", "quantity": "1",
            "unitPrice": "100.00", "vatRate": "8.1", "expenseAccountId": a["4000"] }] })
    };
    let valider_piece = |b: Value| {
        let c = &m.c;
        async move {
            let (s, v) = post(
                c,
                &format!("/api/v1/supplier-invoices/{}/validate", b["id"]),
                json!({ "version": b["version"] }),
            )
            .await;
            assert_eq!(s, 200, "{v}");
            v["purchaseJournalEntryId"]
                .as_i64()
                .expect("écriture d'achat")
        }
    };
    // L'année 2025 en TDFN et en contre-prestations reçues (non servie) : les
    // documents s'écrivent comme avant l'Epic 85, sans code.
    changer_annee(&m, 2025, "net_tax_rate", "received").await;
    let mut entrees = Vec::new();
    let mut factures = Vec::new();
    for jour in ["2025-02-10", "2025-02-11"] {
        let id = brouillon(&m, jour, vec![ligne(None, "100", "8.1")]).await;
        let (s, v) = valider(&m, id).await;
        assert_eq!(s, 200, "{v}");
        entrees.push(je(&v));
        factures.push(id);
    }
    let (s, g1) = post(&m.c, "/api/v1/supplier-invoices", piece("G1", "2025-02-12")).await;
    assert_eq!(s, 201, "{g1}");
    entrees.push(valider_piece(g1).await);
    type Entete = (i64, chrono::NaiveDate, i32);
    let photo = |pool: MySqlPool, entrees: Vec<i64>| async move {
        let mut r = Vec::new();
        for entree in entrees {
            let entete: Entete =
                sqlx::query_as("SELECT id, entry_date, version FROM journal_entries WHERE id = ?")
                    .bind(entree)
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            r.push((entete, lignes(&pool, entree).await));
        }
        r
    };
    let avant = photo(pool.clone(), entrees.clone()).await;
    assert!(avant[0].1.iter().all(|l| l.3.is_none()), "{avant:?}");
    // Passage en TDFN, puis l'avoir de F1, le solde de F2, G2 en TDFN.
    changer_annee(&m, 2025, "net_tax_rate", "agreed").await;
    let (s, cn) = avoir(&m, factures[0], "2025-03-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(
        cn["warnings"][0]["details"]["reason"], "sale_method_differs",
        "{cn}"
    );
    let (s, w) = solder(&m, factures[1], "discount", "2025-03-21").await;
    assert_eq!(s, 200, "{w}");
    let (s, g2) = post(&m.c, "/api/v1/supplier-invoices", piece("G2", "2025-03-22")).await;
    assert_eq!(s, 201, "{g2}");
    valider_piece(g2).await;
    assert_eq!(photo(pool.clone(), entrees).await, avant);
}

/// Le T1 2026 déposé (patron de `diminutions_codees_e2e.rs`), aucune ligne
/// comptée : le gel de la période suffit.
async fn deposer_t1_2026(m: &M) {
    use kesh_core::accounting::vat_form::{
        EntreeFormulaire, PeriodeCalendaire, calculer_formulaire,
    };
    use kesh_core::accounting::vat_returns::{EnteteFige, VatReturnKind, instantane_du_formulaire};
    use kesh_core::accounting::vat_settings::{Inscription, ReglageAnnee};
    use kesh_db::repositories::vat_returns as vr;
    use std::collections::HashMap;
    let e = EntreeFormulaire {
        reglage: ReglageAnnee {
            year: 2026,
            method: kesh_core::accounting::vat_codes::VatMethod::Effective,
            periodicity: kesh_core::accounting::vat_settings::VatPeriodicity::Quarterly,
            consideration: kesh_core::accounting::vat_settings::VatConsideration::Agreed,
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
        activites: HashMap::new(),
        taux_nets: HashMap::new(),
    };
    let entete = EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    };
    let instantane = instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete)
        .unwrap()
        .0;
    let s = &m.c.seeded;
    let instant = d(2027, 1, 10).and_hms_opt(10, 0, 0).unwrap();
    let mut tx = m.c.pool.begin().await.unwrap();
    let r = vr::create_draft_in_tx(
        &mut tx,
        s.company_id,
        s.admin_user_id,
        instant,
        VatReturnKind::Initial,
        None,
        &instantane,
        &[],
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
}

/// Test 24 (AC-20, mutation 22) — une facture, un avoir (cas (a)) et un solde
/// (escompte, cas (a)) de la branche en TDFN datés d'une période déposée sont
/// refusés `409 VAT_PERIOD_FILED`, rien d'écrit, aucun numéro consommé ; le repli
/// de l'étape 4 (HIGH-1) non plus ne contourne pas le gel ; contre-épreuve :
/// l'avoir daté d'une période ouverte passe. (Verdict du gel existant à la
/// release, constaté et non garanti par 86-4a.)
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn documents_tdfn_periode_deposee_refuses(pool: MySqlPool) {
    let m = monter(&pool).await;
    changer_annee(&m, 2026, "net_tax_rate", "agreed").await;
    let lignes_tdfn = vec![ligne(Some(m.codes.act_normal), "100", "8.1")];
    let (id_avoir, _) = facture(&m, "2026-01-10", lignes_tdfn.clone()).await;
    let (id_solde, _) = facture(&m, "2026-01-11", lignes_tdfn.clone()).await;
    let brouillon_id = brouillon(&m, "2026-03-10", lignes_tdfn).await;
    deposer_t1_2026(&m).await;
    let compter = |table: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
                "SELECT COUNT(*) FROM {table}"
            )))
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    let ecritures = compter("journal_entries").await;
    let (s, v) = valider(&m, brouillon_id).await;
    assert_eq!((s, code_erreur(&v)), (409, "VAT_PERIOD_FILED"), "{v}");
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{brouillon_id}")).await;
    assert!(g["invoiceNumber"].is_null(), "aucun numéro consommé : {g}");
    let (s, cn) = avoir(&m, id_avoir, "2026-03-15").await;
    assert_eq!((s, code_erreur(&cn)), (409, "VAT_PERIOD_FILED"), "{cn}");
    let (s, w) = solder(&m, id_solde, "discount", "2026-03-15").await;
    assert_eq!((s, code_erreur(&w)), (409, "VAT_PERIOD_FILED"), "{w}");
    // Le repli de l'étape 4 (code désactivé) : le gel est jugé avant le repli.
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(m.codes.act_normal)
        .execute(&pool)
        .await
        .unwrap();
    let (s, cn) = avoir(&m, id_avoir, "2026-03-16").await;
    assert_eq!((s, code_erreur(&cn)), (409, "VAT_PERIOD_FILED"), "{cn}");
    assert_eq!(compter("journal_entries").await, ecritures, "rien d'écrit");
    assert_eq!(compter("credit_notes").await, 0);
    // Contre-épreuve : daté d'une période ouverte, l'avoir passe.
    sqlx::query("UPDATE vat_codes SET active = TRUE WHERE id = ?")
        .bind(m.codes.act_normal)
        .execute(&pool)
        .await
        .unwrap();
    let (s, cn) = avoir(&m, id_avoir, "2026-04-15").await;
    assert_eq!(s, 201, "{cn}");
}

/// Revue de code P1, LOW-5 — en TDFN, le rôle du compte de TVA due désigné n'est
/// pas jugé (aucune ligne de TVA écrite) : un compte de mauvais rôle n'empêche pas
/// la validation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_tdfn_compte_de_tva_due_de_mauvais_role_non_juge(pool: MySqlPool) {
    let m = monter(&pool).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(m.c.impot_prealable)
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let (_, v) = facture(
        &m,
        "2025-03-10",
        vec![ligne(Some(m.codes.act_normal), "100", "8.1")],
    )
    .await;
    assert_eq!(lignes(&pool, je(&v)).await.len(), 2);
}

/// Revue de code P2, MEDIUM-1 et LOW-6 — une vente TDFN **sans TVA comprise**
/// (bases à codes sans catégorie : exportations seules, aucune TVA ; règle de la
/// story 86-4c, AC-7) dont l'écriture a été retouchée (son miroir
/// ne se recoupe plus) : refusé dans une année en méthode effective, convenue ou
/// reçue ; ailleurs hors de la TDFN, l'avoir se replie sur l'écriture d'avant,
/// exacte (HT = TTC), jamais un `500` — en TDFN reçue (`ReplierSignale`, raison
/// `received`) comme à une date non assujettie (`ReplierSansAvertissement`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_tdfn_sans_activite_miroir_non_recoupe_se_replie(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    let mut ventes = Vec::new();
    for jour in ["2025-03-10", "2025-03-11"] {
        let (id, v) = facture(&m, jour, vec![ligne(Some(m.codes.export), "300", "0")]).await;
        // L'écriture de vente retouchée : la base ne vaut plus la créance.
        sqlx::query(
            "UPDATE journal_entry_lines SET credit = credit + 1 \
             WHERE entry_id = ? AND vat_role = 'base'",
        )
        .bind(je(&v))
        .execute(&pool)
        .await
        .unwrap();
        ventes.push(id);
    }
    let attendu = vec![
        simple(a["1100"], dec!(0), dec!(300)),
        simple(a["3000"], dec!(300), dec!(0)),
    ];
    // Méthode effective : année servie en reçu (87-1a) comme en convenu, donc même
    // refus d'une écriture de vente retouchée ; rien d'écrit.
    for mode in ["agreed", "received"] {
        changer_annee(&m, 2026, "effective", mode).await;
        let avant = nombre_d_ecritures(&pool).await;
        let (s, r) = avoir(&m, ventes[0], "2026-01-15").await;
        assert_eq!(
            (s, code_erreur(&r)),
            (409, "SALE_VAT_NOT_FOUND"),
            "{mode} : {r}"
        );
        assert_eq!(nombre_d_ecritures(&pool).await, avant, "{mode}");
    }
    // TDFN reçue (la méthode effective en reçu est servie, 87-1a) :
    // `ReplierSignale`.
    changer_annee(&m, 2026, "net_tax_rate", "received").await;
    let (s, cn) = avoir(&m, ventes[0], "2026-01-15").await;
    assert_eq!(s, 201, "reçu : {cn}");
    assert_eq!(
        cn["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "received" } }])
    );
    assert_eq!(lignes(&pool, je(&cn)).await, attendu);
    // Date non assujettie : `ReplierSansAvertissement`.
    changer_annee(&m, 2026, "effective", "agreed").await;
    sqlx::query("UPDATE vat_registrations SET registered_to = '2025-12-31' WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, cn) = avoir(&m, ventes[1], "2026-01-16").await;
    assert_eq!(s, 201, "non assujettie : {cn}");
    assert_eq!(cn["warnings"], json!([]), "{cn}");
    assert_eq!(lignes(&pool, je(&cn)).await, attendu);
}

// ---------------------------------------------------------------------------
// Story 86-4c — une ligne de vente imposable sans activité, en TDFN
// ---------------------------------------------------------------------------

/// Un code de vente imposable (catégorie normale, sans chiffre) valide pour les
/// trois méthodes et **sans activité** : l'état d'un code créé avant l'Epic 86,
/// importé ou restauré (86-4c, origine (a), (b)).
async fn code_taxe_sans_activite(m: &M) -> i64 {
    code_de_vente(
        &m.c.pool,
        m.c.seeded.company_id,
        "TS",
        Some("normal"),
        None,
        None,
        true,
    )
    .await
}

async fn nombre_d_ecritures(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Story 86-4c, test 2 ; mutations M1, M5 — à une date en TDFN (puis au taux
/// forfaitaire), convenu, la ligne 2 d'une facture porte un code de vente
/// imposable sans activité : `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `details`
/// exacts (`reason: "activity_missing"`), message qui nomme le code et le chemin ;
/// la facture reste brouillon, aucune écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_tdfn_ligne_taxee_sans_activite_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let ts = code_taxe_sans_activite(&m).await;
    for methode in ["net_tax_rate", "flat_rate"] {
        changer_annee(&m, 2025, methode, "agreed").await;
        let id = brouillon(
            &m,
            "2025-03-10",
            vec![
                ligne(Some(m.codes.act_normal), "100", "8.1"),
                ligne(Some(ts), "50", "8.1"),
            ],
        )
        .await;
        let avant = nombre_d_ecritures(&pool).await;
        let (s, v) = valider(&m, id).await;
        assert_eq!(
            (s, code_erreur(&v)),
            (400, "VAT_CODE_NOT_VALID_FOR_METHOD"),
            "{methode} : {v}"
        );
        assert_eq!(
            v["error"]["details"],
            json!({ "line": 2, "vatCodeId": ts, "vatCode": "TS",
                "reason": "activity_missing" }),
            "{methode} : {v}"
        );
        // Les marques d'isolation de Fluent, s'il y en a, ne comptent pas.
        let message = v["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .replace(['\u{2068}', '\u{2069}'], "");
        assert!(message.contains("« TS »"), "{message}");
        assert!(message.contains("Paramètres → Codes TVA"), "{message}");
        let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
        assert_eq!(g["status"], "draft", "{g}");
        assert_eq!(nombre_d_ecritures(&pool).await, avant, "rien d'écrit");
    }
}

/// Story 86-4c (revue de code P1, LOW-4 ; C-4c-3) — l'ordre du refus : (i) deux
/// lignes sans activité, la **première** est nommée ; (ii) une ligne sans
/// activité (1) et une ligne refusée par un rang 1 à 7 (2, code de la seule
/// méthode effective) : le refus de la pré-passe passe avant, ligne 2, sans
/// `reason`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_tdfn_ordre_des_refus_sans_activite(pool: MySqlPool) {
    let m = monter(&pool).await;
    let ts = code_taxe_sans_activite(&m).await;
    let id = brouillon(
        &m,
        "2025-03-10",
        vec![
            ligne(Some(m.codes.act_normal), "100", "8.1"),
            ligne(Some(ts), "50", "8.1"),
            ligne(Some(ts), "20", "8.1"),
        ],
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(
        (s, code_erreur(&v)),
        (400, "VAT_CODE_NOT_VALID_FOR_METHOD"),
        "{v}"
    );
    assert_eq!(v["error"]["details"]["line"], 2, "première ligne : {v}");
    assert_eq!(v["error"]["details"]["reason"], "activity_missing", "{v}");

    // (ii) La ligne 2 porte un code désactivé après le brouillon (rang 2).
    let id = brouillon(
        &m,
        "2025-03-11",
        vec![
            ligne(Some(ts), "50", "8.1"),
            ligne(Some(m.codes.act_reduit), "100", "2.6"),
        ],
    )
    .await;
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(m.codes.act_reduit)
        .execute(&pool)
        .await
        .unwrap();
    let (s, v) = valider(&m, id).await;
    assert_eq!(
        (s, code_erreur(&v)),
        (400, "VAT_CODE_INACTIVE"),
        "la pré-passe d'abord : {v}"
    );
    assert_eq!(v["error"]["details"]["line"], 2, "{v}");
    assert!(v["error"]["details"].get("reason").is_none(), "{v}");
}

/// Story 86-4c, test 3 ; mutations M2, M3, M4 — où le refus ne s'applique pas :
/// le même code à une date effective, en TDFN reçu (l'écriture de l'Epic 85,
/// `received`) ; une exportation (220) sans activité et un code d'activité en
/// TDFN convenu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_ligne_taxee_sans_activite_admise_hors_tdfn_convenue(pool: MySqlPool) {
    let m = monter(&pool).await;
    let ts = code_taxe_sans_activite(&m).await;
    // Date effective.
    let (_, v) = facture(&m, "2024-03-10", vec![ligne(Some(ts), "100", "8.1")]).await;
    assert_eq!(v["warnings"], json!([]), "{v}");
    // TDFN convenue : exportation sans activité et code d'activité, validés.
    let (_, v) = facture(
        &m,
        "2025-03-10",
        vec![
            ligne(Some(m.codes.act_normal), "100", "8.1"),
            ligne(Some(m.codes.export), "40", "0"),
        ],
    )
    .await;
    assert_eq!(v["warnings"], json!([]), "{v}");
    // TDFN reçue : non servie, l'écriture non codée de l'Epic 85.
    changer_annee(&m, 2025, "net_tax_rate", "received").await;
    let (_, v) = facture(&m, "2025-03-11", vec![ligne(Some(ts), "100", "8.1")]).await;
    assert_eq!(
        v["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "received" } }]),
        "{v}"
    );
}

/// Story 86-4c, tests 5 et 6 ; mutations M6, M7 — une vente en TDFN écrite TVA
/// comprise dont le code a perdu son activité (C-4c-7 : l'état d'un code importé
/// ou restauré). L'avoir hors de la TDFN (i), le repli de l'étape 4 en TDFN (ii)
/// et l'avoir à une date non assujettie (iii) écrivent le miroir de la vente sans
/// code, créance créditée TVA comprise, aucune ligne de TVA ; l'escompte hors de
/// la TDFN s'écrit au montant entier sans code (plus de `409
/// SALE_VAT_NOT_FOUND`) ; en TDFN, la ventilation par code est inchangée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_et_solde_vente_tdfn_taxee_sans_activite(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    let mut ventes = Vec::new();
    for jour in 10..15 {
        let (id, v) = facture(
            &m,
            &format!("2025-06-{jour}"),
            vec![ligne(Some(m.codes.act_normal), "100", "8.1")],
        )
        .await;
        ventes.push((id, lignes(&pool, je(&v)).await));
    }
    sqlx::query("UPDATE vat_codes SET activity_id = NULL WHERE id = ?")
        .bind(m.codes.act_normal)
        .execute(&pool)
        .await
        .unwrap();
    let annule = |vente: &[Ligne], ecriture: &[Ligne]| {
        assert!(
            ecriture.iter().all(|l| l.3.is_none() && l.0 != m.c.tva_due),
            "{ecriture:?}"
        );
        assert!(
            ecriture.contains(&simple(a["1100"], dec!(0), dec!(108.1))),
            "créance créditée TVA comprise : {ecriture:?}"
        );
        let mut comptes: BTreeMap<i64, Decimal> = BTreeMap::new();
        for l in vente.iter().chain(ecriture) {
            *comptes.entry(l.0).or_default() += l.1 - l.2;
        }
        assert!(comptes.values().all(|v| v.is_zero()), "{comptes:?}");
    };

    // Test 6 : escompte daté de 2026 (effective) — la nature au montant entier.
    let (id, _) = &ventes[3];
    let (s, w) = solder(&m, *id, "discount", "2026-01-18").await;
    assert_eq!(s, 200, "test 6 : {w}");
    assert_eq!(
        w["warnings"][0]["details"]["reason"], "sale_method_differs",
        "{w}"
    );
    assert_eq!(w["warnings"][0]["details"]["saleForm"], "tdfn", "{w}");
    let l = lignes(&pool, je(&w)).await;
    assert_eq!(
        l,
        vec![
            simple(m.nature, dec!(108.1), dec!(0)),
            simple(a["1100"], dec!(0), dec!(108.1)),
        ],
        "test 6"
    );
    let audit = trace(&pool, "invoice.written_off", *id).await;
    assert_eq!(audit["write_off_vat"], json!([]), "{audit}");
    // Non-régression : escompte daté de 2025 (TDFN), ventilation par code.
    let (id, _) = &ventes[4];
    let (s, w) = solder(&m, *id, "discount", "2025-07-18").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]), "{w}");
    assert_eq!(
        lignes(&pool, je(&w)).await,
        vec![
            (
                m.nature,
                dec!(108.1),
                dec!(0),
                Some(m.codes.act_normal),
                Some("base".into()),
                Some(1)
            ),
            simple(a["1100"], dec!(0), dec!(108.1)),
        ]
    );

    // Test 5 (i) : avoir daté de 2026 (effective ; le code n'y est pas valide).
    let (id, vente) = &ventes[0];
    let (s, cn) = avoir(&m, *id, "2026-01-15").await;
    assert_eq!(s, 201, "(i) : {cn}");
    assert_eq!(
        cn["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": {
            "reason": "sale_method_differs", "documentMethod": "effective",
            "saleForm": "tdfn", "invoiceId": id } }])
    );
    annule(vente, &lignes(&pool, je(&cn)).await);

    // (ii) Avoir daté de 2025 (TDFN), code devenu inutilisable pour la méthode
    // (la contrainte de la table exige une méthode : la méthode effective lui
    // est rendue).
    sqlx::query(
        "UPDATE vat_codes SET valid_effective = TRUE, valid_net_tax_rate = FALSE, \
         valid_flat_rate = FALSE WHERE id = ?",
    )
    .bind(m.codes.act_normal)
    .execute(&pool)
    .await
    .unwrap();
    let (id, vente) = &ventes[1];
    let (s, cn) = avoir(&m, *id, "2025-08-20").await;
    assert_eq!(s, 201, "(ii) : {cn}");
    assert_eq!(
        cn["warnings"][0]["details"]["reason"], "code_unusable",
        "{cn}"
    );
    annule(vente, &lignes(&pool, je(&cn)).await);

    // (iii) Date non assujettie : miroir sans code, aucun avertissement.
    sqlx::query("UPDATE vat_registrations SET registered_to = '2025-12-31' WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (id, vente) = &ventes[2];
    let (s, cn) = avoir(&m, *id, "2026-01-17").await;
    assert_eq!(s, 201, "(iii) : {cn}");
    assert_eq!(cn["warnings"], json!([]), "{cn}");
    annule(vente, &lignes(&pool, je(&cn)).await);
}

// ---------------------------------------------------------------------------
// Story 86-4c, second temps — l'option en TDFN, le jeu suisse, `saleVatIncluded`
// ---------------------------------------------------------------------------

/// Un code de vente à option (chiffre 205), valide pour les trois méthodes :
/// l'état d'une installation existante (posé par SQL, hors du jeu).
async fn code_a_option(m: &M) -> i64 {
    code_de_vente(
        &m.c.pool,
        m.c.seeded.company_id,
        "OP",
        Some("normal"),
        Some(205),
        None,
        true,
    )
    .await
}

/// Story 86-4c, test 9 ; mutations M10, M11, M12 — en TDFN (puis au taux
/// forfaitaire), en contre-prestations convenues, puis reçues (Story 86-9 :
/// l'interdiction ne dépend pas du mode de décompte, art. 77 al. 3 et 97 al. 3
/// OTVA), la ligne 2 porte le code à option : `400
/// VAT_CODE_NOT_VALID_FOR_METHOD`, `reason: "option_not_allowed"`, rien d'écrit ;
/// la même ligne en méthode effective et une exportation en TDFN sont validées ;
/// une ligne sans activité avant une ligne à option rend le premier refus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_tdfn_ligne_a_option_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let op = code_a_option(&m).await;
    for (methode, mode) in [
        ("net_tax_rate", "agreed"),
        ("flat_rate", "agreed"),
        ("net_tax_rate", "received"),
        ("flat_rate", "received"),
    ] {
        changer_annee(&m, 2025, methode, mode).await;
        let id = brouillon(
            &m,
            "2025-03-10",
            vec![
                ligne(Some(m.codes.act_normal), "100", "8.1"),
                ligne(Some(op), "50", "8.1"),
            ],
        )
        .await;
        let avant = nombre_d_ecritures(&pool).await;
        let (s, v) = valider(&m, id).await;
        assert_eq!(
            (s, code_erreur(&v)),
            (400, "VAT_CODE_NOT_VALID_FOR_METHOD"),
            "{methode}, {mode} : {v}"
        );
        assert_eq!(
            v["error"]["details"],
            json!({ "line": 2, "vatCodeId": op, "vatCode": "OP",
                "reason": "option_not_allowed" }),
            "{methode}, {mode} : {v}"
        );
        let message = v["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .replace(['\u{2068}', '\u{2069}'], "");
        assert!(message.contains("« OP »"), "{message}");
        assert!(
            message.contains("choisissez un code sans option"),
            "{message}"
        );
        let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
        assert_eq!(g["status"], "draft", "{g}");
        assert_eq!(nombre_d_ecritures(&pool).await, avant, "rien d'écrit");
    }
    changer_annee(&m, 2025, "net_tax_rate", "agreed").await;
    // Méthode effective (2024) : validée (M11).
    facture(&m, "2024-03-10", vec![ligne(Some(op), "100", "8.1")]).await;
    // Exportation (220) en TDFN : validée (M12).
    facture(
        &m,
        "2025-03-12",
        vec![
            ligne(Some(m.codes.act_normal), "100", "8.1"),
            ligne(Some(m.codes.export), "40", "0"),
        ],
    )
    .await;
    // Ligne 1 sans activité, ligne 2 à option : le premier refus.
    let ts = code_taxe_sans_activite(&m).await;
    let id = brouillon(
        &m,
        "2025-03-13",
        vec![ligne(Some(ts), "50", "8.1"), ligne(Some(op), "50", "8.1")],
    )
    .await;
    let (_, v) = valider(&m, id).await;
    assert_eq!(v["error"]["details"]["line"], 1, "{v}");
    assert_eq!(v["error"]["details"]["reason"], "activity_missing", "{v}");
}

/// Les lignes d'une écriture sans l'identifiant d'écriture : comptes, montants,
/// codes, rôles et groupes.
async fn lignes_de_la_facture(m: &M, v: &Value) -> Vec<Ligne> {
    lignes(&m.c.pool, je(v)).await
}

/// Story 86-4c, test 11 ; mutations M13, M15 — `POST /vat-codes/swiss-set` sur
/// un `OPTION` remis dans la forme d'avant (trois méthodes) : `codesRestricted`
/// le nomme, l'audit porte `codes_restricted` ; sans effet en méthode effective
/// (la facture de 2024 s'écrit comme avant) ; la facture de l'année en TDFN,
/// refusée avant avec `reason: "option_not_allowed"`, l'est après par le rang 4
/// générique, sans `reason`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reinstallation_du_jeu_restreint_l_option(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let (s, r) = post(&m.c, "/api/v1/vat-codes/swiss-set", json!({})).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["codesRestricted"], json!([]), "installation neuve : {r}");
    let option: i64 =
        sqlx::query_scalar("SELECT id FROM vat_codes WHERE company_id = ? AND code = 'OPTION'")
            .bind(cid)
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query(
        "UPDATE vat_codes SET valid_net_tax_rate = TRUE, valid_flat_rate = TRUE WHERE id = ?",
    )
    .bind(option)
    .execute(&pool)
    .await
    .unwrap();
    let tdfn = vec![
        ligne(Some(m.codes.act_normal), "100", "8.1"),
        ligne(Some(option), "50", "8.1"),
    ];
    let effective = vec![ligne(Some(option), "100", "8.1")];
    let (_, avant) = facture(&m, "2024-03-10", effective.clone()).await;
    let lignes_avant = lignes_de_la_facture(&m, &avant).await;
    let id_tdfn = brouillon(&m, "2025-03-10", tdfn).await;
    let (_, v) = valider(&m, id_tdfn).await;
    assert_eq!(v["error"]["details"]["reason"], "option_not_allowed", "{v}");

    let (s, r) = post(&m.c, "/api/v1/vat-codes/swiss-set", json!({})).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["codesRestricted"], json!(["OPTION"]), "{r}");
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'vat_code.swiss_set_installed' \
         ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["codes_restricted"], json!(["OPTION"]), "{details}");

    // Sans effet en méthode effective.
    let (_, apres) = facture(&m, "2024-03-11", effective).await;
    assert_eq!(lignes_de_la_facture(&m, &apres).await, lignes_avant);
    // La facture de l'année en TDFN : rang 4 générique, sans `reason`.
    let (s, v) = valider(&m, id_tdfn).await;
    assert_eq!(
        (s, code_erreur(&v)),
        (400, "VAT_CODE_NOT_VALID_FOR_METHOD"),
        "{v}"
    );
    assert_eq!(v["error"]["details"]["line"], 2, "{v}");
    assert!(v["error"]["details"].get("reason").is_none(), "{v}");
}

/// Story 86-4c, test 12 ; mutation M16 — `saleVatIncluded` : vrai pour une
/// facture TDFN à code d'activité, et encore vrai quand le code a perdu son
/// activité (`saleHasActivityCode` faux) ; faux pour une facture TDFN
/// d'exportations seules et pour une facture à TVA séparée ; absent d'un
/// brouillon.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiche_de_facture_sale_vat_included(pool: MySqlPool) {
    let m = monter(&pool).await;
    let fiche = |id: i64| {
        let c = &m.c;
        async move { get(c, &format!("/api/v1/invoices/{id}")).await.1 }
    };
    let (id_act, _) = facture(
        &m,
        "2025-03-10",
        vec![ligne(Some(m.codes.act_normal), "100", "8.1")],
    )
    .await;
    let g = fiche(id_act).await;
    assert_eq!(g["saleVatIncluded"], true, "{g}");
    assert_eq!(g["saleHasActivityCode"], true, "{g}");
    let (id_export, _) = facture(
        &m,
        "2025-03-11",
        vec![ligne(Some(m.codes.export), "300", "0")],
    )
    .await;
    let g = fiche(id_export).await;
    assert_eq!(g["saleForm"], "tdfn", "{g}");
    assert_eq!(g["saleVatIncluded"], false, "{g}");
    let (id_eff, _) = facture(
        &m,
        "2024-03-10",
        vec![ligne(Some(m.codes.eff_normal), "100", "8.1")],
    )
    .await;
    let g = fiche(id_eff).await;
    assert_eq!(g["saleForm"], "separate_vat", "{g}");
    assert_eq!(g["saleVatIncluded"], false, "{g}");
    let id_brouillon = brouillon(
        &m,
        "2025-03-12",
        vec![ligne(Some(m.codes.act_normal), "100", "8.1")],
    )
    .await;
    let g = fiche(id_brouillon).await;
    assert!(g.get("saleVatIncluded").is_none(), "{g}");
    // Le code perd son activité (C-4c-7) : toujours TVA comprise.
    sqlx::query("UPDATE vat_codes SET activity_id = NULL WHERE id = ?")
        .bind(m.codes.act_normal)
        .execute(&pool)
        .await
        .unwrap();
    let g = fiche(id_act).await;
    assert_eq!(g["saleVatIncluded"], true, "{g}");
    assert_eq!(g["saleHasActivityCode"], false, "{g}");
}

// ---------------------------------------------------------------------------
// Story 86-3 (C-4a-14 de 86-4a, test 14) — le taux net manquant, relayé
// ---------------------------------------------------------------------------

/// Test 14 de 86-4a, écrit à l'intégration de 86-3 : une seconde activité sans
/// taux net pour 2025 ; la facture validée porte `VAT_NET_RATE_MISSING` au rang de
/// la **première ligne du code** (position de facture), dans la réponse et dans
/// l'audit `invoice.validated` ; l'avoir et le solde le relaient (sans
/// `VAT_AMOUNT_DEVIATION` ni `VAT_RATE_MISSING_AT_DATE`) ; aucun `documentLine`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_tdfn_taux_net_manquant_averti(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let sans_taux: i64 = sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '23456', 'Activité sans taux') RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let b = code_de_vente(
        &pool,
        cid,
        "BN",
        Some("normal"),
        None,
        Some(sans_taux),
        false,
    )
    .await;
    let a = m.codes.act_normal;
    assert!(a < b);
    assert_ne!(
        m.activite, sans_taux,
        "le code A porte l'activité du montage, qui a son taux"
    );
    let manquant = |line: i64| {
        json!({ "code": "VAT_NET_RATE_MISSING", "line": line, "group": Value::Null,
                "activityId": sans_taux, "year": 2025 })
    };
    let sans_groupe = |v: &Value| -> Vec<Value> {
        v["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|w| w["code"] == "VAT_NET_RATE_MISSING")
            .map(|w| {
                let mut w = w.clone();
                w["group"] = Value::Null;
                w
            })
            .collect()
    };
    // B en position 1, puis deux lignes A : `line = 1`.
    let (id, v) = facture(
        &m,
        "2025-03-10",
        vec![
            ligne(Some(b), "100", "8.1"),
            ligne(Some(a), "50", "8.1"),
            ligne(Some(a), "30", "8.1"),
        ],
    )
    .await;
    assert_eq!(sans_groupe(&v), vec![manquant(1)], "{v}");
    let audit = trace(&pool, "invoice.validated", id).await;
    assert!(
        audit["vatWarnings"]
            .as_array()
            .is_some_and(|w| w.iter().any(|w| w["code"] == "VAT_NET_RATE_MISSING")),
        "{audit}"
    );
    // L'avoir relaie l'avertissement, sans écart ni taux manquant.
    let (s, cn) = avoir(&m, id, "2025-04-01").await;
    assert!(s == 200 || s == 201, "{cn}");
    assert_eq!(sans_groupe(&cn), vec![manquant(1)], "{cn}");
    for code in ["VAT_AMOUNT_DEVIATION", "VAT_RATE_MISSING_AT_DATE"] {
        assert!(!cn.to_string().contains(code), "{code} : {cn}");
    }
    // A en position 1, B en positions 2 et 3 : `line = 2`.
    let (id, v) = facture(
        &m,
        "2025-03-11",
        vec![
            ligne(Some(a), "50", "8.1"),
            ligne(Some(b), "40", "8.1"),
            ligne(Some(b), "30", "8.1"),
        ],
    )
    .await;
    assert_eq!(sans_groupe(&v), vec![manquant(2)], "{v}");
    // Le solde relaie l'avertissement, `group` présent.
    regler(&m, id, "100.00", "2025-04-01").await;
    let (s, w) = solder(&m, id, "discount", "2025-04-10").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(sans_groupe(&w), vec![manquant(2)], "{w}");
    assert!(
        w["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["code"] == "VAT_NET_RATE_MISSING" && !x["group"].is_null()),
        "{w}"
    );
    for x in [&v, &cn, &w] {
        assert!(!x.to_string().contains("documentLine"), "{x}");
    }
}
