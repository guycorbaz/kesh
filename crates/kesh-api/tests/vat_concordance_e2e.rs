//! Story 83-3a — la concordance de la TVA, **par HTTP**
//! (`GET /vat-periods/{year}/{period}/concordance`), et les gardes de source de
//! sa lecture.
//!
//! - AC-11 : `credit_note_vat_seen_by_concordance`, **réécriture de
//!   `credit_note_excludes_vat_from_report`** (test de `kesh-report` de l'ancien
//!   calcul par taux, retiré par la Story 83-6), qui gravait #392 : l'avoir est vu par le
//!   membre grand livre ; sa variante codée, contre-passée à horloge arrêtée ;
//! - AC-12 : chaque genre et chaque motif, codes `DE` sans effet, écriture
//!   mixte, #1605 (journal Banque), jours non inscrits (C-3a-9), limite de la
//!   part déductible du jour (Q-3-2), achat partiellement déductible scindé ou
//!   non (AC-7 de 83-4a, reporté ici) ; **chaque** concordance rendue vérifie
//!   « différence = somme des effets » et les sommes de `ledger.accounts`
//!   ([`invariants`]) ;
//! - AC-10 : refus hérités du formulaire, mêmes corps et sans trace ; trace
//!   `report.generated` (session, clé d'API), rôle Consultation ;
//! - AC-7 : comptes désignés ;
//! - gardes de source (`source_assainie`) : aucune jointure à un document, aucun
//!   nom de code du jeu suisse, un seul instantané de lecture.
//!
//! Les codes se créent ici par genre, chiffre, catégorie et juridiction — aucun
//! nom du jeu suisse. Montage : `common::tva` (mis en commun, AC-12). Fixtures
//! fictives.

mod common;

#[path = "common/source_assainie.rs"]
mod assainissement;

use kesh_db::entities::Acteur;
use std::collections::BTreeMap;

use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_concordance::{GenreEcartConcordance, StatutConcordance};
use kesh_core::accounting::vat_form::{CHIFFRE_EXONEREES, CHIFFRE_PREALABLE_CHARGES};
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::{NewCreditNote, NewInvoice, NewInvoiceLine, NewUser, Role};
use kesh_db::repositories::{contacts, credit_notes, invoices, users};
use reqwest::Method;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use assainissement::{racine_crates, source_assainie};
use common::tva::*;

// ---------------------------------------------------------------------------
// Outils
// ---------------------------------------------------------------------------

