//! Story 85-7a — factures fournisseur codées, **par HTTP** (AC-1 à AC-17, tests
//! prescrits de l'AC-18) : code et TVA facturée par ligne, HT ou TTC, taux
//! contrôlé à la date, proposition, validation sur les positions, écriture codée
//! (base nette, part non déductible, impôt préalable par code), acquisitions,
//! TVA d'importation, années non servies, gel, comptes de TVA, complétion d'une
//! pièce importée, dette lue sur la ligne sans attribut `vat`. Codes créés par
//! genre, chiffre et catégorie (jamais par un nom du jeu suisse). Fixtures
//! fictives. Pré-requis : MariaDB démarré.

mod common;

use chrono::NaiveDateTime;
use common::tva::*;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

/// Les codes de fixture.
struct Codes {
    /// Impôt préalable, chiffre 400, taux normal.
    achat: i64,
    /// Impôt préalable, chiffre 400, taux réduit.
    achat_reduit: i64,
    /// Impôt préalable, chiffre 400, normal, déductible à 50 %.
    achat_50: i64,
    /// Impôt préalable, chiffre 400, catégorie à 0 %.
    achat_nul: i64,
    /// Impôt préalable, chiffre 405 (investissements), normal.
    invest: i64,
    /// Acquisition, déduction au chiffre 400, normal.
    acq: i64,
    /// Acquisition, déduction au chiffre 405, normal.
    acq_405: i64,
    /// Vente, hors champ, correction, achat étranger.
    vente: i64,
    hors: i64,
    correction: i64,
    etranger: i64,
}

struct M {
    c: Ctx,
    codes: Codes,
    fournisseur: i64,
    charge: i64,
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

async fn put(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::PUT, chemin, corps).await
}

/// Société inscrite dès 2024, années réglées par `annees` ; comptes de TVA
/// désignés : impôt préalable `1170` (`VatRecoverable`), TVA due `2200`
/// (`VatPayable`), créanciers `2000`.
async fn monter_avec(pool: &MySqlPool, annees: &[Annee]) -> M {
    let c = setup(pool).await;
    let cid = c.seeded.company_id;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ?, \
         default_vat_payable_account_id = ?, default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(c.impot_prealable)
    .bind(c.tva_due)
    .bind(c.seeded.accounts["2000"])
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    if !annees.is_empty() {
        inscrire(pool, cid, d(2024, 1, 1), annees).await;
    }
    let codes = Codes {
        achat: code(
            pool,
            cid,
            ("AN", "CH"),
            "purchase",
            Some(400),
            Some("normal"),
        )
        .await,
        achat_reduit: code(
            pool,
            cid,
            ("AR", "CH"),
            "purchase",
            Some(400),
            Some("reduced"),
        )
        .await,
        achat_50: code(
            pool,
            cid,
            ("A50", "CH"),
            "purchase",
            Some(400),
            Some("normal"),
        )
        .await,
        achat_nul: code(
            pool,
            cid,
            ("A0", "CH"),
            "purchase",
            Some(400),
            Some("exempt"),
        )
        .await,
        invest: code(
            pool,
            cid,
            ("AI", "CH"),
            "purchase",
            Some(405),
            Some("normal"),
        )
        .await,
        acq: code(
            pool,
            cid,
            ("Q1", "CH"),
            "acquisition",
            Some(400),
            Some("normal"),
        )
        .await,
        acq_405: code(
            pool,
            cid,
            ("Q2", "CH"),
            "acquisition",
            Some(405),
            Some("normal"),
        )
        .await,
        vente: code(pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await,
        hors: code(pool, cid, ("HC", "CH"), "outside", Some(900), None).await,
        correction: code(
            pool,
            cid,
            ("CO", "CH"),
            "correction",
            Some(410),
            Some("normal"),
        )
        .await,
        etranger: code(pool, cid, ("DA", "DE"), "purchase", None, Some("normal")).await,
    };
    sqlx::query("UPDATE vat_codes SET deductible_pct = 50 WHERE id = ?")
        .bind(codes.achat_50)
        .execute(pool)
        .await
        .unwrap();
    let fournisseur: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Fournisseur fictif SA', FALSE, TRUE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    let charge = c.seeded.accounts["4000"];
    M {
        c,
        codes,
        fournisseur,
        charge,
    }
}

/// Méthode effective, convenu, de 2024 à 2026.
async fn monter(pool: &MySqlPool) -> M {
    monter_avec(
        pool,
        &[
            effective_trimestrielle(2024),
            effective_trimestrielle(2025),
            effective_trimestrielle(2026),
        ],
    )
    .await
}

fn ligne(m: &M, prix: &str, taux: &str) -> Value {
    json!({ "description": "Fourniture", "quantity": "1", "unitPrice": prix,
        "vatRate": taux, "expenseAccountId": m.charge })
}

fn codee(m: &M, prix: &str, taux: &str, code: i64) -> Value {
    let mut l = ligne(m, prix, taux);
    l["vatCodeId"] = json!(code);
    l
}

/// Une pièce, numérotée d'office (le refus de doublon « même date, même total »
/// ne joue qu'entre pièces dont l'une est sans numéro).
fn piece(m: &M, date: &str, lignes: Vec<Value>) -> Value {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    let n = N.fetch_add(1, Ordering::Relaxed);
    json!({ "contactId": m.fournisseur, "supplierInvoiceNumber": format!("N{n}"),
        "invoiceDate": date, "dueDate": null, "lines": lignes })
}

async fn creer(m: &M, corps: Value) -> Value {
    let (s, b) = post(&m.c, "/api/v1/supplier-invoices", corps).await;
    assert_eq!(s, 201, "brouillon refusé : {b}");
    b
}

async fn valider(m: &M, b: &Value) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{}/validate", b["id"]),
        json!({ "version": b["version"] }),
    )
    .await
}

async fn valider_ok(m: &M, b: &Value) -> Value {
    let (s, v) = valider(m, b).await;
    assert_eq!(s, 200, "validation refusée : {v}");
    v
}

/// Une ligne d'écriture lue : `(compte, débit, crédit, code, rôle, groupe, base déclarée)`.
type LigneLue = (
    i64,
    Decimal,
    Decimal,
    Option<i64>,
    Option<String>,
    Option<i16>,
    Option<Decimal>,
);

async fn ecriture_de(pool: &MySqlPool, v: &Value) -> Vec<LigneLue> {
    sqlx::query_as(
        "SELECT account_id, debit, credit, vat_code_id, vat_role, vat_group, vat_base_amount \
         FROM journal_entry_lines WHERE entry_id = ? ORDER BY id",
    )
    .bind(
        v["purchaseJournalEntryId"]
            .as_i64()
            .expect("écriture d'achat"),
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

fn base(compte: i64, debit: Decimal, code: i64, groupe: i16) -> LigneLue {
    (
        compte,
        debit,
        Decimal::ZERO,
        Some(code),
        Some("base".into()),
        Some(groupe),
        None,
    )
}

fn tax(compte: i64, (debit, credit): (Decimal, Decimal), code: i64, groupe: i16) -> LigneLue {
    (
        compte,
        debit,
        credit,
        Some(code),
        Some("tax".into()),
        Some(groupe),
        None,
    )
}

fn simple(compte: i64, debit: Decimal, credit: Decimal) -> LigneLue {
    (compte, debit, credit, None, None, None, None)
}

/// Les montants d'une écriture sont lus à l'échelle de la colonne : normaliser.
fn normale(lignes: Vec<LigneLue>) -> Vec<LigneLue> {
    lignes
        .into_iter()
        .map(|(a, d, c, x, r, g, b)| {
            (
                a,
                d.normalize(),
                c.normalize(),
                x,
                r,
                g,
                b.map(|b| b.normalize()),
            )
        })
        .collect()
}

fn codes_d_avertissement(v: &Value) -> Vec<String> {
    v["warnings"]
        .as_array()
        .unwrap_or_else(|| panic!("warnings attendus : {v}"))
        .iter()
        .map(|w| w["code"].as_str().unwrap().to_string())
        .collect()
}

// ---------------------------------------------------------------------------
// HT, TTC, TVA facturée (AC-1, AC-2, AC-5, AC-7)
// ---------------------------------------------------------------------------

/// HT sans TVA saisie : la ligne codée, l'écriture codée (base, impôt préalable
/// du code, créanciers), les parts par ligne et le total.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_piece_ht_s_ecrit_codee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    assert_eq!(b["pricesIncludeVat"], json!(false));
    assert_eq!(b["warnings"], json!([]), "{b}");
    let l = &b["lines"][0];
    assert_eq!(l["vatCodeId"], json!(m.codes.achat));
    assert_eq!(l["vatCodeSource"], json!("entered"));
    assert_eq!(dec_de(&l["lineNet"]), dec!(100));
    assert_eq!(dec_de(&l["lineVat"]), dec!(8.1));
    assert_eq!(dec_de(&l["lineGross"]), dec!(108.1));
    assert_eq!(dec_de(&l["deductibleVat"]), dec!(8.1));
    assert_eq!(dec_de(&l["nonDeductibleVat"]), dec!(0));
    assert_eq!(dec_de(&b["totalAmount"]), dec!(108.1));
    let v = valider_ok(&m, &b).await;
    assert_eq!(v["warnings"], json!([]), "{v}");
    assert_eq!(dec_de(&v["totalAmount"]), dec!(108.1));
    let a = &m.c.seeded.accounts;
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            base(m.charge, dec!(100), m.codes.achat, 1),
            tax(m.c.impot_prealable, (dec!(8.1), dec!(0)), m.codes.achat, 1),
            simple(a["2000"], dec!(0), dec!(108.1)),
        ]
    );
    // Le GET relit les champs persistés, sans la provenance ni les avertissements.
    let (_, g) = get(&m.c, &format!("/api/v1/supplier-invoices/{}", b["id"])).await;
    assert!(g.get("warnings").is_none(), "{g}");
    assert!(g["lines"][0].get("vatCodeSource").is_none());
    assert_eq!(dec_de(&g["lines"][0]["deductibleVat"]), dec!(8.1));
}

