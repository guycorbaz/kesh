//! Story 85-5 — les diminutions codées, **par HTTP** (AC-1 à AC-10, tests
//! prescrits d'AC-13) : l'avoir d'une facture codée, miroir ligne par ligne de
//! l'écriture de vente (codes, rôles, groupes, taux de la vente), daté de
//! l'avoir ; le solde d'une facture codée (escompte, perte), lignes de TVA à base
//! déclarée par code ; le repli signalé (`VAT_DOCUMENT_NOT_CODED`), jamais un
//! refus de l'Epic 81 ; le gel ; le formulaire de la période de la diminution ;
//! la ventilation figée `vatShares` ; l'annulation d'un solde.
//!
//! Codes créés par genre, chiffre et catégorie (jamais par un nom du jeu
//! suisse). Fixtures fictives. Pré-requis : MariaDB démarré.

mod common;

use std::collections::{BTreeMap, HashMap};

use chrono::NaiveDateTime;
use common::tva::*;
use kesh_core::accounting::vat_chiffres::version_a_la_date;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{
    CHIFFRE_CONTRE_PRESTATIONS, CHIFFRE_DIMINUTIONS, CHIFFRE_EXONEREES, EntreeFormulaire,
    PeriodeCalendaire, calculer_formulaire,
};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_returns::{
    EnteteFige, InstantaneDecompte, LigneInstantanee, VatReturnKind, instantane_du_formulaire,
};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use kesh_db::repositories::invoice_settlements::SALE_ENTRY_LINES_READS;
use kesh_db::repositories::vat_returns as vr;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

struct Codes {
    normal: i64,
    reduit: i64,
    export: i64,
}

struct M {
    c: Ctx,
    codes: Codes,
    client: i64,
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

/// Société assujettie en méthode effective, convenu, de 2023 à 2026 (taux de
/// 2023 posés) ; TVA due désignée ; arrondi à 5 centimes désactivé ; escompte
/// et perte sur le compte de charge `4000`, frais bancaires aussi.
async fn monter(pool: &MySqlPool) -> M {
    let c = setup(pool).await;
    let cid = c.seeded.company_id;
    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, cid)
        .await
        .unwrap();
    taux_2018_2023(pool, cid).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_discount_account_id = ?, default_bad_debt_account_id = ?, \
         default_bank_fees_account_id = ? WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(c.seeded.accounts["4000"])
    .bind(c.seeded.accounts["4000"])
    .bind(c.seeded.accounts["4000"])
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    inscrire(
        pool,
        cid,
        d(2023, 1, 1),
        &[
            effective_trimestrielle(2023),
            effective_trimestrielle(2024),
            effective_trimestrielle(2025),
            effective_trimestrielle(2026),
        ],
    )
    .await;
    let codes = Codes {
        normal: code(pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await,
        reduit: code(pool, cid, ("VR", "CH"), "sale", None, Some("reduced")).await,
        export: code(pool, cid, ("EX", "CH"), "sale", Some(220), None).await,
    };
    let client: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Client fictif SA', TRUE, FALSE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    M { c, codes, client }
}

fn ligne(code: i64, prix: &str, taux: &str) -> Value {
    json!({ "description": "Prestation fictive", "quantity": "1", "unitPrice": prix,
        "vatRate": taux, "vatCodeId": code })
}

/// Une facture créée et validée (codée si l'année est servie) : `(id, réponse)`.
async fn facture(m: &M, date: &str, lignes: Vec<Value>) -> (i64, Value) {
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": date, "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let (s, v) = post(&m.c, &format!("/api/v1/invoices/{id}/validate"), json!({})).await;
    assert_eq!(s, 200, "{v}");
    (id, v)
}

/// Une facture validée **sans codes** (écriture d'avant l'Epic 85).
async fn facture_non_codee(m: &M, date: &str, lignes: Vec<Value>) -> (i64, i64) {
    let lignes: Vec<Value> = lignes
        .into_iter()
        .map(|mut l| {
            l.as_object_mut().unwrap().remove("vatCodeId");
            l
        })
        .collect();
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": date, "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let v = valider_sans_codes(
        &m.c.pool,
        m.c.seeded.company_id,
        id,
        m.c.seeded.admin_user_id,
    )
    .await;
    (id, v.journal_entry.entry.id)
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

/// Un règlement partiel par le compte `1000`.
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

/// Une ligne d'écriture : `(compte, débit, crédit, code, rôle, groupe, base déclarée)`.
type Ligne = (
    i64,
    Decimal,
    Decimal,
    Option<i64>,
    Option<String>,
    Option<i16>,
    Option<Decimal>,
);

async fn lignes(pool: &MySqlPool, entry_id: i64) -> Vec<Ligne> {
    sqlx::query_as(
        "SELECT account_id, debit, credit, vat_code_id, vat_role, vat_group, vat_base_amount \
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

async fn formulaire(m: &M, year: i32, period: u32) -> Value {
    let (s, f) = get(&m.c, &format!("/api/v1/vat-periods/{year}/{period}/form")).await;
    assert_eq!(s, 200, "{f}");
    f
}

fn chiffre(f: &Value, b: u16) -> Decimal {
    f["figures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["box"] == json!(b))
        .map(|x| dec_de(&x["amount"]))
        .unwrap_or(Decimal::ZERO)
}

/// Les lignes par taux des ventes : `(chiffre, taux, base, impôt)`.
fn ventes_par_taux(f: &Value) -> Vec<(u16, Decimal, Decimal, Decimal)> {
    f["suppliesPerRate"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["box"].as_u64().unwrap() as u16,
                dec_de(&l["rate"]),
                dec_de(&l["base"]),
                dec_de(&l["tax"]),
            )
        })
        .collect()
}

fn chiffre_de_vente(j: chrono::NaiveDate, cat: &str) -> u16 {
    version_a_la_date(j)
        .and_then(|v| v.chiffre_de_vente(cat))
        .expect("chiffre de vente daté")
}

/// Le miroir attendu d'une écriture : débit et crédit inversés, attributs gardés.
fn miroir(l: &[Ligne]) -> Vec<Ligne> {
    l.iter()
        .map(|(a, d, k, c, r, g, b)| (*a, *k, *d, *c, r.clone(), *g, *b))
        .collect()
}

/// Les soldes par (compte, code) de deux écritures réunies : tous nuls si elles
/// s'annulent compte par compte **et code par code**.
fn soldes_par_compte_et_code(a: &[Ligne], b: &[Ligne]) -> BTreeMap<(i64, Option<i64>), Decimal> {
    let mut s = BTreeMap::new();
    for (compte, debit, credit, code, ..) in a.iter().chain(b) {
        *s.entry((*compte, *code)).or_insert(Decimal::ZERO) += debit - credit;
    }
    s.retain(|_, v| !v.is_zero());
    s
}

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
            du: d(2023, 1, 1),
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

/// Le T1 2026 déposé, comptant les lignes données (aucune : le gel de la
/// période suffit).
async fn deposer_t1_2026(m: &M, lignes: &[LigneInstantanee]) {
    let s = &m.c.seeded;
    let instant: NaiveDateTime = d(2027, 1, 10).and_hms_opt(10, 0, 0).unwrap();
    let mut tx = m.c.pool.begin().await.unwrap();
    let r = vr::create_draft_in_tx(
        &mut tx,
        s.company_id,
        s.admin_user_id,
        instant,
        VatReturnKind::Initial,
        None,
        &instantane_t1_2026(),
        lignes,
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

async fn changer_methode(m: &M, year: i32, methode: VatMethod, mode: VatConsideration) {
    sqlx::query(
        "UPDATE vat_years SET method = ?, consideration = ?, received_authorized_on = ?, \
         afc_reference = ? WHERE company_id = ? AND year = ?",
    )
    .bind(methode.as_str())
    .bind(mode.as_str())
    .bind((mode == VatConsideration::Received).then(|| d(year - 1, 12, 1)))
    .bind((mode == VatConsideration::Received).then_some("Décision fictive"))
    .bind(m.c.seeded.company_id)
    .bind(year)
    .execute(&m.c.pool)
    .await
    .unwrap();
}

fn je(v: &Value) -> i64 {
    v["journalEntryId"].as_i64().unwrap()
}

// ---------------------------------------------------------------------------
// L'avoir (AC-2 à AC-4)
// ---------------------------------------------------------------------------

/// Avoir d'une facture codée à deux codes (vente imposable, exportation) : miroir
/// ligne par ligne, daté de l'avoir ; formulaire de la période de l'avoir ; les
/// deux écritures s'annulent compte par compte et code par code ; aucun
/// avertissement ; lignes du document lues avec leur code et leur type.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_d_une_facture_a_deux_codes_miroir_et_formulaire(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(
        &m,
        "2025-03-10",
        vec![
            ligne(m.codes.normal, "100", "8.1"),
            ligne(m.codes.export, "50", "0"),
        ],
    )
    .await;
    let vente = lignes(&pool, je(&v)).await;
    assert!(vente.iter().any(|l| l.3.is_some()), "montage : vente codée");
    let lectures = || SALE_ENTRY_LINES_READS.load(std::sync::atomic::Ordering::SeqCst);
    let avant = lectures();
    let (s, cn) = avoir(&m, id, "2025-08-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(lectures() - avant, 1, "M10 : la vente est lue une fois");
    assert_eq!(cn["warnings"], json!([]), "{cn}");
    let ecriture = lignes(&pool, je(&cn)).await;
    assert_eq!(ecriture, miroir(&vente), "miroir ligne par ligne");
    assert!(
        soldes_par_compte_et_code(&vente, &ecriture).is_empty(),
        "les deux écritures s'annulent compte par compte et code par code"
    );
    let date: chrono::NaiveDate =
        sqlx::query_scalar("SELECT entry_date FROM journal_entries WHERE id = ?")
            .bind(je(&cn))
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(date, d(2025, 8, 20), "M2 : datée de l'avoir");
    let audit = trace(&pool, "credit_note.created", cn["id"].as_i64().unwrap()).await;
    assert!(audit.get("vatWarnings").is_none(), "{audit}");
    // AC-10 (c) : les lignes du document portent le code et le type recopiés.
    let (_, g) = get(&m.c, &format!("/api/v1/credit-notes/{}", cn["id"])).await;
    assert!(g.get("warnings").is_none(), "{g}");
    assert_eq!(g["lines"][0]["vatCodeId"], json!(m.codes.normal));
    assert_eq!(g["lines"][1]["vatCodeId"], json!(m.codes.export));
    assert_eq!(g["lines"][0]["priceType"], "net");
    // Le formulaire du T3 compte la diminution ; le T1 garde la vente.
    let t3 = formulaire(&m, 2025, 3).await;
    assert_eq!(chiffre(&t3, CHIFFRE_DIMINUTIONS), dec!(100), "{t3}");
    assert_eq!(chiffre(&t3, CHIFFRE_EXONEREES), dec!(-50), "{t3}");
    assert_eq!(
        ventes_par_taux(&t3),
        vec![(
            chiffre_de_vente(d(2025, 8, 20), "normal"),
            dec!(8.1),
            dec!(-100),
            dec!(-8.1)
        )]
    );
    let t1 = formulaire(&m, 2025, 1).await;
    assert_eq!(chiffre(&t1, CHIFFRE_CONTRE_PRESTATIONS), dec!(150), "{t1}");
}

/// Une facture codée entièrement à 0 % (aucune ligne de TVA) : codée par ses
/// bases (M4), l'avoir réduit 220.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_d_une_facture_toute_a_zero_pour_cent(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(&m, "2025-03-10", vec![ligne(m.codes.export, "200", "0")]).await;
    let vente = lignes(&pool, je(&v)).await;
    let (s, cn) = avoir(&m, id, "2025-04-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]));
    assert_eq!(lignes(&pool, je(&cn)).await, miroir(&vente));
    let t2 = formulaire(&m, 2025, 2).await;
    assert_eq!(chiffre(&t2, CHIFFRE_EXONEREES), dec!(-200), "{t2}");
}

/// Une facture `per_rate` dont la TVA (0.81) diffère d'un centime de la somme
/// par ligne (0.80) : l'avoir lit l'écriture et s'annule exactement (M5).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_per_rate_s_annule_exactement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(
        &m,
        "2025-03-10",
        vec![
            ligne(m.codes.normal, "4.995", "8.1"),
            ligne(m.codes.normal, "4.995", "8.1"),
        ],
    )
    .await;
    let vente = lignes(&pool, je(&v)).await;
    assert!(
        vente.iter().any(|l| l.2 == dec!(0.81)),
        "montage : TVA par taux {vente:?}"
    );
    let (s, cn) = avoir(&m, id, "2025-04-20").await;
    assert_eq!(s, 201, "{cn}");
    let ecriture = lignes(&pool, je(&cn)).await;
    assert!(soldes_par_compte_et_code(&vente, &ecriture).is_empty());
}

/// Une facture codée de 2023 (7,7 %) créditée en 2026 : taux de la vente gardé,
/// chiffre et taux anciens au formulaire (Q-1-8), aucun `VAT_AMOUNT_DEVIATION`
/// dans la réponse ni l'audit (C-5-8, M3, M8).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_2026_d_une_vente_2023_au_taux_ancien(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(&m, "2023-11-10", vec![ligne(m.codes.normal, "100", "7.7")]).await;
    let vente = lignes(&pool, je(&v)).await;
    assert!(vente.iter().any(|l| l.2 == dec!(7.70)), "{vente:?}");
    let (s, cn) = avoir(&m, id, "2026-02-10").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]), "M8 : {cn}");
    let audit = trace(&pool, "credit_note.created", cn["id"].as_i64().unwrap()).await;
    assert!(audit.get("vatWarnings").is_none(), "{audit}");
    let ecriture = lignes(&pool, je(&cn)).await;
    assert_eq!(ecriture, miroir(&vente));
    let f = formulaire(&m, 2026, 1).await;
    let ancien = chiffre_de_vente(d(2023, 11, 10), "normal");
    assert_eq!(
        ventes_par_taux(&f),
        vec![(ancien, dec!(7.7), dec!(-100), dec!(-7.7))],
        "{f}"
    );
}