/// La concordance d'une période, `200` exigé, invariants vérifiés.
async fn concordance(c: &Ctx, year: i32, period: u32) -> Value {
    let (s, b) = get(
        c,
        &format!("/api/v1/vat-periods/{year}/{period}/concordance"),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    invariants(&b);
    b
}

/// « Différence = somme des effets » côté par côté, `ledger − form`, et les
/// sommes de `ledger.accounts` égales aux totaux du grand livre.
fn invariants(b: &Value) {
    let (mut du, mut prealable) = (Decimal::ZERO, Decimal::ZERO);
    for e in b["discrepancies"].as_array().unwrap() {
        du += dec_de(&e["effectTaxDue"]);
        prealable += dec_de(&e["effectInputTax"]);
    }
    let diff_du = dec_de(&b["difference"]["taxDue"]);
    let diff_prealable = dec_de(&b["difference"]["inputTax"]);
    assert_eq!(diff_du, du.normalize(), "Σ effets taxDue — {b}");
    assert_eq!(
        diff_prealable,
        prealable.normalize(),
        "Σ effets inputTax — {b}"
    );
    assert_eq!(
        diff_du,
        (dec_de(&b["ledger"]["taxDue"]) - dec_de(&b["form"]["taxDue"])).normalize(),
        "{b}"
    );
    assert_eq!(
        diff_prealable,
        (dec_de(&b["ledger"]["inputTax"]) - dec_de(&b["form"]["inputTax"])).normalize(),
        "{b}"
    );
    let (mut s_du, mut s_prealable) = (Decimal::ZERO, Decimal::ZERO);
    for a in b["ledger"]["accounts"].as_array().unwrap() {
        let (debit, credit) = (dec_de(&a["debit"]), dec_de(&a["credit"]));
        match a["side"].as_str().unwrap() {
            "taxDue" => s_du += credit - debit,
            "inputTax" => s_prealable += debit - credit,
            autre => panic!("côté inconnu {autre}"),
        }
    }
    assert_eq!(s_du.normalize(), dec_de(&b["ledger"]["taxDue"]), "{b}");
    assert_eq!(
        s_prealable.normalize(),
        dec_de(&b["ledger"]["inputTax"]),
        "{b}"
    );
}

/// Les écarts `(lineId, kind)`.
fn ecarts(b: &Value) -> Vec<(i64, String)> {
    b["discrepancies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["lineId"].as_i64().unwrap(),
                e["kind"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn genre(g: GenreEcartConcordance) -> String {
    g.as_str().to_string()
}

fn statut(b: &Value) -> &str {
    b["status"].as_str().unwrap()
}

/// Désigne `compte` pour la TVA due de la société (`company_invoice_settings`).
async fn designer_tva_due(c: &Ctx, compte: i64) {
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(compte)
    .bind(c.seeded.company_id)
    .execute(&c.pool)
    .await
    .unwrap();
}

/// L'année 2026 réglée (effective, trimestrielle, convenue), inscription dès `du`.
async fn annee_2026(c: &Ctx, du: chrono::NaiveDate) {
    inscrire(
        &c.pool,
        c.seeded.company_id,
        du,
        &[effective_trimestrielle(2026)],
    )
    .await;
}

/// Un code de vente suisse au taux normal.
async fn code_de_vente(c: &Ctx) -> i64 {
    code(
        &c.pool,
        c.seeded.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await
}

/// Une vente codée de 1000 + 81 au journal `journal`.
fn vente_au_journal(c: &Ctx, date: &str, x: i64, journal: &str) -> Value {
    let mut v = vente(c, date, x, "1000.00", "81.00");
    v["journal"] = json!(journal);
    v
}

/// L'identifiant de la ligne de l'écriture `entry_id` posée sur `compte`.
async fn ligne_sur(c: &Ctx, entry_id: i64, compte: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT id FROM journal_entry_lines WHERE entry_id = ? AND account_id = ? \
         ORDER BY line_order LIMIT 1",
    )
    .bind(entry_id)
    .bind(compte)
    .fetch_one(&c.pool)
    .await
    .unwrap()
}

/// Une facture validée au 15.6.2026 : une ligne de 1000 au taux de 8.10 %, sa
/// TVA de 81 sans code sur le compte désigné. Rend la facture et son écriture.
async fn facture_validee(c: &Ctx) -> (i64, i64) {
    let s = &c.seeded;
    let contact = contacts::create(
        &c.pool,
        Acteur::utilisateur(s.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: s.company_id,
            contact_type: ContactType::Personne,
            name: "Client fictif".into(),
            first_name: None,
            last_name: None,
            is_client: true,
            is_supplier: false,
            address: Some("Rue 1\n1000 Lausanne".into()),
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: Salutation::Neutre,
        },
    )
    .await
    .unwrap()
    .id;
    let date = d(2026, 6, 15);
    let (facture, _) = invoices::create(
        &c.pool,
        Acteur::utilisateur(s.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: s.company_id,
            contact_id: contact,
            date,
            due_date: Some(date),
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation fictive".into(),
                quantity: dec!(1),
                unit_price: dec!(1000),
                vat_rate: dec!(8.10),
            }],
        },
    )
    .await
    .unwrap();
    // Story 85-4a : une vente non codée (d'avant l'Epic 85), validée sans codes.
    let validee = valider_sans_codes(&c.pool, s.company_id, facture.id, s.admin_user_id).await;
    let ecriture = validee
        .invoice
        .journal_entry_id
        .expect("écriture de la facture");
    (facture.id, ecriture)
}

// ---------------------------------------------------------------------------
// AC-11 — les tests qui ferment #392
// ---------------------------------------------------------------------------

/// Réécriture de `credit_note_excludes_vat_from_report` (test de `kesh-report`
/// de l'ancien calcul par taux, retiré par la Story 83-6), qui gravait #392 : la
/// facture du T2 et son avoir du T3, non codés, sont **vus** par le membre grand
/// livre, chacun dans sa période.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn credit_note_vat_seen_by_concordance(pool: MySqlPool) {
    let c = setup(&pool).await;
    annee_2026(&c, d(2026, 1, 1)).await;
    designer_tva_due(&c, c.tva_due).await;
    let (facture, ecriture_facture) = facture_validee(&c).await;
    let ligne_facture = ligne_sur(&c, ecriture_facture, c.tva_due).await;

    let t2_avant = concordance(&c, 2026, 2).await;
    assert_eq!(
        ecarts(&t2_avant),
        [(ligne_facture, genre(GenreEcartConcordance::LigneSansCode))]
    );
    assert_eq!(
        dec_de(&t2_avant["discrepancies"][0]["effectTaxDue"]),
        dec!(81)
    );
    assert_eq!(statut(&t2_avant), "discrepancies");

    let avoir = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: c.seeded.company_id,
            invoice_id: facture,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(c.seeded.admin_user_id),
    )
    .await
    .expect("avoir");
    let ecriture_avoir = avoir
        .credit_note
        .journal_entry_id
        .expect("écriture de l'avoir");
    let ligne_avoir = ligne_sur(&c, ecriture_avoir, c.tva_due).await;

    // Assertion 1 : le T3 voit l'avoir.
    let t3 = concordance(&c, 2026, 3).await;
    assert_eq!(dec_de(&t3["ledger"]["taxDue"]), dec!(-81));
    assert_eq!(dec_de(&t3["form"]["taxDue"]), dec!(0));
    assert_eq!(dec_de(&t3["difference"]["taxDue"]), dec!(-81));
    assert_eq!(
        ecarts(&t3),
        [(ligne_avoir, genre(GenreEcartConcordance::LigneSansCode))]
    );
    assert_eq!(dec_de(&t3["discrepancies"][0]["effectTaxDue"]), dec!(-81));
    assert_eq!(statut(&t3), "discrepancies");

    // Assertion 2 : l'émission de l'avoir ne change pas la concordance du T2.
    let t2_apres = concordance(&c, 2026, 2).await;
    assert_eq!(t2_apres, t2_avant);
}

/// Variante codée, sur une **autre société** (base neuve) : la vente passée par
/// une écriture codée en juin et sa contre-passation au 1.7.2026 (horloge
/// arrêtée, `/reverse` datant l'inverse du jour) → T2 et T3 `balanced`, et au T3
/// les deux membres voient la diminution, chacun par sa propre lecture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn credit_note_vat_seen_by_concordance_variante_codee(pool: MySqlPool) {
    let c = setup_a(&pool, Some(instant("2026-07-01T10:00:00Z"))).await;
    annee_2026(&c, d(2026, 1, 1)).await;
    let x = code_de_vente(&c).await;
    let id = saisir(&c, vente_au_journal(&c, "2026-06-15", x, "Ventes")).await;
    let (s, b) = envoyer(
        &c,
        Method::POST,
        &format!("/api/v1/journal-entries/{id}/reverse"),
        json!({}),
    )
    .await;
    assert!(s == 200 || s == 201, "contre-passation : {s} {b}");

    let t2 = concordance(&c, 2026, 2).await;
    assert_eq!(statut(&t2), "balanced", "{t2}");
    let t3 = concordance(&c, 2026, 3).await;
    assert_eq!(statut(&t3), "balanced", "{t3}");
    assert_eq!(dec_de(&t3["difference"]["taxDue"]), dec!(0));
    assert_eq!(dec_de(&t3["form"]["taxDue"]), dec!(-81));
    assert_eq!(dec_de(&t3["ledger"]["taxDue"]), dec!(-81));
}

