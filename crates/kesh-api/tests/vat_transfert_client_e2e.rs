//! Story 87-2a — le **transfert** de la TVA différée au règlement d'une facture
//! écrite en contre-prestations reçues, par HTTP (tests d'intégration prescrits) :
//! le règlement manuel (S1), le solde du reste (S2), le rapprochement (S3), le
//! règlement groupé (S4) ; leurs annulations (D1, D2) ; la pièce en convenu
//! inchangée ; les refus (différé incohérent, compte de TVA due absent, retypé ou
//! égal à la créance, période déposée) ; l'audit `vat_transfer` ; le formulaire,
//! par la fonction pure ; la lecture multi-société.
//!
//! Les pièces différées se montent par la validation de 87-1a (année 2027 réglée
//! en contre-prestations reçues ; 2026 et 2028 en convenu). Montage du test
//! `vat_received_e2e.rs` (patron), les helpers communs dans `common::tva`. Codes
//! créés par genre, chiffre et catégorie (jamais par un nom du jeu suisse).
//! Fixtures fictives. Pré-requis : MariaDB démarré.
#![allow(clippy::too_many_arguments)]

mod common;

use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime};
use common::tva::*;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{EntreeFormulaire, PeriodeCalendaire, calculer_formulaire};
use kesh_core::accounting::vat_returns::{
    EnteteFige, InstantaneDecompte, VatReturnKind, instantane_du_formulaire,
};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use kesh_db::entities::{
    BankImportSourceFormat, NewBankAccount, NewBankImport, NewBankTransaction,
};
use kesh_db::repositories::vat_transfert::{PieceRef, RestesDifferes, restes_de_la_piece_in_tx};
use kesh_db::repositories::{bank_accounts, bank_imports, vat_form, vat_returns as vr};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

struct M {
    c: Ctx,
    normal: i64,
    reduit: i64,
    export: i64,
    client: i64,
    /// Le compte différé `VatPayableDeferred`.
    dif: i64,
    /// Le compte de la nature `discount` (charge).
    escompte: i64,
    /// Le compte de la nature `bank_fees` (charge).
    frais: i64,
    /// Le compte du grand livre lié au compte bancaire.
    banque: i64,
    /// Le compte bancaire.
    bank: i64,
}

/// Inscrite dès 2024 ; 2026 en convenu, 2027 en reçu, 2028 en convenu ; TVA due
/// `2200` désignée, compte différé `2201` ; natures `discount`, `bank_fees` et
/// arrondi désignés ; un compte bancaire lié à `1020`.
async fn monter(pool: &MySqlPool) -> M {
    let c = setup(pool).await;
    let cid = c.seeded.company_id;
    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, cid)
        .await
        .unwrap();
    kesh_db::test_fixtures::designate_rounding_account(pool, cid)
        .await
        .unwrap();
    // Revue de code P1 (M-1, M-2) : 2023 en reçu (taux de 7,7 %), 2024 en convenu,
    // pour une facture d'un ancien taux réglée sous le nouveau.
    taux_2018_2023(pool, cid).await;
    inscrire(
        pool,
        cid,
        d(2023, 1, 1),
        &[
            (
                2023,
                VatMethod::Effective,
                VatPeriodicity::Quarterly,
                VatConsideration::Received,
            ),
            effective_trimestrielle(2024),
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
    let normal = code(pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await;
    let reduit = code(pool, cid, ("VR", "CH"), "sale", None, Some("reduced")).await;
    let export = code(pool, cid, ("EX", "CH"), "sale", Some(220), None).await;
    let client: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Client fictif SA', TRUE, FALSE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    let dif = compte(pool, cid, "2201", "Liability", "VatPayableDeferred").await;
    let simple = |numero: &'static str, typ: &'static str| async move {
        sqlx::query_scalar::<_, i64>(
            "INSERT INTO accounts (company_id, number, name, account_type) \
             VALUES (?, ?, 'Compte fictif', ?) RETURNING id",
        )
        .bind(cid)
        .bind(numero)
        .bind(typ)
        .fetch_one(pool)
        .await
        .unwrap()
    };
    let escompte = simple("4900", "Expense").await;
    // `6940` est le compte d'arrondi de `designate_rounding_account`.
    let frais = simple("6945", "Expense").await;
    let banque = simple("1020", "Asset").await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_discount_account_id = ?, default_bank_fees_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(escompte)
    .bind(frais)
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    let bank = bank_accounts::create(
        pool,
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
        .bind(banque)
        .bind(bank)
        .execute(pool)
        .await
        .unwrap();
    M {
        c,
        normal,
        reduit,
        export,
        client,
        dif,
        escompte,
        frais,
        banque,
        bank,
    }
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

fn ligne(code: i64, prix: &str, taux: &str) -> Value {
    json!({ "description": "Prestation fictive", "quantity": "1", "unitPrice": prix,
        "vatRate": taux, "vatCodeId": code })
}

/// Une facture créée et validée ; rend `(id, version)`.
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
    (id, v["version"].clone())
}

/// Un règlement par le compte interne `1000` ; rend `(statut, corps)`.
async fn regler(m: &M, id: i64, montant: &str, le: &str, version: &Value) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": montant, "settledOn": le, "version": version }),
    )
    .await
}

/// Un règlement qui doit réussir ; rend la réponse.
async fn regle(m: &M, id: i64, montant: &str, le: &str, version: &Value) -> Value {
    let (s, r) = regler(m, id, montant, le, version).await;
    assert!(s == 200 || s == 201, "règlement : {r}");
    r
}

async fn solder(m: &M, id: i64, nature: &str, le: &str, version: &Value) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/invoices/{id}/write-off"),
        json!({ "nature": nature, "settledOn": le, "version": version }),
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

fn l(
    compte: i64,
    debit: Decimal,
    credit: Decimal,
    tva: Option<(i64, &str, i16, Option<Decimal>)>,
) -> Ligne {
    (
        compte,
        debit,
        credit,
        tva.map(|t| t.0),
        tva.map(|t| t.1.to_string()),
        tva.map(|t| t.2),
        tva.and_then(|t| t.3),
    )
}

const Z: Decimal = Decimal::ZERO;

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

/// Les restes différés d'une facture, lus par le dépôt.
async fn restes(m: &M, id: i64) -> RestesDifferes {
    let mut tx = m.c.pool.begin().await.unwrap();
    let r = restes_de_la_piece_in_tx(&mut tx, m.c.seeded.company_id, PieceRef::Invoice(id))
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    r
}

/// L'impôt et la base restants du code `code` (vente).
fn impose(r: &RestesDifferes, code: i64) -> (Decimal, Decimal) {
    r.cotes
        .values()
        .flat_map(|c| c.imposes.iter())
        .find(|i| i.code_id == code)
        .map(|i| (i.impot, i.base))
        .unwrap_or((Z, Z))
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

fn je(v: &Value) -> i64 {
    v["journalEntryId"].as_i64().unwrap()
}

/// Le nombre d'écritures, de règlements et de traces : ce qu'un refus n'écrit pas.
async fn empreinte(m: &M) -> (i64, i64, i64) {
    let n = |sql: &'static str| {
        let pool = m.c.pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    (
        n("SELECT COUNT(*) FROM journal_entries").await,
        n("SELECT COUNT(*) FROM invoice_settlements").await,
        n("SELECT COUNT(*) FROM audit_log").await,
    )
}

/// Une transaction bancaire `pending` créditrice de `montant`.
async fn transaction(m: &M, montant: &str, le: &str) -> i64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let jour: NaiveDate = le.parse().unwrap();
    let mut tx = m.c.pool.begin().await.unwrap();
    let (_, txs) = bank_imports::create_with_transactions(
        &mut tx,
        NewBankImport {
            company_id: m.c.seeded.company_id,
            bank_account_id: m.bank,
            filename: "releve.xml".into(),
            file_hash: format!("{:064x}", n),
            source_format: BankImportSourceFormat::Camt053V04,
            statement_id: Some(format!("T87-{n}")),
            period_from: jour,
            period_to: jour,
            opening_balance: None,
            closing_balance: None,
            transaction_count: 1,
            imported_by_user_id: m.c.seeded.admin_user_id,
        },
        vec![NewBankTransaction {
            company_id: m.c.seeded.company_id,
            bank_account_id: m.bank,
            booking_date: jour,
            value_date: Some(jour),
            amount: montant.parse().unwrap(),
            currency: "CHF".into(),
            reference: None,
            details: "Virement".into(),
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
    txs[0].id
}

async fn accepter(m: &M, proposal: Value) -> Value {
    let (s, b) = post(
        &m.c,
        "/api/v1/reconciliation/accept",
        json!({ "bankAccountId": m.bank, "proposals": [proposal] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    b
}

// ---------------------------------------------------------------------------
// S1 — le règlement manuel
// ---------------------------------------------------------------------------

/// S1 partiel puis S1 solde (AC-8, AC-9, AC-11, AC-13) : lignes exactes (comptes,
/// rôles, codes, groupes, bases déclarées) ajoutées à la fin ; reste différé de
/// la facture nul ; compte différé à zéro ; audit `vat_transfer`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1_partiel_puis_solde_transfere_puis_solde_le_differe(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let (id, v) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    assert_eq!(solde(&m, m.dif).await, dec!(-8.10));
    let r = regle(&m, id, "43.24", "2027-04-10", &v).await;
    // 8.10 × 43.24 / 108.10 = 3.24 ; 100 × 43.24 / 108.10 = 40.00.
    assert_eq!(
        lignes(&pool, je(&r)).await,
        vec![
            l(a["1000"], dec!(43.24), Z, None),
            l(a["1100"], Z, dec!(43.24), None),
            l(
                m.dif,
                dec!(3.24),
                Z,
                Some((m.normal, "tax_deferred", 1, Some(dec!(40.00))))
            ),
            l(
                m.c.tva_due,
                Z,
                dec!(3.24),
                Some((m.normal, "tax", 1, Some(dec!(40.00))))
            ),
        ]
    );
    assert_eq!(
        impose(&restes(&m, id).await, m.normal),
        (dec!(4.86), dec!(60.00))
    );
    let audit = trace(&pool, "invoice.partially_settled", id).await;
    assert_eq!(
        audit["vat_transfer"],
        json!([{ "vat_code_id": m.normal, "kind": "transfer", "deferred_account_id": m.dif,
            "vat_account_id": m.c.tva_due, "tax": "3.24", "base": "40.00" }]),
        "{audit}"
    );
    let r2 = regle(&m, id, "64.86", "2027-05-10", &r["invoice"]["version"]).await;
    let l2 = lignes(&pool, je(&r2)).await;
    assert_eq!(
        l2[2],
        l(
            m.dif,
            dec!(4.86),
            Z,
            Some((m.normal, "tax_deferred", 1, Some(dec!(60.00))))
        )
    );
    let rr = restes(&m, id).await;
    assert!(rr.est_nul() && !rr.est_vide(), "{rr:?}");
    assert_eq!(solde(&m, m.dif).await, Z, "compte différé soldé");
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-8.10));
    assert!(trace(&pool, "invoice.paid", id).await["vat_transfer"].is_array());
}

/// D1 — un règlement annulé au milieu rétablit le reste d'avant ; les
/// règlements qui suivent soldent le différé à zéro, au centime.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn d1_l_annulation_retablit_le_reste(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(
        &m,
        "2027-03-10",
        vec![
            ligne(m.normal, "101", "8.1"),
            ligne(m.reduit, "50", "2.6"),
            ligne(m.export, "30", "0"),
        ],
    )
    .await;
    let avant = restes(&m, id).await;
    let r1 = regle(&m, id, "50.00", "2027-04-01", &v).await;
    let apres_r1 = restes(&m, id).await;
    let r2 = regle(&m, id, "33.33", "2027-04-02", &r1["invoice"]["version"]).await;
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
    let sid = liste
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["journalEntryId"] == r2["journalEntryId"])
        .map(|s| s["id"].as_i64().unwrap())
        .expect("le second règlement");
    let (s, c) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "annulation : {c}");
    // Revue P1 de 87-6a1 (M-3) : sans transition, l'annulation n'avertit pas.
    assert_eq!(c["warnings"], json!([]), "{c}");
    assert_eq!(
        restes(&m, id).await,
        apres_r1,
        "reste d'avant le règlement annulé"
    );
    // La contre-passation recopie les lignes de transfert (transfert inversé).
    let inv = lignes(&pool, c["reversalJournalEntryId"].as_i64().unwrap()).await;
    assert!(
        inv.iter()
            .any(|x| x.0 == m.dif && x.2 > Z && x.4.as_deref() == Some("tax_deferred")),
        "{inv:?}"
    );
    // Les règlements suivants soldent tout.
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    let du = dec_de(&f["amountDue"]);
    let r3 = regle(&m, id, "40.00", "2027-04-05", &f["version"]).await;
    regle(
        &m,
        id,
        &(du - dec!(40.00)).to_string(),
        "2027-04-06",
        &r3["invoice"]["version"],
    )
    .await;
    assert!(restes(&m, id).await.est_nul());
    assert_eq!(solde(&m, m.dif).await, Z);
    assert!(!avant.est_nul());
    // Le code sans impôt s'est reclassé en `base` sur son compte, même code.
    let base_export: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(credit - debit), 0) FROM journal_entry_lines \
         WHERE vat_code_id = ? AND vat_role = 'base'",
    )
    .bind(m.export)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(base_export, dec!(30.00));
}