/// Une facture d'avant 85-2 dont l'écriture a été recodée (Epic 82) : l'avoir la
/// reprend en miroir codé, ses lignes de document restent sans code ; le
/// formulaire de la période de l'avoir compte la diminution.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_d_une_vente_recodee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, je_vente) =
        facture_non_codee(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    // Recodage (geste « attributs de ligne » de l'Epic 82, posé par SQL).
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = 'base', vat_group = 1 \
         WHERE entry_id = ? AND account_id = ?",
    )
    .bind(m.codes.normal)
    .bind(je_vente)
    .bind(m.c.seeded.accounts["3000"])
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = 'tax', vat_group = 1 \
         WHERE entry_id = ? AND account_id = ?",
    )
    .bind(m.codes.normal)
    .bind(je_vente)
    .bind(m.c.tva_due)
    .execute(&pool)
    .await
    .unwrap();
    let vente = lignes(&pool, je_vente).await;
    let (s, cn) = avoir(&m, id, "2025-08-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]));
    assert_eq!(lignes(&pool, je(&cn)).await, miroir(&vente));
    assert!(cn["lines"][0]["vatCodeId"].is_null(), "document sans code");
    let t3 = formulaire(&m, 2025, 3).await;
    assert_eq!(chiffre(&t3, CHIFFRE_DIMINUTIONS), dec!(100), "{t3}");
}

/// Avoir d'une facture non codée : société assujettie en effective → écriture
/// actuelle et `origin_not_coded` (réponse et audit) ; date non assujettie →
/// écriture actuelle, aucun avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_d_une_facture_non_codee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) =
        facture_non_codee(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let (s, cn) = avoir(&m, id, "2025-04-20").await;
    assert_eq!(s, 201, "{cn}");
    let attendu = json!([{ "code": "VAT_DOCUMENT_NOT_CODED",
        "details": { "reason": "origin_not_coded" } }]);
    assert_eq!(cn["warnings"], attendu);
    let audit = trace(&pool, "credit_note.created", cn["id"].as_i64().unwrap()).await;
    assert_eq!(audit["vatWarnings"], attendu, "{audit}");
    assert!(lignes(&pool, je(&cn)).await.iter().all(|l| l.3.is_none()));
    // Société non assujettie à la date de l'avoir (inscription retirée).
    let (id, _) =
        facture_non_codee(&m, "2025-03-11", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    sqlx::query("UPDATE vat_registrations SET registered_from = '2025-09-01' WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, cn) = avoir(&m, id, "2025-04-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]));
}