// ---------------------------------------------------------------------------
// AC-12 — les autres genres, un test chacun
// ---------------------------------------------------------------------------

/// `TAX_LINE_OFF_VAT_ACCOUNT` : rôle `VatPayable` retiré de `2200` et posé sur un
/// autre compte après coup ; la ligne n'est pas lue en « sans code ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ligne_comptee_hors_d_un_compte_de_tva(pool: MySqlPool) {
    let c = setup(&pool).await;
    annee_2026(&c, d(2026, 1, 1)).await;
    let x = code_de_vente(&c).await;
    let id = saisir(&c, vente_au_journal(&c, "2026-05-10", x, "Ventes")).await;
    let ligne = ligne_sur(&c, id, c.tva_due).await;
    sqlx::query("UPDATE accounts SET role = NULL WHERE id = ?")
        .bind(c.tva_due)
        .execute(&pool)
        .await
        .unwrap();
    compte(
        &pool,
        c.seeded.company_id,
        "2205",
        "Liability",
        "VatPayable",
    )
    .await;
    let b = concordance(&c, 2026, 2).await;
    assert_eq!(
        ecarts(&b),
        [(ligne, genre(GenreEcartConcordance::ImpotHorsCompteDeTva))]
    );
    let e = &b["discrepancies"][0];
    assert_eq!(dec_de(&e["effectTaxDue"]), dec!(-81));
    assert_eq!(dec_de(&e["effectInputTax"]), dec!(0));
    assert!(e["accountRole"].is_null());
}

/// `TAX_LINE_ON_OTHER_SIDE` : TVA d'un code d'achat au crédit de la TVA due.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ligne_comptee_sur_le_compte_de_l_autre_cote(pool: MySqlPool) {
    let c = setup(&pool).await;
    annee_2026(&c, d(2026, 1, 1)).await;
    let cid = c.seeded.company_id;
    let achat = code(
        &pool,
        cid,
        ("IP", "CH"),
        "purchase",
        Some(CHIFFRE_PREALABLE_CHARGES as i16),
        Some("normal"),
    )
    .await;
    let a = &c.seeded.accounts;
    let ids = poser_sql(
        &c,
        d(2026, 5, 12),
        &[
            (a["4000"], "1000.00", "0", Some((achat, "base", 1))),
            (c.tva_due, "0", "81.00", Some((achat, "tax", 1))),
            (a["2000"], "0", "919.00", None),
        ],
    )
    .await;
    let b = concordance(&c, 2026, 2).await;
    let mouvement: Vec<&Value> = b["discrepancies"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == genre(GenreEcartConcordance::ImpotDeLAutreCote))
        .collect();
    assert_eq!(mouvement.len(), 1, "{b}");
    assert_eq!(mouvement[0]["lineId"], ids[1]);
    assert_eq!(dec_de(&mouvement[0]["effectTaxDue"]), dec!(81));
    assert_eq!(dec_de(&mouvement[0]["effectInputTax"]), dec!(81));
}

/// `CODED_LINE_NOT_COUNTED` : code de vente sans catégorie (220) portant une
/// TVA (`form_warning`, `VAT_TAX_ON_UNTAXED_CODE`) ; code `DE` sur `2200`
/// (`foreign_code`) ; ligne `CH` de rôle `tax_deferred` sur `2200`
/// (`deferred_role`) — posées par SQL (C-3a-3).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_lignes_codees_non_comptees_et_leurs_motifs(pool: MySqlPool) {
    let c = setup(&pool).await;
    annee_2026(&c, d(2026, 1, 1)).await;
    let cid = c.seeded.company_id;
    let exoneree = code(
        &pool,
        cid,
        ("EX", "CH"),
        "sale",
        Some(CHIFFRE_EXONEREES as i16),
        None,
    )
    .await;
    let etrangere = code(&pool, cid, ("VDE", "DE"), "sale", None, Some("normal")).await;
    let x = code_de_vente(&c).await;
    let a = &c.seeded.accounts;
    let mut lignes = BTreeMap::new();
    for (motif, tva) in [
        ("form_warning", (exoneree, "tax", 1)),
        ("foreign_code", (etrangere, "tax", 1)),
        ("deferred_role", (x, "tax_deferred", 1)),
    ] {
        let ids = poser_sql(
            &c,
            d(2026, 5, 3),
            &[
                (a["1100"], "19.00", "0", None),
                (c.tva_due, "0", "19.00", Some(tva)),
            ],
        )
        .await;
        lignes.insert(ids[1], motif);
    }
    let b = concordance(&c, 2026, 2).await;
    let mut vus = BTreeMap::new();
    for e in b["discrepancies"].as_array().unwrap() {
        if e["kind"] != genre(GenreEcartConcordance::LigneCodeeNonComptee) {
            continue;
        }
        let id = e["lineId"].as_i64().unwrap();
        vus.insert(id, e["reason"].as_str().unwrap());
        assert_eq!(dec_de(&e["effectTaxDue"]), dec!(19), "{e}");
        if e["reason"] == "form_warning" {
            assert_eq!(e["formWarning"], "VAT_TAX_ON_UNTAXED_CODE");
        } else {
            assert!(e.get("formWarning").is_none(), "{e}");
        }
    }
    assert_eq!(vus, lignes, "{b}");
}

