//! Story 87-3a — la **transition convenu ↔ reçu** (art. 106 OTVA) par HTTP
//! (`GET|POST /api/v1/vat-transitions/{year}`), la suite d'une pièce
//! transitionnée (AC-9 à AC-11), la concordance des comptes différés (AC-13) et
//! le reçu servi au formulaire (AC-19, AC-20).
//!
//! Montage : inscrite dès 2024 ; 2026 en convenu, 2027 en reçu, 2028 en convenu
//! (la transition de 2027 est convenu → reçu, celle de 2028 reçu → convenu) ;
//! TVA due `2200` et impôt préalable `1170` désignés, comptes différés `2201`
//! (`VatPayableDeferred`) et `1171` (`VatRecoverableDeferred`). L'horloge est
//! réglable (2028-06-30 par défaut). Codes créés par genre, chiffre et catégorie
//! (jamais par un nom du jeu suisse). Fixtures fictives. Pré-requis : MariaDB
//! démarré.
#![allow(clippy::too_many_arguments)]

mod common;

use std::sync::Arc;

use common::horloge::HorlogeReglable;
use common::tva::*;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_db::repositories::vat_transfert::{PieceRef, RestesDifferes, restes_de_la_piece_in_tx};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

struct M {
    c: Ctx,
    horloge: HorlogeReglable,
    normal: i64,
    export: i64,
    achat: i64,
    client: i64,
    fournisseur: i64,
    charge: i64,
    dif: i64,
    dif_achat: i64,
    escompte: i64,
}

const Z: Decimal = Decimal::ZERO;

async fn monter(pool: &MySqlPool) -> M {
    monter_avec(pool, true).await
}

/// Le montage ; sans `differes`, aucun compte différé n'est créé.
async fn monter_avec(pool: &MySqlPool, differes: bool) -> M {
    let horloge = HorlogeReglable::arretee_sur(instant("2028-06-30T10:00:00Z"));
    let c = setup_avec_horloge(pool, Arc::new(horloge.clone())).await;
    let cid = c.seeded.company_id;
    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, cid)
        .await
        .unwrap();
    kesh_db::test_fixtures::designate_rounding_account(pool, cid)
        .await
        .unwrap();
    inscrire(
        pool,
        cid,
        d(2024, 1, 1),
        &[
            effective_trimestrielle(2026),
            (
                2027,
                VatMethod::Effective,
                VatPeriodicity::Quarterly,
                VatConsideration::Received,
            ),
            effective_trimestrielle(2028),
        ],
    )
    .await;
    sqlx::query(
        "UPDATE vat_years SET received_authorized_on = '2026-11-01' \
         WHERE company_id = ? AND year = 2027",
    )
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    let normal = code(pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await;
    let export = code(pool, cid, ("EX", "CH"), "sale", Some(220), None).await;
    let achat = code(
        pool,
        cid,
        ("AN", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let contact = |nom: &'static str, client: bool| async move {
        sqlx::query_scalar::<_, i64>(
            "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
             VALUES (?, 'Entreprise', ?, ?, ?) RETURNING id",
        )
        .bind(cid)
        .bind(nom)
        .bind(client)
        .bind(!client)
        .fetch_one(pool)
        .await
        .unwrap()
    };
    let client = contact("Client fictif SA", true).await;
    let fournisseur = contact("Fournisseur fictif SA", false).await;
    let (dif, dif_achat) = if differes {
        (
            compte(pool, cid, "2201", "Liability", "VatPayableDeferred").await,
            compte(pool, cid, "1171", "Asset", "VatRecoverableDeferred").await,
        )
    } else {
        (0, 0)
    };
    let escompte: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '4900', 'Escomptes fictifs', 'Expense') RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_vat_recoverable_account_id = ?, default_payable_account_id = ?, \
         default_discount_account_id = ?, default_bad_debt_account_id = ? WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(c.impot_prealable)
    .bind(c.seeded.accounts["2000"])
    .bind(escompte)
    .bind(escompte)
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    let charge = c.seeded.accounts["4000"];
    M {
        c,
        horloge,
        normal,
        export,
        achat,
        client,
        fournisseur,
        charge,
        dif,
        dif_achat,
        escompte,
    }
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

fn ligne(code: i64, prix: &str, taux: &str) -> Value {
    json!({ "description": "Prestation fictive", "quantity": "1", "unitPrice": prix,
        "vatRate": taux, "vatCodeId": code })
}

/// Une facture client créée et validée ; rend son identifiant.
async fn facture(m: &M, date: &str, lignes: Vec<Value>) -> i64 {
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
    id
}

/// La facture 1 081 (base 1 000, TVA 81 à 8,1 %).
async fn facture_1081(m: &M, date: &str) -> i64 {
    facture(m, date, vec![ligne(m.normal, "1000", "8.1")]).await
}

async fn version(m: &M, id: i64) -> Value {
    let (_, g) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    g["version"].clone()
}

/// Un règlement par le compte interne `1000` qui doit réussir ; rend la réponse.
async fn regle(m: &M, id: i64, montant: &str, le: &str) -> Value {
    let v = version(m, id).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": montant, "settledOn": le, "version": v }),
    )
    .await;
    assert!(s == 200 || s == 201, "règlement : {r}");
    r
}

async fn solder(m: &M, id: i64, nature: &str, le: &str) -> (u16, Value) {
    let v = version(m, id).await;
    post(
        &m.c,
        &format!("/api/v1/invoices/{id}/write-off"),
        json!({ "nature": nature, "settledOn": le, "version": v }),
    )
    .await
}

/// Une facture fournisseur 1 081 (charge 1 000, impôt préalable 81) créée et
/// validée ; rend son identifiant.
async fn facture_fournisseur(m: &M, date: &str) -> i64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let (s, b) = post(
        &m.c,
        "/api/v1/supplier-invoices",
        json!({ "contactId": m.fournisseur, "supplierInvoiceNumber": format!("T{n}"),
            "invoiceDate": date, "dueDate": null,
            "lines": [{ "description": "Fourniture", "quantity": "1", "unitPrice": "1000",
                "vatRate": "8.1", "expenseAccountId": m.charge, "vatCodeId": m.achat }] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let (s, v) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id}/validate"),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{v}");
    id
}

async fn payer(m: &M, id: i64, le: &str) {
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id}/pay"),
        json!({ "settlementType": "internal_account",
            "accountId": m.c.seeded.accounts["1000"], "paymentDate": le }),
    )
    .await;
    assert_eq!(s, 200, "paiement : {b}");
}

async fn transition(m: &M, year: i32) -> Value {
    let (s, v) = get(&m.c, &format!("/api/v1/vat-transitions/{year}")).await;
    assert_eq!(s, 200, "{v}");
    v
}

async fn confirmer(m: &M, year: i32, empreinte: &Value) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/vat-transitions/{year}"),
        json!({ "proposalFingerprint": empreinte }),
    )
    .await
}

/// Lit puis confirme ; `201` exigé ; rend la vue.
async fn transitionner(m: &M, year: i32) -> Value {
    let v = transition(m, year).await;
    let (s, b) = confirmer(m, year, &v["proposal"]["fingerprint"]).await;
    assert_eq!(s, 201, "{b}");
    b
}

async fn restes(m: &M, piece: PieceRef) -> RestesDifferes {
    let mut tx = m.c.pool.begin().await.unwrap();
    let r = restes_de_la_piece_in_tx(&mut tx, m.c.seeded.company_id, piece)
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    r
}

/// L'impôt et la base restants du code `code`.
fn impose(r: &RestesDifferes, code: i64) -> (Decimal, Decimal) {
    r.cotes
        .values()
        .flat_map(|c| c.imposes.iter())
        .find(|i| i.code_id == code)
        .map(|i| (i.impot, i.base))
        .unwrap_or((Z, Z))
}

/// Le solde d'un compte (débit − crédit) sur tout le grand livre.
async fn solde(m: &M, compte: i64) -> Decimal {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit - credit), 0) FROM journal_entry_lines WHERE account_id = ?",
    )
    .bind(compte)
    .fetch_one(&m.c.pool)
    .await
    .unwrap()
}

/// Le total `taxDue` (ou `inputTax`) des formulaires des périodes données.
async fn total_au_formulaire(m: &M, champ: &str, periodes: &[(i32, u32)]) -> Decimal {
    let mut t = Z;
    for (y, p) in periodes {
        let (s, f) = get(&m.c, &format!("/api/v1/vat-periods/{y}/{p}/form")).await;
        assert_eq!(s, 200, "{y}/{p} : {f}");
        t += dec_de(&f["totals"][champ]);
    }
    t
}

const TOUTES: [(i32, u32); 12] = [
    (2026, 1),
    (2026, 2),
    (2026, 3),
    (2026, 4),
    (2027, 1),
    (2027, 2),
    (2027, 3),
    (2027, 4),
    (2028, 1),
    (2028, 2),
    (2028, 3),
    (2028, 4),
];

/// Le nombre d'écritures et de traces : ce qu'un refus n'écrit pas.
async fn empreinte_des_livres(m: &M) -> (i64, i64) {
    let e: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&m.c.pool)
        .await
        .unwrap();
    (e, nombre_de_traces(&m.c.pool).await)
}

/// Les lignes `(compte, débit, crédit, rôle)` d'une écriture.
async fn lignes(m: &M, entry_id: i64) -> Vec<(i64, Decimal, Decimal, Option<String>)> {
    sqlx::query_as(
        "SELECT account_id, debit, credit, vat_role FROM journal_entry_lines \
         WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(entry_id)
    .fetch_all(&m.c.pool)
    .await
    .unwrap()
}

fn ecriture_de(v: &Value) -> i64 {
    v["posted"]["entries"][0]["journalEntryId"]
        .as_i64()
        .unwrap()
}

async fn contre_passer(m: &M, entry_id: i64) {
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/journal-entries/{entry_id}/reverse"),
        Value::Null,
    )
    .await;
    assert_eq!(s, 201, "contre-passation : {b}");
}

// ---------------------------------------------------------------------------
// Convenu → reçu
// ---------------------------------------------------------------------------

/// Sans double imposition ni perte (AC-2, AC-6, AC-7, AC-9) : facture 1 081,
/// 400 encaissés en 2026, transition au 1.1.2027 sur le reste 681 (TVA retirée
/// 51,03, base 629,97, mutation M1), reste encaissé en 2027 (transfert 51,03) ;
/// formulaires : 2026 = 81, 2027 T1 = −51,03, T2 = +51,03 ; total 81 (M2).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_sans_double_imposition_ni_perte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    regle(&m, id, "400", "2026-05-10").await;
    let v = transition(&m, 2027).await;
    assert_eq!(v["direction"], "agreed_to_received", "{v}");
    assert_eq!(v["reason"], Value::Null);
    assert_eq!(v["entryDate"], "2027-01-01");
    assert_eq!(v["posted"], Value::Null);
    assert_eq!(v["blockers"], json!([]), "{v}");
    let p = &v["proposal"];
    assert_eq!(p["totals"]["taxDue"], "-51.03");
    assert_eq!(p["totals"]["inputTax"], "0.00");
    let piece = &p["pieces"][0];
    assert_eq!(piece["kind"], "invoice");
    assert_eq!(piece["id"], id);
    let l = piece["lines"].as_array().unwrap();
    assert_eq!(l.len(), 2, "{piece}");
    assert_eq!(l[0]["accountId"], m.dif);
    assert_eq!(dec_de(&l[0]["credit"]), dec!(51.03));
    assert_eq!(l[0]["vat"]["role"], "tax_deferred");
    assert_eq!(dec_de(&l[0]["vat"]["baseAmount"]), dec!(629.97));
    assert_eq!(l[1]["accountId"], m.c.tva_due);
    assert_eq!(l[1]["accountNumber"], "2200");
    assert_eq!(dec_de(&l[1]["debit"]), dec!(51.03));
    assert_eq!(l[1]["vat"]["role"], "tax");

    let (s, b) = confirmer(&m, 2027, &p["fingerprint"]).await;
    assert_eq!(s, 201, "{b}");
    assert_eq!(b["proposal"], Value::Null);
    let entries = b["posted"]["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["pieceKind"], "invoice");
    let e = ecriture_de(&b);
    let (date, description): (chrono::NaiveDate, String) =
        sqlx::query_as("SELECT entry_date, description FROM journal_entries WHERE id = ?")
            .bind(e)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(date, d(2027, 1, 1));
    assert!(
        description.starts_with("Transition TVA 2027 (art. 106 OTVA)"),
        "{description}"
    );
    // Audit : une entrée, l'écriture nommée, acteur utilisateur.
    let (action, actor_type, _, details) = derniere_trace(&pool).await;
    assert_eq!(action, "vat_transition.posted");
    assert_eq!(actor_type, "user");
    assert_eq!(details["entries"][0]["journalEntryId"], e);
    assert_eq!(details["direction"], "agreed_to_received");

    // La pièce a désormais un reste différé : celui de la transition.
    assert_eq!(
        impose(&restes(&m, PieceRef::Invoice(id)).await, m.normal),
        (dec!(51.03), dec!(629.97))
    );
    // Le reste encaissé en 2027 transfère la TVA (87-2a, par le grand livre).
    regle(&m, id, "681", "2027-05-10").await;
    assert!(restes(&m, PieceRef::Invoice(id)).await.est_nul());
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-81.00));
    // Les formulaires : 81 en 2026, −51,03 puis +51,03 en 2027.
    assert_eq!(
        total_au_formulaire(&m, "taxDue", &TOUTES[..4]).await,
        dec!(81)
    );
    assert_eq!(
        total_au_formulaire(&m, "taxDue", &[(2027, 1)]).await,
        dec!(-51.03)
    );
    assert_eq!(
        total_au_formulaire(&m, "taxDue", &[(2027, 2)]).await,
        dec!(51.03)
    );
    assert_eq!(total_au_formulaire(&m, "taxDue", &TOUTES).await, dec!(81));
    // La concordance de chaque période de 2027 : le bloc des différés, équilibré.
    for p in 1..=4 {
        let (s, c) = get(&m.c, &format!("/api/v1/vat-periods/2027/{p}/concordance")).await;
        assert_eq!(s, 200, "{c}");
        assert_eq!(
            c["deferredAccounts"]["status"], "balanced",
            "2027/{p} : {c}"
        );
    }
}

/// Story 87-3b (revue P1, M-1) — les numéros servis, sans changement de contrat :
/// la pièce d'une transition passée (`posted.entries[].pieceLabel`), l'écriture
/// d'un écart du bloc des différés (`entryNumber`, `fiscalYearName`), et la pièce
/// qu'un écart nomme (`pieces[].label`, la même lecture par lots ; une pièce
/// inconnue de la société reste sans libellé).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn numeros_des_pieces_et_des_ecritures(pool: MySqlPool) {
    use kesh_core::accounting::vat_concordance::{
        ConcordanceDifferes, EcartDiffere, GenreEcartDiffere, PieceNommee, StatutDifferes,
    };
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let v = transition(&m, 2027).await;
    let label = v["proposal"]["pieces"][0]["label"].clone();
    assert!(label.as_str().is_some_and(|l| !l.starts_with('#')), "{v}");
    let passee = transitionner(&m, 2027).await;
    assert_eq!(
        passee["posted"]["entries"][0]["pieceLabel"], label,
        "{passee}"
    );
    assert_eq!(
        transition(&m, 2027).await["posted"]["entries"][0]["pieceLabel"],
        label
    );

    // Une écriture saisie sur le compte différé : un écart sans pièce, numéroté.
    let (s, saisie) = post(
        &m.c,
        "/api/v1/journal-entries",
        json!({ "entryDate": "2027-01-20", "journal": "OD",
            "description": "Saisie sur le compte différé",
            "lines": [
                { "accountId": m.charge, "debit": "5.00", "credit": "0" },
                { "accountId": m.dif, "debit": "0", "credit": "5.00" } ] }),
    )
    .await;
    assert!(s == 200 || s == 201, "{saisie}");
    let (_, c) = get(&m.c, "/api/v1/vat-periods/2027/1/concordance").await;
    let ecarts = c["deferredAccounts"]["discrepancies"].as_array().unwrap();
    let e = ecarts
        .iter()
        .find(|e| e["entryId"] == saisie["id"])
        .unwrap_or_else(|| panic!("{c}"));
    assert_eq!(e["kind"], "unattributed_line", "{e}");
    assert_eq!(e["entryNumber"], saisie["entryNumber"], "{e}");
    assert!(
        e["fiscalYearName"].as_str().is_some_and(|n| !n.is_empty()),
        "{e}"
    );

    // Les deux lectures par lots sont bornées par la société (revue P2, L-1) : les pièces et
    // l'écriture de la société A, lues pour une société B, restent sans numéro.
    let fournisseur = facture_fournisseur(&m, "2026-11-10").await;
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{fournisseur}")).await;
    let saisie_id = saisie["id"].as_i64().unwrap();
    assert!(fiche["internalNumber"].is_string(), "{fiche}");
    let bloc = || ConcordanceDifferes {
        as_of: chrono::NaiveDate::from_ymd_opt(2027, 3, 31).unwrap(),
        status: StatutDifferes::Discrepancies,
        accounts: vec![],
        discrepancies: vec![EcartDiffere {
            kind: GenreEcartDiffere::ClosedPieceRemaining,
            account_id: m.dif,
            amount: dec!(1),
            entry_id: Some(saisie_id),
            entry_number: None,
            fiscal_year_name: None,
            line_id: None,
            pieces: Some(vec![
                PieceNommee {
                    kind: "invoice",
                    id,
                    label: None,
                },
                PieceNommee {
                    kind: "supplierInvoice",
                    id: fournisseur,
                    label: None,
                },
            ]),
        }],
    };
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre fictive SA', 'Rue fictive 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut conn = m.c.pool.acquire().await.unwrap();
    let mut a = bloc();
    kesh_db::repositories::vat_mode_transitions::nommer_les_ecarts_in(
        &mut conn,
        m.c.seeded.company_id,
        &mut a,
    )
    .await
    .unwrap();
    let pieces = a.discrepancies[0].pieces.as_ref().unwrap();
    assert_eq!(pieces[0].label.as_deref(), label.as_str());
    assert_eq!(
        pieces[1].label.as_deref(),
        fiche["internalNumber"].as_str(),
        "{fiche}"
    );
    assert_eq!(
        a.discrepancies[0].entry_number,
        saisie["entryNumber"].as_i64()
    );
    assert!(a.discrepancies[0].fiscal_year_name.is_some());
    let mut b = bloc();
    kesh_db::repositories::vat_mode_transitions::nommer_les_ecarts_in(&mut conn, autre, &mut b)
        .await
        .unwrap();
    let pieces = b.discrepancies[0].pieces.as_ref().unwrap();
    assert_eq!(
        (pieces[0].label.clone(), pieces[1].label.clone()),
        (None, None)
    );
    assert_eq!(
        (
            b.discrepancies[0].entry_number,
            b.discrepancies[0].fiscal_year_name.clone()
        ),
        (None, None)
    );
}

/// Facture fournisseur ouverte, symétrique (AC-2) : l'impôt préalable déduit en
/// 2026 est repris au 1.1.2027 et porté au différé, puis déduit au paiement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_facture_fournisseur(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_fournisseur(&m, "2026-11-10").await;
    let v = transition(&m, 2027).await;
    assert_eq!(v["proposal"]["totals"]["inputTax"], "-81.00", "{v}");
    let l = v["proposal"]["pieces"][0]["lines"].as_array().unwrap();
    assert_eq!(l[0]["accountId"], m.dif_achat);
    assert_eq!(dec_de(&l[0]["debit"]), dec!(81.00));
    assert_eq!(l[1]["accountId"], m.c.impot_prealable);
    assert_eq!(dec_de(&l[1]["credit"]), dec!(81.00));
    transitionner(&m, 2027).await;
    payer(&m, id, "2027-04-15").await;
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    assert_eq!(solde(&m, m.c.impot_prealable).await, dec!(81.00));
    assert_eq!(
        total_au_formulaire(&m, "inputTax", &[(2027, 1)]).await,
        dec!(-81)
    );
    assert_eq!(
        total_au_formulaire(&m, "inputTax", &[(2027, 2)]).await,
        dec!(81)
    );
    // Concordance : facture payée en reçu → reste nul, équilibrée.
    let (_, c) = get(&m.c, "/api/v1/vat-periods/2027/2/concordance").await;
    assert_eq!(c["deferredAccounts"]["status"], "balanced", "{c}");
}

/// Perte en 2027 après convenu → reçu (`Eteinte`, 87-2a) : la TVA déclarée au
/// total est celle de la part encaissée (81 × 400 / 1 081 = 29,97).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_perte_eteinte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    regle(&m, id, "400", "2026-05-10").await;
    transitionner(&m, 2027).await;
    let (s, b) = solder(&m, id, "bad_debt", "2027-05-10").await;
    assert!(s == 200 || s == 201, "{b}");
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-29.97));
}

// ---------------------------------------------------------------------------
// Reçu → convenu
// ---------------------------------------------------------------------------

/// Reçu (2027) → convenu (2028) : facture différée de 1 081 réglée de 540,50 en
/// 2027 (transfert 40,50) ; transition (transfert du reste 40,50 au 1.1.2028) ;
/// règlement 2028 sans transfert ; total déclaré 81.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_sans_double_imposition_ni_perte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-03-10").await;
    regle(&m, id, "540.50", "2027-04-10").await;
    let v = transition(&m, 2028).await;
    assert_eq!(v["direction"], "received_to_agreed", "{v}");
    assert_eq!(v["proposal"]["totals"]["taxDue"], "40.50");
    transitionner(&m, 2028).await;
    assert!(restes(&m, PieceRef::Invoice(id)).await.est_nul());
    let r = regle(&m, id, "540.50", "2028-04-10").await;
    let e = r["journalEntryId"].as_i64().unwrap();
    assert_eq!(lignes(&m, e).await.len(), 2, "aucun transfert");
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-81.00));
    assert_eq!(total_au_formulaire(&m, "taxDue", &TOUTES).await, dec!(81));
}