/// Repli : année de l'avoir en TDFN, en taux forfaitaire, en reçu ; code
/// désactivé depuis la vente ; compte de produit retypé en charge → avoir émis
/// sans code et l'avertissement ; jamais un 400 de l'Epic 81.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_replis_de_l_avoir(pool: MySqlPool) {
    let m = monter(&pool).await;
    // Story 86-4a (AC-13 cas (b1)) : TDFN et forfait convenus sont servis ;
    // la vente, à TVA séparée, se contre-passe sans code, `sale_method_differs`.
    let cas = [
        (VatMethod::NetTaxRate, VatConsideration::Agreed),
        (VatMethod::FlatRate, VatConsideration::Agreed),
        // Story 87-1a (AC-7, AC-8) : la méthode effective en reçu est servie —
        // l'avoir d'une vente en convenu y change de mode (`vat_received_e2e.rs`) ;
        // seuls la TDFN et le forfait en reçu ne le sont pas.
        (VatMethod::NetTaxRate, VatConsideration::Received),
        (VatMethod::FlatRate, VatConsideration::Received),
    ];
    for (methode, mode) in cas {
        changer_methode(&m, 2026, VatMethod::Effective, VatConsideration::Agreed).await;
        let (id, _) = facture(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
        let details = if mode == VatConsideration::Received {
            json!({ "reason": "received" })
        } else {
            json!({ "reason": "sale_method_differs", "documentMethod": methode.as_str(),
                "saleForm": "separate_vat", "invoiceId": id })
        };
        changer_methode(&m, 2026, methode, mode).await;
        let (s, cn) = avoir(&m, id, "2026-02-10").await;
        assert_eq!(s, 201, "{methode:?} {mode:?} : {cn}");
        assert_eq!(
            cn["warnings"],
            json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": details }])
        );
        assert!(lignes(&pool, je(&cn)).await.iter().all(|l| l.3.is_none()));
    }
    changer_methode(&m, 2026, VatMethod::Effective, VatConsideration::Agreed).await;
    // Code désactivé depuis la vente.
    let (id, _) = facture(&m, "2025-03-10", vec![ligne(m.codes.reduit, "100", "2.6")]).await;
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(m.codes.reduit)
        .execute(&pool)
        .await
        .unwrap();
    let (s, cn) = avoir(&m, id, "2025-04-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(
        cn["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED",
            "details": { "reason": "code_unusable", "refusal": "VAT_CODE_INACTIVE" } }])
    );
    assert!(lignes(&pool, je(&cn)).await.iter().all(|l| l.3.is_none()));
    // Compte de produit retypé en charge depuis la vente.
    let (id, _) = facture(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    sqlx::query("UPDATE accounts SET account_type = 'Expense' WHERE id = ?")
        .bind(m.c.seeded.accounts["3000"])
        .execute(&pool)
        .await
        .unwrap();
    let (s, cn) = avoir(&m, id, "2025-04-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(
        cn["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": {
            "reason": "code_unusable", "refusal": "VAT_SALE_CODE_ON_EXPENSE_DEBIT" } }])
    );
}

/// Écriture de vente retouchée (base et TVA changées) : `409 SALE_VAT_NOT_FOUND`,
/// rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_vente_retouchee_refuse_l_avoir(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    sqlx::query(
        "UPDATE journal_entry_lines SET credit = credit - 10 WHERE entry_id = ? AND account_id = ?",
    )
    .bind(je(&v))
    .bind(m.c.seeded.accounts["3000"])
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE journal_entry_lines SET credit = credit + 10 WHERE entry_id = ? AND account_id = ?",
    )
    .bind(je(&v))
    .bind(m.c.tva_due)
    .execute(&pool)
    .await
    .unwrap();
    let (s, e) = avoir(&m, id, "2025-04-20").await;
    assert_eq!((s, code_erreur(&e)), (409, "SALE_VAT_NOT_FOUND"), "{e}");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM credit_notes WHERE invoice_id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "rien d'écrit");
}

// ---------------------------------------------------------------------------
// Le gel (AC-1)
// ---------------------------------------------------------------------------

/// Avoir et solde datés d'une période déposée : `409 VAT_PERIOD_FILED`, y
/// compris quand le code est inutilisable (M7 : le repli ne l'esquive pas) ;
/// datés d'une période ouverte : admis même si la facture est d'une période
/// déposée (principe 2 de l'Epic 84).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_gel_tient_y_compris_au_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id_t1, _) = facture(&m, "2026-02-01", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let (id_2025, _) = facture(&m, "2025-11-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let (id_inactif, _) =
        facture(&m, "2025-11-11", vec![ligne(m.codes.reduit, "100", "2.6")]).await;
    let (id_solde, _) = facture(&m, "2025-11-12", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    regler(&m, id_solde, "90", "2025-12-01").await;
    deposer_t1_2026(&m, &[]).await;
    let (s, e) = avoir(&m, id_2025, "2026-02-10").await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(m.codes.reduit)
        .execute(&pool)
        .await
        .unwrap();
    let (s, e) = avoir(&m, id_inactif, "2026-02-10").await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "M7 : {e}");
    let (s, e) = solder(&m, id_solde, "discount", "2026-02-10").await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
    // Période ouverte : admis, facture d'une période déposée comprise.
    let (s, cn) = avoir(&m, id_t1, "2026-04-10").await;
    assert_eq!(s, 201, "{cn}");
    let (s, w) = solder(&m, id_solde, "discount", "2026-04-10").await;
    assert_eq!(s, 200, "{w}");
}

// ---------------------------------------------------------------------------
// Le solde (AC-5 à AC-9)
// ---------------------------------------------------------------------------

/// Escompte d'une facture codée, nature sur un compte de charge : ligne de TVA
/// codée à base déclarée (M1, M6), nature sans code ; aucun refus ; formulaire :
/// 235 et 3xx réduit ; `vatShares` par code ; aucun avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn escompte_d_une_facture_codee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    let (id, _) = facture(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    regler(&m, id, "90", "2025-04-15").await;
    let lectures = || SALE_ENTRY_LINES_READS.load(std::sync::atomic::Ordering::SeqCst);
    let avant = lectures();
    let (s, w) = solder(&m, id, "discount", "2025-08-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(lectures() - avant, 1, "M10 : la vente est lue une fois");
    assert_eq!(w["warnings"], json!([]), "{w}");
    let mut l = lignes(&pool, je(&w)).await;
    l.sort();
    let mut attendu = vec![
        (a["4000"], dec!(16.74), dec!(0), None, None, None, None),
        (
            m.c.tva_due,
            dec!(1.36),
            dec!(0),
            Some(m.codes.normal),
            Some("tax".to_string()),
            Some(1),
            Some(dec!(16.74)),
        ),
        (a["1100"], dec!(0), dec!(18.10), None, None, None, None),
    ];
    attendu.sort();
    assert_eq!(l, attendu);
    let audit = trace(&pool, "invoice.written_off", id).await;
    assert!(audit.get("vatWarnings").is_none(), "{audit}");
    assert_eq!(
        audit["write_off_vat"][0]["vatCodeId"],
        json!(m.codes.normal)
    );
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
    assert_eq!(liste[0]["vatShares"], json!([]), "règlement : {liste}");
    let parts = &liste[1]["vatShares"];
    assert_eq!(parts[0]["vatCodeId"], json!(m.codes.normal), "{liste}");
    assert_eq!(dec_de(&parts[0]["vatAmount"]), dec!(1.36));
    assert_eq!(dec_de(&parts[0]["baseHt"]), dec!(16.74));
    assert_eq!(dec_de(&parts[0]["ratePercent"]), dec!(8.1));
    let t3 = formulaire(&m, 2025, 3).await;
    assert_eq!(chiffre(&t3, CHIFFRE_DIMINUTIONS), dec!(16.74), "{t3}");
    assert_eq!(
        ventes_par_taux(&t3),
        vec![(
            chiffre_de_vente(d(2025, 8, 16), "normal"),
            dec!(8.1),
            dec!(-16.74),
            dec!(-1.36)
        )]
    );
}

/// Perte sur débiteur, deux codes : une part par code, un groupe par code, base
/// déclarée positive, reliquat au compte de la nature ; deux comptes de TVA de
/// la vente → chaque part sur le sien (limite de 85-1 levée).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn perte_deux_codes_deux_comptes_de_tva(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(
        &m,
        "2025-03-10",
        vec![
            ligne(m.codes.normal, "100", "8.1"),
            ligne(m.codes.reduit, "100", "2.6"),
        ],
    )
    .await;
    // La TVA réduite de la vente déplacée sur un second compte de TVA (le rôle
    // `VatPayable` est unique par société ; l'autre compte de TVA suisse admis
    // par le rang 6 est l'impôt préalable).
    let second = m.c.impot_prealable;
    sqlx::query(
        "UPDATE journal_entry_lines SET account_id = ? WHERE entry_id = ? AND vat_role = 'tax' \
         AND vat_code_id = ?",
    )
    .bind(second)
    .bind(je(&v))
    .bind(m.codes.reduit)
    .execute(&pool)
    .await
    .unwrap();
    let (s, w) = solder(&m, id, "bad_debt", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]));
    let l = lignes(&pool, je(&w)).await;
    let tva: Vec<_> = l.iter().filter(|x| x.3.is_some()).cloned().collect();
    let (g_n, g_r) = if m.codes.normal < m.codes.reduit {
        (1, 2)
    } else {
        (2, 1)
    };
    let mut attendu = vec![
        (
            m.c.tva_due,
            dec!(8.10),
            dec!(0),
            Some(m.codes.normal),
            Some("tax".to_string()),
            Some(g_n),
            Some(dec!(100)),
        ),
        (
            second,
            dec!(2.60),
            dec!(0),
            Some(m.codes.reduit),
            Some("tax".to_string()),
            Some(g_r),
            Some(dec!(100)),
        ),
    ];
    let mut tva = tva;
    tva.sort();
    attendu.sort();
    assert_eq!(tva, attendu);
    let debit: Decimal = l.iter().map(|x| x.1).sum();
    let credit: Decimal = l.iter().map(|x| x.2).sum();
    assert_eq!(debit, credit);
}