/// Jours non inscrits (C-3a-9) : inscription au 15.1.2026 ; une ligne `tax`
/// d'un code imposable datée du 10.1 (posée par SQL, la saisie la refusant) →
/// `VAT_FORM_LINE_OUTSIDE_REGISTRATION` ; une ligne **sans code** sur `2200`
/// du même jour → `UNCODED_LINE_ON_VAT_ACCOUNT` (période calendaire entière).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_jours_non_inscrits(pool: MySqlPool) {
    let c = setup(&pool).await;
    annee_2026(&c, d(2026, 1, 15)).await;
    let x = code_de_vente(&c).await;
    let a = &c.seeded.accounts;
    let codee = poser_sql(
        &c,
        d(2026, 1, 10),
        &[
            (a["1100"], "1081.00", "0", None),
            (a["3000"], "0", "1000.00", Some((x, "base", 1))),
            (c.tva_due, "0", "81.00", Some((x, "tax", 1))),
        ],
    )
    .await;
    let sans_code = poser_sql(
        &c,
        d(2026, 1, 10),
        &[
            (a["1100"], "5.00", "0", None),
            (c.tva_due, "0", "5.00", None),
        ],
    )
    .await;
    let b = concordance(&c, 2026, 1).await;
    let mut vus = Vec::new();
    for e in b["discrepancies"].as_array().unwrap() {
        vus.push((e["lineId"].as_i64().unwrap(), e["kind"].as_str().unwrap()));
        if e["lineId"] == codee[2] && e["kind"] == "CODED_LINE_NOT_COUNTED" {
            assert_eq!(e["reason"], "form_warning");
            assert_eq!(e["formWarning"], "VAT_FORM_LINE_OUTSIDE_REGISTRATION");
        }
    }
    assert!(vus.contains(&(codee[2], "CODED_LINE_NOT_COUNTED")), "{b}");
    assert!(
        vus.contains(&(sans_code[1], "UNCODED_LINE_ON_VAT_ACCOUNT")),
        "{b}"
    );
}

/// Juridiction (C-3-7) : une vente et un achat `DE` sur les comptes étrangers ne
/// changent rien (JSON comparé) ; l'écriture mixte (note internationale § 7) ne
/// fait aucun écart.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_codes_etrangers_et_l_ecriture_mixte(pool: MySqlPool) {
    let c = setup(&pool).await;
    annee_2026(&c, d(2026, 1, 1)).await;
    let cid = c.seeded.company_id;
    let x = code_de_vente(&c).await;
    saisir(&c, vente_au_journal(&c, "2026-05-02", x, "Ventes")).await;
    let sans = concordance(&c, 2026, 2).await;
    assert_eq!(statut(&sans), "balanced", "{sans}");

    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Normal DE', 19.00, '2020-01-01')",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let vente_de = code(&pool, cid, ("VDE", "DE"), "sale", None, Some("normal")).await;
    let achat_de = code(&pool, cid, ("ADE", "DE"), "purchase", None, Some("normal")).await;
    let due_de = compte(&pool, cid, "2210", "Liability", "ForeignVatPayable").await;
    let rec_de = compte(&pool, cid, "1175", "Asset", "ForeignVatRecoverable").await;
    let a = &c.seeded.accounts;
    saisir(
        &c,
        json!({ "entryDate": "2026-05-04", "journal": "OD", "description": "vente DE",
            "lines": [
                { "accountId": a["1100"], "debit": "119.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00", "vat": vat(vente_de, "base", 1) },
                { "accountId": due_de, "debit": "0", "credit": "19.00", "vat": vat(vente_de, "tax", 1) } ] }),
    )
    .await;
    saisir(
        &c,
        json!({ "entryDate": "2026-05-05", "journal": "Achats", "description": "achat DE",
            "lines": [
                { "accountId": a["4000"], "debit": "100.00", "credit": "0", "vat": vat(achat_de, "base", 1) },
                { "accountId": rec_de, "debit": "19.00", "credit": "0", "vat": vat(achat_de, "tax", 1) },
                { "accountId": a["2000"], "debit": "0", "credit": "119.00" } ] }),
    )
    .await;
    assert_eq!(
        concordance(&c, 2026, 2).await,
        sans,
        "les lignes DE ont changé la concordance"
    );

    let export = code(
        &pool,
        cid,
        ("EXP", "CH"),
        "sale",
        Some(CHIFFRE_EXONEREES as i16),
        None,
    )
    .await;
    saisir(
        &c,
        json!({ "entryDate": "2026-05-06", "journal": "Ventes", "description": "exportation",
            "lines": [
                { "accountId": a["1100"], "debit": "119.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00", "vat": vat(export, "base", 1) },
                { "accountId": due_de, "debit": "0", "credit": "19.00",
                  "vat": { "codeId": vente_de, "role": "tax", "group": 2, "baseAmount": "100.00" } } ] }),
    )
    .await;
    let mixte = concordance(&c, 2026, 2).await;
    assert_eq!(statut(&mixte), "balanced", "{mixte}");
    assert_eq!(mixte["ledger"], sans["ledger"]);
}

/// #1605 : une écriture codée du journal Banque ne fait aucun écart.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ecriture_codee_du_journal_banque(pool: MySqlPool) {
    let c = setup(&pool).await;
    annee_2026(&c, d(2026, 1, 1)).await;
    let x = code_de_vente(&c).await;
    saisir(&c, vente_au_journal(&c, "2026-05-08", x, "Banque")).await;
    let b = concordance(&c, 2026, 2).await;
    assert_eq!(statut(&b), "balanced", "{b}");
    assert_eq!(dec_de(&b["ledger"]["taxDue"]), dec!(81));
}