/// AC-10 — escompte en 2028 d'une facture de 2027 transitionnée reçu → convenu :
/// débit sur le compte de la transition, rôle `tax` (M14), compté au 235 ;
/// même après changement de la désignation du compte de TVA due.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_escompte_sur_le_compte_de_la_transition(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-03-10").await;
    transitionner(&m, 2028).await;
    // La désignation change : c'est encore le compte de la transition qui est débité.
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '2205', 'TVA due fictive', 'Liability') RETURNING id",
    )
    .bind(m.c.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE company_invoice_settings SET default_vat_payable_account_id = ? WHERE company_id = ?")
        .bind(autre)
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    regle(&m, id, "1000", "2028-03-10").await;
    let (s, b) = solder(&m, id, "discount", "2028-03-20").await;
    assert!(s == 200 || s == 201, "{b}");
    let e = b["journalEntryId"].as_i64().unwrap();
    let l = lignes(&m, e).await;
    let tva: Vec<_> = l.iter().filter(|x| x.0 == m.c.tva_due).collect();
    assert_eq!(tva.len(), 1, "{l:?}");
    assert!(tva[0].1 > Z, "débit de la TVA due : {l:?}");
    assert_eq!(tva[0].3.as_deref(), Some("tax"), "rôle écrit `tax` : {l:?}");
    assert!(
        l.iter().any(|x| x.0 == m.escompte),
        "nature au débit : {l:?}"
    );
    assert!(l.iter().all(|x| x.0 != autre), "{l:?}");
    assert!(l.iter().all(|x| x.0 != m.dif), "{l:?}");
    // Revue P6 (L-12) — compté au 235 de la période de l'escompte : la base de la
    // part escomptée (81 TTC à 8,1 % : 74,93 HT, 6,07 de TVA).
    let (s, f) = get(&m.c, "/api/v1/vat-periods/2028/1/form").await;
    assert_eq!(s, 200, "{f}");
    let c235 = f["figures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["box"] == 235)
        .map(|x| dec_de(&x["amount"]))
        .unwrap_or(Z);
    assert_eq!(c235, dec!(74.93), "{f}");
    assert_eq!(tva[0].1, dec!(6.07), "{l:?}");
}

/// AC-10 — transition contre-passée puis reconfirmée, puis escompte : c'est la
/// nouvelle écriture qui est lue ; transition retouchée sans ligne `tax` du
/// code → `SALE_VAT_NOT_FOUND`, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_transition_reconfirmee_puis_retouchee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-03-10").await;
    let premiere = ecriture_de(&transitionner(&m, 2028).await);
    contre_passer(&m, premiere).await;
    // Contre-passée en entier : proposée de nouveau.
    let v = transition(&m, 2028).await;
    assert_eq!(v["posted"], Value::Null, "{v}");
    assert!(v["proposal"].is_object());
    let seconde = ecriture_de(&transitionner(&m, 2028).await);
    assert_ne!(premiere, seconde);
    regle(&m, id, "1000", "2028-03-10").await;
    // Retouche : la ligne `tax` de la transition perd son rôle.
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_role = NULL, vat_code_id = NULL, vat_group = NULL, \
         vat_base_amount = NULL WHERE entry_id = ? AND vat_role = 'tax'",
    )
    .bind(seconde)
    .execute(&pool)
    .await
    .unwrap();
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = solder(&m, id, "discount", "2028-03-20").await;
    assert_eq!((s, code_erreur(&b)), (409, "SALE_VAT_NOT_FOUND"), "{b}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
}

/// Une facture (`prix` HT à 8,1 %, TVA `tva`) aux lignes **sans code**, validée
/// sans codes, dont seule l'écriture de vente est codée ensuite par ses
/// attributs de ligne ; rend son identifiant.
async fn facture_codee_a_l_ecriture(m: &M, date: &str, prix: &str, tva: &str) -> i64 {
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": date, "lines": [{
            "description": "Prestation fictive", "quantity": "1", "unitPrice": prix,
            "vatRate": "8.1" }] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    valider_sans_codes(
        &m.c.pool,
        m.c.seeded.company_id,
        id,
        m.c.seeded.admin_user_id,
    )
    .await;
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    let vente = f["journalEntryId"].as_i64().unwrap();
    let (_, e) = get(&m.c, &format!("/api/v1/journal-entries/{vente}")).await;
    let ligne_de = |credit: &str, sur_la_tva: bool| {
        e["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| {
                (l["accountId"] == m.c.tva_due) == sur_la_tva
                    && dec_de(&l["credit"]) == credit.parse::<Decimal>().unwrap()
            })
            .unwrap_or_else(|| panic!("ligne au crédit {credit} absente : {e}"))["id"]
            .clone()
    };
    let (s, r) = envoyer(
        &m.c,
        reqwest::Method::PATCH,
        &format!("/api/v1/journal-entries/{vente}/line-attributes"),
        json!({ "version": e["version"], "lines": [
            { "lineId": ligne_de(prix, false), "vat": vat(m.normal, "base", 1) },
            { "lineId": ligne_de(tva, true), "vat": vat(m.normal, "tax", 1) } ] }),
    )
    .await;
    assert_eq!(s, 200, "recodage : {r}");
    id
}

/// Story 87-6a1 (AC-3, revue P1 M-1) — la part éteinte d'un code sans ligne de
/// facture codée prend le taux **tel qu'il était** à la date de la facture : le
/// taux de 8,1 % désactivé après la transition, l'escompte ventile 8,10 % et non
/// 0. Seconde facture, 0,70 HT et 0,06 de TVA : le taux lu (8,10), non celui
/// qu'on déduirait de la part (8,57).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn escompte_apres_la_desactivation_du_taux(pool: MySqlPool) {
    let m = monter(&pool).await;
    let grande = facture_codee_a_l_ecriture(&m, "2026-03-10", "1000.00", "81.00").await;
    let petite = facture_codee_a_l_ecriture(&m, "2026-03-11", "0.70", "0.06").await;
    let codees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM invoice_lines WHERE invoice_id IN (?, ?) AND vat_code_id IS NOT NULL",
    )
    .bind(grande)
    .bind(petite)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(codees, 0, "montage : lignes de facture sans code");
    transitionner(&m, 2027).await;
    assert_eq!(solde(&m, m.dif).await, dec!(-81.06));
    let n = sqlx::query("UPDATE vat_rates SET active = FALSE WHERE company_id = ? AND rate = 8.10")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap()
        .rows_affected();
    assert!(n >= 1, "montage : taux désactivé");
    for (id, base, tva) in [
        (grande, dec!(1000), dec!(81)),
        (petite, dec!(0.70), dec!(0.06)),
    ] {
        let (s, b) = solder(&m, id, "discount", "2027-03-20").await;
        assert_eq!(s, 200, "{b}");
        let (_, l) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
        let parts = l[0]["vatShares"].as_array().unwrap();
        assert_eq!(parts.len(), 1, "{l}");
        assert_eq!(
            (
                dec_de(&parts[0]["ratePercent"]),
                dec_de(&parts[0]["baseHt"]),
                dec_de(&parts[0]["vatAmount"]),
                parts[0]["vatCodeId"].as_i64(),
            ),
            (dec!(8.10), base, tva, Some(m.normal)),
            "{l}"
        );
    }
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// Pièce non codée (facture de 2027 en reçu écrite sans code) : `ignored`,
/// `not_coded` (M13).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_piece_non_codee_ignoree(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": "2027-03-10",
            "lines": [ligne(m.normal, "1000", "8.1")] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    valider_sans_codes(&pool, m.c.seeded.company_id, id, m.c.seeded.admin_user_id).await;
    let v = transition(&m, 2028).await;
    assert_eq!(v["proposal"]["pieces"], json!([]), "{v}");
    assert_eq!(v["proposal"]["ignored"][0]["id"], id);
    assert_eq!(v["proposal"]["ignored"][0]["reason"], "not_coded");
}

/// C-0-21 — une pièce de 2027 créditée avant la transition n'a plus de reste
/// différé et n'est pas proposée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn piece_creditee_avant_la_transition_sans_reste(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-03-10").await;
    let (s, b) = post(
        &m.c,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": "2027-05-10" }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert!(restes(&m, PieceRef::Invoice(id)).await.est_nul());
    let v = transition(&m, 2028).await;
    assert_eq!(v["proposal"]["pieces"], json!([]), "{v}");
    assert_eq!(solde(&m, m.dif).await, Z);
}

// ---------------------------------------------------------------------------
// La confirmation : une fois, empreinte, gels, dates
// ---------------------------------------------------------------------------

/// `POST` deux fois → `409 VAT_TRANSITION_ALREADY_POSTED` ; empreinte périmée
/// (un règlement entre `GET` et `POST`) → `409 VAT_TRANSITION_PROPOSAL_CHANGED` ;
/// la `GET` d'une transition passée sert `posted`, `proposal` nul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_seule_fois_et_empreinte_perimee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let v = transition(&m, 2027).await;
    regle(&m, id, "100", "2027-01-15").await;
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = confirmer(&m, 2027, &v["proposal"]["fingerprint"]).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_TRANSITION_PROPOSAL_CHANGED"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["year"], 2027);
    assert_eq!(empreinte_des_livres(&m).await, avant);
    let passee = transitionner(&m, 2027).await;
    let v = transition(&m, 2027).await;
    assert_eq!(v["proposal"], Value::Null);
    assert_eq!(v["posted"]["entries"], passee["posted"]["entries"]);
    let (s, b) = confirmer(&m, 2027, &json!("x")).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_TRANSITION_ALREADY_POSTED"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"]["entries"],
        passee["posted"]["entries"]
    );
    // Mode de 2027 changé de nouveau : `reason` dit pourquoi, `posted` reste servi.
    sqlx::query(
        "UPDATE vat_years SET consideration = 'agreed' WHERE company_id = ? AND year = 2027",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let v = transition(&m, 2027).await;
    assert_eq!(v["reason"], "same_consideration");
    assert_eq!(v["direction"], Value::Null);
    assert!(v["posted"].is_object(), "{v}");
    assert_eq!(v["proposal"], Value::Null);
}

/// Période T1 2027 déposée → `409 VAT_PERIOD_FILED`, rien d'écrit (atomicité) ;
/// la `GET` le dit (`period_filed`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn periode_deposee_rien_d_ecrit(pool: MySqlPool) {
    let m = monter(&pool).await;
    common::xml_tva::uid_valide(&pool, m.c.seeded.company_id).await;
    facture_1081(&m, "2026-03-10").await;
    facture_1081(&m, "2026-04-10").await;
    let (s, b) = post(
        &m.c,
        "/api/v1/vat-returns",
        json!({ "year": 2027, "period": 1 }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let rid = b["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{rid}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let v = transition(&m, 2027).await;
    assert!(
        v["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("period_filed")),
        "{v}"
    );
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = confirmer(&m, 2027, &v["proposal"]["fingerprint"]).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
}

/// Avant le 1.1.N (horloge au 15.12.N−1) : la `GET` rend la proposition et
/// `year_not_started`, la `POST` → `409 VAT_TRANSITION_NOT_YET_DUE` (M8) ;
/// après le 1.1.N : admis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn pas_de_confirmation_avant_le_premier_janvier(pool: MySqlPool) {
    let m = monter(&pool).await;
    facture_1081(&m, "2026-03-10").await;
    m.horloge.regler(instant("2026-12-15T10:00:00Z"));
    let v = transition(&m, 2027).await;
    assert!(v["proposal"].is_object());
    assert_eq!(v["blockers"][0], "year_not_started", "{v}");
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = confirmer(&m, 2027, &v["proposal"]["fingerprint"]).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_TRANSITION_NOT_YET_DUE"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["entryDate"], "2027-01-01");
    assert_eq!(empreinte_des_livres(&m).await, avant);
    m.horloge.regler(instant("2027-01-02T10:00:00Z"));
    transitionner(&m, 2027).await;
}

/// Méthode non servie, société non inscrite, exercice absent ; proposition vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_de_la_confirmation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    // Une année hors méthode effective : `method_not_served`, `POST` → 400.
    sqlx::query("UPDATE vat_years SET method = 'net_tax_rate', periodicity = 'half_yearly' WHERE company_id = ? AND year = 2027")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let v = transition(&m, 2027).await;
    assert_eq!(v["reason"], "method_not_served", "{v}");
    assert_eq!(v["proposal"], Value::Null);
    let (s, b) = confirmer(&m, 2027, &json!("x")).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_TRANSITION_NOT_APPLICABLE"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["reason"], "method_not_served");
    sqlx::query("UPDATE vat_years SET method = 'effective', periodicity = 'quarterly' WHERE company_id = ? AND year = 2027")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    // Proposition vide : `200`, rien d'écrit, aucun blocker d'exercice.
    sqlx::query("UPDATE fiscal_years SET end_date = '2026-12-31' WHERE company_id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let v = transition(&m, 2027).await;
    assert_eq!(v["blockers"], json!([]), "{v}");
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = confirmer(&m, 2027, &v["proposal"]["fingerprint"]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
    // Une pièce ouverte, aucun exercice au 1.1.2027 : blocker, `400 FISCAL_YEAR_INVALID`.
    facture_1081(&m, "2026-03-10").await;
    let v = transition(&m, 2027).await;
    assert!(
        v["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("fiscal_year_unavailable")),
        "{v}"
    );
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = confirmer(&m, 2027, &v["proposal"]["fingerprint"]).await;
    assert_eq!((s, code_erreur(&b)), (400, "FISCAL_YEAR_INVALID"), "{b}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
    // Société non inscrite au 1.1.2027 : blocker, `400 …NOT_APPLICABLE`.
    sqlx::query("UPDATE vat_registrations SET registered_to = '2026-12-31' WHERE company_id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let v = transition(&m, 2027).await;
    assert!(
        v["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("not_registered_at_date")),
        "{v}"
    );
    let (s, b) = confirmer(&m, 2027, &v["proposal"]["fingerprint"]).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_TRANSITION_NOT_APPLICABLE"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["reason"], "not_registered_at_date");
}

/// Compte différé de vente non désigné (convenu → reçu, une facture imposée) :
/// la `GET` rend `deferred_account_missing` et la proposition, ses lignes
/// `tax_deferred` sans compte ; la `POST` → `400 VAT_DEFERRED_ACCOUNT_MISSING`,
/// rien d'écrit ; compte rétabli → l'empreinte change (C-3a-16).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_differe_manquant(pool: MySqlPool) {
    let m = monter(&pool).await;
    facture_1081(&m, "2026-03-10").await;
    sqlx::query("UPDATE accounts SET role = NULL WHERE id = ?")
        .bind(m.dif)
        .execute(&pool)
        .await
        .unwrap();
    let v = transition(&m, 2027).await;
    assert_eq!(v["blockers"], json!(["deferred_account_missing"]), "{v}");
    let l = &v["proposal"]["pieces"][0]["lines"][0];
    assert_eq!(l["accountId"], Value::Null, "{l}");
    assert_eq!(l["accountNumber"], Value::Null);
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = confirmer(&m, 2027, &v["proposal"]["fingerprint"]).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_DEFERRED_ACCOUNT_MISSING"),
        "{b}"
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
    sqlx::query("UPDATE accounts SET role = 'VatPayableDeferred' WHERE id = ?")
        .bind(m.dif)
        .execute(&pool)
        .await
        .unwrap();
    let apres = transition(&m, 2027).await;
    assert_ne!(
        apres["proposal"]["fingerprint"],
        v["proposal"]["fingerprint"]
    );
    assert_eq!(apres["blockers"], json!([]));
}

/// Pièces aux seuls codes sans impôt, dans les deux sens, société sans compte
/// différé : aucun blocker de compte, lignes `base`/`base_deferred` seules (M12).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seuls_codes_sans_impot(pool: MySqlPool) {
    let m = monter_avec(&pool, false).await;
    let id = facture(&m, "2026-03-10", vec![ligne(m.export, "500", "0")]).await;
    let v = transition(&m, 2027).await;
    assert_eq!(v["blockers"], json!([]), "{v}");
    let l = v["proposal"]["pieces"][0]["lines"]
        .as_array()
        .unwrap()
        .clone();
    let roles: Vec<&str> = l
        .iter()
        .map(|x| x["vat"]["role"].as_str().unwrap())
        .collect();
    assert_eq!(roles, vec!["base_deferred", "base"], "{v}");
    transitionner(&m, 2027).await;
    regle(&m, id, "500", "2027-03-10").await;
    assert!(restes(&m, PieceRef::Invoice(id)).await.est_nul());
    // Reçu → convenu, même société : une facture de 2027 aux seuls codes sans impôt.
    facture(&m, "2027-04-10", vec![ligne(m.export, "300", "0")]).await;
    // Revue P2 (M-1) — la société n'a plus aucun compte de TVA désigné.
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = NULL, \
         default_vat_recoverable_account_id = NULL WHERE company_id = ?",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let v = transition(&m, 2028).await;
    assert_eq!(v["blockers"], json!([]), "{v}");
    let roles: Vec<&str> = v["proposal"]["pieces"][0]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["vat"]["role"].as_str().unwrap())
        .collect();
    assert_eq!(roles, vec!["base_deferred", "base"], "{v}");
    let e = ecriture_de(&transitionner(&m, 2028).await);
    let r: Vec<Option<String>> = lignes(&m, e).await.into_iter().map(|x| x.3).collect();
    assert_eq!(
        r,
        vec![Some("base_deferred".into()), Some("base".into())],
        "rôles écrits"
    );
}

/// Concurrence (M7) : une facture verrouillée par une autre transaction qui la
/// modifie ; la `POST` attend le verrou, relit et rend
/// `VAT_TRANSITION_PROPOSAL_CHANGED` — jamais une transition calculée sans le
/// changement. Deux `POST` simultanées : une seule écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concurrence(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let v = transition(&m, 2027).await;
    let empreinte = v["proposal"]["fingerprint"].clone();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM invoices WHERE id = ? FOR UPDATE")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    let url = format!("{}/api/v1/vat-transitions/2027", m.c.base_url);
    let client = m.c.client.clone();
    let jeton = m.c.admin.clone();
    let corps = json!({ "proposalFingerprint": empreinte });
    let attente = tokio::spawn(async move {
        let r = client
            .post(url)
            .bearer_auth(jeton)
            .json(&corps)
            .send()
            .await
            .unwrap();
        let s = r.status().as_u16();
        (s, r.json::<Value>().await.unwrap())
    });
    // La `POST` est vue en attente du verrou des factures (sonde, non un délai).
    attendre_requete_en_cours(
        &pool,
        "%FROM invoices WHERE company_id = ? AND status = 'validated'%",
    )
    .await;
    // Le changement concurrent : un arrondi figé posé sur la facture (son TTC,
    // donc son reste dû, change).
    sqlx::query("UPDATE invoices SET rounding_amount = rounding_amount + 0.05 WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let (s, b) = attente.await.unwrap();
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_TRANSITION_PROPOSAL_CHANGED"),
        "{b}"
    );
    // Deux confirmations simultanées : une seule écrit.
    let v = transition(&m, 2027).await;
    let f = v["proposal"]["fingerprint"].clone();
    let (a, b) = tokio::join!(confirmer(&m, 2027, &f), confirmer(&m, 2027, &f));
    let mut statuts = [a.0, b.0];
    statuts.sort_unstable();
    assert_eq!(statuts, [201, 409], "{a:?} {b:?}");
    let refus = if a.0 == 409 { &a.1 } else { &b.1 };
    assert_eq!(
        code_erreur(refus),
        "VAT_TRANSITION_ALREADY_POSTED",
        "{refus}"
    );
}

/// Attend (cinq secondes au plus) qu'une autre connexion de la base de test
/// exécute une requête qui répond à `motif` (`LIKE`) — bloquée sur un verrou.
/// Sonde `PROCESSLIST` (patron de `credit_card_e2e.rs`) ; rend la main sans
/// paniquer si elle ne la voit pas (le test juge par son assertion).
async fn attendre_requete_en_cours(pool: &MySqlPool, motif: &str) {
    for _ in 0..100 {
        let n: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM information_schema.PROCESSLIST \
             WHERE DB = DATABASE() AND ID <> CONNECTION_ID() AND INFO LIKE ?",
        )
        .bind(motif)
        .fetch_one(pool)
        .await
        .unwrap();
        if n > 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    // Revue P2 (L-5) : ne panique pas — sans le verrou (M7), la `POST` finit
    // avant d'être vue, et c'est l'assertion du test qui rougit.
}

/// Revue P1 (L-3) — concurrence côté facture fournisseur : la facture
/// verrouillée par une autre transaction qui change son montant ; la `POST`
/// attend le verrou des factures fournisseur, relit et rend
/// `VAT_TRANSITION_PROPOSAL_CHANGED` (M7, M4).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concurrence_fournisseur(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_fournisseur(&m, "2026-11-10").await;
    let v = transition(&m, 2027).await;
    let empreinte = v["proposal"]["fingerprint"].clone();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM supplier_invoices WHERE id = ? FOR UPDATE")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    let url = format!("{}/api/v1/vat-transitions/2027", m.c.base_url);
    let client = m.c.client.clone();
    let jeton = m.c.admin.clone();
    let corps = json!({ "proposalFingerprint": empreinte });
    let attente = tokio::spawn(async move {
        let r = client
            .post(url)
            .bearer_auth(jeton)
            .json(&corps)
            .send()
            .await
            .unwrap();
        let s = r.status().as_u16();
        (s, r.json::<Value>().await.unwrap())
    });
    attendre_requete_en_cours(
        &pool,
        "%FROM supplier_invoices WHERE company_id = ? AND status = 'open'%",
    )
    .await;
    sqlx::query("UPDATE supplier_invoices SET total_amount = total_amount + 1 WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let (s, b) = attente.await.unwrap();
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_TRANSITION_PROPOSAL_CHANGED"),
        "{b}"
    );
}

/// Revue P1 (M-1) — la confirmation change la `version` des pièces écrites :
/// un règlement préparé sur la version d'avant (chemins gardés par la version,
/// règlement groupé et rapprochement compris) est refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_confirmation_change_la_version_des_pieces(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let fid = facture_fournisseur(&m, "2026-11-10").await;
    let v_facture = version(&m, id).await.as_i64().unwrap();
    let v_fournisseur: i64 =
        sqlx::query_scalar("SELECT version FROM supplier_invoices WHERE id = ?")
            .bind(fid)
            .fetch_one(&pool)
            .await
            .unwrap();
    transitionner(&m, 2027).await;
    assert_eq!(version(&m, id).await.as_i64().unwrap(), v_facture + 1);
    let apres: i64 = sqlx::query_scalar("SELECT version FROM supplier_invoices WHERE id = ?")
        .bind(fid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(apres, v_fournisseur + 1);
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": "100", "settledOn": "2027-03-10", "version": v_facture }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{r}"
    );
}

// ---------------------------------------------------------------------------
// AC-11 — les gestes qui contre-passent l'origine
// ---------------------------------------------------------------------------

/// Le bilan de la TVA d'une société : `(Σ taxDue, Σ inputTax)` des formulaires de
/// 2026 à 2028, et les soldes des deux comptes différés.
async fn bilan(m: &M) -> (Decimal, Decimal, Decimal, Decimal) {
    (
        total_au_formulaire(m, "taxDue", &TOUTES).await,
        total_au_formulaire(m, "inputTax", &TOUTES).await,
        solde(m, m.dif).await,
        solde(m, m.dif_achat).await,
    )
}

/// Le bilan d'une société dont toutes les pièces sont annulées : rien déclaré,
/// différés à zéro.
const BILAN_NUL: (Decimal, Decimal, Decimal, Decimal) = (Z, Z, Z, Z);

async fn avoir(m: &M, id: i64, date: &str) -> (u16, Value) {
    post(
        &m.c,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": date }),
    )
    .await
}

async fn devalider(m: &M, id: i64) -> (u16, Value) {
    let v = version(m, id).await;
    post(
        &m.c,
        &format!("/api/v1/invoices/{id}/unvalidate"),
        json!({ "version": v }),
    )
    .await
}

async fn brouillon_fournisseur(m: &M, fid: i64) -> (u16, Value) {
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{fid}")).await;
    post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{fid}/unvalidate"),
        json!({ "version": fiche["version"] }),
    )
    .await
}