/// TTC avec TVA saisie : le net absorbe l'écart ; l'écart à deux centimes avertit
/// (ligne et groupe) sans refuser ; TVA ≥ brut refusée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_piece_ttc_garde_la_tva_facturee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut l = codee(&m, "108.10", "8.1", m.codes.achat);
    l["vatAmount"] = json!("8.12");
    let mut corps = piece(&m, "2026-02-10", vec![l.clone()]);
    corps["pricesIncludeVat"] = json!(true);
    let b = creer(&m, corps.clone()).await;
    assert_eq!(b["pricesIncludeVat"], json!(true));
    assert_eq!(
        b["warnings"],
        json!([{ "code": "VAT_AMOUNT_DEVIATION", "line": 1,
            "details": { "expected": "8.10", "found": "8.12" } }])
    );
    assert_eq!(dec_de(&b["lines"][0]["lineNet"]), dec!(99.98));
    assert_eq!(dec_de(&b["totalAmount"]), dec!(108.1));
    let v = valider_ok(&m, &b).await;
    assert!(codes_d_avertissement(&v).contains(&"VAT_AMOUNT_DEVIATION".to_string()));
    assert_eq!(dec_de(&v["totalAmount"]), dec!(108.1));
    let e = normale(ecriture_de(&pool, &v).await);
    assert_eq!(e[0], base(m.charge, dec!(99.98), m.codes.achat, 1));
    assert_eq!(
        e[1],
        tax(m.c.impot_prealable, (dec!(8.12), dec!(0)), m.codes.achat, 1)
    );
    // L'audit porte les avertissements de la validation (canal des avertissements).
    let (action, _, _, details) = derniere_trace(&pool).await;
    assert_eq!(action, "supplier_invoice.validated");
    assert_eq!(details["vatWarnings"], v["warnings"]);
    // TTC : TVA égale au brut refusée.
    let mut l2 = l;
    l2["vatAmount"] = json!("108.10");
    corps["lines"] = json!([l2]);
    corps["supplierInvoiceNumber"] = json!("X2");
    let (s, e) = post(&m.c, "/api/v1/supplier-invoices", corps).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "SUPPLIER_LINE_VAT_NOT_BELOW_GROSS"),
        "{e}"
    );
    assert_eq!(e["error"]["details"]["line"], json!(1));
}

/// AC-5, C-7a-19 — `vatAmount` 0 saisi : une TVA facturée nulle (base seule,
/// aucune ligne à 0), l'écart averti ; absent : l'attendue.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_zero_saisi_est_une_tva_nulle(pool: MySqlPool) {
    let m = monter(&pool).await;
    for code in [m.codes.achat, m.codes.achat_50] {
        let mut l = codee(&m, "100.00", "8.1", code);
        l["vatAmount"] = json!("0");
        let mut corps = piece(&m, "2026-02-10", vec![l]);
        corps["supplierInvoiceNumber"] = json!(format!("Z{code}"));
        let b = creer(&m, corps).await;
        assert_eq!(codes_d_avertissement(&b), vec!["VAT_AMOUNT_DEVIATION"]);
        assert_eq!(dec_de(&b["totalAmount"]), dec!(100));
        let v = valider_ok(&m, &b).await;
        assert_eq!(
            normale(ecriture_de(&pool, &v).await),
            vec![
                base(m.charge, dec!(100), code, 1),
                simple(m.c.seeded.accounts["2000"], dec!(0), dec!(100)),
            ]
        );
    }
}

/// AC-7, M6 — part non déductible : ligne ordinaire sur la charge de sa ligne,
/// base inchangée, aucun avertissement de groupe ; part déductible nulle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_part_non_deductible_va_a_la_charge(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat_50)],
        ),
    )
    .await;
    let v = valider_ok(&m, &b).await;
    assert_eq!(v["warnings"], json!([]), "{v}");
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            base(m.charge, dec!(100), m.codes.achat_50, 1),
            simple(m.charge, dec!(4.05), dec!(0)),
            tax(
                m.c.impot_prealable,
                (dec!(4.05), dec!(0)),
                m.codes.achat_50,
                1
            ),
            simple(m.c.seeded.accounts["2000"], dec!(0), dec!(108.1)),
        ]
    );
    assert_eq!(dec_de(&v["lines"][0]["nonDeductibleVat"]), dec!(4.05));
    // Part déductible nulle : ligne non déductible seule.
    sqlx::query("UPDATE vat_codes SET deductible_pct = 0 WHERE id = ?")
        .bind(m.codes.achat_50)
        .execute(&pool)
        .await
        .unwrap();
    let mut corps = piece(
        &m,
        "2026-02-11",
        vec![codee(&m, "100.00", "8.1", m.codes.achat_50)],
    );
    corps["supplierInvoiceNumber"] = json!("ND0");
    let b = creer(&m, corps).await;
    let v = valider_ok(&m, &b).await;
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            base(m.charge, dec!(100), m.codes.achat_50, 1),
            simple(m.charge, dec!(8.1), dec!(0)),
            simple(m.c.seeded.accounts["2000"], dec!(0), dec!(108.1)),
        ]
    );
}

// ---------------------------------------------------------------------------
// Acquisitions (AC-8, AC-16)
// ---------------------------------------------------------------------------

/// Acquisition : taux 0 (`VAT_RATE_FROM_CODE`), trois lignes de groupe, dette au
/// montant facturé, `vatAmount` refusé ; règlement au compte et au montant du
/// créancier (M5) ; formulaire (dette et déduction 400, puis 405).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_acquisition_ecrit_la_dette_et_la_deduction(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "1000.00", "8.1", m.codes.acq)],
        ),
    )
    .await;
    assert_eq!(
        b["warnings"],
        json!([{ "code": "VAT_RATE_FROM_CODE", "line": 1,
            "details": { "sent": 8.1, "applied": 0, "vatCodeId": m.codes.acq } }])
    );
    assert_eq!(dec_de(&b["totalAmount"]), dec!(1000));
    assert_eq!(dec_de(&b["lines"][0]["acquisitionTax"]), dec!(81));
    let v = valider_ok(&m, &b).await;
    assert_eq!(dec_de(&v["totalAmount"]), dec!(1000));
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            base(m.charge, dec!(1000), m.codes.acq, 1),
            tax(m.c.impot_prealable, (dec!(81), dec!(0)), m.codes.acq, 1),
            simple(a["2000"], dec!(0), dec!(1000)),
            tax(m.c.tva_due, (dec!(0), dec!(81)), m.codes.acq, 1),
        ]
    );
    // La dette se lit sur la ligne sans attribut `vat` (lot, groupé, lettrage).
    let mut conn = pool.acquire().await.unwrap();
    let dette = kesh_db::repositories::supplier_invoices::purchase_payable_line(
        &mut conn,
        m.c.seeded.company_id,
        v["purchaseJournalEntryId"].as_i64().unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(dette, Some((a["2000"], dec!(1000.0000))));
    // M5 — le lecteur est durci : une écriture dont la TVA due précède la dette
    // au crédit (ordre que l'assembleur n'écrit pas) rend encore la dette.
    let lignes = poser_sql(
        &m.c,
        // Hors du 1er trimestre, que le formulaire ci-dessous relit.
        d(2026, 5, 11),
        &[
            (m.charge, "500.00", "0", Some((m.codes.acq, "base", 1))),
            (
                m.c.impot_prealable,
                "40.50",
                "0",
                Some((m.codes.acq, "tax", 1)),
            ),
            (m.c.tva_due, "0", "40.50", Some((m.codes.acq, "tax", 1))),
            (a["2000"], "0", "500.00", None),
        ],
    )
    .await;
    let entree: i64 = sqlx::query_scalar("SELECT entry_id FROM journal_entry_lines WHERE id = ?")
        .bind(lignes[0])
        .fetch_one(&pool)
        .await
        .unwrap();
    let dette = kesh_db::repositories::supplier_invoices::purchase_payable_line(
        &mut conn,
        m.c.seeded.company_id,
        entree,
    )
    .await
    .unwrap();
    assert_eq!(dette, Some((a["2000"], dec!(500.0000))));
    // Le règlement règle le créancier, au montant facturé.
    let (s, p) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{}/pay", b["id"]),
        json!({ "settlementType": "internal_account", "accountId": a["1000"],
            "paymentDate": "2026-02-20" }),
    )
    .await;
    assert_eq!(s, 200, "{p}");
    let reglement: Vec<(i64, Decimal, Decimal)> = sqlx::query_as(
        "SELECT account_id, debit, credit FROM journal_entry_lines WHERE entry_id = ? ORDER BY id",
    )
    .bind(p["settlementJournalEntryId"].as_i64().unwrap())
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(
        reglement
            .iter()
            .any(|(c, d, _)| *c == a["2000"] && d.normalize() == dec!(1000)),
        "{reglement:?}"
    );
    // `vatAmount` sur une acquisition : refusé ; 0 admis.
    let mut l = codee(&m, "1000.00", "0", m.codes.acq);
    l["vatAmount"] = json!("5.00");
    let mut corps = piece(&m, "2026-02-12", vec![l.clone()]);
    corps["supplierInvoiceNumber"] = json!("Q-NA");
    let (s, e) = post(&m.c, "/api/v1/supplier-invoices", corps.clone()).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "SUPPLIER_LINE_VAT_NOT_ALLOWED"),
        "{e}"
    );
    l["vatAmount"] = json!("0");
    corps["lines"] = json!([l]);
    creer(&m, corps).await;
    // Le formulaire : déduction au 400, puis au 405.
    let mut corps = piece(
        &m,
        "2026-02-13",
        vec![codee(&m, "500.00", "0", m.codes.acq_405)],
    );
    corps["supplierInvoiceNumber"] = json!("Q405");
    let b405 = creer(&m, corps).await;
    valider_ok(&m, &b405).await;
    let (s, f) = get(&m.c, "/api/v1/vat-periods/2026/1/form").await;
    assert_eq!(s, 200, "{f}");
    let chiffre = |n: u16| {
        f["figures"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["box"] == json!(n))
            .map(|x| dec_de(&x["amount"]))
            .unwrap_or(Decimal::ZERO)
    };
    assert_eq!(chiffre(400), dec!(81), "{f}");
    assert_eq!(chiffre(405), dec!(40.5), "{f}");
    let acquisitions: Decimal = f["acquisitions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| dec_de(&l["base"]))
        .sum();
    assert_eq!(acquisitions, dec!(1500), "{f}");
}

/// AC-8 — acquisition dont le code n'a pas de taux à la date : refus nommé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_acquisition_sans_taux_est_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    sqlx::query("UPDATE vat_codes SET rate_category = 'inexistante' WHERE id = ?")
        .bind(m.codes.acq)
        .execute(&pool)
        .await
        .unwrap();
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![
                ligne(&m, "10.00", "8.1"),
                codee(&m, "100.00", "0", m.codes.acq),
            ],
        ),
    )
    .await;
    // La première ligne : sans code, posée par l'utilisateur ensuite.
    let mut corps = piece(
        &m,
        "2026-02-10",
        vec![
            codee(&m, "10.00", "8.1", m.codes.achat),
            codee(&m, "100.00", "0", m.codes.acq),
        ],
    );
    corps["version"] = b["version"].clone();
    let (s, b) = put(
        &m.c,
        &format!("/api/v1/supplier-invoices/{}", b["id"]),
        corps,
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (s, e) = valider(&m, &b).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "VAT_ACQUISITION_RATE_MISSING"),
        "{e}"
    );
    assert_eq!(e["error"]["details"]["line"], json!(2));
    assert_eq!(e["error"]["details"]["vatCodeId"], json!(m.codes.acq));
    assert_eq!(e["error"]["details"]["date"], json!("2026-02-10"));
}

