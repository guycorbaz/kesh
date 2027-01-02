//! Story 87-2b — le **transfert** de l'impôt préalable différé au paiement d'une
//! facture fournisseur écrite en contre-prestations reçues, par HTTP (tests
//! d'intégration prescrits) : la fiche, la confirmation d'un lot pain.001, le
//! rapprochement et le paiement groupé (P1, P2) ; leurs annulations (C1, C2) et
//! l'annulation de la facture payée, refusée (C3, AC-9) ; la pièce en convenu
//! inchangée ; les refus (différé incohérent, comptes de TVA absents, retypés ou
//! égaux au compte créanciers, période déposée) ; l'audit `vatTransfer` ; le
//! formulaire, par la fonction pure ; la lecture multi-société.
//!
//! Les pièces différées se montent par la validation de 87-1a (année 2027 réglée
//! en contre-prestations reçues ; 2026 en convenu). Patron : `vat_transfert_client_e2e.rs`
//! (87-2a), helpers communs dans `common::tva`. Codes créés par genre, chiffre et
//! catégorie (jamais par un nom du jeu suisse). Fixtures fictives. Pré-requis :
//! MariaDB démarré.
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
    /// Achat au taux normal (chiffre 400), entièrement déductible.
    achat: i64,
    /// Achat au taux réduit, déductible à 50 %.
    achat_50: i64,
    /// Achat sans impôt préalable (sans catégorie ni chiffre, 85-7a C-0-17).
    sans_ip: i64,
    /// Acquisition au taux normal (art. 45 LTVA).
    acq: i64,
    fournisseur: i64,
    /// Le compte de charge `4000`.
    charge: i64,
    /// Le compte créanciers `2000`.
    creanciers: i64,
    /// Le compte différé `VatRecoverableDeferred`.
    ip_dif: i64,
    /// Le compte différé `VatPayableDeferred` (acquisitions).
    due_dif: i64,
    /// Le compte de l'écart d'un groupe (charge).
    frais: i64,
    /// Le compte du grand livre lié au compte bancaire.
    banque: i64,
    /// Le compte bancaire.
    bank: i64,
}

