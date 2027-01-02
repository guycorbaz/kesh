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
use common::loyers;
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

/// Les diminutions de la contre-prestation (chiffre 235) des quatre trimestres de `annee`.
async fn chiffre_235(m: &M, annee: i32) -> Decimal {
    let mut t = Z;
    for p in 1..=4 {
        let (s, f) = get(&m.c, &format!("/api/v1/vat-periods/{annee}/{p}/form")).await;
        assert_eq!(s, 200, "{annee}/{p} : {f}");
        t += f["figures"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|x| x["box"] == 235)
            .map(|x| dec_de(&x["amount"]))
            .sum::<Decimal>();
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
/// `not_coded_received` : le recodage refuse son année, elle ne bloque rien (M13).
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
    assert_eq!(v["proposal"]["ignored"][0]["reason"], "not_coded_received");
    // Elle ne bloque pas la confirmation des autres, et n'y compte pas.
    facture_1081(&m, "2027-03-12").await;
    let v = transition(&m, 2028).await;
    assert_eq!(v["blockers"], json!([]), "{v}");
    assert_eq!(v["proposal"]["pieces"].as_array().unwrap().len(), 1);
    transitionner(&m, 2028).await;
    assert_eq!(
        total_au_formulaire(&m, "taxDue", &[(2028, 1)]).await,
        dec!(81)
    );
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

/// Contre-passe les écritures d'une transition passée, sauf celle de la facture
/// client `sauf`.
async fn contre_passer_sauf(m: &M, vue: &Value, sauf: i64) {
    for e in vue["posted"]["entries"].as_array().unwrap() {
        if (e["pieceKind"].as_str(), e["pieceId"].as_i64()) != (Some("invoice"), Some(sauf)) {
            contre_passer(m, e["journalEntryId"].as_i64().unwrap()).await;
        }
    }
}

/// Story 87-7b2 (AC-7) — le refus de la dévalidation d'une facture client, fr-CH.
const REFUS_DEVALIDATION: &str = "Une écriture de transition TVA (art. 106 OTVA) porte sur cette facture. Émettez un avoir, ou contre-passez d'abord la transition.";

/// Story 87-7a (AC-9) — le refus fournisseur sous transition vivante, fr-CH.
const REFUS_VIVANTE: &str = "Une écriture de transition TVA (art. 106 OTVA) porte sur cette facture : contre-passez-la d'abord.";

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

/// Convenu → reçu, transition vivante (AC-11 ; Story 87-7b2, T-14) : la dévalidation,
/// l'annulation et le repassage en brouillon fournisseur (M5) sont refusés, le motif
/// se lit à la fiche fournisseur ; l'avoir, lui, passe et solde le différé. Après la
/// contre-passation de la transition, au 1.1.2027 (Story 87-7a, AC-3), tous sont
/// admis à leur date. Formulaires au centime par période, différés à zéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_gestes_sur_une_piece_transitionnee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id_avoir = facture_1081(&m, "2026-03-10").await;
    let id_sous = facture_1081(&m, "2026-03-09").await;
    let id_dev = facture_1081(&m, "2026-03-11").await;
    let fid_annule = facture_fournisseur(&m, "2026-11-10").await;
    let fid_brouillon = facture_fournisseur(&m, "2026-11-11").await;
    let passee = transitionner(&m, 2027).await;
    // Rien au formulaire : la TVA de la facture est au compte différé.
    let (s, r) = avoir(&m, id_sous, "2027-02-10").await;
    assert_eq!(s, 201, "{r}");
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = devalider(&m, id_dev).await;
    refus_transition(s, &r, "invoice", id_dev);
    assert_eq!(message_fr(&r), REFUS_DEVALIDATION);
    assert_eq!(
        r["error"]["details"]["journalEntryIds"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "{r}"
    );
    let (s, r) = annuler_fournisseur(&m, fid_annule).await;
    refus_transition(s, &r, "supplierInvoice", fid_annule);
    assert_eq!(message_fr(&r), REFUS_VIVANTE);
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{fid_annule}")).await;
    assert_eq!(
        fiche["cancelBlockedBy"], "VAT_TRANSITION_POSTED_FOR_PIECE",
        "{fiche}"
    );
    let (s, r) = brouillon_fournisseur(&m, fid_brouillon).await;
    refus_transition(s, &r, "supplierInvoice", fid_brouillon);
    assert_eq!(message_fr(&r), REFUS_VIVANTE);
    assert_eq!(empreinte_des_livres(&m).await, avant);
    contre_passer_sauf(&m, &passee, id_sous).await;
    // Story 87-7a (AC-3) : la garde D-19 n'existe plus, chaque geste à sa date.
    let (s, r) = avoir(&m, id_avoir, "2027-02-10").await;
    assert_eq!(s, 201, "{r}");
    let (s, r) = devalider(&m, id_dev).await;
    assert_eq!(s, 200, "{r}");
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{fid_annule}")).await;
    assert_eq!(fiche["cancelBlockedBy"], Value::Null, "{fiche}");
    let (s, r) = annuler_fournisseur(&m, fid_annule).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = brouillon_fournisseur(&m, fid_brouillon).await;
    assert_eq!(s, 200, "{r}");
    // Au centime, par période : les deux ventes créditées en 2026/1 ; en 2027/1,
    // l'avoir de l'une, la transition de l'autre ; la vente dévalidée et les deux
    // achats n'ont plus rien ; leurs transitions contre-passées s'annulent.
    assert_eq!(
        par_periode_de(&m, "taxDue").await,
        attendu(&[((2026, 1), dec!(162.00)), ((2027, 1), dec!(-162.00))])
    );
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    // La concordance de 2028/2 : aucun solde différé. 2028 est en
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
/// contre-passée, puis l'avoir ; (b) l'avoir émis entre le 1.1.2027 et la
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

/// Reçu → convenu (L-6 ; Story 87-7b2, T-14) : la dévalidation et les deux gestes
/// fournisseur sont refusés tant que la transition vivante a porté la TVA sur la TVA
/// due et l'impôt préalable ; l'avoir passe et corrige la TVA due ; tous sont admis
/// après sa contre-passation, sur le compte différé. L'avoir émis entre le 1.1.2028 et la
/// confirmation solde le différé (C-0-21). Bilan final nul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_gestes_sur_une_piece_transitionnee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id_avoir = facture_1081(&m, "2027-03-10").await;
    let id_dev = facture_1081(&m, "2027-03-11").await;
    let id_avant = facture_1081(&m, "2027-03-12").await;
    let id_sous = facture_1081(&m, "2027-03-13").await;
    let fid_annule = facture_fournisseur(&m, "2027-11-10").await;
    let fid_brouillon = facture_fournisseur(&m, "2027-11-11").await;
    // L'avoir entre le 1.1.2028 et la confirmation : différé soldé.
    let (s, r) = avoir(&m, id_avant, "2028-01-10").await;
    assert_eq!(s, 201, "{r}");
    let passee = transitionner(&m, 2028).await;
    let (s, r) = avoir(&m, id_sous, "2028-02-10").await;
    assert_eq!(s, 201, "{r}");
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = devalider(&m, id_dev).await;
    refus_transition(s, &r, "invoice", id_dev);
    assert_eq!(message_fr(&r), REFUS_DEVALIDATION);
    let (s, r) = annuler_fournisseur(&m, fid_annule).await;
    refus_transition(s, &r, "supplierInvoice", fid_annule);
    let (s, r) = brouillon_fournisseur(&m, fid_brouillon).await;
    refus_transition(s, &r, "supplierInvoice", fid_brouillon);
    assert_eq!(empreinte_des_livres(&m).await, avant);
    contre_passer_sauf(&m, &passee, id_sous).await;
    // Pièces écrites en reçu : leurs gestes ne touchent que des lignes différées.
    let (s, r) = avoir(&m, id_avoir, "2028-02-10").await;
    assert_eq!(s, 201, "{r}");
    let (s, r) = devalider(&m, id_dev).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = annuler_fournisseur(&m, fid_annule).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = brouillon_fournisseur(&m, fid_brouillon).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(bilan(&m).await, BILAN_NUL);
    // Au centime, par période (Story 87-7a, AC-1) : la transition et sa
    // contre-passation s'annulent au 1.1.2028, comme la transition et l'avoir de
    // `id_sous` ; les gestes n'y ajoutent rien.
    assert_eq!(par_periode_de(&m, "taxDue").await, attendu(&[]));
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.dif_achat).await, Z);
}

/// Convenu → reçu, transition vivante, avoir daté d'une année en **convenu**
/// (2026, après la confirmation) : refusé, la borne dite (Story 87-7b2, AC-4) ; après la
/// contre-passation, admis à cette date (Story 87-7a, AC-3) : 2026/1 +81,
/// 2026/4 −81, rien en 2027.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_avoir_date_de_l_annee_convenue(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let passee = transitionner(&m, 2027).await;
    let (s, r) = avoir(&m, id, "2026-12-20").await;
    refus_transition(s, &r, "invoice", id);
    assert_eq!(r["error"]["details"]["notBefore"], "2027-01-01", "{r}");
    contre_passer_la_transition(&m, &passee).await;
    let (s, r) = avoir(&m, id, "2026-12-20").await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2026, 1), dec!(81.00)), ((2026, 4), dec!(-81.00))])
    );
    assert_eq!(bilan(&m).await, BILAN_NUL);
}

/// Le jour de l'horloge des tests.
const AUJOURD_HUI: &str = "2028-06-30";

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

/// Story 87-7a (AC-3, T-4) — convenu → reçu, transition contre-passée au
/// 1.1.2027 : l'avoir daté du 20.12.2027 et la dévalidation sont admis, sans date
/// au plus tôt. Au centime : 2026/1 +81 (la vente créditée ; l'autre n'est plus),
/// 2027/4 −81 (son avoir), rien en 2027/1.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_et_devalidation_apres_la_contre_passation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = facture_1081(&m, "2026-03-10").await;
    let b = facture_1081(&m, "2026-03-11").await;
    let passee = transitionner(&m, 2027).await;
    contre_passer_la_transition(&m, &passee).await;
    assert_eq!(par_periode(&m).await, attendu(&[((2026, 1), dec!(162.00))]));
    let (s, r) = avoir(&m, a, "2027-12-20").await;
    assert_eq!(s, 201, "{r}");
    let (s, r) = devalider(&m, b).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2026, 1), dec!(81.00)), ((2027, 4), dec!(-81.00))])
    );
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// Story 87-7a (AC-3, T-4) — deux achats de 2026 (écrits en convenu), transition
/// de 2027 contre-passée au 1.1.2027 : l'annulation et le repassage en brouillon
/// sont admis, la fiche ne l'empêche plus. De même un achat de 2027, écrit en
/// reçu, après la transition de 2028 contre-passée. `inputTax` au centime.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fournisseur_annulation_et_brouillon_apres_contre_passation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let f1 = facture_fournisseur(&m, "2026-11-10").await;
    let f2 = facture_fournisseur(&m, "2026-11-11").await;
    let t27 = transitionner(&m, 2027).await;
    contre_passer_la_transition(&m, &t27).await;
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2026, 4), dec!(162.00))])
    );
    let (_, fiche) = get(&m.c, &format!("/api/v1/supplier-invoices/{f1}")).await;
    assert_eq!(fiche["cancelBlockedBy"], Value::Null, "{fiche}");
    let (s, r) = annuler_fournisseur(&m, f1).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2026, 4), dec!(81.00))])
    );
    let (s, r) = brouillon_fournisseur(&m, f2).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
    // Un achat écrit en reçu.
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
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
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
/// +8,10, puis 0 après la contre-passation, datée de même (Story 87-7a).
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
        attendu(&[((2027, 2), dec!(81.00))])
    );
}

/// Story 87-6a1 (AC-4) — relevé n° 11 (87-3a P7, L-3) : une facture fournisseur
/// écrite en reçu (2027), la transition reçu → convenu de 2028 contre-passée à sa
/// date (Story 87-7a), puis la facture annulée. Concordance des différés sans
/// écart dans les périodes de 2028, et formulaire à zéro.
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
    // 2028 (convenu) : tout est soldé dès le 1.1, le bloc est absent.
    for p in 1..=2 {
        let (s, c) = get(&m.c, &format!("/api/v1/vat-periods/2028/{p}/concordance")).await;
        assert_eq!(s, 200, "{c}");
        assert!(c.get("deferredAccounts").is_none(), "2028/{p} : {c}");
    }
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
}

/// Revue P7 (L-1) — une pièce écrite en reçu (2027), transition reçu → convenu de
/// 2028 contre-passée, dévalidée (admis : lignes différées), redatée en 2026
/// (convenu) et revalidée : sa nouvelle écriture de vente est postérieure aux
/// écritures de transition, qui ne la concernent pas ; la dévalidation reste
/// admise. `taxDue` au centime, par période : rien.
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
    assert_eq!(par_periode(&m).await, attendu(&[]));
}

/// Revue P6 (M-1) — trois années (2026 convenu, 2027 reçu, 2028 convenu), deux
/// transitions vivantes qui s'annulent en somme : la pièce n'est pas revenue à son
/// compte d'origine période par période — l'avoir daté de l'année du milieu (avant la
/// seconde : Story 87-7b2, AC-4) et la dévalidation sont refusés
/// (`VAT_TRANSITION_POSTED_FOR_PIECE`, les deux écritures vivantes nommées par la
/// dévalidation). Les deux contre-passées, de la plus récente à la
/// plus ancienne et sans confirmation (Story 87-7a, T-6), l'avoir daté de 2027 est
/// admis. Formulaires au centime, par période : 2026/1 +81, 2027/4 −81.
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
    assert_eq!(r["error"]["details"]["notBefore"], "2028-01-01", "{r}");
    let (s, r) = devalider(&m, a).await;
    refus_transition(s, &r, "invoice", a);
    assert_eq!(
        r["error"]["details"]["journalEntryIds"]
            .as_array()
            .unwrap()
            .len(),
        2,
        "{r}"
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
    assert_eq!(par_periode(&m).await, vivantes);
    contre_passer_la_transition(&m, &t28).await;
    contre_passer_la_transition(&m, &t27).await;
    let (s, r) = avoir(&m, a, "2027-12-20").await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2026, 1), dec!(81.00)), ((2027, 4), dec!(-81.00))])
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
// Stories 87-6a1 à 87-7b1 — les annulations après la transition, et la suivante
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

/// La TVA que la transition proposée retire de chaque compte ordinaire pour la
/// pièce `(kind, id)` : `(compte, débit − crédit, base déclarée)` de ses lignes `tax`.
fn retire(v: &Value, kind: &str, id: i64) -> Vec<(i64, Decimal, Decimal)> {
    v["proposal"]["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["kind"] == kind && p["id"] == id)
        .unwrap_or_else(|| panic!("{kind} {id} absente de la proposition : {v}"))["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["vat"]["role"] == "tax")
        .map(|l| {
            (
                l["accountId"].as_i64().unwrap(),
                dec_de(&l["debit"]) - dec_de(&l["credit"]),
                dec_de(&l["vat"]["baseAmount"]),
            )
        })
        .collect()
}

/// Revue P1 (M-3) — un encaissement de 2027 (reçu) annulé **après** la transition
/// reçu → convenu de 2028 : l'annulation, datée de l'encaissement, rend 40,50 au
/// différé, que la transition avait déjà sortis pour l'autre moitié seulement.
/// La TVA de la moitié rendue n'est plus déclarée nulle part. L'annulation n'est
/// pas refusée ; elle avertit (montant, période de la transition) ; la
/// concordance de 2028 montre l'écart (`remaining_after_transition`) ; la
/// transition de 2029 reprend la part déclarée en 2028 (40,50 / 500 ; Story
/// 87-7b1, AC-3).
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
    // 2029 : reprise pour la seule part déclarée en 2028.
    en_2029(&m);
    let v = transition(&m, 2029).await;
    assert_eq!(
        retire(&v, "invoice", f),
        vec![(m.c.tva_due, dec!(40.50), dec!(500))]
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
    // 2029 : la pièce est reprise pour toute la part déclarée en 2028.
    en_2029(&m);
    let v = transition(&m, 2029).await;
    assert_eq!(
        retire(&v, "invoice", f),
        vec![(m.c.tva_due, dec!(40.50), dec!(500))]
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
    // La TVA remise au différé, une trace par geste ; l'annulation lit en plus la
    // transition à reprendre.
    for (lecture, attendu) in [
        ("TVA portée au différé après une transition", 2),
        ("transition à reprendre", 1),
    ] {
        let traces = capture
            .evenements()
            .iter()
            .filter(|e| e.starts_with("WARN") && e.contains("lecture impossible"))
            .filter(|e| e.contains(lecture))
            .count();
        assert_eq!(traces, attendu, "{lecture} : {:?}", capture.evenements());
    }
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
            &[ecriture],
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
/// l'écart ; la transition de 2029 (convenu → reçu) la reprend pour
/// les 40,50 déclarés en 2028.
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
    assert_eq!(
        retire(&v, "invoice", f),
        vec![(m.c.tva_due, dec!(40.50), dec!(500))]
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
        AvisAnnulation, COTES_FOURNISSEUR, avis_de_l_annulation_in,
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
        let remis = avis_de_l_annulation_in(
            &mut tx,
            m.c.seeded.company_id,
            COTES_FOURNISSEUR,
            ecriture,
            &[],
            inverse,
            Vec::new(),
        )
        .await;
        let montants: Vec<Decimal> = remis
            .iter()
            .map(|a| match a {
                AvisAnnulation::Differe(d) => d.tax,
                autre => panic!("avis inattendu : {autre:?}"),
            })
            .collect();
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

// ---------------------------------------------------------------------------
// Story 87-7a — contre-passer une écriture de transition
// ---------------------------------------------------------------------------

/// `POST /journal-entries/{id}/reverse` avec le corps `corps` ; statut et réponse.
async fn contre_passer_avec(m: &M, entry_id: i64, corps: Value) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/journal-entries/{entry_id}/reverse"),
        corps,
    )
    .await
}

fn confirme() -> Value {
    json!({ "acknowledgeSettledTransition": true })
}

/// L'écriture de la transition passée (`vue`) qui porte sur la pièce `(kind, id)`.
fn ecriture_de_la_piece(vue: &Value, kind: &str, id: i64) -> i64 {
    vue["posted"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["pieceKind"] == kind && e["pieceId"] == id)
        .unwrap_or_else(|| panic!("{kind} {id} absente de {vue}"))["journalEntryId"]
        .as_i64()
        .unwrap()
}

/// La contre-passation de l'écriture `id` : `(identifiant, date)`.
async fn contre_passation_de(m: &M, id: i64) -> (i64, chrono::NaiveDate) {
    sqlx::query_as("SELECT id, entry_date FROM journal_entries WHERE reverses_entry_id = ?")
        .bind(id)
        .fetch_one(&m.c.pool)
        .await
        .unwrap()
}

/// L'acteur, la clé d'API et les `details` de la dernière contre-passation tracée.
async fn trace_de_contre_passation(m: &M) -> (String, Option<i64>, Value) {
    let (acteur, cle, details): (String, Option<i64>, Vec<u8>) = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id, details_json FROM audit_log \
         WHERE action = 'journal_entry.reversed' ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&m.c.pool)
    .await
    .unwrap();
    (acteur, cle, serde_json::from_slice(&details).unwrap())
}

/// Un achat à l'impôt sur les acquisitions (1 000 à 8,1 %, déductible).
async fn acquisition_1000(m: &M, date: &str) -> i64 {
    let acq = code(
        &m.c.pool,
        m.c.seeded.company_id,
        ("Q1", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    facture_fournisseur_lignes(
        m,
        date,
        vec![
            json!({ "description": "Prestation étrangère", "quantity": "1",
            "unitPrice": "1000", "vatRate": "0", "expenseAccountId": m.charge,
            "vatCodeId": acq }),
        ],
    )
    .await
}

/// Coupe l'exercice du montage en exercices annuels 2026, 2027 et 2028.
async fn exercices_annuels(m: &M) {
    let cid = m.c.seeded.company_id;
    sqlx::query(
        "UPDATE fiscal_years SET name = 'Exercice 2026', start_date = '2026-01-01', \
         end_date = '2026-12-31' WHERE company_id = ?",
    )
    .bind(cid)
    .execute(&m.c.pool)
    .await
    .unwrap();
    for annee in [2027, 2028] {
        sqlx::query(
            "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
             VALUES (?, ?, ?, ?, 'Open')",
        )
        .bind(cid)
        .bind(format!("Exercice {annee}"))
        .bind(d(annee, 1, 1))
        .bind(d(annee, 12, 31))
        .execute(&m.c.pool)
        .await
        .unwrap();
    }
}

async fn statut_de_l_exercice(m: &M, annee: i32, statut: &str) {
    let n = sqlx::query(
        "UPDATE fiscal_years SET status = ? WHERE company_id = ? AND YEAR(start_date) = ?",
    )
    .bind(statut)
    .bind(m.c.seeded.company_id)
    .bind(annee)
    .execute(&m.c.pool)
    .await
    .unwrap()
    .rows_affected();
    assert_eq!(n, 1);
}

/// T-1 (AC-1), convenu → reçu — au 10.8.2027, une vente et un achat de 2026 dont la
/// transition se contre-passe : écritures au 1.1.2027, 2026 inchangé, 2027 à zéro,
/// différés à zéro. Une écriture ordinaire se contre-passe toujours au jour.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contre_passation_a_la_date_de_la_transition_convenu_vers_recu(pool: MySqlPool) {
    let m = monter(&pool).await;
    m.horloge.regler(instant("2027-08-10T10:00:00Z"));
    facture_1081(&m, "2026-03-10").await;
    facture_fournisseur(&m, "2026-11-10").await;
    let t27 = transitionner(&m, 2027).await;
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2026, 1), dec!(81)), ((2027, 1), dec!(-81))])
    );
    contre_passer_la_transition(&m, &t27).await;
    for e in t27["posted"]["entries"].as_array().unwrap() {
        let (_, date) = contre_passation_de(&m, e["journalEntryId"].as_i64().unwrap()).await;
        assert_eq!(date, d(2027, 1, 1));
    }
    assert_eq!(par_periode(&m).await, attendu(&[((2026, 1), dec!(81))]));
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2026, 4), dec!(81))])
    );
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    // L'écriture ordinaire : au jour.
    let o = ecriture_simple(
        &m,
        "2027-03-01",
        m.c.seeded.accounts["1000"],
        m.charge,
        "10.00",
    )
    .await;
    contre_passer(&m, o).await;
    assert_eq!(contre_passation_de(&m, o).await.1, d(2027, 8, 10));
}

/// T-1 (AC-1), reçu → convenu — la transition de 2028 contre-passée au 10.8.2028 :
/// datée du 1.1.2028, aucune période ne porte rien, l'attente d'origine revient.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contre_passation_a_la_date_de_la_transition_recu_vers_convenu(pool: MySqlPool) {
    let m = monter(&pool).await;
    facture_1081(&m, "2027-03-10").await;
    facture_fournisseur(&m, "2027-11-10").await;
    let t28 = transitionner(&m, 2028).await;
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(81))]));
    m.horloge.regler(instant("2028-08-10T10:00:00Z"));
    contre_passer_la_transition(&m, &t28).await;
    for e in t28["posted"]["entries"].as_array().unwrap() {
        let (_, date) = contre_passation_de(&m, e["journalEntryId"].as_i64().unwrap()).await;
        assert_eq!(date, d(2028, 1, 1));
    }
    assert_eq!(par_periode(&m).await, attendu(&[]));
    assert_eq!(par_periode_de(&m, "inputTax").await, attendu(&[]));
    assert_eq!(solde(&m, m.dif).await, dec!(-81));
    assert_eq!(solde(&m, m.dif_achat).await, dec!(81));
}

/// T-2 (AC-1) — les empêchements s'appliquent au 1.1.2027, rien n'est écrit, et
/// chacun a son issue : décompte 2027/1 déposé (texte propre), exercice 2027 clos,
/// 2028 clos, verrou, compte gelé ; `201` une fois tout rouvert.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contre_passation_d_une_transition_empechee_puis_admise(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    common::xml_tva::uid_valide(&pool, cid).await;
    exercices_annuels(&m).await;
    facture_1081(&m, "2026-03-10").await;
    let e = ecriture_de(&transitionner(&m, 2027).await);
    let refuse = async |statut: u16, code: &str| {
        let avant = empreinte_des_livres(&m).await;
        let (s, r) = contre_passer_avec(&m, e, Value::Null).await;
        assert_eq!((s, code_erreur(&r)), (statut, code), "{r}");
        assert_eq!(
            empreinte_des_livres(&m).await,
            avant,
            "{code} : rien d'écrit"
        );
        r
    };
    let executer = async |sql: &str| {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(cid)
            .execute(&pool)
            .await
            .unwrap();
    };
    statut_de_l_exercice(&m, 2027, "Closed").await;
    refuse(400, "FISCAL_YEAR_CLOSED").await;
    statut_de_l_exercice(&m, 2027, "Open").await;
    statut_de_l_exercice(&m, 2028, "Closed").await;
    refuse(400, "LATER_FISCAL_YEAR_CLOSED").await;
    statut_de_l_exercice(&m, 2028, "Open").await;
    executer("UPDATE companies SET books_locked_through = '2027-03-31' WHERE id = ?").await;
    refuse(400, "PERIOD_LOCKED").await;
    executer("UPDATE companies SET books_locked_through = NULL WHERE id = ?").await;
    executer(
        "UPDATE accounts SET frozen_full_through = '2027-03-31' \
         WHERE company_id = ? AND number = '2201'",
    )
    .await;
    refuse(409, "ACCOUNT_FROZEN").await;
    executer("UPDATE accounts SET frozen_full_through = NULL WHERE company_id = ?").await;
    // Le décompte déposé : le texte dit la réouverture, non une autre date.
    deposer(&m, 2027, 1).await;
    let r = refuse(409, "VAT_PERIOD_FILED").await;
    assert_eq!(
        message_fr(&r),
        "Le décompte de la période du 01.01.2027 au 31.03.2027 est déposé. Un administrateur \
         doit d'abord le rouvrir ; contre-passez ensuite la transition, puis déposez un \
         rectificatif."
    );
    let (rid, v): (i64, i64) =
        sqlx::query_as("SELECT id, version FROM vat_returns WHERE company_id = ?")
            .bind(cid)
            .fetch_one(&pool)
            .await
            .unwrap();
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{rid}/reopen"),
        json!({ "version": v, "motif": "Transition à défaire" }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    contre_passer(&m, e).await;
    assert_eq!(par_periode(&m).await, attendu(&[((2026, 1), dec!(81))]));
}

/// T-3 (AC-2) — la route « exercice suivant » refuse la seule écriture nommée par
/// l'audit, après les empêchements ; `vatTransitionDate` la date, exercice ouvert
/// comme clos, et vaut `null` pour sa contre-passation et une écriture ordinaire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn exercice_suivant_et_date_de_transition(pool: MySqlPool) {
    let m = monter(&pool).await;
    exercices_annuels(&m).await;
    let a = facture_1081(&m, "2026-03-10").await;
    let b = facture_1081(&m, "2026-03-11").await;
    let ordinaire = ecriture_simple(
        &m,
        "2027-03-01",
        m.c.seeded.accounts["1000"],
        m.charge,
        "10.00",
    )
    .await;
    let t27 = transitionner(&m, 2027).await;
    let (vivante, defaite) = (
        ecriture_de_la_piece(&t27, "invoice", a),
        ecriture_de_la_piece(&t27, "invoice", b),
    );
    contre_passer(&m, defaite).await;
    let (cp, _) = contre_passation_de(&m, defaite).await;
    let date = async |id: i64| {
        let (s, fiche) = get(&m.c, &format!("/api/v1/journal-entries/{id}")).await;
        assert_eq!(s, 200, "{fiche}");
        fiche["vatTransitionDate"].clone()
    };
    assert_eq!(date(vivante).await, "2027-01-01");
    assert_eq!(date(cp).await, Value::Null);
    assert_eq!(date(ordinaire).await, Value::Null);
    statut_de_l_exercice(&m, 2027, "Closed").await;
    assert_eq!(date(vivante).await, "2027-01-01", "exercice clos");
    let suivant = async |id: i64| {
        post(
            &m.c,
            &format!("/api/v1/journal-entries/{id}/reverse-at-next-fiscal-year-start"),
            Value::Null,
        )
        .await
    };
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = suivant(vivante).await;
    assert_eq!((s, code_erreur(&r)), (409, "VAT_TRANSITION_ENTRY"), "{r}");
    assert_eq!(
        message_fr(&r),
        "Une écriture de transition TVA se contre-passe à sa propre date : employez « \
         Contre-passer »."
    );
    let (s, r) = suivant(cp).await;
    assert_eq!((s, code_erreur(&r)), (409, "IS_A_REVERSAL"), "{r}");
    let (s, r) = suivant(defaite).await;
    assert_eq!((s, code_erreur(&r)), (409, "ALREADY_REVERSED"), "{r}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
    let (s, r) = suivant(ordinaire).await;
    assert_eq!(s, 201, "{r}");
}