/// AC-7 — une pièce en convenu : l'écriture et l'audit d'avant (aucune ligne
/// codée, aucune clé `vat_transfer`) ; réglée dans une année en reçu, toujours
/// rien (C-0-6 : le grand livre de la pièce décide). Son miroir : une pièce
/// différée réglée dans une année en convenu écrit le transfert (mutation M7).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_piece_decide_et_non_l_annee_du_reglement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let (id, v) = facture(&m, "2026-11-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let r = regle(&m, id, "50.00", "2027-02-10", &v).await;
    assert_eq!(
        lignes(&pool, je(&r)).await,
        vec![
            l(a["1000"], dec!(50.00), Z, None),
            l(a["1100"], Z, dec!(50.00), None),
        ]
    );
    assert!(restes(&m, id).await.est_vide());
    let audit = trace(&pool, "invoice.partially_settled", id).await;
    assert!(audit.get("vat_transfer").is_none(), "{audit}");
    // Le miroir : facture de 2027 (reçu) réglée en 2028 (convenu).
    let (id2, v2) = facture(&m, "2027-12-20", vec![ligne(m.normal, "100", "8.1")]).await;
    let r2 = regle(&m, id2, "108.10", "2028-01-15", &v2).await;
    let l2 = lignes(&pool, je(&r2)).await;
    assert_eq!(l2.len(), 4, "{l2:?}");
    assert_eq!(
        l2[3],
        l(
            m.c.tva_due,
            Z,
            dec!(8.10),
            Some((m.normal, "tax", 1, Some(dec!(100.00))))
        )
    );
}

/// AC-10, AC-12 — le compte de TVA due non désigné, sans le rôle `VatPayable`,
/// ou égal à la créance : S1 refuse (`CONFIGURATION_REQUIRED`,
/// `DESIGNATED_ACCOUNT_WRONG_TYPE` à `expectedRole`,
/// `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` à `role: vat_payable`), rien
/// d'écrit ; la même facture en convenu passe sans lire le compte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1_les_refus_du_compte_de_tva_due(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let (id, v) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let (conv, vc) = facture(&m, "2026-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let reglage = |compte: Option<i64>| {
        let pool = pool.clone();
        async move {
            sqlx::query(
                "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
                 WHERE company_id = ?",
            )
            .bind(compte)
            .bind(cid)
            .execute(&pool)
            .await
            .unwrap();
        }
    };
    // Non désigné.
    reglage(None).await;
    let e = empreinte(&m).await;
    let (s, b) = regler(&m, id, "10.00", "2027-04-10", &v).await;
    assert_eq!((s, code_erreur(&b)), (400, "CONFIGURATION_REQUIRED"), "{b}");
    assert_eq!(empreinte(&m).await, e, "rien d'écrit");
    // La facture en convenu passe sans lire le compte.
    let (s, b) = regler(&m, conv, "10.00", "2027-04-10", &vc).await;
    assert!(s == 200 || s == 201, "{b}");
    let e = empreinte(&m).await;
    // Un passif imputable sans le rôle `VatPayable`.
    reglage(Some(m.c.tva_due)).await;
    sqlx::query("UPDATE accounts SET role = NULL WHERE id = ?")
        .bind(m.c.tva_due)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = regler(&m, id, "10.00", "2027-04-10", &v).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "DESIGNATED_ACCOUNT_WRONG_TYPE"),
        "{b}"
    );
    let rejet = &b["error"]["details"]["rejected"][0];
    assert_eq!(rejet["expectedRole"], "VatPayable", "{b}");
    assert_eq!(rejet["actualRole"], Value::Null, "{b}");
    assert_eq!(empreinte(&m).await, e);
    // Le compte de TVA due est la créance de la facture.
    let creance = m.c.seeded.accounts["1100"];
    sqlx::query("UPDATE accounts SET account_type = 'Liability', role = 'VatPayable' WHERE id = ?")
        .bind(creance)
        .execute(&pool)
        .await
        .unwrap();
    reglage(Some(creance)).await;
    let (s, b) = regler(&m, id, "10.00", "2027-04-10", &v).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["role"], "vat_payable", "{b}");
    assert_eq!(b["error"]["details"]["claim"], "receivable", "{b}");
    assert_eq!(empreinte(&m).await, e);
}