/// Inscrite dès 2024 ; 2026 en convenu, 2027 en reçu ; TVA due `2200`, impôt
/// préalable `1170`, créanciers `2000` désignés ; comptes différés `1171` et
/// `2201` ; un compte bancaire lié à `1020`, IBAN valide (lots pain.001).
async fn monter(pool: &MySqlPool) -> M {
    let c = setup(pool).await;
    let cid = c.seeded.company_id;
    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, cid)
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
        ],
    )
    .await;
    let creanciers = c.seeded.accounts["2000"];
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_vat_recoverable_account_id = ?, default_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(c.impot_prealable)
    .bind(creanciers)
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    let achat = code(
        pool,
        cid,
        ("AN", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let achat_50 = code(
        pool,
        cid,
        ("AR", "CH"),
        "purchase",
        Some(400),
        Some("reduced"),
    )
    .await;
    sqlx::query("UPDATE vat_codes SET deductible_pct = 50 WHERE id = ?")
        .bind(achat_50)
        .execute(pool)
        .await
        .unwrap();
    let sans_ip = code(pool, cid, ("SI", "CH"), "purchase", None, None).await;
    let acq = code(
        pool,
        cid,
        ("Q1", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    let fournisseur: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Fournisseur fictif SA', FALSE, TRUE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    let ip_dif = compte(pool, cid, "1171", "Asset", "VatRecoverableDeferred").await;
    let due_dif = compte(pool, cid, "2201", "Liability", "VatPayableDeferred").await;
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
    let frais = simple("6945", "Expense").await;
    let banque = simple("1020", "Asset").await;
    let bank = bank_accounts::create(
        pool,
        NewBankAccount {
            company_id: cid,
            bank_name: "Banque fictive".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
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
    let charge = c.seeded.accounts["4000"];
    M {
        c,
        achat,
        achat_50,
        sans_ip,
        acq,
        fournisseur,
        charge,
        creanciers,
        ip_dif,
        due_dif,
        frais,
        banque,
        bank,
    }
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

async fn sql(m: &M, requete: &str, id: Option<i64>) {
    sqlx::query(sqlx::AssertSqlSafe(requete))
        .bind(id)
        .bind(m.c.seeded.company_id)
        .execute(&m.c.pool)
        .await
        .unwrap();
}

/// Désigne (ou vide) le compte d'impôt préalable des réglages.
async fn reglage_ip(m: &M, compte: Option<i64>) {
    sql(
        m,
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ? \
         WHERE company_id = ?",
        compte,
    )
    .await;
}

/// Désigne (ou vide) le compte de TVA due des réglages.
async fn reglage_due(m: &M, compte: Option<i64>) {
    sql(
        m,
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
        compte,
    )
    .await;
}

fn achat(m: &M, prix: &str, taux: &str, code: i64) -> Value {
    json!({ "description": "Fourniture", "quantity": "1", "unitPrice": prix,
        "vatRate": taux, "expenseAccountId": m.charge, "vatCodeId": code })
}

/// Une facture fournisseur créée et validée (IBAN du créancier posé, pour les
/// lots) ; rend `(id, écriture d'achat)`.
async fn facture(m: &M, date: &str, lignes: Vec<Value>) -> (i64, i64) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let (s, b) = post(
        &m.c,
        "/api/v1/supplier-invoices",
        json!({ "contactId": m.fournisseur, "supplierInvoiceNumber": format!("R{n}"),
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
    sqlx::query("UPDATE supplier_invoices SET creditor_iban = ? WHERE id = ?")
        .bind("CH5604835012345678009")
        .bind(id)
        .execute(&m.c.pool)
        .await
        .unwrap();
    (id, v["purchaseJournalEntryId"].as_i64().unwrap())
}

/// Le paiement par la fiche (compte interne `1000`) ; rend `(statut, corps)`.
async fn payer(m: &M, id: i64, le: &str) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id}/pay"),
        json!({ "settlementType": "internal_account",
            "accountId": m.c.seeded.accounts["1000"], "paymentDate": le }),
    )
    .await
}

async fn paye(m: &M, id: i64, le: &str) {
    let (s, b) = payer(m, id, le).await;
    assert_eq!(s, 200, "paiement : {b}");
}

/// L'écriture de paiement de la facture `id`.
async fn paiement(m: &M, id: i64) -> i64 {
    sqlx::query_scalar::<_, Option<i64>>(
        "SELECT settlement_journal_entry_id FROM supplier_invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&m.c.pool)
    .await
    .unwrap()
    .expect("écriture de paiement")
}

async fn statut(m: &M, id: i64) -> String {
    sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
        .bind(id)
        .fetch_one(&m.c.pool)
        .await
        .unwrap()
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

/// Les restes différés d'une facture fournisseur, lus par le dépôt.
async fn restes(m: &M, id: i64) -> RestesDifferes {
    let mut conn = m.c.pool.acquire().await.unwrap();
    restes_de_la_piece_in_tx(
        &mut conn,
        m.c.seeded.company_id,
        PieceRef::SupplierInvoice(id),
    )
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

/// Le nombre d'écritures, de traces et de factures payées : ce qu'un refus
/// n'écrit pas.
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
        n("SELECT COUNT(*) FROM audit_log").await,
        n("SELECT COUNT(*) FROM supplier_invoices WHERE status = 'paid'").await,
    )
}

/// Une transaction bancaire `pending` de `montant` (négatif : une sortie).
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
            file_hash: format!("{:064x}", n + 1000),
            source_format: BankImportSourceFormat::Camt053V04,
            statement_id: Some(format!("F87-{n}")),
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
            details: "Paiement".into(),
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

fn unitaire(t: i64, id: i64) -> Value {
    json!({ "type": "supplier_invoice", "bankTransactionId": t, "supplierInvoiceId": id })
}

fn groupe(t: i64, ids: &[i64], ecart: Option<i64>) -> Value {
    let mut p = json!({ "type": "supplier_invoice_group", "bankTransactionId": t,
        "supplierInvoiceIds": ids });
    if let Some(c) = ecart {
        p["differenceAccountId"] = json!(c);
    }
    p
}

/// Le refus unique d'une proposition.
fn refus_unique(b: &Value) -> &Value {
    assert!(b["accepted"].as_array().unwrap().is_empty(), "{b}");
    &b["failed"][0]
}

/// Un lot pain.001 des factures `ids` ; rend son identifiant.
async fn lot(m: &M, ids: &[i64]) -> i64 {
    let (s, r) = post(
        &m.c,
        "/api/v1/payment-batches",
        json!({ "bankAccountId": m.bank, "requestedExecutionDate": "2027-04-12",
            "supplierInvoiceIds": ids }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert!(r["failed"].as_array().is_none_or(|f| f.is_empty()), "{r}");
    r["batch"]["id"].as_i64().unwrap()
}

async fn confirmer(m: &M, lot: i64, le: &str) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/payment-batches/{lot}/confirm"),
        json!({ "paymentDate": le }),
    )
    .await
}

async fn annuler_facture(m: &M, id: i64) -> (u16, Value) {
    post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id}/cancel"),
        json!({}),
    )
    .await
}

/// La vue de la fiche : `(cancellable, cancelBlockedBy)`.
async fn motif(m: &M, id: i64) -> (Value, Value) {
    let (s, v) = get(&m.c, &format!("/api/v1/supplier-invoices/{id}")).await;
    assert_eq!(s, 200, "{v}");
    (v["cancellable"].clone(), v["cancelBlockedBy"].clone())
}

const PAYEE_AVEC_TRANSFERT: &str = "SUPPLIER_INVOICE_PAID_WITH_VAT_TRANSFER";

// ---------------------------------------------------------------------------
// P1 — la fiche, C1, C3
// ---------------------------------------------------------------------------

/// P1 par la fiche (AC-2, AC-3, AC-5, AC-11) : deux codes, dont un déductible à
/// 50 % — lignes exactes, seule la part déductible transférée (mutation M1),
/// différé de la pièce nul, restes de la facture payée inchangés (C-2b-9),
/// `vatTransfer` à l'audit. Puis C3 refusée (AC-9, M2, M7), rien d'écrit ; C1
/// rétablit le différé ; C1 puis C3 admis, compte différé et impôt préalable à
/// zéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p1_fiche_transfere_la_part_deductible_puis_c1_c3(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    // 100 à 8,1 % (8.10) ; 200 à 2,6 % (5.20, dont 2.60 déductibles) : TTC 313.30.
    let (id, _) = facture(
        &m,
        "2027-03-10",
        vec![
            achat(&m, "100", "8.1", m.achat),
            achat(&m, "200", "2.6", m.achat_50),
        ],
    )
    .await;
    assert_eq!(solde(&m, m.ip_dif).await, dec!(10.70));
    let avant = restes(&m, id).await;
    assert!(avant.a_un_reste(), "{avant:?}");
    paye(&m, id, "2027-04-10").await;
    assert_eq!(
        lignes(&pool, paiement(&m, id).await).await,
        vec![
            l(m.creanciers, dec!(313.30), Z, None),
            l(a["1000"], Z, dec!(313.30), None),
            l(
                m.ip_dif,
                Z,
                dec!(8.10),
                Some((m.achat, "tax_deferred", 1, Some(dec!(100))))
            ),
            l(
                m.c.impot_prealable,
                dec!(8.10),
                Z,
                Some((m.achat, "tax", 1, Some(dec!(100))))
            ),
            l(
                m.ip_dif,
                Z,
                dec!(2.60),
                Some((m.achat_50, "tax_deferred", 2, Some(dec!(200))))
            ),
            l(
                m.c.impot_prealable,
                dec!(2.60),
                Z,
                Some((m.achat_50, "tax", 2, Some(dec!(200))))
            ),
        ]
    );
    assert_eq!(
        solde(&m, m.ip_dif).await,
        Z,
        "le différé de la pièce est nul"
    );
    assert_eq!(solde(&m, m.c.impot_prealable).await, dec!(10.70));
    assert_eq!(
        restes(&m, id).await,
        avant,
        "les restes excluent le paiement"
    );
    let audit = trace(&pool, "supplier_invoice.paid", id).await;
    let vt = audit["vatTransfer"].as_array().expect("vatTransfer");
    assert_eq!(vt.len(), 2, "{audit}");
    assert_eq!(vt[0]["vatCodeId"], json!(m.achat));
    assert_eq!(vt[0]["kind"], "transfer");
    assert_eq!(vt[0]["deferredAccountId"], json!(m.ip_dif));
    assert_eq!(vt[0]["vatAccountId"], json!(m.c.impot_prealable));
    assert_eq!(dec_de(&vt[1]["tax"]), dec!(2.60));
    // C3 payée : annoncée puis refusée, rien d'écrit.
    assert_eq!(
        motif(&m, id).await,
        (json!(false), json!(PAYEE_AVEC_TRANSFERT))
    );
    let e = empreinte(&m).await;
    let (s, b) = annuler_facture(&m, id).await;
    assert_eq!((s, code_erreur(&b)), (409, PAYEE_AVEC_TRANSFERT), "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("annulez d'abord ce paiement"),
        "{b}"
    );
    assert_eq!(empreinte(&m).await, e);
    // C1 : l'annulation du paiement rétablit le différé de la pièce.
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{id}/settlement/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(solde(&m, m.ip_dif).await, dec!(10.70));
    assert_eq!(solde(&m, m.c.impot_prealable).await, Z);
    // C1 puis C3 : admis, tout revient à zéro.
    assert_eq!(motif(&m, id).await.1, Value::Null);
    let (s, b) = annuler_facture(&m, id).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(solde(&m, m.ip_dif).await, Z);
    assert_eq!(solde(&m, m.c.impot_prealable).await, Z);
}

/// La pièce en convenu (AC-4) : paiement à deux lignes, audit sans `vatTransfer`,
/// annulation de la facture payée admise (paiement détaché, comme avant) ; C3
/// d'une facture ouverte en reçu : la contre-passation de l'achat seule.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn convenu_inchange_et_c3_d_une_facture_ouverte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let (id, _) = facture(&m, "2026-11-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    paye(&m, id, "2027-04-10").await;
    assert_eq!(
        lignes(&pool, paiement(&m, id).await).await,
        vec![
            l(m.creanciers, dec!(108.10), Z, None),
            l(a["1000"], Z, dec!(108.10), None),
        ]
    );
    assert!(
        trace(&pool, "supplier_invoice.paid", id)
            .await
            .get("vatTransfer")
            .is_none()
    );
    assert_eq!(motif(&m, id).await.1, Value::Null);
    let (s, b) = annuler_facture(&m, id).await;
    assert_eq!(s, 200, "{b}");
    let detache: Option<i64> = sqlx::query_scalar(
        "SELECT settlement_journal_entry_id FROM supplier_invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(detache, None, "paiement détaché");
    // C3 d'une facture ouverte en reçu.
    let (ouverte, achat_id) =
        facture(&m, "2027-03-12", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let (s, b) = annuler_facture(&m, ouverte).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(solde(&m, m.ip_dif).await, Z);
    let n: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(achat_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(n, 1);
}

/// La TVA d'importation (base déclarée) n'est jamais différée (C-0-23) : son
/// paiement ne transfère rien, l'annulation de la facture payée reste admise. La
/// fiche prescrivait « base transférée = base déclarée » : sans objet depuis
/// C-0-23.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_tva_d_importation_ne_se_transfere_pas(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut importation = achat(&m, "40", "0", m.achat);
    importation["declaredBaseAmount"] = json!("500.00");
    let (id, _) = facture(&m, "2027-03-10", vec![importation]).await;
    assert!(restes(&m, id).await.est_vide());
    paye(&m, id, "2027-04-10").await;
    assert_eq!(lignes(&pool, paiement(&m, id).await).await.len(), 2);
    assert_eq!(motif(&m, id).await.1, Value::Null);
}

/// Un achat dont tous les codes sont sans impôt (AC-7, AC-9) : sans compte
/// d'impôt préalable désigné, le paiement est admis et n'écrit que le
/// reclassement `base_deferred` → `base` ; l'annulation de la facture payée est
/// refusée (mutation M6 : critère lu sur une ligne `tax_deferred` du paiement).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sans_impot_reclassement_seul_et_annulation_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let (id, _) = facture(&m, "2027-03-10", vec![achat(&m, "100", "0", m.sans_ip)]).await;
    reglage_ip(&m, None).await;
    paye(&m, id, "2027-04-10").await;
    assert_eq!(
        lignes(&pool, paiement(&m, id).await).await,
        vec![
            l(m.creanciers, dec!(100), Z, None),
            l(a["1000"], Z, dec!(100), None),
            l(
                m.charge,
                Z,
                dec!(100),
                Some((m.sans_ip, "base_deferred", 1, None))
            ),
            l(m.charge, dec!(100), Z, Some((m.sans_ip, "base", 1, None))),
        ]
    );
    let audit = trace(&pool, "supplier_invoice.paid", id).await;
    assert_eq!(audit["vatTransfer"][0]["kind"], "reclass", "{audit}");
    assert_eq!(audit["vatTransfer"][0]["accountId"], json!(m.charge));
    let (s, b) = annuler_facture(&m, id).await;
    assert_eq!((s, code_erreur(&b)), (409, PAYEE_AVEC_TRANSFERT), "{b}");
}

/// Une facture dont les lignes différées se compensent (montage par SQL de ce
/// qu'écrirait une transition reçu → convenu, 87-3a) : payée sans transfert ni
/// compte d'impôt préalable désigné (AC-4), audit sans `vatTransfer`, et le
/// motif AC-9 n'est pas rendu (mutation M9 : « restes non vides »).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn restes_nuls_aucun_transfert_ni_motif(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, achat_id) = facture(&m, "2027-03-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let ordre: i32 = sqlx::query_scalar(
        "SELECT CAST(MAX(line_order) AS SIGNED) FROM journal_entry_lines WHERE entry_id = ?",
    )
    .bind(achat_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    // La forme d'un transfert d'un code imposé : `tax_deferred` à base déclarée
    // (la base différée se solde par cette base déclarée), et `tax`.
    for (k, (compte, debit, credit, role, base)) in [
        (m.ip_dif, Z, dec!(8.10), "tax_deferred", Some(dec!(100))),
        (m.c.impot_prealable, dec!(8.10), Z, "tax", Some(dec!(100))),
    ]
    .into_iter()
    .enumerate()
    {
        let groupe = 98;
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
             vat_code_id, vat_role, vat_group, vat_base_amount) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(achat_id)
        .bind(compte)
        .bind(ordre + 1 + k as i32)
        .bind(debit)
        .bind(credit)
        .bind(m.achat)
        .bind(role)
        .bind(groupe)
        .bind(base)
        .execute(&pool)
        .await
        .unwrap();
    }
    let r = restes(&m, id).await;
    assert!(r.est_nul(), "{r:?}");
    reglage_ip(&m, None).await;
    paye(&m, id, "2027-04-10").await;
    assert_eq!(lignes(&pool, paiement(&m, id).await).await.len(), 2);
    assert!(
        trace(&pool, "supplier_invoice.paid", id)
            .await
            .get("vatTransfer")
            .is_none()
    );
    assert_ne!(motif(&m, id).await.1, json!(PAYEE_AVEC_TRANSFERT));
}

// ---------------------------------------------------------------------------
// P1 — le lot pain.001
// ---------------------------------------------------------------------------

/// P1 par `confirm_batch` (AC-8) : un lot de deux factures (une en reçu, une en
/// convenu) — seule la différée porte un transfert ; puis un lot dont la seconde
/// facture différée est incohérente → lot entier refusé (`409
/// VAT_DEFERRED_BALANCE_INCONSISTENT`, la facture nommée), rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p1_le_lot_atomique(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (recu, _) = facture(&m, "2027-03-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let (conv, _) = facture(&m, "2026-11-10", vec![achat(&m, "50", "8.1", m.achat)]).await;
    let n = lot(&m, &[recu, conv]).await;
    let (s, b) = confirmer(&m, n, "2027-04-15").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(lignes(&pool, paiement(&m, recu).await).await.len(), 4);
    assert_eq!(lignes(&pool, paiement(&m, conv).await).await.len(), 2);
    assert_eq!(solde(&m, m.ip_dif).await, Z);
    // Un second lot, la seconde facture différée rendue incohérente (sa base
    // différée recodée en `base` : impôt sans base au dernier paiement).
    let (conv2, _) = facture(&m, "2026-11-11", vec![achat(&m, "20", "8.1", m.achat)]).await;
    let (bad, bad_achat) = facture(&m, "2027-03-11", vec![achat(&m, "80", "8.1", m.achat)]).await;
    let n2 = lot(&m, &[conv2, bad]).await;
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_role = 'base' \
         WHERE entry_id = ? AND vat_role = 'base_deferred'",
    )
    .bind(bad_achat)
    .execute(&pool)
    .await
    .unwrap();
    let e = empreinte(&m).await;
    let (s, b) = confirmer(&m, n2, "2027-04-15").await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_DEFERRED_BALANCE_INCONSISTENT"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["supplierInvoiceId"], json!(bad));
    assert_eq!(b["error"]["details"]["reason"], "tax_without_base");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("facture fournisseur"),
        "{b}"
    );
    assert_eq!(empreinte(&m).await, e, "rien d'écrit");
    assert_eq!(statut(&m, conv2).await, "open");
    assert_eq!(statut(&m, bad).await, "open");
}