async fn annuler_fournisseur(m: &M, fid: i64) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{fid}/cancel"),
        json!({}),
    )
    .await
}

/// Contre-passe toutes les écritures d'une transition passée.
async fn contre_passer_la_transition(m: &M, vue: &Value) {
    for e in vue["posted"]["entries"].as_array().unwrap() {
        contre_passer(m, e["journalEntryId"].as_i64().unwrap()).await;
    }
}

/// Story 87-6b (AC-1, n° 5) — début de chaque refus fournisseur d'une pièce
/// transitionnée, tel que la route le rend en fr-CH ; la suite commune est
/// [`SUITE_FOURNISSEUR`], `{date}` la date de la contre-passation.
const REFUS_VIVANTE_ANNULATION: &str = "Une écriture de transition TVA (art. 106 OTVA) porte sur cette facture : contre-passez-la d'abord. Une facture écrite en contre-prestations convenues ne s'annulera pas pour autant, car ce geste reprendrait l'impôt préalable à la date de l'achat, dans une autre période que celle de la contre-passation. Fermez-la alors en deux gestes, datés au plus tôt du jour de la contre-passation";
/// Voir [`REFUS_VIVANTE_ANNULATION`].
const REFUS_VIVANTE_BROUILLON: &str = "Une écriture de transition TVA (art. 106 OTVA) porte sur cette facture : contre-passez-la d'abord. Une facture écrite en contre-prestations convenues ne repassera pas en brouillon pour autant, car ce geste reprendrait l'impôt préalable à la date de l'achat, dans une autre période que celle de la contre-passation. Fermez-la alors en deux gestes, datés au plus tôt du jour de la contre-passation";
/// Voir [`REFUS_VIVANTE_ANNULATION`].
const REFUS_CONTRE_PASSEE_ANNULATION: &str = "La transition TVA (art. 106 OTVA) de cette facture a été contre-passée le {date} : elle ne s'annule plus, car ce geste reprendrait l'impôt préalable à la date de l'achat, dans une autre période que celle de la contre-passation. Fermez-la en deux gestes, datés au plus tôt du {date}";
/// Voir [`REFUS_VIVANTE_ANNULATION`].
const REFUS_CONTRE_PASSEE_BROUILLON: &str = "La transition TVA (art. 106 OTVA) de cette facture a été contre-passée le {date} : elle ne repasse plus en brouillon, car ce geste reprendrait l'impôt préalable à la date de l'achat, dans une autre période que celle de la contre-passation. Fermez-la en deux gestes, datés au plus tôt du {date}";
/// La suite commune des quatre refus : l'ordre, les deux gestes, le code de
/// chaque ligne, et ce qu'il faut faire vérifier.
const SUITE_FOURNISSEUR: &str = " et faits avant de reconfirmer la transition : réglez-la par compte interne sur son compte de charge, puis corrigez l'impôt préalable par une écriture au code TVA de chaque ligne (charge au débit, impôt préalable au crédit, base sur la charge). Pour un achat réparti sur plusieurs comptes de charge, ou qui porte de l'impôt sur les acquisitions, faites vérifier ce point.";

/// Le texte attendu d'un refus fournisseur ([`REFUS_VIVANTE_ANNULATION`]).
fn texte_fournisseur(debut: &str, date: Option<&str>) -> String {
    let debut = date.map_or_else(|| debut.to_string(), |d| debut.replace("{date}", d));
    format!("{debut}{SUITE_FOURNISSEUR}")
}

/// Le message d'un refus, sans les marques d'isolation de Fluent.
fn message_fr(r: &Value) -> String {
    r["error"]["message"]
        .as_str()
        .unwrap_or_else(|| panic!("message absent : {r}"))
        .replace(['\u{2068}', '\u{2069}'], "")
}

fn refus_transition(s: u16, r: &Value, kind: &str, id: i64) {
    assert_eq!(
        (s, code_erreur(r)),
        (409, "VAT_TRANSITION_POSTED_FOR_PIECE"),
        "{r}"
    );
    assert_eq!(r["error"]["details"]["pieceKind"], kind, "{r}");
    assert_eq!(r["error"]["details"]["pieceId"], id, "{r}");
}

/// Convenu → reçu, transition vivante (AC-11, revue P5) : les quatre gestes qui
/// contre-passent l'origine sont refusés — l'avoir daté d'une année en reçu
/// (`VAT_TRANSITION_POSTED_FOR_PIECE`, rien d'écrit), la dévalidation,
/// l'annulation et le repassage en brouillon fournisseur (M5), le motif se lit à
/// la fiche fournisseur ; après la contre-passation de la transition, l'avoir est
/// admis daté du jour de la contre-passation, la dévalidation est remplacée par
/// un avoir, et les deux gestes fournisseur restent refusés (D-19, pièces écrites
/// en convenu). Formulaires au centime par période, différés à zéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_gestes_sur_une_piece_transitionnee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id_avoir = facture_1081(&m, "2026-03-10").await;
    let id_dev = facture_1081(&m, "2026-03-11").await;
    let fid_annule = facture_fournisseur(&m, "2026-11-10").await;
    let fid_brouillon = facture_fournisseur(&m, "2026-11-11").await;
    let passee = transitionner(&m, 2027).await;
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = avoir(&m, id_avoir, "2027-02-10").await;
    refus_transition(s, &r, "invoice", id_avoir);
    assert!(r["error"]["message"].as_str().unwrap().contains("avoir"));
    assert_eq!(
        r["error"]["details"]["journalEntryIds"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "{r}"
    );
    let (s, r) = devalider(&m, id_dev).await;
    refus_transition(s, &r, "invoice", id_dev);
    assert!(
        r["error"]["message"]
            .as_str()
            .unwrap()
            .contains("ne se dévalidera pas")
    );
    let (s, r) = annuler_fournisseur(&m, fid_annule).await;
    refus_transition(s, &r, "supplierInvoice", fid_annule);
    assert_eq!(
        message_fr(&r),
        texte_fournisseur(REFUS_VIVANTE_ANNULATION, None)
    );
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{fid_annule}")).await;
    assert_eq!(
        fiche["cancelBlockedBy"], "VAT_TRANSITION_POSTED_FOR_PIECE",
        "{fiche}"
    );
    let (s, r) = brouillon_fournisseur(&m, fid_brouillon).await;
    refus_transition(s, &r, "supplierInvoice", fid_brouillon);
    assert_eq!(
        message_fr(&r),
        texte_fournisseur(REFUS_VIVANTE_BROUILLON, None)
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
    contre_passer_la_transition(&m, &passee).await;
    // D-19 (revue P6, M-2) : l'avoir se date au plus tôt du jour de la
    // contre-passation (2028-06-30) ; la dévalidation reste refusée, l'avoir en
    // tient lieu.
    let (s, r) = avoir(&m, id_avoir, AUJOURD_HUI).await;
    assert_eq!(s, 201, "{r}");
    let (s, r) = devalider(&m, id_dev).await;
    refus_contre_passee(s, &r, id_dev);
    let (s, r) = avoir(&m, id_dev, AUJOURD_HUI).await;
    assert_eq!(s, 201, "{r}");
    // Remédiation P7 (D-19 côté fournisseur) : achats écrits en convenu,
    // l'annulation (datée de l'achat) et le repassage en brouillon restent
    // refusés après la contre-passation.
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = annuler_fournisseur(&m, fid_annule).await;
    refus_contre_passee_de(s, &r, "supplierInvoice", fid_annule);
    assert_eq!(
        message_fr(&r),
        texte_fournisseur(REFUS_CONTRE_PASSEE_ANNULATION, Some("30.06.2028"))
    );
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{fid_annule}")).await;
    assert_eq!(
        fiche["cancelBlockedBy"], "VAT_TRANSITION_REVERSED_FOR_PIECE",
        "{fiche}"
    );
    let (s, r) = brouillon_fournisseur(&m, fid_brouillon).await;
    refus_contre_passee_de(s, &r, "supplierInvoice", fid_brouillon);
    assert_eq!(
        message_fr(&r),
        texte_fournisseur(REFUS_CONTRE_PASSEE_BROUILLON, Some("30.06.2028"))
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
    // Au centime, par période : les ventes déclarées en 2026, retirées au
    // 1.1.2027, rendues et créditées le 30.06.2028 ; l'impôt préalable des achats
    // de même, sans avoir.
    assert_eq!(
        par_periode_de(&m, "taxDue").await,
        attendu(&[((2026, 1), dec!(162.00)), ((2027, 1), dec!(-162.00))])
    );
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[
            ((2026, 4), dec!(162.00)),
            ((2027, 1), dec!(-162.00)),
            ((2028, 2), dec!(162.00)),
        ])
    );
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    // La concordance à la date des gestes (période 2028/2 : les contre-passations
    // sont datées du jour, 2028-06-30) : aucun solde différé. 2028 est en
    // convenu : le bloc n'est servi que si un compte différé a un solde ; son
    // absence dit qu'ils sont tous à zéro.
    let (s, c) = get(&m.c, "/api/v1/vat-periods/2028/2/concordance").await;
    assert_eq!(s, 200, "{c}");
    assert!(c.get("deferredAccounts").is_none(), "{c}");
}

/// Les gestes refusés sur une écriture de transition (D-18), rien d'écrit :
/// `PUT`, `DELETE` et le libellé par les attributs de ligne (`code`), le recodage
/// de la TVA d'une ligne (`code_tva`, revue P5, M-1).
async fn refus_de_modification(m: &M, id: i64, code: &str, code_tva: &str) {
    let c = &m.c;
    let (s, fiche) = get(c, &format!("/api/v1/journal-entries/{id}")).await;
    assert_eq!(s, 200, "{fiche}");
    assert_eq!(fiche["modificationBlockedBy"], code, "{fiche}");
    let lignes: Vec<Value> = fiche["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| json!({ "accountId": l["accountId"], "debit": l["debit"], "credit": l["credit"] }))
        .collect();
    // Le bilan lit les formulaires, qui se tracent : lu avant l'empreinte.
    let bilan_avant = bilan(m).await;
    let avant = empreinte_des_livres(m).await;
    let (s, b) = envoyer(
        c,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{id}"),
        json!({ "entryDate": fiche["entryDate"], "journal": "OD", "description": "x",
                "lines": lignes, "version": fiche["version"] }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, code), "PUT {b}");
    let (s, b) = envoyer(
        c,
        reqwest::Method::DELETE,
        &format!("/api/v1/journal-entries/{id}"),
        json!({}),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, code), "DELETE {b}");
    let (s, b) = envoyer(
        c,
        reqwest::Method::PATCH,
        &format!("/api/v1/journal-entries/{id}/line-attributes"),
        json!({ "version": fiche["version"], "description": "Autre libellé" }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, code), "PATCH {b}");
    // Revue P5 (M-1) — les attributs de TVA seuls : retirer le code d'une ligne
    // de TVA, puis en changer le groupe.
    let tax = fiche["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["vat"]["role"] == "tax")
        .unwrap_or_else(|| panic!("montage : ligne de TVA absente de {fiche}"))
        .clone();
    for vat in [
        Value::Null,
        json!({ "codeId": tax["vat"]["codeId"], "role": tax["vat"]["role"], "group": 9 }),
    ] {
        let (s, b) = envoyer(
            c,
            reqwest::Method::PATCH,
            &format!("/api/v1/journal-entries/{id}/line-attributes"),
            json!({ "version": fiche["version"], "lines": [{ "lineId": tax["id"], "vat": vat }] }),
        )
        .await;
        assert_eq!((s, code_erreur(&b)), (409, code_tva), "PATCH vat {b}");
    }
    assert_eq!(empreinte_des_livres(m).await, avant);
    assert_eq!(bilan(m).await, bilan_avant);
}

/// Revue P4 (M-1, D-18) et P5 (M-1) — une écriture de transition, et la
/// contre-passation d'une écriture de transition, ne se modifient ni ne se
/// suppriment, et leurs attributs de TVA ne se recodent pas (`PUT`, `DELETE`,
/// attributs de ligne) : `409 VAT_TRANSITION_ENTRY`, rien d'écrit, la fiche
/// l'annonce (`modificationBlockedBy`) ; la transition se défait par la
/// contre-passation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_de_transition_ni_modifiee_ni_supprimee(pool: MySqlPool) {
    let m = monter(&pool).await;
    facture_1081(&m, "2026-03-10").await;
    let e = ecriture_de(&transitionner(&m, 2027).await);
    refus_de_modification(&m, e, "VAT_TRANSITION_ENTRY", "VAT_TRANSITION_ENTRY").await;
    // La contre-passation de l'écriture de transition : de même.
    contre_passer(&m, e).await;
    let cp: i64 = sqlx::query_scalar("SELECT id FROM journal_entries WHERE reverses_entry_id = ?")
        .bind(e)
        .fetch_one(&pool)
        .await
        .unwrap();
    // Déjà gelée comme toute contre-passation (`IS_A_REVERSAL`, avant D-18) ;
    // ses attributs de TVA, par D-18 seule.
    refus_de_modification(&m, cp, "IS_A_REVERSAL", "VAT_TRANSITION_ENTRY").await;
}

/// Revue P5 (M-1) — le recodage en lot passe par le même geste : une ligne de
/// l'écriture de transition (reçu → convenu, 2028, hors du mode reçu) dont le code
/// a été retiré à la main est refusée par élément, `failed[].errorCode =
/// VAT_TRANSITION_ENTRY`, rien d'écrit. L'appariement ne l'atteint pas : il apparie
/// une ligne de TVA sans code à des bases sur des comptes hors TVA, qu'une écriture
/// de transition ne porte pas (que des lignes de TVA) — aucune paire proposée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_de_transition_ni_recodee_ni_appariee(pool: MySqlPool) {
    let m = monter(&pool).await;
    facture_1081(&m, "2027-03-10").await;
    let e = ecriture_de(&transitionner(&m, 2028).await);
    let (_, fiche) = get(&m.c, &format!("/api/v1/journal-entries/{e}")).await;
    let ligne = fiche["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["vat"]["role"] == "tax")
        .unwrap_or_else(|| panic!("montage : ligne tax absente de {fiche}"))
        .clone();
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_code_id = NULL, vat_role = NULL, \
         vat_group = NULL, vat_base_amount = NULL WHERE id = ?",
    )
    .bind(ligne["id"].as_i64().unwrap())
    .execute(&pool)
    .await
    .unwrap();
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = post(
        &m.c,
        "/api/v1/vat-recoding/apply",
        json!({ "entries": [{ "entryId": e, "version": fiche["version"],
            "lines": [{ "lineId": ligne["id"], "vatCodeId": m.normal }] }] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(b["failed"][0]["entryId"], e, "{b}");
    assert_eq!(b["failed"][0]["errorCode"], "VAT_TRANSITION_ENTRY", "{b}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
    // L'appariement : aucune paire proposée pour l'écriture de transition.
    let (s, page) = get(
        &m.c,
        "/api/v1/vat-recoding/pairings?from=2028-01-01&to=2028-12-31",
    )
    .await;
    assert_eq!(s, 200, "{page}");
    let paires = page["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["entryId"] == e)
        .flat_map(|x| {
            x["pairing"]["pairs"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .count();
    assert_eq!(paires, 0, "{page}");
}

/// Revue P4 (L-1) — une écriture de transition déjà contre-passée, puis un avoir
/// (admis, sur le compte de la vente : plus de transition vivante) : une
/// nouvelle contre-passation rend le refus ordinaire `ALREADY_REVERSED`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contre_passation_d_une_ecriture_deja_contre_passee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = facture_1081(&m, "2026-03-10").await;
    let e = ecriture_de(&transitionner(&m, 2027).await);
    contre_passer(&m, e).await;
    let (s, r) = avoir(&m, a, AUJOURD_HUI).await;
    assert_eq!(s, 201, "{r}");
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/journal-entries/{e}/reverse"),
        Value::Null,
    )
    .await;
    assert_eq!((s, code_erreur(&r)), (409, "ALREADY_REVERSED"), "{r}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
    assert_eq!(bilan(&m).await, BILAN_NUL);
}

/// Convenu → reçu, chemins **sans transition vivante** (H-1) : (a) la transition
/// contre-passée, puis l'avoir, daté du jour de la contre-passation (D-19) ; (b) l'avoir émis entre le 1.1.2027 et la
/// confirmation. Dans les deux cas l'avoir corrige la TVA due (rôles
/// ordinaires) : rien n'est déclaré pour la vente annulée, le différé est nul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_avoir_sans_transition_vivante(pool: MySqlPool) {
    let m = monter(&pool).await;
    // (b) Avant la confirmation.
    let b = facture_1081(&m, "2026-03-10").await;
    let (s, r) = avoir(&m, b, "2027-01-15").await;
    assert_eq!(s, 201, "{r}");
    let e = r["journalEntryId"].as_i64().unwrap();
    let l = lignes(&m, e).await;
    assert!(
        l.iter()
            .any(|x| x.0 == m.c.tva_due && x.1 == dec!(81.00) && x.3.as_deref() == Some("tax")),
        "{l:?}"
    );
    assert_eq!(bilan(&m).await, BILAN_NUL);
    let v = transition(&m, 2027).await;
    assert_eq!(
        v["proposal"]["pieces"],
        json!([]),
        "pièce créditée non proposée"
    );
    // (a) Transition confirmée sur une autre pièce, contre-passée, puis l'avoir.
    let a = facture_1081(&m, "2026-04-10").await;
    let passee = transitionner(&m, 2027).await;
    contre_passer_la_transition(&m, &passee).await;
    let (s, r) = avoir(&m, a, AUJOURD_HUI).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(bilan(&m).await, BILAN_NUL);
}

/// Reçu → convenu (L-6) : les quatre gestes refusés tant que la transition
/// vivante a porté la TVA sur la TVA due et l'impôt préalable ; admis après sa
/// contre-passation, sur le compte différé, quelle que soit leur date (pièces
/// écrites en reçu : D-19 ne s'applique pas, remédiation P7). L'avoir émis entre le 1.1.2028 et la
/// confirmation solde le différé (C-0-21). Bilan final nul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_gestes_sur_une_piece_transitionnee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id_avoir = facture_1081(&m, "2027-03-10").await;
    let id_dev = facture_1081(&m, "2027-03-11").await;
    let id_avant = facture_1081(&m, "2027-03-12").await;
    let fid_annule = facture_fournisseur(&m, "2027-11-10").await;
    let fid_brouillon = facture_fournisseur(&m, "2027-11-11").await;
    // L'avoir entre le 1.1.2028 et la confirmation : différé soldé.
    let (s, r) = avoir(&m, id_avant, "2028-01-10").await;
    assert_eq!(s, 201, "{r}");
    let passee = transitionner(&m, 2028).await;
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = avoir(&m, id_avoir, "2028-02-10").await;
    refus_transition(s, &r, "invoice", id_avoir);
    assert!(r["error"]["message"].as_str().unwrap().contains("avoir"));
    let (s, r) = devalider(&m, id_dev).await;
    refus_transition(s, &r, "invoice", id_dev);
    let (s, r) = annuler_fournisseur(&m, fid_annule).await;
    refus_transition(s, &r, "supplierInvoice", fid_annule);
    let (s, r) = brouillon_fournisseur(&m, fid_brouillon).await;
    refus_transition(s, &r, "supplierInvoice", fid_brouillon);
    assert_eq!(empreinte_des_livres(&m).await, avant);
    contre_passer_la_transition(&m, &passee).await;
    // Remédiation P7 : pièces écrites en reçu — leurs gestes ne touchent que des
    // lignes différées ; l'avoir daté d'avant la contre-passation, la
    // dévalidation et les deux gestes fournisseur sont admis (D-19 ne s'applique
    // pas).
    let (s, r) = avoir(&m, id_avoir, "2028-02-10").await;
    assert_eq!(s, 201, "{r}");
    let (s, r) = devalider(&m, id_dev).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = annuler_fournisseur(&m, fid_annule).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = brouillon_fournisseur(&m, fid_brouillon).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(bilan(&m).await, BILAN_NUL);
    // Au centime, par période : la transition au 1.1.2028 et sa contre-passation
    // du 30.06.2028 seules (angle mort A-7) ; les gestes n'y ajoutent rien.
    let transition_seule = attendu(&[((2028, 1), dec!(162.00)), ((2028, 2), dec!(-162.00))]);
    assert_eq!(par_periode_de(&m, "taxDue").await, transition_seule);
    assert_eq!(par_periode_de(&m, "inputTax").await, transition_seule);
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.dif_achat).await, Z);
}

/// Convenu → reçu, transition vivante, avoir daté d'une année en **convenu**
/// (2026, après la confirmation) : refusé comme en 2027 (AC-11) ; après la
/// contre-passation, encore refusé daté de 2026 (D-19), admis daté du jour de la
/// contre-passation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_avoir_date_de_l_annee_convenue(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let passee = transitionner(&m, 2027).await;
    let (s, r) = avoir(&m, id, "2026-12-20").await;
    refus_transition(s, &r, "invoice", id);
    contre_passer_la_transition(&m, &passee).await;
    // D-19 : daté de 2026, avant la contre-passation, il reste refusé.
    let (s, r) = avoir(&m, id, "2026-12-20").await;
    refus_contre_passee(s, &r, id);
    let (s, r) = avoir(&m, id, AUJOURD_HUI).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(bilan(&m).await, BILAN_NUL);
}

/// Le jour de l'horloge des tests : la date des contre-passations.
const AUJOURD_HUI: &str = "2028-06-30";

/// Le refus D-19 (revue P6, M-2) : `409 VAT_TRANSITION_REVERSED_FOR_PIECE`, la
/// date de la contre-passation dans les `details` et le message.
fn refus_contre_passee(s: u16, r: &Value, id: i64) {
    refus_contre_passee_de(s, r, "invoice", id);
}

/// [`refus_contre_passee`] pour une pièce de genre `kind`.
fn refus_contre_passee_de(s: u16, r: &Value, kind: &str, id: i64) {
    assert_eq!(
        (s, code_erreur(r)),
        (409, "VAT_TRANSITION_REVERSED_FOR_PIECE"),
        "{r}"
    );
    assert_eq!(r["error"]["details"]["pieceKind"], kind, "{r}");
    assert_eq!(r["error"]["details"]["pieceId"], id, "{r}");
    assert_eq!(r["error"]["details"]["reversedOn"], AUJOURD_HUI, "{r}");
    assert!(
        r["error"]["message"]
            .as_str()
            .unwrap()
            .contains("30.06.2028"),
        "{r}"
    );
}

/// `taxDue` période par période, de 2026/1 à 2028/4.
async fn par_periode(m: &M) -> Vec<((i32, u32), Decimal)> {
    par_periode_de(m, "taxDue").await
}

/// Le total `champ` (`taxDue`, `inputTax`) période par période.
async fn par_periode_de(m: &M, champ: &str) -> Vec<((i32, u32), Decimal)> {
    let mut v = Vec::new();
    for p in TOUTES {
        v.push((p, total_au_formulaire(m, champ, &[p]).await));
    }
    v
}

/// `taxDue` attendu : zéro partout sauf aux périodes données.
fn attendu(non_nulles: &[((i32, u32), Decimal)]) -> Vec<((i32, u32), Decimal)> {
    TOUTES
        .iter()
        .map(|p| {
            (
                *p,
                non_nulles
                    .iter()
                    .find(|(q, _)| q == p)
                    .map_or(Z, |(_, d)| *d),
            )
        })
        .collect()
}

/// Revue P6 (M-2, D-19) — convenu → reçu, transition contre-passée le
/// 30.06.2028 : l'avoir daté du 20.12.2027 et la dévalidation sont refusés
/// (`VAT_TRANSITION_REVERSED_FOR_PIECE`, rien d'écrit) — ils corrigeraient la TVA
/// en 2027 quand la contre-passation la rend en 2028 ; l'avoir daté du jour de
/// la contre-passation est admis. Formulaires au centime, période par période :
/// 2026/1 +162 (les ventes), 2027/1 −162 (la transition), 2028/2 : 0
/// (contre-passation +162, avoirs −162).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_et_devalidation_dates_avant_la_contre_passation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = facture_1081(&m, "2026-03-10").await;
    let b = facture_1081(&m, "2026-03-11").await;
    let passee = transitionner(&m, 2027).await;
    contre_passer_la_transition(&m, &passee).await;
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = avoir(&m, a, "2027-12-20").await;
    refus_contre_passee(s, &r, a);
    assert_eq!(
        r["error"]["details"]["journalEntryIds"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "{r}"
    );
    let (s, r) = avoir(&m, a, "2028-06-29").await;
    refus_contre_passee(s, &r, a);
    let (s, r) = devalider(&m, b).await;
    refus_contre_passee(s, &r, b);
    assert!(r["error"]["message"].as_str().unwrap().contains("avoir"));
    assert_eq!(empreinte_des_livres(&m).await, avant);
    for id in [a, b] {
        let (s, r) = avoir(&m, id, AUJOURD_HUI).await;
        assert_eq!(s, 201, "{r}");
    }
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2026, 1), dec!(162.00)), ((2027, 1), dec!(-162.00))])
    );
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// Remédiation P7 (D-19 côté fournisseur) — deux achats de 2026 (écrits en
/// convenu), transition convenu → reçu de 2027 contre-passée le 30.06.2028 :
/// l'annulation (datée de l'achat) et le repassage en brouillon sont refusés
/// (`VAT_TRANSITION_REVERSED_FOR_PIECE`, rien d'écrit), la fiche l'annonce
/// (`cancelBlockedBy`) ; ils déplaceraient l'impôt préalable de 2026 quand la
/// contre-passation le rend en 2028. Cas admis : un achat de 2027, écrit en reçu,
/// pris par la transition reçu → convenu de 2028 puis contre-passée, s'annule
/// (seules des lignes différées). `inputTax` au centime, par période.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_annulation_et_brouillon_apres_contre_passation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let f1 = facture_fournisseur(&m, "2026-11-10").await;
    let f2 = facture_fournisseur(&m, "2026-11-11").await;
    let t27 = transitionner(&m, 2027).await;
    contre_passer_la_transition(&m, &t27).await;
    let apres_cp = attendu(&[
        ((2026, 4), dec!(162.00)),
        ((2027, 1), dec!(-162.00)),
        ((2028, 2), dec!(162.00)),
    ]);
    assert_eq!(par_periode_de(&m, "inputTax").await, apres_cp);
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = annuler_fournisseur(&m, f1).await;
    refus_contre_passee_de(s, &r, "supplierInvoice", f1);
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{f1}")).await;
    assert_eq!(
        fiche["cancelBlockedBy"], "VAT_TRANSITION_REVERSED_FOR_PIECE",
        "{fiche}"
    );
    let (s, r) = brouillon_fournisseur(&m, f2).await;
    refus_contre_passee_de(s, &r, "supplierInvoice", f2);
    assert!(
        r["error"]["message"]
            .as_str()
            .unwrap()
            .contains("brouillon")
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
    assert_eq!(par_periode_de(&m, "inputTax").await, apres_cp);
    // Le cas admis : un achat écrit en reçu.
    let f3 = facture_fournisseur(&m, "2027-03-10").await;
    let t28 = transitionner(&m, 2028).await;
    assert!(
        t28["posted"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["pieceId"] == f3),
        "{t28}"
    );
    contre_passer_la_transition(&m, &t28).await;
    let (s, r) = annuler_fournisseur(&m, f3).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[
            ((2026, 4), dec!(162.00)),
            ((2027, 1), dec!(-162.00)),
            ((2028, 1), dec!(81.00)),
            ((2028, 2), dec!(81.00)),
        ])
    );
    assert_eq!(solde(&m, m.dif_achat).await, Z);
}