/// Base × taux et part déductible : un achat à 50 % non scindé →
/// `TAX_AMOUNT_DEVIATION` d'`expected` la part déductible (AC-7 de 83-4a) ; le
/// même achat scindé → aucun écart ; la part du code portée à 80 % après coup
/// (`PUT /vat-codes/{id}`) → la scission juste d'hier s'écarte, sans qu'aucun
/// chiffre du formulaire ne bouge (Q-3-2, limite fixée par ce test).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_part_deductible_du_jour(pool: MySqlPool) {
    let c = setup(&pool).await;
    annee_2026(&c, d(2026, 1, 1)).await;
    let a = &c.seeded.accounts;
    let corps = |deductible: &str, version: Option<i64>| {
        let mut b = json!({ "code": "ACH50", "label": "Achat partiellement déductible",
            "kind": "purchase", "formBox": CHIFFRE_PREALABLE_CHARGES, "rateCategory": "normal",
            "methods": ["effective"], "deductiblePct": deductible });
        if let Some(v) = version {
            b["version"] = json!(v);
            b["active"] = json!(true);
        }
        b
    };
    let (s, achat) = envoyer(&c, Method::POST, "/api/v1/vat-codes", corps("50", None)).await;
    assert_eq!(s, 201, "{achat}");
    let x = achat["id"].as_i64().unwrap();

    // Non scindé, au T1 : la TVA entière sur l'impôt préalable.
    let non_scinde = saisir(
        &c,
        json!({ "entryDate": "2026-02-10", "journal": "Achats", "description": "achat non scindé",
            "lines": [
                { "accountId": a["4000"], "debit": "1000.00", "credit": "0", "vat": vat(x, "base", 1) },
                { "accountId": c.impot_prealable, "debit": "81.00", "credit": "0", "vat": vat(x, "tax", 1) },
                { "accountId": a["2000"], "debit": "0", "credit": "1081.00" } ] }),
    )
    .await;
    let t1 = concordance(&c, 2026, 1).await;
    let ligne = ligne_sur(&c, non_scinde, c.impot_prealable).await;
    assert_eq!(
        ecarts(&t1),
        [(ligne, genre(GenreEcartConcordance::EcartBaseFoisTaux))],
        "{t1}"
    );
    assert_eq!(dec_de(&t1["discrepancies"][0]["expected"]), dec!(40.50));
    assert_eq!(dec_de(&t1["discrepancies"][0]["found"]), dec!(81));
    assert_eq!(statut(&t1), "amount_deviations_only");

    // Scindé, au T2 : part déductible codée, part non déductible sans code.
    saisir(
        &c,
        json!({ "entryDate": "2026-05-10", "journal": "Achats", "description": "achat scindé",
            "lines": [
                { "accountId": a["4000"], "debit": "1000.00", "credit": "0", "vat": vat(x, "base", 1) },
                { "accountId": c.impot_prealable, "debit": "40.50", "credit": "0", "vat": vat(x, "tax", 1) },
                { "accountId": a["4000"], "debit": "40.50", "credit": "0" },
                { "accountId": a["2000"], "debit": "0", "credit": "1081.00" } ] }),
    )
    .await;
    let t2 = concordance(&c, 2026, 2).await;
    assert_eq!(statut(&t2), "balanced", "{t2}");
    let (_, f_avant) = get(&c, "/api/v1/vat-periods/2026/2/form").await;

    let version = achat["version"].as_i64().unwrap();
    let (s, b) = envoyer(
        &c,
        Method::PUT,
        &format!("/api/v1/vat-codes/{x}"),
        corps("80", Some(version)),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let t2 = concordance(&c, 2026, 2).await;
    assert_eq!(statut(&t2), "amount_deviations_only", "{t2}");
    assert_eq!(
        t2["discrepancies"][0]["kind"],
        genre(GenreEcartConcordance::EcartBaseFoisTaux)
    );
    let (_, f_apres) = get(&c, "/api/v1/vat-periods/2026/2/form").await;
    assert_eq!(
        f_apres["figures"], f_avant["figures"],
        "aucun chiffre ne bouge"
    );
}