// ---------------------------------------------------------------------------
// P1 — le rapprochement
// ---------------------------------------------------------------------------

/// P1 par le rapprochement (AC-8, AC-10) : le transfert écrit ; puis les refus,
/// par proposition (`200`, `failed[]`) : compte d'impôt préalable non désigné →
/// `CONFIGURATION_REQUIRED` et non `BANK_ACCOUNT_NOT_CONFIGURED` (mutation M8) ;
/// retypé → `DESIGNATED_ACCOUNT_WRONG_TYPE` ; différé incohérent →
/// `VAT_DEFERRED_BALANCE_INCONSISTENT` ; rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p1_le_rapprochement_et_ses_refus(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2027-03-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let t = transaction(&m, "-108.10", "2027-04-10").await;
    let r = accepter(&m, unitaire(t, id)).await;
    assert!(r["failed"].as_array().unwrap().is_empty(), "{r}");
    let ecriture = lignes(&pool, paiement(&m, id).await).await;
    assert_eq!(ecriture.len(), 4, "{ecriture:?}");
    assert_eq!(ecriture[2].4.as_deref(), Some("tax_deferred"));
    assert_eq!(ecriture[3].0, m.c.impot_prealable);
    assert_eq!(solde(&m, m.ip_dif).await, Z);
    // Les refus.
    let (b, _) = facture(&m, "2027-03-11", vec![achat(&m, "100", "8.1", m.achat)]).await;
    reglage_ip(&m, None).await;
    let t2 = transaction(&m, "-108.10", "2027-04-11").await;
    let e = empreinte(&m).await;
    let r = accepter(&m, unitaire(t2, b)).await;
    let f = refus_unique(&r);
    assert_eq!(f["errorCode"], "CONFIGURATION_REQUIRED", "{r}");
    assert_eq!(f["details"]["role"], "VatRecoverable");
    assert_eq!(f["details"]["context"], "vat_transfer");
    reglage_ip(&m, Some(m.c.tva_due)).await;
    let r = accepter(&m, unitaire(t2, b)).await;
    let f = refus_unique(&r);
    assert_eq!(f["errorCode"], "DESIGNATED_ACCOUNT_WRONG_TYPE", "{r}");
    assert_eq!(f["details"]["rejected"][0]["accountId"], json!(m.c.tva_due));
    reglage_ip(&m, Some(m.c.impot_prealable)).await;
    sqlx::query(
        "UPDATE journal_entry_lines jel JOIN supplier_invoices si \
         ON si.purchase_journal_entry_id = jel.entry_id SET jel.vat_role = 'base' \
         WHERE si.id = ? AND jel.vat_role = 'base_deferred'",
    )
    .bind(b)
    .execute(&pool)
    .await
    .unwrap();
    let r = accepter(&m, unitaire(t2, b)).await;
    let f = refus_unique(&r);
    assert_eq!(f["errorCode"], "VAT_DEFERRED_BALANCE_INCONSISTENT", "{r}");
    assert_eq!(f["details"]["supplierInvoiceId"], json!(b));
    assert_eq!(empreinte(&m).await, e, "rien d'écrit");
}