/// Une facture fournisseur aux lignes données, créée et validée ; rend son id.
async fn facture_fournisseur_lignes(m: &M, date: &str, lignes: Vec<Value>) -> i64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let (s, b) = post(
        &m.c,
        "/api/v1/supplier-invoices",
        json!({ "contactId": m.fournisseur, "supplierInvoiceNumber": format!("L{n}"),
            "invoiceDate": date, "dueDate": null, "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let (s, v) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id}/validate"),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{v}");
    id
}

/// Une ligne d'achat ordinaire (`prix` HT, taux `taux`), ou de TVA seule (TVA
/// d'importation : `prix` est l'impôt, `base` la base déclarée, C-0-23).
fn ligne_achat(m: &M, prix: &str, taux: &str, base: Option<&str>) -> Value {
    let mut l = json!({ "description": "Fourniture", "quantity": "1", "unitPrice": prix,
        "vatRate": taux, "expenseAccountId": m.charge, "vatCodeId": m.achat });
    if let Some(b) = base {
        l["declaredBaseAmount"] = json!(b);
    }
    l
}

/// Revue P7 (M-1) — convenu → reçu, facture d'un transitaire de 2026 : fret net
/// 100 (TVA 8,10) et TVA d'importation 81 (base déclarée 1000) sous le même code.
/// La TVA d'importation n'est jamais différée (C-0-23) : la transition ne retire
/// que les 8,10 du fret ; une pièce qui ne porte que de la TVA d'importation n'est
/// pas proposée. `inputTax` au centime, par période : 2026/4 +89,10 et +40 (la
/// seconde pièce), 2027/1 −8,10 ; au paiement (2027/3) +8,10 ; concordance des
/// différés équilibrée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_tva_d_importation_jamais_differee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mixte = facture_fournisseur_lignes(
        &m,
        "2026-11-10",
        vec![
            ligne_achat(&m, "100", "8.1", None),
            ligne_achat(&m, "81", "0", Some("1000.00")),
        ],
    )
    .await;
    let seule = facture_fournisseur_lignes(
        &m,
        "2026-11-11",
        vec![ligne_achat(&m, "40", "0", Some("500.00"))],
    )
    .await;
    let v = transition(&m, 2027).await;
    let proposees: Vec<i64> = v["proposal"]["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_i64().unwrap())
        .collect();
    assert_eq!(
        proposees,
        vec![mixte],
        "TVA d'importation seule : absente ; {v}"
    );
    transitionner(&m, 2027).await;
    assert_eq!(solde(&m, m.dif_achat).await, dec!(8.10));
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2026, 4), dec!(129.10)), ((2027, 1), dec!(-8.10))])
    );
    payer(&m, mixte, "2027-08-10").await;
    payer(&m, seule, "2027-08-11").await;
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[
            ((2026, 4), dec!(129.10)),
            ((2027, 1), dec!(-8.10)),
            ((2027, 3), dec!(8.10)),
        ])
    );
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    let (s, c) = get(&m.c, "/api/v1/vat-periods/2027/3/concordance").await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(c["deferredAccounts"]["status"], "balanced", "{c}");
}

/// Story 87-6a1 (AC-5) — la même pièce mixte écrite en **reçu** (2027) : la TVA
/// d'importation (81, base déclarée 1000) est déclarée dans la période de la
/// pièce, jamais différée ; seul le fret (8,10) est différé. La transition reçu →
/// convenu de 2028 ne transfère que les 8,10, et sa contre-passation ne rend que
/// les 8,10 au différé. `inputTax` au centime, par période : 2027/2 +81, 2028/1
/// +8,10, 2028/2 −8,10.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_tva_d_importation_jamais_transferee(pool: MySqlPool) {
    let m = monter(&pool).await;
    facture_fournisseur_lignes(
        &m,
        "2027-04-04",
        vec![
            ligne_achat(&m, "100", "8.1", None),
            ligne_achat(&m, "81", "0", Some("1000.00")),
        ],
    )
    .await;
    assert_eq!(solde(&m, m.dif_achat).await, dec!(8.10));
    let v = transition(&m, 2028).await;
    assert_eq!(v["proposal"]["totals"]["inputTax"], "8.10", "{v}");
    let t28 = transitionner(&m, 2028).await;
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2027, 2), dec!(81.00)), ((2028, 1), dec!(8.10))])
    );
    contre_passer_la_transition(&m, &t28).await;
    assert_eq!(solde(&m, m.dif_achat).await, dec!(8.10));
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[
            ((2027, 2), dec!(81.00)),
            ((2028, 1), dec!(8.10)),
            ((2028, 2), dec!(-8.10)),
        ])
    );
}

/// Story 87-6a1 (AC-4) — relevé n° 11 (87-3a P7, L-3) : une facture fournisseur
/// écrite en reçu (2027), la transition reçu → convenu de 2028 contre-passée au
/// jour (2028-06-30), puis la facture annulée (sa contre-passation datée de
/// l'achat, admise pour une pièce écrite en reçu). Concordance des différés des
/// périodes de 2028, et formulaire au centime.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concordance_apres_un_geste_antidate_sur_une_piece_en_recu(pool: MySqlPool) {
    let m = monter(&pool).await;
    let f = facture_fournisseur(&m, "2027-04-02").await;
    let t28 = transitionner(&m, 2028).await;
    contre_passer_la_transition(&m, &t28).await;
    let (s, r) = annuler_fournisseur(&m, f).await;
    assert_eq!(s, 200, "{r}");
    // 2027 (reçu) : l'achat et son annulation, tous deux de 2027, s'annulent.
    for p in 2..=4 {
        let (s, c) = get(&m.c, &format!("/api/v1/vat-periods/2027/{p}/concordance")).await;
        assert_eq!(s, 200, "{c}");
        assert_eq!(
            c["deferredAccounts"]["status"], "balanced",
            "2027/{p} : {c}"
        );
    }
    // 2028/1 : le grand livre porte vraiment −81 au 31.3.2028 (la transition du
    // 1.1 sans sa contre-passation du 30.6) ; le bloc ne lit que des lignes
    // datées au plus de cette date, et nomme l'écart et sa pièce.
    let (s, c) = get(&m.c, "/api/v1/vat-periods/2028/1/concordance").await;
    assert_eq!(s, 200, "{c}");
    let bloc = &c["deferredAccounts"];
    assert_eq!(bloc["status"], "discrepancies", "{bloc}");
    let ecarts = bloc["discrepancies"].as_array().unwrap();
    assert_eq!(ecarts.len(), 1, "{bloc}");
    assert_eq!(ecarts[0]["kind"], "closed_piece_remaining", "{bloc}");
    assert_eq!(dec_de(&ecarts[0]["amount"]), dec!(-81), "{bloc}");
    assert_eq!(ecarts[0]["pieces"][0]["id"], f, "{bloc}");
    // 2028/2 (convenu) : tout est soldé, le bloc est absent.
    let (s, c) = get(&m.c, "/api/v1/vat-periods/2028/2/concordance").await;
    assert_eq!(s, 200, "{c}");
    assert!(c.get("deferredAccounts").is_none(), "{c}");
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2028, 1), dec!(81)), ((2028, 2), dec!(-81))])
    );
}

/// Revue P7 (M-2) — le chemin que disent les refus fournisseur après la
/// contre-passation, joué de bout en bout : (1) régler la facture par compte
/// interne sur son compte de charge, daté du jour de la contre-passation ; (2)
/// corriger l'impôt préalable par une écriture codée datée de même. La facture
/// est réglée (plus proposée au paiement), la transition ne la reprend pas ;
/// `inputTax` au centime, par période : 2026/4 +81, 2027/1 −81, 2028/2 0.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_le_chemin_apres_contre_passation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let f = facture_fournisseur(&m, "2026-11-10").await;
    let t27 = transitionner(&m, 2027).await;
    contre_passer_la_transition(&m, &t27).await;
    let (s, r) = annuler_fournisseur(&m, f).await;
    refus_contre_passee_de(s, &r, "supplierInvoice", f);
    let message = r["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("compte interne") && message.contains("impôt préalable"),
        "{r}"
    );
    // (1) Le règlement par compte interne, sur le compte de charge.
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{f}/pay"),
        json!({ "settlementType": "internal_account", "accountId": m.charge,
            "paymentDate": AUJOURD_HUI }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    // (2) La correction de l'impôt préalable, codée.
    let (s, b) = post(
        &m.c,
        "/api/v1/journal-entries",
        json!({ "entryDate": AUJOURD_HUI, "journal": "OD",
            "description": "Correction de l'impôt préalable",
            "lines": [
                { "accountId": m.charge, "debit": "1081.00", "credit": "0" },
                { "accountId": m.charge, "debit": "0", "credit": "1000.00",
                  "vat": { "codeId": m.achat, "role": "base", "group": 1 } },
                { "accountId": m.c.impot_prealable, "debit": "0", "credit": "81.00",
                  "vat": { "codeId": m.achat, "role": "tax", "group": 1 } } ] }),
    )
    .await;
    assert!(s == 200 || s == 201, "{b}");
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{f}")).await;
    assert_eq!(fiche["status"], "paid", "{fiche}");
    let v = transition(&m, 2027).await;
    assert!(
        v["proposal"]["pieces"]
            .as_array()
            .is_none_or(|p| p.iter().all(|x| x["id"] != f)),
        "{v}"
    );
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2026, 4), dec!(81.00)), ((2027, 1), dec!(-81.00))])
    );
    assert_eq!(solde(&m, m.charge).await, Z);
    assert_eq!(solde(&m, m.c.impot_prealable).await, Z);
}

/// Revue P7 (L-1) — une pièce écrite en reçu (2027), transition reçu → convenu de
/// 2028 contre-passée, dévalidée (admis : lignes différées), redatée en 2026
/// (convenu) et revalidée : sa nouvelle écriture de vente est postérieure aux
/// écritures de transition, qui ne la concernent pas ; la dévalidation reste
/// admise (D-19 ne lit que les transitions de l'écriture d'origine actuelle).
/// `taxDue` au centime, par période : la transition et sa contre-passation seules.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn piece_revalidee_apres_une_transition_contre_passee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-03-10").await;
    let t28 = transitionner(&m, 2028).await;
    contre_passer_la_transition(&m, &t28).await;
    let (s, r) = devalider(&m, id).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = envoyer(
        &m.c,
        reqwest::Method::PUT,
        &format!("/api/v1/invoices/{id}"),
        json!({ "contactId": m.client, "date": "2026-03-10",
            "lines": [ligne(m.normal, "1000", "8.1")], "version": version(&m, id).await }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = post(&m.c, &format!("/api/v1/invoices/{id}/validate"), json!({})).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = devalider(&m, id).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2028, 1), dec!(81.00)), ((2028, 2), dec!(-81.00))])
    );
}

/// Revue P6 (M-1) — trois années (2026 convenu, 2027 reçu, 2028 convenu), deux
/// transitions vivantes qui s'annulent en somme : la pièce n'est pas revenue à son
/// compte d'origine période par période — l'avoir daté de l'année du milieu et la
/// dévalidation sont refusés (`VAT_TRANSITION_POSTED_FOR_PIECE`, les deux
/// écritures vivantes nommées). Les deux contre-passées, l'avoir daté du jour de
/// la contre-passation est admis. Formulaires au centime, par période : 2026/1
/// +81, 2027/1 −81, 2028/1 +81, 2028/2 −81 (contre-passations 0, avoir −81).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_transitions_vivantes_qui_s_annulent(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = facture_1081(&m, "2026-03-10").await;
    let t27 = transitionner(&m, 2027).await;
    let t28 = transitionner(&m, 2028).await;
    assert!(
        t28["posted"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["pieceId"] == a),
        "pièce reprise en 2028 : {t28}"
    );
    let vivantes = par_periode(&m).await;
    assert_eq!(
        vivantes,
        attendu(&[
            ((2026, 1), dec!(81.00)),
            ((2027, 1), dec!(-81.00)),
            ((2028, 1), dec!(81.00)),
        ])
    );
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = avoir(&m, a, "2027-12-20").await;
    refus_transition(s, &r, "invoice", a);
    assert_eq!(
        r["error"]["details"]["journalEntryIds"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "{r}"
    );
    let (s, r) = devalider(&m, a).await;
    refus_transition(s, &r, "invoice", a);
    assert_eq!(empreinte_des_livres(&m).await, avant);
    assert_eq!(par_periode(&m).await, vivantes);
    contre_passer_la_transition(&m, &t28).await;
    contre_passer_la_transition(&m, &t27).await;
    let (s, r) = avoir(&m, a, "2027-12-20").await;
    refus_contre_passee(s, &r, a);
    let (s, r) = avoir(&m, a, AUJOURD_HUI).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(
        par_periode(&m).await,
        attendu(&[
            ((2026, 1), dec!(81.00)),
            ((2027, 1), dec!(-81.00)),
            ((2028, 1), dec!(81.00)),
            ((2028, 2), dec!(-81.00)),
        ])
    );
    assert_eq!(solde(&m, m.dif).await, Z);
}

// ---------------------------------------------------------------------------
// AC-18 — droits et sociétés
// ---------------------------------------------------------------------------