/// AC-4, AC-6, AC-12 — les incohérences du différé, par un recodage manuel des
/// lignes différées : `wrong_side` (compte d'impôt préalable différé) et
/// `several_deferred_accounts` → `409 VAT_DEFERRED_BALANCE_INCONSISTENT`,
/// `details` complets, rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s1_le_differe_incoherent_est_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let (id, v) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let recup = compte(&pool, cid, "1171", "Asset", "VatRecoverableDeferred").await;
    sqlx::query(
        "UPDATE journal_entry_lines SET account_id = ? WHERE account_id = ? \
         AND vat_role = 'tax_deferred'",
    )
    .bind(recup)
    .bind(m.dif)
    .execute(&pool)
    .await
    .unwrap();
    let e = empreinte(&m).await;
    let (s, b) = regler(&m, id, "10.00", "2027-04-10", &v).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_DEFERRED_BALANCE_INCONSISTENT"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "invoiceId": id, "vatCodeId": m.normal, "vatCode": "VN",
            "taxRemaining": "8.10", "baseRemaining": "100.00", "reason": "wrong_side" })
    );
    assert!(
        b["error"]["message"].as_str().unwrap().contains("VN"),
        "{b}"
    );
    assert_eq!(empreinte(&m).await, e);
    // Deux comptes différés d'un même côté.
    let second = compte(&pool, cid, "2202", "Liability", "VatPayableDeferred").await;
    sqlx::query("UPDATE accounts SET role = NULL WHERE id = ?")
        .bind(second)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE journal_entry_lines SET account_id = ? WHERE account_id = ?")
        .bind(m.dif)
        .bind(recup)
        .execute(&pool)
        .await
        .unwrap();
    let ligne_tva: i64 = sqlx::query_scalar(
        "SELECT id FROM journal_entry_lines WHERE account_id = ? AND vat_role = 'tax_deferred'",
    )
    .bind(m.dif)
    .fetch_one(&pool)
    .await
    .unwrap();
    // La ligne différée scindée sur deux comptes de même rôle (`2202` le porte
    // aussi, posé en SQL).
    sqlx::query("UPDATE accounts SET role = 'VatPayableDeferred' WHERE id = ?")
        .bind(second)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE journal_entry_lines SET credit = 4.10 WHERE id = ?")
        .bind(ligne_tva)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group) \
         SELECT entry_id, ?, 99, 0, 4.00, vat_code_id, vat_role, vat_group \
         FROM journal_entry_lines WHERE id = ?",
    )
    .bind(second)
    .bind(ligne_tva)
    .execute(&pool)
    .await
    .unwrap();
    let (s, b) = regler(&m, id, "10.00", "2027-04-10", &v).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_DEFERRED_BALANCE_INCONSISTENT"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["reason"], "several_deferred_accounts");
}

// ---------------------------------------------------------------------------
// S2 — le solde du reste
// ---------------------------------------------------------------------------

/// S2 escompte d'une pièce différée (AC-11 S2, préséance sur 85-5, M4, M8) : un
/// code imposé et un code d'exportation, nature de type charge ; l'impôt
/// restant s'ÉTEINT (`tax_deferred` au débit, `PartDeSolde`), aucune ligne sur la
/// TVA due, aucune base codée C-5-21, aucun `vatWarnings` ; la nature est débitée
/// de `montant − Σ impôt éteint` ; `write_off_vat` porte la part éteinte ;
/// l'écriture est équilibrée ; l'annulation du solde rétablit le reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2_escompte_eteint_le_differe_sans_tva_declaree(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let (id, v) = facture(
        &m,
        "2027-03-10",
        vec![ligne(m.normal, "100", "8.1"), ligne(m.export, "30", "0")],
    )
    .await;
    let r = regle(&m, id, "100.00", "2027-04-10", &v).await;
    // Après le règlement : impôt 8.10 − 5.87 = 2.23, base 100 − 72.41 = 27.59.
    assert_eq!(
        impose(&restes(&m, id).await, m.normal),
        (dec!(2.23), dec!(27.59))
    );
    let (s, w) = solder(&m, id, "discount", "2027-04-20", &r["invoice"]["version"]).await;
    assert_eq!(s, 200, "{w}");
    let ecriture = lignes(&pool, je(&w)).await;
    assert_eq!(
        ecriture,
        vec![
            l(m.escompte, dec!(35.87), Z, None),
            l(
                m.dif,
                dec!(2.23),
                Z,
                Some((m.normal, "tax_deferred", 1, Some(dec!(27.59))))
            ),
            l(a["1100"], Z, dec!(38.10), None),
        ]
    );
    assert!(!ecriture.iter().any(|x| x.0 == m.c.tva_due));
    let audit = trace(&pool, "invoice.written_off", id).await;
    assert!(audit.get("vatWarnings").is_none(), "{audit}");
    assert_eq!(audit["vat_corrected"], json!("2.23"), "{audit}");
    assert_eq!(
        audit["write_off_vat"],
        json!([{ "ratePercent": "8.10", "baseHt": "27.59", "vatAmount": "2.23",
            "vatCodeId": m.normal }]),
        "{audit}"
    );
    assert_eq!(audit["vat_transfer"][0]["kind"], "extinguished", "{audit}");
    assert_eq!(impose(&restes(&m, id).await, m.normal), (Z, Z));
    assert_eq!(solde(&m, m.dif).await, Z);
    // L'annulation du solde rétablit le reste.
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
    let sid = liste
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["journalEntryId"] == w["journalEntryId"])
        .map(|s| s["id"].as_i64().unwrap())
        .unwrap();
    let (s, c) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(
        impose(&restes(&m, id).await, m.normal),
        (dec!(2.23), dec!(27.59))
    );
}

/// S2 frais bancaires (`Encaissee`) : la créance est réputée reçue, le reste
/// exact se transfère ; `write_off_vat` vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2_frais_bancaires_transferent_le_reste(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let r = regle(&m, id, "108.00", "2027-04-10", &v).await;
    let (s, w) = solder(&m, id, "bank_fees", "2027-04-10", &r["invoice"]["version"]).await;
    assert_eq!(s, 200, "{w}");
    let ecriture = lignes(&pool, je(&w)).await;
    assert_eq!(ecriture[0], l(m.frais, dec!(0.10), Z, None));
    assert_eq!(
        ecriture.len(),
        4,
        "nature, créance, transfert : {ecriture:?}"
    );
    assert_eq!(ecriture[3].0, m.c.tva_due);
    assert!(restes(&m, id).await.est_nul());
    assert_eq!(solde(&m, m.dif).await, Z);
    let audit = trace(&pool, "invoice.written_off", id).await;
    assert_eq!(audit["write_off_vat"], json!([]));
    assert_eq!(audit["vat_transfer"][0]["kind"], "transfer");
}

/// S2 de la même facture en convenu : le chemin de 85-5 tel quel (une ligne
/// `tax` sur la TVA due, non-régression de la préséance).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2_en_convenu_suit_85_5(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(&m, "2026-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let r = regle(&m, id, "90.00", "2026-04-10", &v).await;
    let (s, w) = solder(&m, id, "discount", "2026-04-16", &r["invoice"]["version"]).await;
    assert_eq!(s, 200, "{w}");
    let ecriture = lignes(&pool, je(&w)).await;
    assert!(
        ecriture
            .iter()
            .any(|x| x.0 == m.c.tva_due && x.4.as_deref() == Some("tax")),
        "{ecriture:?}"
    );
    assert!(
        trace(&pool, "invoice.written_off", id)
            .await
            .get("vat_transfer")
            .is_none()
    );
}

/// S2, ordre propre (AC-12) : une pièce différée incohérente (`wrong_side`),
/// sans compte d'arrondi désigné et avec une fraction de centime → le refus du
/// différé est rendu (avant le compte d'arrondi).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s2_le_refus_de_lecture_precede_le_compte_d_arrondi(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let (id, v) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let r = regle(&m, id, "50.00", "2027-04-10", &v).await;
    // Une fraction de centime dans le reste dû.
    sqlx::query("UPDATE invoice_settlements SET amount = amount + 0.0040 WHERE invoice_id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_rounding_account_id = NULL \
         WHERE company_id = ?",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let recup = compte(&pool, cid, "1171", "Asset", "VatRecoverableDeferred").await;
    sqlx::query(
        "UPDATE journal_entry_lines SET account_id = ? WHERE account_id = ? \
         AND vat_role = 'tax_deferred'",
    )
    .bind(recup)
    .bind(m.dif)
    .execute(&pool)
    .await
    .unwrap();
    let (s, b) = solder(&m, id, "discount", "2027-04-20", &r["invoice"]["version"]).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_DEFERRED_BALANCE_INCONSISTENT"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["reason"], "wrong_side");
}