// ---------------------------------------------------------------------------
// P2 — le paiement groupé, C2, le groupe mixte
// ---------------------------------------------------------------------------

/// P2 (AC-6, AC-8, AC-11) : un groupe de trois (deux en reçu, une en convenu)
/// payé avec un écart — lignes de transfert après l'écart, groupes TVA à la
/// suite, différé soldé, compte d'écart relu par la vue (mutation M3) ; audit
/// `vat_transfer` (total) et `vatTransfer` par membre. Groupe mixte : la
/// facture en convenu s'annule (détachée), celle en reçu est refusée ; C2 (le
/// dé-rapprochement du groupe) rétablit le différé. Sans compte d'impôt
/// préalable : refus du groupe, la requête ne tombe pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn p2_le_groupe_transfere_chaque_membre(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (a, _) = facture(&m, "2027-03-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let (b, _) = facture(&m, "2027-03-11", vec![achat(&m, "200", "2.6", m.achat_50)]).await;
    let (c, _) = facture(&m, "2026-12-11", vec![achat(&m, "10", "8.1", m.achat)]).await;
    let avant_a = restes(&m, a).await;
    let avant_b = restes(&m, b).await;
    // 108.10 + 205.20 + 10.81 = 324.11 ; payé 324.00, écart −0.11.
    let t = transaction(&m, "-324.00", "2027-06-20").await;
    let r = accepter(&m, groupe(t, &[a, b, c], Some(m.frais))).await;
    assert!(r["failed"].as_array().unwrap().is_empty(), "{r}");
    let entry = r["accepted"][0]["journalEntryId"].as_i64().unwrap();
    let ecriture = lignes(&pool, entry).await;
    // Banque, trois dettes, écart, puis les transferts des deux membres différés.
    assert_eq!(ecriture[4].0, m.frais, "{ecriture:?}");
    assert!(ecriture[..5].iter().all(|x| x.3.is_none()), "{ecriture:?}");
    assert_eq!(ecriture.len(), 9, "{ecriture:?}");
    let groupes: Vec<i16> = ecriture[5..].iter().map(|x| x.5.unwrap()).collect();
    assert_eq!(groupes, vec![1, 1, 2, 2]);
    assert_eq!(solde(&m, m.ip_dif).await, Z);
    // AC-6 : la vue relit le compte d'écart.
    let (_, vue) = get(&m.c, &format!("/api/v1/reconciliation/transactions/{t}")).await;
    assert_eq!(vue["differenceAccount"]["id"], json!(m.frais), "{vue}");
    // L'audit.
    let acc = trace(&pool, "reconciliation.accepted", t).await;
    let total = acc["vat_transfer"].as_array().expect("vat_transfer");
    assert_eq!(total.len(), 2, "{acc}");
    assert_eq!(
        dec_de(&total[0]["tax"]) + dec_de(&total[1]["tax"]),
        dec!(10.70)
    );
    assert!(trace(&pool, "supplier_invoice.paid", a).await["vatTransfer"].is_array());
    assert!(trace(&pool, "supplier_invoice.paid", b).await["vatTransfer"].is_array());
    assert!(
        trace(&pool, "supplier_invoice.paid", c)
            .await
            .get("vatTransfer")
            .is_none()
    );
    // Groupe mixte : le membre en convenu s'annule, celui en reçu est refusé.
    assert_eq!(motif(&m, c).await.1, Value::Null);
    let (s, body) = annuler_facture(&m, c).await;
    assert_eq!(s, 200, "{body}");
    let (s, body) = annuler_facture(&m, a).await;
    assert_eq!(
        (s, code_erreur(&body)),
        (409, PAYEE_AVEC_TRANSFERT),
        "{body}"
    );
    // C2 : le dé-rapprochement du groupe rétablit les restes et le différé.
    let (s, body) = post(
        &m.c,
        &format!("/api/v1/reconciliation/transactions/{t}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{body}");
    assert_eq!(restes(&m, a).await, avant_a);
    assert_eq!(restes(&m, b).await, avant_b);
    assert_eq!(solde(&m, m.ip_dif).await, dec!(10.70));
    assert_eq!(statut(&m, a).await, "open");
    // Sans compte d'impôt préalable : refus du groupe.
    reglage_ip(&m, None).await;
    let t2 = transaction(&m, "-313.30", "2027-06-21").await;
    let e = empreinte(&m).await;
    let r = accepter(&m, groupe(t2, &[a, b], None)).await;
    let f = refus_unique(&r);
    assert_eq!(f["errorCode"], "CONFIGURATION_REQUIRED", "{r}");
    assert_eq!(f["details"]["context"], "vat_transfer");
    assert_eq!(empreinte(&m).await, e);
}