/// `GET` tout rôle ; `POST` refusée à la Consultation ; une autre société ne
/// voit ni les pièces ni la transition.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn droits_et_societes(pool: MySqlPool) {
    let m = monter(&pool).await;
    facture_1081(&m, "2026-03-10").await;
    let cid = m.c.seeded.company_id;
    let consultation = forge_jwt(m.c.seeded.admin_user_id, "Consultation", cid);
    let (s, v) = get_avec(
        &m.c,
        &m.c.base_url,
        &consultation,
        "/api/v1/vat-transitions/2027",
    )
    .await;
    assert_eq!(s, 200, "{v}");
    let r =
        m.c.client
            .post(format!("{}/api/v1/vat-transitions/2027", m.c.base_url))
            .bearer_auth(&consultation)
            .json(&json!({ "proposalFingerprint": v["proposal"]["fingerprint"] }))
            .send()
            .await
            .unwrap();
    assert_eq!(r.status().as_u16(), 403);
    let sans_jeton =
        m.c.client
            .get(format!("{}/api/v1/vat-transitions/2027", m.c.base_url))
            .send()
            .await
            .unwrap();
    assert_eq!(sans_jeton.status().as_u16(), 401);
    transitionner(&m, 2027).await;
    // Une autre société : aucun réglage, aucune transition active.
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre fictive SA', 'Rue fictive 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    // Revue P6 (M-4) — un administrateur de l'autre société : sa vue est servie
    // (`200`) et ne voit ni la transition ni les pièces de la première.
    let admin_autre: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES ('admin-autre', ?, 'Admin', TRUE, ?) RETURNING id",
    )
    .bind(kesh_db::test_fixtures::ADMIN_PASSWORD_HASH)
    .bind(autre)
    .fetch_one(&pool)
    .await
    .unwrap();
    let jeton = forge_jwt(admin_autre, "Admin", autre);
    let (s, v) = get_avec(&m.c, &m.c.base_url, &jeton, "/api/v1/vat-transitions/2027").await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["reason"], "year_not_set", "{v}");
    assert_eq!(v["posted"], Value::Null, "{v}");
    assert!(
        v["proposal"].is_null() || v["proposal"]["pieces"] == json!([]),
        "{v}"
    );
    // Revue P6 (M-4) — une clé `read` : `GET` servie, `POST` refusée en `403`.
    let (cle, key_hash) = kesh_api::auth::api_key::generate_pat();
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::api_keys::create_in_tx(
        &mut tx,
        kesh_db::entities::NewApiKey {
            company_id: cid,
            created_by_user_id: m.c.seeded.admin_user_id,
            name: "clé de lecture".into(),
            key_hash,
            scope: kesh_db::entities::ApiKeyScope::Read,
            expires_at: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let (s, v) = get_avec(&m.c, &m.c.base_url, &cle, "/api/v1/vat-transitions/2028").await;
    assert_eq!(s, 200, "{v}");
    let r =
        m.c.client
            .post(format!("{}/api/v1/vat-transitions/2028", m.c.base_url))
            .bearer_auth(&cle)
            .json(&json!({ "proposalFingerprint": v["proposal"]["fingerprint"] }))
            .send()
            .await
            .unwrap();
    assert_eq!(r.status().as_u16(), 403);
    let corps: Value = r.json().await.unwrap();
    assert_eq!(corps["error"]["code"], "API_KEY_READ_ONLY", "{corps}");
}

// ---------------------------------------------------------------------------
// AC-20 — le cycle d'une année en reçu, de bout en bout
// ---------------------------------------------------------------------------

/// Année 2027 en reçu : facture 1 081 validée en T1, encaissée en deux fois
/// (T1 et T2), facture fournisseur payée en T2 ; formulaires de T1 et de T2 (la
/// TVA des deux règlements, somme 81 ; impôt préalable déduit au paiement) ; XML
/// de T2 en `formOfReporting = 2` ; concordances équilibrées, bloc différé à
/// zéro ; décompte de T1 déposé (instantané `received`, gel d'un règlement daté
/// de T1) ; concordance annuelle servie (M9).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cycle_d_une_annee_en_recu(pool: MySqlPool) {
    let m = monter(&pool).await;
    common::xml_tva::uid_valide(&pool, m.c.seeded.company_id).await;
    let id = facture_1081(&m, "2027-02-10").await;
    regle(&m, id, "540.50", "2027-03-10").await;
    regle(&m, id, "540.50", "2027-05-10").await;
    let fid = facture_fournisseur(&m, "2027-04-02").await;
    payer(&m, fid, "2027-05-20").await;
    let t1 = total_au_formulaire(&m, "taxDue", &[(2027, 1)]).await;
    let t2 = total_au_formulaire(&m, "taxDue", &[(2027, 2)]).await;
    assert_eq!(t1, dec!(40.50));
    assert_eq!(t1 + t2, dec!(81));
    assert_eq!(
        total_au_formulaire(&m, "inputTax", &[(2027, 1)]).await,
        Z,
        "rien dans la période de l'achat"
    );
    assert_eq!(
        total_au_formulaire(&m, "inputTax", &[(2027, 2)]).await,
        dec!(81)
    );
    let x = common::xml_tva::requete(&m.c, &common::xml_tva::chemin_xml(2027, 2, "")).await;
    assert_eq!(x.status, 200, "{}", x.corps);
    assert_eq!(
        common::xml_tva::valeur(&x.corps, "formOfReporting").as_deref(),
        Some("2")
    );
    for p in 1..=2 {
        let (s, c) = get(&m.c, &format!("/api/v1/vat-periods/2027/{p}/concordance")).await;
        assert_eq!(s, 200, "{c}");
        assert_eq!(c["status"], "balanced", "2027/{p} : {c}");
        let bloc = &c["deferredAccounts"];
        assert_eq!(bloc["status"], "balanced", "{c}");
    }
    let (_, c) = get(&m.c, "/api/v1/vat-periods/2027/2/concordance").await;
    for a in c["deferredAccounts"]["accounts"].as_array().unwrap() {
        assert_eq!(dec_de(&a["balance"]), Z, "{c}");
    }
    let autre = facture_1081(&m, "2027-03-01").await;
    // Le décompte de T1, déposé : instantané en reçu, puis gel.
    let (s, b) = post(
        &m.c,
        "/api/v1/vat-returns",
        json!({ "year": 2027, "period": 1 }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let rid = b["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{rid}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let consideration: String =
        sqlx::query_scalar("SELECT consideration FROM vat_returns WHERE id = ?")
            .bind(rid)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(consideration, "received");
    let v = version(&m, autre).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{autre}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": "100", "settledOn": "2027-03-20", "version": v }),
    )
    .await;
    assert_eq!((s, code_erreur(&r)), (409, "VAT_PERIOD_FILED"), "{r}");
    let (s, a) = get(&m.c, "/api/v1/vat-returns/annual-reconciliation?year=2027").await;
    assert_eq!(s, 200, "{a}");
}

/// Concordance : facture fournisseur payée en reçu, équilibrée ; paiement annulé
/// ensuite : équilibrée (la facture est de nouveau ouverte).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concordance_des_differes_fournisseur_et_bloc_absent(pool: MySqlPool) {
    let m = monter(&pool).await;
    let fid = facture_fournisseur(&m, "2027-02-02").await;
    payer(&m, fid, "2027-03-05").await;
    let (_, c) = get(&m.c, "/api/v1/vat-periods/2027/1/concordance").await;
    assert_eq!(c["deferredAccounts"]["status"], "balanced", "{c}");
    // Le paiement annulé en T2 : à la fin de T1, son transfert est
    // `reversed_after_date`.
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{fid}/settlement/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (_, c) = get(&m.c, "/api/v1/vat-periods/2027/1/concordance").await;
    // L'annulation du paiement est datée du paiement (paire au plus `asOf`, qui
    // s'annule) : la facture redevient ouverte, son différé est un reste
    // ouvert — équilibrée. Le genre `reversed_after_date` est éprouvé par le
    // calcul pur (`vat_concordance_differes_tests`, M6).
    assert_eq!(c["deferredAccounts"]["status"], "balanced", "{c}");
}

/// Société sans compte différé, en convenu : la réponse de la concordance ne
/// porte aucun bloc (celle de 83-3a).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn concordance_sans_compte_differe_sans_bloc(pool: MySqlPool) {
    let m = monter_avec(&pool, false).await;
    facture_1081(&m, "2026-03-10").await;
    let (s, c) = get(&m.c, "/api/v1/vat-periods/2026/1/concordance").await;
    assert_eq!(s, 200, "{c}");
    assert!(c.get("deferredAccounts").is_none(), "{c}");
}

// ---------------------------------------------------------------------------
// Story 87-6a1 (AC-10) — la pièce à re-différer, signalée
// ---------------------------------------------------------------------------

/// Le montage, 2029 en reçu en plus (2028 → 2029 : convenu → reçu, autorisation
/// au 1.12.2028) ; l'horloge reste au 2028-06-30, à régler avant la transition
/// de 2029.
async fn monter_2029(pool: &MySqlPool) -> M {
    let m = monter(pool).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_year_in_tx(
        &mut tx,
        m.c.seeded.company_id,
        &kesh_core::accounting::vat_settings::ReglageAnnee {
            year: 2029,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Received,
            received_authorized_on: Some(d(2028, 12, 1)),
            afc_reference: Some("Décision fictive".to_string()),
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    m
}

/// L'horloge au 30.6.2029.
fn en_2029(m: &M) {
    m.horloge.regler(instant("2029-06-30T10:00:00Z"));
}

/// L'entrée d'`ignored[]` de la pièce `(kind, id)`.
fn ignoree<'a>(v: &'a Value, kind: &str, id: i64) -> &'a Value {
    v["proposal"]["ignored"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["kind"] == kind && i["id"] == id)
        .unwrap_or_else(|| panic!("{kind} {id} absente d'ignored : {v}"))
}

/// Une entrée de `toReverse`.
fn part(side: &str, code: i64, compte: Option<i64>, base: &str, tax: &str) -> Value {
    json!({ "side": side, "vatCodeId": code, "vatAccountId": compte, "base": base, "tax": tax })
}

/// AC-10 (a) — reçu (2027) → convenu (2028) → reçu (2029) : chaque pièce écrite en
/// reçu, passée au convenu par la transition de 2028 et encore ouverte, est
/// signalée `redeferral_required` (jamais `already_deferred`), avec la TVA en
/// cause au reste dû **actuel** (prorata une seule fois) : client sans paiement
/// (81 / 1000) ; paiement partiel avant la première transition, puis entre les
/// deux (40,50 / 500) ; fournisseur ; acquisition (deux entrées, base une fois) ;
/// seuls codes d'exportation (impôt 0, compte nul) ; mixte imposée et
/// exportation ; mixte à TVA d'importation (importation absente). Rien n'est
/// proposé ; la confirmation n'a rien à écrire, le signalement reste servi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn signalement_des_pieces_a_re_differer(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let cid = m.c.seeded.company_id;
    let acq = code(
        &pool,
        cid,
        ("Q1", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    let sans = facture_1081(&m, "2027-03-10").await;
    let avant = facture_1081(&m, "2027-03-11").await;
    regle(&m, avant, "540.50", "2027-04-10").await;
    let entre = facture_1081(&m, "2027-03-12").await;
    let export = facture(&m, "2027-03-13", vec![ligne(m.export, "500", "0")]).await;
    let mixte = facture(
        &m,
        "2027-03-14",
        vec![ligne(m.normal, "1000", "8.1"), ligne(m.export, "500", "0")],
    )
    .await;
    let fsans = facture_fournisseur(&m, "2027-04-02").await;
    let facq = facture_fournisseur_lignes(
        &m,
        "2027-04-03",
        vec![
            json!({ "description": "Prestation étrangère", "quantity": "1",
            "unitPrice": "1000", "vatRate": "0", "expenseAccountId": m.charge,
            "vatCodeId": acq }),
        ],
    )
    .await;
    let fimport = facture_fournisseur_lignes(
        &m,
        "2027-04-04",
        vec![
            ligne_achat(&m, "100", "8.1", None),
            ligne_achat(&m, "81", "0", Some("1000.00")),
        ],
    )
    .await;
    transitionner(&m, 2028).await;
    regle(&m, entre, "540.50", "2028-04-10").await;
    en_2029(&m);
    let v = transition(&m, 2029).await;
    assert_eq!(v["direction"], "agreed_to_received", "{v}");
    assert_eq!(v["proposal"]["pieces"], json!([]), "rien de proposé : {v}");
    let (tva, ip) = (Some(m.c.tva_due), Some(m.c.impot_prealable));
    for (kind, id, attendu) in [
        (
            "invoice",
            sans,
            json!([part("sale", m.normal, tva, "1000.00", "81.00")]),
        ),
        (
            "invoice",
            avant,
            json!([part("sale", m.normal, tva, "500.00", "40.50")]),
        ),
        (
            "invoice",
            entre,
            json!([part("sale", m.normal, tva, "500.00", "40.50")]),
        ),
        (
            "invoice",
            export,
            json!([part("sale", m.export, None, "500.00", "0.00")]),
        ),
        (
            "invoice",
            mixte,
            json!([
                part("sale", m.normal, tva, "1000.00", "81.00"),
                part("sale", m.export, None, "500.00", "0.00")
            ]),
        ),
        (
            "supplierInvoice",
            fsans,
            json!([part("purchase", m.achat, ip, "1000.00", "81.00")]),
        ),
        (
            "supplierInvoice",
            facq,
            json!([
                part("sale", acq, tva, "0.00", "81.00"),
                part("purchase", acq, ip, "1000.00", "81.00")
            ]),
        ),
        (
            "supplierInvoice",
            fimport,
            json!([part("purchase", m.achat, ip, "100.00", "8.10")]),
        ),
    ] {
        let i = ignoree(&v, kind, id);
        assert_eq!(i["reason"], "redeferral_required", "{kind} {id} : {i}");
        assert!(i["label"].as_str().is_some_and(|l| !l.is_empty()), "{i}");
        assert_eq!(i["toReverse"], attendu, "{kind} {id} : {i}");
    }
    // Rien à confirmer : 200, rien d'écrit, le signalement reste servi.
    let avant_post = empreinte_des_livres(&m).await;
    let (s, b) = confirmer(&m, 2029, &v["proposal"]["fingerprint"]).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(empreinte_des_livres(&m).await, avant_post);
    let relu = transition(&m, 2029).await;
    assert_eq!(relu["posted"], Value::Null, "{relu}");
    assert_eq!(relu["proposal"]["ignored"], v["proposal"]["ignored"]);
}

/// AC-10 (b, c) — le signalement **figé à la confirmation** : une autre pièce à
/// corriger dans l'année (facture de 2028, convenu, ouverte) ; la transition de
/// 2029 confirmée, l'audit `vat_transition.posted` porte `label` et `toReverse`
/// de la pièce signalée, et `GET` sert `posted.redeferrals[]` à l'identique, y
/// compris après un paiement de la pièce (relu, non recalculé).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn signalement_fige_a_la_confirmation(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let a = facture_1081(&m, "2027-03-10").await;
    transitionner(&m, 2028).await;
    let b = facture_1081(&m, "2028-03-10").await;
    en_2029(&m);
    let v = transition(&m, 2029).await;
    assert_eq!(v["proposal"]["pieces"][0]["id"], b, "{v}");
    let signal = ignoree(&v, "invoice", a).clone();
    assert_eq!(
        signal["toReverse"],
        json!([part(
            "sale",
            m.normal,
            Some(m.c.tva_due),
            "1000.00",
            "81.00"
        )])
    );
    let t = transitionner(&m, 2029).await;
    assert_eq!(t["posted"]["redeferrals"], json!([signal]), "{t}");
    // (c) L'audit.
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE company_id = ? \
         AND action = 'vat_transition.posted' AND entity_id = 2029",
    )
    .bind(m.c.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let audit: Vec<&Value> = details["ignored"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["reason"] == "redeferral_required")
        .collect();
    assert_eq!(audit, vec![&signal], "{details}");
    // (b) Relu après un paiement de la pièce : les montants de la confirmation.
    regle(&m, a, "540.50", "2029-03-10").await;
    let relu = transition(&m, 2029).await;
    assert_eq!(relu["posted"]["redeferrals"], json!([signal]), "{relu}");
}

/// Revue P1 (M-3) — un encaissement de 2027 (reçu) annulé **après** la transition
/// reçu → convenu de 2028 : l'annulation, datée de l'encaissement, rend 40,50 au
/// différé, que la transition avait déjà sortis pour l'autre moitié seulement.
/// La TVA de la moitié rendue n'est plus déclarée nulle part. L'annulation n'est
/// pas refusée ; elle avertit (montant, période de la transition) ; la
/// concordance de 2028 montre l'écart (`remaining_after_transition`) ; la
/// transition de 2029 signale la pièce `redeferral_required` pour la part
/// déclarée en 2028 (40,50 / 500), non `already_deferred`.
/// `taxDue` au centime, à la main : 2027/2 +40,50 (encaissement) puis 0 après
/// l'annulation ; 2028/1 +40,50 (transition) ; total déclaré 40,50 pour 81 dus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn encaissement_annule_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let f = facture_1081(&m, "2027-03-10").await;
    let r = regle(&m, f, "540.50", "2027-04-10").await;
    assert_eq!(par_periode(&m).await, attendu(&[((2027, 2), dec!(40.50))]));
    transitionner(&m, 2028).await;
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2027, 2), dec!(40.50)), ((2028, 1), dec!(40.50))])
    );
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{f}/settlements")).await;
    let sid = liste
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["journalEntryId"] == r["journalEntryId"])
        .map(|s| s["id"].as_i64().unwrap())
        .expect("l'encaissement");
    let (s, c) = post(
        &m.c,
        &format!("/api/v1/invoices/{f}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "annulation admise : {c}");
    assert_eq!(solde(&m, m.dif).await, dec!(-40.50));
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(40.50))]));
    assert_eq!(
        c["warnings"],
        json!([{ "code": "VAT_DEFERRED_RESTORED_AFTER_TRANSITION",
            "details": { "tax": "40.50", "year": 2028, "period": 1, "side": "sale" } }]),
        "{c}"
    );
    // La concordance de 2028/1 (convenu) : l'écart, nommé.
    let (s, k) = get(&m.c, "/api/v1/vat-periods/2028/1/concordance").await;
    assert_eq!(s, 200, "{k}");
    let bloc = &k["deferredAccounts"];
    assert_eq!(bloc["status"], "discrepancies", "{bloc}");
    let ecarts = bloc["discrepancies"].as_array().unwrap();
    assert_eq!(ecarts.len(), 1, "{bloc}");
    assert_eq!(ecarts[0]["kind"], "remaining_after_transition", "{bloc}");
    assert_eq!(dec_de(&ecarts[0]["amount"]), dec!(40.50), "{bloc}");
    assert_eq!(ecarts[0]["pieces"][0]["id"], f, "{bloc}");
    let differe = bloc["accounts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["accountId"] == m.dif)
        .expect("le compte différé");
    assert_eq!(
        (
            dec_de(&differe["balance"]),
            dec_de(&differe["openPieces"]),
            dec_de(&differe["difference"])
        ),
        (dec!(40.50), Z, dec!(40.50)),
        "{bloc}"
    );
    // 2029 : signalée pour la part déclarée en 2028.
    en_2029(&m);
    let v = transition(&m, 2029).await;
    let i = ignoree(&v, "invoice", f);
    assert_eq!(i["reason"], "redeferral_required", "{i}");
    assert_eq!(
        i["toReverse"],
        json!([part("sale", m.normal, Some(m.c.tva_due), "500.00", "40.50")]),
        "{i}"
    );
}

/// Revue P2 de 87-6a2 (L-3) — deux encaissements d'avant la transition, annulés
/// l'un après l'autre après elle : chaque avertissement donne la TVA que **cette**
/// annulation remet au différé, non tout le reste différé de la pièce. À la main,
/// facture 1 081 (81 de TVA) : 216,20 (un cinquième) → 16,20 ; 324,30 (trois
/// dixièmes) → 24,30 ; la transition de 2028 déclare le reste, 40,50.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_encaissements_annules_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let f = facture_1081(&m, "2027-03-10").await;
    let un = regle(&m, f, "216.20", "2027-04-10").await;
    let deux = regle(&m, f, "324.30", "2027-04-20").await;
    transitionner(&m, 2028).await;
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2027, 2), dec!(40.50)), ((2028, 1), dec!(40.50))])
    );
    assert_eq!(solde(&m, m.dif).await, Z);
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{f}/settlements")).await;
    for (reglement, remise, en_2027, differe) in [
        (&un, "16.20", dec!(24.30), dec!(-16.20)),
        (&deux, "24.30", Z, dec!(-40.50)),
    ] {
        let sid = liste
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["journalEntryId"] == reglement["journalEntryId"])
            .map(|s| s["id"].as_i64().unwrap())
            .expect("l'encaissement");
        let (s, c) = post(
            &m.c,
            &format!("/api/v1/invoices/{f}/settlements/{sid}/cancel"),
            json!({}),
        )
        .await;
        assert_eq!(s, 200, "{c}");
        assert_eq!(
            c["warnings"],
            json!([{ "code": "VAT_DEFERRED_RESTORED_AFTER_TRANSITION",
                "details": { "tax": remise, "year": 2028, "period": 1, "side": "sale" } }]),
            "{c}"
        );
        assert_eq!(solde(&m, m.dif).await, differe);
        let attendus: Vec<((i32, u32), Decimal)> = [((2027, 2), en_2027), ((2028, 1), dec!(40.50))]
            .into_iter()
            .filter(|(_, x)| *x != Z)
            .collect();
        assert_eq!(par_periode(&m).await, attendu(&attendus));
        // Revue P2 (L-3) : l'écart de la concordance de 2028/1 suit le cumul.
        ecart_apres_transition(&m, f, -differe).await;
    }
    // 2029 : la pièce est signalée pour toute la part déclarée en 2028.
    en_2029(&m);
    let v = transition(&m, 2029).await;
    let i = ignoree(&v, "invoice", f);
    assert_eq!(i["reason"], "redeferral_required", "{i}");
    assert_eq!(
        i["toReverse"],
        json!([part("sale", m.normal, Some(m.c.tva_due), "500.00", "40.50")]),
        "{i}"
    );
    // Revue P3 (M-1) — la facture ré-ouverte, réglée en 2028 : les 40,50 remis au
    // différé sont comptés à la période du règlement (2028/2) ; 81 en tout.
    regle(&m, f, "1081.00", "2028-05-10").await;
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2028, 1), dec!(40.50)), ((2028, 2), dec!(40.50))])
    );
}

/// La concordance de 2028/1 : un seul écart, `remaining_after_transition`, du
/// montant `attendu`, sur la seule pièce `piece`.
async fn ecart_apres_transition(m: &M, piece: i64, attendu: Decimal) {
    let (s, k) = get(&m.c, "/api/v1/vat-periods/2028/1/concordance").await;
    assert_eq!(s, 200, "{k}");
    let ecarts = k["deferredAccounts"]["discrepancies"].as_array().unwrap();
    assert_eq!(ecarts.len(), 1, "{k}");
    assert_eq!(ecarts[0]["kind"], "remaining_after_transition", "{k}");
    assert_eq!(dec_de(&ecarts[0]["amount"]).abs(), attendu, "{k}");
    assert_eq!(ecarts[0]["pieces"][0]["id"], piece, "{k}");
}

/// Revalide une facture fournisseur au brouillon ; rend la réponse.
async fn revalider_fournisseur(m: &M, f: i64) -> Value {
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{f}")).await;
    let (s, v) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{f}/validate"),
        json!({ "version": fiche["version"] }),
    )
    .await;
    assert_eq!(s, 200, "revalidation : {v}");
    v
}