// ---------------------------------------------------------------------------
// TVA d'importation (AC-9)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_tva_seule_porte_sa_base_declaree(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut l = codee(&m, "81.00", "0", m.codes.achat);
    l["declaredBaseAmount"] = json!("1000.00");
    let b = creer(&m, piece(&m, "2026-02-10", vec![l.clone()])).await;
    assert_eq!(dec_de(&b["lines"][0]["declaredBaseAmount"]), dec!(1000));
    assert_eq!(dec_de(&b["lines"][0]["lineNet"]), dec!(0));
    assert_eq!(dec_de(&b["totalAmount"]), dec!(81));
    let v = valider_ok(&m, &b).await;
    let mut taxe = tax(m.c.impot_prealable, (dec!(81), dec!(0)), m.codes.achat, 1);
    taxe.6 = Some(dec!(1000));
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![taxe, simple(m.c.seeded.accounts["2000"], dec!(0), dec!(81))]
    );
    let (_, f) = get(&m.c, "/api/v1/vat-periods/2026/1/form").await;
    let c400 = f["figures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["box"] == json!(400))
        .map(|x| dec_de(&x["amount"]))
        .unwrap();
    assert_eq!(c400, dec!(81), "{f}");
    // Quantité ≠ 1, `vatAmount`, code d'acquisition : refusés.
    let mut q2 = l.clone();
    q2["quantity"] = json!("2");
    let (s, e) = post(
        &m.c,
        "/api/v1/supplier-invoices",
        piece(&m, "2026-02-11", vec![q2]),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (400, "VALIDATION_ERROR"), "{e}");
    assert_eq!(e["error"]["details"]["field"], json!("quantity"));
    let mut va = l.clone();
    va["vatAmount"] = json!("81.00");
    let (s, e) = post(
        &m.c,
        "/api/v1/supplier-invoices",
        piece(&m, "2026-02-11", vec![va]),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "SUPPLIER_LINE_VAT_NOT_ALLOWED"),
        "{e}"
    );
    let mut aq = l;
    aq["vatCodeId"] = json!(m.codes.acq);
    let mut corps = piece(&m, "2026-02-11", vec![aq]);
    corps["supplierInvoiceNumber"] = json!("TS-Q");
    let b = creer(&m, corps).await;
    let (s, e) = valider(&m, &b).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "SUPPLIER_LINE_VAT_CODE_KIND"),
        "{e}"
    );
}

// ---------------------------------------------------------------------------
// Genre, juridiction, pré-passe, VAT_CODE_REQUIRED (AC-6)
// ---------------------------------------------------------------------------

/// Pièce à trois lignes, la deuxième fautive : `details.line` est sa position.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_genre_et_la_juridiction_sont_juges_sur_les_positions(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (i, (code, kind, juridiction)) in [
        (m.codes.vente, "sale", "CH"),
        (m.codes.hors, "outside", "CH"),
        (m.codes.correction, "correction", "CH"),
        (m.codes.etranger, "purchase", "DE"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut corps = piece(
            &m,
            "2026-02-10",
            vec![
                codee(&m, "10.00", "8.1", m.codes.achat),
                codee(&m, "20.00", "8.1", code),
                codee(&m, "30.00", "8.1", m.codes.achat),
            ],
        );
        corps["supplierInvoiceNumber"] = json!(format!("G{i}"));
        let b = creer(&m, corps).await;
        let (s, e) = valider(&m, &b).await;
        assert_eq!(
            (s, code_erreur(&e)),
            (400, "SUPPLIER_LINE_VAT_CODE_KIND"),
            "{e}"
        );
        assert_eq!(
            e["error"]["details"],
            json!({ "line": 2, "vatCodeId": code, "kind": kind, "jurisdiction": juridiction })
        );
    }
}

/// `VAT_CODE_REQUIRED` en année servie, la proposition du moment dans
/// `details` jamais appliquée (M8) ; code invalide pour la méthode en TDFN et
/// code d'impôt préalable à une date non assujettie refusés (pré-passe en toute
/// année) ; non exigé en TDFN.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_code_est_exige_en_annee_servie(pool: MySqlPool) {
    let m = monter_avec(
        &pool,
        &[
            effective_trimestrielle(2024),
            effective_trimestrielle(2025),
            (
                2026,
                VatMethod::NetTaxRate,
                VatPeriodicity::Quarterly,
                VatConsideration::Agreed,
            ),
        ],
    )
    .await;
    let cid = m.c.seeded.company_id;
    // Ligne sans code, compte sans défaut : brouillon admis, validation refusée.
    let b = creer(
        &m,
        piece(&m, "2025-02-10", vec![ligne(&m, "100.00", "8.1")]),
    )
    .await;
    assert_eq!(b["lines"][0]["vatCodeId"], Value::Null);
    // Le défaut posé après l'enregistrement : proposé dans `details`, non appliqué.
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(m.codes.achat)
        .bind(m.charge)
        .execute(&pool)
        .await
        .unwrap();
    let (s, e) = valider(&m, &b).await;
    assert_eq!((s, code_erreur(&e)), (400, "VAT_CODE_REQUIRED"), "{e}");
    assert_eq!(
        e["error"]["details"]["lines"],
        json!([{ "position": 1, "proposedVatCodeId": m.codes.achat, "proposedSource": "account" }])
    );
    let lue: Option<i64> = sqlx::query_scalar(
        "SELECT vat_code_id FROM supplier_invoice_lines WHERE supplier_invoice_id = ?",
    )
    .bind(b["id"].as_i64().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(lue, None, "la validation ne pose aucun code");
    sqlx::query("UPDATE accounts SET default_vat_code_id = NULL WHERE id = ?")
        .bind(m.charge)
        .execute(&pool)
        .await
        .unwrap();
    // TDFN : aucun code exigé ; un code non valide pour la méthode, refusé.
    let mut corps = piece(&m, "2026-02-10", vec![ligne(&m, "100.00", "8.1")]);
    corps["supplierInvoiceNumber"] = json!("T1");
    let b = creer(&m, corps).await;
    let v = valider_ok(&m, &b).await;
    // Story 86-4a (AC-17) : la TDFN est servie, sans avertissement de document.
    assert!(codes_d_avertissement(&v).is_empty(), "{v}");
    sqlx::query("UPDATE vat_codes SET valid_net_tax_rate = FALSE WHERE id = ?")
        .bind(m.codes.invest)
        .execute(&pool)
        .await
        .unwrap();
    let mut corps = piece(
        &m,
        "2026-02-11",
        vec![codee(&m, "100.00", "8.1", m.codes.invest)],
    );
    corps["supplierInvoiceNumber"] = json!("T2");
    let b = creer(&m, corps).await;
    let (s, e) = valider(&m, &b).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "VAT_CODE_NOT_VALID_FOR_METHOD"),
        "{e}"
    );
    assert_eq!(e["error"]["details"]["line"], json!(1));
    // Date non assujettie (2023) : code d'impôt préalable refusé.
    taux_2018_2023(&pool, cid).await;
    let mut corps = piece(
        &m,
        "2023-05-10",
        vec![codee(&m, "100.00", "7.7", m.codes.achat)],
    );
    corps["supplierInvoiceNumber"] = json!("T3");
    let b = creer(&m, corps).await;
    let (s, e) = valider(&m, &b).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "VAT_CODE_NOT_REGISTERED"),
        "{e}"
    );
}

/// Multi-société, AC-1 : un code d'une autre société est refusé dès le brouillon
/// (`POST`, `PUT`), sans fuite, rien d'écrit, aucun taux rendu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_code_d_une_autre_societe_est_refuse_au_brouillon(pool: MySqlPool) {
    let m = monter(&pool).await;
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre fictive SA', 'Rue 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let etranger = code(
        &pool,
        autre,
        ("ZZ", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let avant: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM supplier_invoices")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (s, e) = post(
        &m.c,
        "/api/v1/supplier-invoices",
        piece(
            &m,
            "2026-02-10",
            vec![
                ligne(&m, "5.00", "8.1"),
                codee(&m, "100.00", "2.6", etranger),
            ],
        ),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (400, "VAT_CODE_NOT_FOUND"), "{e}");
    assert_eq!(
        e["error"]["details"],
        json!({ "line": 2, "vatCodeId": etranger })
    );
    let apres: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM supplier_invoices")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(avant, apres);
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    let mut corps = piece(&m, "2026-02-10", vec![codee(&m, "100.00", "2.6", etranger)]);
    corps["version"] = b["version"].clone();
    let (s, e) = put(
        &m.c,
        &format!("/api/v1/supplier-invoices/{}", b["id"]),
        corps,
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (400, "VAT_CODE_NOT_FOUND"), "{e}");
}

// ---------------------------------------------------------------------------
// Taux contrôlé à la date (AC-4, #396 a)
// ---------------------------------------------------------------------------

/// Sans code, hors liste : brouillon et `PUT` refusés ; brouillon enregistré
/// avant cette version (taux posé en base) refusé à sa validation (M3) ; 0 %
/// jugé comme tout taux ; code sans taux à la date : l'envoyé reste, contrôlé,
/// avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_taux_est_controle_a_la_date(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (s, e) = post(
        &m.c,
        "/api/v1/supplier-invoices",
        piece(&m, "2026-02-10", vec![ligne(&m, "100.00", "7.7")]),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "VAT_RATE_NOT_VALID_AT_DATE"),
        "{e}"
    );
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    let mut corps = piece(&m, "2026-02-10", vec![ligne(&m, "100.00", "7.7")]);
    corps["version"] = b["version"].clone();
    let (s, e) = put(
        &m.c,
        &format!("/api/v1/supplier-invoices/{}", b["id"]),
        corps,
    )
    .await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "VAT_RATE_NOT_VALID_AT_DATE"),
        "{e}"
    );
    // Un brouillon d'avant : ligne sans code à 7,7 % posée en base.
    sqlx::query(
        "UPDATE supplier_invoice_lines SET vat_code_id = NULL, vat_rate = 7.70 \
         WHERE supplier_invoice_id = ?",
    )
    .bind(b["id"].as_i64().unwrap())
    .execute(&pool)
    .await
    .unwrap();
    let (s, e) = valider(&m, &b).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "VAT_RATE_NOT_VALID_AT_DATE"),
        "{e}"
    );
    // 0 % : en vigueur (catégorie à 0 %), admis.
    let mut corps = piece(
        &m,
        "2026-02-12",
        vec![codee(&m, "100.00", "0", m.codes.achat_nul)],
    );
    corps["supplierInvoiceNumber"] = json!("Z0");
    let b0 = creer(&m, corps).await;
    let v = valider_ok(&m, &b0).await;
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            base(m.charge, dec!(100), m.codes.achat_nul, 1),
            simple(m.c.seeded.accounts["2000"], dec!(0), dec!(100)),
        ]
    );
    // Code sans taux à la date : l'envoyé reste et se contrôle.
    sqlx::query("UPDATE vat_codes SET rate_category = 'inexistante' WHERE id = ?")
        .bind(m.codes.invest)
        .execute(&pool)
        .await
        .unwrap();
    let mut corps = piece(
        &m,
        "2026-02-13",
        vec![codee(&m, "100.00", "8.1", m.codes.invest)],
    );
    corps["supplierInvoiceNumber"] = json!("ST");
    let b = creer(&m, corps.clone()).await;
    assert_eq!(
        b["warnings"],
        json!([{ "code": "VAT_RATE_MISSING_AT_DATE", "line": 1, "category": "inexistante" }])
    );
    corps["lines"][0]["vatRate"] = json!("7.7");
    corps["supplierInvoiceNumber"] = json!("ST2");
    let (s, e) = post(&m.c, "/api/v1/supplier-invoices", corps).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "VAT_RATE_NOT_VALID_AT_DATE"),
        "{e}"
    );
}