/// Un avis attendu : `409 VAT_TRANSITION_ENTRY_SETTLED`, rien d'écrit ; vérifie la
/// pièce, le sens, les comptes de TVA et les genres de `since`, rend les `details`.
async fn avis(
    m: &M,
    entry_id: i64,
    (kind, piece): (&str, i64),
    sens: &str,
    tva: &[(&str, &str)],
    depuis: &[&str],
) -> Value {
    let avant = empreinte_des_livres(m).await;
    let (s, r) = contre_passer_avec(m, entry_id, Value::Null).await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_TRANSITION_ENTRY_SETTLED"),
        "{r}"
    );
    assert_eq!(empreinte_des_livres(m).await, avant, "rien d'écrit");
    let det = &r["error"]["details"];
    assert_eq!(det["pieceKind"], kind, "{r}");
    assert_eq!(det["pieceId"], piece, "{r}");
    assert_eq!(det["direction"], sens, "{r}");
    let comptes: Vec<(&str, &str)> = det["vat"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            assert!(!v["accountName"].as_str().unwrap().is_empty(), "{r}");
            (
                v["accountNumber"].as_str().unwrap(),
                v["amount"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(comptes, tva, "{r}");
    let genres: Vec<&str> = det["since"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["kind"].as_str().unwrap())
        .collect();
    assert_eq!(genres, depuis, "{r}");
    det.clone()
}

/// T-5 (AC-4, AC-6) — l'avis pour chaque genre de geste : encaissée en entier, en
/// partie, soldée en perte, règlement groupé, achat payé, acquisition (deux
/// comptes), sans impôt ; pièce, sens, période, TVA déplacée et gestes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contre_passation_apres_un_geste_avertie(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let entiere = facture_1081(&m, "2026-03-10").await;
    let partielle = facture_1081(&m, "2026-03-11").await;
    let perdue = facture_1081(&m, "2026-03-12").await;
    let g1 = facture_1081(&m, "2026-12-05").await;
    let g2 = facture_540(&m, "2026-12-06").await;
    let sans_impot = facture(&m, "2026-03-13", vec![ligne(m.export, "500", "0")]).await;
    let achat = facture_fournisseur(&m, "2026-11-10").await;
    let acquisition = acquisition_1000(&m, "2026-11-11").await;
    let t27 = transitionner(&m, 2027).await;
    let de = |kind: &str, id: i64| ecriture_de_la_piece(&t27, kind, id);
    let reglement = regle(&m, entiere, "1081", "2027-04-10").await;
    regle(&m, partielle, "540.50", "2027-04-11").await;
    regle(&m, perdue, "400", "2027-04-12").await;
    let (s, r) = solder(&m, perdue, "bad_debt", "2027-05-10").await;
    assert!(s == 200 || s == 201, "{r}");
    regle(&m, sans_impot, "500", "2027-04-13").await;
    let t = transaction_bancaire(&m, b, dec!(1621.50), "2027-01-10").await;
    accepter(
        &m,
        b,
        json!({ "type": "invoice_group", "bankTransactionId": t, "invoiceIds": [g1, g2] }),
    )
    .await;
    payer(&m, achat, "2027-04-15").await;
    payer(&m, acquisition, "2027-04-16").await;
    const S: &str = "agreed_to_received";
    let x = avis(
        &m,
        de("invoice", entiere),
        ("invoice", entiere),
        S,
        &[("2200", "81.00")],
        &["settlement"],
    )
    .await;
    let (_, fiche) = get(&m.c, &format!("/api/v1/invoices/{entiere}")).await;
    assert_eq!(x["pieceLabel"], fiche["invoiceNumber"], "{x}");
    assert_eq!(x["entryDate"], "2027-01-01", "{x}");
    assert_eq!(
        x["period"],
        json!({ "from": "2027-01-01", "to": "2027-03-31" }),
        "{x}"
    );
    assert_eq!(
        x["since"][0]["journalEntryId"], reglement["journalEntryId"],
        "{x}"
    );
    assert_eq!(x["since"][0]["date"], "2027-04-10", "{x}");
    assert!(x["since"][0]["entryNumber"].as_i64().unwrap() > 0, "{x}");
    for (id, tva, depuis) in [
        (partielle, vec![("2200", "81.00")], vec!["settlement"]),
        (
            perdue,
            vec![("2200", "81.00")],
            vec!["write_off", "settlement"],
        ),
        (g2, vec![("2200", "40.50")], vec!["settlement"]),
        (sans_impot, vec![], vec!["settlement"]),
    ] {
        avis(&m, de("invoice", id), ("invoice", id), S, &tva, &depuis).await;
    }
    for (id, tva) in [
        (achat, vec![("1170", "81.00")]),
        (acquisition, vec![("1170", "81.00"), ("2200", "81.00")]),
    ] {
        avis(
            &m,
            de("supplierInvoice", id),
            ("supplierInvoice", id),
            S,
            &tva,
            &["payment"],
        )
        .await;
    }
}

/// T-5, T-6 (AC-4) — deux transitions : celle de 2027 avertit tant que celle de
/// 2028 vit ; reçu → convenu, le règlement de 2028 avertit de même, comme l'achat
/// payé par lot.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contre_passation_sous_une_autre_transition_avertie(pool: MySqlPool) {
    let m = monter(&pool).await;
    let deux = facture_1081(&m, "2026-03-10").await;
    let t27 = transitionner(&m, 2027).await;
    let recue = facture_1081(&m, "2027-03-10").await;
    let achat = facture_fournisseur(&m, "2027-11-10").await;
    let t28 = transitionner(&m, 2028).await;
    let e27 = ecriture_de_la_piece(&t27, "invoice", deux);
    let x = avis(
        &m,
        e27,
        ("invoice", deux),
        "agreed_to_received",
        &[("2200", "81.00")],
        &["transition"],
    )
    .await;
    let e28 = ecriture_de_la_piece(&t28, "invoice", deux);
    assert_eq!(x["since"][0]["journalEntryId"], e28, "{x}");
    assert_eq!(x["since"][0]["date"], "2028-01-01", "{x}");
    regle(&m, recue, "1081", "2028-04-10").await;
    avis(
        &m,
        ecriture_de_la_piece(&t28, "invoice", recue),
        ("invoice", recue),
        "received_to_agreed",
        &[("2200", "81.00")],
        &["settlement"],
    )
    .await;
    // L'achat reçu → convenu, payé par un lot confirmé.
    let (b, _) = banque(&m, "1020", IBAN).await;
    sqlx::query("UPDATE supplier_invoices SET creditor_iban = 'CH5604835012345678009'")
        .execute(&pool)
        .await
        .unwrap();
    let (s, lot) = post(
        &m.c,
        "/api/v1/payment-batches",
        json!({ "bankAccountId": b, "requestedExecutionDate": AUJOURD_HUI,
            "supplierInvoiceIds": [achat] }),
    )
    .await;
    assert_eq!(s, 200, "{lot}");
    let lot = lot["batch"]["id"].as_i64().unwrap();
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/payment-batches/{lot}/confirm"),
        json!({ "paymentDate": "2028-04-12" }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    avis(
        &m,
        ecriture_de_la_piece(&t28, "supplierInvoice", achat),
        ("supplierInvoice", achat),
        "received_to_agreed",
        &[("1170", "81.00")],
        &["payment"],
    )
    .await;
    // 2028 puis 2027 : sans confirmation.
    contre_passer(&m, e28).await;
    contre_passer(&m, e27).await;
}

/// T-6 (AC-4, AC-7) — sans geste **depuis** : un encaissement partiel daté de 2027
/// mais saisi avant la transition, un encaissement postérieur annulé → `201` sans
/// confirmation, l'audit ne porte rien de plus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contre_passation_sans_geste_depuis_non_avertie(pool: MySqlPool) {
    let m = monter(&pool).await;
    let avant = facture_1081(&m, "2026-03-10").await;
    let annulee = facture_1081(&m, "2026-03-11").await;
    regle(&m, avant, "540.50", "2027-01-15").await;
    let t27 = transitionner(&m, 2027).await;
    let r = regle(&m, annulee, "1081", "2027-04-10").await;
    let (s, r) = annuler_reglement(&m, annulee, &r["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    for id in [avant, annulee] {
        contre_passer(&m, ecriture_de_la_piece(&t27, "invoice", id)).await;
        let (_, _, details) = trace_de_contre_passation(&m).await;
        assert!(
            details.get("settledTransitionAcknowledged").is_none(),
            "{details}"
        );
    }
    // La confirmation d'une contre-passation sans objet ne s'y écrit pas non plus.
    let seule = facture_1081(&m, "2026-03-12").await;
    let e = ecriture_de_la_piece(&transitionner(&m, 2027).await, "invoice", seule);
    let (s, r) = contre_passer_avec(&m, e, confirme()).await;
    assert_eq!(s, 201, "{r}");
    let (_, _, details) = trace_de_contre_passation(&m).await;
    assert!(
        details.get("settledTransitionAcknowledged").is_none(),
        "{details}"
    );
}

/// T-7 (AC-5) — un règlement validé pendant que la contre-passation attend le
/// verrou de la facture est vu : avis, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contre_passation_voit_le_reglement_concurrent(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let e = ecriture_de(&transitionner(&m, 2027).await);
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM invoices WHERE id = ? FOR UPDATE")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    let url = format!("{}/api/v1/journal-entries/{e}/reverse", m.c.base_url);
    let (client, jeton) = (m.c.client.clone(), m.c.admin.clone());
    let attente = tokio::spawn(async move {
        let r = client.post(url).bearer_auth(jeton).send().await.unwrap();
        (r.status().as_u16(), r.json::<Value>().await.unwrap())
    });
    attendre_requete_en_cours(
        &pool,
        "SELECT id FROM invoices WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .await;
    // Le règlement concurrent, posé par SQL dans la transaction qui tient la facture.
    let reglement = sqlx::query(
        "INSERT INTO journal_entries \
         (company_id, fiscal_year_id, entry_number, entry_date, journal, description) \
         SELECT company_id, fiscal_year_id, entry_number + 1000, '2027-04-10', 'Banque', \
                'Encaissement concurrent' FROM journal_entries WHERE id = ?",
    )
    .bind(e)
    .execute(&mut *tx)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query(
        "INSERT INTO invoice_settlements \
         (company_id, invoice_id, journal_entry_id, amount, settled_on, settlement_type, \
          settlement_account_id) \
         VALUES (?, ?, ?, 100, '2027-04-10', 'internal_account', ?)",
    )
    .bind(m.c.seeded.company_id)
    .bind(id)
    .bind(reglement)
    .bind(m.c.seeded.accounts["1000"])
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let (s, r) = attente.await.unwrap();
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_TRANSITION_ENTRY_SETTLED"),
        "{r}"
    );
    let n: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(e)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(n, 0, "rien d'écrit");
}

/// T-7 (AC-5) — la contre-passation d'une transition incrémente la `version` de la
/// pièce, achat compris : un règlement préparé avant est refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_contre_passation_change_la_version_des_pieces(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let fid = facture_fournisseur(&m, "2026-11-10").await;
    let t27 = transitionner(&m, 2027).await;
    let v = version(&m, id).await.as_i64().unwrap();
    let v_achat = async || -> i64 {
        sqlx::query_scalar("SELECT version FROM supplier_invoices WHERE id = ?")
            .bind(fid)
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    let achat_avant = v_achat().await;
    contre_passer_la_transition(&m, &t27).await;
    assert_eq!(version(&m, id).await.as_i64().unwrap(), v + 1);
    assert_eq!(v_achat().await, achat_avant + 1);
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": "100", "settledOn": "2027-03-10", "version": v }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{r}"
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
}

/// T-8 (AC-6) — le corps, lu en octets sans regarder le `Content-Type` : vide,
/// `{}`, vide en JSON ou en formulaire → `201` sans avis ; un non-booléen → `400` ;
/// `null`, `false` et un non-JSON ne confirment pas. L'ordre : autre société `404`,
/// déjà contre-passée avant l'avis, période déposée après lui.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn corps_et_ordre_des_refus_de_la_contre_passation(pool: MySqlPool) {
    let m = monter(&pool).await;
    common::xml_tva::uid_valide(&pool, m.c.seeded.company_id).await;
    let mut libres = Vec::new();
    for jour in 10..14 {
        libres.push(facture_1081(&m, &format!("2026-03-{jour}")).await);
    }
    let reglee = facture_1081(&m, "2026-04-10").await;
    let deposee = facture_1081(&m, "2026-04-11").await;
    let t27 = transitionner(&m, 2027).await;
    let brut = async |id: i64, genre: Option<&str>, corps: &str| {
        let e = ecriture_de_la_piece(&t27, "invoice", id);
        let mut r =
            m.c.client
                .post(format!(
                    "{}/api/v1/journal-entries/{e}/reverse",
                    m.c.base_url
                ))
                .bearer_auth(&m.c.admin);
        if let Some(g) = genre {
            r = r.header("content-type", g).body(corps.to_string());
        }
        let r = r.send().await.unwrap();
        (r.status().as_u16(), r.json::<Value>().await.unwrap())
    };
    for (id, genre, corps) in [
        (libres[0], None, ""),
        (libres[1], Some("application/json"), "{}"),
        (libres[2], Some("application/json"), ""),
        (libres[3], Some("application/x-www-form-urlencoded"), ""),
    ] {
        let (s, r) = brut(id, genre, corps).await;
        assert_eq!(s, 201, "{genre:?} « {corps} » : {r}");
    }
    regle(&m, reglee, "1081", "2027-04-10").await;
    regle(&m, deposee, "1081", "2027-04-11").await;
    let j = Some("application/json");
    let avant = empreinte_des_livres(&m).await;
    for corps in [
        r#"{"acknowledgeSettledTransition":"oui"}"#,
        r#"{"acknowledgeSettledTransition":1}"#,
    ] {
        let (s, r) = brut(reglee, j, corps).await;
        assert_eq!(s, 400, "{corps} : {r}");
    }
    for corps in [
        "null",
        "pas du JSON",
        r#"{"acknowledgeSettledTransition":null}"#,
        r#"{"acknowledgeSettledTransition":false}"#,
    ] {
        let (s, r) = brut(reglee, j, corps).await;
        assert_eq!(
            (s, code_erreur(&r)),
            (409, "VAT_TRANSITION_ENTRY_SETTLED"),
            "{corps} : {r}"
        );
    }
    // Une autre société ne voit pas l'écriture.
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre fictive SA', 'Rue fictive 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let admin_autre: i64 = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES ('admin-autre', ?, 'Admin', TRUE, ?) RETURNING id",
    )
    .bind(kesh_db::test_fixtures::ADMIN_PASSWORD_HASH)
    .bind(autre)
    .fetch_one(&pool)
    .await
    .unwrap();
    let e = ecriture_de_la_piece(&t27, "invoice", reglee);
    let r =
        m.c.client
            .post(format!(
                "{}/api/v1/journal-entries/{e}/reverse",
                m.c.base_url
            ))
            .bearer_auth(forge_jwt(admin_autre, "Admin", autre))
            .json(&confirme())
            .send()
            .await
            .unwrap();
    assert_eq!(r.status().as_u16(), 404);
    assert_eq!(empreinte_des_livres(&m).await, avant, "rien d'écrit");
    // Déjà contre-passée, avec un geste : le motif ordinaire, non l'avis.
    let (s, r) = brut(reglee, j, r#"{"acknowledgeSettledTransition":true}"#).await;
    assert_eq!(s, 201, "{r}");
    let (s, r) = brut(reglee, None, "").await;
    assert_eq!((s, code_erreur(&r)), (409, "ALREADY_REVERSED"), "{r}");
    // Période déposée, avec un geste : l'avis d'abord, puis la période.
    deposer(&m, 2027, 1).await;
    let (s, r) = brut(deposee, None, "").await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_TRANSITION_ENTRY_SETTLED"),
        "{r}"
    );
    let (s, r) = brut(deposee, j, r#"{"acknowledgeSettledTransition":true}"#).await;
    assert_eq!((s, code_erreur(&r)), (409, "VAT_PERIOD_FILED"), "{r}");
}

/// T-9 (AC-6, AC-7, « confirme quand même »), convenu → reçu — deux encaissements
/// de 540,50 (10.4 et 10.7.2027), contre-passation confirmée : 162 en tout (81 en
/// 2026/1, 40,50 en 2027/2 et 2027/3), attente à l'envers ; l'audit garde les faits
/// de l'avis. Ressaisir trop tôt est refusé ; tout défait puis ressaisi : 81 en
/// 2026/1, rien ensuite.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn confirmer_quand_meme_puis_reparer_convenu_vers_recu(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let e = ecriture_de(&transitionner(&m, 2027).await);
    let un = regle(&m, id, "540.50", "2027-04-10").await;
    let deux = regle(&m, id, "540.50", "2027-07-10").await;
    let faits = avis(
        &m,
        e,
        ("invoice", id),
        "agreed_to_received",
        &[("2200", "81.00")],
        &["settlement", "settlement"],
    )
    .await;
    let (s, r) = contre_passer_avec(&m, e, confirme()).await;
    assert_eq!(s, 201, "{r}");
    let (acteur, _, details) = trace_de_contre_passation(&m).await;
    assert_eq!(acteur, "user");
    assert_eq!(details["settledTransitionAcknowledged"], faits, "{details}");
    assert_eq!(
        par_periode(&m).await,
        attendu(&[
            ((2026, 1), dec!(81)),
            ((2027, 2), dec!(40.50)),
            ((2027, 3), dec!(40.50)),
        ])
    );
    assert_eq!(solde(&m, m.dif).await, dec!(81), "attente à −81");
    // Défaire le plus récent seul, puis ressaisir : trop tôt.
    let (s, r) = annuler_reglement(&m, id, &deux["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    let avant = empreinte_des_livres(&m).await;
    let v = version(&m, id).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": "540.50", "settledOn": "2027-07-10", "version": v }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_DEFERRED_BALANCE_INCONSISTENT"),
        "{r}"
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
    let (s, r) = annuler_reglement(&m, id, &un["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    regle(&m, id, "540.50", "2027-04-10").await;
    regle(&m, id, "540.50", "2027-07-10").await;
    assert_eq!(par_periode(&m).await, attendu(&[((2026, 1), dec!(81))]));
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// T-9, reçu → convenu, par une **clé d'API** — la clé est avertie elle aussi ;
/// confirmée, plus rien n'est déclaré (0), 81 restent en attente ; tout défait puis
/// ressaisi : 40,50 à la période de chaque paiement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn confirmer_quand_meme_puis_reparer_recu_vers_convenu(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-03-10").await;
    let e = ecriture_de(&transitionner(&m, 2028).await);
    let un = regle(&m, id, "540.50", "2028-02-10").await;
    let deux = regle(&m, id, "540.50", "2028-05-10").await;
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
    let par_cle = async |corps: Value| {
        let r =
            m.c.client
                .post(format!(
                    "{}/api/v1/journal-entries/{e}/reverse",
                    m.c.base_url
                ))
                .bearer_auth(&cle)
                .json(&corps)
                .send()
                .await
                .unwrap();
        (r.status().as_u16(), r.json::<Value>().await.unwrap())
    };
    let (s, r) = par_cle(json!({})).await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_TRANSITION_ENTRY_SETTLED"),
        "{r}"
    );
    let faits = r["error"]["details"].clone();
    let (s, r) = par_cle(confirme()).await;
    assert_eq!(s, 201, "{r}");
    let (acteur, cle_id, details) = trace_de_contre_passation(&m).await;
    assert_eq!(acteur, "api_key");
    assert!(cle_id.is_some());
    assert_eq!(details["settledTransitionAcknowledged"], faits, "{details}");
    assert_eq!(par_periode(&m).await, attendu(&[]));
    assert_eq!(solde(&m, m.dif).await, dec!(-81));
    for r in [&deux, &un] {
        let (s, r) = annuler_reglement(&m, id, &r["journalEntryId"]).await;
        assert_eq!(s, 200, "{r}");
    }
    regle(&m, id, "540.50", "2028-02-10").await;
    regle(&m, id, "540.50", "2028-05-10").await;
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2028, 1), dec!(40.50)), ((2028, 2), dec!(40.50))])
    );
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// T-9, deux transitions, celle de 2027 contre-passée et confirmée : 162 (2026/1 et
/// 2028/1) ; contre-passer aussi celle de 2028, puis encaisser : 81 en 2026/1.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn confirmer_quand_meme_puis_reparer_deux_transitions(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let e27 = ecriture_de(&transitionner(&m, 2027).await);
    let e28 = ecriture_de(&transitionner(&m, 2028).await);
    let (s, r) = contre_passer_avec(&m, e27, confirme()).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2026, 1), dec!(81)), ((2028, 1), dec!(81))])
    );
    contre_passer(&m, e28).await;
    regle(&m, id, "1081", "2027-04-10").await;
    assert_eq!(par_periode(&m).await, attendu(&[((2026, 1), dec!(81))]));
    assert_eq!(solde(&m, m.dif).await, Z);
}

// ---------------------------------------------------------------------------
// Story 87-7c — aucun règlement ni solde daté d'avant la transition
// ---------------------------------------------------------------------------

/// Un règlement par le compte interne `1000` ; statut et réponse.
async fn tenter_de_regler(m: &M, id: i64, montant: &str, le: &str) -> (u16, Value) {
    let v = version(m, id).await;
    post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": montant, "settledOn": le, "version": v }),
    )
    .await
}

async fn tenter_de_payer(m: &M, id: i64, le: &str) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id}/pay"),
        json!({ "settlementType": "internal_account",
            "accountId": m.c.seeded.accounts["1000"], "paymentDate": le }),
    )
    .await
}

/// Accepte des propositions de rapprochement ; rend `(accepted, failed)`.
async fn proposer(m: &M, banque: i64, propositions: Value) -> (Value, Value) {
    let (s, b) = post(
        &m.c,
        "/api/v1/reconciliation/accept",
        json!({ "bankAccountId": banque, "proposals": propositions }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    (b["accepted"].clone(), b["failed"].clone())
}

/// Le numéro affiché d'une pièce.
async fn libelle(m: &M, kind: &str, id: i64) -> Value {
    let (route, champ) = if kind == "invoice" {
        ("invoices", "invoiceNumber")
    } else {
        ("supplier-invoices", "internalNumber")
    };
    let (_, fiche) = get(&m.c, &format!("/api/v1/{route}/{id}")).await;
    assert!(fiche[champ].is_string(), "{fiche}");
    fiche[champ].clone()
}

/// Les `details` attendus du refus, l'écriture de transition `ecriture` seule
/// nommée, au plus tôt le `borne`.
async fn details_avant(m: &M, (kind, id): (&str, i64), ecriture: i64, borne: &str) -> Value {
    json!({ "pieceKind": kind, "pieceId": id, "pieceLabel": libelle(m, kind, id).await,
        "journalEntryIds": [ecriture], "notBefore": borne })
}

/// Le refus HTTP d'une date antérieure à la transition, message compris.
async fn refus_avant(m: &M, (s, r): (u16, Value), piece: (&str, i64), ecriture: i64, borne: &str) {
    refus_transition(s, &r, piece.0, piece.1);
    let attendus = details_avant(m, piece, ecriture, borne).await;
    assert_eq!(r["error"]["details"], attendus, "{r}");
    let jour = chrono::NaiveDate::parse_from_str(borne, "%Y-%m-%d")
        .unwrap()
        .format("%d.%m.%Y");
    assert_eq!(
        message_fr(&r),
        format!(
            "La facture {} a été reprise par la transition TVA du {jour}, et cette opération \
             est datée d'avant. Contre-passez d'abord l'écriture de transition de cette \
             facture, puis enregistrez l'opération à sa vraie date.",
            attendus["pieceLabel"].as_str().unwrap()
        )
    );
}

/// T-1 (AC-1, AC-2) — encaissement et les quatre natures de solde datés du
/// 20 décembre d'avant : refusés dans les deux sens, la facture et sa borne
/// nommées, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglement_et_soldes_dates_d_avant_la_transition_refuses(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (piece, annee, avant_date, borne) in [
        ("2026-03-10", 2027, "2026-12-20", "2027-01-01"),
        ("2027-03-10", 2028, "2027-12-20", "2028-01-01"),
    ] {
        let id = facture_1081(&m, piece).await;
        let t = transitionner(&m, annee).await;
        let e = ecriture_de_la_piece(&t, "invoice", id);
        let avant = empreinte_des_livres(&m).await;
        let r = tenter_de_regler(&m, id, "1081", avant_date).await;
        refus_avant(&m, r, ("invoice", id), e, borne).await;
        for nature in ["discount", "bad_debt", "bank_fees", "rounding"] {
            let r = solder(&m, id, nature, avant_date).await;
            refus_avant(&m, r, ("invoice", id), e, borne).await;
        }
        assert_eq!(
            empreinte_des_livres(&m).await,
            avant,
            "{annee} : rien d'écrit"
        );
    }
}

/// Les lignes `(compte, débit, crédit)` de l'écriture que nomme une réponse.
async fn comptes_de(m: &M, reponse: &Value) -> Vec<(i64, Decimal, Decimal)> {
    let id = reponse["journalEntryId"].as_i64().expect("journalEntryId");
    lignes(m, id)
        .await
        .into_iter()
        .map(|(c, d, k, _)| (c, d, k))
        .collect()
}

/// T-2 (AC-1) — au jour même de la transition, tout passe ; une facture que la
/// transition n'a pas reprise se règle encore en décembre 2026.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglement_et_soldes_au_jour_de_la_transition_admis(pool: MySqlPool) {
    let m = monter(&pool).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_bank_fees_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(m.escompte)
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let mut f = Vec::new();
    for jour in 10..15 {
        f.push(facture_1081(&m, &format!("2026-03-{jour}")).await);
    }
    transitionner(&m, 2027).await;
    // Les écritures d'une facture en attente, sans rien de plus ni de moins.
    let (caisse, creance) = (m.c.seeded.accounts["1000"], m.c.seeded.accounts["1100"]);
    let naissance = [(m.dif, dec!(81), Z), (m.c.tva_due, Z, dec!(81))];
    let r = regle(&m, f[0], "1081", "2027-01-01").await;
    let mut attendue = vec![(caisse, dec!(1081), Z), (creance, Z, dec!(1081))];
    attendue.extend(naissance);
    assert_eq!(comptes_de(&m, &r).await, attendue);
    // À trois centimes près : le dernier centime de TVA attend le solde (C-2a-2).
    let r = regle(&m, f[1], "1080.97", "2027-01-01").await;
    let mut attendue = vec![(caisse, dec!(1080.97), Z), (creance, Z, dec!(1080.97))];
    attendue.extend([(m.dif, dec!(80.99), Z), (m.c.tva_due, Z, dec!(80.99))]);
    assert_eq!(comptes_de(&m, &r).await, attendue);
    let arrondi: i64 = sqlx::query_scalar(
        "SELECT default_rounding_account_id FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(m.c.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    for (id, nature) in [
        (f[1], "rounding"),
        (f[2], "discount"),
        (f[3], "bad_debt"),
        (f[4], "bank_fees"),
    ] {
        let (s, r) = solder(&m, id, nature, "2027-01-01").await;
        assert!(s == 200 || s == 201, "{nature} : {r}");
        let attendue = match nature {
            "discount" | "bad_debt" => vec![
                (m.escompte, dec!(1000), Z),
                (m.dif, dec!(81), Z),
                (creance, Z, dec!(1081)),
            ],
            "bank_fees" => {
                let mut l = vec![(m.escompte, dec!(1081), Z), (creance, Z, dec!(1081))];
                l.extend(naissance);
                l
            }
            _ => vec![
                (arrondi, dec!(0.03), Z),
                (creance, Z, dec!(0.03)),
                (m.dif, dec!(0.01), Z),
                (m.c.tva_due, Z, dec!(0.01)),
            ],
        };
        assert_eq!(comptes_de(&m, &r).await, attendue, "{nature}");
    }
    let hors = facture_1081(&m, "2026-12-01").await;
    regle(&m, hors, "1081", "2026-12-20").await;
}