// ---------------------------------------------------------------------------
// Garde du compte soldé : impôt préalable égal au compte créanciers
// ---------------------------------------------------------------------------

/// AC-7 (a) : le compte créanciers (passif) désigné comme impôt préalable →
/// `DESIGNATED_ACCOUNT_WRONG_TYPE` ; (b) retypé en actif après la validation,
/// puis désigné → `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`claim: payable`,
/// `role: vat_recoverable`) sur la fiche, `failed[]` au rapprochement (sans
/// `bankAccountId`), refus du groupe nommant la facture, lot refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_impot_prealable_egal_au_compte_creanciers(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2027-03-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let (autre, _) = facture(&m, "2027-03-11", vec![achat(&m, "10", "8.1", m.achat)]).await;
    let n = lot(&m, &[id]).await;
    reglage_ip(&m, Some(m.creanciers)).await;
    // (a) sur la facture hors du lot (celle du lot ne se paie pas depuis sa fiche).
    let (s, b) = payer(&m, autre, "2027-04-10").await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "DESIGNATED_ACCOUNT_WRONG_TYPE"),
        "{b}"
    );
    // Le compte créanciers retypé en actif, avec le rôle d'impôt préalable.
    sql(
        &m,
        "UPDATE accounts SET role = NULL WHERE id = ? AND company_id = ?",
        Some(m.c.impot_prealable),
    )
    .await;
    sql(
        &m,
        "UPDATE accounts SET account_type = 'Asset', role = 'VatRecoverable' \
         WHERE id = ? AND company_id = ?",
        Some(m.creanciers),
    )
    .await;
    let e = empreinte(&m).await;
    let (s, b) = confirmer(&m, n, "2027-04-15").await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["role"], "vat_recoverable");
    assert_eq!(b["error"]["details"]["supplierInvoiceId"], json!(id));
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/payment-batches/{n}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = payer(&m, id, "2027-04-10").await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["claim"], "payable");
    assert_eq!(b["error"]["details"]["role"], "vat_recoverable");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("compte d'impôt préalable"),
        "{b}"
    );
    let t = transaction(&m, "-108.10", "2027-04-10").await;
    let r = accepter(&m, unitaire(t, id)).await;
    let f = refus_unique(&r);
    assert_eq!(
        f["errorCode"], "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT",
        "{r}"
    );
    assert_eq!(f["details"]["role"], "vat_recoverable");
    assert!(f["details"].get("bankAccountId").is_none(), "{r}");
    let t2 = transaction(&m, "-118.91", "2027-04-11").await;
    let r = accepter(&m, groupe(t2, &[id, autre], None)).await;
    let f = refus_unique(&r);
    assert_eq!(
        f["errorCode"], "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT",
        "{r}"
    );
    assert_eq!(f["details"]["claim"], "payable");
    assert_eq!(f["details"]["role"], "vat_recoverable");
    assert_eq!(f["details"]["supplierInvoiceId"], json!(id));
    let apres_annulation_du_lot = empreinte(&m).await;
    assert_eq!(apres_annulation_du_lot.2, e.2, "aucune facture payée");
}