/// Un code taxé et une exportation : une seule ligne de TVA, `untaxed_part`
/// (réponse et audit) ; facture d'exportation seule : aucune ligne de TVA,
/// `untaxed_part` seul ; même solde sur une écriture non codée : repli,
/// `origin_not_coded` seul, sans `untaxed_part`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_parts_sans_tva(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(
        &m,
        "2025-03-10",
        vec![
            ligne(m.codes.normal, "100", "8.1"),
            ligne(m.codes.export, "100", "0"),
        ],
    )
    .await;
    regler(&m, id, "100", "2025-04-15").await;
    let (s, w) = solder(&m, id, "discount", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    let attendu = json!([{ "code": "VAT_DOCUMENT_NOT_CODED",
        "details": { "reason": "untaxed_part", "codeIds": [m.codes.export] } }]);
    assert_eq!(w["warnings"], attendu);
    assert_eq!(
        trace(&pool, "invoice.written_off", id).await["vatWarnings"],
        attendu
    );
    let l = lignes(&pool, je(&w)).await;
    assert_eq!(l.iter().filter(|x| x.3.is_some()).count(), 1, "{l:?}");

    let (id, _) = facture(&m, "2025-03-10", vec![ligne(m.codes.export, "100", "0")]).await;
    regler(&m, id, "90", "2025-04-15").await;
    let (s, w) = solder(&m, id, "discount", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(
        w["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED",
            "details": { "reason": "untaxed_part", "codeIds": [m.codes.export] } }])
    );
    assert!(lignes(&pool, je(&w)).await.iter().all(|x| x.3.is_none()));

    let (id, _) =
        facture_non_codee(&m, "2025-03-10", vec![ligne(m.codes.export, "100", "0")]).await;
    regler(&m, id, "90", "2025-04-15").await;
    let (s, w) = solder(&m, id, "discount", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(
        w["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "origin_not_coded" } }])
    );
}

/// Escompte minuscule d'une facture à un code taxé (TVA de la part arrondie à
/// zéro, base non nulle) : aucune ligne de TVA, aucun `untaxed_part` ; même
/// escompte sur une exportation : `untaxed_part`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_escompte_minuscule(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2025-03-10", vec![ligne(m.codes.normal, "1000", "8.1")]).await;
    regler(&m, id, "1080.95", "2025-04-15").await;
    let (s, w) = solder(&m, id, "discount", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]));
    assert!(lignes(&pool, je(&w)).await.iter().all(|x| x.3.is_none()));
    let (id, _) = facture(&m, "2025-03-10", vec![ligne(m.codes.export, "1000", "0")]).await;
    regler(&m, id, "999.95", "2025-04-15").await;
    let (s, w) = solder(&m, id, "discount", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"][0]["details"]["reason"], "untaxed_part", "{w}");
}

/// Frais bancaires et reste d'arrondi d'une facture non codée, société
/// assujettie en effective : écriture actuelle, aucun avertissement (portée
/// d'AC-1, M9).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn frais_bancaires_et_arrondi_hors_portee(pool: MySqlPool) {
    let m = monter(&pool).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_rounding_account_id = ? WHERE company_id = ?",
    )
    .bind(m.c.seeded.accounts["4000"])
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let (id, _) =
        facture_non_codee(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    regler(&m, id, "100", "2025-04-15").await;
    let (s, w) = solder(&m, id, "bank_fees", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]), "M9 : {w}");
    let (id, _) =
        facture_non_codee(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    regler(&m, id, "108.07", "2025-04-15").await;
    let (s, w) = solder(&m, id, "rounding", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]), "M9 : {w}");
}

/// Solde d'une vente recodée (Epic 82) sur une facture d'avant 85-2, année du
/// solde servie : depuis la fusion de #2167 (règle de la release 0.29.0), le
/// solde reprend les codes de la vente, sans `origin_not_coded` et jamais en
/// 409 (le repli en année non servie est tenu par `vat_write_off_e2e::t7_ter`) ;
/// la ligne de TVA due du solde porte le code de la vente ; société non
/// assujettie à la date : aucun avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_d_une_vente_recodee_et_date_non_assujettie(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, je_vente) =
        facture_non_codee(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = 'tax', vat_group = 1 \
         WHERE entry_id = ? AND account_id = ?",
    )
    .bind(m.codes.normal)
    .bind(je_vente)
    .bind(m.c.tva_due)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = 'base', vat_group = 1 \
         WHERE entry_id = ? AND account_id = ?",
    )
    .bind(m.codes.normal)
    .bind(je_vente)
    .bind(m.c.seeded.accounts["3000"])
    .execute(&pool)
    .await
    .unwrap();
    regler(&m, id, "90", "2025-04-15").await;
    let (s, w) = solder(&m, id, "discount", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(
        w["warnings"],
        json!([]),
        "#2167 : repli codé, sans avertissement : {w}"
    );
    let code_tva: Option<i64> = sqlx::query_scalar(
        "SELECT vat_code_id FROM journal_entry_lines \
         WHERE entry_id = ? AND account_id = ? AND debit > 0",
    )
    .bind(w["journalEntryId"].as_i64().expect("écriture du solde"))
    .bind(m.c.tva_due)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        code_tva,
        Some(m.codes.normal),
        "#2167 : la TVA corrigée porte le code de la vente"
    );
    assert!(
        lignes(&pool, je(&w))
            .await
            .iter()
            .any(|l| l.3 == Some(m.codes.normal) && l.4.as_deref() == Some("tax")),
        "le solde reprend le code de la vente : {w}"
    );
    // Reprise de la v0.29.0 : la ventilation figée du solde porte le même code.
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
    assert_eq!(
        liste[1]["vatShares"][0]["vatCodeId"],
        json!(m.codes.normal),
        "ventilation d'un solde recodé : {liste}"
    );
    // Non assujettie à la date du solde.
    let (id, _) =
        facture_non_codee(&m, "2025-03-11", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    regler(&m, id, "90", "2025-04-15").await;
    sqlx::query("UPDATE vat_registrations SET registered_from = '2025-09-01' WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, w) = solder(&m, id, "discount", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]));
}

/// Une facture non codée de 2025 (contre-prestations convenues), réglée en
/// partie, dont l'écriture de vente est recodée au code `normal` (rôles `tax` et
/// `base`, groupe 1) : la vente recodée de #2167.
async fn vente_recodee_2025(m: &M, date: &str) -> i64 {
    let (id, je_vente) =
        facture_non_codee(m, date, vec![ligne(m.codes.normal, "100", "8.1")]).await;
    for (compte, role) in [(m.c.tva_due, "tax"), (m.c.seeded.accounts["3000"], "base")] {
        sqlx::query(
            "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = ?, vat_group = 1 \
             WHERE entry_id = ? AND account_id = ?",
        )
        .bind(m.codes.normal)
        .bind(role)
        .bind(je_vente)
        .bind(compte)
        .execute(&m.c.pool)
        .await
        .unwrap();
    }
    regler(m, id, "90", "2025-04-15").await;
    id
}

/// Les lignes de TVA due de l'écriture d'un solde : `(code, rôle)` de chacune.
async fn tva_due_du_solde(m: &M, entry_id: i64) -> Vec<(Option<i64>, Option<String>)> {
    sqlx::query_as(
        "SELECT vat_code_id, vat_role FROM journal_entry_lines \
         WHERE entry_id = ? AND account_id = ? AND debit > 0 ORDER BY id",
    )
    .bind(entry_id)
    .bind(m.c.tva_due)
    .fetch_all(&m.c.pool)
    .await
    .unwrap()
}

/// Reprise de la 0.28.0 dans l'Epic 87 (revue d'intégration P1, M1 ; décision du
/// coordinateur : la règle de 87-1a fait foi) — une vente recodée (année 2025 en
/// contre-prestations convenues) soldée par un escompte en 2026, année passée en
/// méthode effective **selon les contre-prestations reçues** : l'année est servie
/// (87-1a, AC-8) et la facture n'a aucun reste différé, si bien que le repli de
/// #2167 se code — une ligne de TVA due au code et au rôle de la vente (`tax`,
/// jamais `tax_deferred`), sans avertissement, et un audit sans `vat_transfer`.
/// Le même solde dans une année 2026 au taux de la dette fiscale nette (année non
/// servie) se replie sans code et, hors méthode effective, sans avertissement
/// (`origin_not_coded` n'est émis qu'en méthode effective, 85-5).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_d_une_vente_recodee_en_annee_recue(pool: MySqlPool) {
    let m = monter(&pool).await;
    changer_methode(&m, 2026, VatMethod::Effective, VatConsideration::Received).await;
    let id = vente_recodee_2025(&m, "2025-03-10").await;
    let (s, w) = solder(&m, id, "discount", "2026-02-10").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(
        w["warnings"],
        json!([]),
        "année reçue servie : repli codé : {w}"
    );
    assert_eq!(
        tva_due_du_solde(&m, je(&w)).await,
        vec![(Some(m.codes.normal), Some("tax".to_string()))],
        "la TVA corrigée porte le code et le rôle de la vente, sans tax_deferred"
    );
    let audit = trace(&pool, "invoice.written_off", id).await;
    assert!(
        audit.get("vat_transfer").is_none(),
        "aucun transfert : {audit}"
    );
    assert!(audit.get("vatWarnings").is_none(), "{audit}");

    // Le même solde dans une année au taux de la dette fiscale nette : repli sans
    // code, l'étape 0 (86-4a, cas b) disant que la vente, à TVA séparée, n'est
    // pas de la forme de la date.
    changer_methode(&m, 2026, VatMethod::NetTaxRate, VatConsideration::Agreed).await;
    let id = vente_recodee_2025(&m, "2025-03-11").await;
    let (s, w) = solder(&m, id, "discount", "2026-02-10").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(
        w["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": {
            "reason": "sale_method_differs", "documentMethod": "net_tax_rate",
            "saleForm": "separate_vat", "invoiceId": id } }]),
        "année TDFN, vente à TVA séparée : repli sans code, averti : {w}"
    );
    assert_eq!(
        tva_due_du_solde(&m, je(&w)).await,
        vec![(None, None)],
        "repli sans code"
    );
}