/// T-3 (AC-1, AC-2) — chaque chemin : fiche fournisseur, rapprochement client et
/// fournisseur, groupes client et fournisseur. Le refus nomme la facture, avec les
/// mêmes `details` partout, et les autres propositions du lot passent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn tous_les_chemins_de_reglement_refusent_une_date_d_avant(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let client = facture_1081(&m, "2026-12-01").await;
    let groupe = facture_1081(&m, "2026-12-02").await;
    let achat = facture_fournisseur(&m, "2026-12-01").await;
    let achat_groupe = facture_fournisseur(&m, "2026-12-02").await;
    let t27 = transitionner(&m, 2027).await;
    // Saisies après la transition : hors d'elle.
    let libre = facture(&m, "2026-12-03", vec![ligne(m.normal, "100", "8.1")]).await;
    let du_groupe = facture_540(&m, "2026-12-04").await;
    let achat_du_groupe = achat_540(&m, "2026-12-04").await;
    let e = |kind: &str, id: i64| ecriture_de_la_piece(&t27, kind, id);
    const B: &str = "2027-01-01";
    const LE: &str = "2026-12-20";
    let avant = empreinte_des_livres(&m).await;
    let r = tenter_de_payer(&m, achat, LE).await;
    let ea = e("supplierInvoice", achat);
    refus_avant(&m, r, ("supplierInvoice", achat), ea, B).await;
    let t = transaction_bancaire(&m, b, dec!(-1081), LE).await;
    let (ok, ko) = proposer(
        &m,
        b,
        json!([{ "type": "supplier_invoice", "bankTransactionId": t, "supplierInvoiceId": achat }]),
    )
    .await;
    assert_eq!(ok, json!([]));
    assert_eq!(
        ko,
        json!([{ "bankTransactionId": t, "errorCode": "VAT_TRANSITION_POSTED_FOR_PIECE",
            "details": details_avant(&m, ("supplierInvoice", achat), ea, B).await }])
    );
    for (montant, genre, champ, kind, reprise, autre) in [
        (
            dec!(1621.50),
            "invoice_group",
            "invoiceIds",
            "invoice",
            groupe,
            du_groupe,
        ),
        (
            dec!(-1621.50),
            "supplier_invoice_group",
            "supplierInvoiceIds",
            "supplierInvoice",
            achat_groupe,
            achat_du_groupe,
        ),
    ] {
        let t = transaction_bancaire(&m, b, montant, LE).await;
        let mut p = json!({ "type": genre, "bankTransactionId": t });
        p[champ] = json!([autre, reprise]);
        let (ok, ko) = proposer(&m, b, json!([p])).await;
        assert_eq!(ok, json!([]));
        assert_eq!(
            ko[0]["errorCode"], "VAT_TRANSITION_POSTED_FOR_PIECE",
            "{genre} : {ko}"
        );
        assert_eq!(
            ko[0]["details"],
            details_avant(&m, (kind, reprise), e(kind, reprise), B).await,
            "{genre} : {ko}"
        );
    }
    assert_eq!(empreinte_des_livres(&m).await, avant, "rien d'écrit");
    // Le rapprochement client, avec une autre proposition qui passe.
    let t1 = transaction_bancaire(&m, b, dec!(1081), LE).await;
    let t2 = transaction_bancaire(&m, b, dec!(108.10), LE).await;
    let (ok, ko) = proposer(
        &m,
        b,
        json!([
            { "type": "invoice", "bankTransactionId": t1, "invoiceId": client },
            { "type": "invoice", "bankTransactionId": t2, "invoiceId": libre }
        ]),
    )
    .await;
    assert_eq!(ok.as_array().unwrap().len(), 1, "{ok} {ko}");
    assert_eq!(ok[0]["bankTransactionId"], t2, "{ok}");
    assert_eq!(
        ko,
        json!([{ "bankTransactionId": t1, "errorCode": "VAT_TRANSITION_POSTED_FOR_PIECE",
            "details": details_avant(&m, ("invoice", client), e("invoice", client), B).await }])
    );
}

/// T-3 (AC-2) — un lot de paiement confirmé au 20.12.2026 est refusé en entier,
/// la facture reprise nommée ; sa transition contre-passée, il se confirme.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_de_paiement_date_d_avant_la_transition_refuse_en_entier(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let f = facture_fournisseur(&m, "2026-12-01").await;
    let t27 = transitionner(&m, 2027).await;
    let libre = achat_540(&m, "2026-12-02").await;
    sqlx::query("UPDATE supplier_invoices SET creditor_iban = 'CH5604835012345678009'")
        .execute(&pool)
        .await
        .unwrap();
    let (s, lot) = post(
        &m.c,
        "/api/v1/payment-batches",
        json!({ "bankAccountId": b, "requestedExecutionDate": AUJOURD_HUI,
            "supplierInvoiceIds": [libre, f] }),
    )
    .await;
    assert_eq!(s, 200, "{lot}");
    let chemin = format!(
        "/api/v1/payment-batches/{}/confirm",
        lot["batch"]["id"].as_i64().unwrap()
    );
    let e = ecriture_de_la_piece(&t27, "supplierInvoice", f);
    let avant = empreinte_des_livres(&m).await;
    let r = post(&m.c, &chemin, json!({ "paymentDate": "2026-12-20" })).await;
    refus_avant(&m, r, ("supplierInvoice", f), e, "2027-01-01").await;
    assert_eq!(empreinte_des_livres(&m).await, avant, "rien d'écrit");
    contre_passer(&m, e).await;
    let (s, r) = post(&m.c, &chemin, json!({ "paymentDate": "2026-12-20" })).await;
    assert_eq!(s, 200, "{r}");
}

/// T-4 (AC-1) — le geste entier au 10 août `an + 1` : contre-passer la transition,
/// puis enregistrer les opérations au 20 décembre `an`. `ventes` : `taxDue` attendu ;
/// l'impôt préalable de l'achat et de l'acquisition, 162 en `an`/4 ; rien ensuite,
/// différés à zéro.
async fn le_geste_entier(m: &M, an: i32, ventes: &[((i32, u32), Decimal)]) {
    let vente = facture_1081(m, &format!("{an}-03-10")).await;
    let achat = facture_fournisseur(m, &format!("{an}-11-10")).await;
    let acquisition = acquisition_1000(m, &format!("{an}-11-11")).await;
    let t = transitionner(m, an + 1).await;
    m.horloge
        .regler(instant(&format!("{}-08-10T10:00:00Z", an + 1)));
    contre_passer_la_transition(m, &t).await;
    let le = format!("{an}-12-20");
    regle(m, vente, "1081", &le).await;
    payer(m, achat, &le).await;
    payer(m, acquisition, &le).await;
    assert_eq!(par_periode(m).await, attendu(ventes));
    assert_eq!(
        par_periode_de(m, "inputTax").await,
        attendu(&[((an, 4), dec!(162))])
    );
    assert_eq!(solde(m, m.dif).await, Z);
    assert_eq!(solde(m, m.dif_achat).await, Z);
}

/// T-4, convenu → reçu : la vente à sa période, l'acquisition à la sienne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglement_antidate_apres_la_contre_passation_convenu(pool: MySqlPool) {
    let m = monter(&pool).await;
    let ventes = [((2026, 1), dec!(81)), ((2026, 4), dec!(81))];
    le_geste_entier(&m, 2026, &ventes).await;
}

/// T-4, reçu → convenu : la vente et l'acquisition à leur paiement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglement_antidate_apres_la_contre_passation_recu(pool: MySqlPool) {
    let m = monter(&pool).await;
    le_geste_entier(&m, 2027, &[((2027, 4), dec!(162))]).await;
}

/// T-5 (AC-1, AC-2) — le décompte de la période de l'opération déposé : c'est la
/// transition qui est nommée, non la période.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_transition_se_dit_avant_la_periode_deposee(pool: MySqlPool) {
    let m = monter(&pool).await;
    common::xml_tva::uid_valide(&pool, m.c.seeded.company_id).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let e = ecriture_de(&transitionner(&m, 2027).await);
    deposer(&m, 2026, 4).await;
    let r = tenter_de_regler(&m, id, "1081", "2026-12-20").await;
    refus_avant(&m, r, ("invoice", id), e, "2027-01-01").await;
}

/// T-5 (AC-1, AC-2) — l'exercice de l'opération clos : `FISCAL_YEAR_INVALID` à
/// l'encaissement, au solde, au rapprochement et en groupe, des deux côtés, avec la
/// date de valeur ; contre-passer n'y servirait à rien. Rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn exercice_clos_avant_la_transition_dit_l_exercice(pool: MySqlPool) {
    let m = monter(&pool).await;
    exercices_annuels(&m).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let f = facture_1081(&m, "2026-12-01").await;
    let g = facture_540(&m, "2026-12-02").await;
    let a = facture_fournisseur(&m, "2026-12-01").await;
    let c = achat_540(&m, "2026-12-02").await;
    transitionner(&m, 2027).await;
    statut_de_l_exercice(&m, 2026, "Closed").await;
    let avant = empreinte_des_livres(&m).await;
    const LE: &str = "2026-12-20";
    for (s, r) in [
        tenter_de_regler(&m, f, "1081", LE).await,
        solder(&m, f, "discount", LE).await,
        tenter_de_payer(&m, a, LE).await,
    ] {
        assert_eq!((s, code_erreur(&r)), (400, "FISCAL_YEAR_INVALID"), "{r}");
    }
    for (montant, proposition) in [
        (dec!(1081), json!({ "type": "invoice", "invoiceId": f })),
        (
            dec!(-1081),
            json!({ "type": "supplier_invoice", "supplierInvoiceId": a }),
        ),
        (
            dec!(1621.50),
            json!({ "type": "invoice_group", "invoiceIds": [f, g] }),
        ),
        (
            dec!(-1621.50),
            json!({ "type": "supplier_invoice_group", "supplierInvoiceIds": [a, c] }),
        ),
    ] {
        let t = transaction_bancaire(&m, b, montant, LE).await;
        let mut p = proposition;
        p["bankTransactionId"] = json!(t);
        let (ok, ko) = proposer(&m, b, json!([p])).await;
        assert_eq!(ok, json!([]), "{ko}");
        assert_eq!(
            ko,
            json!([{ "bankTransactionId": t, "errorCode": "FISCAL_YEAR_INVALID",
                "details": { "valueDate": LE } }]),
            "{montant}"
        );
    }
    assert_eq!(empreinte_des_livres(&m).await, avant, "rien d'écrit");
}

/// T-6 (AC-1) — deux transitions vivantes : la plus récente est la borne ; elle
/// contre-passée, l'autre pour une date de 2026, aucune pour une date de 2027.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_transitions_la_plus_recente_est_la_borne(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let e27 = ecriture_de(&transitionner(&m, 2027).await);
    let e28 = ecriture_de(&transitionner(&m, 2028).await);
    let p = ("invoice", id);
    for le in ["2026-12-20", "2027-04-10"] {
        let r = tenter_de_regler(&m, id, "100", le).await;
        refus_avant(&m, r, p, e28, "2028-01-01").await;
    }
    contre_passer(&m, e28).await;
    let r = tenter_de_regler(&m, id, "100", "2026-12-20").await;
    refus_avant(&m, r, p, e27, "2027-01-01").await;
    regle(&m, id, "100", "2027-04-10").await;
}

/// T-7 (AC-4), convenu → reçu — un paiement partiel de décembre retrouvé : toutes
/// les écritures contre-passées, 540,50 au 20.12.2026, transition confirmée de
/// nouveau, reste payé le 10.5.2027 → 2026/1 81, 2027/1 −40,50, 2027/2 +40,50.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paiement_partiel_antidate_puis_transition_repassee_convenu(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let t27 = transitionner(&m, 2027).await;
    contre_passer_la_transition(&m, &t27).await;
    regle(&m, id, "540.50", "2026-12-20").await;
    transitionner(&m, 2027).await;
    regle(&m, id, "540.50", "2027-05-10").await;
    assert_eq!(
        par_periode(&m).await,
        attendu(&[
            ((2026, 1), dec!(81)),
            ((2027, 1), dec!(-40.50)),
            ((2027, 2), dec!(40.50)),
        ])
    );
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// T-7 (AC-4), reçu → convenu — de même : 40,50 en 2027/4 au paiement, 40,50 en
/// 2028/1 à la transition, rien au paiement du reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paiement_partiel_antidate_puis_transition_repassee_recu(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-03-10").await;
    let t28 = transitionner(&m, 2028).await;
    contre_passer_la_transition(&m, &t28).await;
    regle(&m, id, "540.50", "2027-12-20").await;
    transitionner(&m, 2028).await;
    regle(&m, id, "540.50", "2028-05-10").await;
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2027, 4), dec!(40.50)), ((2028, 1), dec!(40.50))])
    );
    assert_eq!(solde(&m, m.dif).await, Z);
}

// ---------------------------------------------------------------------------
// Stories 87-7b1 et 87-7b2 — la table des états et des gestes
// ---------------------------------------------------------------------------

/// Le montage des années alternées de 2026 à 2030, `premier` étant le mode de
/// 2026 ; l'horloge au 30.6.2030.
async fn monter_alterne(pool: &MySqlPool, premier: VatConsideration) -> M {
    let m = monter(pool).await;
    m.horloge.regler(instant("2030-06-30T10:00:00Z"));
    for annee in 2026..=2030_i32 {
        let recu = (annee % 2 == 0) == (premier == VatConsideration::Received);
        sqlx::query(
            "INSERT INTO vat_years (company_id, year, method, periodicity, consideration, \
                                    received_authorized_on, afc_reference) \
             VALUES (?, ?, 'effective', 'quarterly', ?, ?, ?) \
             ON DUPLICATE KEY UPDATE consideration = VALUES(consideration), \
             received_authorized_on = VALUES(received_authorized_on), \
             afc_reference = VALUES(afc_reference)",
        )
        .bind(m.c.seeded.company_id)
        .bind(annee)
        .bind(if recu { "received" } else { "agreed" })
        .bind(recu.then(|| d(annee - 1, 12, 1)))
        .bind(recu.then_some("Décision fictive"))
        .execute(pool)
        .await
        .unwrap();
    }
    m
}

/// Les états d'une facture encore entièrement due (table de la fiche 87-7b1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Etat {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    M1,
    M2,
    M3,
}

impl Etat {
    /// Le mode de 2026, celui de l'écriture de vente.
    fn premier(self) -> VatConsideration {
        match self {
            Etat::A | Etat::C | Etat::E | Etat::G | Etat::M2 | Etat::M3 => VatConsideration::Agreed,
            Etat::B | Etat::D | Etat::F | Etat::H | Etat::M1 => VatConsideration::Received,
        }
    }

    /// La dernière année dont la transition est passée (2026 : aucune).
    fn derniere(self) -> i32 {
        match self {
            Etat::A | Etat::B => 2026,
            Etat::C | Etat::D | Etat::M1 | Etat::M3 => 2027,
            Etat::E | Etat::F | Etat::M2 => 2028,
            Etat::G | Etat::H => 2029,
        }
    }

    /// La colonne « Différé ».
    fn differe(self) -> Decimal {
        match self {
            Etat::A | Etat::D | Etat::E | Etat::H => Z,
            Etat::B | Etat::C | Etat::F | Etat::G => dec!(81),
            Etat::M1 | Etat::M2 | Etat::M3 => dec!(40.50),
        }
    }

    /// La colonne « Ordinaire » : le complément à 81.
    fn ordinaire(self) -> Decimal {
        dec!(81) - self.differe()
    }

    /// La colonne « Déclaré jusque-là, par période ».
    fn declare(self) -> Vec<((i32, u32), Decimal)> {
        let (plus, moins, demi) = (dec!(81), dec!(-81), dec!(40.50));
        match self {
            Etat::A => vec![((2026, 1), plus)],
            Etat::B => vec![],
            Etat::C => vec![((2026, 1), plus), ((2027, 1), moins)],
            Etat::D => vec![((2027, 1), plus)],
            Etat::E => vec![((2026, 1), plus), ((2027, 1), moins), ((2028, 1), plus)],
            Etat::F => vec![((2027, 1), plus), ((2028, 1), moins)],
            Etat::G => vec![
                ((2026, 1), plus),
                ((2027, 1), moins),
                ((2028, 1), plus),
                ((2029, 1), moins),
            ],
            Etat::H => vec![((2027, 1), plus), ((2028, 1), moins), ((2029, 1), plus)],
            Etat::M1 => vec![((2027, 1), demi)],
            Etat::M2 => vec![((2026, 1), plus), ((2027, 1), moins), ((2028, 1), demi)],
            Etat::M3 => vec![((2026, 1), plus), ((2027, 1), -demi)],
        }
    }
}

/// Une facture de 1 081 mise dans l'état `e` (montage [`monter_alterne`] du
/// premier mode de l'état).
async fn mettre_en(m: &M, e: Etat) -> i64 {
    mettre_toutes_en(m, e, 1).await[0]
}

/// `n` factures de 1 081 mises dans l'état `e`.
async fn mettre_toutes_en(m: &M, e: Etat, n: usize) -> Vec<i64> {
    let mut ids = Vec::new();
    for _ in 0..n {
        ids.push(facture_1081(m, "2026-03-10").await);
    }
    passer_en(m, e, &ids, "540.50").await;
    ids
}

/// Mène les factures `ids`, datées de 2026 et entièrement dues, à l'état `e` ;
/// `moitie` : l'encaissement annulé des états mêlés.
async fn passer_en(m: &M, e: Etat, ids: &[i64], moitie: &str) {
    let paye = match e {
        Etat::M1 | Etat::M3 => Some(("2026-10-10", 2026)),
        Etat::M2 => Some(("2027-10-10", 2027)),
        _ => None,
    };
    let mut ecritures = Vec::new();
    for annee in 2026..=e.derniere() {
        if annee > 2026 {
            transitionner(m, annee).await;
        }
        if let Some((le, quand)) = paye
            && quand == annee
        {
            for id in ids {
                let r = regle(m, *id, moitie, le).await;
                ecritures.push((*id, r["journalEntryId"].clone()));
            }
        }
    }
    for (id, ecriture) in ecritures {
        let (s, r) = annuler_reglement(m, id, &ecriture).await;
        assert_eq!(s, 200, "{r}");
    }
}

/// `champ` par **semestre**, de 2026/1 à 2030/2, les semestres nuls retirés.
async fn par_semestre_de(m: &M, champ: &str) -> Vec<((i32, u32), Decimal)> {
    let mut v = Vec::new();
    for annee in 2026..=2030 {
        for (s, trimestres) in [(1, [1, 2]), (2, [3, 4])] {
            let t = total_au_formulaire(m, champ, &trimestres.map(|t| (annee, t))).await;
            if t != Z {
                v.push(((annee, s), t));
            }
        }
    }
    v
}

/// `taxDue` par semestre, les semestres nuls retirés.
async fn par_semestre(m: &M) -> Vec<((i32, u32), Decimal)> {
    par_semestre_de(m, "taxDue").await
}

/// Ce que l'état a déclaré, plus `gestes`.
fn declare_et(e: Etat, gestes: &[((i32, u32), Decimal)]) -> Vec<((i32, u32), Decimal)> {
    let mut v = e.declare();
    for (p, x) in gestes {
        match v.iter_mut().find(|(q, _)| q == p) {
            Some((_, y)) => *y += *x,
            None => v.push((*p, *x)),
        }
    }
    v.retain(|(_, x)| *x != Z);
    v.sort_unstable_by_key(|(p, _)| *p);
    v
}

/// Le déclaré de `n` factures dans l'état `e`.
fn declare_n(e: Etat, n: u32) -> Vec<((i32, u32), Decimal)> {
    let mut v = e.declare();
    for (_, x) in &mut v {
        *x *= Decimal::from(n);
    }
    v
}

/// Ajoute `x` au semestre `p`.
fn ajouter(v: &mut Vec<((i32, u32), Decimal)>, p: (i32, u32), x: Decimal) {
    match v.iter_mut().find(|(q, _)| *q == p) {
        Some((_, y)) => *y += x,
        None => v.push((p, x)),
    }
    v.retain(|(_, y)| *y != Z);
    v.sort_unstable_by_key(|(q, _)| *q);
}

/// La concordance du trimestre `p` de `annee` ne porte aucun écart de compte différé
/// (bloc absent : aucun solde).
async fn differes_concordants(m: &M, annee: i32, p: u32) {
    let (s, k) = get(
        &m.c,
        &format!("/api/v1/vat-periods/{annee}/{p}/concordance"),
    )
    .await;
    assert_eq!(s, 200, "{k}");
    if let Some(bloc) = k.get("deferredAccounts") {
        assert_eq!(bloc["discrepancies"], json!([]), "{annee}/{p} : {bloc}");
    }
}

/// 87-7b1 (AC-1 à 4, 6 ; T-3, T-4, T-5, T-6, T-8, T-9, T-14) — la table pour
/// l'état `e`, sur trois factures : le déclaré et le différé de l'état ; la
/// première encaissée en entier, la deuxième pour moitié ; la transition suivante,
/// dans l'un ou l'autre sens, reprend le reste des deux autres ; les soldes sont
/// encaissés. Chaque facture : 81 en tout, différé nul.
async fn jouer_encaissements_et_transition(pool: MySqlPool, e: Etat) {
    let m = monter_alterne(&pool, e.premier()).await;
    let ids = mettre_toutes_en(&m, e, 3).await;
    let mut declares = declare_n(e, 3);
    assert_eq!(par_semestre(&m).await, declares, "{e:?}");
    assert_eq!(solde(&m, m.dif).await, -e.differe() * dec!(3), "{e:?}");
    let n = e.derniere();
    regle(&m, ids[0], "1081.00", &format!("{n}-12-10")).await;
    ajouter(&mut declares, (n, 2), e.differe());
    assert_eq!(par_semestre(&m).await, declares, "{e:?}, encaissée");
    regle(&m, ids[1], "540.50", &format!("{n}-12-11")).await;
    ajouter(&mut declares, (n, 2), e.differe() / dec!(2));
    assert_eq!(par_semestre(&m).await, declares, "{e:?}, moitié encaissée");
    let suivante = transitionner(&m, n + 1).await;
    // Une facture et demie : le reste dû des deux dernières.
    let reste = dec!(1.5);
    let (repris, differe) = if suivante["direction"] == "agreed_to_received" {
        (-e.ordinaire() * reste, dec!(81) * reste)
    } else {
        (e.differe() * reste, Z)
    };
    ajouter(&mut declares, (n + 1, 1), repris);
    assert_eq!(par_semestre(&m).await, declares, "{e:?}, {suivante}");
    assert_eq!(solde(&m, m.dif).await, -differe, "{e:?}");
    differes_concordants(&m, n + 1, 1).await;
    regle(&m, ids[1], "540.50", &format!("{}-04-10", n + 1)).await;
    regle(&m, ids[2], "1081.00", &format!("{}-04-11", n + 1)).await;
    ajouter(&mut declares, (n + 1, 1), differe);
    assert_eq!(par_semestre(&m).await, declares, "{e:?}, soldées");
    assert_eq!(declares.iter().map(|(_, x)| *x).sum::<Decimal>(), dec!(243));
    assert_eq!(solde(&m, m.dif).await, Z, "{e:?}");
}

/// Un test par état de la table, sur le même déroulement.
macro_rules! table_des_etats {
    ($module:ident, $jouer:ident) => {
        mod $module {
            use super::*;
            table_des_etats!(@ $jouer a A, b B, c C, d D, e E, f F, g G, h H, m1 M1, m2 M2, m3 M3);
        }
    };
    (@ $jouer:ident $($nom:ident $etat:ident),+) => {
        $(
        #[sqlx::test(migrations = "../kesh-db/test-schema")]
        async fn $nom(pool: MySqlPool) {
            $jouer(pool, Etat::$etat).await;
        })+
    };
}

table_des_etats!(etats_encaisses, jouer_encaissements_et_transition);

/// Un compte `numero` de même type que `ancien`, qui prend son rôle et, s'il est
/// désigné, sa place dans les réglages.
async fn deplacer_le_role(m: &M, ancien: i64, numero: &str) -> i64 {
    let (typ, role): (String, String) =
        sqlx::query_as("SELECT account_type, role FROM accounts WHERE id = ?")
            .bind(ancien)
            .fetch_one(&m.c.pool)
            .await
            .unwrap();
    donner_le_role(m, ancien, None).await;
    let neuf = compte(&m.c.pool, m.c.seeded.company_id, numero, &typ, &role).await;
    for colonne in [
        "default_vat_payable_account_id",
        "default_vat_recoverable_account_id",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE company_invoice_settings SET {colonne} = ? WHERE {colonne} = ?"
        )))
        .bind(neuf)
        .bind(ancien)
        .execute(&m.c.pool)
        .await
        .unwrap();
    }
    neuf
}

async fn donner_le_role(m: &M, id: i64, role: Option<&str>) {
    sqlx::query("UPDATE accounts SET role = ? WHERE id = ?")
        .bind(role)
        .bind(id)
        .execute(&m.c.pool)
        .await
        .unwrap();
}

/// 87-7b1, T-7 — E, compte de TVA désigné changé avant T28 : à T29, la part sort du
/// compte de T28 ; celui de la vente reste à zéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_part_sort_du_compte_de_la_derniere_transition(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    mettre_en(&m, Etat::C).await;
    assert_eq!(solde(&m, m.c.tva_due).await, Z);
    let neuf = deplacer_le_role(&m, m.c.tva_due, "2205").await;
    transitionner(&m, 2028).await;
    assert_eq!(solde(&m, neuf).await, dec!(-81));
    transitionner(&m, 2029).await;
    assert_eq!(solde(&m, neuf).await, Z);
    assert_eq!(solde(&m, m.c.tva_due).await, Z);
    assert_eq!(par_semestre(&m).await, Etat::G.declare());
}

/// 87-7b1, T-7b — la moitié encaissée laisse ses 40,50 sur le compte X ; l'autre,
/// repassée sur Y, sort de Y, avec sa base.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_pile_laisse_la_part_encaissee_sur_son_compte(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let id = mettre_en(&m, Etat::D).await;
    regle(&m, id, "540.50", "2027-12-10").await;
    transitionner(&m, 2028).await;
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-40.50));
    let y = deplacer_le_role(&m, m.c.tva_due, "2205").await;
    transitionner(&m, 2029).await;
    assert_eq!(solde(&m, y).await, dec!(-40.50));
    let v = transition(&m, 2030).await;
    assert_eq!(retire(&v, "invoice", id), vec![(y, dec!(40.50), dec!(500))]);
    transitionner(&m, 2030).await;
    assert_eq!(solde(&m, y).await, Z);
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-40.50));
}