// ---------------------------------------------------------------------------
// Acquisition différée (C-0-22)
// ---------------------------------------------------------------------------

/// Les lignes codées d'une période, en entrée du formulaire (fonction pure).
async fn formulaire(
    m: &M,
    du: NaiveDate,
    au: NaiveDate,
    numero: u32,
) -> (
    kesh_core::accounting::vat_form::FormulaireTva,
    Vec<kesh_core::accounting::vat_form::LigneCodeeLue>,
) {
    let cid = m.c.seeded.company_id;
    let mut conn = m.c.pool.acquire().await.unwrap();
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
    let f = calculer_formulaire(&EntreeFormulaire {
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
        lignes: lignes.clone(),
        codes,
        taux,
        historique_des_taux,
        aujourd_hui: d(2028, 1, 1),
        activites: HashMap::new(),
        taux_nets: HashMap::new(),
    });
    (f, lignes)
}

/// Acquisition différée (AC-2, AC-5, AC-7, C-2b-7, C-2b-10, C-2b-11) : deux
/// transferts, un par côté, la même base sur chacun (mutation M4) ; au
/// formulaire de la période du paiement, 400 = impôt transféré et 38x = la
/// dette (rien dans la période de l'achat), et les lignes de transfert sont des
/// « groupes de transfert » (une ligne `tax_deferred` à base déclarée, le
/// marqueur de 87-2a). Puis les refus : TVA due non désignée →
/// `CONFIGURATION_REQUIRED` ; les deux comptes non désignés → le refus nomme
/// l'impôt préalable (ordre de lecture) ; TVA due égale au compte créanciers →
/// `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (`role: vat_payable`, mutation
/// M10) sur la fiche, au rapprochement et au groupe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_acquisition_differee_transfere_ses_deux_cotes(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let (id, _) = facture(&m, "2027-03-10", vec![achat(&m, "1000", "0", m.acq)]).await;
    let r = restes(&m, id).await;
    assert_eq!(r.cotes.len(), 2, "{r:?}");
    paye(&m, id, "2027-04-10").await;
    assert_eq!(
        lignes(&pool, paiement(&m, id).await).await,
        vec![
            l(m.creanciers, dec!(1000), Z, None),
            l(a["1000"], Z, dec!(1000), None),
            l(
                m.ip_dif,
                Z,
                dec!(81),
                Some((m.acq, "tax_deferred", 1, Some(dec!(1000))))
            ),
            l(
                m.c.impot_prealable,
                dec!(81),
                Z,
                Some((m.acq, "tax", 1, Some(dec!(1000))))
            ),
            l(
                m.due_dif,
                dec!(81),
                Z,
                Some((m.acq, "tax_deferred", 2, Some(dec!(1000))))
            ),
            l(
                m.c.tva_due,
                Z,
                dec!(81),
                Some((m.acq, "tax", 2, Some(dec!(1000))))
            ),
        ]
    );
    assert_eq!(solde(&m, m.ip_dif).await, Z);
    assert_eq!(solde(&m, m.due_dif).await, Z);
    // Le formulaire, par la fonction pure (C-0-10).
    let (t1, _) = formulaire(&m, d(2027, 1, 1), d(2027, 3, 31), 1).await;
    assert_eq!(t1.chiffre(400).unwrap_or(Z), Z, "{:?}", t1.figures);
    let (t2, lues) = formulaire(&m, d(2027, 4, 1), d(2027, 6, 30), 2).await;
    assert_eq!(t2.chiffre(400), Some(dec!(81.00)), "{:?}", t2.figures);
    let acq_base: Decimal = t2.acquisitions.iter().map(|l| l.base).sum();
    let acq_tax: Decimal = t2.acquisitions.iter().map(|l| l.tax).sum();
    assert_eq!(
        (acq_base, acq_tax),
        (dec!(1000), dec!(81)),
        "base comptée une fois"
    );
    let du_code: Vec<_> = lues.iter().filter(|x| x.vat_code_id == m.acq).collect();
    assert_eq!(du_code.len(), 2, "{du_code:?}");
    assert!(
        du_code.iter().all(|x| x.est_groupe_de_transfert),
        "le marqueur reconnaît les groupes du transfert fournisseur"
    );
    // Les refus.
    let (b, _) = facture(&m, "2027-03-11", vec![achat(&m, "500", "0", m.acq)]).await;
    let (c2, _) = facture(&m, "2027-03-12", vec![achat(&m, "100", "8.1", m.achat)]).await;
    reglage_due(&m, None).await;
    let (s, body) = payer(&m, b, "2027-04-11").await;
    assert_eq!(
        (s, code_erreur(&body)),
        (400, "CONFIGURATION_REQUIRED"),
        "{body}"
    );
    reglage_ip(&m, None).await;
    let t = transaction(&m, "-500.00", "2027-04-11").await;
    let r = accepter(&m, unitaire(t, b)).await;
    let f = refus_unique(&r);
    assert_eq!(f["errorCode"], "CONFIGURATION_REQUIRED", "{r}");
    assert_eq!(f["details"]["role"], "VatRecoverable", "lu d'abord : {r}");
    reglage_ip(&m, Some(m.c.impot_prealable)).await;
    let r = accepter(&m, unitaire(t, b)).await;
    assert_eq!(refus_unique(&r)["details"]["role"], "VatPayable", "{r}");
    // La TVA due égale au compte créanciers (deux passifs : le type passe).
    sql(
        &m,
        "UPDATE accounts SET role = NULL WHERE id = ? AND company_id = ?",
        Some(m.c.tva_due),
    )
    .await;
    sql(
        &m,
        "UPDATE accounts SET role = 'VatPayable' WHERE id = ? AND company_id = ?",
        Some(m.creanciers),
    )
    .await;
    reglage_due(&m, Some(m.creanciers)).await;
    let e = empreinte(&m).await;
    let (s, body) = payer(&m, b, "2027-04-11").await;
    assert_eq!(
        (s, code_erreur(&body)),
        (400, "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT"),
        "{body}"
    );
    assert_eq!(body["error"]["details"]["claim"], "payable");
    assert_eq!(body["error"]["details"]["role"], "vat_payable");
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("compte de TVA due, est le compte créanciers"),
        "{body}"
    );
    let r = accepter(&m, unitaire(t, b)).await;
    let f = refus_unique(&r);
    assert_eq!(
        f["errorCode"], "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT",
        "{r}"
    );
    assert_eq!(f["details"]["role"], "vat_payable");
    let t2 = transaction(&m, "-608.10", "2027-04-12").await;
    let r = accepter(&m, groupe(t2, &[b, c2], None)).await;
    let f = refus_unique(&r);
    assert_eq!(
        f["errorCode"], "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT",
        "{r}"
    );
    assert_eq!(f["details"]["role"], "vat_payable");
    assert_eq!(f["details"]["supplierInvoiceId"], json!(b));
    assert_eq!(empreinte(&m).await, e, "rien d'écrit");
}