/// Solde en 2026 d'une vente codée de 2023 : chiffre et taux anciens au
/// formulaire de la période du solde.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_2026_d_une_vente_2023(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2023-11-10", vec![ligne(m.codes.normal, "100", "7.7")]).await;
    regler(&m, id, "90", "2023-12-15").await;
    let (s, w) = solder(&m, id, "discount", "2026-02-10").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]), "{w}");
    let f = formulaire(&m, 2026, 1).await;
    let ancien = chiffre_de_vente(d(2023, 11, 10), "normal");
    // 17.70 TTC soldés : base 16.43, TVA 1.27.
    assert_eq!(
        ventes_par_taux(&f),
        vec![(ancien, dec!(7.7), dec!(-16.43), dec!(-1.27))],
        "{f}"
    );
}

/// Annulation d'un solde neuf (codé) et d'un solde d'avant (sans clé
/// `vatCodeId`) : la contre-passation reprend codes, groupes et bases déclarées.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annulation_d_un_solde_neuf_et_ancien(pool: MySqlPool) {
    let m = monter(&pool).await;
    for codee in [true, false] {
        let (id, _) = if codee {
            facture(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await
        } else {
            let (id, j) =
                facture_non_codee(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")])
                    .await;
            (id, json!({ "journalEntryId": j }))
        };
        regler(&m, id, "90", "2025-04-15").await;
        let (s, w) = solder(&m, id, "discount", "2025-04-16").await;
        assert_eq!(s, 200, "{w}");
        let solde = lignes(&pool, je(&w)).await;
        let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
        let parts = &liste[1]["vatShares"];
        if codee {
            assert_eq!(parts[0]["vatCodeId"], json!(m.codes.normal));
        } else {
            assert!(parts[0]["vatCodeId"].is_null(), "{liste}");
        }
        let sid = liste[1]["id"].as_i64().unwrap();
        let (s, c) = post(
            &m.c,
            &format!("/api/v1/invoices/{id}/settlements/{sid}/cancel"),
            json!({}),
        )
        .await;
        assert_eq!(s, 200, "{c}");
        let inverse = lignes(&pool, c["reversalJournalEntryId"].as_i64().unwrap()).await;
        let mut a = miroir(&solde);
        let mut b = inverse;
        a.sort();
        b.sort();
        assert_eq!(a, b, "codee = {codee}");
    }
}

// ---------------------------------------------------------------------------
// Revue de code P1 — H1 : la base des parts sans TVA d'un solde codé
// ---------------------------------------------------------------------------

/// Un compte de produit de diminution (escompte porté en diminution de produit),
/// désigné pour l'escompte et la perte ; rend son identifiant.
async fn nature_de_produit(m: &M) -> i64 {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '3800', 'Escomptes accordés fictifs', 'Revenue') RETURNING id",
    )
    .bind(m.c.seeded.company_id)
    .fetch_one(&m.c.pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_discount_account_id = ?, \
         default_bad_debt_account_id = ? WHERE company_id = ?",
    )
    .bind(id)
    .bind(id)
    .bind(m.c.seeded.company_id)
    .execute(&m.c.pool)
    .await
    .unwrap();
    id
}

/// H1, de bout en bout : une vente d'exportation de 1000.00 validée, réglée de
/// 980.00, soldée en escompte de 20.00 sur un compte de produit → une ligne de
/// base codée au débit (code de la vente), aucun avertissement ; le décompte de
/// la période : 200 = 980, 220 = 980 ; la concordance sans écart. Puis le même
/// escompte dans la période suivante : −20 dans celle-ci.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn h1_l_escompte_d_une_exportation_reduit_200_et_220(pool: MySqlPool) {
    let m = monter(&pool).await;
    let nature = nature_de_produit(&m).await;
    let (id, _) = facture(&m, "2025-01-10", vec![ligne(m.codes.export, "1000", "0")]).await;
    regler(&m, id, "980", "2025-02-10").await;
    let (s, w) = solder(&m, id, "discount", "2025-02-11").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]), "{w}");
    let mut l = lignes(&pool, je(&w)).await;
    l.sort();
    let mut attendu = vec![
        (
            nature,
            dec!(20),
            dec!(0),
            Some(m.codes.export),
            Some("base".to_string()),
            Some(1),
            None,
        ),
        (
            m.c.seeded.accounts["1100"],
            dec!(0),
            dec!(20),
            None,
            None,
            None,
            None,
        ),
    ];
    attendu.sort();
    assert_eq!(
        l, attendu,
        "ligne de base codée au débit, prélevée sur la nature"
    );
    let t1 = formulaire(&m, 2025, 1).await;
    assert_eq!(chiffre(&t1, CHIFFRE_CONTRE_PRESTATIONS), dec!(980), "{t1}");
    assert_eq!(chiffre(&t1, CHIFFRE_EXONEREES), dec!(980), "{t1}");
    let (s, conc) = get(&m.c, "/api/v1/vat-periods/2025/1/concordance").await;
    assert_eq!(s, 200, "{conc}");
    assert_eq!(conc["discrepancies"], json!([]), "{conc}");
    assert_eq!(dec_de(&conc["difference"]["taxDue"]), dec!(0), "{conc}");

    // Le même escompte dans la période suivante : −20 dans celle-ci.
    let (id, _) = facture(&m, "2025-03-10", vec![ligne(m.codes.export, "1000", "0")]).await;
    regler(&m, id, "980", "2025-03-20").await;
    let (s, w) = solder(&m, id, "discount", "2025-04-15").await;
    assert_eq!(s, 200, "{w}");
    let t2 = formulaire(&m, 2025, 2).await;
    assert_eq!(chiffre(&t2, CHIFFRE_CONTRE_PRESTATIONS), dec!(-20), "{t2}");
    assert_eq!(chiffre(&t2, CHIFFRE_EXONEREES), dec!(-20), "{t2}");
}

/// H1 — une facture mêlant une vente taxée et une exportation, perte sur un compte
/// de produit : la ligne de TVA à base déclarée de la part taxée, la ligne de base
/// codée de l'exportation, le reste de la nature sans code ; un groupe par code.
/// Sur un compte de charge, l'exportation garde l'avertissement `untaxed_part`
/// (testé par `les_parts_sans_tva`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn h1_une_perte_mixte_sur_un_compte_de_produit(pool: MySqlPool) {
    let m = monter(&pool).await;
    let nature = nature_de_produit(&m).await;
    let (id, _) = facture(
        &m,
        "2025-03-10",
        vec![
            ligne(m.codes.normal, "100", "8.1"),
            ligne(m.codes.export, "100", "0"),
        ],
    )
    .await;
    let (s, w) = solder(&m, id, "bad_debt", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]), "{w}");
    let (g_n, g_e) = if m.codes.normal < m.codes.export {
        (1, 2)
    } else {
        (2, 1)
    };
    let mut l = lignes(&pool, je(&w)).await;
    l.sort();
    let mut attendu = vec![
        (
            nature,
            dec!(100),
            dec!(0),
            Some(m.codes.export),
            Some("base".to_string()),
            Some(g_e),
            None,
        ),
        (nature, dec!(100), dec!(0), None, None, None, None),
        (
            m.c.tva_due,
            dec!(8.10),
            dec!(0),
            Some(m.codes.normal),
            Some("tax".to_string()),
            Some(g_n),
            Some(dec!(100)),
        ),
        (
            m.c.seeded.accounts["1100"],
            dec!(0),
            dec!(208.10),
            None,
            None,
            None,
            None,
        ),
    ];
    attendu.sort();
    assert_eq!(l, attendu);
    let t2 = formulaire(&m, 2025, 2).await;
    assert_eq!(chiffre(&t2, CHIFFRE_EXONEREES), dec!(-100), "{t2}");
    assert_eq!(chiffre(&t2, CHIFFRE_DIMINUTIONS), dec!(100), "{t2}");
}