/// 87-7b1, T-10 — D → F pour un achat (puis payé), une acquisition (les deux
/// côtés, la même base) et une exportation (base seule).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn re_differee_achat_acquisition_et_code_sans_impot(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let achat = facture_fournisseur(&m, "2026-03-10").await;
    let acq = acquisition_1000(&m, "2026-03-11").await;
    let export = facture(&m, "2026-03-12", vec![ligne(m.export, "500", "0")]).await;
    transitionner(&m, 2027).await;
    let v = transition(&m, 2028).await;
    assert_eq!(v["proposal"]["ignored"], json!([]), "{v}");
    assert_eq!(
        retire(&v, "supplierInvoice", achat),
        vec![(m.c.impot_prealable, dec!(-81), dec!(1000))]
    );
    let mut deux = retire(&v, "supplierInvoice", acq);
    deux.sort_unstable();
    let mut attendues = vec![
        (m.c.tva_due, dec!(81), dec!(1000)),
        (m.c.impot_prealable, dec!(-81), dec!(1000)),
    ];
    attendues.sort_unstable();
    assert_eq!(deux, attendues, "{v}");
    assert_eq!(retire(&v, "invoice", export), vec![]);
    transitionner(&m, 2028).await;
    assert_eq!(
        restes(&m, PieceRef::Invoice(export)).await.cotes
            [&kesh_core::accounting::vat_transfert::Cote::Vente]
            .sans_impot
            .iter()
            .map(|b| (b.code_id, b.base))
            .collect::<Vec<_>>(),
        vec![(m.export, dec!(500))]
    );
    let (a, b) = ((2027, 1), (2028, 1));
    assert_eq!(par_semestre(&m).await, vec![(a, dec!(81)), (b, dec!(-81))]);
    assert_eq!(
        par_semestre_de(&m, "inputTax").await,
        vec![(a, dec!(162)), (b, dec!(-162))]
    );
    payer(&m, achat, "2029-08-10").await;
    assert_eq!(
        par_semestre_de(&m, "inputTax").await,
        vec![(a, dec!(162)), (b, dec!(-162)), ((2029, 2), dec!(81))]
    );
}

/// 87-7b1, T-11 — aucune pièce déjà transitionnée : la proposition de chaque sens
/// est celle d'avant la story, empreinte comprise (relevées avant le changement).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn proposition_inchangee_sans_transition_anterieure(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mixte = |date: &'static str| {
        facture(
            &m,
            date,
            vec![
                ligne(m.normal, "333.35", "8.1"),
                ligne(m.export, "500", "0"),
            ],
        )
    };
    let a = mixte("2026-03-10").await;
    regle(&m, a, "200.00", "2026-04-10").await;
    facture_fournisseur(&m, "2026-03-11").await;
    let convenue = transition(&m, 2027).await["proposal"]["fingerprint"].clone();
    let b = mixte("2027-03-10").await;
    regle(&m, b, "200.00", "2027-04-10").await;
    acquisition_1000(&m, "2027-03-11").await;
    let recue = transition(&m, 2028).await["proposal"]["fingerprint"].clone();
    assert_eq!(
        [convenue, recue],
        [
            "4401270eee84f25901f3ddd563ac7d9d33a79bc37dcdd46358439b8a43fda26b",
            "e8e6cbd330cbc7663597aa9a1cc468cb652621cff4f9d65292eac38b80a23263"
        ]
    );
}

/// 87-7b1, T-12 — F contre-passée est reproposée à l'identique et ne compte
/// qu'une fois ; un paiement entre la lecture et la confirmation la refuse.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn re_differee_contre_passee_puis_reproposee(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let id = mettre_en(&m, Etat::D).await;
    let premiere = transition(&m, 2028).await["proposal"].clone();
    let passee = transitionner(&m, 2028).await;
    contre_passer_la_transition(&m, &passee).await;
    assert_eq!(par_semestre(&m).await, Etat::D.declare());
    assert_eq!(transition(&m, 2028).await["proposal"], premiere);
    let r = regle(&m, id, "540.50", "2027-12-10").await;
    let (s, b) = confirmer(&m, 2028, &premiere["fingerprint"]).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_TRANSITION_PROPOSAL_CHANGED"),
        "{b}"
    );
    let (s, b) = annuler_reglement(&m, id, &r["journalEntryId"]).await;
    assert_eq!(s, 200, "{b}");
    transitionner(&m, 2028).await;
    assert_eq!(par_semestre(&m).await, Etat::F.declare());
    assert_eq!(chiffre_235(&m, 2028).await, dec!(1000));
}

/// 87-7b1, T-13 — un audit d'essai qui porte encore `redeferral_required` et
/// `toReverse` se lit : ses écritures, sans signalement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ancien_audit_de_transition_lu_sans_signalement(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    facture_1081(&m, "2027-03-10").await;
    transitionner(&m, 2028).await;
    let lue = transition(&m, 2028).await;
    sqlx::query(
        "UPDATE audit_log SET details_json = JSON_SET(details_json, '$.ignored', JSON_ARRAY(\
         JSON_OBJECT('kind', 'invoice', 'id', 1, 'label', 'F-1', 'reason', 'redeferral_required', \
         'toReverse', JSON_ARRAY(JSON_OBJECT('side', 'sale', 'tax', '81.00'))))) \
         WHERE company_id = ? AND action = 'vat_transition.posted'",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let relue = transition(&m, 2028).await;
    assert_eq!(relue, lue);
    assert!(relue["posted"].get("redeferrals").is_none(), "{relue}");
}

/// 87-7b1, T-15 et T-15b — le rôle différé passé de X à Y après la transition vers
/// le convenu : la part re-différée va sur Y, X soldé ne bloque plus ni paiement ni
/// transition. Deux achats et deux factures client de 1 081 ; les premiers se
/// règlent sans T29, les seconds après elle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn role_differe_deplace_apres_la_transition(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let mut achats = Vec::new();
    let mut ventes = Vec::new();
    for _ in 0..3 {
        achats.push(facture_fournisseur(&m, "2026-03-10").await);
        ventes.push(facture_1081(&m, "2026-03-10").await);
    }
    transitionner(&m, 2027).await;
    let (x, y) = (m.dif_achat, deplacer_le_role(&m, m.dif_achat, "1172").await);
    let (vx, vy) = (m.dif, deplacer_le_role(&m, m.dif, "2202").await);
    transitionner(&m, 2028).await;
    assert_eq!((solde(&m, x).await, solde(&m, y).await), (Z, dec!(243)));
    assert_eq!((solde(&m, vx).await, solde(&m, vy).await), (Z, dec!(-243)));
    // T-15 : réglés en 2029/2, avant la transition de 2029.
    payer(&m, achats[0], "2029-08-10").await;
    regle(&m, ventes[0], "1081.00", "2029-08-10").await;
    let mut attendus = vec![
        ((2027, 1), dec!(243)),
        ((2028, 1), dec!(-243)),
        ((2029, 2), dec!(81)),
    ];
    assert_eq!(par_semestre_de(&m, "inputTax").await, attendus);
    assert_eq!(par_semestre(&m).await, attendus);
    assert_eq!(solde(&m, y).await, dec!(162));
    assert_eq!(solde(&m, vy).await, dec!(-162));
    // T-15b : la transition vers le convenu sort le reste de Y ; payé ensuite, rien.
    // Confirmée en retard, elle rend chaque période telle qu'une confirmation à temps :
    // les trois pièces au 1er janvier, et le règlement d'août régularisé (81 − 81).
    transitionner(&m, 2029).await;
    ajouter(&mut attendus, (2029, 1), dec!(243));
    ajouter(&mut attendus, (2029, 2), dec!(-81));
    payer(&m, achats[1], "2029-08-11").await;
    regle(&m, ventes[1], "1081.00", "2029-08-11").await;
    assert_eq!(par_semestre_de(&m, "inputTax").await, attendus);
    assert_eq!(par_semestre(&m).await, attendus);
    assert_eq!((solde(&m, y).await, solde(&m, vy).await), (Z, Z));
    // Restés ouverts : la transition de 2030 les re-diffère.
    transitionner(&m, 2030).await;
    ajouter(&mut attendus, (2030, 1), dec!(-81));
    assert_eq!(par_semestre_de(&m, "inputTax").await, attendus);
    assert_eq!(par_semestre(&m).await, attendus);
    assert_eq!(
        (solde(&m, y).await, solde(&m, vy).await),
        (dec!(81), dec!(-81))
    );
}

/// 87-7b1, T-15d — acquisition écrite en reçu, `pct` % déductible, le rôle « TVA due
/// sur créances ouvertes » déplacé entre T27 et T28 : l'ancien compte, sans rôle,
/// se lit du côté de sa première ligne (la vente).
async fn acquisition_et_role_deplace(pool: MySqlPool, pct: u32) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let f = acquisition_partielle(&m, "2026-03-10", pct).await;
    transitionner(&m, 2027).await;
    let y = deplacer_le_role(&m, m.dif, "2202").await;
    transitionner(&m, 2028).await;
    assert_eq!((solde(&m, m.dif).await, solde(&m, y).await), (Z, dec!(-81)));
    payer(&m, f, "2029-08-10").await;
    let attendus = vec![
        ((2027, 1), dec!(81)),
        ((2028, 1), dec!(-81)),
        ((2029, 2), dec!(81)),
    ];
    assert_eq!(par_semestre(&m).await, attendus);
    assert_eq!(
        par_semestre_de(&m, "inputTax").await,
        if pct == 0 { vec![] } else { attendus }
    );
    assert_eq!((solde(&m, y).await, solde(&m, m.dif_achat).await), (Z, Z));
}

/// [`acquisition_1000`], déductible à `pct` %.
async fn acquisition_partielle(m: &M, date: &str, pct: u32) -> i64 {
    let acq = code(
        &m.c.pool,
        m.c.seeded.company_id,
        ("QP", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    sqlx::query("UPDATE vat_codes SET deductible_pct = ? WHERE id = ?")
        .bind(pct)
        .bind(acq)
        .execute(&m.c.pool)
        .await
        .unwrap();
    facture_fournisseur_lignes(
        m,
        date,
        vec![
            json!({ "description": "Prestation étrangère", "quantity": "1",
            "unitPrice": "1000", "vatRate": "0", "expenseAccountId": m.charge,
            "vatCodeId": acq }),
        ],
    )
    .await
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn acquisition_deductible_et_role_differe_deplace(pool: MySqlPool) {
    acquisition_et_role_deplace(pool, 100).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn acquisition_non_deductible_et_role_differe_deplace(pool: MySqlPool) {
    acquisition_et_role_deplace(pool, 0).await;
}

/// 87-7b1, T-15e — acquisition écrite au convenu, le rôle « TVA due » passé de X à Y
/// après T27 : à T29, la TVA due sort de Y, l'impôt préalable du sien ; X à zéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn acquisition_au_convenu_et_role_de_tva_due_deplace(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    acquisition_1000(&m, "2026-03-10").await;
    transitionner(&m, 2027).await;
    let y = deplacer_le_role(&m, m.c.tva_due, "2205").await;
    transitionner(&m, 2028).await;
    assert_eq!(solde(&m, y).await, dec!(-81));
    transitionner(&m, 2029).await;
    assert_eq!((solde(&m, m.c.tva_due).await, solde(&m, y).await), (Z, Z));
    assert_eq!(par_semestre(&m).await, Etat::G.declare());
    assert_eq!(par_semestre_de(&m, "inputTax").await, Etat::G.declare());
}

/// 87-7b1, T-16 (AC-9) — la part à retirer est sur X, qui n'a plus le rôle « TVA
/// due » : la confirmation est refusée, X et la facture nommés, rien d'écrit ; le
/// rôle rendu à X, elle passe et sort de X.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_de_tva_sans_son_role_nomme_puis_rendu(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let id = mettre_en(&m, Etat::D).await;
    let y = deplacer_le_role(&m, m.c.tva_due, "2205").await;
    let v = transition(&m, 2028).await;
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = confirmer(&m, 2028, &v["proposal"]["fingerprint"]).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT"),
        "{b}"
    );
    let piece = libelle(&m, "invoice", id).await;
    let piece = piece.as_str().unwrap();
    assert_eq!(b["error"]["details"]["accountNumber"], "2200", "{b}");
    assert_eq!(b["error"]["details"]["pieceLabel"], piece, "{b}");
    assert_eq!(
        message_fr(&b),
        format!(
            "Le compte 2200 n'a plus le rôle de TVA : la facture {piece} ne peut pas être \
             reprise. Rendez-lui ce rôle dans le Plan comptable le temps de confirmer, puis \
             remettez-le au compte actuel."
        )
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
    donner_le_role(&m, y, None).await;
    donner_le_role(&m, m.c.tva_due, Some("VatPayable")).await;
    transitionner(&m, 2028).await;
    assert_eq!(solde(&m, m.c.tva_due).await, Z);
    assert_eq!(par_semestre(&m).await, Etat::F.declare());
}

/// Les lignes d'une écriture, triées, telles que `(compte, débit, crédit)`.
async fn triees(m: &M, reponse: &Value) -> Vec<(i64, Decimal, Decimal)> {
    let mut l = comptes_de(m, reponse).await;
    l.sort_unstable();
    l
}

/// `lignes` sans les montants nuls, triées.
fn sans_nulles(lignes: &[(i64, Decimal, Decimal)]) -> Vec<(i64, Decimal, Decimal)> {
    let mut l: Vec<_> = lignes.iter().copied().filter(|x| x.1 != x.2).collect();
    l.sort_unstable();
    l
}

/// Solde le reste dû en `nature`, qui doit passer ; rend la réponse.
async fn solder_ok(m: &M, id: i64, nature: &str, le: &str) -> Value {
    let (s, r) = solder(m, id, nature, le).await;
    assert!(s == 200 || s == 201, "{nature} : {r}");
    r
}

/// Un avoir qui doit passer ; rend la réponse.
async fn avoir_ok(m: &M, id: i64, le: &str) -> Value {
    let (s, r) = avoir(m, id, le).await;
    assert_eq!(s, 201, "{r}");
    r
}

/// Les lignes codées de l'écriture d'un avoir : `(rôle, compte, débit)`, triées ;
/// un seul groupe par code, aucune base déclarée, écriture équilibrée.
async fn miroir_code(m: &M, reponse: &Value) -> Vec<(String, i64, Decimal)> {
    let e = reponse["journalEntryId"].as_i64().unwrap();
    let toutes = lignes(m, e).await;
    let (debit, credit) = toutes.iter().fold((Z, Z), |(d, c), l| (d + l.1, c + l.2));
    assert_eq!(debit, credit, "{toutes:?}");
    let (codes, groupes, declarees): (i64, i64, i64) = sqlx::query_as(
        "SELECT COUNT(DISTINCT vat_code_id), COUNT(DISTINCT vat_code_id, vat_group), \
                COUNT(vat_base_amount) FROM journal_entry_lines WHERE entry_id = ?",
    )
    .bind(e)
    .fetch_one(&m.c.pool)
    .await
    .unwrap();
    assert_eq!((groupes, declarees), (codes, 0), "{toutes:?}");
    let mut l: Vec<_> = toutes
        .into_iter()
        .filter_map(|(compte, d, c, role)| role.map(|r| (r, compte, d - c)))
        .collect();
    l.sort_unstable();
    l
}

/// Le reste différé de la facture est nul, en impôt et en base.
async fn differe_nul(m: &M, id: i64) {
    let r = restes(m, PieceRef::Invoice(id)).await;
    assert!(!r.a_un_reste(), "{r:?}");
}

/// 87-7b2 (AC-1 à 3 ; T-1, T-2, T-3, T-5 pour les frais, T-7 à T-9 ; 87-7b1, T-8 pour
/// F) — la table pour l'état `e`, une facture par geste : une perte, un escompte
/// après 1 026,95 encaissés, un avoir, des frais bancaires. L'écriture de chacun, le
/// formulaire par semestre, le différé, la concordance.
async fn jouer_soldes_et_avoirs(pool: MySqlPool, e: Etat) {
    let m = monter_alterne(&pool, e.premier()).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_bank_fees_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(m.escompte)
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let ids = mettre_toutes_en(&m, e, 4).await;
    let mut declares = declare_n(e, 4);
    let (n, creance) = (e.derniere(), m.c.seeded.accounts["1100"]);
    let le = |jour: u32| format!("{n}-12-{jour}");
    // Du reste dû de 54,05, la TVA est 4,05 : au différé, au compte ordinaire.
    let (encaisse, differe, ordinaire) = match e.differe() {
        x if x == Z => (Z, Z, dec!(4.05)),
        x if x == dec!(81) => (dec!(76.95), dec!(4.05), Z),
        _ => (dec!(38.48), dec!(2.02), dec!(2.03)),
    };

    let r = solder_ok(&m, ids[0], "bad_debt", &le(10)).await;
    let attendue = [
        (m.escompte, dec!(1000), Z),
        (m.dif, e.differe(), Z),
        (m.c.tva_due, e.ordinaire(), Z),
        (creance, Z, dec!(1081)),
    ];
    assert_eq!(triees(&m, &r).await, sans_nulles(&attendue), "{e:?}, perte");
    if e.differe() != Z && e.ordinaire() != Z {
        // Un groupe par part : la part éteinte, la part ordinaire.
        let groupes: i64 = sqlx::query_scalar(
            "SELECT COUNT(DISTINCT vat_group) FROM journal_entry_lines WHERE entry_id = ?",
        )
        .bind(r["journalEntryId"].as_i64().unwrap())
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(groupes, 2, "{e:?}, groupes");
    }
    ajouter(&mut declares, (n, 2), -e.ordinaire());
    assert_eq!(par_semestre(&m).await, declares, "{e:?}, perte");
    differe_nul(&m, ids[0]).await;

    regle(&m, ids[1], "1026.95", &le(11)).await;
    ajouter(&mut declares, (n, 2), encaisse);
    assert_eq!(par_semestre(&m).await, declares, "{e:?}, 95 % encaissés");
    let r = solder_ok(&m, ids[1], "discount", &le(12)).await;
    let attendue = [
        (m.escompte, dec!(50), Z),
        (m.dif, differe, Z),
        (m.c.tva_due, ordinaire, Z),
        (creance, Z, dec!(54.05)),
    ];
    assert_eq!(
        triees(&m, &r).await,
        sans_nulles(&attendue),
        "{e:?}, escompte"
    );
    ajouter(&mut declares, (n, 2), -ordinaire);
    assert_eq!(par_semestre(&m).await, declares, "{e:?}, escompte");
    differe_nul(&m, ids[1]).await;

    let r = avoir_ok(&m, ids[2], &le(13)).await;
    let produit = m.c.seeded.accounts["3000"];
    let mut attendue: Vec<(String, i64, Decimal)> = [
        ("base", produit, e.ordinaire() / dec!(0.081)),
        ("base_deferred", produit, e.differe() / dec!(0.081)),
        ("tax", m.c.tva_due, e.ordinaire()),
        ("tax_deferred", m.dif, e.differe()),
    ]
    .into_iter()
    .filter(|x| x.2 != Z)
    .map(|(r, c, x)| (r.to_string(), c, x))
    .collect();
    attendue.sort_unstable();
    assert_eq!(miroir_code(&m, &r).await, attendue, "{e:?}, avoir");
    ajouter(&mut declares, (n, 2), -e.ordinaire());
    assert_eq!(par_semestre(&m).await, declares, "{e:?}, avoir");
    differe_nul(&m, ids[2]).await;

    // Une charge, non une réduction : toute la TVA reste due.
    solder_ok(&m, ids[3], "bank_fees", &le(14)).await;
    ajouter(&mut declares, (n, 2), e.differe());
    assert_eq!(par_semestre(&m).await, declares, "{e:?}, frais");
    differe_nul(&m, ids[3]).await;

    // Perte et avoir : 0 en tout ; escompte : 76,95 ; frais : 81.
    let total: Decimal = declares.iter().map(|(_, x)| *x).sum();
    assert_eq!(total, dec!(157.95), "{e:?}");
    assert_eq!(solde(&m, m.dif).await, Z, "{e:?}");
    differes_concordants(&m, n, 4).await;
}

table_des_etats!(etats_soldes_et_avoirs, jouer_soldes_et_avoirs);

/// 87-7b2, T-3b — une pièce à moitié différée, perte datée d'une année en taux de la
/// dette fiscale nette : refusée, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn perte_en_etat_mele_datee_d_une_annee_en_tdfn(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let id = mettre_en(&m, Etat::M1).await;
    perte_refusee_en_tdfn(&m, id).await;
}

/// 87-7b2, T-3b — la même en M3.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn perte_en_etat_mele_m3_datee_d_une_annee_en_tdfn(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    let id = mettre_en(&m, Etat::M3).await;
    perte_refusee_en_tdfn(&m, id).await;
}

async fn perte_refusee_en_tdfn(m: &M, id: i64) {
    passer_en_tdfn(&m.c.pool, m.c.seeded.company_id, 2028).await;
    let avant = empreinte_des_livres(m).await;
    let (s, r) = solder(m, id, "bad_debt", "2028-02-10").await;
    assert_eq!(
        (s, code_erreur(&r)),
        (400, "VAT_TAX_LINE_NOT_ALLOWED"),
        "{r}"
    );
    assert_eq!(r["error"]["details"]["reason"], "deferred_document", "{r}");
    assert_eq!(empreinte_des_livres(m).await, avant);
}

/// Une facture à deux taux et un code sans impôt, 1 065,53 :
/// 333,33 à 8,1 % (27,00), 200 à 2,6 % (5,20), 500 à l'exportation.
fn lignes_mixtes(m: &M, reduit: i64) -> Vec<Value> {
    vec![
        ligne(m.normal, "333.33", "8.1"),
        ligne(reduit, "200", "2.6"),
        ligne(m.export, "500", "0"),
    ]
}

async fn code_reduit(m: &M) -> i64 {
    let cid = m.c.seeded.company_id;
    code(&m.c.pool, cid, ("VR", "CH"), "sale", None, Some("reduced")).await
}

/// 87-7b2, T-3c — M3 à deux taux et un code sans impôt : sur un compte de charge, la
/// base sans impôt n'est pas réduite et l'avertissement le dit ; sur un compte de
/// produit, elle l'est, sans avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn perte_en_etat_mele_a_deux_taux_et_code_sans_impot(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    let reduit = code_reduit(&m).await;
    let mut ids = Vec::new();
    for _ in 0..2 {
        ids.push(facture(&m, "2026-03-10", lignes_mixtes(&m, reduit)).await);
    }
    passer_en(&m, Etat::M3, &ids, "532.77").await;
    let depart = par_semestre(&m).await;
    let r = solder_ok(&m, ids[0], "bad_debt", "2027-09-10").await;
    assert_eq!(
        r["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED",
            "details": { "reason": "untaxed_part", "codeIds": [m.export] } }]),
        "{r}"
    );
    let bases = |l: &[(i64, Decimal, Decimal, Option<String>)]| -> Vec<Decimal> {
        l.iter()
            .filter(|x| x.3.as_deref() == Some("base"))
            .map(|x| x.1)
            .collect()
    };
    let l = lignes(&m, r["journalEntryId"].as_i64().unwrap()).await;
    assert_eq!(bases(&l), vec![], "{l:?}");
    // L'impôt différé est éteint ; la base sans impôt, elle, n'est pas réduite.
    let r = restes(&m, PieceRef::Invoice(ids[0])).await;
    for code in [m.normal, reduit] {
        assert_eq!(impose(&r, code), (Z, Z), "{r:?}");
    }
    // La part déjà déclarée de chaque taux, corrigée au compte de TVA due.
    let corrigee: Decimal = l.iter().filter(|x| x.0 == m.c.tva_due).map(|x| x.1).sum();
    let mut apres = depart.clone();
    ajouter(&mut apres, (2027, 2), -corrigee);
    assert_eq!(par_semestre(&m).await, apres);
    let eteinte: Decimal = l.iter().filter(|x| x.0 == m.dif).map(|x| x.1).sum();
    assert_eq!(corrigee + eteinte, dec!(32.20), "{l:?}");
    assert_eq!(l.iter().filter(|x| x.0 == m.c.tva_due).count(), 2, "{l:?}");

    let produit = m.c.seeded.accounts["3000"];
    sqlx::query(
        "UPDATE company_invoice_settings SET default_bad_debt_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(produit)
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let r = solder_ok(&m, ids[1], "bad_debt", "2027-09-11").await;
    assert_eq!(r["warnings"], json!([]), "{r}");
    let l = lignes(&m, r["journalEntryId"].as_i64().unwrap()).await;
    let ecrites = bases(&l);
    assert_eq!(ecrites.len(), 1, "{l:?}");
    assert_eq!(ecrites[0], dec!(250), "{l:?}");
}

/// 87-7b2, T-3d — la TVA d'un même code sur deux comptes, en différé nul puis en état
/// mêlé : la perte est refusée, rien d'écrit ; l'avoir, qui écrit chaque compte, l'est
/// aussi, un seul compte pouvant avoir le rôle de TVA : Kesh l'écrirait sans code (AC-5).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn meme_code_sur_deux_comptes_de_tva(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    let id = mettre_en(&m, Etat::M3).await;
    let y = deplacer_le_role(&m, m.c.tva_due, "2205").await;
    transitionner(&m, 2028).await;
    let refusee = async |le: &str| {
        let avant = empreinte_des_livres(&m).await;
        let (s, r) = solder(&m, id, "bad_debt", le).await;
        assert_eq!((s, code_erreur(&r)), (409, "SALE_VAT_NOT_FOUND"), "{r}");
        assert_eq!(empreinte_des_livres(&m).await, avant);
    };
    refusee("2028-09-10").await;
    // Trois quarts encaissés, le quart restant remis au différé, l'encaissement annulé.
    let r = regle(&m, id, "810.75", "2028-10-10").await;
    transitionner(&m, 2029).await;
    let (s, b) = annuler_reglement(&m, id, &r["journalEntryId"]).await;
    assert_eq!(s, 200, "{b}");
    refusee("2029-09-10").await;
    avoir_sans_code_refuse(&m, id, "2029-09-10").await;
    donner_le_role(&m, y, None).await;
    donner_le_role(&m, m.c.tva_due, Some("VatPayable")).await;
    avoir_sans_code_refuse(&m, id, "2029-09-10").await;
}

/// L'avoir que Kesh écrirait sans code TVA (AC-5) : refusé, sans borne de date.
async fn avoir_sans_code_refuse(m: &M, id: i64, le: &str) {
    let (s, r) = avoir(m, id, le).await;
    refus_transition(s, &r, "invoice", id);
    assert!(r["error"]["details"].get("notBefore").is_none(), "{r}");
    assert_eq!(
        message_fr(&r),
        "Kesh ne peut pas corriger la TVA de cette facture : à cette date, il écrirait l'avoir sans code TVA. Vérifiez que les codes TVA de la facture sont actifs, que le compte de TVA a son rôle et que la méthode de l'année est la méthode effective ; sinon, faites vérifier ce point."
    );
}

/// 87-7b2 (AC-8) — M1, le compte de TVA de la part déjà déclarée n'a plus son rôle :
/// la perte et l'avoir sont refusés, rien d'écrit ; le rôle rendu, l'avoir passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_de_tva_sans_role_en_etat_mele(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let id = mettre_en(&m, Etat::M1).await;
    let y = deplacer_le_role(&m, m.c.tva_due, "2205").await;
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = solder(&m, id, "bad_debt", "2027-09-10").await;
    assert_eq!(
        (s, code_erreur(&r)),
        (400, "VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT"),
        "{r}"
    );
    avoir_sans_code_refuse(&m, id, "2027-09-10").await;
    assert_eq!(empreinte_des_livres(&m).await, avant);
    donner_le_role(&m, y, None).await;
    donner_le_role(&m, m.c.tva_due, Some("VatPayable")).await;
    avoir_ok(&m, id, "2027-09-10").await;
}

/// 87-7b2 (AC-8) — la même en D, toute la TVA étant déjà déclarée : la perte s'écrit
/// sans code, avec l'avertissement d'un code inutilisable, comme hors transition.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_de_tva_sans_role_differe_nul(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let id = mettre_en(&m, Etat::D).await;
    deplacer_le_role(&m, m.c.tva_due, "2205").await;
    let r = solder_ok(&m, id, "bad_debt", "2027-09-10").await;
    assert_eq!(
        r["warnings"][0]["details"]["reason"], "code_unusable",
        "{r}"
    );
}