// ---------------------------------------------------------------------------
// Gel, multi-société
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

/// Gel (AC-10) : un paiement à transfert daté d'une période déposée →
/// `409 VAT_PERIOD_FILED` (fiche), `failed[]` (rapprochement), lot refusé, rien
/// d'écrit ; le même paiement d'une facture en convenu passe. ⚠️ Le refus est
/// celui de la règle commune des écritures codées (aucune garde propre au
/// transfert, consigne du décideur).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_gel_d_une_periode_deposee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2027-01-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let (conv, _) = facture(&m, "2026-11-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let n = lot(&m, &[id]).await;
    deposer_t1(&m, 2027).await;
    let e = empreinte(&m).await;
    let (s, b) = confirmer(&m, n, "2027-03-10").await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
    assert_eq!(empreinte(&m).await, e, "lot refusé, rien d'écrit");
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/payment-batches/{n}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = payer(&m, id, "2027-03-10").await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
    let t = transaction(&m, "-108.10", "2027-03-10").await;
    let r = accepter(&m, unitaire(t, id)).await;
    assert_eq!(refus_unique(&r)["errorCode"], "VAT_PERIOD_FILED", "{r}");
    let (j, _, p) = empreinte(&m).await;
    assert_eq!((j, p), (e.0, e.2), "rien d'écrit");
    let (s, b) = payer(&m, conv, "2027-03-10").await;
    assert_eq!(s, 200, "convenu admis : {b}");
}

/// Revue de code P1 (L-3) — le gel au groupe et à l'annulation du paiement :
/// un paiement groupé à transfert daté d'une période déposée → refus du groupe
/// `VAT_PERIOD_FILED`, rien d'écrit ; un paiement à transfert d'une période
/// déposée depuis ne s'annule pas (`settlementCancelBlockedBy`, `409` au geste).
/// ⚠️ Règle commune d'aujourd'hui des écritures codées : ces tests changeront
/// quand le refus d'une période déposée deviendra un avertissement (consigne du
/// décideur TVA).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_gel_au_groupe_et_a_l_annulation_du_paiement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (payee, _) = facture(&m, "2027-01-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    paye(&m, payee, "2027-02-10").await;
    let (a, _) = facture(&m, "2027-01-11", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let (b, _) = facture(&m, "2027-01-12", vec![achat(&m, "10", "8.1", m.achat)]).await;
    deposer_t1(&m, 2027).await;
    // Le groupe daté de la période déposée.
    let t = transaction(&m, "-118.91", "2027-03-10").await;
    let e = empreinte(&m).await;
    let r = accepter(&m, groupe(t, &[a, b], None)).await;
    assert_eq!(refus_unique(&r)["errorCode"], "VAT_PERIOD_FILED", "{r}");
    assert_eq!(empreinte(&m).await, e, "rien d'écrit");
    // L'annulation du paiement de la période déposée.
    let (s, v) = get(&m.c, &format!("/api/v1/supplier-invoices/{payee}")).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["settlementCancellable"], false, "{v}");
    assert_eq!(v["settlementCancelBlockedBy"], "VAT_PERIOD_FILED", "{v}");
    let (s, body) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{payee}/settlement/cancel"),
        json!({}),
    )
    .await;
    assert_eq!((s, code_erreur(&body)), (409, "VAT_PERIOD_FILED"), "{body}");
    assert_eq!(empreinte(&m).await, e, "rien d'écrit");
}