/// C-7a-12, M3b — la liste des taux change entre le brouillon et la
/// validation : aucun taux remplacé, total du brouillon, avertissement de groupe
/// dans `warnings` et dans l'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_validation_ne_remplace_aucun_taux(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    sqlx::query("UPDATE vat_rates SET rate = 8.50 WHERE company_id = ? AND category = 'normal'")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let v = valider_ok(&m, &b).await;
    assert_eq!(dec_de(&v["totalAmount"]), dec!(108.1));
    assert_eq!(dec_de(&v["lines"][0]["vatRate"]), dec!(8.1));
    assert_eq!(codes_d_avertissement(&v), vec!["VAT_AMOUNT_DEVIATION"]);
    let (_, _, _, details) = derniere_trace(&pool).await;
    assert_eq!(details["vatWarnings"], v["warnings"]);
}

// ---------------------------------------------------------------------------
// Proposition (AC-3)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_proposition_suit_le_taux_envoye_et_le_genre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let defaut = |code: Option<i64>| {
        let pool = pool.clone();
        let charge = m.charge;
        async move {
            sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
                .bind(code)
                .bind(charge)
                .execute(&pool)
                .await
                .unwrap();
        }
    };
    // Incompatible avec le taux envoyé : non posée (M9), total inchangé.
    defaut(Some(m.codes.achat_reduit)).await;
    let b = creer(
        &m,
        piece(&m, "2026-02-10", vec![ligne(&m, "100.00", "8.1")]),
    )
    .await;
    assert_eq!(b["lines"][0]["vatCodeId"], Value::Null);
    assert_eq!(
        b["warnings"],
        json!([{ "code": "VAT_CODE_PROPOSAL_NOT_APPLIED", "line": 1,
            "details": { "proposedVatCodeId": m.codes.achat_reduit, "source": "account",
                "sent": 8.1, "codeRate": 2.6 } }])
    );
    assert_eq!(dec_de(&b["totalAmount"]), dec!(108.1));
    // Compatible : posée, source `account`.
    let mut corps = piece(&m, "2026-02-10", vec![ligne(&m, "100.00", "2.6")]);
    corps["supplierInvoiceNumber"] = json!("P2");
    let b = creer(&m, corps).await;
    assert_eq!(b["lines"][0]["vatCodeId"], json!(m.codes.achat_reduit));
    assert_eq!(b["lines"][0]["vatCodeSource"], json!("account"));
    // Code saisi contraire : le taux du code remplace l'envoyé.
    let mut corps = piece(
        &m,
        "2026-02-10",
        vec![codee(&m, "100.00", "2.6", m.codes.achat)],
    );
    corps["supplierInvoiceNumber"] = json!("P3");
    let b = creer(&m, corps).await;
    assert_eq!(dec_de(&b["lines"][0]["vatRate"]), dec!(8.1));
    assert_eq!(
        b["warnings"],
        json!([{ "code": "VAT_RATE_FROM_CODE", "line": 1,
            "details": { "sent": 2.6, "applied": 8.1, "vatCodeId": m.codes.achat } }])
    );
    // Défaut d'acquisition, de vente, de correction ou étranger : sauté.
    for (i, code) in [
        m.codes.acq,
        m.codes.vente,
        m.codes.correction,
        m.codes.etranger,
    ]
    .into_iter()
    .enumerate()
    {
        defaut(Some(code)).await;
        let mut corps = piece(&m, "2026-02-10", vec![ligne(&m, "100.00", "8.1")]);
        corps["supplierInvoiceNumber"] = json!(format!("S{i}"));
        let b = creer(&m, corps).await;
        assert_eq!(b["lines"][0]["vatCodeId"], Value::Null, "{b}");
        assert_eq!(b["warnings"], json!([]), "{b}");
    }
    // Défaut d'achat : posé, et l'acquisition de sa famille rendue seulement.
    defaut(Some(m.codes.achat)).await;
    let mut corps = piece(&m, "2026-02-10", vec![ligne(&m, "100.00", "8.1")]);
    corps["supplierInvoiceNumber"] = json!("FAM");
    let b = creer(&m, corps).await;
    assert_eq!(b["lines"][0]["vatCodeId"], json!(m.codes.achat));
    assert_eq!(b["lines"][0]["acquisitionCodeId"], json!(m.codes.acq));
    // La route rend la proposition de l'enregistrement.
    let (s, r) = get(
        &m.c,
        &format!(
            "/api/v1/vat-codes/proposal?context=purchase_document&accountId={}&date=2026-02-10",
            m.charge
        ),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["vatCodeId"], json!(m.codes.achat));
    assert_eq!(r["source"], json!("account"));
    assert_eq!(r["acquisitionCodeId"], json!(m.codes.acq));
    let (s, e) = get(
        &m.c,
        &format!(
            "/api/v1/vat-codes/proposal?context=purchase_document&accountId={}&date=2026-02-10&productId=1",
            m.charge
        ),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (400, "VALIDATION_ERROR"), "{e}");
    let (s, e) = get(
        &m.c,
        "/api/v1/vat-codes/proposal?context=purchase_document&date=2026-02-10",
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (400, "VALIDATION_ERROR"), "{e}");
    // Une ligne de TVA seule n'est jamais proposée.
    let mut l = ligne(&m, "81.00", "0");
    l["declaredBaseAmount"] = json!("1000.00");
    let mut corps = piece(&m, "2026-02-10", vec![l]);
    corps["supplierInvoiceNumber"] = json!("TSN");
    let b = creer(&m, corps).await;
    assert_eq!(b["lines"][0]["vatCodeId"], Value::Null);
    assert_eq!(b["warnings"], json!([]));
    let (s, e) = valider(&m, &b).await;
    assert_eq!((s, code_erreur(&e)), (400, "VAT_CODE_REQUIRED"), "{e}");
    assert_eq!(
        e["error"]["details"]["lines"],
        json!([{ "position": 1, "proposedVatCodeId": null, "proposedSource": null }])
    );
}

// ---------------------------------------------------------------------------
// Convention, numéro TVA (AC-1, AC-13)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_convention_vient_de_l_annee_et_reste_au_put(pool: MySqlPool) {
    let m = monter(&pool).await;
    sqlx::query(
        "UPDATE vat_years SET prices_include_vat = TRUE WHERE company_id = ? AND year = 2026",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE contacts SET vat_number = 'CHE-109.322.551' WHERE id = ?")
        .bind(m.fournisseur)
        .execute(&pool)
        .await
        .unwrap();
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "108.10", "8.1", m.codes.achat)],
        ),
    )
    .await;
    assert_eq!(b["pricesIncludeVat"], json!(true));
    assert_eq!(dec_de(&b["totalAmount"]), dec!(108.1));
    assert_eq!(b["supplierVatNumber"], json!("CHE-109.322.551"));
    // `PUT` sans la convention, daté d'une autre année : garde la valeur du brouillon.
    let mut corps = piece(
        &m,
        "2025-02-10",
        vec![codee(&m, "108.10", "8.1", m.codes.achat)],
    );
    corps["version"] = b["version"].clone();
    let (s, b2) = put(
        &m.c,
        &format!("/api/v1/supplier-invoices/{}", b["id"]),
        corps.clone(),
    )
    .await;
    assert_eq!(s, 200, "{b2}");
    assert_eq!(b2["pricesIncludeVat"], json!(true));
    assert_eq!(b2["supplierVatNumber"], json!("CHE-109.322.551"));
    corps["version"] = b2["version"].clone();
    corps["pricesIncludeVat"] = json!(false);
    let (s, b3) = put(
        &m.c,
        &format!("/api/v1/supplier-invoices/{}", b["id"]),
        corps,
    )
    .await;
    assert_eq!(s, 200, "{b3}");
    assert_eq!(b3["pricesIncludeVat"], json!(false));
    assert_eq!(dec_de(&b3["totalAmount"]), dec!(116.86));
    let (_, g) = get(&m.c, &format!("/api/v1/supplier-invoices/{}", b["id"])).await;
    assert_eq!(g["supplierVatNumber"], json!("CHE-109.322.551"));
}

// ---------------------------------------------------------------------------
// Années non servies (AC-10)
// ---------------------------------------------------------------------------