// ---------------------------------------------------------------------------
// Revue de code P1 — L7 : tests prescrits
// ---------------------------------------------------------------------------

/// AC-9 — l'annulation d'un solde compté dans un décompte déposé est refusée ;
/// rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_annulation_d_un_solde_compte_dans_un_decompte_depose_est_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2026-01-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    regler(&m, id, "90", "2026-01-20").await;
    let (s, w) = solder(&m, id, "discount", "2026-02-10").await;
    assert_eq!(s, 200, "{w}");
    let je_solde = je(&w);
    let (ligne_tva, compte): (i64, i64) = sqlx::query_as(
        "SELECT id, account_id FROM journal_entry_lines WHERE entry_id = ? AND vat_role = 'tax'",
    )
    .bind(je_solde)
    .fetch_one(&pool)
    .await
    .unwrap();
    deposer_t1_2026(
        &m,
        &[LigneInstantanee {
            journal_entry_id: je_solde,
            journal_entry_line_id: ligne_tva,
            entry_number: 1,
            entry_date: d(2026, 2, 10),
            account_id: compte,
            account_number: "2200".into(),
            vat_code_id: m.codes.normal,
            vat_code: "VN".into(),
            rate_category: Some("normal".into()),
            vat_role: VatLineRole::Tax,
            line_amount: dec!(1.36),
            form_box: Some(303),
            rate: Some(dec!(8.1)),
            amount: dec!(-1.36),
            base_amount: dec!(-16.74),
        }],
    )
    .await;
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
    let sid = liste[1]["id"].as_i64().unwrap();
    // Revue de code P3 (M1) : la lecture annonce le refus — même gel, même
    // fonction (`refuser_si_periode_tva_deposee`), la période en étiquette.
    assert_eq!(liste[1]["cancellable"], json!(false), "{liste}");
    assert_eq!(liste[1]["cancelBlockedBy"], "VAT_PERIOD_FILED", "{liste}");
    assert_eq!(
        liste[1]["cancelBlockedLabel"], "2026-01-01/2026-03-31",
        "{liste}"
    );
    // Le règlement (sans ligne codée) n'est pas concerné par ce motif.
    assert_ne!(liste[0]["cancelBlockedBy"], "VAT_PERIOD_FILED", "{liste}");
    let (s, e) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 409, "{e}");
    // Revue de code P3 (L5) : la cause fixée.
    assert_eq!(code_erreur(&e), "VAT_PERIOD_FILED", "{e}");
    let (_, apres) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
    assert_eq!(
        apres.as_array().unwrap().len(),
        2,
        "rien d'annulé : {apres}"
    );
}