/// Revue P2 (M-1) — une facture de 2027 dont le différé est illisible (sa ligne
/// d'impôt différé posée sur un compte sans rôle) : la transition de 2028 l'ignore
/// (`inconsistent_remaining`) et transitionne l'autre. Dévalidée puis revalidée
/// après elle (le geste que conseille le refus de règlement), elle remet 81 au
/// différé, que 2028 ne compte pas : la validation passe et avertit, l'audit porte
/// l'avertissement, la concordance montre l'écart. Avant la transition, la même
/// validation n'avertit de rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn piece_ignoree_revalidee_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let f = facture_1081(&m, "2027-03-10").await;
    facture_1081(&m, "2027-03-11").await;
    let sans_role = compte_libre(&m, "2208", "Compte fictif sans rôle", "Liability").await;
    let illisible = || async {
        sqlx::query(
            "UPDATE journal_entry_lines jel JOIN invoices i ON i.journal_entry_id = jel.entry_id \
             SET jel.account_id = ? WHERE i.id = ? AND jel.vat_role = 'tax_deferred'",
        )
        .bind(sans_role)
        .bind(f)
        .execute(&pool)
        .await
        .unwrap();
    };
    illisible().await;
    let (s, r) = devalider(&m, f).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = post(&m.c, &format!("/api/v1/invoices/{f}/validate"), json!({})).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["warnings"], json!([]), "aucune transition passée : {r}");
    illisible().await;
    let v = transition(&m, 2028).await;
    assert_eq!(
        ignoree(&v, "invoice", f)["reason"],
        "inconsistent_remaining",
        "{v}"
    );
    transitionner(&m, 2028).await;
    let (s, r) = devalider(&m, f).await;
    assert_eq!(s, 200, "la transition ne l'a pas reprise : {r}");
    let (s, r) = post(&m.c, &format!("/api/v1/invoices/{f}/validate"), json!({})).await;
    assert_eq!(s, 200, "{r}");
    let avertissement = json!([{ "code": "VAT_DEFERRED_RESTORED_AFTER_TRANSITION",
        "details": { "tax": "81.00", "year": 2028, "period": 1, "side": "sale" } }]);
    assert_eq!(r["warnings"], avertissement, "{r}");
    let audit: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'invoice.validated' \
         AND entity_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(f)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audit["vatWarnings"], avertissement, "{audit}");
    // Seule l'autre facture est déclarée : 81 en 2028/1, 81 restés au différé.
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(81.00))]));
    assert_eq!(solde(&m, m.dif).await, dec!(-81.00));
    ecart_apres_transition(&m, f, dec!(81.00)).await;
    // Revue P3 (L-3) — une facture saine de 2028 (convenu), validée après la
    // transition : aucun avertissement ; ses 81 vont en 2028/1.
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": "2028-02-10",
            "lines": [ligne(m.normal, "1000", "8.1")] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let saine = b["id"].as_i64().unwrap();
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{saine}/validate"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["warnings"], json!([]), "pièce saine : {r}");
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(162.00))]));
    // Revue P3 (M-1) — la suite de l'avertissement : la TVA n'est pas perdue, le
    // règlement de 2028 la compte, à la période du règlement (2028/2), non en 2028/1.
    regle(&m, f, "1081.00", "2028-05-10").await;
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2028, 1), dec!(162.00)), ((2028, 2), dec!(81.00))])
    );
}

/// Revue P3 (L-5, M-1) — modes alternés (2027 reçu, 2028 convenu, 2029 reçu) : une
/// facture de 2027 validée en 2029, après la transition de 2028, avertit pour
/// 2028/1 ; son règlement de 2029 compte ses 81 à la période du règlement (2029/2),
/// non en 2028.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn piece_de_2027_validee_en_2029_modes_alternes(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    facture_1081(&m, "2027-03-11").await;
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": "2027-03-10",
            "lines": [ligne(m.normal, "1000", "8.1")] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let f = b["id"].as_i64().unwrap();
    transitionner(&m, 2028).await;
    en_2029(&m);
    let (s, r) = post(&m.c, &format!("/api/v1/invoices/{f}/validate"), json!({})).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["warnings"],
        json!([{ "code": "VAT_DEFERRED_RESTORED_AFTER_TRANSITION",
            "details": { "tax": "81.00", "year": 2028, "period": 1, "side": "sale" } }]),
        "{r}"
    );
    regle(&m, f, "1081.00", "2029-05-10").await;
    // Revue P4 (L-3) : le différé revient à zéro, et seul 2029/2 porte la TVA.
    assert_eq!(solde(&m, m.dif).await, Z);
    for p in [1, 3, 4] {
        assert_eq!(
            total_au_formulaire(&m, "taxDue", &[(2029, p)]).await,
            Z,
            "2029/{p}"
        );
    }
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(81.00))]));
    assert_eq!(
        total_au_formulaire(&m, "taxDue", &[(2029, 2)]).await,
        dec!(81.00)
    );
}

/// Revue P3 (L-1) — la lecture qui compose l'avertissement échoue **dans** les
/// transactions de l'annulation et de la validation (la ligne `vat_years` de 2029
/// rendue illisible par un horodatage nul ; ces gestes de 2027 ne la lisent pas
/// autrement) : les
/// deux gestes aboutissent, sans avertissement, et le journal le dit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lecture_impossible_ni_annulation_ni_validation_n_echouent(pool: MySqlPool) {
    use common::capture_trace::CaptureTrace;
    let m = monter_2029(&pool).await;
    let f = facture_1081(&m, "2027-03-10").await;
    let r = regle(&m, f, "540.50", "2027-04-10").await;
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": "2027-03-12",
            "lines": [ligne(m.normal, "1000", "8.1")] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let g = b["id"].as_i64().unwrap();
    transitionner(&m, 2028).await;
    let mut conn = pool.acquire().await.unwrap();
    sqlx::query("SET SESSION sql_mode = ''")
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE vat_years SET created_at = '0000-00-00 00:00:00' \
         WHERE company_id = ? AND year = 2029",
    )
    .bind(m.c.seeded.company_id)
    .execute(&mut *conn)
    .await
    .unwrap();
    drop(conn);
    let capture = CaptureTrace::installer();
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{f}/settlements")).await;
    let sid = liste
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["journalEntryId"] == r["journalEntryId"])
        .map(|s| s["id"].as_i64().unwrap())
        .expect("l'encaissement");
    let (s, c) = post(
        &m.c,
        &format!("/api/v1/invoices/{f}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "annulation : {c}");
    assert_eq!(c["warnings"], json!([]), "{c}");
    let (s, v) = post(&m.c, &format!("/api/v1/invoices/{g}/validate"), json!({})).await;
    assert_eq!(s, 200, "validation : {v}");
    assert_eq!(v["warnings"], json!([]), "{v}");
    // Une trace par geste.
    let traces = capture
        .evenements()
        .iter()
        .filter(|e| {
            e.starts_with("WARN") && e.contains("lecture impossible") && e.contains("entry_id=")
        })
        .count();
    assert_eq!(traces, 2, "{:?}", capture.evenements());
    // Les deux gestes sont écrits : 40,50 rendus au différé, 81 portés par g.
    assert_eq!(solde(&m, m.dif).await, dec!(-121.50));
    let (_, fiche) = get(&m.c, &format!("/api/v1/invoices/{g}")).await;
    assert_eq!(fiche["status"], "validated", "{fiche}");
}

/// Revue P2 (M-1) — le côté fournisseur : une facture de 2027 validée **après** la
/// transition de 2028 (qui ne l'a donc pas reprise) porte 81 d'impôt préalable au
/// différé : la validation passe et avertit. Puis (L-5) la même lecture rendue
/// impossible (table renommée) ne rend aucun avertissement, et aucune erreur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn achat_revalide_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    facture_1081(&m, "2027-03-11").await;
    let f = facture_fournisseur(&m, "2027-03-10").await;
    let (s, b) = brouillon_fournisseur(&m, f).await;
    assert_eq!(s, 200, "{b}");
    transitionner(&m, 2028).await;
    let v = revalider_fournisseur(&m, f).await;
    assert_eq!(
        v["warnings"],
        json!([{ "code": "VAT_DEFERRED_RESTORED_AFTER_TRANSITION",
            "details": { "tax": "81.00", "year": 2028, "period": 1, "side": "purchase" } }]),
        "{v}"
    );
    assert_eq!(solde(&m, m.dif_achat).await, dec!(81.00));
    ecart_apres_transition(&m, f, dec!(81.00)).await;
    // Revue P3 (L-2) — l'audit de la validation porte l'avertissement.
    let audit: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'supplier_invoice.validated' \
         AND entity_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(f)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audit["vatWarnings"], v["warnings"], "{audit}");
    // Revue P3 (M-1) — le paiement de 2028 compte l'impôt préalable à sa période.
    payer(&m, f, "2028-05-10").await;
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2028, 2), dec!(81.00))])
    );
    let ecriture: i64 =
        sqlx::query_scalar("SELECT purchase_journal_entry_id FROM supplier_invoices WHERE id = ?")
            .bind(f)
            .fetch_one(&pool)
            .await
            .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    for lisible in [true, false] {
        if !lisible {
            sqlx::query("RENAME TABLE vat_registrations TO vat_registrations_absente")
                .execute(&pool)
                .await
                .unwrap();
        }
        let remis = kesh_db::repositories::vat_mode_transitions::signaler_differe_remis_in(
            &mut conn,
            m.c.seeded.company_id,
            kesh_db::repositories::vat_mode_transitions::COTES_FOURNISSEUR,
            ecriture,
            chrono::NaiveDate::from_ymd_opt(2027, 3, 10).unwrap(),
        )
        .await;
        let montants: Vec<Decimal> = remis.iter().map(|r| r.tax).collect();
        assert_eq!(
            montants,
            if lisible { vec![dec!(81.00)] } else { vec![] },
            "lisible : {lisible}"
        );
    }
}

// ---------------------------------------------------------------------------
// Story 87-6a1 (AC-9) — fin d'assujettissement avec des factures ouvertes (A-1)
// ---------------------------------------------------------------------------

/// Un compte du grand livre créé pour le test.
async fn compte_libre(m: &M, numero: &str, nom: &str, genre: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(m.c.seeded.company_id)
    .bind(numero)
    .bind(nom)
    .bind(genre)
    .fetch_one(&m.c.pool)
    .await
    .unwrap()
}

/// Une transaction bancaire importée sur `banque` (dépôt de la route d'import), au
/// nom du client du montage (le rapprochement d'un encaissement partiel le compare).
async fn transaction_bancaire(m: &M, banque: i64, montant: Decimal, le: &str) -> i64 {
    use kesh_db::entities::{BankImportSourceFormat, NewBankImport, NewBankTransaction};
    let jour = chrono::NaiveDate::parse_from_str(le, "%Y-%m-%d").unwrap();
    let cle = format!("{banque}-{montant}-{le}");
    let empreinte = format!("{:0>64}", cle.replace(['-', '.'], ""));
    let mut tx = m.c.pool.begin().await.unwrap();
    let (_, txs) = kesh_db::repositories::bank_imports::create_with_transactions(
        &mut tx,
        NewBankImport {
            company_id: m.c.seeded.company_id,
            bank_account_id: banque,
            filename: "releve.xml".into(),
            file_hash: empreinte,
            source_format: BankImportSourceFormat::Camt053V04,
            statement_id: Some(format!("FIN-{cle}")),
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
            amount: montant,
            currency: "CHF".into(),
            reference: None,
            details: "Mouvement fictif".into(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: Some("Client fictif SA".into()),
            counterparty_email: None,
            provider_type: None,
        }],
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    txs[0].id
}

/// Une écriture manuelle sans TVA `débit / crédit` du montant ; rend son id.
async fn ecriture_simple(m: &M, le: &str, debit: i64, credit: i64, montant: &str) -> i64 {
    let (s, b) = post(
        &m.c,
        "/api/v1/journal-entries",
        json!({ "entryDate": le, "journal": "OD", "description": "Encaissement fictif",
            "lines": [
                { "accountId": debit, "debit": montant, "credit": "0" },
                { "accountId": credit, "debit": "0", "credit": montant } ] }),
    )
    .await;
    assert!(s == 200 || s == 201, "{b}");
    b["id"].as_i64().unwrap_or_else(|| panic!("écriture : {b}"))
}

/// Le chemin par compte interne de bilan, commun à la fin de l'assujettissement et
/// au passage en TDFN : (1) la facture client `id` et la facture fournisseur `fid`
/// (1 081 chacune) réglées en entier au `dernier_jour` contre une créance et une
/// dette créées pour cela ; (2) l'encaissement et le paiement réels, aux dates
/// `apres`, contre ces comptes, rapprochés. Vérifie que les deux pièces sont
/// payées et que comptes différés et comptes internes reviennent à zéro.
async fn chemin_par_compte_interne(m: &M, id: i64, fid: i64, dernier_jour: &str, apres: [&str; 2]) {
    // (1) Le règlement par compte interne, montant entier, au dernier jour.
    let creance = compte_libre(m, "1099", "Créance fictive après assujettissement", "Asset").await;
    let dette = compte_libre(
        m,
        "2099",
        "Dette fictive après assujettissement",
        "Liability",
    )
    .await;
    let v = version(m, id).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": creance,
            "amount": "1081.00", "settledOn": dernier_jour, "version": v }),
    )
    .await;
    assert!(s == 200 || s == 201, "{r}");
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{fid}/pay"),
        json!({ "settlementType": "internal_account", "accountId": dette,
            "paymentDate": dernier_jour }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    // (2) L'encaissement et le paiement réels, après la fin, rapprochés.
    let ledger = compte_libre(m, "1020", "Banque fictive", "Asset").await;
    let banque = kesh_db::repositories::bank_accounts::create(
        &m.c.pool,
        kesh_db::entities::NewBankAccount {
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
        .bind(ledger)
        .bind(banque)
        .execute(&m.c.pool)
        .await
        .unwrap();
    for (le, debit, credit, montant) in [
        (apres[0], ledger, creance, dec!(1081.00)),
        (apres[1], dette, ledger, dec!(-1081.00)),
    ] {
        let e = ecriture_simple(m, le, debit, credit, "1081.00").await;
        let t = transaction_bancaire(m, banque, montant, le).await;
        let (s, r) = post(
            &m.c,
            &format!("/api/v1/reconciliation/transactions/{t}/link-entry"),
            json!({ "journalEntryId": e }),
        )
        .await;
        assert!(s == 200 || s == 201, "rattachement : {r}");
        let etat: String = sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
            .bind(t)
            .fetch_one(&m.c.pool)
            .await
            .unwrap();
        assert_eq!(etat, "reconciled", "{r}");
    }
    let (_, fiche) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert!(fiche["paidAt"].is_string(), "{fiche}");
    assert_eq!(dec_de(&fiche["amountDue"]), Z, "{fiche}");
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{fid}")).await;
    assert_eq!(fiche["status"], "paid", "{fiche}");
    for compte in [m.dif, m.dif_achat, creance, dette] {
        assert_eq!(solde(m, compte).await, Z, "compte {compte}");
    }
}

/// AC-9 — A-1, le chemin de bout en bout. Société en reçu (2027), inscription
/// close le 30.6.2027, une facture client et une facture fournisseur ouvertes.
/// Le chemin direct, un règlement daté après la fin, est refusé tel qu'il l'est
/// aujourd'hui (`VAT_CODE_NOT_REGISTERED`). Le chemin : (1) régler chaque pièce
/// **pour le montant entier** par un compte interne de bilan (créance ou dette
/// nommée), daté du dernier jour assujetti — le transfert ordinaire passe la TVA
/// différée en TVA due ou en impôt préalable, dans la période qui contient la
/// fin (non déposée, non gelée) ; (2) après la fin, l'encaissement et le paiement
/// réels sur la banque contre le compte interne, hors facture, rapprochés. Dernier
/// décompte juste (2027/2 : 81 de TVA due, 81 d'impôt préalable), comptes
/// différés et comptes internes à zéro, factures payées, aucune ligne codée après
/// la fin, transactions rapprochées.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fin_d_assujettissement_le_chemin_par_compte_interne(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let id = facture_1081(&m, "2027-03-10").await;
    let fid = facture_fournisseur(&m, "2027-04-02").await;
    sqlx::query("UPDATE vat_registrations SET registered_to = '2027-06-30' WHERE company_id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    // Le chemin direct, tel qu'il est : refusé.
    let avant = empreinte_des_livres(&m).await;
    let v = version(&m, id).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": "1081.00", "settledOn": "2027-08-10", "version": v }),
    )
    .await;
    assert_eq!(code_erreur(&r), "VAT_CODE_NOT_REGISTERED", "{s} {r}");
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{fid}/pay"),
        json!({ "settlementType": "internal_account",
            "accountId": m.c.seeded.accounts["1000"], "paymentDate": "2027-08-10" }),
    )
    .await;
    assert_eq!(code_erreur(&r), "VAT_CODE_NOT_REGISTERED", "{s} {r}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
    let (_, agee) = get(&m.c, "/api/v1/reports/aged-receivables").await;
    assert_eq!(dec_de(&agee["totals"]["total"]), dec!(1081), "{agee}");
    chemin_par_compte_interne(&m, id, fid, "2027-06-30", ["2027-08-10", "2027-08-12"]).await;
    assert_eq!(
        total_au_formulaire(&m, "taxDue", &[(2027, 2)]).await,
        dec!(81)
    );
    assert_eq!(
        total_au_formulaire(&m, "inputTax", &[(2027, 2)]).await,
        dec!(81)
    );
    assert_eq!(
        total_au_formulaire(&m, "taxDue", &[(2027, 1)]).await
            + total_au_formulaire(&m, "inputTax", &[(2027, 1)]).await,
        Z
    );
    let codees_apres: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines l JOIN journal_entries e ON e.id = l.entry_id \
         WHERE e.company_id = ? AND e.entry_date > '2027-06-30' AND l.vat_role IS NOT NULL",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(codees_apres, 0);
    // Revue P1 (L-1) — la dernière période assujettie : 1000 de chiffre
    // d'affaires, une fois, et les comptes différés rapprochés.
    let (_, p) = get(&m.c, "/api/v1/vat-periods/2027/2/form").await;
    let chiffre = |box_: i64| {
        p["figures"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["box"] == box_)
            .map(|f| dec_de(&f["amount"]))
            .unwrap_or_else(|| panic!("chiffre {box_} absent : {p}"))
    };
    assert_eq!((chiffre(200), chiffre(299)), (dec!(1000), dec!(1000)));
    let (s, k) = get(&m.c, "/api/v1/vat-periods/2027/2/concordance").await;
    assert_eq!(s, 200, "{k}");
    assert_eq!(k["deferredAccounts"]["status"], "balanced", "{k}");
    // L'effet à dire : payée, la facture ne figure plus aux créances ouvertes.
    let (_, agee) = get(&m.c, "/api/v1/reports/aged-receivables").await;
    assert_eq!(dec_de(&agee["totals"]["total"]), Z, "{agee}");
}

/// Une pièce **en attente** (écrite en contre-prestations reçues, 2027) face à
/// 2028 en TDFN : règlement, escompte, perte de la facture client, paiement de la
/// facture fournisseur refusés, rien d'écrit, et une phrase propre qui dit la
/// marche à suivre — que les codes soient valables en méthode effective seulement
/// (`VAT_CODE_NOT_VALID_FOR_METHOD`, ceux du jeu suisse) ou pour les trois
/// méthodes (`VAT_TAX_LINE_NOT_ALLOWED`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_piece_en_attente_ne_se_regle_ni_ne_se_solde_en_tdfn(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let id = facture_1081(&m, "2027-11-10").await;
    let fid = facture_fournisseur(&m, "2027-11-12").await;
    passer_en_tdfn(&pool, cid, 2028).await;
    for code_attendu in ["VAT_TAX_LINE_NOT_ALLOWED", "VAT_CODE_NOT_VALID_FOR_METHOD"] {
        if code_attendu == "VAT_CODE_NOT_VALID_FOR_METHOD" {
            codes_imposables_en_effective_seule(&pool, cid).await;
        }
        let avant = empreinte_des_livres(&m).await;
        let v = version(&m, id).await;
        let reglement = post(
            &m.c,
            &format!("/api/v1/invoices/{id}/settlements"),
            json!({ "settlementType": "internal_account",
                "accountId": m.c.seeded.accounts["1000"], "amount": "1081.00",
                "settledOn": "2028-02-10", "version": v }),
        )
        .await;
        let paiement = post(
            &m.c,
            &format!("/api/v1/supplier-invoices/{fid}/pay"),
            json!({ "settlementType": "internal_account",
                "accountId": m.c.seeded.accounts["1000"], "paymentDate": "2028-02-10" }),
        )
        .await;
        for (geste, (s, r)) in [
            ("règlement", reglement),
            ("escompte", solder(&m, id, "discount", "2028-02-10").await),
            ("perte", solder(&m, id, "bad_debt", "2028-02-10").await),
            ("paiement", paiement),
        ] {
            assert_eq!((s, code_erreur(&r)), (400, code_attendu), "{geste} : {r}");
            assert_eq!(
                r["error"]["details"]["reason"], "deferred_document",
                "{geste} : {r}"
            );
            let phrase = message_fr(&r);
            assert!(
                phrase.starts_with("Cette facture a été écrite en contre-prestations reçues")
                    && phrase.contains("Limites connues des contre-prestations reçues"),
                "{geste} : {phrase}"
            );
        }
        assert_eq!(empreinte_des_livres(&m).await, avant, "rien d'écrit");
    }
}

/// Ce qui **passe** en 2028 en TDFN : l'escompte d'une facture écrite au convenu
/// (sans TVA en attente), sans code et avec l'avertissement `sale_method_differs` ;
/// le règlement et l'escompte d'une exportation écrite au reçu (aucune TVA, code
/// valable pour les trois méthodes), sans refus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn en_tdfn_passent_le_convenu_et_la_facture_sans_tva(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let convenu = facture_1081(&m, "2026-11-10").await;
    let reglee = facture(&m, "2027-11-10", vec![ligne(m.export, "100", "0")]).await;
    let soldee = facture(&m, "2027-11-11", vec![ligne(m.export, "100", "0")]).await;
    codes_imposables_en_effective_seule(&pool, cid).await;
    passer_en_tdfn(&pool, cid, 2028).await;
    let (s, r) = solder(&m, convenu, "discount", "2028-02-10").await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        r["warnings"][0]["details"]["reason"], "sale_method_differs",
        "{r}"
    );
    let l = lignes(&m, r["journalEntryId"].as_i64().unwrap()).await;
    assert!(l.iter().all(|x| x.3.is_none()), "{l:?}");
    assert!(
        l.iter().any(|x| x.0 == m.c.tva_due && x.1 == dec!(81)),
        "la TVA de la vente est corrigée, sans code : {l:?}"
    );
    regle(&m, reglee, "100", "2028-02-10").await;
    let (s, r) = solder(&m, soldee, "discount", "2028-02-10").await;
    assert_eq!(s, 200, "{r}");
    for id in [reglee, soldee] {
        let (_, fiche) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
        assert!(fiche["paidAt"].is_string(), "{fiche}");
    }
}