// ---------------------------------------------------------------------------
// S3 — le rapprochement
// ---------------------------------------------------------------------------

/// S3 partiel puis exact (AC-11 S3, AC-13) : les lignes de transfert à la fin de
/// l'écriture d'encaissement, l'audit des deux entrées ; un compte de TVA due non
/// désigné → `failed[]` en `200`, `CONFIGURATION_REQUIRED` à `context:
/// vat_transfer` (jamais `DATABASE_ERROR`) ; un différé incohérent → `failed[]`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s3_le_rapprochement_transfere_et_refuse_par_proposition(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let (id, _) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let t1 = transaction(&m, "54.05", "2027-04-05").await;
    let b = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t1, "invoiceId": id }),
    )
    .await;
    assert!(b["failed"].as_array().unwrap().is_empty(), "{b}");
    let entry = b["accepted"][0]["journalEntryId"].as_i64().unwrap();
    let ecriture = lignes(&pool, entry).await;
    assert_eq!(ecriture[0].0, m.banque, "banque d'abord : {ecriture:?}");
    assert_eq!(
        ecriture[2..],
        [
            l(
                m.dif,
                dec!(4.05),
                Z,
                Some((m.normal, "tax_deferred", 1, Some(dec!(50.00))))
            ),
            l(
                m.c.tva_due,
                Z,
                dec!(4.05),
                Some((m.normal, "tax", 1, Some(dec!(50.00))))
            ),
        ]
    );
    assert!(trace(&pool, "reconciliation.accepted", t1).await["vat_transfer"].is_array());
    assert!(trace(&pool, "invoice.partially_settled", id).await["vat_transfer"].is_array());
    // Sans compte de TVA due.
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = NULL \
         WHERE company_id = ?",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let t2 = transaction(&m, "54.05", "2027-04-06").await;
    let b = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t2, "invoiceId": id }),
    )
    .await;
    assert_eq!(b["failed"][0]["errorCode"], "CONFIGURATION_REQUIRED", "{b}");
    assert_eq!(
        b["failed"][0]["details"],
        json!({ "role": "VatPayable", "context": "vat_transfer" })
    );
    // Un différé incohérent.
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(m.c.tva_due)
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let recup = compte(&pool, cid, "1171", "Asset", "VatRecoverableDeferred").await;
    sqlx::query("UPDATE journal_entry_lines SET account_id = ? WHERE account_id = ?")
        .bind(recup)
        .bind(m.dif)
        .execute(&pool)
        .await
        .unwrap();
    let b = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t2, "invoiceId": id }),
    )
    .await;
    assert_eq!(
        b["failed"][0]["errorCode"], "VAT_DEFERRED_BALANCE_INCONSISTENT",
        "{b}"
    );
    assert_eq!(b["failed"][0]["details"]["invoiceId"], id);
    assert_eq!(b["failed"][0]["details"]["vatCode"], "VN");
}

// ---------------------------------------------------------------------------
// S4 — le règlement groupé
// ---------------------------------------------------------------------------