/// 87-7b2, T-3d (AC-2, AC-3) — M1 dont le compte de TVA due est archivé : la perte et
/// l'avoir sont refusés, l'avoir nomme le compte ; rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_de_tva_ordinaire_archive(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let id = mettre_en(&m, Etat::M1).await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(m.c.tva_due)
        .execute(&pool)
        .await
        .unwrap();
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = solder(&m, id, "bad_debt", "2027-09-10").await;
    assert_eq!(
        (s, code_erreur(&r)),
        (400, "INACTIVE_OR_INVALID_ACCOUNTS"),
        "{r}"
    );
    let (s, r) = avoir(&m, id, "2027-09-10").await;
    assert_eq!((s, code_erreur(&r)), (400, "ACCOUNT_ARCHIVED"), "{r}");
    assert_eq!(
        r["error"]["details"]["rejected"][0]["accountId"], m.c.tva_due,
        "{r}"
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
}

/// 87-7b2, T-4 et T-8 — E, compte de TVA désigné changé avant T28 : la perte et
/// l'avoir sortent la TVA du compte de T28, non de celui de la vente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn perte_et_avoir_sur_le_compte_de_la_derniere_transition(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    let ids = mettre_toutes_en(&m, Etat::C, 2).await;
    let neuf = deplacer_le_role(&m, m.c.tva_due, "2205").await;
    transitionner(&m, 2028).await;
    assert_eq!(solde(&m, neuf).await, dec!(-162));
    solder_ok(&m, ids[0], "bad_debt", "2028-09-10").await;
    assert_eq!(solde(&m, neuf).await, dec!(-81));
    avoir_ok(&m, ids[1], "2028-09-11").await;
    assert_eq!(solde(&m, neuf).await, Z);
    assert_eq!(solde(&m, m.c.tva_due).await, Z);
}

/// Une écriture en texte : par ligne, dans l'ordre, compte, débit, crédit, rôle, code,
/// groupe et base déclarée ; puis les avertissements (raisons).
async fn relever(m: &M, reponse: &Value) -> String {
    type L = (
        String,
        Decimal,
        Decimal,
        Option<String>,
        Option<String>,
        Option<i16>,
        Option<Decimal>,
    );
    let lues: Vec<L> = sqlx::query_as(
        "SELECT a.number, l.debit, l.credit, CAST(l.vat_role AS CHAR), v.code, l.vat_group, \
                l.vat_base_amount \
         FROM journal_entry_lines l JOIN accounts a ON a.id = l.account_id \
         LEFT JOIN vat_codes v ON v.id = l.vat_code_id WHERE l.entry_id = ? ORDER BY l.id",
    )
    .bind(reponse["journalEntryId"].as_i64().unwrap())
    .fetch_all(&m.c.pool)
    .await
    .unwrap();
    let mut t: Vec<String> = lues
        .into_iter()
        .map(|(n, d, c, r, code, g, b)| {
            let mut x = format!("{n} {}", (d - c).normalize());
            if let (Some(r), Some(code), Some(g)) = (r, code, g) {
                x += &format!(" {r} {code} {g}");
            }
            if let Some(b) = b {
                x += &format!(" sur {}", b.normalize());
            }
            x
        })
        .collect();
    t.extend(
        reponse["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| format!("avertit {}", w["details"]["reason"].as_str().unwrap())),
    );
    t.join(" | ")
}

/// 87-7b2, T-5 — sans transition, C, D (deux taux et un code sans impôt), facture sans
/// code, D en année de dette fiscale nette : perte et escompte tels qu'avant la story
/// (relevés sur le code d'avant).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn soldes_inchanges_hors_etat_mele(pool: MySqlPool) {
    let m = monter_2029(&pool).await;
    en_2029(&m);
    let reduit = code_reduit(&m).await;
    let mut releves: Vec<String> = Vec::new();
    // Sans transition, au convenu puis au reçu.
    for (date, le) in [("2026-03-10", "2026-09-10"), ("2027-03-10", "2027-09-10")] {
        for nature in ["bad_debt", "discount"] {
            let id = facture(&m, date, lignes_mixtes(&m, reduit)).await;
            regle(&m, id, "200", le).await;
            releves.push(relever(&m, &solder_ok(&m, id, nature, le).await).await);
        }
    }
    // Sans code.
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": "2026-03-11",
            "lines": [ligne(m.normal, "1000", "8.1")] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let nue = b["id"].as_i64().unwrap();
    valider_sans_codes(&pool, m.c.seeded.company_id, nue, m.c.seeded.admin_user_id).await;
    releves.push(relever(&m, &solder_ok(&m, nue, "bad_debt", "2026-09-11").await).await);
    // C, puis D.
    let c = facture(&m, "2026-03-12", lignes_mixtes(&m, reduit)).await;
    transitionner(&m, 2027).await;
    releves.push(relever(&m, &solder_ok(&m, c, "bad_debt", "2027-09-12").await).await);
    let d1 = facture(&m, "2027-03-12", lignes_mixtes(&m, reduit)).await;
    let d2 = facture(&m, "2027-03-13", lignes_mixtes(&m, reduit)).await;
    transitionner(&m, 2028).await;
    regle(&m, d1, "200", "2028-02-10").await;
    releves.push(relever(&m, &solder_ok(&m, d1, "discount", "2028-02-11").await).await);
    passer_en_tdfn(&pool, m.c.seeded.company_id, 2029).await;
    releves.push(relever(&m, &solder_ok(&m, d2, "bad_debt", "2029-02-11").await).await);
    let figes: [&str; 8] = [
        "4900 839.38 | 2200 21.93 tax VN 1 sur 270.76 | 2200 4.22 tax VR 2 sur 162.46 | 1100 -865.53 | avertit untaxed_part",
        "4900 839.38 | 2200 21.93 tax VN 1 sur 270.76 | 2200 4.22 tax VR 2 sur 162.46 | 1100 -865.53 | avertit untaxed_part",
        "4900 839.38 | 2201 21.93 tax_deferred VN 1 sur 270.76 | 2201 4.22 tax_deferred VR 2 sur 162.46 | 1100 -865.53",
        "4900 839.38 | 2201 21.93 tax_deferred VN 1 sur 270.76 | 2201 4.22 tax_deferred VR 2 sur 162.46 | 1100 -865.53",
        "4900 1000 | 2200 81 | 1100 -1081 | avertit origin_not_coded",
        "4900 1033.33 | 2201 27 tax_deferred VN 1 sur 333.33 | 2201 5.2 tax_deferred VR 2 sur 200 | 1100 -1065.53",
        "4900 839.38 | 2200 21.93 tax VN 1 sur 270.76 | 2200 4.22 tax VR 2 sur 162.46 | 1100 -865.53 | avertit untaxed_part",
        "4900 1033.33 | 2200 27 | 2200 5.2 | 1100 -1065.53 | avertit sale_method_differs",
    ];
    assert_eq!(releves, figes, "{releves:#?}");
}

/// 87-7b2 (revue P1, M-1) — trois factures au convenu, transitions jusqu'à `derniere`
/// toutes contre-passées : aucune transition vivante, un différé à zéro. La TVA est au
/// compte de la vente, et la perte, l'escompte et l'avoir l'y corrigent.
async fn solder_apres_contre_passation(pool: MySqlPool, derniere: i32) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    let mut ids = Vec::new();
    for _ in 0..3 {
        ids.push(facture_1081(&m, "2026-03-10").await);
    }
    let mut passees = Vec::new();
    for annee in 2027..=derniere {
        passees.push(transitionner(&m, annee).await);
    }
    for passee in passees.iter().rev() {
        contre_passer_la_transition(&m, passee).await;
    }
    let mut declares = vec![((2026, 1), dec!(243))];
    assert_eq!(par_semestre(&m).await, declares);
    // Deux transitions : la contre-passation de la seconde, au 1er janvier, est déjà au 235.
    let avant = chiffre_235(&m, derniere).await;

    let perte = solder_ok(&m, ids[0], "bad_debt", &format!("{derniere}-09-10")).await;
    assert_eq!(
        relever(&m, &perte).await,
        "4900 1000 | 2200 81 tax VN 1 sur 1000 | 1100 -1081"
    );
    ajouter(&mut declares, (derniere, 2), dec!(-81));
    assert_eq!(par_semestre(&m).await, declares, "perte");

    regle(&m, ids[1], "1026.95", &format!("{derniere}-09-11")).await;
    let escompte = solder_ok(&m, ids[1], "discount", &format!("{derniere}-09-12")).await;
    assert_eq!(
        relever(&m, &escompte).await,
        "4900 50 | 2200 4.05 tax VN 1 sur 50 | 1100 -54.05"
    );
    ajouter(&mut declares, (derniere, 2), dec!(-4.05));
    assert_eq!(par_semestre(&m).await, declares, "escompte");

    avoir_ok(&m, ids[2], &format!("{derniere}-09-13")).await;
    ajouter(&mut declares, (derniere, 2), dec!(-81));
    assert_eq!(par_semestre(&m).await, declares, "avoir");
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(chiffre_235(&m, derniere).await - avant, dec!(2050));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn soldes_au_convenu_apres_une_transition_contre_passee(pool: MySqlPool) {
    solder_apres_contre_passation(pool, 2027).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn soldes_au_convenu_apres_deux_transitions_contre_passees(pool: MySqlPool) {
    solder_apres_contre_passation(pool, 2028).await;
}

/// 87-7b2, T-6 — la perte de M1 annulée : l'inverse exact, les deux parts reviennent,
/// et la perte se repasse à l'identique.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn perte_en_etat_mele_annulee(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let id = mettre_en(&m, Etat::M1).await;
    let premiere = solder_ok(&m, id, "bad_debt", "2027-09-10").await;
    let (s, r) = annuler_reglement(&m, id, &premiere["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(par_semestre(&m).await, Etat::M1.declare());
    assert_eq!(solde(&m, m.dif).await, dec!(-40.50));
    let avant = chiffre_235(&m, 2027).await;
    let seconde = solder_ok(&m, id, "bad_debt", "2027-09-11").await;
    assert_eq!(relever(&m, &seconde).await, relever(&m, &premiere).await);
    assert_eq!(chiffre_235(&m, 2027).await - avant, dec!(500));
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// 87-7b2, T-10 — avoir en M1, deux comptes de produit (333,33 et 666,67) et un code
/// sans impôt : chaque base partagée au centime, par compte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_en_etat_mele_a_deux_comptes_de_produit(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let autre = compte_libre(&m, "3400", "Produits fictifs", "Revenue").await;
    let mut seconde = ligne(m.normal, "666.67", "8.1");
    seconde["revenueAccountId"] = json!(autre);
    let vente = vec![
        ligne(m.normal, "333.33", "8.1"),
        seconde,
        ligne(m.export, "500", "0"),
    ];
    let id = facture(&m, "2026-03-10", vente).await;
    passer_en(&m, Etat::M1, &[id], "790.50").await;
    let avant = chiffre_235(&m, 2027).await;
    let l = miroir_code(&m, &avoir_ok(&m, id, "2027-09-10").await).await;
    // La part imposée seule : l'exportation se corrige à son propre chiffre (220).
    assert_eq!(chiffre_235(&m, 2027).await - avant, dec!(500));
    let somme = |role: &str, compte: Option<i64>| -> Decimal {
        l.iter()
            .filter(|x| x.0 == role && compte.is_none_or(|c| c == x.1))
            .map(|x| x.2)
            .sum()
    };
    let produit = m.c.seeded.accounts["3000"];
    assert_eq!(somme("tax", None), dec!(40.50), "{l:?}");
    assert_eq!(somme("tax_deferred", None), dec!(40.50), "{l:?}");
    // 500 à 8,1 % et 250 d'exportation, de chaque côté.
    assert_eq!(somme("base", None), dec!(750), "{l:?}");
    assert_eq!(somme("base_deferred", None), dec!(750), "{l:?}");
    let par_compte = |c| somme("base", Some(c)) + somme("base_deferred", Some(c));
    assert_eq!(par_compte(produit), dec!(833.33), "{l:?}");
    assert_eq!(par_compte(autre), dec!(666.67), "{l:?}");
    differe_nul(&m, id).await;
}

/// 87-7b2 (revue P3, LOW-1) — un reste dû né de l'annulation d'un règlement de quelques
/// centimes, après que la TVA différée est partie en entier : une vente différée soldée,
/// sans transition. Le différé est nul et aucune part ordinaire ne vient d'une
/// transition : l'escompte et la perte sont refusés, rien n'est écrit ; les frais, sans
/// part de TVA, soldent le reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn vente_differee_soldee_sans_transition(pool: MySqlPool) {
    let m = monter(&pool).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_bank_fees_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(m.escompte)
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let id = facture_1081(&m, "2027-03-10").await;
    regle(&m, id, "1080.87", "2027-04-10").await;
    let dix_centimes = regle(&m, id, "0.10", "2027-04-11").await;
    regle(&m, id, "0.03", "2027-04-12").await;
    let (s, r) = annuler_reglement(&m, id, &dix_centimes["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(solde(&m, m.dif).await, Z, "montage : différé nul");
    let avant = empreinte_des_livres(&m).await;
    for nature in ["discount", "bad_debt"] {
        let (s, r) = solder(&m, id, nature, "2027-05-10").await;
        assert_eq!((s, code_erreur(&r)), (409, "SALE_VAT_NOT_FOUND"), "{r}");
    }
    assert_eq!(empreinte_des_livres(&m).await, avant);
    solder_ok(&m, id, "bank_fees", "2027-05-10").await;
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// 87-7b2, T-11 (AC-4) — E : l'avoir d'avant la dernière transition est refusé, sa
/// borne nommée, rien d'écrit ; au 1er janvier, il passe. Sur l'autre facture, T28
/// contre-passée : la borne est celle de T27, et l'avoir de mars 2027 solde le différé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_date_d_avant_la_derniere_transition(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    let ids = mettre_toutes_en(&m, Etat::E, 2).await;
    let t28 = transition(&m, 2028).await;
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = avoir(&m, ids[0], "2027-12-20").await;
    refus_transition(s, &r, "invoice", ids[0]);
    let details = &r["error"]["details"];
    assert_eq!(details["notBefore"], "2028-01-01", "{r}");
    assert_eq!(
        details["pieceLabel"],
        libelle(&m, "invoice", ids[0]).await,
        "{r}"
    );
    assert_eq!(
        message_fr(&r),
        "Une transition TVA du 01.01.2028 porte sur cette facture : datez l'avoir de ce jour au plus tôt."
    );
    assert_eq!(empreinte_des_livres(&m).await, avant);
    avoir_ok(&m, ids[0], "2028-01-01").await;
    contre_passer(&m, ecriture_de_la_piece(&t28, "invoice", ids[1])).await;
    avoir_ok(&m, ids[1], "2027-03-20").await;
    // Première : T28 et l'avoir s'annulent au 1.1.2028 ; seconde : rien de plus que C.
    assert_eq!(
        par_semestre(&m).await,
        vec![((2026, 1), dec!(162)), ((2027, 1), dec!(-162))]
    );
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// 87-7b2, T-11 — F, T28 contre-passée : l'avoir de mars 2027 est celui de D, −81 en
/// 2027/1.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_apres_la_contre_passation_de_la_derniere_transition(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Received).await;
    let id = mettre_en(&m, Etat::F).await;
    let t28 = transition(&m, 2028).await;
    contre_passer(&m, ecriture_de_la_piece(&t28, "invoice", id)).await;
    avoir_ok(&m, id, "2027-03-20").await;
    assert_eq!(
        par_semestre(&m).await,
        declare_et(Etat::D, &[((2027, 1), dec!(-81))])
    );
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// 87-7b2, T-12 (AC-5) — l'avoir que Kesh écrirait sans code (année en taux de la dette
/// fiscale nette, puis code de la vente désactivé) est refusé, rien d'écrit ; le code
/// réactivé, il passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_sans_code_sous_transition_refuse(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    let id = mettre_en(&m, Etat::E).await;
    passer_en_tdfn(&pool, m.c.seeded.company_id, 2029).await;
    let activer = async |oui: bool| {
        sqlx::query("UPDATE vat_codes SET active = ? WHERE id = ?")
            .bind(oui)
            .bind(m.normal)
            .execute(&pool)
            .await
            .unwrap();
    };
    let avant = empreinte_des_livres(&m).await;
    for le in ["2029-02-10", "2028-09-10"] {
        activer(le.starts_with("2029")).await;
        avoir_sans_code_refuse(&m, id, le).await;
    }
    assert_eq!(empreinte_des_livres(&m).await, avant);
    activer(true).await;
    avoir_ok(&m, id, "2028-09-10").await;
}

/// 87-7b2, T-13 (AC-6) — l'avoir en C est un geste fait depuis la transition ; la
/// facture qu'il annule n'entre plus dans la suivante.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contre_passer_la_transition_apres_un_avoir(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    let id = mettre_en(&m, Etat::C).await;
    let e = ecriture_de_la_piece(&transition(&m, 2027).await, "invoice", id);
    avoir_ok(&m, id, "2027-09-10").await;
    avis(
        &m,
        e,
        ("invoice", id),
        "agreed_to_received",
        &[("2200", "81.00")],
        &["credit_note"],
    )
    .await;
    let v = transition(&m, 2028).await;
    assert_eq!(v["proposal"]["pieces"], json!([]), "{v}");
    assert_eq!(v["proposal"]["ignored"], json!([]), "{v}");
}

/// 87-7b2, T-15 — un règlement validé pendant que l'avoir attend le verrou de la
/// facture transitionnée est vu : un seul des deux passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_voit_l_encaissement_concurrent(pool: MySqlPool) {
    let m = monter_alterne(&pool, VatConsideration::Agreed).await;
    let id = mettre_en(&m, Etat::C).await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM invoices WHERE id = ? FOR UPDATE")
        .bind(id)
        .execute(&mut *tx)
        .await
        .unwrap();
    let url = format!("{}/api/v1/credit-notes", m.c.base_url);
    let (client, jeton) = (m.c.client.clone(), m.c.admin.clone());
    let attente = tokio::spawn(async move {
        let corps = json!({ "invoiceId": id, "date": "2027-09-10" });
        let r = client.post(url).bearer_auth(jeton).json(&corps);
        let r = r.send().await.unwrap();
        (r.status().as_u16(), r.json::<Value>().await.unwrap())
    });
    attendre_requete_en_cours(&pool, "SELECT%FROM invoices%FOR UPDATE").await;
    let reglement = sqlx::query(
        "INSERT INTO journal_entries \
         (company_id, fiscal_year_id, entry_number, entry_date, journal, description) \
         SELECT company_id, fiscal_year_id, entry_number + 1000, '2027-04-10', 'Banque', \
                'Encaissement concurrent' FROM journal_entries \
         WHERE id = (SELECT journal_entry_id FROM invoices WHERE id = ?)",
    )
    .bind(id)
    .execute(&mut *tx)
    .await
    .unwrap()
    .last_insert_id();
    sqlx::query(
        "INSERT INTO invoice_settlements \
         (company_id, invoice_id, journal_entry_id, amount, settled_on, settlement_type, \
          settlement_account_id) \
         VALUES (?, ?, ?, 100, '2027-04-10', 'internal_account', ?)",
    )
    .bind(m.c.seeded.company_id)
    .bind(id)
    .bind(reglement)
    .bind(m.c.seeded.accounts["1000"])
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let (s, r) = attente.await.unwrap();
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "CREDIT_NOTE_INVOICE_SETTLED"),
        "{r}"
    );
}

// ---------------------------------------------------------------------------
// Story 87-9 — un paiement fournisseur ne calcule pas sa TVA sur un état dépassé
// ---------------------------------------------------------------------------

/// Lance `chemin` pendant qu'une transaction tient la facture fournisseur `tenue` ; dès
/// qu'il l'attend — son instantané est né —, joue `pendant` avec cette transaction,
/// valide celle-ci, et rend la réponse du chemin.
async fn pendant_l_attente<T>(
    m: &M,
    tenue: i64,
    chemin: impl Future<Output = T>,
    pendant: impl AsyncFnOnce(&mut sqlx::Transaction<'static, sqlx::MySql>),
) -> T {
    let mut tx = m.c.pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM supplier_invoices WHERE id = ? FOR UPDATE")
        .bind(tenue)
        .execute(&mut *tx)
        .await
        .unwrap();
    let course = async {
        let vu = kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &m.c.pool,
            &["FROM supplier_invoices", "FOR UPDATE"],
            || false,
        )
        .await;
        assert!(vu);
        pendant(&mut tx).await;
        tx.commit().await.unwrap();
    };
    tokio::join!(chemin, course).0
}

/// Deux achats au convenu repris par la transition de 2027, et l'écriture de transition
/// du second.
async fn deux_achats_repris(m: &M) -> ([i64; 2], i64) {
    let un = facture_fournisseur(m, "2026-11-10").await;
    let deux = facture_fournisseur(m, "2026-11-11").await;
    let t27 = transitionner(m, 2027).await;
    (
        [un, deux],
        ecriture_de_la_piece(&t27, "supplierInvoice", deux),
    )
}

/// Les deux achats payés : 162 d'impôt préalable en tout, soit 81 chacun ; différé à zéro.
async fn deux_achats_justes(m: &M) {
    assert_eq!(total_au_formulaire(m, "inputTax", &TOUTES).await, dec!(162));
    assert_eq!(solde(m, m.dif_achat).await, Z);
}

async fn statuts(m: &M, ids: &[i64]) -> Vec<String> {
    let mut v = Vec::new();
    for id in ids {
        v.push(
            sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
                .bind(id)
                .fetch_one(&m.c.pool)
                .await
                .unwrap(),
        );
    }
    v
}

/// Un lot de paiement des factures `ids`, dans cet ordre ; le chemin de sa confirmation.
async fn lot(m: &M, banque: i64, ids: &[i64]) -> (i64, String) {
    sqlx::query("UPDATE supplier_invoices SET creditor_iban = 'CH5604835012345678009'")
        .execute(&m.c.pool)
        .await
        .unwrap();
    let (s, lot) = post(
        &m.c,
        "/api/v1/payment-batches",
        json!({ "bankAccountId": banque, "requestedExecutionDate": AUJOURD_HUI,
            "supplierInvoiceIds": ids }),
    )
    .await;
    assert_eq!(s, 200, "{lot}");
    let id = lot["batch"]["id"].as_i64().unwrap();
    (id, format!("/api/v1/payment-batches/{id}/confirm"))
}

/// Le règlement groupé, dans sa transaction, validée même sur un refus (rien d'écrit).
async fn payer_en_groupe(
    m: &M,
    mut tx: sqlx::Transaction<'static, sqlx::MySql>,
    banque: i64,
    mouvement: i64,
    ids: &[i64],
) -> Result<(), kesh_db::repositories::grouped_settlements::GroupRefusal> {
    let r = kesh_db::repositories::grouped_settlements::pay_supplier_invoices_in_tx(
        &mut tx,
        m.c.seeded.company_id,
        banque,
        mouvement,
        ids,
        None,
        1,
        kesh_db::entities::audit_log::Acteur::utilisateur(m.c.seeded.admin_user_id),
        chrono::NaiveDate::from_ymd_opt(2028, 6, 30).unwrap(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    r.map(|_| ())
}

fn refus_de_course(
    r: Result<(), kesh_db::repositories::grouped_settlements::GroupRefusal>,
    id: i64,
) {
    use kesh_db::repositories::grouped_settlements::{
        GroupRefusal, GroupedDocument, IneligibleReason,
    };
    match r {
        Err(GroupRefusal::InvoiceNotEligible { piece, reason }) => {
            assert_eq!(reason, IneligibleReason::RaceDuringUpdate);
            assert_eq!(piece.document, GroupedDocument::SupplierInvoice(id));
        }
        autre => panic!("attendu race_during_update, reçu {autre:?}"),
    }
}

async fn statut_du_mouvement(m: &M, id: i64) -> String {
    sqlx::query_scalar("SELECT status FROM bank_transactions WHERE id = ?")
        .bind(id)
        .fetch_one(&m.c.pool)
        .await
        .unwrap()
}

/// 87-9, T-1 (AC-1) — la transition de la seconde facture du lot contre-passée pendant
/// que la confirmation attend la première : refus, lot intact ; refait, il passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_confirme_pendant_une_contre_passation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let (ids, e) = deux_achats_repris(&m).await;
    let (lot, chemin) = lot(&m, b, &ids).await;
    let corps = json!({ "paymentDate": "2027-02-10" });
    let (s, r) = pendant_l_attente(&m, ids[0], post(&m.c, &chemin, corps.clone()), async |_| {
        contre_passer(&m, e).await
    })
    .await;
    if s == 200 {
        deux_achats_justes(&m).await;
    }
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{r}"
    );
    assert_eq!(statuts(&m, &ids).await, ["open", "open"]);
    let statut: String = sqlx::query_scalar("SELECT status FROM payment_batches WHERE id = ?")
        .bind(lot)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(statut, "generated");
    let (s, r) = post(&m.c, &chemin, corps).await;
    assert_eq!(s, 200, "{r}");
    deux_achats_justes(&m).await;
}

/// 87-9, T-2 (AC-2) — la même course au règlement groupé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn groupe_paye_pendant_une_contre_passation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let (ids, e) = deux_achats_repris(&m).await;
    let t = transaction_bancaire(&m, b, dec!(-2162), "2027-02-10").await;
    let tx = pool.begin().await.unwrap();
    let r = pendant_l_attente(
        &m,
        ids[0],
        payer_en_groupe(&m, tx, b, t, &ids),
        async |_| contre_passer(&m, e).await,
    )
    .await;
    if r.is_ok() {
        deux_achats_justes(&m).await;
    }
    refus_de_course(r, ids[1]);
    assert_eq!(statuts(&m, &ids).await, ["open", "open"]);
    assert_eq!(statut_du_mouvement(&m, t).await, "pending");
    let tx = pool.begin().await.unwrap();
    payer_en_groupe(&m, tx, b, t, &ids).await.unwrap();
    deux_achats_justes(&m).await;
}

/// 87-9, T-3 (AC-3) — la même course au rapprochement de deux paiements : le premier
/// passe, le second est refusé seul ; refait, il passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rapprochement_pendant_une_contre_passation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let (ids, e) = deux_achats_repris(&m).await;
    let t1 = transaction_bancaire(&m, b, dec!(-1081), "2027-02-10").await;
    let t2 = transaction_bancaire(&m, b, dec!(-1081), "2027-02-11").await;
    let p = |t: i64, f: i64| json!({ "type": "supplier_invoice", "bankTransactionId": t, "supplierInvoiceId": f });
    let (ok, ko) = pendant_l_attente(
        &m,
        ids[0],
        proposer(&m, b, json!([p(t1, ids[0]), p(t2, ids[1])])),
        async |_| contre_passer(&m, e).await,
    )
    .await;
    if ko == json!([]) {
        deux_achats_justes(&m).await;
    }
    assert_eq!(ok.as_array().unwrap().len(), 1, "{ok} {ko}");
    assert_eq!(ok[0]["bankTransactionId"], t1, "{ok}");
    assert_eq!(
        ko,
        json!([{ "bankTransactionId": t2, "errorCode": "RECONCILIATION_INVOICE_NOT_ELIGIBLE",
            "details": { "reason": "race_during_update" } }])
    );
    assert_eq!(statuts(&m, &ids).await, ["paid", "open"]);
    let (ok, ko) = proposer(&m, b, json!([p(t2, ids[1])])).await;
    assert_eq!(ko, json!([]), "{ok}");
    deux_achats_justes(&m).await;
}