// ---------------------------------------------------------------------------
// AC-7 — comptes désignés
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_comptes_designes(pool: MySqlPool) {
    let c = setup(&pool).await;
    annee_2026(&c, d(2026, 1, 1)).await;
    // La fixture désigne 2000 et 1000 (sans rôle) pour la TVA due et l'impôt
    // préalable.
    let b = concordance(&c, 2026, 2).await;
    assert_eq!(
        b["designatedAccountMismatches"],
        json!([
            { "side": "taxDue", "designatedAccountId": c.seeded.accounts["2000"],
              "roleAccountId": c.tva_due },
            { "side": "inputTax", "designatedAccountId": c.seeded.accounts["1000"],
              "roleAccountId": c.impot_prealable },
        ])
    );
    designer_tva_due(&c, c.tva_due).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(c.impot_prealable)
    .bind(c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let b = concordance(&c, 2026, 2).await;
    assert_eq!(b["designatedAccountMismatches"], json!([]));
    assert_eq!(b["period"]["calendarFrom"], "2026-04-01");
    assert_eq!(b["status"], StatutConcordance::Equilibree.as_str());
}

// ---------------------------------------------------------------------------
// AC-10 — refus hérités, trace, rôles
// ---------------------------------------------------------------------------

/// Chaque refus du formulaire, et la concordance rend le même corps, sans trace.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_herites_du_formulaire(pool: MySqlPool) {
    let c = setup(&pool).await;
    inscrire(
        &pool,
        c.seeded.company_id,
        d(2020, 1, 1),
        &[
            (
                2019,
                VatMethod::Effective,
                VatPeriodicity::Quarterly,
                VatConsideration::Agreed,
            ),
            effective_trimestrielle(2025),
            (
                2026,
                VatMethod::NetTaxRate,
                VatPeriodicity::HalfYearly,
                VatConsideration::Agreed,
            ),
            (
                2027,
                VatMethod::FlatRate,
                VatPeriodicity::HalfYearly,
                VatConsideration::Agreed,
            ),
            (
                2028,
                VatMethod::Effective,
                VatPeriodicity::Quarterly,
                VatConsideration::Received,
            ),
        ],
    )
    .await;
    let avant = nombre_de_traces(&pool).await;
    for (periode, statut_attendu, raison) in [
        ("abc/1", 400, None),
        ("2025/9", 404, None),
        ("2017/1", 409, Some("year_not_set")),
        ("2019/1", 409, Some("not_registered")),
        // Story 86-5a1 (AC-26) : l'année TDFN (2026/1) est servie, ci-dessous.
        ("2027/2", 409, Some("method_not_served")),
    ] {
        let (s_form, b_form) = get(&c, &format!("/api/v1/vat-periods/{periode}/form")).await;
        let (s, b) = get(&c, &format!("/api/v1/vat-periods/{periode}/concordance")).await;
        assert_eq!(s, statut_attendu, "{periode} : {b}");
        assert_eq!((s, &b), (s_form, &b_form), "{periode} : même refus");
        if let Some(r) = raison {
            assert_eq!(code_erreur(&b), "VAT_FORM_UNAVAILABLE", "{periode}");
            assert_eq!(b["error"]["details"]["reason"], r, "{periode}");
        }
    }
    assert_eq!(
        nombre_de_traces(&pool).await,
        avant,
        "aucune trace attendue"
    );
    // Story 87-3a (AC-19) — l'année en reçu, méthode effective : servie, comme
    // le formulaire.
    let (s, b) = get(&c, "/api/v1/vat-periods/2028/1/concordance").await;
    assert_eq!(s, 200, "{b}");
    // Story 86-5a1 (AC-26, AC-17) : une année TDFN est servie — le formulaire et
    // la concordance (`200`), chacun avec sa trace, d'où sa place après le
    // décompte des traces.
    let (s, b) = get(&c, "/api/v1/vat-periods/2026/1/form").await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = get(&c, "/api/v1/vat-periods/2026/1/concordance").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["method"], "net_tax_rate", "{b}");
}