/// TDFN : l'écriture d'avant (impôt préalable agrégé sans code, créanciers en
/// dernier), l'avertissement avec les lignes non comptées ; non assujetti :
/// même écriture, sans avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_annees_non_servies_gardent_l_ecriture_actuelle(pool: MySqlPool) {
    let m = monter_avec(
        &pool,
        &[
            // Revue de code P1 (L2) : le taux forfaitaire aussi.
            (
                2024,
                VatMethod::FlatRate,
                VatPeriodicity::HalfYearly,
                VatConsideration::Agreed,
            ),
            (
                2025,
                VatMethod::NetTaxRate,
                VatPeriodicity::HalfYearly,
                VatConsideration::Agreed,
            ),
            (
                2026,
                VatMethod::Effective,
                VatPeriodicity::Quarterly,
                VatConsideration::Received,
            ),
        ],
    )
    .await;
    let a = &m.c.seeded.accounts;
    let b = creer(
        &m,
        piece(
            &m,
            "2025-02-10",
            vec![
                ligne(&m, "100.00", "8.1"),
                codee(&m, "1000.00", "0", m.codes.acq),
            ],
        ),
    )
    .await;
    let v = valider_ok(&m, &b).await;
    // Story 86-4a (AC-16, AC-17, test 20) : la TDFN est servie — aucun
    // avertissement, aucun impôt préalable ; la ligne sans code est une charge
    // au brut, l'acquisition une base codée sans ligne de TVA.
    assert_eq!(v["warnings"], json!([]), "{v}");
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            simple(m.charge, dec!(108.1), dec!(0)),
            base(m.charge, dec!(1000), m.codes.acq, 1),
            simple(a["2000"], dec!(0), dec!(1108.1)),
        ]
    );
    // Reçu en méthode effective : servi depuis la Story 87-1a (codé, puis
    // différé) — une ligne sans code exige un code ; codée, sans compte d'impôt
    // préalable différé, la validation refuse (`vat_received_e2e.rs`).
    let mut corps = piece(&m, "2026-02-10", vec![ligne(&m, "100.00", "8.1")]);
    corps["supplierInvoiceNumber"] = json!("R1");
    let b = creer(&m, corps).await;
    let (s, v) = valider(&m, &b).await;
    assert_eq!(
        (s, v["error"]["code"].as_str()),
        (400, Some("VAT_CODE_REQUIRED")),
        "{v}"
    );
    // Taux forfaitaire (Story 86-4a, AC-18, test 21) : servi comme la TDFN ; la
    // TVA d'importation (TVA seule, sans code) écrite en charge non codée, aucun
    // impôt préalable.
    let mut seule = ligne(&m, "40.00", "0");
    seule["declaredBaseAmount"] = json!("500.00");
    let b = creer(
        &m,
        piece(&m, "2024-03-10", vec![ligne(&m, "100.00", "8.1"), seule]),
    )
    .await;
    let v = valider_ok(&m, &b).await;
    assert_eq!(v["warnings"], json!([]), "{v}");
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            simple(m.charge, dec!(108.1), dec!(0)),
            simple(m.charge, dec!(40), dec!(0)),
            simple(a["2000"], dec!(0), dec!(148.1)),
        ]
    );
    // Story 85-7b (revue de code P3, MEDIUM-1) : le code sans impôt préalable,
    // défaut du compte, n'est ni posé au brouillon ni rendu par la route en TDFN
    // et au forfait ; en méthode effective, il l'est (la règle est la méthode).
    let sansip = code(
        &pool,
        m.c.seeded.company_id,
        ("SI", "CH"),
        "purchase",
        None,
        None,
    )
    .await;
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(sansip)
        .bind(m.charge)
        .execute(&pool)
        .await
        .unwrap();
    for (i, (date, methode, attendu)) in [
        ("2025-03-10", "net_tax_rate", Value::Null),
        ("2024-03-11", "flat_rate", Value::Null),
        ("2026-03-12", "effective", json!(sansip)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut corps = piece(&m, date, vec![ligne(&m, "50.00", "0")]);
        corps["supplierInvoiceNumber"] = json!(format!("SI{i}"));
        let b = creer(&m, corps).await;
        assert_eq!(b["lines"][0]["vatCodeId"], attendu, "{methode} : {b}");
        assert_eq!(b["warnings"], json!([]), "{methode} : {b}");
        let (s, r) = get(
            &m.c,
            &format!(
                "/api/v1/vat-codes/proposal?context=purchase_document&accountId={}&date={date}",
                m.charge
            ),
        )
        .await;
        assert_eq!(s, 200, "{r}");
        assert_eq!(r["vatCodeId"], attendu, "{methode} : {r}");
        assert_eq!(r["method"], json!(methode), "{r}");
    }
}

/// Revue de code P1 (M1) — les refus neufs de l'écriture d'achat précèdent
/// l'exercice (comme le rôle du compte de TVA due d'une facture client) : une
/// pièce datée hors de tout exercice reçoit `SUPPLIER_VAT_ACCOUNT_INVALID`, puis
/// `VAT_ACQUISITION_RATE_MISSING`, avant `FISCAL_YEAR_INVALID`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_neufs_precedent_l_exercice(pool: MySqlPool) {
    // Le semis couvre 2020-2030 : 2031 n'a pas d'exercice.
    let m = monter_avec(
        &pool,
        &[effective_trimestrielle(2024), effective_trimestrielle(2031)],
    )
    .await;
    let cid = m.c.seeded.company_id;
    let regle = |compte: i64| {
        sqlx::query(
            "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ? \
             WHERE company_id = ?",
        )
        .bind(compte)
        .bind(cid)
    };
    let b = creer(
        &m,
        piece(
            &m,
            "2031-02-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    regle(m.c.seeded.accounts["1000"])
        .execute(&pool)
        .await
        .unwrap();
    let (s, e) = valider(&m, &b).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "SUPPLIER_VAT_ACCOUNT_INVALID"),
        "{e}"
    );
    // Le message nomme le compte et renvoie à l'administrateur (#1924).
    let message = e["error"]["message"].as_str().unwrap();
    assert!(message.contains("1000"), "{message}");
    assert!(message.contains("administrateur"), "{message}");
    assert!(
        message.contains("Administration → Facturation"),
        "{message}"
    );
    regle(m.c.impot_prealable).execute(&pool).await.unwrap();
    // Acquisition sans taux à la date : avant l'exercice aussi.
    sqlx::query("UPDATE vat_codes SET rate_category = 'inexistante' WHERE id = ?")
        .bind(m.codes.acq)
        .execute(&pool)
        .await
        .unwrap();
    let bq = creer(
        &m,
        piece(
            &m,
            "2031-02-11",
            vec![codee(&m, "100.00", "0", m.codes.acq)],
        ),
    )
    .await;
    let (s, e) = valider(&m, &bq).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "VAT_ACQUISITION_RATE_MISSING"),
        "{e}"
    );
    // Revue de code P2 (LOW-2) — le rôle du compte de TVA due d'une acquisition
    // se juge lui aussi avant l'exercice.
    let bd = creer(
        &m,
        piece(
            &m,
            "2031-02-12",
            vec![codee(&m, "100.00", "0", m.codes.acq_405)],
        ),
    )
    .await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(m.c.seeded.accounts["2000"])
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let (s, e) = valider(&m, &bd).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "SUPPLIER_VAT_ACCOUNT_INVALID"),
        "{e}"
    );
    assert_eq!(
        e["error"]["details"],
        json!({ "role": "VatPayable", "setting": "vatPayable", "reason": "wrong_role" })
    );
    let message = e["error"]["message"].as_str().unwrap();
    assert!(message.contains("2000"), "{message}");
    assert!(message.contains("TVA due"), "{message}");
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(m.c.tva_due)
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    // Le reste en ordre : l'exercice manquant se dit.
    let (s, e) = valider(&m, &b).await;
    assert_eq!((s, code_erreur(&e)), (400, "FISCAL_YEAR_INVALID"), "{e}");
}

/// Revue de code P1 (L2) — une acquisition à un code déductible à 50 %, par HTTP :
/// la moitié de l'impôt dû déduite, l'autre à la charge de la ligne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_acquisition_deductible_a_moitie(pool: MySqlPool) {
    let m = monter(&pool).await;
    sqlx::query("UPDATE vat_codes SET deductible_pct = 50 WHERE id = ?")
        .bind(m.codes.acq)
        .execute(&pool)
        .await
        .unwrap();
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "1000.00", "0", m.codes.acq)],
        ),
    )
    .await;
    assert_eq!(dec_de(&b["lines"][0]["deductibleVat"]), dec!(40.5));
    assert_eq!(dec_de(&b["lines"][0]["nonDeductibleVat"]), dec!(40.5));
    let v = valider_ok(&m, &b).await;
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            base(m.charge, dec!(1000), m.codes.acq, 1),
            simple(m.charge, dec!(40.5), dec!(0)),
            tax(m.c.impot_prealable, (dec!(40.5), dec!(0)), m.codes.acq, 1),
            simple(m.c.seeded.accounts["2000"], dec!(0), dec!(1000)),
            tax(m.c.tva_due, (dec!(0), dec!(81)), m.codes.acq, 1),
        ]
    );
}

/// Un compte bancaire de la société, relié au compte `1100` du grand livre.
async fn compte_bancaire(m: &M) -> i64 {
    use kesh_db::entities::NewBankAccount;
    let id = kesh_db::repositories::bank_accounts::create(
        &m.c.pool,
        NewBankAccount {
            company_id: m.c.seeded.company_id,
            bank_name: "Banque fictive".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: false,
        },
    )
    .await
    .unwrap()
    .id;
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(m.c.seeded.accounts["1100"])
        .bind(id)
        .execute(&m.c.pool)
        .await
        .unwrap();
    id
}

/// Une pièce d'acquisition validée, payable par virement ; rend sa réponse.
async fn acquisition_validee(m: &M, date: &str, montant: &str) -> Value {
    let mut corps = piece(m, date, vec![codee(m, montant, "0", m.codes.acq)]);
    corps["creditorIban"] = json!("CH5604835012345678009");
    let b = creer(m, corps).await;
    valider_ok(m, &b).await
}