/// 87-9, T-4 (AC-4) — depuis la fiche, la facture est verrouillée avant toute lecture :
/// le paiement voit la contre-passation, et passe avec la TVA juste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiche_payee_pendant_une_contre_passation(pool: MySqlPool) {
    use kesh_db::repositories::journal_entries::{CancellationDating, reverse_in_tx};
    let m = monter(&pool).await;
    let f = facture_fournisseur(&m, "2026-11-10").await;
    let e = ecriture_de(&transitionner(&m, 2027).await);
    let (s, r) = pendant_l_attente(&m, f, tenter_de_payer(&m, f, "2027-02-10"), async |tx| {
        reverse_in_tx(
            tx,
            m.c.seeded.company_id,
            e,
            kesh_db::entities::audit_log::Acteur::utilisateur(m.c.seeded.admin_user_id),
            CancellationDating::OriginDate,
        )
        .await
        .unwrap();
        sqlx::query("UPDATE supplier_invoices SET version = version + 1 WHERE id = ?")
            .bind(f)
            .execute(&mut **tx)
            .await
            .unwrap();
    })
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(statuts(&m, &[f]).await, ["paid"]);
    assert_eq!(total_au_formulaire(&m, "inputTax", &TOUTES).await, dec!(81));
    assert_eq!(solde(&m, m.dif_achat).await, Z);
}

/// 87-9, T-5 (AC-5) — une transition passée pendant qu'un lot antidaté attend la facture
/// ne se contourne pas : refus ; refait, la borne de date est dite.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_antidate_pendant_une_transition(pool: MySqlPool) {
    use kesh_api::services::transition_tva::calculer;
    let m = monter(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let f = facture_fournisseur(&m, "2026-11-10").await;
    let (_, chemin) = lot(&m, b, &[f]).await;
    let corps = json!({ "paymentDate": "2026-12-20" });
    let (s, r) = pendant_l_attente(&m, f, post(&m.c, &chemin, corps.clone()), async |tx| {
        let cid = m.c.seeded.company_id;
        let jour = chrono::NaiveDate::from_ymd_opt(2028, 6, 30).unwrap();
        let c = calculer(tx, cid, 2027, jour).await.unwrap();
        let p = c.proposition.unwrap();
        assert_eq!(p.pieces.len(), 1);
        use kesh_db::repositories::vat_mode_transitions::{TransitionAEcrire, ecrire_in_tx};
        let t = TransitionAEcrire {
            company_id: cid,
            year: 2027,
            sens: c.sens.unwrap(),
            comptes: &c.comptes,
            acteur: kesh_db::entities::audit_log::Acteur::utilisateur(m.c.seeded.admin_user_id),
            libelle: &|piece| format!("Transition {piece}"),
        };
        ecrire_in_tx(
            tx,
            &t,
            &p.pieces,
            json!({ "year": 2027, "direction": "agreed_to_received" }),
        )
        .await
        .unwrap();
    })
    .await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "OPTIMISTIC_LOCK_CONFLICT"),
        "{r}"
    );
    let (s, r) = post(&m.c, &chemin, corps).await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_TRANSITION_POSTED_FOR_PIECE"),
        "{r}"
    );
}

/// 87-9, T-6 (AC-6) — aucun faux refus : lot et groupe de deux factures dont les versions
/// diffèrent passent. Une facture validée après la naissance de l'instantané, elle, est
/// refusée comme une course, non par une erreur interne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paiements_sans_concurrence_a_versions_differentes(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let mut paires = Vec::new();
    for _ in 0..2 {
        let paire = [
            facture_fournisseur(&m, "2026-11-10").await,
            facture_fournisseur(&m, "2026-11-10").await,
        ];
        // Un brouillon modifié une fois compte une version de plus.
        sqlx::query("UPDATE supplier_invoices SET version = version + 1 WHERE id = ?")
            .bind(paire[1])
            .execute(&pool)
            .await
            .unwrap();
        let v: Vec<i32> = sqlx::query_scalar(
            "SELECT version FROM supplier_invoices WHERE id IN (?, ?) ORDER BY id",
        )
        .bind(paire[0])
        .bind(paire[1])
        .fetch_all(&pool)
        .await
        .unwrap();
        assert_ne!(v[0], v[1], "le montage exige deux versions différentes");
        paires.push(paire);
    }
    let (_, chemin) = lot(&m, b, &paires[0]).await;
    let (s, r) = post(&m.c, &chemin, json!({ "paymentDate": "2026-12-20" })).await;
    assert_eq!(s, 200, "{r}");
    let t = transaction_bancaire(&m, b, dec!(-2162), "2026-12-20").await;
    let tx = pool.begin().await.unwrap();
    payer_en_groupe(&m, tx, b, t, &paires[1]).await.unwrap();
    for paire in &paires {
        assert_eq!(statuts(&m, paire).await, ["paid", "paid"]);
    }

    let ancienne = facture_fournisseur(&m, "2026-11-10").await;
    let t = transaction_bancaire(&m, b, dec!(-2162), "2026-12-21").await;
    let mut tx = pool.begin().await.unwrap();
    let _: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM supplier_invoices")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    let neuve = facture_fournisseur(&m, "2026-11-10").await;
    let r = payer_en_groupe(&m, tx, b, t, &[ancienne, neuve]).await;
    refus_de_course(r, neuve);
    assert_eq!(statuts(&m, &[ancienne, neuve]).await, ["open", "open"]);
}

// ---------------------------------------------------------------------------
// L'état des pièces au moment du changement (art. 106 OTVA)
// ---------------------------------------------------------------------------

/// Lit puis confirme sans exiger de statut : une proposition vide rend `200`.
async fn tenter_la_transition(m: &M, year: i32) -> (u16, Value) {
    let v = transition(m, year).await;
    confirmer(m, year, &v["proposal"]["fingerprint"]).await
}

/// `(année, trimestre, montant attendu)`, montants lus au formulaire : tous les
/// écarts sont rendus ensemble.
async fn ecarts_par_periode(
    m: &M,
    champ: &str,
    attendus: &[(i32, u32, Decimal)],
) -> Vec<(i32, u32, Decimal, Decimal)> {
    let mut ecarts = Vec::new();
    for (y, p, attendu) in attendus {
        let lu = total_au_formulaire(m, champ, &[(*y, *p)]).await;
        if lu != *attendu {
            ecarts.push((*y, *p, *attendu, lu));
        }
    }
    ecarts
}

/// Convenu → reçu : facture 1 081 de novembre 2026, réglée le 10.4.2027, avant
/// la confirmation. Ouverte au moment du changement, sa TVA se retire au premier
/// trimestre 2027 et se déclare au deuxième, avec le règlement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_client_regle_au_deuxieme_trimestre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    regle(&m, id, "1081", "2027-04-10").await;
    let (s, b) = tenter_la_transition(&m, 2027).await;
    let attendus = [
        (2026, 4, dec!(81)),
        (2027, 1, dec!(-81)),
        (2027, 2, dec!(81)),
        (2027, 3, Z),
    ];
    let ecarts = ecarts_par_periode(&m, "taxDue", &attendus).await;
    assert!(ecarts.is_empty(), "{ecarts:?} ; confirmation {s} : {b}");
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// Le même cas sur un achat : impôt préalable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_fournisseur_paye_au_deuxieme_trimestre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_fournisseur(&m, "2026-11-10").await;
    payer(&m, id, "2027-04-10").await;
    let (s, b) = tenter_la_transition(&m, 2027).await;
    let attendus = [
        (2026, 4, dec!(81)),
        (2027, 1, dec!(-81)),
        (2027, 2, dec!(81)),
        (2027, 3, Z),
    ];
    let ecarts = ecarts_par_periode(&m, "inputTax", &attendus).await;
    assert!(ecarts.is_empty(), "{ecarts:?} ; confirmation {s} : {b}");
    assert_eq!(solde(&m, m.dif_achat).await, Z);
}

/// Reçu → convenu : facture 1 081 de novembre 2027, réglée le 10.4.2028, avant
/// la confirmation. Ouverte au moment du changement, elle s'impose au premier
/// trimestre 2028 ; son règlement ne déclare plus rien au deuxième.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_client_regle_au_deuxieme_trimestre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-11-10").await;
    regle(&m, id, "1081", "2028-04-10").await;
    let (s, b) = tenter_la_transition(&m, 2028).await;
    let attendus = [
        (2027, 4, Z),
        (2028, 1, dec!(81)),
        (2028, 2, Z),
        (2028, 3, Z),
    ];
    let ecarts = ecarts_par_periode(&m, "taxDue", &attendus).await;
    assert!(ecarts.is_empty(), "{ecarts:?} ; confirmation {s} : {b}");
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// Le même cas sur un achat : impôt préalable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_fournisseur_paye_au_deuxieme_trimestre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_fournisseur(&m, "2027-11-10").await;
    payer(&m, id, "2028-04-10").await;
    let (s, b) = tenter_la_transition(&m, 2028).await;
    let attendus = [
        (2027, 4, Z),
        (2028, 1, dec!(81)),
        (2028, 2, Z),
        (2028, 3, Z),
    ];
    let ecarts = ecarts_par_periode(&m, "inputTax", &attendus).await;
    assert!(ecarts.is_empty(), "{ecarts:?} ; confirmation {s} : {b}");
    assert_eq!(solde(&m, m.dif_achat).await, Z);
}

/// L'ordre des transitions : une facture de 2026 et une de 2027, ouvertes ; 2028
/// tentée avant 2027, puis 2027, puis 2028 de nouveau. Les décomptes sont ceux de
/// l'ordre des années : −81 en 2027/1, +162 en 2028/1.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transitions_confirmees_dans_le_desordre(pool: MySqlPool) {
    let m = monter(&pool).await;
    facture_1081(&m, "2026-11-10").await;
    facture_1081(&m, "2027-11-10").await;
    let mut suivi = Vec::new();
    for annee in [2028, 2027, 2028] {
        let (s, b) = tenter_la_transition(&m, annee).await;
        suivi.push((annee, s, b["error"]["code"].clone()));
    }
    let attendus = [
        (2026, 4, dec!(81)),
        (2027, 1, dec!(-81)),
        (2027, 4, Z),
        (2028, 1, dec!(162)),
        (2028, 2, Z),
    ];
    let ecarts = ecarts_par_periode(&m, "taxDue", &attendus).await;
    assert!(ecarts.is_empty(), "{ecarts:?} ; confirmations {suivi:?}");
    assert_eq!(
        suivi,
        [
            (2028, 409, json!("VAT_TRANSITION_OUT_OF_ORDER")),
            (2027, 201, Value::Null),
            (2028, 201, Value::Null),
        ]
    );
}

/// Une transition postérieure déjà passée : celle de 2027, devenue nécessaire
/// (facture de 2026 validée depuis), est refusée et nomme 2028 ; 2028 contre-
/// passée, 2027 puis 2028 se confirment.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transition_posterieure_deja_passee(pool: MySqlPool) {
    let m = monter(&pool).await;
    facture_1081(&m, "2027-11-10").await;
    let t28 = transitionner(&m, 2028).await;
    let ancienne = facture_1081(&m, "2026-11-10").await;
    let v = transition(&m, 2027).await;
    assert_eq!(v["blockers"], json!(["later_transition_posted"]), "{v}");
    assert_eq!(v["blockingYear"], 2028);
    assert_eq!(v["blockingPieces"][0]["id"], ancienne, "{v}");
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = tenter_la_transition(&m, 2027).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_TRANSITION_OUT_OF_ORDER"));
    assert_eq!(
        b["error"]["details"],
        json!({ "year": 2027, "blockingYear": 2028, "reason": "later_transition_posted",
            "pieces": v["blockingPieces"] })
    );
    assert!(message_fr(&b).contains("2028"), "{b}");
    let nom = v["blockingPieces"][0]["label"].as_str().unwrap();
    assert!(message_fr(&b).contains(nom), "{b}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
    contre_passer(&m, ecriture_de(&t28)).await;
    transitionner(&m, 2027).await;
    transitionner(&m, 2028).await;
    assert_eq!(
        par_periode(&m).await,
        attendu(&[
            ((2026, 4), dec!(81)),
            ((2027, 1), dec!(-81)),
            ((2028, 1), dec!(162)),
        ])
    );
}

/// L'écriture de régularisation du règlement `reglement`, lue à l'audit.
async fn regularisation_de(m: &M, reglement: &Value) -> i64 {
    let traces: Vec<Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'vat_transition.posted' ORDER BY id DESC",
    )
    .fetch_all(&m.c.pool)
    .await
    .unwrap();
    traces
        .iter()
        .flat_map(|t| t["entries"].as_array().unwrap())
        .find(|e| e["regularizes"] == *reglement)
        .unwrap_or_else(|| panic!("aucune régularisation de {reglement} : {traces:?}"))
        ["journalEntryId"]
        .as_i64()
        .unwrap()
}

/// Le nombre de contre-passations de l'écriture `id`.
async fn contre_passations(m: &M, id: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
        .bind(id)
        .fetch_one(&m.c.pool)
        .await
        .unwrap()
}

/// Les codes de `warnings`.
fn avertis(r: &Value) -> Vec<&str> {
    r["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["code"].as_str().unwrap())
        .collect()
}

const REGULARISATION_DEFAITE: &str = "VAT_TRANSITION_REGULARIZATION_REVERSED";

/// Réglée **au premier trimestre** avant la confirmation : la correction et le
/// règlement tombent dans la même période, rien n'est proposé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglee_au_premier_trimestre_rien_a_corriger(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = facture_1081(&m, "2026-11-10").await;
    regle(&m, a, "1081", "2027-03-31").await;
    let b = facture_1081(&m, "2027-11-10").await;
    regle(&m, b, "1081", "2028-03-31").await;
    for annee in [2027, 2028] {
        let v = transition(&m, annee).await;
        assert_eq!(v["proposal"]["pieces"], json!([]), "{v}");
        assert_eq!(tenter_la_transition(&m, annee).await.0, 200);
    }
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2026, 4), dec!(81)), ((2028, 1), dec!(81))])
    );
}

/// Convenu → reçu, trois règlements partiels (T1, T2, T3) avant la confirmation :
/// −40,50 au premier trimestre, +20,25 à chacun des deux suivants. Annuler celui
/// du T2 ne défait que **sa** régularisation ; réglé de nouveau, il déclare sa TVA
/// à sa date. Contre-passer ensuite la transition ne la défait pas deux fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_partiels_un_seul_annule(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    regle(&m, id, "540.50", "2027-02-10").await;
    let deux = regle(&m, id, "270.25", "2027-05-10").await;
    let trois = regle(&m, id, "270.25", "2027-08-10").await;
    let v = transitionner(&m, 2027).await;
    assert_eq!(v["posted"]["entries"].as_array().unwrap().len(), 3, "{v}");
    assert_eq!(v["posted"]["entries"][1]["entryDate"], "2027-05-10");
    let attendus = |t2: Decimal| {
        attendu(&[
            ((2026, 4), dec!(81)),
            ((2027, 1), dec!(-40.50)),
            ((2027, 2), t2),
            ((2027, 3), dec!(20.25)),
        ])
    };
    assert_eq!(par_periode(&m).await, attendus(dec!(20.25)));
    assert_eq!(solde(&m, m.dif).await, Z);
    let regul = regularisation_de(&m, &deux["journalEntryId"]).await;
    let autre = regularisation_de(&m, &trois["journalEntryId"]).await;
    let (s, r) = annuler_reglement(&m, id, &deux["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(avertis(&r), [REGULARISATION_DEFAITE], "{r}");
    assert_eq!(r["warnings"][0]["details"]["journalEntryId"], regul, "{r}");
    assert_eq!(r["warnings"][0]["details"]["date"], "2027-05-10");
    assert_eq!(
        contre_passation_de(&m, regul).await.1,
        d(2027, 5, 10),
        "à la date du règlement"
    );
    let (_, _, details) = trace_de_contre_passation(&m).await;
    assert_eq!(
        details["cancelledSettlementEntryId"], deux["journalEntryId"],
        "{details}"
    );
    assert_eq!(contre_passations(&m, autre).await, 0);
    assert_eq!(par_periode(&m).await, attendus(Z));
    assert_eq!(solde(&m, m.dif).await, dec!(-20.25));
    regle(&m, id, "270.25", "2027-05-20").await;
    assert_eq!(par_periode(&m).await, attendus(dec!(20.25)));
    assert_eq!(solde(&m, m.dif).await, Z);
    // La transition entière, après le nouveau règlement : à confirmer ; la
    // régularisation déjà défaite ne l'est pas une seconde fois.
    let (s, r) = contre_passer_avec(&m, ecriture_de(&v), confirme()).await;
    assert_eq!(s, 201, "{r}");
    assert_eq!(contre_passations(&m, regul).await, 1);
    assert_eq!(contre_passations(&m, autre).await, 1);
    // Confirmée de nouveau, elle retrouve les mêmes périodes : le règlement du
    // 20.5, passé sous la première, avait déjà suivi le nouveau mode.
    transitionner(&m, 2027).await;
    assert_eq!(par_periode(&m).await, attendus(dec!(20.25)));
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// Reçu → convenu, le cycle complet : réglée au T2 avant la confirmation (81 au
/// T1, rien au T2), règlement annulé (inchangé), réglée de nouveau (inchangé).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_annulation_puis_nouveau_reglement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-11-10").await;
    let un = regle(&m, id, "1081", "2028-04-10").await;
    transitionner(&m, 2028).await;
    let voulu = attendu(&[((2028, 1), dec!(81))]);
    assert_eq!(par_periode(&m).await, voulu);
    let (s, r) = annuler_reglement(&m, id, &un["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(avertis(&r), [REGULARISATION_DEFAITE], "{r}");
    assert_eq!(par_periode(&m).await, voulu);
    assert_eq!(solde(&m, m.dif).await, Z);
    regle(&m, id, "1081", "2028-05-10").await;
    assert_eq!(par_periode(&m).await, voulu);
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// Une perte, un avoir, et un escompte après un règlement, tous au T2 avant la
/// confirmation : chaque période porte ce qu'une transition confirmée le 1er
/// janvier aurait donné. Convenu → reçu : −81 par pièce au T1, puis la seule TVA
/// encaissée au T2 ; reçu → convenu : +81 au T1, puis la diminution au T2.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn perte_avoir_et_escompte_au_deuxieme_trimestre(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (naissance, annee) in [("2026-11-10", 2027), ("2027-11-10", 2028)] {
        let le = format!("{annee}-05-10");
        let perdue = facture_1081(&m, naissance).await;
        solder_ok(&m, perdue, "bad_debt", &le).await;
        let creditee = facture_1081(&m, naissance).await;
        avoir_ok(&m, creditee, &le).await;
        // 1 000 encaissés (74,93 de TVA), 81 d'escompte (6,07).
        let escomptee = facture_1081(&m, naissance).await;
        regle(&m, escomptee, "1000", &format!("{annee}-05-02")).await;
        solder_ok(&m, escomptee, "discount", &le).await;
        let v = transitionner(&m, annee).await;
        // Trois corrections, une régularisation par geste.
        assert_eq!(v["posted"]["entries"].as_array().unwrap().len(), 7, "{v}");
        assert_eq!(solde(&m, m.dif).await, Z, "{annee}");
    }
    assert_eq!(
        par_periode(&m).await,
        attendu(&[
            ((2026, 4), dec!(243)),
            ((2027, 1), dec!(-243)),
            ((2027, 2), dec!(74.93)),
            ((2028, 1), dec!(243)),
            ((2028, 2), dec!(74.93) - dec!(243)),
        ])
    );
}

/// Réglée **sous** la transition, puis transition contre-passée et confirmée de
/// nouveau : le règlement a déjà suivi le nouveau mode, il n'est ni compté deux
/// fois ni régularisé — au T1 comme au T2, client et fournisseur, deux sens.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglee_sous_une_transition_contre_passee_puis_reconfirmee(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (naissance, annee) in [("2026-11-10", 2027), ("2027-11-10", 2028)] {
        let f = facture_1081(&m, naissance).await;
        let g = facture_1081(&m, naissance).await;
        let a = facture_fournisseur(&m, naissance).await;
        let v = transitionner(&m, annee).await;
        regle(&m, f, "1081", &format!("{annee}-02-10")).await;
        regle(&m, g, "1081", &format!("{annee}-05-10")).await;
        payer(&m, a, &format!("{annee}-05-10")).await;
        let (ventes, achats) = (par_periode(&m).await, par_periode_de(&m, "inputTax").await);
        for (kind, id) in [("invoice", f), ("invoice", g), ("supplierInvoice", a)] {
            let e = ecriture_de_la_piece(&v, kind, id);
            let (s, r) = contre_passer_avec(&m, e, confirme()).await;
            assert_eq!(s, 201, "{r}");
        }
        assert_ne!(par_periode(&m).await, ventes, "la transition est défaite");
        let v = transitionner(&m, annee).await;
        assert_eq!(v["posted"]["entries"].as_array().unwrap().len(), 3, "{v}");
        assert_eq!(par_periode(&m).await, ventes, "{annee}");
        assert_eq!(par_periode_de(&m, "inputTax").await, achats, "{annee}");
        assert_eq!(solde(&m, m.dif).await, Z);
        assert_eq!(solde(&m, m.dif_achat).await, Z);
    }
}

/// Reçu → convenu : un règlement sous la transition, un autre après sa contre-
/// passation, puis la transition confirmée de nouveau : 81 au T1, rien ensuite.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglements_avant_et_apres_la_contre_passation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-11-10").await;
    let e = ecriture_de(&transitionner(&m, 2028).await);
    regle(&m, id, "540.50", "2028-04-10").await;
    let (s, r) = contre_passer_avec(&m, e, confirme()).await;
    assert_eq!(s, 201, "{r}");
    regle(&m, id, "540.50", "2028-05-10").await;
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 2), dec!(81))]));
    transitionner(&m, 2028).await;
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(81))]));
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// Confirmée en retard puis contre-passée par **une** écriture de la pièce : sa
/// régularisation part avec elle, à sa date ; confirmée de nouveau, mêmes périodes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_piece_se_contre_passe_en_entier(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    let un = regle(&m, id, "1081", "2027-04-10").await;
    let v = transitionner(&m, 2027).await;
    let regul = regularisation_de(&m, &un["journalEntryId"]).await;
    let voulu = par_periode(&m).await;
    // Par la régularisation : la correction du 1er janvier part aussi.
    contre_passer(&m, regul).await;
    assert_eq!(
        contre_passation_de(&m, regul).await.1,
        d(2027, 4, 10),
        "à sa date"
    );
    assert_eq!(
        contre_passation_de(&m, ecriture_de(&v)).await.1,
        d(2027, 1, 1)
    );
    assert_eq!(par_periode(&m).await, attendu(&[((2026, 4), dec!(81))]));
    assert_eq!(transition(&m, 2027).await["posted"], Value::Null);
    transitionner(&m, 2027).await;
    assert_eq!(par_periode(&m).await, voulu);
}

/// Un règlement du T2 enregistré entre l'aperçu et la confirmation : la
/// proposition a changé. Au T2 déposé, l'aperçu nomme la période et la
/// confirmation est refusée, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regularisation_concurrente_ou_en_periode_deposee(pool: MySqlPool) {
    let m = monter(&pool).await;
    common::xml_tva::uid_valide(&pool, m.c.seeded.company_id).await;
    let id = facture_1081(&m, "2026-11-10").await;
    let v = transition(&m, 2027).await;
    regle(&m, id, "1081", "2027-04-10").await;
    let (s, r) = confirmer(&m, 2027, &v["proposal"]["fingerprint"]).await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_TRANSITION_PROPOSAL_CHANGED")
    );
    deposer(&m, 2027, 2).await;
    let v = transition(&m, 2027).await;
    assert_eq!(v["blockers"], json!(["regularization_period_filed"]), "{v}");
    assert_eq!(
        v["filedPeriods"],
        json!([{ "from": "2027-04-01", "to": "2027-06-30" }])
    );
    assert_eq!(v["proposal"]["totals"]["taxDue"], "-81.00");
    assert_eq!(v["proposal"]["regularizationTotals"]["taxDue"], "81.00");
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = tenter_la_transition(&m, 2027).await;
    assert_eq!((s, code_erreur(&r)), (409, "VAT_PERIOD_FILED"), "{r}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
}

/// Un règlement régularisé dont la période est déposée, ou l'exercice clos, ne
/// s'annule pas : ni lui ni sa régularisation ne bougent.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annulation_d_un_reglement_regularise_refusee_en_entier(pool: MySqlPool) {
    let m = monter(&pool).await;
    common::xml_tva::uid_valide(&pool, m.c.seeded.company_id).await;
    exercices_annuels(&m).await;
    let id = facture_1081(&m, "2026-11-10").await;
    let un = regle(&m, id, "1081", "2027-04-10").await;
    transitionner(&m, 2027).await;
    let avant = empreinte_des_livres(&m).await;
    statut_de_l_exercice(&m, 2027, "Closed").await;
    let (s, r) = annuler_reglement(&m, id, &un["journalEntryId"]).await;
    assert!(s >= 400, "{r}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
    statut_de_l_exercice(&m, 2027, "Open").await;
    deposer(&m, 2027, 2).await;
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = annuler_reglement(&m, id, &un["journalEntryId"]).await;
    assert_eq!((s, code_erreur(&r)), (409, "VAT_PERIOD_FILED"), "{r}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
}

/// Chaque chemin qui défait un règlement régularisé défait sa régularisation :
/// paiement fournisseur annulé, dé-rapprochement unitaire et groupé, client et
/// fournisseur. Les pièces restent corrigées au 1er janvier seulement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regularisation_defaite_par_chaque_chemin(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let naissance = "2027-12-20";
    let (g1, g2) = (
        facture_1081(&m, naissance).await,
        facture_540(&m, naissance).await,
    );
    let (h1, h2) = (
        facture_fournisseur(&m, naissance).await,
        achat_540(&m, naissance).await,
    );
    let seul = facture(&m, naissance, vec![ligne(m.normal, "2000", "8.1")]).await;
    let achat = facture_fournisseur(&m, naissance).await;
    let le = "2028-04-05";
    // La fenêtre du rapprochement client court depuis l'échéance.
    sqlx::query("UPDATE invoices SET due_date = '2028-04-01'")
        .execute(&pool)
        .await
        .unwrap();
    let mut mouvements = Vec::new();
    for (montant, proposition) in [
        (
            dec!(1621.50),
            json!({ "type": "invoice_group", "invoiceIds": [g1, g2] }),
        ),
        (
            dec!(-1621.50),
            json!({ "type": "supplier_invoice_group", "supplierInvoiceIds": [h1, h2] }),
        ),
        (
            dec!(2162.00),
            json!({ "type": "invoice", "invoiceId": seul }),
        ),
    ] {
        let t = transaction_bancaire(&m, b, montant, le).await;
        let mut p = proposition;
        p["bankTransactionId"] = json!(t);
        accepter(&m, b, p).await;
        mouvements.push(t);
    }
    payer(&m, achat, le).await;
    let v = transitionner(&m, 2028).await;
    assert_eq!(v["posted"]["entries"].as_array().unwrap().len(), 12, "{v}");
    let (ventes, achats) = (
        attendu(&[((2028, 1), dec!(283.50))]),
        attendu(&[((2028, 1), dec!(202.50))]),
    );
    assert_eq!(par_periode(&m).await, ventes);
    assert_eq!(par_periode_de(&m, "inputTax").await, achats);
    for (t, n) in mouvements.into_iter().zip([2, 2, 1]) {
        let (s, r) = de_rapprocher(&m, t).await;
        assert_eq!(s, 200, "{r}");
        assert_eq!(avertis(&r), vec![REGULARISATION_DEFAITE; n], "{r}");
    }
    let (s, r) = annuler_paiement(&m, achat).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(avertis(&r), [REGULARISATION_DEFAITE], "{r}");
    assert_eq!(par_periode(&m).await, ventes);
    assert_eq!(par_periode_de(&m, "inputTax").await, achats);
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.dif_achat).await, Z);
    // Payées de nouveau : rien de plus.
    regle(&m, seul, "2162", "2028-05-10").await;
    payer(&m, achat, "2028-05-10").await;
    assert_eq!(par_periode(&m).await, ventes);
    assert_eq!(par_periode_de(&m, "inputTax").await, achats);
}