/// La marche à suivre du refus ci-dessus, au passage de la méthode effective au
/// reçu (2027) à la TDFN (2028) : le chemin de la fin d'assujettissement, daté du
/// 31 décembre 2027 — la TVA passe au dernier décompte effectif (81 de TVA due, 81
/// d'impôt préalable), l'argent de 2028 n'écrit aucune ligne de TVA.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn passage_en_tdfn_le_chemin_par_compte_interne(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let id = facture_1081(&m, "2027-11-10").await;
    let fid = facture_fournisseur(&m, "2027-11-12").await;
    codes_imposables_en_effective_seule(&pool, cid).await;
    passer_en_tdfn(&pool, cid, 2028).await;
    chemin_par_compte_interne(&m, id, fid, "2027-12-31", ["2028-02-10", "2028-02-12"]).await;
    for champ in ["taxDue", "inputTax"] {
        assert_eq!(
            total_au_formulaire(&m, champ, &[(2027, 4)]).await,
            dec!(81),
            "{champ}"
        );
    }
    let codees_en_tdfn: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines l JOIN journal_entries e ON e.id = l.entry_id \
         WHERE e.company_id = ? AND e.entry_date > '2027-12-31' AND l.vat_role IS NOT NULL",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(codees_en_tdfn, 0);
    let (s, k) = get(&m.c, "/api/v1/vat-periods/2027/4/concordance").await;
    assert_eq!(s, 200, "{k}");
    assert_eq!(k["deferredAccounts"]["status"], "balanced", "{k}");
}

/// AC-9 — les conditions du chemin : le règlement par compte interne au dernier
/// jour assujetti est refusé si les écritures sont verrouillées à cette date
/// (`PERIOD_LOCKED`) ou si le décompte de la période qui la contient est déposé
/// (`VAT_PERIOD_FILED` : le rectificatif est l'issue) ; rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fin_d_assujettissement_le_chemin_ferme_par_un_gel(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    common::xml_tva::uid_valide(&pool, cid).await;
    let id = facture_1081(&m, "2027-03-10").await;
    let fid = facture_fournisseur(&m, "2027-04-02").await;
    sqlx::query("UPDATE vat_registrations SET registered_to = '2027-06-30' WHERE company_id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let refuses = async |attendu: &str| {
        let avant = empreinte_des_livres(&m).await;
        let v = version(&m, id).await;
        let (s, r) = post(
            &m.c,
            &format!("/api/v1/invoices/{id}/settlements"),
            json!({ "settlementType": "internal_account",
                "accountId": m.c.seeded.accounts["1000"], "amount": "1081.00",
                "settledOn": "2027-06-30", "version": v }),
        )
        .await;
        assert_eq!(code_erreur(&r), attendu, "client : {s} {r}");
        let (s, r) = post(
            &m.c,
            &format!("/api/v1/supplier-invoices/{fid}/pay"),
            json!({ "settlementType": "internal_account",
                "accountId": m.c.seeded.accounts["1000"], "paymentDate": "2027-06-30" }),
        )
        .await;
        assert_eq!(code_erreur(&r), attendu, "fournisseur : {s} {r}");
        assert_eq!(empreinte_des_livres(&m).await, avant);
    };
    sqlx::query("UPDATE companies SET books_locked_through = '2027-06-30' WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    refuses("PERIOD_LOCKED").await;
    sqlx::query("UPDATE companies SET books_locked_through = NULL WHERE id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = post(
        &m.c,
        "/api/v1/vat-returns",
        json!({ "year": 2027, "period": 2 }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let rid = b["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{rid}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    refuses("VAT_PERIOD_FILED").await;
}

// ---------------------------------------------------------------------------
// Story 87-6a1 (AC-1, AC-8) — le compte différé par la route des comptes
// ---------------------------------------------------------------------------

/// `PUT /api/v1/accounts/{id}` (full-replace) : nom, type et version relus ; le
/// rôle, l'imputabilité et, au besoin, le parent donnés.
async fn modifier_compte(
    m: &M,
    id: i64,
    role: Value,
    postable: bool,
    parent: Option<i64>,
) -> (u16, Value) {
    let a = kesh_db::repositories::accounts::find_by_id(&m.c.pool, id)
        .await
        .unwrap()
        .unwrap();
    let mut corps = json!({ "name": a.name, "accountType": a.account_type, "role": role,
        "postable": postable, "version": a.version });
    if let Some(p) = parent {
        corps["parentId"] = json!(p);
    }
    envoyer(
        &m.c,
        reqwest::Method::PUT,
        &format!("/api/v1/accounts/{id}"),
        corps,
    )
    .await
}

/// AC-1 — `wrong_side` de bout en bout : le rôle différé retiré du compte 2201 par
/// la route des comptes, le règlement d'une facture écrite en reçu est refusé
/// (`VAT_DEFERRED_BALANCE_INCONSISTENT`, motif `wrong_side`) avec le remède du
/// Plan comptable, rien d'écrit ; le rôle rendu par la même route, il passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_differe_sans_son_role_puis_rendu(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-03-10").await;
    let (s, r) = modifier_compte(&m, m.dif, Value::Null, true, None).await;
    assert_eq!(s, 200, "{r}");
    let avant = empreinte_des_livres(&m).await;
    let v = version(&m, id).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": "540.50", "settledOn": "2027-04-10", "version": v }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_DEFERRED_BALANCE_INCONSISTENT"),
        "{r}"
    );
    assert_eq!(r["error"]["details"]["reason"], "wrong_side", "{r}");
    let message = r["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("Plan comptable") && !message.contains("attributs de ligne"),
        "{message}"
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
    let (s, r) = modifier_compte(&m, m.dif, json!("VatPayableDeferred"), true, None).await;
    assert_eq!(s, 200, "{r}");
    regle(&m, id, "540.50", "2027-04-10").await;
    assert_eq!(solde(&m, m.dif).await, dec!(-40.50));
}

/// Un règlement de `montant` au 10.4.2027 qui doit être refusé
/// `VAT_DEFERRED_BALANCE_INCONSISTENT` pour `motif` ; rend le message.
async fn reglement_refuse(m: &M, id: i64, montant: &str, motif: &str) -> String {
    let v = version(m, id).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": montant, "settledOn": "2027-04-10", "version": v }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_DEFERRED_BALANCE_INCONSISTENT"),
        "{r}"
    );
    assert_eq!(r["error"]["details"]["reason"], motif, "{r}");
    r["error"]["message"].as_str().unwrap().to_string()
}

/// Dévalide puis revalide une facture client, les deux gestes admis.
async fn devalider_puis_revalider(m: &M, id: i64) {
    let (s, r) = devalider(m, id).await;
    assert_eq!(s, 200, "dévalidation : {r}");
    let (s, r) = post(&m.c, &format!("/api/v1/invoices/{id}/validate"), json!({})).await;
    assert_eq!(s, 200, "revalidation : {r}");
}

/// Revue P1 de 87-6a1 (M-2) et de 87-6a2 (M-1) — le geste que conseillent les
/// textes de `VAT_DEFERRED_BALANCE_INCONSISTENT` d'une facture client (hors
/// `wrong_side` et `grouped_settlement`, qui ont le leur), joué jusqu'au bout :
/// (a) `tax_without_base` (la base différée de l'écriture de vente recodée en
/// `base`) : dévalider, revalider, régler la moitié ; (b)
/// `several_deferred_accounts` (un second compte porte le rôle, la ligne d'impôt
/// différé scindée sur lui) : le rôle retiré du second par le Plan comptable, puis
/// dévalider, revalider, régler la moitié. Chaque fois : 40,50 déclarés en 2027/2
/// (81 en tout, à la main), 40,50 restant au différé par facture, rien sur le
/// second compte, la concordance de 2027/2 équilibrée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn differe_incoherent_le_geste_conseille_jusqu_au_bout(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    // (a) Impôt différé sans base différée.
    let a = facture_1081(&m, "2027-03-10").await;
    sqlx::query(
        "UPDATE journal_entry_lines jel JOIN invoices i ON i.journal_entry_id = jel.entry_id \
         SET jel.vat_role = 'base' WHERE i.id = ? AND jel.vat_role = 'base_deferred'",
    )
    .bind(a)
    .execute(&pool)
    .await
    .unwrap();
    // Le motif ne se juge qu'au dernier règlement (`calculer_transfert`).
    let message = reglement_refuse(&m, a, "1081.00", "tax_without_base").await;
    assert!(
        message.contains("dévalidez-la puis revalidez-la"),
        "{message}"
    );
    devalider_puis_revalider(&m, a).await;
    regle(&m, a, "540.50", "2027-04-10").await;
    assert_eq!(solde(&m, m.dif).await, dec!(-40.50));
    assert_eq!(par_periode(&m).await, attendu(&[((2027, 2), dec!(40.50))]));
    // (b) Deux comptes au rôle de TVA due sur créances ouvertes.
    let b = facture_1081(&m, "2027-03-11").await;
    let second = compte(&pool, cid, "2202", "Liability", "VatPayableDeferred").await;
    let ligne_tva: i64 = sqlx::query_scalar(
        "SELECT jel.id FROM journal_entry_lines jel JOIN invoices i \
         ON i.journal_entry_id = jel.entry_id WHERE i.id = ? AND jel.vat_role = 'tax_deferred'",
    )
    .bind(b)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE journal_entry_lines SET credit = 41.00 WHERE id = ?")
        .bind(ligne_tva)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group) \
         SELECT entry_id, ?, 99, 0, 40.00, vat_code_id, vat_role, vat_group \
         FROM journal_entry_lines WHERE id = ?",
    )
    .bind(second)
    .bind(ligne_tva)
    .execute(&pool)
    .await
    .unwrap();
    let message = reglement_refuse(&m, b, "540.50", "several_deferred_accounts").await;
    assert!(
        message
            .contains("gardez ce rôle au compte qui porte la TVA différée de vos autres factures")
            && message.contains("revalidez-la"),
        "{message}"
    );
    let (s, r) = modifier_compte(&m, second, Value::Null, true, None).await;
    assert_eq!(s, 200, "{r}");
    devalider_puis_revalider(&m, b).await;
    regle(&m, b, "540.50", "2027-04-10").await;
    assert_eq!(solde(&m, m.dif).await, dec!(-81.00));
    assert_eq!(solde(&m, second).await, Z);
    assert_eq!(par_periode(&m).await, attendu(&[((2027, 2), dec!(81.00))]));
    let (s, k) = get(&m.c, "/api/v1/vat-periods/2027/2/concordance").await;
    assert_eq!(s, 200, "{k}");
    assert_eq!(k["deferredAccounts"]["status"], "balanced", "{k}");
}

/// Revue P1 de 87-6a1 (M-2) et de 87-6a2 (M-1) — le même geste pour une facture
/// fournisseur (`tax_without_base`, la base différée de l'écriture d'achat recodée
/// en `base`) : repasser en brouillon, revalider, payer ; 81 d'impôt préalable en
/// 2027/2, à la main, le différé d'achat à zéro, la concordance équilibrée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn differe_incoherent_fournisseur_le_geste_conseille_jusqu_au_bout(pool: MySqlPool) {
    let m = monter(&pool).await;
    let f = facture_fournisseur(&m, "2027-03-10").await;
    sqlx::query(
        "UPDATE journal_entry_lines jel JOIN supplier_invoices si \
         ON si.purchase_journal_entry_id = jel.entry_id SET jel.vat_role = 'base' \
         WHERE si.id = ? AND jel.vat_role = 'base_deferred'",
    )
    .bind(f)
    .execute(&pool)
    .await
    .unwrap();
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{f}/pay"),
        json!({ "settlementType": "internal_account",
            "accountId": m.c.seeded.accounts["1000"], "paymentDate": "2027-04-10" }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_DEFERRED_BALANCE_INCONSISTENT"),
        "{r}"
    );
    assert_eq!(r["error"]["details"]["reason"], "tax_without_base", "{r}");
    let message = r["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("repassez-la en brouillon puis revalidez-la"),
        "{message}"
    );
    let (s, b) = brouillon_fournisseur(&m, f).await;
    assert_eq!(s, 200, "brouillon : {b}");
    revalider_fournisseur(&m, f).await;
    payer(&m, f, "2027-04-10").await;
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2027, 2), dec!(81.00))])
    );
    // Revue P2 (L-1) — `several_deferred_accounts`, le geste jusqu'au bout : le rôle
    // gardé au compte des autres factures, retiré au second, brouillon, revalidation,
    // paiement ; 162 d'impôt préalable en tout.
    let g = facture_fournisseur(&m, "2027-03-11").await;
    let cid = m.c.seeded.company_id;
    let second = compte(&pool, cid, "1172", "Asset", "VatRecoverableDeferred").await;
    let ligne_tva: i64 = sqlx::query_scalar(
        "SELECT jel.id FROM journal_entry_lines jel JOIN supplier_invoices si \
         ON si.purchase_journal_entry_id = jel.entry_id \
         WHERE si.id = ? AND jel.vat_role = 'tax_deferred'",
    )
    .bind(g)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE journal_entry_lines SET debit = 41.00 WHERE id = ?")
        .bind(ligne_tva)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group) \
         SELECT entry_id, ?, 99, 40.00, 0, vat_code_id, vat_role, vat_group \
         FROM journal_entry_lines WHERE id = ?",
    )
    .bind(second)
    .bind(ligne_tva)
    .execute(&pool)
    .await
    .unwrap();
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{g}/pay"),
        json!({ "settlementType": "internal_account",
            "accountId": m.c.seeded.accounts["1000"], "paymentDate": "2027-04-10" }),
    )
    .await;
    assert_eq!(s, 409, "{r}");
    assert_eq!(
        r["error"]["details"]["reason"], "several_deferred_accounts",
        "{r}"
    );
    let message = r["error"]["message"].as_str().unwrap();
    assert!(
        message
            .contains("gardez ce rôle au compte qui porte l'impôt préalable différé de vos autres factures fournisseur")
            && message.contains("repassez-la en brouillon et revalidez-la"),
        "{message}"
    );
    let (s, r) = modifier_compte(&m, second, Value::Null, true, None).await;
    assert_eq!(s, 200, "{r}");
    let (s, b) = brouillon_fournisseur(&m, g).await;
    assert_eq!(s, 200, "brouillon : {b}");
    revalider_fournisseur(&m, g).await;
    payer(&m, g, "2027-04-10").await;
    for c in [m.dif_achat, second] {
        assert_eq!(solde(&m, c).await, Z);
    }
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2027, 2), dec!(162.00))])
    );
    let (s, k) = get(&m.c, "/api/v1/vat-periods/2027/2/concordance").await;
    assert_eq!(s, 200, "{k}");
    assert_eq!(k["deferredAccounts"]["status"], "balanced", "{k}");
}

/// AC-8 — (a) un compte différé mouvementé ne devient pas parent
/// (`ACCOUNT_PARENT_HAS_ENTRIES`) ; (b) décoché « imputable », il porte encore
/// l'encaissement et le paiement fournisseur (`enforce_postable = false`), mais la
/// transition reçu → convenu est refusée à la confirmation (`ACCOUNT_NOT_POSTABLE`,
/// compte nommé), rien d'écrit ; recoché, elle passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_differe_parent_ou_non_imputable(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-03-10").await;
    let fid = facture_fournisseur(&m, "2027-04-02").await;
    let autre = facture_fournisseur(&m, "2027-04-03").await;
    // (a) Parent impossible.
    let enfant = compte_libre(&m, "2209", "Sous-compte fictif", "Liability").await;
    let (s, r) = modifier_compte(&m, enfant, Value::Null, true, Some(m.dif)).await;
    assert_eq!(code_erreur(&r), "ACCOUNT_PARENT_HAS_ENTRIES", "{s} {r}");
    // (b) Décoché « imputable ».
    for compte in [m.dif, m.dif_achat] {
        let role = kesh_db::repositories::accounts::find_by_id(&pool, compte)
            .await
            .unwrap()
            .unwrap()
            .role;
        let (s, r) = modifier_compte(&m, compte, json!(role), false, None).await;
        assert_eq!(s, 200, "{r}");
    }
    regle(&m, id, "540.50", "2027-04-10").await;
    payer(&m, fid, "2027-05-10").await;
    assert_eq!(solde(&m, m.dif).await, dec!(-40.50));
    assert_eq!(
        solde(&m, m.dif_achat).await,
        dec!(81.00),
        "la seconde reste différée"
    );
    let avant = empreinte_des_livres(&m).await;
    let v = transition(&m, 2028).await;
    let (s, r) = confirmer(&m, 2028, &v["proposal"]["fingerprint"]).await;
    assert_eq!((s, code_erreur(&r)), (400, "ACCOUNT_NOT_POSTABLE"), "{r}");
    let message = r["error"]["message"].as_str().unwrap();
    assert!(
        message.contains("2201") || message.contains("1171"),
        "{message}"
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
    for compte in [m.dif, m.dif_achat] {
        let role = kesh_db::repositories::accounts::find_by_id(&pool, compte)
            .await
            .unwrap()
            .unwrap()
            .role;
        let (s, r) = modifier_compte(&m, compte, json!(role), true, None).await;
        assert_eq!(s, 200, "{r}");
    }
    let t = transitionner(&m, 2028).await;
    assert!(
        t["posted"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["pieceId"] == autre),
        "{t}"
    );
}

// ---------------------------------------------------------------------------
// Story 87-6c — l'avertissement du différé remis, au dé-rapprochement et à
// l'annulation d'un paiement fournisseur ; la transition passée vide (AC-0)
// ---------------------------------------------------------------------------

/// Annule le règlement client né de l'écriture `ecriture` ; rend la réponse.
async fn annuler_reglement(m: &M, f: i64, ecriture: &Value) -> (u16, Value) {
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{f}/settlements")).await;
    let sid = liste
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["journalEntryId"] == *ecriture)
        .map(|s| s["id"].as_i64().unwrap())
        .expect("le règlement");
    post(
        &m.c,
        &format!("/api/v1/invoices/{f}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await
}

/// Annule le paiement d'une facture fournisseur depuis sa fiche.
async fn annuler_paiement(m: &M, f: i64) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{f}/settlement/cancel"),
        json!({}),
    )
    .await
}

/// Un compte bancaire dont le grand livre est un compte `numero` créé ici :
/// `(compte bancaire, compte du grand livre)`.
async fn banque(m: &M, numero: &str, iban: &str) -> (i64, i64) {
    let grand_livre = compte_libre(m, numero, "Banque fictive", "Asset").await;
    let id = kesh_db::repositories::bank_accounts::create(
        &m.c.pool,
        kesh_db::entities::NewBankAccount {
            company_id: m.c.seeded.company_id,
            bank_name: "Banque fictive".into(),
            iban: iban.into(),
            qr_iban: None,
            is_primary: false,
        },
    )
    .await
    .unwrap()
    .id;
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(grand_livre)
        .bind(id)
        .execute(&m.c.pool)
        .await
        .unwrap();
    (id, grand_livre)
}

/// Accepte une proposition de rapprochement, qui doit réussir.
async fn accepter(m: &M, banque: i64, proposition: Value) -> Value {
    let (s, b) = post(
        &m.c,
        "/api/v1/reconciliation/accept",
        json!({ "bankAccountId": banque, "proposals": [proposition] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["failed"], json!([]), "{b}");
    b["accepted"][0].clone()
}

/// Dé-rapproche une transaction bancaire.
async fn de_rapprocher(m: &M, t: i64) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/reconciliation/transactions/{t}/cancel"),
        json!({}),
    )
    .await
}

/// L'avertissement attendu, du côté `side`.
fn remis(tax: &str, side: &str) -> Value {
    json!({ "code": "VAT_DEFERRED_RESTORED_AFTER_TRANSITION",
        "details": { "tax": tax, "year": 2028, "period": 1, "side": side } })
}

/// La facture client de 540,50 (base 500, TVA 40,50).
async fn facture_540(m: &M, date: &str) -> i64 {
    facture(m, date, vec![ligne(m.normal, "500", "8.1")]).await
}

/// La facture fournisseur de 540,50 (charge 500, impôt préalable 40,50).
async fn achat_540(m: &M, date: &str) -> i64 {
    facture_fournisseur_lignes(m, date, vec![ligne_achat(m, "500", "8.1", None)]).await
}

/// AC-7 — les écarts `remaining_after_transition` de la concordance de 2028/1 :
/// `(montant absolu, pièces)`, et le bloc.
async fn ecarts_2028_1(m: &M) -> (Value, Vec<(Decimal, Vec<i64>)>) {
    let (s, k) = get(&m.c, "/api/v1/vat-periods/2028/1/concordance").await;
    assert_eq!(s, 200, "{k}");
    let bloc = k["deferredAccounts"].clone();
    let ecarts = bloc["discrepancies"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter(|e| e["kind"] == "remaining_after_transition")
        .map(|e| {
            let mut pieces: Vec<i64> = e["pieces"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p["id"].as_i64().unwrap())
                .collect();
            pieces.sort_unstable();
            (dec_de(&e["amount"]).abs(), pieces)
        })
        .collect();
    (bloc, ecarts)
}

/// La transition de 2028 : `(passée, pièces proposées (genre, id))`.
async fn etat_2028(m: &M) -> (bool, Vec<(String, i64)>) {
    let v = transition(m, 2028).await;
    let pieces = v["proposal"]["pieces"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|p| {
            (
                p["kind"].as_str().unwrap().to_string(),
                p["id"].as_i64().unwrap(),
            )
        })
        .collect();
    (!v["posted"].is_null(), pieces)
}

/// AC-0 (1), client — la transition de 2028 passée **vide** (aucune pièce
/// ouverte), puis l'encaissement de 2027 annulé : rien n'avertit, la transition
/// redevient à passer avec la pièce (le signal « non passée » de 87-3b AC-10 lit
/// cet état), et la reconfirmation compte les 81 en 2028/1. À la main : 1 081
/// encaissés le 10.4.2027 → 81 en 2027/2 ; annulés → 0 en 2027/2, 81 au différé ;
/// reconfirmée → 81 transitionnés au 1.1.2028, 2028/1 = 81.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transition_vide_puis_encaissement_annule(pool: MySqlPool) {
    let m = monter(&pool).await;
    let f = facture_1081(&m, "2027-03-10").await;
    let r = regle(&m, f, "1081.00", "2027-04-10").await;
    assert_eq!(par_periode(&m).await, attendu(&[((2027, 2), dec!(81))]));
    assert_eq!(solde(&m, m.dif).await, Z);
    let v = transition(&m, 2028).await;
    assert_eq!(v["proposal"]["pieces"], json!([]), "{v}");
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = confirmer(&m, 2028, &v["proposal"]["fingerprint"]).await;
    assert_eq!(s, 200, "confirmation vide : {b}");
    assert_eq!(empreinte_des_livres(&m).await, avant, "rien d'écrit");
    let (s, c) = annuler_reglement(&m, f, &r["journalEntryId"]).await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(c["warnings"], json!([]), "{c}");
    assert_eq!(par_periode(&m).await, attendu(&[]));
    assert_eq!(solde(&m, m.dif).await, dec!(-81));
    assert_eq!(
        etat_2028(&m).await,
        (false, vec![("invoice".to_string(), f)])
    );
    let (bloc, ecarts) = ecarts_2028_1(&m).await;
    assert_eq!(bloc["status"], "balanced", "{bloc}");
    assert!(ecarts.is_empty(), "{bloc}");
    transitionner(&m, 2028).await;
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(81))]));
    assert!(etat_2028(&m).await.0);
    // Au convenu, comptes différés soldés : le bloc n'a plus d'objet et disparaît
    // (`services::concordance_tva`, 87-3a AC-13).
    let (bloc, _) = ecarts_2028_1(&m).await;
    assert_eq!(bloc, Value::Null);
}