/// `(compte, crédit, code TVA, clé de lettrage)` des lignes au crédit d'une écriture.
async fn credits_lettres(
    pool: &MySqlPool,
    entree: i64,
) -> Vec<(i64, Decimal, Option<i64>, Option<i64>)> {
    sqlx::query_as(
        "SELECT account_id, credit, vat_code_id, lettering_key FROM journal_entry_lines \
         WHERE entry_id = ? AND credit > 0 ORDER BY id",
    )
    .bind(entree)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Revue de code P1 (L1, AC-16) — une pièce à acquisition se règle par un lot de
/// paiement et par un règlement groupé au montant du créancier, et se lettre sur
/// sa ligne de dette, jamais sur la TVA due.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_acquisition_se_regle_en_lot_et_en_groupe(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let banque = compte_bancaire(&m).await;
    // (1) Le lot de paiement.
    let v = acquisition_validee(&m, "2026-02-10", "1000.00").await;
    let (s, lot) = post(
        &m.c,
        "/api/v1/payment-batches",
        json!({ "bankAccountId": banque, "requestedExecutionDate": "2026-03-01",
            "supplierInvoiceIds": [v["id"]] }),
    )
    .await;
    assert_eq!(s, 200, "{lot}");
    assert_eq!(lot["failed"], json!([]), "{lot}");
    let (s, c) = post(
        &m.c,
        &format!("/api/v1/payment-batches/{}/confirm", lot["batch"]["id"]),
        json!({ "paymentDate": "2026-03-02" }),
    )
    .await;
    assert_eq!(s, 200, "{c}");
    let (_, g) = get(&m.c, &format!("/api/v1/supplier-invoices/{}", v["id"])).await;
    assert_eq!(g["status"], json!("paid"), "{g}");
    let reglement: Vec<(i64, Decimal)> = sqlx::query_as(
        "SELECT account_id, debit FROM journal_entry_lines WHERE entry_id = ? AND debit > 0",
    )
    .bind(g["settlementJournalEntryId"].as_i64().unwrap())
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        reglement
            .iter()
            .filter(|(c, _)| *c == a["2000"])
            .map(|(_, d)| d.normalize())
            .collect::<Vec<_>>(),
        vec![dec!(1000)],
        "{reglement:?}"
    );
    // Le lettrage : la dette lettrée, la TVA due jamais.
    let credits = credits_lettres(&pool, v["purchaseJournalEntryId"].as_i64().unwrap()).await;
    assert_eq!(credits.len(), 2, "{credits:?}");
    assert_eq!((credits[0].0, credits[0].2), (a["2000"], None));
    assert!(credits[0].3.is_some(), "dette lettrée : {credits:?}");
    assert_eq!(credits[1].0, m.c.tva_due);
    assert_eq!(credits[1].3, None, "TVA due non lettrée : {credits:?}");
    // (2) Le règlement groupé de deux acquisitions par un débit du relevé.
    let v2 = acquisition_validee(&m, "2026-02-11", "300.00").await;
    let v3 = acquisition_validee(&m, "2026-02-12", "200.00").await;
    let tx = transaction_debit(&m, banque, "-500.00", "2026-03-05").await;
    let (s, r) = post(
        &m.c,
        "/api/v1/reconciliation/accept",
        json!({ "bankAccountId": banque, "proposals": [{ "type": "supplier_invoice_group",
            "bankTransactionId": tx, "supplierInvoiceIds": [v2["id"], v3["id"]] }] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["failed"], json!([]), "{r}");
    for v in [&v2, &v3] {
        let (_, g) = get(&m.c, &format!("/api/v1/supplier-invoices/{}", v["id"])).await;
        assert_eq!(g["status"], json!("paid"), "{g}");
        let credits = credits_lettres(&pool, v["purchaseJournalEntryId"].as_i64().unwrap()).await;
        assert!(credits[0].3.is_some(), "dette lettrée : {credits:?}");
        assert_eq!(credits[1].3, None, "TVA due non lettrée : {credits:?}");
    }
}

/// Une transaction au débit, importée sur le compte bancaire `banque`.
async fn transaction_debit(m: &M, banque: i64, montant: &str, le: &str) -> i64 {
    use kesh_db::entities::{BankImportSourceFormat, NewBankImport, NewBankTransaction};
    let jour = chrono::NaiveDate::parse_from_str(le, "%Y-%m-%d").unwrap();
    let mut tx = m.c.pool.begin().await.unwrap();
    let (_, txs) = kesh_db::repositories::bank_imports::create_with_transactions(
        &mut tx,
        NewBankImport {
            company_id: m.c.seeded.company_id,
            bank_account_id: banque,
            filename: "releve.xml".into(),
            file_hash: format!(
                "{:0>64}",
                format!("{banque}{montant}{le}").replace(['-', '.'], "")
            ),
            source_format: BankImportSourceFormat::Camt053V04,
            statement_id: Some(format!("ACQ-{le}")),
            period_from: jour,
            period_to: jour,
            opening_balance: None,
            closing_balance: None,
            transaction_count: 1,
            imported_by_user_id: m.c.seeded.admin_user_id,
        },
        vec![NewBankTransaction {
            company_id: m.c.seeded.company_id,
            bank_account_id: banque,
            booking_date: jour,
            value_date: Some(jour),
            amount: montant.parse().unwrap(),
            currency: "CHF".into(),
            reference: None,
            details: "Paiement groupé".into(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: Some("Fournisseur fictif SA".into()),
            counterparty_email: None,
            provider_type: None,
        }],
    )
    .await
    .expect("import");
    tx.commit().await.unwrap();
    txs[0].id
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn hors_assujettissement_l_ecriture_est_inchangee(pool: MySqlPool) {
    let m = monter_avec(&pool, &[]).await;
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![ligne(&m, "100.05", "8.1"), ligne(&m, "10.00", "2.6")],
        ),
    )
    .await;
    let v = valider_ok(&m, &b).await;
    assert_eq!(v["warnings"], json!([]));
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            simple(m.charge, dec!(100.05), dec!(0)),
            simple(m.charge, dec!(10), dec!(0)),
            simple(m.c.impot_prealable, dec!(8.36), dec!(0)),
            simple(m.c.seeded.accounts["2000"], dec!(0), dec!(118.41)),
        ]
    );
}

// ---------------------------------------------------------------------------
// Comptes de TVA (AC-17)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_comptes_de_tva_sont_juges_avant_l_ecriture(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let a = &m.c.seeded.accounts;
    let regle = |colonne: &'static str, compte: Option<i64>| {
        let pool = pool.clone();
        async move {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "UPDATE company_invoice_settings SET {colonne} = ? WHERE company_id = ?"
            )))
            .bind(compte)
            .bind(cid)
            .execute(&pool)
            .await
            .unwrap();
        }
    };
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    regle("default_vat_recoverable_account_id", None).await;
    let (s, e) = valider(&m, &b).await;
    assert_eq!((s, code_erreur(&e)), (400, "CONFIGURATION_REQUIRED"), "{e}");
    regle("default_vat_recoverable_account_id", Some(a["1000"])).await;
    let (s, e) = valider(&m, &b).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "SUPPLIER_VAT_ACCOUNT_INVALID"),
        "{e}"
    );
    assert_eq!(
        e["error"]["details"],
        json!({ "role": "VatRecoverable", "setting": "vatRecoverable", "reason": "wrong_role" })
    );
    regle(
        "default_vat_recoverable_account_id",
        Some(m.c.impot_prealable),
    )
    .await;
    // Acquisition : la TVA due d'un autre rôle.
    let mut corps = piece(
        &m,
        "2026-02-10",
        vec![codee(&m, "100.00", "0", m.codes.acq)],
    );
    corps["supplierInvoiceNumber"] = json!("Q");
    let bq = creer(&m, corps).await;
    regle("default_vat_payable_account_id", Some(a["2000"])).await;
    let (s, e) = valider(&m, &bq).await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "SUPPLIER_VAT_ACCOUNT_INVALID"),
        "{e}"
    );
    assert_eq!(e["error"]["details"]["role"], json!("VatPayable"));
    assert_eq!(e["error"]["details"]["setting"], json!("vatPayable"));
    regle("default_vat_payable_account_id", None).await;
    let (s, e) = valider(&m, &bq).await;
    assert_eq!((s, code_erreur(&e)), (400, "CONFIGURATION_REQUIRED"), "{e}");
    // Revue de code P2 (LOW-1) — impôt préalable ABSENT et TVA due au mauvais
    // rôle : l'absence garde sa priorité (celle de l'assembleur), le rôle du
    // compte suivant n'est pas jugé avant elle.
    regle("default_vat_payable_account_id", Some(a["2000"])).await;
    regle("default_vat_recoverable_account_id", None).await;
    let (s, e) = valider(&m, &bq).await;
    assert_eq!((s, code_erreur(&e)), (400, "CONFIGURATION_REQUIRED"), "{e}");
    regle(
        "default_vat_recoverable_account_id",
        Some(m.c.impot_prealable),
    )
    .await;
    // Rien n'est écrit, aucun numéro consommé.
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM supplier_invoices WHERE company_id = ? AND internal_number IS NOT NULL",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0);
}

// ---------------------------------------------------------------------------
// Gel (AC-11)
// ---------------------------------------------------------------------------

/// Une période déposée : la validation d'une pièce codée (`VAT_PERIOD_FILED`),
/// la dévalidation d'une pièce comptée (`VAT_RETURN_FROZEN`) et son annulation
/// (`VAT_PERIOD_FILED`, rang de la queue d'annulation, story 85-5).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_gel_tient_sur_chaque_geste(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    let v = valider_ok(&m, &b).await;
    deposer_t1_2026(&m, v["purchaseJournalEntryId"].as_i64().unwrap()).await;
    let mut corps = piece(
        &m,
        "2026-03-01",
        vec![codee(&m, "100.00", "8.1", m.codes.achat)],
    );
    corps["supplierInvoiceNumber"] = json!("G2");
    let b2 = creer(&m, corps).await;
    let (s, e) = valider(&m, &b2).await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
    let id = v["id"].as_i64().unwrap();
    let (s, e) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id}/unvalidate"),
        json!({ "version": v["version"] }),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_RETURN_FROZEN"), "{e}");
    let (s, e) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id}/cancel"),
        json!({ "version": v["version"] }),
    )
    .await;
    // Story 85-5 (revue de code P4) : la contre-passation est une écriture neuve,
    // comptée par aucun décompte — la cause est la période déposée, fixée.
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
}