/// Une facture de 2026 réglée en 2028, les deux transitions confirmées ensuite :
/// −81 en 2027/1, +81 en 2028/1, rien au règlement, régularisé deux fois en sens
/// contraires. L'annuler défait les deux ; réglée de nouveau : inchangé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_transitions_confirmees_apres_le_reglement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    let un = regle(&m, id, "1081", "2028-04-10").await;
    transitionner(&m, 2027).await;
    transitionner(&m, 2028).await;
    let voulu = attendu(&[
        ((2026, 4), dec!(81)),
        ((2027, 1), dec!(-81)),
        ((2028, 1), dec!(81)),
    ]);
    assert_eq!(par_periode(&m).await, voulu);
    let (s, r) = annuler_reglement(&m, id, &un["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(avertis(&r), [REGULARISATION_DEFAITE; 2], "{r}");
    assert_eq!(par_periode(&m).await, voulu);
    regle(&m, id, "1081", "2028-05-10").await;
    assert_eq!(par_periode(&m).await, voulu);
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// La première période est celle du **réglage** de l'année : une facture de 2026
/// réglée le `reglee`, 2027 à la périodicité donnée.
async fn premiere_periode(
    pool: MySqlPool,
    periodicite: &str,
    reglee: &str,
    attendus: &[(i32, u32, Decimal)],
) {
    let m = monter(&pool).await;
    sqlx::query("UPDATE vat_years SET periodicity = ? WHERE company_id = ? AND year = 2027")
        .bind(periodicite)
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let id = facture_1081(&m, "2026-11-10").await;
    regle(&m, id, "1081", reglee).await;
    let (s, b) = tenter_la_transition(&m, 2027).await;
    let ecarts = ecarts_par_periode(&m, "taxDue", attendus).await;
    assert!(ecarts.is_empty(), "{ecarts:?} ; confirmation {s} : {b}");
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// Année mensuelle : réglée en février, régularisée en février.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn premiere_periode_d_une_annee_mensuelle(pool: MySqlPool) {
    let attendus = [(2027, 1, dec!(-81)), (2027, 2, dec!(81)), (2027, 3, Z)];
    premiere_periode(pool, "monthly", "2027-02-10", &attendus).await;
}

/// Année semestrielle : réglée en avril, dans la première période, rien à passer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn premiere_periode_d_une_annee_semestrielle(pool: MySqlPool) {
    let attendus = [(2027, 1, Z), (2027, 2, Z)];
    premiere_periode(pool, "half_yearly", "2027-04-10", &attendus).await;
}

/// Année semestrielle : réglée en août, régularisée au second semestre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn seconde_periode_d_une_annee_semestrielle(pool: MySqlPool) {
    let attendus = [(2027, 1, dec!(-81)), (2027, 2, dec!(81))];
    premiere_periode(pool, "half_yearly", "2027-08-10", &attendus).await;
}

/// Décompte annuel : tout tombe dans la seule période, rien à passer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn premiere_periode_d_une_annee_annuelle(pool: MySqlPool) {
    premiere_periode(pool, "yearly", "2027-08-10", &[(2027, 1, Z)]).await;
}

const A_CONFIRMER_DE_NOUVEAU: &str = "VAT_TRANSITION_TO_RECONFIRM";

/// Les chiffres 200, 235, 289 et 299 d'une période.
async fn chiffres_du_ca(m: &M, y: i32, p: u32) -> [Decimal; 4] {
    let (s, f) = get(&m.c, &format!("/api/v1/vat-periods/{y}/{p}/form")).await;
    assert_eq!(s, 200, "{f}");
    [200, 235, 289, 299].map(|b| {
        f["figures"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|x| x["box"] == b)
            .map(|x| dec_de(&x["amount"]))
            .sum()
    })
}

/// Les chiffres du chiffre d'affaires d'une transition confirmée en retard sont ceux
/// d'une transition confirmée le 1er janvier : la régularisation se retire du chiffre
/// du geste (200 d'un encaissement, 235 d'une perte ou d'un avoir), elle ne gonfle ni
/// l'un ni l'autre. Encaissement de 540,50 au T2, perte du reste et avoir au T3.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chiffres_200_235_289_299_comme_a_temps(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (naissance, annee) in [("2026-11-10", 2027), ("2027-11-10", 2028)] {
        let id = facture_1081(&m, naissance).await;
        let creditee = facture_1081(&m, naissance).await;
        regle(&m, id, "540.50", &format!("{annee}-05-10")).await;
        solder_ok(&m, id, "bad_debt", &format!("{annee}-08-10")).await;
        avoir_ok(&m, creditee, &format!("{annee}-08-11")).await;
        transitionner(&m, annee).await;
    }
    let mut lus = Vec::new();
    for (y, p) in [
        (2027, 1),
        (2027, 2),
        (2027, 3),
        (2028, 1),
        (2028, 2),
        (2028, 3),
    ] {
        lus.push(chiffres_du_ca(&m, y, p).await);
    }
    assert_eq!(
        lus,
        [
            // Convenu → reçu : 2 000 retirés au 1er janvier, 500 encaissés ; la perte et
            // l'avoir n'éteignent que du différé.
            [Z, dec!(2000), dec!(2000), dec!(-2000)],
            [dec!(500), Z, Z, dec!(500)],
            [Z, Z, Z, Z],
            // Reçu → convenu : 2 000 imposés au 1er janvier, rien à l'encaissement ; la
            // perte et l'avoir diminuent la contre-prestation.
            [dec!(2000), Z, Z, dec!(2000)],
            [Z, Z, Z, Z],
            [Z, dec!(1500), dec!(1500), dec!(-1500)],
        ]
    );
}

/// Règlement régularisé puis annulé : le geste, sa régularisation et leurs contre-
/// passations se compensent chiffre par chiffre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chiffres_apres_l_annulation_d_un_reglement_regularise(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-11-10").await;
    let un = regle(&m, id, "1081", "2028-04-10").await;
    transitionner(&m, 2028).await;
    let (s, r) = annuler_reglement(&m, id, &un["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        chiffres_du_ca(&m, 2028, 1).await,
        [dec!(1000), Z, Z, dec!(1000)]
    );
    assert_eq!(chiffres_du_ca(&m, 2028, 2).await, [Z, Z, Z, Z]);
}

/// Une diminution de 500 imposable, posée en base : elle garde le 235 positif, où un
/// montant négatif ne serait que reporté au 200.
async fn diminution_de_500(m: &M, le: chrono::NaiveDate) {
    let produit = m.c.seeded.accounts["3000"];
    poser_sql(
        &m.c,
        le,
        &[
            (produit, "500", "0", Some((m.normal, "base", 1))),
            (m.c.tva_due, "40.50", "0", Some((m.normal, "tax", 1))),
            (m.charge, "0", "540.50", None),
        ],
    )
    .await;
}

/// Contre-passe toutes les écritures de la transition de `annee`, puis la confirme de
/// nouveau.
async fn reconfirmer(m: &M, annee: i32) {
    let v = transition(m, annee).await;
    for e in v["posted"]["entries"].as_array().unwrap() {
        let e = e["journalEntryId"].as_i64().unwrap();
        let (_, vue) = get(&m.c, &format!("/api/v1/journal-entries/{e}")).await;
        // Une régularisation part avec la correction de sa pièce.
        if vue["reversedByEntryId"].is_null() {
            let (s, r) = contre_passer_avec(m, e, confirme()).await;
            assert!(s == 201 || s == 409, "{r}");
        }
    }
    transitionner(m, annee).await;
}

/// Deux transitions tardives sur la même pièce, soldée par une perte : la seconde
/// régularisation ne retire pas une base que la première a déjà retirée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chiffres_de_deux_transitions_et_d_une_perte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    solder_ok(&m, id, "bad_debt", "2028-05-10").await;
    transitionner(&m, 2027).await;
    transitionner(&m, 2028).await;
    assert_eq!(
        chiffres_du_ca(&m, 2028, 2).await,
        [Z, dec!(1000), dec!(1000), dec!(-1000)]
    );
}

/// L'autre ordre — reçu → convenu, puis convenu → reçu —, un encaissement, et une
/// autre diminution dans la période.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chiffres_de_deux_transitions_et_d_un_encaissement(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (annee, mode, accord) in [
        (2026, "received", Some("2025-11-01")),
        (2027, "agreed", None),
        (2028, "received", Some("2027-11-01")),
    ] {
        sqlx::query(
            "UPDATE vat_years SET consideration = ?, received_authorized_on = ? \
             WHERE company_id = ? AND year = ?",
        )
        .bind(mode)
        .bind(accord)
        .bind(m.c.seeded.company_id)
        .bind(annee)
        .execute(&pool)
        .await
        .unwrap();
    }
    let id = facture_1081(&m, "2026-11-10").await;
    regle(&m, id, "1081", "2028-05-10").await;
    transitionner(&m, 2027).await;
    transitionner(&m, 2028).await;
    diminution_de_500(&m, d(2028, 5, 12)).await;
    assert_eq!(
        chiffres_du_ca(&m, 2028, 2).await,
        [dec!(1000), dec!(500), dec!(500), dec!(500)]
    );
}

/// Transition contre-passée puis confirmée de nouveau : les chiffres du trimestre du
/// règlement sont ceux d'avant, dans les deux sens.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chiffres_apres_une_reconfirmation(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (naissance, annee, attendus) in [
        ("2026-11-10", 2027, [dec!(1000), Z, Z, dec!(1000)]),
        ("2027-11-10", 2028, [Z, dec!(500), dec!(500), dec!(-500)]),
    ] {
        let id = facture_1081(&m, naissance).await;
        regle(&m, id, "1081", &format!("{annee}-05-10")).await;
        transitionner(&m, annee).await;
        if annee == 2028 {
            diminution_de_500(&m, d(2028, 5, 12)).await;
        }
        assert_eq!(
            chiffres_du_ca(&m, annee, 2).await,
            attendus,
            "{annee}, avant"
        );
        reconfirmer(&m, annee).await;
        assert_eq!(
            chiffres_du_ca(&m, annee, 2).await,
            attendus,
            "{annee}, après"
        );
    }
}

/// Une perte dans une année en taux net : la TVA de la facturation reste déclarée en
/// trop, et le motif en donne le montant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn perte_dans_une_annee_en_taux_net(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    passer_en_tdfn(&pool, m.c.seeded.company_id, 2028).await;
    solder_ok(&m, id, "bad_debt", "2028-04-10").await;
    let v = transition(&m, 2027).await;
    let ignoree = &v["proposal"]["ignored"][0];
    assert_eq!(ignoree["reason"], "written_off_outside_method", "{v}");
    assert_eq!(ignoree["taxDue"], "81.00");
    assert_eq!(ignoree["inputTax"], "0.00");
}

/// Un règlement d'après la première période daté d'une année sans TVA par écriture :
/// sa pièce est écartée avec son motif, les autres sont corrigées.
async fn ecartee_les_autres_passent(m: &M, le: &str) {
    let ecartee = facture_1081(m, "2026-11-10").await;
    let reprise = facture_1081(m, "2026-11-10").await;
    regle(m, ecartee, "1081", le).await;
    regle(m, reprise, "1081", "2027-04-10").await;
    let v = transition(m, 2027).await;
    assert_eq!(v["blockers"], json!([]), "{v}");
    let ignorees = v["proposal"]["ignored"].as_array().unwrap();
    assert_eq!(ignorees.len(), 1, "{v}");
    assert_eq!(ignorees[0]["id"], ecartee);
    assert_eq!(ignorees[0]["reason"], "settled_outside_method");
    let v = transitionner(m, 2027).await;
    for e in v["posted"]["entries"].as_array().unwrap() {
        assert_eq!(e["pieceId"], reprise, "{v}");
    }
}

/// 2026 convenu, 2027 reçu, 2028 en taux net.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglee_dans_une_annee_en_taux_net(pool: MySqlPool) {
    let m = monter(&pool).await;
    passer_en_tdfn(&pool, m.c.seeded.company_id, 2028).await;
    ecartee_les_autres_passent(&m, "2028-04-10").await;
    let attendus = [
        (2026, 4, dec!(162)),
        (2027, 1, dec!(-81)),
        (2027, 2, dec!(81)),
    ];
    let ecarts = ecarts_par_periode(&m, "taxDue", &attendus).await;
    assert!(ecarts.is_empty(), "{ecarts:?}");
}

/// Réglée après la radiation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglee_apres_la_radiation(pool: MySqlPool) {
    let m = monter(&pool).await;
    sqlx::query("UPDATE vat_registrations SET registered_to = '2027-12-31' WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    ecartee_les_autres_passent(&m, "2028-04-10").await;
    let attendus = [
        (2026, 4, dec!(162)),
        (2027, 1, dec!(-81)),
        (2027, 2, dec!(81)),
    ];
    let ecarts = ecarts_par_periode(&m, "taxDue", &attendus).await;
    assert!(ecarts.is_empty(), "{ecarts:?}");
}

/// La date d'une régularisation sans exercice ouvert : l'aperçu la nomme, la
/// confirmation est refusée, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regularisation_dans_un_exercice_clos(pool: MySqlPool) {
    let m = monter(&pool).await;
    exercices_annuels(&m).await;
    let id = facture_1081(&m, "2026-11-10").await;
    regle(&m, id, "1081", "2028-04-10").await;
    statut_de_l_exercice(&m, 2028, "Closed").await;
    let v = transition(&m, 2027).await;
    assert_eq!(
        v["blockers"],
        json!(["regularization_fiscal_year_unavailable"]),
        "{v}"
    );
    assert_eq!(v["missingFiscalYearDates"], json!(["2028-04-10"]));
    let avant = empreinte_des_livres(&m).await;
    let (s, r) = tenter_la_transition(&m, 2027).await;
    assert!(s >= 400, "{r}");
    assert_eq!(empreinte_des_livres(&m).await, avant);
}

/// L'ordre des années ne retient pas deux transitions qu'aucune pièce ne relie : la
/// facture de 2026, soldée en 2027, n'est plus ouverte en 2028. 2028 se confirme
/// d'abord, 2027 ensuite ; les périodes sont celles de l'ordre des années.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annees_sans_piece_commune_dans_n_importe_quel_ordre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    regle(&m, id, "1081", "2027-04-10").await;
    facture_1081(&m, "2027-11-10").await;
    let v = transition(&m, 2028).await;
    assert_eq!(v["blockers"], json!([]), "{v}");
    assert_eq!(v["pendingYears"], json!([2027]));
    transitionner(&m, 2028).await;
    transitionner(&m, 2027).await;
    assert_eq!(
        par_periode(&m).await,
        attendu(&[
            ((2026, 4), dec!(81)),
            ((2027, 1), dec!(-81)),
            ((2027, 2), dec!(81)),
            ((2028, 1), dec!(81)),
        ])
    );
}

/// Une année antérieure dont la précédente n'est pas réglée, ou dont le mode n'a pas
/// changé, ne retient pas la suivante et ne s'annonce pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annee_anterieure_sans_transition(pool: MySqlPool) {
    let m = monter(&pool).await;
    facture_1081(&m, "2027-11-10").await;
    let cid = m.c.seeded.company_id;
    for sql in [
        "UPDATE vat_years SET consideration = 'received', received_authorized_on = '2025-11-01' \
         WHERE company_id = ? AND year = 2026",
        "DELETE FROM vat_years WHERE company_id = ? AND year = 2026",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(cid)
            .execute(&pool)
            .await
            .unwrap();
        let v = transition(&m, 2028).await;
        assert_eq!(v["blockers"], json!([]), "{sql} : {v}");
        assert_eq!(v["pendingYears"], json!([]), "{sql}");
    }
    transitionner(&m, 2028).await;
}

/// Un règlement du T1 annulé **après** la confirmation : la transition ne corrige pas
/// la part rouverte. La réponse dit de la contre-passer et de la confirmer de
/// nouveau ; ce geste rend les périodes justes. Un règlement passé sous la
/// transition n'avertit de rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglement_de_la_premiere_periode_annule_apres_la_confirmation(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (naissance, annee, solde_differe) in [
        ("2026-11-10", 2027, dec!(-81)),
        // Au convenu, plus rien au différé : seul reste celui de la première facture,
        // que la transition de 2028 impose.
        ("2027-11-10", 2028, Z),
    ] {
        let id = facture_1081(&m, naissance).await;
        let un = regle(&m, id, "540.50", &format!("{annee}-02-10")).await;
        transitionner(&m, annee).await;
        let (s, r) = annuler_reglement(&m, id, &un["journalEntryId"]).await;
        assert_eq!(s, 200, "{r}");
        assert_eq!(avertis(&r), [A_CONFIRMER_DE_NOUVEAU], "{r}");
        assert_eq!(r["warnings"][0]["details"], json!({ "year": annee }));
        let v = transition(&m, annee).await;
        let ecritures: Vec<i64> = v["posted"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["journalEntryId"].as_i64().unwrap())
            .collect();
        for e in ecritures {
            let (s, r) = contre_passer_avec(&m, e, confirme()).await;
            assert_eq!(s, 201, "{r}");
        }
        transitionner(&m, annee).await;
        assert_eq!(solde(&m, m.dif).await, solde_differe, "{annee}");
        // Passé sous la transition : rien à reprendre.
        let deux = regle(&m, id, "540.50", &format!("{annee}-02-11")).await;
        let (s, r) = annuler_reglement(&m, id, &deux["journalEntryId"]).await;
        assert_eq!(s, 200, "{r}");
        assert_eq!(avertis(&r), [""; 0], "{r}");
    }
    assert_eq!(
        par_periode(&m).await,
        attendu(&[
            ((2026, 4), dec!(81)),
            ((2027, 1), dec!(-81)),
            ((2028, 1), dec!(162)),
        ])
    );
}

/// Un règlement daté du T1, saisi **après** une confirmation tardive, montants qui
/// s'arrondissent. Facture de 1 081.00 dont 81.00 de TVA, réglée de 500.00 en mai avant
/// la confirmation. À la main :
/// - mai : 81 × 500 / 1 081 = 37.465…, soit 37.47 ; restent 43.53 sur 581.00 ;
/// - février, saisi ensuite : 43.53 × 333.33 / 581 = 24.973…, soit 24.97 ; restent 18.56 ;
/// - août, le solde de 247.67 : 18.56.
///
/// Du convenu au reçu, le T1 porte −81.00 + 24.97 = −56.03. Du reçu au convenu, la
/// correction de 81.00 est au T1 et aucun règlement ne déclare rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglement_de_la_premiere_periode_saisi_apres_la_confirmation(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (naissance, annee) in [("2026-11-10", 2027), ("2027-11-10", 2028)] {
        let id = facture_1081(&m, naissance).await;
        regle(&m, id, "500", &format!("{annee}-05-10")).await;
        transitionner(&m, annee).await;
        regle(&m, id, "333.33", &format!("{annee}-02-10")).await;
        regle(&m, id, "247.67", &format!("{annee}-08-10")).await;
        assert_eq!(solde(&m, m.dif).await, Z, "{annee}");
    }
    assert_eq!(
        par_periode(&m).await,
        attendu(&[
            ((2026, 4), dec!(81)),
            ((2027, 1), dec!(-56.03)),
            ((2027, 2), dec!(37.47)),
            ((2027, 3), dec!(18.56)),
            ((2028, 1), dec!(81)),
        ])
    );
}

/// Le même avis pour un paiement fournisseur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn paiement_de_la_premiere_periode_annule_apres_la_confirmation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_fournisseur(&m, "2026-11-10").await;
    payer(&m, id, "2027-02-10").await;
    // Une autre pièce : la transition a de quoi s'écrire.
    facture_1081(&m, "2026-11-10").await;
    let e = ecriture_de(&transitionner(&m, 2027).await);
    let (s, r) = annuler_paiement(&m, id).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(avertis(&r), [A_CONFIRMER_DE_NOUVEAU], "{r}");
    contre_passer(&m, e).await;
    transitionner(&m, 2027).await;
    assert_eq!(
        par_periode_de(&m, "inputTax").await,
        attendu(&[((2026, 4), dec!(81)), ((2027, 1), dec!(-81))])
    );
}

/// Un règlement groupé daté d'**avant** un règlement partiel saisi avant lui : la
/// pièce n'est pas perdue en silence, elle est corrigée et chaque période est juste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglement_groupe_date_d_avant_un_partiel(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (b, _) = banque(&m, "1020", IBAN).await;
    let (f, g) = (
        facture_1081(&m, "2027-12-20").await,
        facture_540(&m, "2027-12-20").await,
    );
    sqlx::query("UPDATE invoices SET due_date = '2028-04-15'")
        .execute(&pool)
        .await
        .unwrap();
    regle(&m, f, "540.50", "2028-05-10").await;
    let t = transaction_bancaire(&m, b, dec!(1081.00), "2028-04-20").await;
    accepter(
        &m,
        b,
        json!({ "type": "invoice_group", "invoiceIds": [f, g], "bankTransactionId": t }),
    )
    .await;
    let v = transitionner(&m, 2028).await;
    // Deux corrections, trois régularisations.
    assert_eq!(v["posted"]["entries"].as_array().unwrap().len(), 5, "{v}");
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(121.50))]));
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// La sauvegarde restaurée ne remplace pas le journal d'audit : une transition d'avant
/// peut y nommer des identifiants repris depuis par d'autres écritures. Simulé par une
/// trace qui nomme l'écriture de vente : sous un autre numéro, ou au format sans
/// numéro ni date, elle ne compte pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trace_d_une_transition_qui_ne_concorde_pas(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    let vente: i64 = sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let nommee = json!({ "journalEntryId": vente, "pieceKind": "invoice", "pieceId": id });
    let mut autre = nommee.clone();
    autre["entryNumber"] = json!(9999);
    autre["entryDate"] = json!("2027-01-01");
    for entree in [autre, nommee] {
        sqlx::query(
            "INSERT INTO audit_log (user_id, action, entity_type, entity_id, details_json, \
             actor_label, company_id) \
             SELECT user_id, 'vat_transition.posted', 'vat_year', 2027, ?, actor_label, company_id \
             FROM audit_log WHERE company_id = ? ORDER BY id LIMIT 1",
        )
        .bind(
            json!({ "year": 2027, "direction": "agreed_to_received", "entries": [entree] })
                .to_string(),
        )
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(transition(&m, 2027).await["posted"], Value::Null);
    }
    transitionner(&m, 2027).await;
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2026, 4), dec!(81)), ((2027, 1), dec!(-81))])
    );
}

/// Une transition confirmée par une version de développement d'avant la 0.32.0 (audit
/// sans numéro ni date) reste active.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn transition_au_format_d_audit_sans_numero_ni_date(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    let v = transitionner(&m, 2027).await;
    let n = sqlx::query(
        "UPDATE audit_log SET details_json = \
         JSON_REMOVE(details_json, '$.entries[0].entryNumber', '$.entries[0].entryDate') \
         WHERE action = 'vat_transition.posted'",
    )
    .execute(&pool)
    .await
    .unwrap()
    .rows_affected();
    assert_eq!(n, 1);
    assert_eq!(transition(&m, 2027).await["posted"], v["posted"]);
    let e = ecriture_de(&v);
    let sa_facture = [("invoice".to_string(), id)];
    assert_eq!(justificatifs(&m, e).await, sa_facture);
    contre_passer(&m, e).await;
    assert_eq!(transition(&m, 2027).await["posted"], Value::Null);
    assert_eq!(justificatifs(&m, e).await, sa_facture);
    // Sa contre-passation, du 1er janvier aussi : nommée par une telle trace, elle n'en a pas.
    let (inverse, jour): (i64, chrono::NaiveDate) =
        sqlx::query_as("SELECT id, entry_date FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(e)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(jour.to_string(), "2027-01-01");
    trace_ancienne(&m, &pool, inverse, id).await;
    assert_eq!(justificatifs(&m, inverse).await, []);
}

/// Deux taux et un code sans impôt, montants impairs, trois encaissements : chaque
/// période vaut celle d'une transition confirmée à temps, l'année revient à zéro et
/// le différé aussi, au centime.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn plusieurs_taux_et_montants_impairs(pool: MySqlPool) {
    let m = monter(&pool).await;
    let reduit = code_reduit(&m).await;
    for (naissance, annee) in [("2026-11-10", 2027), ("2027-11-10", 2028)] {
        // 333,33 + 27,00 ; 200 + 5,20 ; 500 : 1 065,53.
        let id = facture(&m, naissance, lignes_mixtes(&m, reduit)).await;
        for (montant, jour) in [
            ("355.17", "05-10"),
            ("355.19", "08-10"),
            ("355.17", "11-10"),
        ] {
            regle(&m, id, montant, &format!("{annee}-{jour}")).await;
        }
        transitionner(&m, annee).await;
        assert_eq!(solde(&m, m.dif).await, Z, "{annee}");
        let r = restes(&m, PieceRef::Invoice(id)).await;
        assert!(r.est_nul(), "{r:?}");
    }
    let lus = par_periode(&m).await;
    let de = |y: i32, p: u32| lus.iter().find(|x| x.0 == (y, p)).unwrap().1;
    assert_eq!(de(2026, 4), dec!(32.20));
    assert_eq!((de(2027, 1), de(2028, 1)), (dec!(-32.20), dec!(32.20)));
    // Convenu → reçu : le tiers de 32,20 à chaque encaissement, à deux centimes près.
    for p in 2..=4 {
        assert!((de(2027, p) - dec!(10.73)).abs() <= dec!(0.02), "{lus:?}");
        assert_eq!(de(2028, p), Z, "{lus:?}");
    }
    assert_eq!(de(2027, 2) + de(2027, 3) + de(2027, 4), dec!(32.20));
}

/// Acquisition déductible à 40 %, payée au T2 : impôt dû et impôt préalable
/// se déplacent chacun de son côté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn acquisition_payee_au_deuxieme_trimestre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = acquisition_partielle(&m, "2026-11-10", 40).await;
    payer(&m, id, "2027-05-10").await;
    transitionner(&m, 2027).await;
    let deplace = |t: Decimal| attendu(&[((2026, 4), t), ((2027, 1), -t), ((2027, 2), t)]);
    assert_eq!(par_periode(&m).await, deplace(dec!(81)));
    assert_eq!(par_periode_de(&m, "inputTax").await, deplace(dec!(32.40)));
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.dif_achat).await, Z);
}