/// Trace `report.generated` (session, clé d'API), rôle Consultation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_consultation_trace_report_generated(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    annee_2026(&c, d(2026, 1, 1)).await;
    let attendu = json!({ "report_type": "vat-concordance", "year": 2026, "period": 2,
        "period_start": "2026-04-01", "period_end": "2026-06-30" });

    let avant = nombre_de_traces(&pool).await;
    concordance(&c, 2026, 2).await;
    assert_eq!(nombre_de_traces(&pool).await, avant + 1);
    let (action, actor, cle, details) = derniere_trace(&pool).await;
    assert_eq!(
        (action.as_str(), actor.as_str(), cle),
        ("report.generated", "user", None)
    );
    assert_eq!(details, attendu);

    let (cle_id, jeton) =
        common::create_key_via_http(&c.client, &c.base_url, &c.admin, "lecture", "read").await;
    let (s, b) = get_avec(
        &c,
        &c.base_url,
        &jeton,
        "/api/v1/vat-periods/2026/2/concordance",
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (action, actor, cle, details) = derniere_trace(&pool).await;
    assert_eq!(
        (action.as_str(), actor.as_str(), cle),
        ("report.generated", "api_key", Some(cle_id))
    );
    assert_eq!(details, attendu);

    let consult = users::create(
        &pool,
        NewUser {
            username: "consultation".into(),
            password_hash: kesh_api::auth::password::hash_password("password123").unwrap(),
            role: Role::Consultation,
            active: true,
            company_id: cid,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let jwt = forge_jwt(consult, "Consultation", cid);
    let (s, b) = get_avec(
        &c,
        &c.base_url,
        &jwt,
        "/api/v1/vat-periods/2026/2/concordance",
    )
    .await;
    assert_eq!(s, 200, "{b}");
}

// ---------------------------------------------------------------------------
// Gardes de source (AC-10, AC-12)
// ---------------------------------------------------------------------------

/// Les fichiers de production de la concordance, assainis.
fn sources_de_la_concordance() -> Vec<(&'static str, String)> {
    [
        "kesh-core/src/accounting/vat_concordance.rs",
        "kesh-db/src/repositories/vat_concordance.rs",
        "kesh-api/src/services/concordance_tva.rs",
        // Story 87-3a (revue P2, L-3) — le bloc des comptes différés : son calcul
        // pur et sa lecture (D-7 : la lecture vit dans le dépôt de la transition).
        "kesh-core/src/accounting/vat_concordance_differes.rs",
        "kesh-db/src/repositories/vat_mode_transitions.rs",
    ]
    .into_iter()
    .map(|f| {
        let brut = std::fs::read_to_string(racine_crates().join(f)).expect(f);
        (f, source_assainie(&brut))
    })
    .collect()
}

/// Les noms de tables de document, et la clé qui y mène.
const DOCUMENTS: [&str; 6] = [
    "invoices",
    "credit_notes",
    "supplier_invoices",
    "invoice_settlements",
    "vat_return_documents",
    "journal_entry_id",
];

/// Les noms de document que nomme un code assaini.
fn documents_nommes(code: &str) -> Vec<&'static str> {
    DOCUMENTS.into_iter().filter(|d| code.contains(d)).collect()
}

/// Story tva4b-2 : la lecture des écritures de décompte joint l'historique des
/// annulations, dont une colonne s'appelle `journal_entry_id` — la clé de
/// l'écriture annulée, non celle d'un document. Ses branches (la constante
/// `BRANCHES_DES_ECRITURES_DE_DECOMPTE`) sont retirées du code examiné, et
/// elles-mêmes ne nomment que cette clé, aucune table de document.
fn sans_les_branches_des_ecritures_de_decompte(code: &str) -> String {
    let Some(debut) = code.find("const BRANCHES_DES_ECRITURES_DE_DECOMPTE") else {
        return code.to_string();
    };
    let fin = debut
        + code[debut..]
            .find("];")
            .expect("fin de BRANCHES_DES_ECRITURES_DE_DECOMPTE");
    let branches = &code[debut..fin];
    assert_eq!(
        documents_nommes(branches),
        ["journal_entry_id"],
        "{branches}"
    );
    assert!(branches.contains("vat_return_settlement_cancellations"));
    format!("{}{}", &code[..debut], &code[fin..])
}

/// Story 87-3a (D-7) — le seul fichier examiné qui lit les pièces.
const EXCEPTION_DES_DIFFERES: &str = "kesh-db/src/repositories/vat_mode_transitions.rs";

#[test]
fn aucune_jointure_a_un_document() {
    for (f, code) in sources_de_la_concordance()
        .into_iter()
        .filter(|(f, _)| !f.starts_with("kesh-core"))
        // Exception déclarée (Story 87-3a, D-7) : le dépôt de la transition et de
        // l'entrée du bloc des comptes différés lit les pièces par spécification
        // (propriété des écritures, état à `asOf`) ; la comparaison formulaire /
        // grand livre (`lignes_de_concordance`) n'y passe pas, ce que la garde
        // vérifie ci-dessous.
        .filter(|(f, _)| *f != EXCEPTION_DES_DIFFERES)
    {
        let code = sans_les_branches_des_ecritures_de_decompte(&code);
        assert!(
            documents_nommes(&code).is_empty(),
            "{f} nomme {:?}",
            documents_nommes(&code)
        );
    }
    let (_, differes) = sources_de_la_concordance()
        .into_iter()
        .find(|(f, _)| *f == EXCEPTION_DES_DIFFERES)
        .expect("le dépôt du bloc des différés est examiné");
    assert!(
        !differes.contains("lignes_de_concordance"),
        "{EXCEPTION_DES_DIFFERES} ne lit pas le grand livre de la comparaison"
    );
    // Témoin : un texte fautif rougit ; un commentaire ne rougit pas.
    let fautif = "let q = \"SELECT 1 FROM invoices i\";\n// aucune jointure à credit_notes";
    assert_eq!(documents_nommes(&source_assainie(fautif)), ["invoices"]);
}

#[test]
fn aucun_nom_de_code_du_jeu_suisse() {
    for (f, code) in sources_de_la_concordance() {
        for nom in ["\"TVA\"", "\"IPM\"", "\"DIMCP\""] {
            assert!(!code.contains(nom), "{f} écrit {nom}");
        }
    }
}

/// Le corps d'une fonction `pub async fn nom(` dans un code assaini, jusqu'à la
/// fonction publique suivante.
fn corps(code: &str, nom: &str) -> String {
    let debut = code
        .find(&format!("pub async fn {nom}("))
        .unwrap_or_else(|| panic!("{nom} introuvable"));
    let fin = code[debut + 1..]
        .find("\npub async fn ")
        .map_or(code.len(), |i| debut + 1 + i);
    code[debut..fin]
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

#[test]
fn un_seul_instantane_de_lecture() {
    let service = source_assainie(
        &std::fs::read_to_string(racine_crates().join("kesh-api/src/services/concordance_tva.rs"))
            .unwrap(),
    );
    let c = corps(&service, "concordance_tva");
    assert_eq!(c.matches("ReadSnapshot::begin(").count(), 1, "{c}");
    assert_eq!(c.matches("pool().begin()").count(), 0, "{c}");
    assert_eq!(c.matches("acquire()").count(), 0, "{c}");
    assert_eq!(
        c.matches("lecture.pool()").count(),
        1,
        "la seule lecture du pool est l'ouverture de l'instantané"
    );
    let formulaire = source_assainie(
        &std::fs::read_to_string(racine_crates().join("kesh-api/src/services/formulaire_tva.rs"))
            .unwrap(),
    );
    let sur = corps(&formulaire, "formulaire_tva_et_entree_sur");
    assert!(
        !sur.contains("pool()") && !sur.contains("acquire()"),
        "formulaire_tva_et_entree_sur ne lit que par la connexion reçue"
    );
}

// ---------------------------------------------------------------------------
// Story tva4b-2 — l'écriture de décompte dans la concordance (test 20)
// ---------------------------------------------------------------------------

mod decompte {
    //! Données écrites par l'application : dépôt (84-3a), comptabilisation et
    //! annulation (tva4b-1). Montage : `common::decompte_tva`.
    use super::*;
    use common::decompte_tva::{
        INSTANT, Montage, annuler, comptabiliser, deposer_initial, monter_sur, reference_initiale,
        vente_et_achat,
    };

    async fn monter(pool: &MySqlPool) -> Montage {
        monter_sur(pool, setup_a(pool, Some(instant(INSTANT))).await).await
    }

    /// Les écritures exclues : `(écriture, état)`.
    fn exclues(b: &Value) -> Vec<(i64, String)> {
        b["settlementEntries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                (
                    s["entryId"].as_i64().unwrap(),
                    s["state"].as_str().unwrap().to_string(),
                )
            })
            .collect()
    }

    /// Le grand livre et les écarts, ce que la comptabilisation ne doit pas
    /// changer.
    fn compare(b: &Value) -> (Value, Value, Value) {
        (
            b["ledger"].clone(),
            b["discrepancies"].clone(),
            b["status"].clone(),
        )
    }

    /// AC-2, M1, M10 — la comptabilisation, son annulation et la
    /// comptabilisation refaite ne changent rien à la concordance de la période ;
    /// chaque écriture exclue est nommée.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn la_comptabilisation_ne_change_pas_la_concordance_de_sa_periode(pool: MySqlPool) {
        let m = monter(&pool).await;
        vente_et_achat(&m, ("2025-02-03", "2025-02-05")).await;
        let avant = concordance(&m.c, 2025, 1).await;
        assert_eq!(avant["status"], "balanced", "{avant}");
        assert_eq!(avant["settlementEntries"], json!([]));

        let id = deposer_initial(&m.c, 1).await;
        let e = comptabiliser(&m.c, id, "2025-03-31").await;
        let apres = concordance(&m.c, 2025, 1).await;
        assert_eq!(compare(&apres), compare(&avant), "{apres}");
        assert_eq!(exclues(&apres), [(e, "live".to_string())]);
        let s = &apres["settlementEntries"][0];
        assert_eq!(dec_de(&s["effectTaxDue"]), dec!(-81));
        assert_eq!(dec_de(&s["effectInputTax"]), dec!(-16.2));
        assert_eq!(s["entryDate"], "2025-03-31");
        assert_eq!(s["settledVatReturn"], reference_initiale(id, 1));
        // Les comptes lus ne nomment pas le compte de décompte.
        assert!(
            apres["ledger"]["accounts"]
                .as_array()
                .unwrap()
                .iter()
                .all(|a| a["accountId"] != m.decompte)
        );

        // L'annulation, puis la comptabilisation refaite.
        let inverse = annuler(&m.c, id).await;
        let annulee = concordance(&m.c, 2025, 1).await;
        assert_eq!(compare(&annulee), compare(&avant), "{annulee}");
        assert_eq!(
            exclues(&annulee),
            [
                (e, "cancelled".to_string()),
                (inverse, "reversal".to_string())
            ]
        );
        let (a, r) = (
            &annulee["settlementEntries"][0],
            &annulee["settlementEntries"][1],
        );
        assert_eq!(dec_de(&a["effectTaxDue"]), -dec_de(&r["effectTaxDue"]));
        assert_eq!(dec_de(&a["effectInputTax"]), -dec_de(&r["effectInputTax"]));
        let neuve = comptabiliser(&m.c, id, "2025-03-31").await;
        let refaite = concordance(&m.c, 2025, 1).await;
        assert_eq!(compare(&refaite), compare(&avant), "{refaite}");
        assert_eq!(
            exclues(&refaite),
            [
                (e, "cancelled".to_string()),
                (inverse, "reversal".to_string()),
                (neuve, "live".to_string())
            ]
        );
    }

    /// AC-3 (a), M2 — une écriture datée de la période suivante y est un écart,
    /// avec son décompte ; la période de son décompte ne la lit pas.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn ecriture_de_decompte_datee_de_la_periode_suivante(pool: MySqlPool) {
        let m = monter(&pool).await;
        vente_et_achat(&m, ("2025-02-03", "2025-02-05")).await;
        let id = deposer_initial(&m.c, 1).await;
        let e = comptabiliser(&m.c, id, "2025-04-15").await;
        let t1 = concordance(&m.c, 2025, 1).await;
        assert_eq!(t1["status"], "balanced", "{t1}");
        assert_eq!(t1["settlementEntries"], json!([]));
        let t2 = concordance(&m.c, 2025, 2).await;
        assert_eq!(t2["status"], "discrepancies", "{t2}");
        assert_eq!(t2["settlementEntries"], json!([]));
        let ecarts = t2["discrepancies"].as_array().unwrap();
        assert_eq!(ecarts.len(), 2, "{t2}");
        for x in ecarts {
            assert_eq!(
                x["kind"],
                genre(GenreEcartConcordance::EcritureDeDecompteHorsPeriode)
            );
            assert_eq!(x["entryId"], e);
            assert_eq!(x["settledVatReturn"], reference_initiale(id, 1));
        }
        assert_eq!(dec_de(&t2["difference"]["taxDue"]), dec!(-81));
        assert_eq!(dec_de(&t2["difference"]["inputTax"]), dec!(-16.2));
    }

    /// AC-3 (d), M2 bis, M10 — l'écriture datée hors de sa période, annulée :
    /// elle et son inverse sont exclues, sans écart.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn annulation_d_une_ecriture_hors_place_sans_ecart(pool: MySqlPool) {
        let m = monter(&pool).await;
        vente_et_achat(&m, ("2025-02-03", "2025-02-05")).await;
        let id = deposer_initial(&m.c, 1).await;
        let e = comptabiliser(&m.c, id, "2025-04-15").await;
        let inverse = annuler(&m.c, id).await;
        let t2 = concordance(&m.c, 2025, 2).await;
        assert_eq!(t2["status"], "balanced", "{t2}");
        assert_eq!(t2["discrepancies"], json!([]));
        assert_eq!(
            exclues(&t2),
            [
                (e, "cancelled".to_string()),
                (inverse, "reversal".to_string())
            ]
        );
    }

    /// AC-4 — la concordance annuelle ne change pas avec la comptabilisation.
    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn concordance_annuelle_inchangee(pool: MySqlPool) {
        let m = monter(&pool).await;
        vente_et_achat(&m, ("2025-02-03", "2025-02-05")).await;
        let id = deposer_initial(&m.c, 1).await;
        let chemin = "/api/v1/vat-returns/annual-reconciliation?year=2025";
        let (s, avant) = get(&m.c, chemin).await;
        assert_eq!(s, 200, "{avant}");
        comptabiliser(&m.c, id, "2025-03-31").await;
        let (s, apres) = get(&m.c, chemin).await;
        assert_eq!(s, 200, "{apres}");
        assert_eq!(apres, avant);
    }
}