/// Story 85-5 (revue de code P4, M3) — l'annulation d'une facture fournisseur
/// dont l'écriture d'achat codée est datée d'une période de TVA déposée : la
/// lecture l'annonce (`cancellable = false`, `VAT_PERIOD_FILED`, la période en
/// étiquette), le clic est refusé (`409`) ; une facture codée d'une période non
/// déposée reste annulable, et s'annule.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_annulation_d_un_achat_code_en_periode_deposee_est_annoncee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let b = creer(
        &m,
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    let v = valider_ok(&m, &b).await;
    let b2 = creer(
        &m,
        piece(
            &m,
            "2026-04-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    let v2 = valider_ok(&m, &b2).await;
    // Revue de code P5 (L-b) : une écriture d'achat **non codée** du T1 — montage
    // d'une pièce antérieure au codage, ses attributs de TVA retirés par SQL.
    // Seule l'écriture d'achat est décodée : les lignes de la facture restent
    // codées, sans effet ici, la queue d'annulation ne lisant que l'écriture.
    let b3 = creer(
        &m,
        piece(
            &m,
            "2026-02-11",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    let v3 = valider_ok(&m, &b3).await;
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_code_id = NULL, vat_role = NULL, \
         vat_group = NULL, vat_base_amount = NULL WHERE entry_id = ?",
    )
    .bind(v3["purchaseJournalEntryId"].as_i64().unwrap())
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(v["cancellable"], json!(true), "témoin avant le dépôt : {v}");
    deposer_t1_2026(&m, v["purchaseJournalEntryId"].as_i64().unwrap()).await;
    let id = v["id"].as_i64().unwrap();
    let (s, g) = get(&m.c, &format!("/api/v1/supplier-invoices/{id}")).await;
    assert_eq!(s, 200, "{g}");
    assert_eq!(g["cancellable"], json!(false), "{g}");
    assert_eq!(g["cancelBlockedBy"], "VAT_PERIOD_FILED", "{g}");
    assert_eq!(g["cancelBlockedLabel"], "2026-01-01/2026-03-31", "{g}");
    let (s, e) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id}/cancel"),
        json!({ "version": g["version"] }),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
    // Cas négatif (revue de code P5, L-b) : écriture non codée, période déposée —
    // annoncée annulable, et annulée.
    let id3 = v3["id"].as_i64().unwrap();
    let (_, g3) = get(&m.c, &format!("/api/v1/supplier-invoices/{id3}")).await;
    assert_eq!(g3["cancellable"], json!(true), "{g3}");
    let (s, e) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id3}/cancel"),
        json!({ "version": g3["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{e}");
    // Cas négatif : période non déposée.
    let id2 = v2["id"].as_i64().unwrap();
    let (_, g2) = get(&m.c, &format!("/api/v1/supplier-invoices/{id2}")).await;
    assert_eq!(g2["cancellable"], json!(true), "{g2}");
    let (s, e) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id2}/cancel"),
        json!({ "version": g2["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{e}");
}

/// Dépose le T1 2026 en y comptant l'écriture `je` (montage du dépôt de l'Epic 84).
async fn deposer_t1_2026(m: &M, je: i64) {
    use kesh_core::accounting::vat_form::{
        EntreeFormulaire, PeriodeCalendaire, calculer_formulaire,
    };
    use kesh_core::accounting::vat_lines::VatLineRole;
    use kesh_core::accounting::vat_returns::{
        EnteteFige, LigneInstantanee, VatReturnKind, instantane_du_formulaire,
    };
    use kesh_core::accounting::vat_settings::{Inscription, ReglageAnnee};
    use kesh_db::repositories::vat_returns as vr;
    use std::collections::HashMap;
    let s = &m.c.seeded;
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
    let instantane = instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete)
        .unwrap()
        .0;
    let instant: NaiveDateTime = d(2027, 1, 10).and_hms_opt(10, 0, 0).unwrap();
    let ligne = LigneInstantanee {
        journal_entry_id: je,
        journal_entry_line_id: 1,
        entry_number: 1,
        entry_date: d(2026, 2, 10),
        account_id: m.charge,
        account_number: "4000".into(),
        vat_code_id: m.codes.achat,
        vat_code: "AN".into(),
        rate_category: Some("normal".into()),
        vat_role: VatLineRole::Base,
        line_amount: dec!(100),
        form_box: Some(400),
        rate: Some(dec!(8.1)),
        amount: dec!(0),
        base_amount: dec!(100),
    };
    let mut tx = m.c.pool.begin().await.unwrap();
    let r = vr::create_draft_in_tx(
        &mut tx,
        s.company_id,
        s.admin_user_id,
        instant,
        VatReturnKind::Initial,
        None,
        &instantane,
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
}

// ---------------------------------------------------------------------------
// Complétion d'une pièce importée (AC-16, C-7a-13, M3c)
// ---------------------------------------------------------------------------

async fn document(m: &M, montant: Decimal) -> i64 {
    use kesh_db::entities::imported_supplier_invoice::NewImportedSupplierInvoice;
    let new = NewImportedSupplierInvoice {
        company_id: m.c.seeded.company_id,
        file_hash: format!("hash-{montant}-{}", m.fournisseur),
        storage_path: "x.png".into(),
        original_filename: "facture.png".into(),
        mime_type: "image/png".into(),
        byte_size: 1234,
        creditor_iban: Some("CH9300762011623852957".into()),
        is_qr_iban: Some(false),
        creditor_address_type: Some("K".into()),
        creditor_name: Some("Fournisseur fictif SA".into()),
        creditor_line1: Some("Rue du Lac 1".into()),
        creditor_line2: Some("2501 Biel".into()),
        creditor_postal_code: None,
        creditor_town: None,
        creditor_country: Some("CH".into()),
        reference_type: Some("NON".into()),
        reference_value: None,
        amount: Some(montant),
        currency: Some("CHF".into()),
        unstructured_message: None,
        billing_information: None,
    };
    kesh_db::repositories::imported_supplier_invoices::create(&m.c.pool, &new)
        .await
        .expect("document")
        .id
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_completion_juge_l_ecart_sur_le_brut_resolu(pool: MySqlPool) {
    let m = monter(&pool).await;
    // Acquisition envoyée à 8,1 % : le total est le montant facturé (admis).
    let doc = document(&m, dec!(1000.00)).await;
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/imported-supplier-invoices/{doc}/complete"),
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "1000.00", "8.1", m.codes.acq)],
        ),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(dec_de(&b["totalAmount"]), dec!(1000));
    assert_eq!(codes_d_avertissement(&b), vec!["VAT_RATE_FROM_CODE"]);
    // Année en TTC, corps sans la convention : le brut est le montant saisi.
    sqlx::query(
        "UPDATE vat_years SET prices_include_vat = TRUE WHERE company_id = ? AND year = 2025",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let doc = document(&m, dec!(108.10)).await;
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/imported-supplier-invoices/{doc}/complete"),
        piece(
            &m,
            "2025-02-10",
            vec![codee(&m, "108.10", "8.1", m.codes.achat)],
        ),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["pricesIncludeVat"], json!(true));
    assert_eq!(dec_de(&b["totalAmount"]), dec!(108.1));
    // Un code d'une autre forme se nomme avant l'écart ; l'écart reste refusé.
    let doc = document(&m, dec!(50.00)).await;
    let (s, e) = post(
        &m.c,
        &format!("/api/v1/imported-supplier-invoices/{doc}/complete"),
        piece(&m, "2026-02-10", vec![ligne(&m, "100.00", "7.7")]),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&e)),
        (400, "VAT_RATE_NOT_VALID_AT_DATE"),
        "{e}"
    );
    let (s, e) = post(
        &m.c,
        &format!("/api/v1/imported-supplier-invoices/{doc}/complete"),
        piece(
            &m,
            "2026-02-10",
            vec![codee(&m, "100.00", "8.1", m.codes.achat)],
        ),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (400, "AMOUNT_MISMATCH"), "{e}");
    assert_eq!(
        e["error"]["details"],
        json!({ "expected": "50.0000", "actual": "108.10" })
    );
}

/// Revue de code P1 (L2, AC-1) — un code d'une autre société est refusé à la
/// complétion aussi, sans fuite ; le document reste à compléter.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_completion_refuse_un_code_d_une_autre_societe(pool: MySqlPool) {
    let m = monter(&pool).await;
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre fictive SA', 'Rue 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let etranger = code(
        &pool,
        autre,
        ("ZZ", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let doc = document(&m, dec!(108.10)).await;
    let (s, e) = post(
        &m.c,
        &format!("/api/v1/imported-supplier-invoices/{doc}/complete"),
        piece(&m, "2026-02-10", vec![codee(&m, "100.00", "8.1", etranger)]),
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (400, "VAT_CODE_NOT_FOUND"), "{e}");
    assert_eq!(
        e["error"]["details"],
        json!({ "line": 1, "vatCodeId": etranger })
    );
    let statut: String =
        sqlx::query_scalar("SELECT status FROM imported_supplier_invoices WHERE id = ?")
            .bind(doc)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(statut, "to_complete");
}

// ---------------------------------------------------------------------------
// L'achat sans impôt préalable (revue de code P2, M3 ; registre C-0-17)
// ---------------------------------------------------------------------------

/// Les avertissements d'une réponse, vides s'il n'y en a aucun.
fn avertissements(v: &Value) -> Vec<String> {
    v.get("warnings")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|w| w["code"].as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Un code d'achat sans chiffre ni catégorie (comme `SANSIP` du jeu) : la
/// ligne sans TVA d'une année servie se code, s'écrit sur sa seule base (aucune
/// ligne de TVA, aucune base déclarée), se propose par le défaut du compte ; un
/// fournisseur étranger l'avertit (impôt sur les acquisitions), jamais un refus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_achat_sans_impot_prealable(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let sansip = code(&pool, cid, ("SI", "CH"), "purchase", None, None).await;
    // Fournisseur suisse : aucun avertissement, écriture sur la base seule.
    let b = creer(
        &m,
        piece(&m, "2026-02-10", vec![codee(&m, "100.00", "0", sansip)]),
    )
    .await;
    assert_eq!(b["lines"][0]["vatCodeId"], json!(sansip));
    assert!(avertissements(&b).is_empty(), "{b}");
    assert_eq!(dec_de(&b["totalAmount"]), dec!(100));
    let v = valider_ok(&m, &b).await;
    assert!(avertissements(&v).is_empty(), "{v}");
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            base(m.charge, dec!(100), sansip, 1),
            simple(m.c.seeded.accounts["2000"], dec!(0), dec!(100)),
        ]
    );
    // La proposition : le défaut du compte, taux 0 compatible.
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(sansip)
        .bind(m.charge)
        .execute(&pool)
        .await
        .unwrap();
    let b = creer(&m, piece(&m, "2026-02-11", vec![ligne(&m, "50.00", "0")])).await;
    assert_eq!(b["lines"][0]["vatCodeId"], json!(sansip));
    assert_eq!(b["lines"][0]["vatCodeSource"], json!("account"));
    sqlx::query("UPDATE accounts SET default_vat_code_id = NULL WHERE id = ?")
        .bind(m.charge)
        .execute(&pool)
        .await
        .unwrap();
    // Fournisseur étranger : avertissement au brouillon et à la validation.
    let etranger: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, \
         address_country) VALUES (?, 'Entreprise', 'Fournisseur étranger fictif', FALSE, TRUE, 'DE') \
         RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut corps = piece(
        &m,
        "2026-02-12",
        vec![
            codee(&m, "80.00", "8.1", m.codes.achat),
            codee(&m, "30.00", "0", sansip),
        ],
    );
    corps["contactId"] = json!(etranger);
    let b = creer(&m, corps).await;
    assert_eq!(
        b["warnings"],
        json!([{ "code": "VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX", "line": 2 }])
    );
    let v = valider_ok(&m, &b).await;
    assert_eq!(
        avertissements(&v),
        vec!["VAT_FOREIGN_SUPPLIER_NO_INPUT_TAX".to_string()]
    );
    // Aucune ligne de TVA pour le code sans impôt préalable.
    let lignes = ecriture_de(&pool, &v).await;
    assert!(
        lignes
            .iter()
            .all(|l| !(l.3 == Some(sansip) && l.4.as_deref() == Some("tax"))),
        "{lignes:?}"
    );
}