/// Les bornes de la première période : réglée son dernier jour, rien à passer ; le
/// lendemain, −81 à la première période et +81 à la seconde.
async fn bornes(pool: MySqlPool, periodicite: &str, dernier: &str, lendemain: &str) {
    let m = monter(&pool).await;
    sqlx::query("UPDATE vat_years SET periodicity = ? WHERE company_id = ? AND year = 2027")
        .bind(periodicite)
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let dedans = facture_1081(&m, "2026-11-10").await;
    regle(&m, dedans, "1081", dernier).await;
    let dehors = facture_1081(&m, "2026-11-10").await;
    regle(&m, dehors, "1081", lendemain).await;
    let v = transitionner(&m, 2027).await;
    for e in v["posted"]["entries"].as_array().unwrap() {
        assert_eq!(e["pieceId"], dehors, "{v}");
    }
    let attendus = [(2027, 1, dec!(-81)), (2027, 2, dec!(81))];
    let ecarts = ecarts_par_periode(&m, "taxDue", &attendus).await;
    assert!(ecarts.is_empty(), "{ecarts:?}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bornes_d_une_annee_mensuelle(pool: MySqlPool) {
    bornes(pool, "monthly", "2027-01-31", "2027-02-01").await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bornes_d_une_annee_trimestrielle(pool: MySqlPool) {
    bornes(pool, "quarterly", "2027-03-31", "2027-04-01").await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bornes_d_une_annee_semestrielle(pool: MySqlPool) {
    bornes(pool, "half_yearly", "2027-06-30", "2027-07-01").await;
}

/// Réglée le 31.12 ou le 1.1 : dans les deux cas, rien à passer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reglee_a_la_charniere_des_annees(pool: MySqlPool) {
    let m = monter(&pool).await;
    for le in ["2026-12-31", "2027-01-01"] {
        let id = facture_1081(&m, "2026-11-10").await;
        regle(&m, id, "1081", le).await;
    }
    assert_eq!(transition(&m, 2027).await["proposal"]["pieces"], json!([]));
    assert_eq!(par_periode(&m).await, attendu(&[((2026, 4), dec!(162))]));
}

/// Reçu → convenu, règlements partiels de part et d'autre de la fin du T1 : 81 au T1
/// (40,50 encaissés, 40,50 corrigés), rien au T2.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_partiels_de_part_et_d_autre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2027-11-10").await;
    regle(&m, id, "540.50", "2028-02-10").await;
    regle(&m, id, "540.50", "2028-05-10").await;
    transitionner(&m, 2028).await;
    assert_eq!(par_periode(&m).await, attendu(&[((2028, 1), dec!(81))]));
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// Une trace au format sans numéro ni date (versions de développement d'avant la
/// 0.32.0) qui nomme `ecriture`.
async fn trace_ancienne(m: &M, pool: &MySqlPool, ecriture: i64, piece: i64) {
    let entree = json!({ "journalEntryId": ecriture, "pieceKind": "invoice", "pieceId": piece });
    sqlx::query(
        "INSERT INTO audit_log (user_id, action, entity_type, entity_id, details_json, \
         actor_label, company_id) \
         SELECT user_id, 'vat_transition.posted', 'vat_year', 2027, ?, actor_label, company_id \
         FROM audit_log WHERE company_id = ? ORDER BY id LIMIT 1",
    )
    .bind(
        json!({ "year": 2027, "direction": "agreed_to_received", "entries": [entree] }).to_string(),
    )
    .bind(m.c.seeded.company_id)
    .execute(pool)
    .await
    .unwrap();
}

/// Au format sans numéro ni date, une écriture du 1er janvier ne suffit pas : ni une
/// contre-passation, ni une écriture sans ligne au différé ne passe pour une correction.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ecriture_du_1er_janvier_qui_n_est_pas_une_correction(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    let e = ecriture_de(&transitionner(&m, 2027).await);
    contre_passer(&m, e).await;
    let inverse: i64 =
        sqlx::query_scalar("SELECT id FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(e)
            .fetch_one(&pool)
            .await
            .unwrap();
    trace_ancienne(&m, &pool, inverse, id).await;
    assert_eq!(
        transition(&m, 2027).await["posted"],
        Value::Null,
        "contre-passation"
    );
    let vente: i64 = sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE journal_entries SET entry_date = '2027-01-01', journal = 'OD' WHERE id = ?",
    )
    .bind(vente)
    .execute(&pool)
    .await
    .unwrap();
    trace_ancienne(&m, &pool, vente, id).await;
    assert_eq!(
        transition(&m, 2027).await["posted"],
        Value::Null,
        "sans différé"
    );
}

/// Deux traces nomment la même régularisation (transition confirmée de nouveau sur une
/// installation restaurée) : l'annulation du règlement la contre-passe une fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regularisation_nommee_par_deux_traces(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    let un = regle(&m, id, "1081", "2027-04-10").await;
    transitionner(&m, 2027).await;
    let n = sqlx::query(
        "INSERT INTO audit_log (user_id, action, entity_type, entity_id, details_json, \
         actor_label, company_id) \
         SELECT user_id, action, entity_type, entity_id, details_json, actor_label, company_id \
         FROM audit_log WHERE action = 'vat_transition.posted'",
    )
    .execute(&pool)
    .await
    .unwrap()
    .rows_affected();
    assert_eq!(n, 1);
    let (s, r) = annuler_reglement(&m, id, &un["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(
        par_periode(&m).await,
        attendu(&[((2026, 4), dec!(81)), ((2027, 1), dec!(-81))])
    );
}

/// Un règlement d'une année en taux net écarte sa pièce de la transition ; annulé
/// après la confirmation, il la rend corrigible et l'avertit. Contre-passer puis
/// confirmer de nouveau la corrige.
async fn annule_en_taux_net(m: &M, id: i64, ecriture: &Value) {
    let autre = facture_1081(m, "2026-11-10").await;
    let v = transitionner(m, 2027).await;
    let e = ecriture_de(&v);
    assert_eq!(v["posted"]["entries"][0]["pieceId"], autre, "{v}");
    let (s, r) = annuler_reglement(m, id, ecriture).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(avertis(&r), [A_CONFIRMER_DE_NOUVEAU], "{r}");
    assert_eq!(r["warnings"][0]["details"], json!({ "year": 2027 }));
    contre_passer(m, e).await;
    let v = transitionner(m, 2027).await;
    assert_eq!(v["posted"]["entries"].as_array().unwrap().len(), 2, "{v}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_vers_recu_paiement_en_taux_net_annule(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    let un = regle(&m, id, "1081", "2028-04-10").await;
    passer_en_tdfn(&pool, m.c.seeded.company_id, 2028).await;
    annule_en_taux_net(&m, id, &un["journalEntryId"]).await;
    let ecarts = ecarts_par_periode(&m, "taxDue", &[(2027, 1, dec!(-162))]).await;
    assert!(ecarts.is_empty(), "{ecarts:?}");
}

/// Payée en deux fois en année en taux net : l'autre paiement écarte encore la pièce, et
/// l'annulation du premier n'avertit pas ; celle du second, si.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_paiements_en_taux_net_annules(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-11-10").await;
    let un = regle(&m, id, "540.50", "2028-04-10").await;
    let deux = regle(&m, id, "540.50", "2028-05-10").await;
    passer_en_tdfn(&pool, m.c.seeded.company_id, 2028).await;
    facture_1081(&m, "2026-11-10").await;
    transitionner(&m, 2027).await;
    let (s, r) = annuler_reglement(&m, id, &un["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    assert!(avertis(&r).is_empty(), "{r}");
    let (s, r) = annuler_reglement(&m, id, &deux["journalEntryId"]).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(avertis(&r), [A_CONFIRMER_DE_NOUVEAU], "{r}");
}

/// 2026 reçu, 2027 convenu, 2028 en taux net : sans l'avis, 81.00 ne seraient dans
/// aucun décompte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_vers_convenu_paiement_en_taux_net_annule(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    for sql in [
        "UPDATE vat_years SET consideration = 'received', received_authorized_on = '2025-11-01' \
         WHERE company_id = ? AND year = 2026",
        "UPDATE vat_years SET consideration = 'agreed', received_authorized_on = NULL \
         WHERE company_id = ? AND year = 2027",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(cid)
            .execute(&pool)
            .await
            .unwrap();
    }
    let id = facture_1081(&m, "2026-11-10").await;
    let un = regle(&m, id, "1081", "2028-04-10").await;
    passer_en_tdfn(&pool, cid, 2028).await;
    let v = transition(&m, 2027).await;
    assert_eq!(
        v["proposal"]["ignored"][0]["reason"], "settled_outside_method_undeclared",
        "{v}"
    );
    assert_eq!(v["proposal"]["ignored"][0]["taxDue"], "81.00");
    annule_en_taux_net(&m, id, &un["journalEntryId"]).await;
    let ecarts = ecarts_par_periode(&m, "taxDue", &[(2026, 4, Z), (2027, 1, dec!(162))]).await;
    assert!(ecarts.is_empty(), "{ecarts:?}");
}

// ---------------------------------------------------------------------------
// Les justificatifs d'une écriture de transition
// ---------------------------------------------------------------------------

/// Pose le document complété de la facture fournisseur `id`.
async fn document_fournisseur(m: &M, id: i64) {
    sqlx::query(
        "INSERT INTO imported_supplier_invoices (company_id, status, supplier_invoice_id, \
             file_hash, storage_path, original_filename, mime_type, byte_size) \
         VALUES (?, 'completed', ?, ?, ?, 'achat.pdf', 'application/pdf', 1)",
    )
    .bind(m.c.seeded.company_id)
    .bind(id)
    .bind(format!("{id:064}"))
    .bind(format!("inbox/{id}.pdf"))
    .execute(&m.c.pool)
    .await
    .unwrap();
}

/// Concordance de l'union des justificatifs et d'`ecritures_de_transition`, sur
/// de vraies transitions des deux sens et des deux genres de pièce, toutes
/// lisibles (facture validée, document complété) : mêmes couples (écriture,
/// pièce). Contre-passée, l'écriture nommée garde sa pièce,
/// comme chez le dépôt ; sa contre-passation, qu'il ne nomme pas, n'en a pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn justificatifs_concordent_avec_les_ecritures_de_transition(pool: MySqlPool) {
    use kesh_db::repositories::vat_mode_transitions::ecritures_de_transition;
    use kesh_report::documents::{EntryDocumentKind, documents_of_entry, entries_with_documents};
    use std::collections::BTreeSet;

    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    // Convenu → reçu, puis reçu → convenu.
    facture_1081(&m, "2026-03-10").await;
    document_fournisseur(&m, facture_fournisseur(&m, "2026-05-10").await).await;
    // Confirmée en retard : un règlement d'après la première période a sa régularisation.
    let reglee = facture_1081(&m, "2026-03-11").await;
    let reglement = regle(&m, reglee, "1081", "2027-04-10").await;
    transitionner(&m, 2027).await;
    let regularisation = regularisation_de(&m, &reglement["journalEntryId"]).await;
    facture_1081(&m, "2027-03-10").await;
    document_fournisseur(&m, facture_fournisseur(&m, "2027-05-10").await).await;
    let vers_convenu = transitionner(&m, 2028).await;

    async fn comparer(pool: &MySqlPool, cid: i64) -> BTreeSet<(i64, &'static str, i64)> {
        let mut conn = pool.acquire().await.unwrap();
        let depot: BTreeSet<_> = ecritures_de_transition(&mut conn, cid)
            .await
            .unwrap()
            .into_iter()
            .map(|(e, p)| match p {
                PieceRef::Invoice(id) => (e, "invoice", id),
                PieceRef::SupplierInvoice(id) => (e, "supplierInvoice", id),
            })
            .collect();
        drop(conn);
        let toutes: Vec<i64> = sqlx::query_scalar(
            "SELECT id FROM journal_entries WHERE company_id = ? \
             AND (description LIKE '%106 OTVA%' OR id IN \
                  (SELECT reverses_entry_id FROM journal_entries) \
                  OR reverses_entry_id IS NOT NULL OR entry_date IN ('2027-01-01', '2028-01-01'))",
        )
        .bind(cid)
        .fetch_all(pool)
        .await
        .unwrap();
        let mut union = BTreeSet::new();
        for e in toutes {
            for d in documents_of_entry(pool, cid, e).await.unwrap() {
                let genre = match d.kind {
                    EntryDocumentKind::Invoice => "invoice",
                    EntryDocumentKind::SupplierDocument => "supplierInvoice",
                    autre => panic!("genre inattendu : {autre:?}"),
                };
                union.insert((e, genre, d.id));
            }
        }
        assert_eq!(union, depot);
        let jour = |a, m, j| chrono::NaiveDate::from_ymd_opt(a, m, j).unwrap();
        let marquees = entries_with_documents(pool, cid, jour(2027, 1, 1), jour(2028, 12, 31))
            .await
            .unwrap();
        assert!(depot.iter().all(|(e, ..)| marquees.contains(e)));
        depot
    }

    let avant = comparer(&pool, cid).await;
    assert!(
        avant.contains(&(regularisation, "invoice", reglee)),
        "{avant:?}"
    );
    assert!(
        avant.iter().filter(|c| c.1 == "invoice").count() >= 2,
        "{avant:?}"
    );
    assert!(
        avant.iter().filter(|c| c.1 == "supplierInvoice").count() >= 2,
        "{avant:?}"
    );
    contre_passer_la_transition(&m, &vers_convenu).await;
    assert_eq!(comparer(&pool, cid).await, avant);

    // Les mêmes transitions au format des versions de développement, sans numéro ni date : les mêmes couples.
    let traces: Vec<(i64, Value)> = sqlx::query_as(
        "SELECT id, details_json FROM audit_log \
         WHERE company_id = ? AND action = 'vat_transition.posted'",
    )
    .bind(cid)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(traces.len(), 2);
    for (id, mut details) in traces {
        for e in details["entries"].as_array_mut().unwrap() {
            let e = e.as_object_mut().unwrap();
            // Ce format n'avait aucune régularisation.
            if e.contains_key("regularizes") {
                continue;
            }
            assert!(e.remove("entryNumber").is_some() && e.remove("entryDate").is_some());
        }
        sqlx::query("UPDATE audit_log SET details_json = ? WHERE id = ?")
            .bind(details)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
    }
    assert_eq!(comparer(&pool, cid).await, avant);
}

/// Les justificatifs de l'écriture, par l'API : `(kind, id)`.
async fn justificatifs(m: &M, ecriture: i64) -> Vec<(String, i64)> {
    let (s, r) = get(
        &m.c,
        &format!("/api/v1/journal-entries/{ecriture}/documents"),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    r.as_array()
        .unwrap_or_else(|| panic!("liste attendue : {r}"))
        .iter()
        .map(|d| {
            let kind = d["kind"].as_str().unwrap().to_string();
            (kind, d["id"].as_i64().unwrap())
        })
        .collect()
}

/// Pose un PDF figé sur la facture `id`.
async fn figer(m: &M, id: i64) {
    sqlx::query(
        "UPDATE invoices SET pdf_storage_path = ?, pdf_sha256 = ?, pdf_frozen_at = NOW(3), \
             pdf_language = 'FR' WHERE id = ?",
    )
    .bind(format!("invoices/f-{id}.pdf"))
    .bind(format!("{id:064}"))
    .bind(id)
    .execute(&m.c.pool)
    .await
    .unwrap();
}

/// Pièce revenue en brouillon après la contre-passation de sa transition : la
/// facture client n'est plus montrée ; le document de la facture fournisseur
/// l'est encore. Le brouillon supprimé, il ne reste rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn justificatifs_de_transition_piece_en_brouillon_puis_supprimee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_1081(&m, "2026-03-10").await;
    let fid = facture_fournisseur(&m, "2026-05-10").await;
    document_fournisseur(&m, fid).await;
    let passee = transitionner(&m, 2027).await;
    let client = ecriture_de_la_piece(&passee, "invoice", id);
    let fournisseur = ecriture_de_la_piece(&passee, "supplierInvoice", fid);
    let du_fournisseur = vec![("supplierDocument".to_string(), fid)];
    contre_passer_la_transition(&m, &passee).await;
    assert_eq!(
        justificatifs(&m, client).await,
        [("invoice".to_string(), id)]
    );
    assert_eq!(justificatifs(&m, fournisseur).await, du_fournisseur);

    let (s, r) = devalider(&m, id).await;
    assert_eq!(s, 200, "{r}");
    let (s, r) = brouillon_fournisseur(&m, fid).await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(justificatifs(&m, client).await, []);
    assert_eq!(justificatifs(&m, fournisseur).await, du_fournisseur);

    for chemin in [
        format!("/api/v1/invoices/{id}"),
        format!("/api/v1/supplier-invoices/{fid}"),
    ] {
        let (s, r) = envoyer(&m.c, reqwest::Method::DELETE, &chemin, json!({})).await;
        assert!((200..300).contains(&s), "{chemin} : {s} {r}");
    }
    assert_eq!(justificatifs(&m, client).await, []);
    assert_eq!(justificatifs(&m, fournisseur).await, []);
}

/// Avoir émis sous une transition vivante : l'écriture de transition montre
/// encore la facture annulée dont le PDF est figé, plus celle qui n'en a pas ;
/// jamais l'avoir, qui est le justificatif de sa propre écriture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn justificatifs_de_transition_apres_un_avoir(pool: MySqlPool) {
    let m = monter(&pool).await;
    let figee = facture_1081(&m, "2026-03-10").await;
    let sans_pdf = facture_1081(&m, "2026-03-11").await;
    figer(&m, figee).await;
    let passee = transitionner(&m, 2027).await;
    for (id, reste) in [(figee, true), (sans_pdf, false)] {
        let e = ecriture_de_la_piece(&passee, "invoice", id);
        let facture = vec![("invoice".to_string(), id)];
        assert_eq!(justificatifs(&m, e).await, facture);
        let (s, r) = avoir(&m, id, "2027-02-10").await;
        assert_eq!(s, 201, "{r}");
        let statut: String = sqlx::query_scalar("SELECT status FROM invoices WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(statut, "cancelled");
        let attendus = if reste { facture } else { Vec::new() };
        assert_eq!(justificatifs(&m, e).await, attendus);
        let de_l_avoir = justificatifs(&m, r["journalEntryId"].as_i64().unwrap()).await;
        assert_eq!(
            de_l_avoir,
            [("creditNote".to_string(), r["id"].as_i64().unwrap())]
        );
    }
}

// ---------------------------------------------------------------------------
// Les loyers (Epics 80 et 116, #223) : un vrai bail soumis à la TVA, ses factures
// préparées et validées par les routes des loyers
// ---------------------------------------------------------------------------

/// Un bail mensuel de 1 500 francs, soumis à la TVA au taux normal, dès janvier 2026.
async fn bail_soumis(m: &M) -> (loyers::M, i64) {
    let l = loyers::monter_sur(&m.c.pool, m.c.clone()).await;
    let mut champs = loyers::champs(&l, d(2026, 1, 1));
    champs.vat_code_id = Some(m.normal);
    let bail = loyers::bail(&l, "Local", champs).await;
    (l, bail)
}

/// Le loyer du `mois` (`AAAA-MM`), préparé puis validé par le lot. Toujours :
/// base 1 500, TVA 1 500 × 8,1 % = 121,50, total 1 621,50.
async fn loyer_du_mois(m: &M, (l, bail): &(loyers::M, i64), mois: &str) -> i64 {
    let id = loyers::facture_preparee(l, mois, *bail).await;
    let v = version(m, id).await;
    let (s, b) = post(
        &m.c,
        "/api/v1/leases/invoices/validate",
        json!({ "invoices": [{ "invoiceId": id, "version": v }] }),
    )
    .await;
    assert_eq!((s, &b["failed"]), (200, &json!([])), "{b}");
    id
}

/// `(chiffre d'affaires imposable, impôt dû)` au formulaire d'un trimestre : le chiffre 299
/// est le 200 moins les déductions, dont les diminutions (235).
async fn declare(m: &M, annee: i32, trimestre: u32) -> (Decimal, Decimal) {
    let (s, f) = get(
        &m.c,
        &format!("/api/v1/vat-periods/{annee}/{trimestre}/form"),
    )
    .await;
    assert_eq!(s, 200, "{annee}/{trimestre} : {f}");
    let imposable = f["figures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["box"] == 299)
        .map(|x| dec_de(&x["amount"]))
        .unwrap_or_else(|| panic!("chiffre 299 absent : {f}"));
    (imposable, dec_de(&f["totals"]["taxDue"]))
}

/// Le chiffre d'affaires imposable et l'impôt dû, sur les douze trimestres de 2026 à 2028.
async fn declare_en_tout(m: &M) -> (Decimal, Decimal) {
    let mut t = (Z, Z);
    for (annee, trimestre) in TOUTES {
        let (imposable, impot) = declare(m, annee, trimestre).await;
        t = (t.0 + imposable, t.1 + impot);
    }
    t
}

/// La correction proposée pour la seule pièce ouverte, le loyer `id` :
/// `(impôt, base)`, valeurs absolues.
fn repris(v: &Value, id: i64) -> (Decimal, Decimal) {
    let pieces = v["proposal"]["pieces"].as_array().unwrap();
    assert_eq!(pieces.len(), 1, "{v}");
    assert_eq!(pieces[0]["id"], id, "{v}");
    let differee = pieces[0]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["vat"]["role"] == "tax_deferred")
        .unwrap_or_else(|| panic!("{v}"));
    (
        dec_de(&differee["debit"]) + dec_de(&differee["credit"]),
        dec_de(&differee["vat"]["baseAmount"]).abs(),
    )
}

/// Un loyer encore ouvert au passage **convenu → reçu**.
///
/// À la main. Loyer de décembre 2026 : base 1 500, TVA 121,50, total 1 621,50, déclaré en
/// entier au T4 2026. Encaissé en décembre : 540,50, soit un tiers. Reste 1 081, dont TVA
/// 121,50 × 2/3 = 81,00 sur une base de 1 500 × 2/3 = 1 000,00.
/// Transition au 1.1.2027 : ces 81,00 et 1 000,00 sortent au T1 2027 (chiffre 235). Reste encaissé en
/// avril : ils reviennent au T2 2027. En tout, 1 500 et 121,50, une seule fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_ouvert_convenu_vers_recu_declare_une_seule_fois(pool: MySqlPool) {
    let m = monter(&pool).await;
    let bail = bail_soumis(&m).await;
    let id = loyer_du_mois(&m, &bail, "2026-12").await;
    regle(&m, id, "540.50", "2026-12-20").await;
    assert_eq!(declare(&m, 2026, 4).await, (dec!(1500), dec!(121.50)));

    let v = transition(&m, 2027).await;
    assert_eq!(v["proposal"]["totals"]["taxDue"], "-81.00", "{v}");
    assert_eq!(repris(&v, id), (dec!(81.00), dec!(1000.00)));
    transitionner(&m, 2027).await;
    assert_eq!(
        impose(&restes(&m, PieceRef::Invoice(id)).await, m.normal),
        (dec!(81.00), dec!(1000.00))
    );
    // 121,50 dus à la facture, 81,00 mis en attente : reste 40,50, la part encaissée.
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-40.50));
    assert_eq!(solde(&m, m.dif).await, dec!(-81.00));

    regle(&m, id, "1081.00", "2027-04-10").await;
    assert!(restes(&m, PieceRef::Invoice(id)).await.est_nul());
    assert_eq!(declare(&m, 2026, 4).await, (dec!(1500), dec!(121.50)));
    assert_eq!(declare(&m, 2027, 1).await, (dec!(-1000), dec!(-81)));
    assert_eq!(chiffre_235(&m, 2027).await, dec!(1000));
    assert_eq!(declare(&m, 2027, 2).await, (dec!(1000), dec!(81)));
    assert_eq!(declare_en_tout(&m).await, (dec!(1500), dec!(121.50)));
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-121.50));
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.c.seeded.accounts["1100"]).await, Z);
}

/// Un loyer encore ouvert au passage **reçu → convenu**.
///
/// À la main. Loyer de décembre 2027 : base 1 500, TVA 121,50, total 1 621,50, rien de
/// déclaré à la facture. Encaissé en décembre : 540,50, un tiers, soit 500,00 et 40,50 au
/// T4 2027. Transition au 1.1.2028 : le reste, 1 000,00 et 81,00, est dû au T1 2028.
/// Encaissé en avril 2028 : deux lignes, la caisse et la créance, et rien au T2 2028.
/// En tout, 1 500 et 121,50, une seule fois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_ouvert_recu_vers_convenu_declare_une_seule_fois(pool: MySqlPool) {
    let m = monter(&pool).await;
    let bail = bail_soumis(&m).await;
    let id = loyer_du_mois(&m, &bail, "2027-12").await;
    assert_eq!(declare(&m, 2027, 4).await, (Z, Z));
    regle(&m, id, "540.50", "2027-12-20").await;
    assert_eq!(declare(&m, 2027, 4).await, (dec!(500), dec!(40.50)));

    let v = transition(&m, 2028).await;
    assert_eq!(v["proposal"]["totals"]["taxDue"], "81.00", "{v}");
    assert_eq!(repris(&v, id), (dec!(81.00), dec!(1000.00)));
    transitionner(&m, 2028).await;
    assert!(restes(&m, PieceRef::Invoice(id)).await.est_nul());
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-121.50));
    assert_eq!(solde(&m, m.dif).await, Z);

    let r = regle(&m, id, "1081.00", "2028-04-10").await;
    assert_eq!(
        lignes(&m, r["journalEntryId"].as_i64().unwrap()).await,
        [
            (m.c.seeded.accounts["1000"], dec!(1081.00), Z, None),
            (m.c.seeded.accounts["1100"], Z, dec!(1081.00), None),
        ]
    );
    assert_eq!(declare(&m, 2027, 4).await, (dec!(500), dec!(40.50)));
    assert_eq!(declare(&m, 2028, 1).await, (dec!(1000), dec!(81)));
    assert_eq!(declare(&m, 2028, 2).await, (Z, Z));
    assert_eq!(declare_en_tout(&m).await, (dec!(1500), dec!(121.50)));
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-121.50));
    assert_eq!(solde(&m, m.c.seeded.accounts["1100"]).await, Z);
}

/// L'avoir sur un loyer soumis à la TVA, en contre-prestations reçues.
///
/// À la main, chaque loyer : créance 1 621,50, produit 1 500, TVA différée 121,50.
/// - Mars 2027, jamais encaissé, avoir en avril : l'écriture de l'avoir inverse les trois
///   montants ; tous les comptes reviennent à zéro, rien au T1 ni au T2 2027.
/// - Juillet 2027, encaissé le 5 : le T3 porte 1 500 et 121,50, la TVA quitte l'attente.
///   L'avoir est refusé, sans rien écrire : la TVA d'un loyer payé ne s'annule pas seule.
///   Le règlement annulé, le T3 revient à zéro et les 121,50 en attente ; l'avoir de
///   septembre passe alors, et tout revient à zéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avoir_sur_un_loyer_en_contre_prestations_recues(pool: MySqlPool) {
    let m = monter(&pool).await;
    let bail = bail_soumis(&m).await;
    let (creance, produit) = (m.c.seeded.accounts["1100"], bail.0.loyers);
    let soldes = async || {
        (
            solde(&m, creance).await,
            solde(&m, produit).await,
            solde(&m, m.dif).await,
            solde(&m, m.c.tva_due).await,
        )
    };
    let facture = (dec!(1621.50), dec!(-1500.00), dec!(-121.50), Z);
    let role = |r: &str| Some(r.to_string());
    let miroir = |mut l: Vec<(i64, Decimal, Decimal, Option<String>)>| {
        l.sort();
        let mut attendu = vec![
            (creance, Z, dec!(1621.50), None),
            (produit, dec!(1500.00), Z, role("base_deferred")),
            (m.dif, dec!(121.50), Z, role("tax_deferred")),
        ];
        attendu.sort();
        assert_eq!(l, attendu);
    };

    // Avant l'encaissement.
    let mars = loyer_du_mois(&m, &bail, "2027-03").await;
    assert_eq!(soldes().await, facture);
    let (s, a) = avoir(&m, mars, "2027-04-20").await;
    assert_eq!(s, 201, "{a}");
    assert_eq!(a["warnings"], json!([]), "{a}");
    miroir(lignes(&m, a["journalEntryId"].as_i64().unwrap()).await);
    assert_eq!(soldes().await, (Z, Z, Z, Z));
    assert!(restes(&m, PieceRef::Invoice(mars)).await.est_nul());
    assert_eq!(declare_en_tout(&m).await, (Z, Z));

    // Après l'encaissement.
    let juillet = loyer_du_mois(&m, &bail, "2027-07").await;
    let r = regle(&m, juillet, "1621.50", "2027-07-05").await;
    let encaisse = (Z, dec!(-1500.00), Z, dec!(-121.50));
    assert_eq!(soldes().await, encaisse);
    assert_eq!(declare(&m, 2027, 3).await, (dec!(1500), dec!(121.50)));
    let avant = empreinte_des_livres(&m).await;
    let (s, b) = avoir(&m, juillet, "2027-09-20").await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "CREDIT_NOTE_INVOICE_SETTLED"),
        "{b}"
    );
    assert_eq!(empreinte_des_livres(&m).await, avant, "rien d'écrit");

    let (s, b) = annuler_reglement(&m, juillet, &r["journalEntryId"]).await;
    assert!(s == 200 || s == 201, "{b}");
    assert_eq!(soldes().await, facture);
    assert_eq!(declare(&m, 2027, 3).await, (Z, Z));
    let (s, a) = avoir(&m, juillet, "2027-09-20").await;
    assert_eq!(s, 201, "{a}");
    miroir(lignes(&m, a["journalEntryId"].as_i64().unwrap()).await);
    assert_eq!(soldes().await, (Z, Z, Z, Z));
    assert_eq!(declare_en_tout(&m).await, (Z, Z));
}