/// S4 (AC-9, AC-11 S4, AC-13) : un groupe de trois factures — une différée, une
/// différée déjà réglée en partie, une en convenu (aucune ligne pour elle) — avec
/// un écart ; les lignes de transfert après l'écart, le compte d'écart relu par
/// position inchangé ; le différé soldé ; D2 (dé-rapprochement du groupe) ramène
/// les restes ; sans compte de TVA due, le refus du groupe, la requête ne tombe
/// pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s4_le_groupe_transfere_chaque_membre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let (a, _) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let (b, vb) = facture(&m, "2027-03-11", vec![ligne(m.reduit, "200", "2.6")]).await;
    regle(&m, b, "100.00", "2027-03-20", &vb).await;
    let (c, _) = facture(&m, "2026-12-11", vec![ligne(m.normal, "10", "8.1")]).await;
    let avant_b = restes(&m, b).await;
    // 108.10 + 105.20 + 10.81 = 224.11 ; reçu 224.00, écart −0.11 au compte des frais.
    let t = transaction(&m, "224.00", "2027-06-20").await;
    let (s, r) = post(
        &m.c,
        "/api/v1/reconciliation/accept",
        json!({ "bankAccountId": m.bank, "proposals": [{ "type": "invoice_group",
            "bankTransactionId": t, "invoiceIds": [a, b, c], "differenceAccountId": m.frais }] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert!(r["failed"].as_array().unwrap().is_empty(), "{r}");
    let entry = r["accepted"][0]["journalEntryId"].as_i64().unwrap();
    let ecriture = lignes(&pool, entry).await;
    // Banque, trois créances, écart, puis les transferts (deux membres différés).
    assert_eq!(ecriture[4].0, m.frais, "{ecriture:?}");
    assert!(ecriture[5..].iter().all(|x| x.3.is_some()), "{ecriture:?}");
    assert_eq!(ecriture.len(), 9, "{ecriture:?}");
    let groupes: Vec<i16> = ecriture[5..].iter().map(|x| x.5.unwrap()).collect();
    assert_eq!(
        groupes,
        vec![1, 1, 2, 2],
        "groupes à la suite d'un membre à l'autre"
    );
    // Le différé des deux membres est soldé (la lecture des restes d'une facture
    // réglée par un groupe est l'invariant de l'AC-6 : elle ne se fait pas).
    assert_eq!(solde(&m, m.dif).await, Z);
    let acc = trace(&pool, "reconciliation.accepted", t).await;
    assert!(acc["invoices"][0]["vat_transfer"].is_array(), "{acc}");
    assert!(acc["invoices"][2].get("vat_transfer").is_none(), "{acc}");
    // La vue relit le compte d'écart par position.
    let (_, vue) = get(&m.c, &format!("/api/v1/reconciliation/transactions/{t}")).await;
    assert_eq!(vue["differenceAccount"]["id"], m.frais, "{vue}");
    // D2 : le dé-rapprochement du groupe ramène les restes.
    let (s, body) = post(
        &m.c,
        &format!("/api/v1/reconciliation/transactions/{t}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(restes(&m, b).await, avant_b);
    assert_eq!(
        impose(&restes(&m, a).await, m.normal),
        (dec!(8.10), dec!(100))
    );
    // Sans compte de TVA due : refus du groupe.
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = NULL \
         WHERE company_id = ?",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let t2 = transaction(&m, "224.00", "2027-06-21").await;
    let (s, r) = post(
        &m.c,
        "/api/v1/reconciliation/accept",
        json!({ "bankAccountId": m.bank, "proposals": [{ "type": "invoice_group",
            "bankTransactionId": t2, "invoiceIds": [a, b, c], "differenceAccountId": m.frais }] }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(r["failed"][0]["errorCode"], "CONFIGURATION_REQUIRED", "{r}");
    assert_eq!(r["failed"][0]["details"]["context"], "vat_transfer");
}

// ---------------------------------------------------------------------------
// Gel, formulaire, multi-société, invariant
// ---------------------------------------------------------------------------

fn instantane_t1(year: i32) -> InstantaneDecompte {
    let e = EntreeFormulaire {
        reglage: ReglageAnnee {
            year,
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
            du: d(year, 1, 1),
            au: d(year, 3, 31),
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
        aujourd_hui: d(year + 1, 1, 1),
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
    instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete)
        .unwrap()
        .0
}

/// Le premier trimestre de `year` déposé.
async fn deposer_t1(m: &M, year: i32) {
    let s = &m.c.seeded;
    let instant: NaiveDateTime = d(year + 1, 1, 10).and_hms_opt(10, 0, 0).unwrap();
    let mut tx = m.c.pool.begin().await.unwrap();
    let r = vr::create_draft_in_tx(
        &mut tx,
        s.company_id,
        s.admin_user_id,
        instant,
        VatReturnKind::Initial,
        None,
        &instantane_t1(year),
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

/// Gel (AC-11, AC-12) : un règlement à transfert daté d'une période déposée →
/// `409 VAT_PERIOD_FILED`, rien d'écrit ; la liste annonce `cancelBlockedBy =
/// VAT_PERIOD_FILED` pour un règlement à transfert d'une période déposée, et
/// l'annulation (`OriginDate`) est refusée ; le même règlement en convenu passe.
/// ⚠️ Vérifie le refus d'aujourd'hui de la règle COMMUNE des écritures codées
/// (aucune garde propre au transfert) : ce test changera quand le refus d'une
/// période déposée deviendra un avertissement (consigne du décideur TVA).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_gel_d_une_periode_deposee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(&m, "2027-01-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let (conv, vc) = facture(&m, "2026-12-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let r = regle(&m, id, "50.00", "2027-02-10", &v).await;
    deposer_t1(&m, 2027).await;
    let e = empreinte(&m).await;
    let (s, b) = regler(&m, id, "10.00", "2027-03-10", &r["invoice"]["version"]).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
    assert_eq!(empreinte(&m).await, e);
    let (s, b) = regler(&m, conv, "10.00", "2027-03-10", &vc).await;
    assert!(s == 200 || s == 201, "convenu admis : {b}");
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
    let reglement = &liste[0];
    assert_eq!(reglement["cancellable"], false, "{liste}");
    assert_eq!(reglement["cancelBlockedBy"], "VAT_PERIOD_FILED", "{liste}");
    let sid = reglement["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/invoices/{id}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 409, "{b}");
}

/// Le formulaire de la période du règlement, par la fonction pure (la route
/// refuse encore une année en reçu, C-0-10) : 200 et l'impôt = bases et impôts
/// transférés ; rien de la période de la facture ; le code d'exportation au 200
/// et à son chiffre par le reclassement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_formulaire_compte_le_transfert_dans_la_periode_du_reglement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let (id, v) = facture(
        &m,
        "2027-03-10",
        vec![ligne(m.normal, "100", "8.1"), ligne(m.export, "30", "0")],
    )
    .await;
    regle(&m, id, "138.10", "2027-04-10", &v).await;
    let formulaire = |du: NaiveDate, au: NaiveDate, numero: u32| {
        let pool = pool.clone();
        async move {
            let mut conn = pool.acquire().await.unwrap();
            let lignes = vat_form::lignes_codees_suisses(&mut *conn, cid, du, au)
                .await
                .unwrap();
            let codes = vat_form::codes_des_lignes(&mut *conn, cid, &lignes)
                .await
                .unwrap();
            let taux = vat_form::taux_des_lignes(&mut conn, cid, &lignes, &codes)
                .await
                .unwrap();
            let historique_des_taux = vat_form::historique_des_taux(&mut *conn, cid)
                .await
                .unwrap();
            calculer_formulaire(&EntreeFormulaire {
                reglage: ReglageAnnee {
                    year: 2027,
                    method: VatMethod::Effective,
                    periodicity: VatPeriodicity::Quarterly,
                    consideration: VatConsideration::Received,
                    received_authorized_on: Some(d(2026, 12, 1)),
                    afc_reference: Some("Décision fictive".into()),
                    prices_include_vat: false,
                    round_payable_to_5ct: false,
                },
                periode: PeriodeCalendaire { numero, du, au },
                inscriptions: vec![Inscription {
                    id: None,
                    du: d(2024, 1, 1),
                    au: None,
                }],
                lignes,
                codes,
                taux,
                historique_des_taux,
                aujourd_hui: d(2028, 1, 1),
                activites: HashMap::new(),
                taux_nets: HashMap::new(),
            })
        }
    };
    let t1 = formulaire(d(2027, 1, 1), d(2027, 3, 31), 1).await;
    assert_eq!(t1.chiffre(200), Some(Z), "rien de la période de la facture");
    let t2 = formulaire(d(2027, 4, 1), d(2027, 6, 30), 2).await;
    assert_eq!(t2.chiffre(200), Some(dec!(130.00)), "{:?}", t2.figures);
    assert_eq!(t2.chiffre(220), Some(dec!(30.00)), "{:?}", t2.figures);
    let impot: Decimal = t2.supplies_per_rate.iter().map(|l| l.tax).sum();
    assert_eq!(impot, dec!(8.10));
}

/// AC-21 — une facture d'une autre société rend `NotFound` ; AC-6 (revue de code
/// P1, H-1) : une écriture de règlement qui porte deux lignes
/// `invoice_settlements` sur une pièce différée → refus `grouped_settlement`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn multi_societe_et_garde_d_invariant(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let (autre, _) = facture(&m, "2027-03-11", vec![ligne(m.normal, "10", "8.1")]).await;
    let societe: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) VALUES ('Autre société fictive', 'Rue 1', 'Independant', 'FR', \
         'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let e = restes_de_la_piece_in_tx(&mut tx, societe, PieceRef::Invoice(id))
        .await
        .unwrap_err();
    assert!(matches!(e, kesh_db::errors::DbError::NotFound), "{e:?}");
    // Story 87-2b : la facture fournisseur est servie (le bras `Invariant` de 87-2a
    // est remplacé) ; une facture inconnue rend `NotFound`, comme une facture client.
    let e = restes_de_la_piece_in_tx(
        &mut tx,
        m.c.seeded.company_id,
        PieceRef::SupplierInvoice(-1),
    )
    .await
    .unwrap_err();
    assert!(matches!(e, kesh_db::errors::DbError::NotFound), "{e:?}");
    tx.rollback().await.unwrap();
    // Montage direct : l'écriture du règlement de `id` règle aussi `autre`.
    let r = regle(&m, id, "10.00", "2027-04-10", &v).await;
    sqlx::query(
        "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, amount, \
         settled_on, settlement_type, settlement_account_id) \
         SELECT company_id, ?, journal_entry_id, 1, settled_on, settlement_type, \
                settlement_account_id \
         FROM invoice_settlements WHERE journal_entry_id = ?",
    )
    .bind(autre)
    .bind(je(&r))
    .execute(&pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let e = restes_de_la_piece_in_tx(&mut tx, m.c.seeded.company_id, PieceRef::Invoice(id))
        .await
        .unwrap_err();
    // Revue de code P1 (H-1, C-2a-14) : un refus de certitude, plus un invariant.
    assert!(
        matches!(
            e,
            kesh_db::errors::DbError::VatDeferredBalanceInconsistent {
                reason: "grouped_settlement",
                ..
            }
        ),
        "{e:?}"
    );
    tx.rollback().await.unwrap();
    // L'écriture d'une autre société : `l4_une_ecriture_d_une_autre_societe_ne_compte_pas`.
}

/// Reprise de la revue d'intégration de 87-1a (L1) — l'échéancier (87-4) compte
/// le chiffre d'affaires du seuil sur les lignes `Base` et `BaseDeferred` des
/// ventes codées ; il ne lit pas une ligne de TVA à base déclarée. Une vente en
/// reçu (100 imposé, 30 d'exportation), validée puis réglée en entier (transfert
/// et reclassement écrits), donne un chiffre égal à la base de la vente, comptée
/// **une seule fois** : le transfert n'a pas de ligne de base, le reclassement
/// (`D base_deferred / C base`, même compte) s'annule dans la somme des deux
/// rôles. Mutation : un reclassement écrit en `base` au crédit sans sa ligne
/// `base_deferred` au débit compterait 30 de trop.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_echeancier_compte_la_base_une_seule_fois(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(
        &m,
        "2027-03-10",
        vec![ligne(m.normal, "100", "8.1"), ligne(m.export, "30", "0")],
    )
    .await;
    let (s, avant) = get(&m.c, "/api/v1/vat-calendar?year=2027").await;
    assert_eq!(s, 200, "{avant}");
    assert_eq!(avant["turnover"]["amount"], "130.00", "{avant}");
    regle(&m, id, "138.10", "2027-04-10", &v).await;
    let (s, apres) = get(&m.c, "/api/v1/vat-calendar?year=2027").await;
    assert_eq!(s, 200, "{apres}");
    assert_eq!(apres["turnover"]["amount"], "130.00", "{apres}");
    assert_eq!(apres["turnover"]["basis"], "vat_codes", "{apres}");
}

// ---------------------------------------------------------------------------
// Remédiation de la revue de code P1
// ---------------------------------------------------------------------------

/// Un groupe `invoice_group` seul ; rend la réponse (`200`).
async fn grouper(m: &M, t: i64, ids: &[i64], ecart: Option<i64>) -> Value {
    let mut p = json!({ "type": "invoice_group", "bankTransactionId": t, "invoiceIds": ids });
    if let Some(c) = ecart {
        p["differenceAccountId"] = json!(c);
    }
    accepter(m, p).await
}

/// L'identifiant du règlement de la facture `id` porté par l'écriture `entry`.
async fn reglement_de(m: &M, id: i64, entry: i64) -> i64 {
    let (_, liste) = get(&m.c, &format!("/api/v1/invoices/{id}/settlements")).await;
    liste
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["journalEntryId"].as_i64() == Some(entry))
        .and_then(|s| s["id"].as_i64())
        .expect("règlement de l'écriture")
}

/// Le scénario de H-1 : un règlement partiel de `b`, puis un groupe qui solde `a`
/// et `b`, puis l'annulation du règlement partiel depuis la fiche. Rend
/// `(b, version de b, transaction du groupe)`.
async fn groupe_puis_annulation(m: &M, an: i32) -> (i64, Value, i64) {
    let (a, _) = facture(
        m,
        &format!("{an}-05-10"),
        vec![ligne(m.normal, "100", "8.1")],
    )
    .await;
    let (b, vb) = facture(
        m,
        &format!("{an}-05-11"),
        vec![ligne(m.reduit, "200", "2.6")],
    )
    .await;
    let r = regle(m, b, "100.00", &format!("{an}-05-20"), &vb).await;
    // 108.10 + 105.20 = 213.30.
    let t = transaction(m, "213.30", &format!("{an}-06-01")).await;
    let g = grouper(m, t, &[a, b], None).await;
    assert!(g["failed"].as_array().unwrap().is_empty(), "{g}");
    let sid = reglement_de(m, b, je(&r)).await;
    let (s, c) = post(
        &m.c,
        &format!("/api/v1/invoices/{b}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "annulation du règlement antérieur au groupe : {c}");
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{b}")).await;
    assert_eq!(dec_de(&f["amountDue"]), dec!(100), "{f}");
    (b, f["version"].clone(), t)
}

/// H-1 (convenu) — une facture en convenu qui porte encore un règlement groupé
/// (le règlement antérieur au groupe annulé depuis) se règle comme avant la
/// story : écriture sans ligne codée, audit sans `vat_transfer`, jamais de 500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn h1_convenu_le_groupe_ne_bloque_pas_le_reglement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let (b, v, _) = groupe_puis_annulation(&m, 2026).await;
    let r = regle(&m, b, "100.00", "2026-07-01", &v).await;
    assert_eq!(
        lignes(&pool, je(&r)).await,
        vec![
            l(a["1000"], dec!(100), Z, None),
            l(a["1100"], Z, dec!(100), None),
        ]
    );
    assert!(
        trace(&pool, "invoice.paid", b)
            .await
            .get("vat_transfer")
            .is_none()
    );
}

/// H-1 (reçu, C-2a-14) — la même suite pour une facture différée : refus de
/// certitude `409 VAT_DEFERRED_BALANCE_INCONSISTENT`, motif `grouped_settlement`
/// (S1), et `failed[]` en `200` au rapprochement (S3) ; jamais une panne.
/// Mutation : rendre `DbError::Invariant` → 500.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn h1_recu_le_groupe_rend_un_refus_de_certitude(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (b, v, groupe) = groupe_puis_annulation(&m, 2027).await;
    let e = empreinte(&m).await;
    let (s, r) = regler(&m, b, "100.00", "2027-06-02", &v).await;
    assert_eq!(
        (s, code_erreur(&r)),
        (409, "VAT_DEFERRED_BALANCE_INCONSISTENT"),
        "{r}"
    );
    assert_eq!(r["error"]["details"]["reason"], "grouped_settlement", "{r}");
    assert_eq!(r["error"]["details"]["invoiceId"], b);
    // Revue de code P2 (L-P2-2) — les restes du refus sont ceux **hors règlement
    // groupé** : ici, la vente seule (le règlement antérieur annulé ne compte plus) —
    // 200 à 2,6 %, code `VR`. Mutation : des restes nuls ou groupe compris
    // rougissent ces deux lignes.
    assert_eq!(r["error"]["details"]["vatCode"], "VR", "{r}");
    assert_eq!(
        (
            &r["error"]["details"]["taxRemaining"],
            &r["error"]["details"]["baseRemaining"]
        ),
        (&json!("5.20"), &json!("200.00")),
        "{r}"
    );
    assert_eq!(empreinte(&m).await, e);
    // Dans la fenêtre du rapprochement (30 jours après la facture du 11.5).
    let t = transaction(&m, "100.00", "2027-06-05").await;
    let b2 = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t, "invoiceId": b }),
    )
    .await;
    assert_eq!(
        b2["failed"][0]["errorCode"], "VAT_DEFERRED_BALANCE_INCONSISTENT",
        "{b2}"
    );
    assert_eq!(b2["failed"][0]["details"]["reason"], "grouped_settlement");
    // Revue P1 de 87-6a1 (M-2) et de 87-6a2 (M-1) — le geste conseillé, joué
    // jusqu'au bout : le règlement de plusieurs factures défait (le rapprochement
    // de sa transaction annulé), la facture se règle ; son impôt (5,20) est
    // déclaré en 2027/2, à la main, et seul reste au différé celui de l'autre
    // facture, rouverte (8,10).
    assert!(
        r["error"]["message"]
            .as_str()
            .unwrap()
            .contains("Défaites ce règlement de plusieurs factures"),
        "{r}"
    );
    let (s, body) = post(
        &m.c,
        &format!("/api/v1/reconciliation/transactions/{groupe}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{body}");
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{b}")).await;
    assert_eq!(dec_de(&f["amountDue"]), dec!(205.20), "{f}");
    regle(&m, b, "205.20", "2027-06-02", &f["version"]).await;
    assert_eq!(solde(&m, m.dif).await, dec!(-8.10));
    let (s, form) = get(&m.c, "/api/v1/vat-periods/2027/2/form").await;
    assert_eq!(s, 200, "{form}");
    assert_eq!(dec_de(&form["totals"]["taxDue"]), dec!(5.20), "{form}");
}

/// M-2 — S3 **exact** (le dernier règlement : reste exact) et **avec écart
/// d'arrondi** (un reste à quatre décimales soldé par la transaction au centime :
/// `regle = du_avant` au reste brut, transfert exact).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn m2_s3_exact_et_avec_ecart_d_arrondi(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let t = transaction(&m, "108.10", "2027-03-20").await;
    let b = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t, "invoiceId": id }),
    )
    .await;
    assert!(b["failed"].as_array().unwrap().is_empty(), "{b}");
    let e = lignes(&pool, b["accepted"][0]["journalEntryId"].as_i64().unwrap()).await;
    assert_eq!(
        e[2..],
        [
            l(
                m.dif,
                dec!(8.10),
                Z,
                Some((m.normal, "tax_deferred", 1, Some(dec!(100))))
            ),
            l(
                m.c.tva_due,
                Z,
                dec!(8.10),
                Some((m.normal, "tax", 1, Some(dec!(100))))
            ),
        ]
    );
    // Écart d'arrondi : un règlement partiel, puis un reste brut à quatre décimales.
    let (id2, v2) = facture(&m, "2027-03-11", vec![ligne(m.normal, "100", "8.1")]).await;
    regle(&m, id2, "50.00", "2027-03-12", &v2).await;
    sqlx::query("UPDATE invoice_settlements SET amount = amount + 0.0040 WHERE invoice_id = ?")
        .bind(id2)
        .execute(&pool)
        .await
        .unwrap();
    let t2 = transaction(&m, "58.10", "2027-03-21").await;
    let b = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t2, "invoiceId": id2 }),
    )
    .await;
    assert!(b["failed"].as_array().unwrap().is_empty(), "{b}");
    assert!(
        restes(&m, id2).await.est_nul(),
        "dernier règlement : reste exact"
    );
    let e = lignes(&pool, b["accepted"][0]["journalEntryId"].as_i64().unwrap()).await;
    assert!(
        e.iter()
            .any(|x| x.3.is_none() && x.0 != m.banque && x.0 != m.c.seeded.accounts["1100"]),
        "ligne d'arrondi : {e:?}"
    );
    assert_eq!(solde(&m, m.dif).await, Z);
}