/// Revue de code P3 (HIGH-1) — une ligne « sans impôt préalable » ne porte jamais de
/// TVA : TVA saisie > 0 et TVA seule refusées (`SUPPLIER_LINE_VAT_NOT_ALLOWED`) au
/// brouillon comme à la validation d'un brouillon enregistré avant ; jamais proposé
/// sur une ligne qui porte une TVA ; la pièce valide n'écrit aucune ligne `tax` et le
/// décompte l'accepte sans avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_achat_sans_impot_prealable_ne_porte_jamais_de_tva(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let sansip = code(&pool, cid, ("SI", "CH"), "purchase", None, None).await;
    let refus = |e: &Value, champ: &str| {
        assert_eq!(code_erreur(e), "SUPPLIER_LINE_VAT_NOT_ALLOWED", "{e}");
        assert_eq!(
            e["error"]["details"],
            json!({ "line": 1, "field": champ }),
            "{e}"
        );
        let message = e["error"]["message"].as_str().unwrap();
        assert!(message.contains("sans impôt préalable"), "{message}");
    };
    // Brouillon : TVA saisie > 0.
    let mut l = codee(&m, "100.00", "0", sansip);
    l["vatAmount"] = json!("8.10");
    let (s, e) = post(
        &m.c,
        "/api/v1/supplier-invoices",
        piece(&m, "2026-02-10", vec![l]),
    )
    .await;
    assert_eq!(s, 400, "{e}");
    refus(&e, "vatAmount");
    // Une TVA facturée nulle passe.
    let mut l = codee(&m, "100.00", "0", sansip);
    l["vatAmount"] = json!("0.00");
    creer(&m, piece(&m, "2026-02-10", vec![l])).await;
    // Brouillon : TVA seule.
    let mut l = codee(&m, "81.00", "0", sansip);
    l["declaredBaseAmount"] = json!("1000.00");
    let (s, e) = post(
        &m.c,
        "/api/v1/supplier-invoices",
        piece(&m, "2026-02-11", vec![l]),
    )
    .await;
    assert_eq!(s, 400, "{e}");
    refus(&e, "vatCodeId");
    // Validation d'un brouillon enregistré avant : TVA saisie posée en base…
    let b = creer(
        &m,
        piece(&m, "2026-02-12", vec![codee(&m, "100.00", "0", sansip)]),
    )
    .await;
    let poser = |sql: &'static str| {
        let pool = pool.clone();
        let id = b["id"].as_i64().unwrap();
        async move {
            sqlx::query(sql).bind(id).execute(&pool).await.unwrap();
        }
    };
    poser("UPDATE supplier_invoice_lines SET vat_amount = 8.10 WHERE supplier_invoice_id = ?")
        .await;
    let (s, e) = valider(&m, &b).await;
    assert_eq!(s, 400, "{e}");
    refus(&e, "vatAmount");
    // … puis en TVA seule.
    poser(
        "UPDATE supplier_invoice_lines SET vat_amount = NULL, declared_base_amount = 1000 \
         WHERE supplier_invoice_id = ?",
    )
    .await;
    let (s, e) = valider(&m, &b).await;
    assert_eq!(s, 400, "{e}");
    refus(&e, "vatCodeId");
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM supplier_invoices WHERE company_id = ? AND internal_number IS NOT NULL",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 0, "aucune pièce validée");
    // La proposition n'est pas posée sur une ligne qui porte une TVA.
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(sansip)
        .bind(m.charge)
        .execute(&pool)
        .await
        .unwrap();
    let mut l = ligne(&m, "100.00", "0");
    l["vatAmount"] = json!("5.00");
    let p = creer(&m, piece(&m, "2026-02-13", vec![l])).await;
    assert_eq!(p["lines"][0]["vatCodeId"], Value::Null, "{p}");
    // La ligne reste sans code, à 0 % : sa TVA saisie s'écarte aussi de l'attendue.
    assert_eq!(
        codes_d_avertissement(&p),
        vec!["VAT_CODE_PROPOSAL_NOT_APPLIED", "VAT_AMOUNT_DEVIATION"]
    );
    // Revue de code P4 (MEDIUM-1) : à sa validation (année servie), `VAT_CODE_REQUIRED`
    // ne propose pas non plus le code sans impôt préalable.
    let (s, e) = valider(&m, &p).await;
    assert_eq!((s, code_erreur(&e)), (400, "VAT_CODE_REQUIRED"), "{e}");
    assert_eq!(
        e["error"]["details"]["lines"][0]["proposedVatCodeId"],
        Value::Null,
        "{e}"
    );
    sqlx::query("UPDATE accounts SET default_vat_code_id = NULL WHERE id = ?")
        .bind(m.charge)
        .execute(&pool)
        .await
        .unwrap();
    // Une pièce sans TVA : aucune ligne `tax`, le décompte l'accepte.
    let ok = creer(
        &m,
        piece(&m, "2026-02-14", vec![codee(&m, "70.00", "0", sansip)]),
    )
    .await;
    let v = valider_ok(&m, &ok).await;
    let lignes = ecriture_de(&pool, &v).await;
    assert!(
        lignes.iter().all(|l| l.4.as_deref() != Some("tax")),
        "{lignes:?}"
    );
    let (_, f) = get(&m.c, "/api/v1/vat-periods/2026/1/form").await;
    assert_eq!(f["warnings"], json!([]), "{f}");
}

// ---------------------------------------------------------------------------
// Garde de source (C-7a-16, C-7a-21, M10)
// ---------------------------------------------------------------------------

/// Aucune comparaison de méthode ni de mode dans le code de la facture
/// fournisseur : la condition « année servie » est le prédicat partagé.
#[test]
fn la_condition_annee_servie_n_est_pas_recopiee() {
    let sources = [
        (
            "kesh-db supplier_invoices.rs",
            include_str!("../../kesh-db/src/repositories/supplier_invoices.rs"),
        ),
        (
            "kesh-db supplier_documents_vat.rs",
            include_str!("../../kesh-db/src/repositories/supplier_documents_vat.rs"),
        ),
        (
            "kesh-db imported_supplier_invoices.rs",
            include_str!("../../kesh-db/src/repositories/imported_supplier_invoices.rs"),
        ),
        (
            "kesh-api supplier_invoices.rs",
            include_str!("../src/routes/supplier_invoices.rs"),
        ),
        (
            "kesh-api imported_supplier_invoices.rs",
            include_str!("../src/routes/imported_supplier_invoices.rs"),
        ),
        (
            "kesh-core purchase.rs",
            include_str!("../../kesh-core/src/accounting/purchase.rs"),
        ),
    ];
    for (nom, source) in sources {
        for interdit in [
            "VatMethod::NetTaxRate",
            "VatMethod::FlatRate",
            "VatConsideration::Agreed",
            "VatConsideration::Received",
        ] {
            assert!(!source.contains(interdit), "{nom} porte {interdit}");
        }
    }
    let prepare = include_str!("../../kesh-db/src/repositories/supplier_documents_vat.rs");
    assert!(prepare.contains("service_documents_codes("));
    let parts = include_str!("../../kesh-db/src/repositories/supplier_invoices.rs");
    assert!(parts.contains("service_documents_codes("));
}

// ---------------------------------------------------------------------------
// Story 86-4a — facture fournisseur en TDFN (AC-16 à AC-18)
// ---------------------------------------------------------------------------

/// Test 19 ; mutations 8, 9, 13, 27 — à une date en TDFN, aucune ligne d'impôt
/// préalable : la charge est le brut de la ligne (base + TVA facturée saisie,
/// sinon attendue ; `line_total` d'une pièce TTC, non augmenté) ; créancier
/// égal à la même pièce en méthode effective ; sans compte d'impôt préalable
/// désigné la validation réussit ; les parts de la saisie et de la vue d'une
/// pièce **sans aucun code** n'affichent aucun impôt préalable déductible.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn achat_tdfn_sans_impot_prealable(pool: MySqlPool) {
    let m = monter_avec(
        &pool,
        &[
            (
                2024,
                VatMethod::Effective,
                VatPeriodicity::Quarterly,
                VatConsideration::Agreed,
            ),
            (
                2025,
                VatMethod::NetTaxRate,
                VatPeriodicity::HalfYearly,
                VatConsideration::Agreed,
            ),
        ],
    )
    .await;
    let a = &m.c.seeded.accounts;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = NULL \
         WHERE company_id = ?",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    // Pièce HT sans code, TVA facturée saisie sur la première ligne.
    let mut saisie = ligne(&m, "100.00", "8.1");
    saisie["vatAmount"] = json!("8.00");
    let b = creer(
        &m,
        piece(&m, "2025-02-10", vec![saisie, ligne(&m, "50.00", "8.1")]),
    )
    .await;
    for (i, l) in b["lines"].as_array().unwrap().iter().enumerate() {
        assert_eq!(dec_de(&l["deductibleVat"]), dec!(0), "ligne {i} : {b}");
        assert_eq!(l["nonDeductibleVat"], l["lineVat"], "ligne {i} : {b}");
    }
    let (_, vue) = get(&m.c, &format!("/api/v1/supplier-invoices/{}", b["id"])).await;
    assert_eq!(dec_de(&vue["lines"][0]["deductibleVat"]), dec!(0), "{vue}");
    let v = valider_ok(&m, &b).await;
    assert_eq!(v["warnings"], json!([]), "{v}");
    assert_eq!(
        normale(ecriture_de(&pool, &v).await),
        vec![
            simple(m.charge, dec!(108), dec!(0)),
            simple(m.charge, dec!(54.05), dec!(0)),
            simple(a["2000"], dec!(0), dec!(162.05)),
        ]
    );
    // Pièce TTC : charge = `line_total`, non augmentée (mutation 13) ; parité du
    // créancier avec la même pièce en méthode effective (2024).
    for date in ["2025-02-11", "2024-02-11"] {
        let l = if date.starts_with("2024") {
            codee(&m, "108.10", "8.1", m.codes.achat)
        } else {
            ligne(&m, "108.10", "8.1")
        };
        let mut corps = piece(&m, date, vec![l]);
        corps["pricesIncludeVat"] = json!(true);
        if date.starts_with("2024") {
            sqlx::query(
                "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ? \
                 WHERE company_id = ?",
            )
            .bind(m.c.impot_prealable)
            .bind(m.c.seeded.company_id)
            .execute(&pool)
            .await
            .unwrap();
        }
        let b = creer(&m, corps).await;
        let v = valider_ok(&m, &b).await;
        let l = normale(ecriture_de(&pool, &v).await);
        assert_eq!(
            l.last().unwrap(),
            &simple(a["2000"], dec!(0), dec!(108.1)),
            "{date} : {l:?}"
        );
        if date.starts_with("2025") {
            assert_eq!(l[0], simple(m.charge, dec!(108.1), dec!(0)), "{l:?}");
            assert_eq!(l.len(), 2, "{l:?}");
        }
    }
    // Revue de code P1, LOW-5 : la TDFN en contre-prestations reçues n'est pas
    // servie (Epic 87) — écriture d'avant, raison `received`.
    sqlx::query(
        "UPDATE vat_years SET consideration = 'received', received_authorized_on = '2024-12-01', \
         afc_reference = 'Décision fictive' WHERE company_id = ? AND year = 2025",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let mut corps = piece(&m, "2025-03-10", vec![ligne(&m, "100.00", "8.1")]);
    corps["supplierInvoiceNumber"] = json!("R-TDFN");
    let b = creer(&m, corps).await;
    let v = valider_ok(&m, &b).await;
    assert_eq!(
        v["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "received" } }])
    );
}