/// AC-0 (1), fournisseur — le même, pour l'impôt préalable : 81 en 2027/2,
/// annulé → 0 et 81 au différé, reconfirmée → 81 en 2028/1.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transition_vide_puis_paiement_annule(pool: MySqlPool) {
    let m = monter(&pool).await;
    let f = facture_fournisseur(&m, "2027-03-10").await;
    payer(&m, f, "2027-04-10").await;
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2027, 2), dec!(81))])
    );
    let v = transition(&m, 2028).await;
    assert_eq!(v["proposal"]["pieces"], json!([]), "{v}");
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = confirmer(&m, 2028, &v["proposal"]["fingerprint"]).await;
    assert_eq!(s, 200, "confirmation vide : {b}");
    assert_eq!(empreinte_des_livres(&m).await, avant, "rien d'écrit");
    let (s, c) = annuler_paiement(&m, f).await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(c["warnings"], json!([]), "{c}");
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
    assert_eq!(solde(&m, m.dif_achat).await, dec!(81));
    assert_eq!(
        etat_2028(&m).await,
        (false, vec![("supplierInvoice".to_string(), f)])
    );
    let (bloc, ecarts) = ecarts_2028_1(&m).await;
    assert_eq!(bloc["status"], "balanced", "{bloc}");
    assert!(ecarts.is_empty(), "{bloc}");
    transitionner(&m, 2028).await;
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2028, 1), dec!(81))])
    );
    assert!(etat_2028(&m).await.0);
}

/// Dépose le décompte `year`/`period`.
async fn deposer(m: &M, year: i32, period: u32) {
    let (s, b) = post(
        &m.c,
        "/api/v1/vat-returns",
        json!({ "year": year, "period": period }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let rid = b["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{rid}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
}

/// AC-0 (3) — 2027/2 déposée : les trois gestes (annulation d'un encaissement,
/// d'un paiement fournisseur, dé-rapprochement) sont refusés `VAT_PERIOD_FILED`
/// (contre-passation datée du règlement), rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn periode_du_reglement_deposee_annulations_refusees(pool: MySqlPool) {
    let m = monter(&pool).await;
    common::xml_tva::uid_valide(&pool, m.c.seeded.company_id).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let f = facture_1081(&m, "2027-03-10").await;
    let r = regle(&m, f, "1081.00", "2027-04-10").await;
    // Moins de 30 jours avant le mouvement : la fenêtre du rapprochement client.
    let g = facture_1081(&m, "2027-03-20").await;
    let t = transaction_bancaire(&m, b, dec!(1081.00), "2027-04-12").await;
    accepter(
        &m,
        b,
        json!({ "type": "invoice", "bankTransactionId": t, "invoiceId": g }),
    )
    .await;
    let a = facture_fournisseur(&m, "2027-03-10").await;
    payer(&m, a, "2027-04-10").await;
    deposer(&m, 2027, 2).await;
    let avant = empreinte_des_livres(&m).await;
    let (s, c) = annuler_reglement(&m, f, &r["journalEntryId"]).await;
    assert_eq!(code_erreur(&c), "VAT_PERIOD_FILED", "{s} {c}");
    let (s, c) = annuler_paiement(&m, a).await;
    assert_eq!(code_erreur(&c), "VAT_PERIOD_FILED", "{s} {c}");
    let (s, c) = de_rapprocher(&m, t).await;
    assert_eq!(code_erreur(&c), "VAT_PERIOD_FILED", "{s} {c}");
    assert_eq!(empreinte_des_livres(&m).await, avant, "rien d'écrit");
}

/// IBAN fictifs des comptes bancaires du montage.
const IBAN: &str = "CH9300762011623852957";
const IBAN_2: &str = "CH4431999123000889012";

/// AC-7 — la somme des écarts `remaining_after_transition` de 2028/1 et l'union
/// de leurs pièces.
async fn ecart_total_2028_1(m: &M) -> (Decimal, Vec<i64>) {
    let (_, ecarts) = ecarts_2028_1(m).await;
    let total = ecarts.iter().map(|(a, _)| *a).sum();
    let mut pieces: Vec<i64> = ecarts.into_iter().flat_map(|(_, p)| p).collect();
    pieces.sort_unstable();
    pieces.dedup();
    (total, pieces)
}

/// AC-6 (a), AC-7 — dé-rapprochement **unitaire** d'un encaissement client. À la
/// main : facture 1 081 (81 de TVA), 540,50 encaissés le 10.4.2027 par un
/// rapprochement → 2027/2 = 40,50 ; transition de 2028 sur le reste 540,50
/// (40,50) et la pièce témoin T (81) → 2028/1 = 121,50 ; dé-rapprochement en 2028,
/// contre-passé au 10.4.2027 → 2027/2 = 0, 2028/1 inchangé, 40,50 remis au
/// différé : avertissement `40.50`, côté vente. La concordance de 2028/1 nomme
/// l'écart ; la transition de 2029 (convenu → reçu) signale la pièce.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn derapprochement_unitaire_client_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let f = facture_1081(&m, "2027-03-20").await;
    facture_1081(&m, "2027-03-21").await;
    let t = transaction_bancaire(&m, b, dec!(540.50), "2027-04-10").await;
    accepter(
        &m,
        b,
        json!({ "type": "invoice", "bankTransactionId": t, "invoiceId": f }),
    )
    .await;
    assert_eq!(par_periode(&m).await, attendu(&[((2027, 2), dec!(40.50))]));
    transitionner(&m, 2028).await;
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2027, 2), dec!(40.50)), ((2028, 1), dec!(121.50))])
    );
    let (s, c) = de_rapprocher(&m, t).await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(c["kind"], "invoice_settlement", "{c}");
    assert_eq!(c["warnings"], json!([remis("40.50", "sale")]), "{c}");
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(121.50))]));
    assert_eq!(ecart_total_2028_1(&m).await, (dec!(40.50), vec![f]));
    en_2029(&m);
    let v = transition(&m, 2029).await;
    let i = ignoree(&v, "invoice", f);
    assert_eq!(i["reason"], "redeferral_required", "{i}");
    assert_eq!(
        i["toReverse"],
        json!([part("sale", m.normal, Some(m.c.tva_due), "500.00", "40.50")]),
        "{i}"
    );
}

/// AC-6 (b), AC-7 — dé-rapprochement d'un **groupe client** : factures de 1 081
/// et de 540,50 soldées entières par un règlement groupé de 1 621,50 le
/// 10.4.2027 → 2027/2 = 81 + 40,50 = 121,50 ; aucune transitionnée (soldées), la
/// pièce témoin seule → 2028/1 = 81 ; dé-rapprochement → 2027/2 = 0, un
/// avertissement de 121,50 pour l'écriture du groupe, côté vente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn derapprochement_groupe_client_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let a = facture_1081(&m, "2027-03-10").await;
    let g = facture_540(&m, "2027-03-11").await;
    facture_1081(&m, "2027-03-12").await;
    let t = transaction_bancaire(&m, b, dec!(1621.50), "2027-04-10").await;
    accepter(
        &m,
        b,
        json!({ "type": "invoice_group", "bankTransactionId": t, "invoiceIds": [a, g] }),
    )
    .await;
    assert_eq!(par_periode(&m).await, attendu(&[((2027, 2), dec!(121.50))]));
    transitionner(&m, 2028).await;
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2027, 2), dec!(121.50)), ((2028, 1), dec!(81))])
    );
    let (s, c) = de_rapprocher(&m, t).await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(c["kind"], "grouped_settlement", "{c}");
    assert_eq!(c["warnings"], json!([remis("121.50", "sale")]), "{c}");
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(81))]));
    let mut pieces = vec![a, g];
    pieces.sort_unstable();
    assert_eq!(ecart_total_2028_1(&m).await, (dec!(121.50), pieces));
}

/// AC-6 (b bis), AC-7 — le **groupe fournisseur** : achats de 1 081 et de 540,50
/// payés par un débit groupé de 1 621,50 le 10.4.2027 → impôt préalable 2027/2 =
/// 121,50 ; dé-rapprochement en 2028 → 0, un avertissement de 121,50, côté achat.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn derapprochement_groupe_fournisseur_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    facture_1081(&m, "2027-03-12").await;
    let fa = facture_fournisseur(&m, "2027-03-10").await;
    let fb = achat_540(&m, "2027-03-11").await;
    let t = transaction_bancaire(&m, b, dec!(-1621.50), "2027-04-10").await;
    accepter(
        &m,
        b,
        json!({ "type": "supplier_invoice_group", "bankTransactionId": t,
            "supplierInvoiceIds": [fa, fb] }),
    )
    .await;
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2027, 2), dec!(121.50))])
    );
    transitionner(&m, 2028).await;
    let (s, c) = de_rapprocher(&m, t).await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(c["kind"], "grouped_settlement", "{c}");
    assert_eq!(c["warnings"], json!([remis("121.50", "purchase")]), "{c}");
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
    let mut pieces = vec![fa, fb];
    pieces.sort_unstable();
    assert_eq!(ecart_total_2028_1(&m).await, (dec!(121.50), pieces));
}

/// AC-6 (c), AC-7 — le **paiement fournisseur annulé** depuis la fiche : achat de
/// 1 081 payé le 10.4.2027 → impôt préalable 2027/2 = 81 ; annulé en 2028 → 0, un
/// avertissement de 81, côté achat ; la concordance nomme l'écart ; la transition
/// de 2029 ne signale pas la pièce (aucune part transitionnée : `already_deferred`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paiement_fournisseur_annule_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    facture_1081(&m, "2027-03-12").await;
    let f = facture_fournisseur(&m, "2027-03-10").await;
    payer(&m, f, "2027-04-10").await;
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2027, 2), dec!(81))])
    );
    transitionner(&m, 2028).await;
    let (s, c) = annuler_paiement(&m, f).await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(c["warnings"], json!([remis("81.00", "purchase")]), "{c}");
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
    assert_eq!(ecart_total_2028_1(&m).await, (dec!(81.00), vec![f]));
    en_2029(&m);
    let v = transition(&m, 2029).await;
    let i = ignoree(&v, "supplierInvoice", f);
    assert_eq!(i["reason"], "already_deferred", "{i}");
}

/// AC-6 (d) — le même paiement fournisseur, défait par un **dé-rapprochement
/// unitaire** : débit de 1 081 le 10.4.2027 → avertissement de 81, côté achat.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn derapprochement_unitaire_fournisseur_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    facture_1081(&m, "2027-03-12").await;
    let f = facture_fournisseur(&m, "2027-03-10").await;
    let t = transaction_bancaire(&m, b, dec!(-1081.00), "2027-04-10").await;
    accepter(
        &m,
        b,
        json!({ "type": "supplier_invoice", "bankTransactionId": t, "supplierInvoiceId": f }),
    )
    .await;
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2027, 2), dec!(81))])
    );
    transitionner(&m, 2028).await;
    let (s, c) = de_rapprocher(&m, t).await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(c["kind"], "supplier_settlement", "{c}");
    assert_eq!(c["warnings"], json!([remis("81.00", "purchase")]), "{c}");
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
    assert_eq!(ecart_total_2028_1(&m).await, (dec!(81.00), vec![f]));
}

/// AC-6 (e), AC-7 — une **acquisition** (prestation de 1 000 à 8,1 %, entièrement
/// déductible) payée le 10.4.2027 → 2027/2 : impôt sur les acquisitions 81 et
/// impôt préalable 81 ; paiement annulé en 2028 → deux avertissements de 81,
/// côté vente puis côté achat ; la concordance, les deux côtés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn acquisition_annulee_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let acq = code(
        &pool,
        m.c.seeded.company_id,
        ("Q1", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    facture_1081(&m, "2027-03-12").await;
    let f = facture_fournisseur_lignes(
        &m,
        "2027-04-03",
        vec![
            json!({ "description": "Prestation étrangère", "quantity": "1",
            "unitPrice": "1000", "vatRate": "0", "expenseAccountId": m.charge,
            "vatCodeId": acq }),
        ],
    )
    .await;
    payer(&m, f, "2027-04-10").await;
    assert_eq!(par_periode(&m).await, attendu(&[((2027, 2), dec!(81))]));
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2027, 2), dec!(81))])
    );
    transitionner(&m, 2028).await;
    let (s, c) = annuler_paiement(&m, f).await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(
        c["warnings"],
        json!([remis("81.00", "sale"), remis("81.00", "purchase")]),
        "{c}"
    );
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2028, 1), dec!(81))]),
        "la pièce témoin seule"
    );
    let (_, ecarts) = ecarts_2028_1(&m).await;
    assert_eq!(
        ecarts,
        vec![(dec!(81.00), vec![f]), (dec!(81.00), vec![f])],
        "un écart par côté"
    );
}

/// Revue d'intégration de l'Epic 87 (L-2) — la même **acquisition**, à impôt
/// préalable **non déductible** (`deductible_pct` à 0) : le paiement ne fait naître
/// que l'impôt sur les acquisitions ; annulé en 2028, il n'avertit que du côté
/// vente (mutation : `tax >= 0` au filtre de `differe_remis_apres_transition_in`
/// ajoute un avertissement de 0,00 côté achat), et la concordance n'a qu'un écart.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn acquisition_non_deductible_annulee_n_avertit_que_du_cote_vente(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let acq = code(
        &pool,
        m.c.seeded.company_id,
        ("Q0", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    sqlx::query("UPDATE vat_codes SET deductible_pct = 0 WHERE id = ?")
        .bind(acq)
        .execute(&pool)
        .await
        .unwrap();
    facture_1081(&m, "2027-03-12").await;
    let f = facture_fournisseur_lignes(
        &m,
        "2027-04-03",
        vec![
            json!({ "description": "Prestation étrangère", "quantity": "1",
            "unitPrice": "1000", "vatRate": "0", "expenseAccountId": m.charge,
            "vatCodeId": acq }),
        ],
    )
    .await;
    payer(&m, f, "2027-04-10").await;
    assert_eq!(par_periode(&m).await, attendu(&[((2027, 2), dec!(81))]));
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
    transitionner(&m, 2028).await;
    let (s, c) = annuler_paiement(&m, f).await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(c["warnings"], json!([remis("81.00", "sale")]), "{c}");
    let (_, ecarts) = ecarts_2028_1(&m).await;
    assert_eq!(ecarts, vec![(dec!(81.00), vec![f])], "un seul côté");
}

/// Revue P1 (M-1) — la même **acquisition** (1 000 à 8,1 %, entièrement
/// déductible), restée au brouillon à la transition et **validée après elle** : son
/// écriture porte au différé l'impôt sur les acquisitions (81) et l'impôt préalable
/// (81), et la validation avertit des deux, côté vente puis côté achat ; l'audit
/// porte les deux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn acquisition_validee_apres_la_transition(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let acq = code(
        &pool,
        m.c.seeded.company_id,
        ("Q1", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    facture_1081(&m, "2027-03-12").await;
    let f = facture_fournisseur_lignes(
        &m,
        "2027-04-03",
        vec![
            json!({ "description": "Prestation étrangère", "quantity": "1",
            "unitPrice": "1000", "vatRate": "0", "expenseAccountId": m.charge,
            "vatCodeId": acq }),
        ],
    )
    .await;
    let (s, b) = brouillon_fournisseur(&m, f).await;
    assert_eq!(s, 200, "{b}");
    transitionner(&m, 2028).await;
    let v = revalider_fournisseur(&m, f).await;
    let attendus = json!([remis("81.00", "sale"), remis("81.00", "purchase")]);
    assert_eq!(v["warnings"], attendus, "{v}");
    let audit: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'supplier_invoice.validated' \
         AND entity_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(f)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audit["vatWarnings"], attendus, "{audit}");
}

/// Revue P1 (L-3) — la **date du règlement illisible** (écriture introuvable) au
/// signalement d'une annulation : une trace, aucun avertissement, et la transaction
/// de l'appelant reste bonne (son écriture se valide). La même lecture, réussie,
/// avertit. L'échec ne se provoque pas par une route : la contre-passation, juste
/// avant, lit et verrouille la même ligne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn date_du_reglement_illisible_l_annulation_aboutit(pool: MySqlPool) {
    use common::capture_trace::CaptureTrace;
    use kesh_db::repositories::vat_mode_transitions::{
        COTES_FOURNISSEUR, signaler_differe_remis_par_annulation_in,
    };
    let m = monter_2029(&pool).await;
    facture_1081(&m, "2027-03-12").await;
    let f = facture_fournisseur(&m, "2027-03-10").await;
    payer(&m, f, "2027-04-10").await;
    let reglement: i64 = sqlx::query_scalar(
        "SELECT settlement_journal_entry_id FROM supplier_invoices WHERE id = ?",
    )
    .bind(f)
    .fetch_one(&pool)
    .await
    .unwrap();
    transitionner(&m, 2028).await;
    let (s, c) = annuler_paiement(&m, f).await;
    assert_eq!(s, 200, "{c}");
    let inverse: i64 =
        sqlx::query_scalar("SELECT id FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(reglement)
            .fetch_one(&pool)
            .await
            .unwrap();
    let capture = CaptureTrace::installer();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("UPDATE journal_entries SET description = 'Témoin' WHERE id = ?")
        .bind(inverse)
        .execute(&mut *tx)
        .await
        .unwrap();
    for (ecriture, attendu) in [(reglement, vec![dec!(81.00)]), (i64::MAX, vec![])] {
        let remis = signaler_differe_remis_par_annulation_in(
            &mut tx,
            m.c.seeded.company_id,
            COTES_FOURNISSEUR,
            ecriture,
            inverse,
        )
        .await;
        let montants: Vec<Decimal> = remis.iter().map(|r| r.tax).collect();
        assert_eq!(montants, attendu, "écriture {ecriture}");
    }
    tx.commit().await.unwrap();
    let traces = capture
        .evenements()
        .iter()
        .filter(|e| e.starts_with("WARN") && e.contains("date du règlement illisible"))
        .count();
    assert_eq!(traces, 1, "{:?}", capture.evenements());
    let temoin: String = sqlx::query_scalar("SELECT description FROM journal_entries WHERE id = ?")
        .bind(inverse)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(temoin, "Témoin");
}

/// AC-6 (f) — un **retrait seul** (un côté d'un virement entre deux comptes de
/// la société, l'autre resté rapproché) ne contre-passe rien : `warnings` vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn retrait_seul_sans_avertissement(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    let (b1, l1) = banque(&m, "1020", IBAN).await;
    let (b2, l2) = banque(&m, "1021", IBAN_2).await;
    facture_1081(&m, "2027-03-12").await;
    transitionner(&m, 2028).await;
    let e = saisir(
        &m.c,
        ecriture(
            "2027-05-10",
            "Virement entre comptes",
            json!([{ "accountId": l1, "debit": "100.00", "credit": "0.00" },
                { "accountId": l2, "debit": "0.00", "credit": "100.00" }]),
        ),
    )
    .await;
    let t1 = transaction_bancaire(&m, b1, dec!(100.00), "2027-05-10").await;
    let t2 = transaction_bancaire(&m, b2, dec!(-100.00), "2027-05-10").await;
    for t in [t1, t2] {
        let (s, r) = post(
            &m.c,
            &format!("/api/v1/reconciliation/transactions/{t}/link-entry"),
            json!({ "journalEntryId": e }),
        )
        .await;
        assert_eq!(s, 200, "{r}");
    }
    let (s, c) = de_rapprocher(&m, t1).await;
    assert_eq!(s, 200, "{c}");
    assert!(c["reversalJournalEntryId"].is_null(), "retrait seul : {c}");
    assert_eq!(c["warnings"], json!([]), "{c}");
}

/// AC-6 (f) — sans changement de mode (2027 et 2028 en reçu), aucune annulation
/// n'avertit : encaissement client, paiement fournisseur, dé-rapprochement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annulations_sans_changement_de_mode(pool: MySqlPool) {
    let m = monter(&pool).await;
    sqlx::query(
        "UPDATE vat_years SET consideration = 'received', \
         received_authorized_on = '2027-11-01' WHERE company_id = ? AND year = 2028",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let (b, _) = banque(&m, "1020", IBAN).await;
    let f = facture_1081(&m, "2027-03-10").await;
    let r = regle(&m, f, "540.50", "2027-04-10").await;
    let g = facture_1081(&m, "2027-03-20").await;
    let t = transaction_bancaire(&m, b, dec!(540.50), "2027-04-12").await;
    accepter(
        &m,
        b,
        json!({ "type": "invoice", "bankTransactionId": t, "invoiceId": g }),
    )
    .await;
    let a = facture_fournisseur(&m, "2027-03-10").await;
    payer(&m, a, "2027-04-10").await;
    let (s, c) = annuler_reglement(&m, f, &r["journalEntryId"]).await;
    assert_eq!((s, &c["warnings"]), (200, &json!([])), "{c}");
    let (s, c) = annuler_paiement(&m, a).await;
    assert_eq!((s, &c["warnings"]), (200, &json!([])), "{c}");
    let (s, c) = de_rapprocher(&m, t).await;
    assert_eq!((s, &c["warnings"]), (200, &json!([])), "{c}");
}