/// Revue de code P1 (L-3) — au groupe, un membre au différé incohérent refuse le
/// groupe entier (`VAT_DEFERRED_BALANCE_INCONSISTENT`, la facture nommée), rien
/// d'écrit ; un compte de l'écriture gelé à la date du paiement → `409
/// ACCOUNT_FROZEN` (fiche).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_groupe_incoherent_et_le_compte_gele(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (a, _) = facture(&m, "2027-03-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let (bad, bad_achat) = facture(&m, "2027-03-11", vec![achat(&m, "10", "8.1", m.achat)]).await;
    sqlx::query(
        "UPDATE journal_entry_lines SET vat_role = 'base' \
         WHERE entry_id = ? AND vat_role = 'base_deferred'",
    )
    .bind(bad_achat)
    .execute(&pool)
    .await
    .unwrap();
    let t = transaction(&m, "-118.91", "2027-04-10").await;
    let e = empreinte(&m).await;
    let r = accepter(&m, groupe(t, &[a, bad], None)).await;
    let f = refus_unique(&r);
    assert_eq!(f["errorCode"], "VAT_DEFERRED_BALANCE_INCONSISTENT", "{r}");
    assert_eq!(f["details"]["supplierInvoiceId"], json!(bad), "{r}");
    assert_eq!(f["details"]["reason"], "tax_without_base", "{r}");
    assert_eq!(empreinte(&m).await, e, "rien d'écrit");
    // Le compte différé gelé à la date du paiement.
    sqlx::query("UPDATE accounts SET frozen_full_through = '2027-04-30' WHERE id = ?")
        .bind(m.ip_dif)
        .execute(&pool)
        .await
        .unwrap();
    let (s, body) = payer(&m, a, "2027-04-10").await;
    assert_eq!((s, code_erreur(&body)), (409, "ACCOUNT_FROZEN"), "{body}");
    assert_eq!(empreinte(&m).await, e, "rien d'écrit");
}

/// Revue de code P1 (L-3) — une acquisition déductible à 50 % : le côté de
/// l'impôt préalable ne transfère que la part déductible (la part non
/// déductible, écrite à la charge à la validation, n'est pas touchée), le côté de
/// la dette transfère l'impôt entier ; même base sur les deux côtés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_acquisition_deductible_a_moitie(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let acq_50 = code(
        &pool,
        m.c.seeded.company_id,
        ("Q5", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    sqlx::query("UPDATE vat_codes SET deductible_pct = 50 WHERE id = ?")
        .bind(acq_50)
        .execute(&pool)
        .await
        .unwrap();
    let (id, _) = facture(&m, "2027-03-10", vec![achat(&m, "1000", "0", acq_50)]).await;
    paye(&m, id, "2027-04-10").await;
    assert_eq!(
        lignes(&pool, paiement(&m, id).await).await,
        vec![
            l(m.creanciers, dec!(1000), Z, None),
            l(a["1000"], Z, dec!(1000), None),
            l(
                m.ip_dif,
                Z,
                dec!(40.50),
                Some((acq_50, "tax_deferred", 1, Some(dec!(1000))))
            ),
            l(
                m.c.impot_prealable,
                dec!(40.50),
                Z,
                Some((acq_50, "tax", 1, Some(dec!(1000))))
            ),
            l(
                m.due_dif,
                dec!(81),
                Z,
                Some((acq_50, "tax_deferred", 2, Some(dec!(1000))))
            ),
            l(
                m.c.tva_due,
                Z,
                dec!(81),
                Some((acq_50, "tax", 2, Some(dec!(1000))))
            ),
        ]
    );
    assert_eq!(solde(&m, m.ip_dif).await, Z);
    assert_eq!(solde(&m, m.due_dif).await, Z);
}

/// AC-18 — une facture fournisseur d'une autre société rend `NotFound`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn multi_societe(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture(&m, "2027-03-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let societe: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) VALUES ('Autre société fictive', 'Rue 1', 'Independant', 'FR', \
         'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let e = restes_de_la_piece_in_tx(&mut conn, societe, PieceRef::SupplierInvoice(id))
        .await
        .unwrap_err();
    assert!(matches!(e, kesh_db::errors::DbError::NotFound), "{e:?}");
    let _ = m.banque;
}

/// Une facture fournisseur en attente (2027) rapprochée à une date de 2028 passée
/// en TDFN, seule ou dans un groupe : refus **par proposition**, code du contrôle
/// et raison `deferred_document`, jamais `DATABASE_ERROR` ; rien d'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_rapprochement_en_tdfn_d_une_facture_en_attente(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (a, _) = facture(&m, "2027-11-10", vec![achat(&m, "100", "8.1", m.achat)]).await;
    let (b, _) = facture(&m, "2027-11-11", vec![achat(&m, "50", "8.1", m.achat)]).await;
    codes_imposables_en_effective_seule(&pool, m.c.seeded.company_id).await;
    passer_en_tdfn(&pool, m.c.seeded.company_id, 2028).await;
    let seule = transaction(&m, "-108.10", "2028-02-10").await;
    let deux = transaction(&m, "-162.15", "2028-02-11").await;
    let e = empreinte(&m).await;
    for p in [unitaire(seule, a), groupe(deux, &[a, b], None)] {
        let r = accepter(&m, p).await;
        let f = refus_unique(&r);
        assert_eq!(f["errorCode"], "VAT_CODE_NOT_VALID_FOR_METHOD", "{r}");
        assert_eq!(f["details"]["reason"], "deferred_document", "{r}");
    }
    assert_eq!(empreinte(&m).await, e);
}