/// M-2 — S3 **avec frais de rappel** : la transaction couvre le reste dû et les
/// frais non encaissés ; le transfert porte sur le reste dû seul, exact.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn m2_s3_avec_frais_de_rappel(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let produit_frais: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '3900', 'Frais de rappel', 'Revenue') RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO company_dunning_settings (company_id, fee_income_account_id) VALUES (?, ?) \
         ON DUPLICATE KEY UPDATE fee_income_account_id = VALUES(fee_income_account_id)",
    )
    .bind(cid)
    .bind(produit_frais)
    .execute(&pool)
    .await
    .unwrap();
    let (id, _) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    sqlx::query(
        "INSERT INTO invoice_reminders (company_id, invoice_id, level_number, fee_amount, \
         sent_at, channel, subject, body) VALUES (?, ?, 1, 20.00, '2027-03-15 10:00:00', \
         'manual', 'Rappel', 'Rappel fictif')",
    )
    .bind(cid)
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    let t = transaction(&m, "128.10", "2027-03-20").await;
    let b = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t, "invoiceId": id }),
    )
    .await;
    assert!(b["failed"].as_array().unwrap().is_empty(), "{b}");
    let e = lignes(&pool, b["accepted"][0]["journalEntryId"].as_i64().unwrap()).await;
    assert!(
        e.iter().any(|x| x.0 == produit_frais && x.2 == dec!(20)),
        "{e:?}"
    );
    assert!(
        e.iter()
            .any(|x| x.0 == m.c.tva_due && x.2 == dec!(8.10) && x.6 == Some(dec!(100))),
        "{e:?}"
    );
    assert!(restes(&m, id).await.est_nul());
}