/// AC-10 (a, d) — `GET …/settlements` d'une facture d'une autre société : 404 ;
/// l'export CSV des règlements porte la clé `vatCodeId` d'une part neuve.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_liste_d_une_autre_societe_et_l_export_csv(pool: MySqlPool) {
    use kesh_api::auth::password::hash_password;
    use kesh_db::entities::address::StructuredAddress;
    use kesh_db::entities::{Language, NewCompany, NewUser, OrgType, Role};
    use kesh_db::repositories::{companies, invoice_settlements, users};
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2025-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    regler(&m, id, "90", "2025-04-15").await;
    let (s, w) = solder(&m, id, "discount", "2025-04-16").await;
    assert_eq!(s, 200, "{w}");
    // Une autre société, son administrateur.
    let autre = companies::create(
        &pool,
        NewCompany {
            name: "Autre société fictive SA".into(),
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
            org_type: OrgType::Pme,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .unwrap()
    .id;
    let admin = users::create(
        &pool,
        NewUser {
            username: format!("admin-{autre}"),
            password_hash: hash_password("password123").unwrap(),
            role: Role::Admin,
            active: true,
            company_id: autre,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let jeton = forge_jwt(admin, "Admin", autre);
    let (s, b) = get_avec(
        &m.c,
        &m.c.base_url,
        &jeton,
        &format!("/api/v1/invoices/{id}/settlements"),
    )
    .await;
    assert_eq!(s, 404, "{b}");
    // L'export CSV : la colonne `write_off_vat` porte la clé de la part codée.
    let rows = invoice_settlements::list_for_invoice(&pool, m.c.seeded.company_id, id)
        .await
        .unwrap();
    let mut csv = Vec::new();
    kesh_api::exports::csv_tables::serialize_invoice_settlements_csv(&rows, &mut csv).unwrap();
    let texte = String::from_utf8(csv).unwrap();
    assert!(
        texte.contains(&format!("\"\"vatCodeId\"\":{}", m.codes.normal)),
        "{texte}"
    );
}

// ---------------------------------------------------------------------------
// Revue de code P2 — M-1 : les bases de plusieurs parts sans TVA
// ---------------------------------------------------------------------------

/// M-1 — deux exportations de 150.00 sur deux codes, réglées de 199.99, soldées
/// en escompte de 100.01 sur un compte de produit : chaque base exacte vaut
/// 50.005 ; arrondies une à une (100.02), elles dépasseraient le débit de la
/// nature (100.01). Au plus fort reste, 50.01 et 50.00 : l'écriture s'équilibre,
/// aucun refus ; 200 et 220/221 réduits au centime.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn m1_deux_bases_sans_tva_a_cheval_sur_le_demi_centime(pool: MySqlPool) {
    let m = monter(&pool).await;
    let nature = nature_de_produit(&m).await;
    let etranger = code(
        &pool,
        m.c.seeded.company_id,
        ("ET", "CH"),
        "sale",
        Some(221),
        None,
    )
    .await;
    let (id, _) = facture(
        &m,
        "2025-01-10",
        vec![
            ligne(m.codes.export, "150", "0"),
            ligne(etranger, "150", "0"),
        ],
    )
    .await;
    regler(&m, id, "199.99", "2025-02-10").await;
    let (s, w) = solder(&m, id, "discount", "2025-02-11").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"], json!([]), "{w}");
    let l = lignes(&pool, je(&w)).await;
    let debit: Decimal = l.iter().map(|x| x.1).sum();
    let credit: Decimal = l.iter().map(|x| x.2).sum();
    assert_eq!((debit, credit), (dec!(100.01), dec!(100.01)), "{l:?}");
    let mut bases: Vec<(Option<i64>, Decimal)> = l
        .iter()
        .filter(|x| x.0 == nature)
        .map(|x| (x.3, x.1))
        .collect();
    bases.sort();
    // Égalité de reste départagée par le code croissant.
    let (premier, second) = if m.codes.export < etranger {
        (m.codes.export, etranger)
    } else {
        (etranger, m.codes.export)
    };
    let mut attendu = vec![(Some(premier), dec!(50.01)), (Some(second), dec!(50.00))];
    attendu.sort();
    assert_eq!(bases, attendu, "aucun reste sans code : {l:?}");
    let t1 = formulaire(&m, 2025, 1).await;
    assert_eq!(
        chiffre(&t1, CHIFFRE_CONTRE_PRESTATIONS),
        dec!(199.99),
        "{t1}"
    );
}

// ---------------------------------------------------------------------------
// Revue de code P3 — L5 : la portée nouvelle du gel
// ---------------------------------------------------------------------------

/// L5 — le solde d'une **exportation seule** codée, daté d'une période de TVA
/// déposée : sur un compte de produit, sa version codée porte la ligne de base
/// (C-5-21) et le gel la refuse (`409 VAT_PERIOD_FILED`) ; sur un compte de
/// charge, la version codée n'a aucune ligne codée : admis, `untaxed_part`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l5_le_gel_d_un_solde_d_exportation_seule(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id_produit, _) = facture(&m, "2025-11-10", vec![ligne(m.codes.export, "100", "0")]).await;
    let (id_charge, _) = facture(&m, "2025-11-11", vec![ligne(m.codes.export, "100", "0")]).await;
    regler(&m, id_produit, "90", "2025-12-01").await;
    regler(&m, id_charge, "90", "2025-12-01").await;
    deposer_t1_2026(&m, &[]).await;
    // Nature de charge (montage : `4000`) : admis, avertissement.
    let (s, w) = solder(&m, id_charge, "discount", "2026-02-10").await;
    assert_eq!(s, 200, "{w}");
    assert_eq!(w["warnings"][0]["details"]["reason"], "untaxed_part", "{w}");
    assert!(lignes(&pool, je(&w)).await.iter().all(|x| x.3.is_none()));
    // Nature de produit : la ligne de base codée tombe sous le gel.
    nature_de_produit(&m).await;
    let (s, e) = solder(&m, id_produit, "discount", "2026-02-10").await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
}

// ---------------------------------------------------------------------------
// Revue de code P4 — M3 : le dé-rapprochement d'une écriture codée
// ---------------------------------------------------------------------------

/// Un compte bancaire lié à un compte `1020` neuf, et une transaction de
/// `montant` au jour `le` ; rend `(compte du grand livre, transaction)`.
async fn banque_et_transaction(m: &M, montant: &str, le: &str) -> (i64, i64) {
    use kesh_db::entities::{
        BankImportSourceFormat, NewBankAccount, NewBankImport, NewBankTransaction,
    };
    use kesh_db::repositories::{bank_accounts, bank_imports};
    let cid = m.c.seeded.company_id;
    let ledger: i64 =
        sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = '1020'")
            .bind(cid)
            .fetch_optional(&m.c.pool)
            .await
            .unwrap()
            .unwrap_or(0);
    let ledger = if ledger > 0 {
        ledger
    } else {
        sqlx::query_scalar(
            "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
             VALUES (?, '1020', 'Banque fictive', 'Asset', 1, 1) RETURNING id",
        )
        .bind(cid)
        .fetch_one(&m.c.pool)
        .await
        .unwrap()
    };
    let bank: i64 = match sqlx::query_scalar::<_, i64>(
        "SELECT id FROM bank_accounts WHERE company_id = ? AND journal_account_id = ?",
    )
    .bind(cid)
    .bind(ledger)
    .fetch_optional(&m.c.pool)
    .await
    .unwrap()
    {
        Some(id) => id,
        None => {
            let id = bank_accounts::create(
                &m.c.pool,
                NewBankAccount {
                    company_id: cid,
                    bank_name: "Banque fictive".into(),
                    iban: "CH4431999123000889012".into(),
                    qr_iban: None,
                    is_primary: false,
                },
            )
            .await
            .unwrap()
            .id;
            sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
                .bind(ledger)
                .bind(id)
                .execute(&m.c.pool)
                .await
                .unwrap();
            id
        }
    };
    let jour = chrono::NaiveDate::parse_from_str(le, "%Y-%m-%d").unwrap();
    let mut tx = m.c.pool.begin().await.unwrap();
    let (_, txs) = bank_imports::create_with_transactions(
        &mut tx,
        NewBankImport {
            company_id: cid,
            bank_account_id: bank,
            filename: "releve.xml".into(),
            file_hash: format!("{:0>64}", format!("{bank}{le}").replace('-', "")),
            source_format: BankImportSourceFormat::Camt053V04,
            statement_id: Some(format!("P4-{bank}-{le}")),
            period_from: jour,
            period_to: jour,
            opening_balance: None,
            closing_balance: None,
            transaction_count: 1,
            imported_by_user_id: m.c.seeded.admin_user_id,
        },
        vec![NewBankTransaction {
            company_id: cid,
            bank_account_id: bank,
            booking_date: jour,
            value_date: Some(jour),
            amount: montant.parse().unwrap(),
            currency: "CHF".into(),
            reference: None,
            details: "Encaissement".into(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: Some("Client fictif SA".into()),
            counterparty_email: None,
            provider_type: None,
        }],
    )
    .await
    .expect("import");
    tx.commit().await.unwrap();
    (ledger, txs[0].id)
}

/// Une vente encaissée, **codée** (`D banque / C produit base / C TVA due tax`),
/// au journal Banque, rattachée à une transaction du même jour ; rend la
/// transaction.
async fn encaissement_code_rattache(m: &M, le: &str) -> i64 {
    let (ledger, t) = banque_et_transaction(m, "108.10", le).await;
    let a = &m.c.seeded.accounts;
    let entree = saisir(
        &m.c,
        json!({
            "entryDate": le,
            "journal": "Banque",
            "description": format!("vente encaissée {le}"),
            "lines": [
                { "accountId": ledger, "debit": "108.10", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00",
                  "vat": vat(m.codes.normal, "base", 1) },
                { "accountId": m.c.tva_due, "debit": "0", "credit": "8.10",
                  "vat": vat(m.codes.normal, "tax", 1) },
            ],
        }),
    )
    .await;
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/reconciliation/transactions/{t}/link-entry"),
        json!({ "journalEntryId": entree }),
    )
    .await;
    assert_eq!(s, 200, "rattachement : {b}");
    t
}

/// M3 (revue de code P4) — le dé-rapprochement d'une écriture codée datée
/// d'une période de TVA déposée : la lecture l'annonce (`cancellable = false`,
/// `VAT_PERIOD_FILED`, la période), le clic est refusé (`409`) ; la même
/// écriture dans une période non déposée reste annulable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn m3_le_de_rapprochement_d_une_ecriture_codee_en_periode_deposee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let deposee = encaissement_code_rattache(&m, "2026-02-12").await;
    let ouverte = encaissement_code_rattache(&m, "2026-04-14").await;
    // Revue de code P5 (L-b) : un encaissement **non codé** du T1 (créance
    // soldée par la banque), rattaché.
    let (ledger, non_codee) = banque_et_transaction(&m, "108.10", "2026-02-13").await;
    let entree = saisir(
        &m.c,
        json!({
            "entryDate": "2026-02-13",
            "journal": "Banque",
            "description": "encaissement non codé",
            "lines": [
                { "accountId": ledger, "debit": "108.10", "credit": "0" },
                { "accountId": m.c.seeded.accounts["1100"], "debit": "0", "credit": "108.10" },
            ],
        }),
    )
    .await;
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/reconciliation/transactions/{non_codee}/link-entry"),
        json!({ "journalEntryId": entree }),
    )
    .await;
    assert_eq!(s, 200, "rattachement : {b}");
    let vue = |t: i64| format!("/api/v1/reconciliation/transactions/{t}");
    let (s, avant) = get(&m.c, &vue(deposee)).await;
    assert_eq!(s, 200, "{avant}");
    assert_eq!(
        avant["cancellable"],
        json!(true),
        "témoin avant le dépôt : {avant}"
    );
    deposer_t1_2026(&m, &[]).await;
    let (_, v) = get(&m.c, &vue(deposee)).await;
    assert_eq!(v["cancellable"], json!(false), "{v}");
    assert_eq!(v["cancelBlockedBy"], "VAT_PERIOD_FILED", "{v}");
    assert_eq!(v["cancelBlockedLabel"], "2026-01-01/2026-03-31", "{v}");
    let (s, e) = post(&m.c, &format!("{}/cancel", vue(deposee)), json!({})).await;
    assert_eq!((s, code_erreur(&e)), (409, "VAT_PERIOD_FILED"), "{e}");
    // Cas négatif (revue de code P5, L-b) : écriture non codée, période déposée —
    // annoncée annulable, et annulée.
    let (_, v) = get(&m.c, &vue(non_codee)).await;
    assert_eq!(v["cancellable"], json!(true), "{v}");
    let (s, b) = post(&m.c, &format!("{}/cancel", vue(non_codee)), json!({})).await;
    assert_eq!(s, 200, "{b}");
    // Cas négatif : période non déposée — annoncée annulable, et annulée.
    let (_, v) = get(&m.c, &vue(ouverte)).await;
    assert_eq!(v["cancellable"], json!(true), "{v}");
    let (s, b) = post(&m.c, &format!("{}/cancel", vue(ouverte)), json!({})).await;
    assert_eq!(s, 200, "{b}");
}

// ---------------------------------------------------------------------------
// Story 85-8a1 (AC-1, AC-2 c, AC-7 d et f) — un code d'achat sur la vente
// ---------------------------------------------------------------------------

/// La forme fixée du repli d'un code d'achat (C-8a1-7), que 85-8b relit.
fn repli_code_d_achat() -> Value {
    json!([{ "code": "VAT_DOCUMENT_NOT_CODED",
        "details": { "reason": "purchase_code_on_sale" } }])
}