/// M-2 — les refus du transfert au **groupe** : un membre au différé incohérent
/// (`VAT_DEFERRED_BALANCE_INCONSISTENT`) ; la TVA due égale à la créance d'un
/// membre (`SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`, `role: vat_payable`) ; la
/// requête reste en `200`, rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn m2_les_refus_du_transfert_au_groupe(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let (a, _) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let (b, _) = facture(&m, "2027-03-11", vec![ligne(m.normal, "50", "8.1")]).await;
    // 108.10 + 54.05.
    let t = transaction(&m, "162.15", "2027-04-01").await;
    // Différé incohérent : la ligne différée de `b` sur un compte d'impôt
    // préalable différé.
    let recup = compte(&pool, cid, "1171", "Asset", "VatRecoverableDeferred").await;
    let vente_b: i64 = sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(b)
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE journal_entry_lines SET account_id = ? WHERE entry_id = ? \
         AND vat_role = 'tax_deferred'",
    )
    .bind(recup)
    .bind(vente_b)
    .execute(&pool)
    .await
    .unwrap();
    let e = empreinte(&m).await;
    let r = grouper(&m, t, &[a, b], None).await;
    assert_eq!(
        r["failed"][0]["errorCode"], "VAT_DEFERRED_BALANCE_INCONSISTENT",
        "{r}"
    );
    assert_eq!(r["failed"][0]["details"]["invoiceId"], b, "{r}");
    assert_eq!(r["failed"][0]["details"]["reason"], "wrong_side");
    assert_eq!(empreinte(&m).await, e);
    sqlx::query(
        "UPDATE journal_entry_lines SET account_id = ? WHERE entry_id = ? \
         AND vat_role = 'tax_deferred'",
    )
    .bind(m.dif)
    .bind(vente_b)
    .execute(&pool)
    .await
    .unwrap();
    // La TVA due égale à la créance des membres.
    let creance = m.c.seeded.accounts["1100"];
    sqlx::query("UPDATE accounts SET role = NULL WHERE id = ?")
        .bind(m.c.tva_due)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET account_type = 'Liability', role = 'VatPayable' WHERE id = ?")
        .bind(creance)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(creance)
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let r = grouper(&m, t, &[a, b], None).await;
    assert_eq!(
        r["failed"][0]["errorCode"], "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT",
        "{r}"
    );
    assert_eq!(r["failed"][0]["details"]["role"], "vat_payable", "{r}");
    assert_eq!(r["failed"][0]["details"]["claim"], "receivable", "{r}");
    assert_eq!(empreinte(&m).await, e);
}

/// AC-14 en intégration, M-1 — une facture de 2023 (année en reçu) à 7,7 % réglée
/// en 2024 (année en convenu, taux du jour 8,1 %) : le formulaire de 2024 la classe
/// au taux ancien sans `RATE_OF_OTHER_PERIOD`, et la concordance ne voit aucun
/// écart base × taux (le groupe de transfert est traité comme une
/// contre-passation). Mutation M-1 : sans le marqueur de la concordance, écart.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac14_une_facture_ancienne_reglee_sous_le_nouveau_taux(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, v) = facture(&m, "2023-11-10", vec![ligne(m.normal, "100", "7.7")]).await;
    regle(&m, id, "107.70", "2024-02-10", &v).await;
    let (s, f) = get(&m.c, "/api/v1/vat-periods/2024/1/form").await;
    assert_eq!(s, 200, "{f}");
    let warnings = f["warnings"].as_array().unwrap();
    assert!(
        !warnings.iter().any(|w| w["code"]
            .as_str()
            .unwrap_or("")
            .contains("RATE_OF_OTHER_PERIOD")),
        "{f}"
    );
    let par_taux = f["suppliesPerRate"].as_array().unwrap();
    assert!(
        par_taux.iter().any(|l| dec_de(&l["rate"]) == dec!(7.7)
            && dec_de(&l["tax"]) == dec!(7.70)
            && dec_de(&l["base"]) == dec!(100)),
        "chiffre et taux anciens : {f}"
    );
    // Revue de code P2 (L-P2-4) — la base comptée une seule fois : le chiffre
    // d'affaires de la période est la base de la facture, rien de plus.
    let ch200 = f["figures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["box"] == 200)
        .map(|x| dec_de(&x["amount"]))
        .unwrap();
    assert_eq!(ch200, dec!(100), "{f}");
    let (s, c) = get(&m.c, "/api/v1/vat-periods/2024/1/concordance").await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(c["status"], "balanced", "{c}");
}

/// A-5 (constat) — une facture d'un ancien taux réglée en quatre règlements
/// partiels : le différé est soldé au centime, la somme des impôts transférés est
/// la TVA de la facture, et, l'écart d'arrondi du dernier restant sous un centime
/// ici, les quatre groupes sont classés au taux ancien (concordance équilibrée).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn a5_quatre_reglements_partiels(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, mut v) = facture(&m, "2023-11-10", vec![ligne(m.normal, "100", "7.7")]).await;
    for (montant, le) in [
        ("26.93", "2024-01-10"),
        ("26.93", "2024-01-20"),
        ("26.93", "2024-02-10"),
        ("26.91", "2024-03-10"),
    ] {
        let r = regle(&m, id, montant, le, &v).await;
        v = r["invoice"]["version"].clone();
    }
    assert_eq!(solde(&m, m.dif).await, Z);
    assert_eq!(solde(&m, m.c.tva_due).await, dec!(-7.70));
    let (_, f) = get(&m.c, "/api/v1/vat-periods/2024/1/form").await;
    let impot: Decimal = f["suppliesPerRate"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| dec_de(&l["rate"]) == dec!(7.7))
        .map(|l| dec_de(&l["tax"]))
        .sum();
    assert_eq!(impot, dec!(7.70), "{f}");
    let (_, c) = get(&m.c, "/api/v1/vat-periods/2024/1/concordance").await;
    assert_eq!(c["status"], "balanced", "{c}");
}

/// L-5 — S3 d'une facture en **convenu** : l'écriture et l'audit d'avant (AC-7) ;
/// et le **dé-rapprochement d'une facture seule** (D1 par
/// `reconciliation_cancel`) d'une facture différée ramène son reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l5_s3_convenu_et_de_rapprochement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (conv, _) = facture(&m, "2026-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let t = transaction(&m, "108.10", "2026-03-20").await;
    let b = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t, "invoiceId": conv }),
    )
    .await;
    assert!(b["failed"].as_array().unwrap().is_empty(), "{b}");
    let e = lignes(&pool, b["accepted"][0]["journalEntryId"].as_i64().unwrap()).await;
    assert_eq!(e.len(), 2, "{e:?}");
    assert!(e.iter().all(|x| x.3.is_none()));
    assert!(
        trace(&pool, "reconciliation.accepted", t)
            .await
            .get("vat_transfer")
            .is_none()
    );
    let (id, _) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let avant = restes(&m, id).await;
    let t2 = transaction(&m, "54.05", "2027-03-20").await;
    let b = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t2, "invoiceId": id }),
    )
    .await;
    assert!(b["failed"].as_array().unwrap().is_empty(), "{b}");
    assert_ne!(restes(&m, id).await, avant);
    let (s, c) = post(
        &m.c,
        &format!("/api/v1/reconciliation/transactions/{t2}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{c}");
    assert_eq!(
        restes(&m, id).await,
        avant,
        "reste d'avant le rapprochement"
    );
}

/// L-4 (AC-21) — une écriture d'une **autre société** rattachée à la facture ne
/// compte jamais dans les restes (lecture bornée par `je.company_id`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l4_une_ecriture_d_une_autre_societe_ne_compte_pas(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2027-03-10", vec![ligne(m.normal, "100", "8.1")]).await;
    let avant = restes(&m, id).await;
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) VALUES ('Autre société fictive', 'Rue 1', 'Independant', 'FR', \
         'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let e: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 99999, '2027-04-01', 'OD', 'Écriture étrangère') \
         RETURNING id",
    )
    .bind(autre)
    .bind(m.c.seeded.fiscal_year_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group) VALUES (?, ?, 1, 5, 0, ?, 'tax_deferred', 1)",
    )
    .bind(e)
    .bind(m.dif)
    .bind(m.normal)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, amount, \
         settled_on, settlement_type, settlement_account_id) \
         VALUES (?, ?, ?, 1, '2027-04-01', 'internal_account', ?)",
    )
    .bind(m.c.seeded.company_id)
    .bind(id)
    .bind(e)
    .bind(m.c.seeded.accounts["1000"])
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(restes(&m, id).await, avant);
}

/// Une facture en attente (2027) rapprochée à une date de 2028 passée en TDFN,
/// seule ou dans un groupe : refus **par proposition**, code du contrôle et raison
/// `deferred_document`, jamais `DATABASE_ERROR` ; rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_rapprochement_en_tdfn_d_une_facture_en_attente(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (a, version) = facture(&m, "2027-12-15", vec![ligne(m.normal, "100", "8.1")]).await;
    let (b, _) = facture(&m, "2027-12-16", vec![ligne(m.normal, "50", "8.1")]).await;
    codes_imposables_en_effective_seule(&pool, m.c.seeded.company_id).await;
    passer_en_tdfn(&pool, m.c.seeded.company_id, 2028).await;
    let seule = transaction(&m, "108.10", "2028-01-10").await;
    let deux = transaction(&m, "162.15", "2028-01-11").await;
    let e = empreinte(&m).await;
    let unitaire = json!({ "type": "invoice", "bankTransactionId": seule, "invoiceId": a });
    for r in [
        accepter(&m, unitaire).await,
        grouper(&m, deux, &[a, b], None).await,
    ] {
        let f = &r["failed"][0];
        assert_eq!(f["errorCode"], "VAT_CODE_NOT_VALID_FOR_METHOD", "{r}");
        assert_eq!(f["details"]["reason"], "deferred_document", "{r}");
    }
    // Les frais bancaires font naître la TVA du reste : refusés de même.
    let (s, r) = solder(&m, a, "bank_fees", "2028-01-10", &version).await;
    assert_eq!(
        (s, code_erreur(&r)),
        (400, "VAT_CODE_NOT_VALID_FOR_METHOD"),
        "{r}"
    );
    assert_eq!(r["error"]["details"]["reason"], "deferred_document", "{r}");
    assert_eq!(empreinte(&m).await, e);
}

/// Story 116-1 (#223) — en contre-prestations reçues, un loyer **exonéré codé** payé
/// d'avance se règle, et reclasse sa base à la date du **paiement**, sans aucun impôt ; un
/// loyer imposable garde le jour de tolérance, jugé sur son code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_exonere_code_anticipe_en_contre_prestations_recues(pool: MySqlPool) {
    let m = monter(&pool).await;
    let exonere = code(
        &pool,
        m.c.seeded.company_id,
        ("LE", "CH"),
        "sale",
        Some(230),
        None,
    )
    .await;
    let (id, v) = facture(&m, "2027-05-01", vec![ligne(exonere, "1500", "0")]).await;
    loyer::en_loyer(&pool, id).await;
    let r = regle(&m, id, "1500.00", "2027-04-26", &v).await;
    let (date, bases, impots): (NaiveDate, Decimal, i64) = sqlx::query_as(
        "SELECT e.entry_date, \
                SUM(IF(l.vat_role = 'base' AND l.vat_code_id = ?, l.credit - l.debit, 0)), \
                CAST(SUM(l.vat_role IN ('tax', 'tax_deferred')) AS SIGNED) \
         FROM journal_entries e JOIN journal_entry_lines l ON l.entry_id = e.id \
         WHERE e.id = ? GROUP BY e.id, e.entry_date",
    )
    .bind(exonere)
    .bind(je(&r))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((date, bases), (d(2027, 4, 26), dec!(1500.00)));
    assert_eq!(impots, 0, "aucun impôt");
    assert!(restes(&m, id).await.est_nul());

    let (id, v) = facture(&m, "2027-06-01", vec![ligne(m.normal, "1500", "8.1")]).await;
    loyer::en_loyer(&pool, id).await;
    let avant = empreinte(&m).await;
    let (s, b) = regler(&m, id, "1621.50", "2027-05-26", &v).await;
    assert_eq!(s, 400, "{b}");
    assert_eq!(empreinte(&m).await, avant);
}

#[path = "../../kesh-db/tests/support/loyer.rs"]
mod loyer;

/// Story 116-2a (#223, AC-4) — en contre-prestations reçues, un loyer imposable payé en
/// moins, accepté au rapprochement, transfère la TVA au prorata du seul montant payé ; le
/// reste garde la sienne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_imposable_paye_en_moins_transfere_au_prorata(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2027-04-01", vec![ligne(m.normal, "1000", "8.1")]).await;
    loyer::en_loyer(&pool, id).await;
    let t = transaction(&m, "540.50", "2027-04-05").await;
    let b = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t, "invoiceId": id }),
    )
    .await;
    assert!(b["failed"].as_array().unwrap().is_empty(), "{b}");
    let entry = b["accepted"][0]["journalEntryId"].as_i64().unwrap();
    assert_eq!(
        lignes(&pool, entry).await[2..],
        [
            l(
                m.dif,
                dec!(40.50),
                Z,
                Some((m.normal, "tax_deferred", 1, Some(dec!(500.00))))
            ),
            l(
                m.c.tva_due,
                Z,
                dec!(40.50),
                Some((m.normal, "tax", 1, Some(dec!(500.00))))
            ),
        ]
    );
    assert!(!restes(&m, id).await.est_nul(), "le reste garde sa TVA");
}

/// Story 116-2a (AC-4) — en contre-prestations convenues, l'impôt est dû depuis la facture :
/// le même loyer payé en moins n'écrit que la banque et la créance.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_imposable_paye_en_moins_en_convenues_sans_ligne_de_tva(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2026-04-01", vec![ligne(m.normal, "1000", "8.1")]).await;
    loyer::en_loyer(&pool, id).await;
    let due = solde(&m, m.c.tva_due).await;
    let t = transaction(&m, "540.50", "2026-04-05").await;
    let b = accepter(
        &m,
        json!({ "type": "invoice", "bankTransactionId": t, "invoiceId": id }),
    )
    .await;
    assert!(b["failed"].as_array().unwrap().is_empty(), "{b}");
    let entry = b["accepted"][0]["journalEntryId"].as_i64().unwrap();
    assert_eq!(
        lignes(&pool, entry).await,
        [
            l(m.banque, dec!(540.50), Z, None),
            l(m.c.seeded.accounts["1100"], Z, dec!(540.50), None),
        ]
    );
    assert_eq!(solde(&m, m.c.tva_due).await, due, "la TVA due ne bouge pas");
}

/// Story 116-2a (AC-7) — trois centimes abandonnés sur un loyer imposable : la TVA n'est pas
/// corrigée. En convenues, aucune ligne ; en reçues, l'impôt entier se transfère, comme si
/// le loyer avait été payé en entier.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn loyer_imposable_trois_centimes_abandonnes_sans_correction(pool: MySqlPool) {
    let m = monter(&pool).await;
    let arrondi: i64 = sqlx::query_scalar(
        "SELECT default_rounding_account_id FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(m.c.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    for (annee, recues) in [(2026, false), (2027, true)] {
        let (id, _) = facture(
            &m,
            &format!("{annee}-04-01"),
            vec![ligne(m.normal, "1000", "8.1")],
        )
        .await;
        loyer::en_loyer(&pool, id).await;
        let t = transaction(&m, "1080.97", &format!("{annee}-04-05")).await;
        let b = accepter(
            &m,
            json!({ "type": "invoice_group", "bankTransactionId": t, "invoiceIds": [id],
                    "differenceAccountId": arrondi }),
        )
        .await;
        assert!(b["failed"].as_array().unwrap().is_empty(), "{b}");
        let entry = b["accepted"][0]["journalEntryId"].as_i64().unwrap();
        let mut attendues = vec![
            l(m.banque, dec!(1080.97), Z, None),
            l(m.c.seeded.accounts["1100"], Z, dec!(1081.00), None),
            l(arrondi, dec!(0.03), Z, None),
        ];
        if recues {
            let base = Some(dec!(1000.00));
            attendues.extend([
                l(
                    m.dif,
                    dec!(81.00),
                    Z,
                    Some((m.normal, "tax_deferred", 1, base)),
                ),
                l(
                    m.c.tva_due,
                    Z,
                    dec!(81.00),
                    Some((m.normal, "tax", 1, base)),
                ),
            ]);
        }
        assert_eq!(lignes(&pool, entry).await, attendues, "{annee}");
    }
}