/// Montage de 85-8b (validation P2) : facture `VN` + `EX` ; **seule la ligne de
/// base `EX`** de l'écriture de vente est recodée d'un code d'achat (sans impôt
/// préalable : aucun avertissement base × taux), par le geste « attributs de
/// ligne » de l'Epic 82 — le chemin de l'API qui expose l'avoir. Le geste
/// avertit `VAT_PURCHASE_CODE_ON_REVENUE` (AC-7 f, écriture de facture) ;
/// l'avoir ne recopie pas le code : il se replie, signalé en réponse et à
/// l'audit (AC-1, AC-7 d) ; ni `SALE_VAT_NOT_FOUND` ni `500`.
///
/// Story 85-8b (AC-1 b, T-2, C-8b-11) — le test HTTP de 85-8a1 (son AC-2 c),
/// repris sous ce nom et complété : le code d'achat est `SANSIP` (genre
/// `purchase`, sans chiffre ni catégorie), et aucune ligne — écriture de l'avoir,
/// lignes de l'avoir — ne le porte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sansip_jamais_herite_par_un_avoir(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let achat = code(&pool, cid, ("SANSIP", "CH"), "purchase", None, None).await;
    let (id, v) = facture(
        &m,
        "2025-03-10",
        vec![
            ligne(m.codes.normal, "100", "8.1"),
            ligne(m.codes.export, "50", "0"),
        ],
    )
    .await;
    let je_vente = je(&v);
    let (s, e) = get(&m.c, &format!("/api/v1/journal-entries/{je_vente}")).await;
    assert_eq!(s, 200, "{e}");
    let l_ex = e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["vat"]["codeId"] == json!(m.codes.export) && l["vat"]["role"] == "base")
        .unwrap_or_else(|| panic!("montage : base EX absente de {e}"))
        .clone();
    let (s, r) = envoyer(
        &m.c,
        reqwest::Method::PATCH,
        &format!("/api/v1/journal-entries/{je_vente}/line-attributes"),
        json!({ "version": e["version"], "lines": [{ "lineId": l_ex["id"],
            "vat": { "codeId": achat, "role": "base", "group": l_ex["vat"]["group"] } }] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    let rang = l_ex["lineOrder"].as_i64().unwrap_or_else(|| {
        // rang = position dans l'écriture (1-based)
        e["lines"]
            .as_array()
            .unwrap()
            .iter()
            .position(|l| l["id"] == l_ex["id"])
            .unwrap() as i64
            + 1
    });
    assert_eq!(
        r["warnings"],
        json!([{ "code": "VAT_PURCHASE_CODE_ON_REVENUE", "line": rang,
            "group": l_ex["vat"]["group"] }]),
        "AC-7 f : {r}"
    );
    let audit = trace(&pool, "journal_entry.line_attributes_changed", je_vente).await;
    assert_eq!(audit["vatWarnings"], r["warnings"], "{audit}");

    let (s, cn) = avoir(&m, id, "2025-08-20").await;
    assert_eq!(s, 201, "ni SALE_VAT_NOT_FOUND ni 500 : {cn}");
    assert_eq!(cn["warnings"], repli_code_d_achat(), "{cn}");
    let audit = trace(&pool, "credit_note.created", cn["id"].as_i64().unwrap()).await;
    assert_eq!(audit["vatWarnings"], repli_code_d_achat(), "{audit}");
    let ecriture = lignes(&pool, je(&cn)).await;
    assert!(
        ecriture.iter().all(|l| l.3.is_none()),
        "repli : aucune ligne codée, aucun code d'achat recopié : {ecriture:?}"
    );
    let (_, g) = get(&m.c, &format!("/api/v1/credit-notes/{}", cn["id"])).await;
    for l in g["lines"].as_array().unwrap() {
        assert_ne!(l["vatCodeId"], json!(achat), "ligne d'avoir : {g}");
    }
}

// ---------------------------------------------------------------------------
// Story 85-8b (AC-1) — `SANSIP` jamais sur une vente, ni hérité par un solde
// ---------------------------------------------------------------------------

/// Le code « sans impôt préalable » du montage : genre `purchase`, sans chiffre
/// ni catégorie (le geste de `common/tva.rs`, jamais un nom en dur côté production).
async fn code_sansip(m: &M) -> i64 {
    code(
        &m.c.pool,
        m.c.seeded.company_id,
        ("SANSIP", "CH"),
        "purchase",
        None,
        None,
    )
    .await
}

/// Story 85-8b (AC-1 a, T-1) — un code d'achat (`SANSIP`) sur une ligne de
/// facture client est refusé `400 VAT_SALE_CODE_EXPECTED` à la création, à la
/// modification et à la validation (ligne retouchée en base : l'API ne permet
/// pas de la poser) ; rien n'est écrit, aucun numéro consommé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sansip_refuse_sur_une_ligne_de_facture_client(pool: MySqlPool) {
    let m = monter(&pool).await;
    let sansip = code_sansip(&m).await;
    let corps = |code: i64| {
        json!({ "contactId": m.client, "date": "2025-03-10",
            "lines": [ligne(code, "100", "8.1")] })
    };
    let nombre = || async {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM invoices WHERE company_id = ?")
            .bind(m.c.seeded.company_id)
            .fetch_one(&pool)
            .await
            .unwrap()
    };

    // Création.
    let avant = nombre().await;
    let (s, e) = post(&m.c, "/api/v1/invoices", corps(sansip)).await;
    assert_eq!((s, code_erreur(&e)), (400, "VAT_SALE_CODE_EXPECTED"), "{e}");
    assert_eq!(nombre().await, avant, "aucune facture créée");

    // Modification d'un brouillon valide.
    let (s, b) = post(&m.c, "/api/v1/invoices", corps(m.codes.normal)).await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let v0 = version(&m, id).await;
    let mut modif = corps(sansip);
    modif["version"] = v0.clone();
    let (s, e) = envoyer(
        &m.c,
        reqwest::Method::PUT,
        &format!("/api/v1/invoices/{id}"),
        modif,
    )
    .await;
    assert_eq!((s, code_erreur(&e)), (400, "VAT_SALE_CODE_EXPECTED"), "{e}");
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(g["version"], v0, "{g}");
    assert_eq!(g["lines"][0]["vatCodeId"], json!(m.codes.normal), "{g}");

    // Validation d'un brouillon dont la ligne est retouchée en base.
    sqlx::query("UPDATE invoice_lines SET vat_code_id = ? WHERE invoice_id = ?")
        .bind(sansip)
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let ecritures = || async {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
            .bind(m.c.seeded.company_id)
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    let avant = ecritures().await;
    let (s, e) = post(&m.c, &format!("/api/v1/invoices/{id}/validate"), json!({})).await;
    assert_eq!((s, code_erreur(&e)), (400, "VAT_SALE_CODE_EXPECTED"), "{e}");
    assert_eq!(ecritures().await, avant, "aucune écriture");
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(g["status"], "draft", "{g}");
    assert!(
        g["invoiceNumber"].is_null() && g["journalEntryId"].is_null(),
        "aucun numéro consommé : {g}"
    );
    assert_eq!(g["version"], v0, "{g}");
}

/// Story 85-8b (AC-1 c, T-3, C-8b-12) — un solde ne recopie jamais `SANSIP`.
/// La version codée d'un solde se bâtit sur les lignes de la **facture** : la
/// ligne `EX` est retouchée dans `invoice_lines` **et** dans l'écriture de vente
/// (sans changer montant ni taux) ; la nature est un compte de **produit**
/// (`nature_de_produit`), sans quoi la base de la part sans TVA ne s'écrirait pas
/// codée et le test serait vide. Deux factures : escompte, puis perte. Ni `409`
/// ni `500` ; repli signalé (réponse et audit) ; aucun `untaxed_part` ; aucune
/// ligne ni part `vatShares` ne porte `SANSIP`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sansip_jamais_herite_par_un_solde(pool: MySqlPool) {
    let m = monter(&pool).await;
    let sansip = code_sansip(&m).await;
    nature_de_produit(&m).await;
    for (nature, regle) in [("discount", "140"), ("bad_debt", "100")] {
        let (id, v) = facture(
            &m,
            "2025-03-10",
            vec![
                ligne(m.codes.normal, "100", "8.1"),
                ligne(m.codes.export, "50", "0"),
            ],
        )
        .await;
        let n = sqlx::query(
            "UPDATE invoice_lines SET vat_code_id = ? WHERE invoice_id = ? AND vat_code_id = ?",
        )
        .bind(sansip)
        .bind(id)
        .bind(m.codes.export)
        .execute(&pool)
        .await
        .unwrap()
        .rows_affected();
        assert_eq!(n, 1, "montage : ligne EX de la facture");
        let n = sqlx::query(
            "UPDATE journal_entry_lines SET vat_code_id = ? WHERE entry_id = ? \
             AND vat_code_id = ? AND vat_role = 'base'",
        )
        .bind(sansip)
        .bind(je(&v))
        .bind(m.codes.export)
        .execute(&pool)
        .await
        .unwrap()
        .rows_affected();
        assert_eq!(n, 1, "montage : base EX de l'écriture de vente");
        regler(&m, id, regle, "2025-04-15").await;
        let (s, w) = solder(&m, id, nature, "2025-04-16").await;
        assert!(
            s != 500 && code_erreur(&w) != "SALE_VAT_NOT_FOUND",
            "{nature} : montage à reprendre : {w}"
        );
        assert_eq!(s, 200, "{nature} : {w}");
        let avertissements = w["warnings"].as_array().unwrap();
        assert!(
            avertissements.contains(&repli_code_d_achat()[0]),
            "{nature} : repli signalé : {w}"
        );
        assert!(
            !avertissements
                .iter()
                .any(|a| a["details"]["reason"] == "untaxed_part"),
            "{nature} : la base de la part EX a été construite, puis repliée : {w}"
        );
        let audit = trace(&pool, "invoice.written_off", id).await;
        assert!(
            audit["vatWarnings"]
                .as_array()
                .is_some_and(|a| a.contains(&repli_code_d_achat()[0])),
            "{nature} : {audit}"
        );
        let l = lignes(&pool, je(&w)).await;
        assert!(
            l.iter().all(|x| x.3 != Some(sansip)),
            "{nature} : aucune ligne SANSIP : {l:?}"
        );
        let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
        for r in liste.as_array().unwrap() {
            for p in r["vatShares"].as_array().into_iter().flatten() {
                assert_ne!(p["vatCodeId"], json!(sansip), "{nature} : {liste}");
            }
        }
    }
}
