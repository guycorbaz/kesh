//! Tests d'intégration des lots de paiement pain.001 (Story 12.3, #191).
//!
//! Vérifie bout-en-bout (DB éphémère) :
//! - `create_batch` : accepte les factures valides, refuse per-facture (FailedProposal) ;
//! - `confirm_batch` : poste les règlements de TOUTES les factures (atomique) → `paid`,
//!   solde 2000 = 0 — **prouve l'absence de self-block** (H-FRESH-1, pay_in_tx guard-free) ;
//! - `cancel_batch` : déverrouille les factures ;
//! - le guard : `pay`/`cancel` direct refusés tant que la facture est dans un lot `generated` ;
//! - `download_pain001` (Story 89-1 ; `generate_pain001_xml` avant elle) : produit un XML
//!   pain.001 valide, figé au premier téléchargement.

/// Story 35-5a0 — la date du jour de l'horloge de test.
#[allow(dead_code)]
#[path = "support/jour.rs"]
mod jour;

/// Story 96-1 (#1844) — une facture existante au TTC sous le centime (`100.0040`).
#[allow(dead_code)]
#[path = "support/sous_centime.rs"]
mod sous_centime;

use chrono::NaiveDate;
use kesh_db::entities::contact::{ContactType, NewContact};
use kesh_db::entities::{
    Acteur, NewBankAccount, NewPaymentBatch, NewSupplierInvoice, NewSupplierInvoiceLine,
    SettlementChoice,
};
use kesh_db::errors::DbError;
use kesh_db::repositories::{bank_accounts, contacts, payment_batches, supplier_invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

const IBAN_A: &str = "CH5604835012345678009";
const QR_IBAN: &str = "CH4431999123000889012";
const QRR: &str = "210000000003139471430009017";

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

/// Le fichier du lot, par le téléchargement (Story 89-1 : généré et figé au premier).
async fn telecharger(pool: &MySqlPool, ctx: &Ctx, batch_id: i64) -> String {
    payment_batches::download_pain001(
        pool,
        ctx.seeded.company_id,
        batch_id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
}

struct Ctx {
    seeded: SeededCompany,
    supplier_id: i64,
    bank_id: i64,
}

async fn setup(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.unwrap();
    let recoverable_id = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, '1171', 'Impôt préalable', 'Asset')",
    )
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ?, \
         default_vat_recoverable_account_id = ? WHERE company_id = ?",
    )
    .bind(seeded.accounts["2000"])
    .bind(recoverable_id)
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .unwrap();
    let supplier_id = contacts::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: "Fournisseur SA".into(),
            first_name: None,
            last_name: None,
            is_client: false,
            is_supplier: true,
            address: Some("Rue 2\n1000 Lausanne".into()),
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
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .unwrap()
    .id;
    // Compte bancaire source lié au compte grand livre 1100.
    let bank = bank_accounts::create(
        pool,
        NewBankAccount {
            company_id: seeded.company_id,
            bank_name: "Banque Source".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(seeded.accounts["1100"])
        .bind(bank.id)
        .execute(pool)
        .await
        .unwrap();

    Ctx {
        seeded,
        supplier_id,
        bank_id: bank.id,
    }
}

/// Story 48-12a (#975) — un numéro du fournisseur unique par appel : la règle
/// anti-doublon refuse le même numéro du même fournisseur dans la même année.
fn numero_unique(prefixe: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    format!("{prefixe}-{}", N.fetch_add(1, Ordering::Relaxed))
}

/// Crée une facture fournisseur `open` avec coordonnées de paiement.
async fn make_invoice(
    pool: &MySqlPool,
    ctx: &Ctx,
    iban: Option<&str>,
    qr_iban: Option<&str>,
    reference: Option<&str>,
    unit_price: Decimal,
) -> i64 {
    supplier_invoices::create_validated(
        pool,
        NewSupplierInvoice {
            prices_include_vat: false,
            company_id: ctx.seeded.company_id,
            contact_id: ctx.supplier_id,
            supplier_invoice_number: Some(numero_unique("FF")),
            invoice_date: d(2026, 6, 15),
            due_date: None,
            creditor_iban: iban.map(String::from),
            creditor_qr_iban: qr_iban.map(String::from),
            payment_reference: reference.map(String::from),
            expected_payment_amount: None,
            project_id: None,
            lines: vec![NewSupplierInvoiceLine {
                vat_code_id: None,
                vat_amount: None,
                declared_base_amount: None,
                description: "Achat".into(),
                quantity: dec!(1),
                unit_price,
                vat_rate: dec!(0),
                expense_account_id: ctx.seeded.accounts["4000"],
            }],
        },
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .invoice
    .id
}

fn new_batch(ctx: &Ctx, ids: Vec<i64>) -> NewPaymentBatch {
    NewPaymentBatch {
        company_id: ctx.seeded.company_id,
        bank_account_id: ctx.bank_id,
        requested_execution_date: d(2026, 7, 1),
        supplier_invoice_ids: ids,
    }
}

async fn account_balance(pool: &MySqlPool, company_id: i64, account_id: i64) -> Decimal {
    sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(jel.debit - jel.credit), 0) FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE je.company_id = ? AND jel.account_id = ?",
    )
    .bind(company_id)
    .bind(account_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "./test-schema")]
async fn create_batch_accepts_valid_invoices(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv1 = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("Réf 1"), dec!(100.00)).await;
    let inv2 = make_invoice(&pool, &ctx, None, Some(QR_IBAN), Some(QRR), dec!(200.00)).await;

    let outcome = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv1, inv2]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let batch = outcome.batch.expect("lot créé");
    assert_eq!(batch.batch.status, "generated");
    assert_eq!(batch.items.len(), 2);
    assert_eq!(batch.batch.total_amount, dec!(300.00));
    // La ligne d'un lot neuf porte le montant de la facture (ce que le fichier lit).
    let mut montants: Vec<String> = batch.items.iter().map(|i| i.amount.to_string()).collect();
    montants.sort();
    assert_eq!(montants, vec!["100.0000", "200.0000"]);
    assert!(outcome.failed.is_empty());
    assert!(batch.batch.msg_id.starts_with("KESH-"));
}

#[sqlx::test(migrations = "./test-schema")]
async fn create_batch_rejects_invalid_per_invoice(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let ok = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(100.00)).await;
    let no_coords = make_invoice(&pool, &ctx, None, None, None, dec!(50.00)).await;

    let outcome = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![ok, no_coords, 999_999]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let batch = outcome.batch.expect("lot créé (1 accepté)");
    assert_eq!(batch.items.len(), 1);
    let codes: Vec<&str> = outcome
        .failed
        .iter()
        .map(|f| f.error_code.as_str())
        .collect();
    assert!(codes.contains(&"NO_PAYMENT_COORDINATES"));
    assert!(codes.contains(&"SUPPLIER_INVOICE_NOT_FOUND"));
}

#[sqlx::test(migrations = "./test-schema")]
async fn confirm_batch_posts_settlements_no_self_block(pool: MySqlPool) {
    // CŒUR H-FRESH-1 : confirm_batch appelle pay_in_tx pendant que le lot est
    // generated → DOIT aboutir (pas de self-block) et solder 2000.
    let ctx = setup(&pool).await;
    let inv1 = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R1"), dec!(100.00)).await;
    let inv2 = make_invoice(&pool, &ctx, None, Some(QR_IBAN), Some(QRR), dec!(200.00)).await;
    let outcome = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv1, inv2]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let batch_id = outcome.batch.unwrap().batch.id;

    let confirmed = payment_batches::confirm_batch(
        &pool,
        ctx.seeded.company_id,
        batch_id,
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("confirmation aboutit (pas de self-block)");
    assert_eq!(confirmed.batch.status, "confirmed");
    assert!(confirmed.batch.confirmed_at.is_some());

    // Les 2 factures sont payées.
    for id in [inv1, inv2] {
        let (inv, _) = supplier_invoices::get(&pool, ctx.seeded.company_id, id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(inv.status, "paid");
        assert_eq!(inv.settlement_type.as_deref(), Some("bank_transfer"));
    }
    // Solde créanciers 2000 = 0 (achats C 300 + règlements D 300).
    let payable = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["2000"]).await;
    assert_eq!(payable, dec!(0.00));
    // Banque 1100 créditée de 300.
    let bank = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["1100"]).await;
    assert_eq!(bank, dec!(-300.00));
}

#[sqlx::test(migrations = "./test-schema")]
async fn cancel_batch_unlocks_invoices(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(100.00)).await;
    let outcome = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let batch_id = outcome.batch.unwrap().batch.id;

    // Pendant generated : pay direct refusé.
    let err = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::IllegalStateTransition(_)));

    // Annulation du lot → déverrouille.
    let cancelled = payment_batches::cancel_batch(
        &pool,
        ctx.seeded.company_id,
        batch_id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert_eq!(cancelled.batch.status, "cancelled");

    // pay direct fonctionne à nouveau.
    let paid = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert_eq!(paid.invoice.status, "paid");
}

#[sqlx::test(migrations = "./test-schema")]
async fn invoice_cannot_be_in_two_generated_batches(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(100.00)).await;
    payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .unwrap();
    // 2e lot avec la même facture → refusée (déjà dans un lot generated).
    let outcome2 = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert!(outcome2.batch.is_none());
    assert_eq!(outcome2.failed[0].error_code, "ALREADY_IN_GENERATED_BATCH");
}

#[sqlx::test(migrations = "./test-schema")]
async fn confirm_already_confirmed_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(100.00)).await;
    let batch_id = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .unwrap()
    .batch
    .id;
    payment_batches::confirm_batch(
        &pool,
        ctx.seeded.company_id,
        batch_id,
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let err = payment_batches::confirm_batch(
        &pool,
        ctx.seeded.company_id,
        batch_id,
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::IllegalStateTransition(_)));
}

#[sqlx::test(migrations = "./test-schema")]
async fn generate_pain001_xml_is_well_formed(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv1 = make_invoice(
        &pool,
        &ctx,
        Some(IBAN_A),
        None,
        Some("Facture 1"),
        dec!(100.00),
    )
    .await;
    let inv2 = make_invoice(&pool, &ctx, None, Some(QR_IBAN), Some(QRR), dec!(200.00)).await;
    let batch_id = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv1, inv2]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .unwrap()
    .batch
    .id;

    let xml = telecharger(&pool, &ctx, batch_id).await;
    assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(xml.contains("pain.001.001.09"));
    assert_eq!(xml.matches("<NbOfTxs>2</NbOfTxs>").count(), 2);
    assert!(xml.contains("<CtrlSum>300.00</CtrlSum>"));
    assert!(xml.contains(&format!("<IBAN>{IBAN_A}</IBAN>")));
    assert!(xml.contains(&format!("<Ref>{QRR}</Ref>")));
}

// ===========================================================================
// Story 75-1 (#1441, #822) — montants du fichier et total du lot au centime
// ===========================================================================

/// Un lot de deux factures au total sous le centime, `100.0050` et `200.0050`. Depuis la
/// story 96-1 (#1844), `create_batch` refuse une telle facture : **le lot se crée
/// d'abord**, à `100.00` et `200.00`, puis la base est amenée à l'état d'un lot créé
/// avant cette règle — total des factures, montant des lignes du lot (que le fichier lit)
/// et total du lot (la somme des montants du fichier, règle de la 0.23.1 : `300.02`).
/// Rend l'id du lot.
async fn lot_a_demi_centimes(pool: &MySqlPool, ctx: &Ctx) -> i64 {
    let inv1 = make_invoice(pool, ctx, Some(IBAN_A), None, Some("F1"), dec!(100.00)).await;
    let inv2 = make_invoice(pool, ctx, Some(IBAN_A), None, Some("F2"), dec!(200.00)).await;
    let batch_id = payment_batches::create_batch(
        pool,
        new_batch(ctx, vec![inv1, inv2]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .expect("lot créé")
    .batch
    .id;
    for (id, total) in [(inv1, dec!(100.0050)), (inv2, dec!(200.0050))] {
        sqlx::query("UPDATE supplier_invoices SET total_amount = ? WHERE id = ?")
            .bind(total)
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
        sqlx::query("UPDATE payment_batch_items SET amount = ? WHERE supplier_invoice_id = ?")
            .bind(total)
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
    }
    sqlx::query("UPDATE payment_batches SET total_amount = 300.02 WHERE id = ?")
        .bind(batch_id)
        .execute(pool)
        .await
        .unwrap();
    batch_id
}

/// AC 9 et 11 (#1441, #822, D6) — chaque montant du fichier est arrondi loin de zéro,
/// le `CtrlSum` est leur somme (`300.02`, non l'arrondi `300.01` de la somme brute
/// `300.0100`). (Le total d'un lot **neuf** égale son `CtrlSum` : c'est
/// `une_facture_au_centime_reste_acceptee` qui le lit au fichier.)
#[sqlx::test(migrations = "./test-schema")]
async fn generate_pain001_xml_arrondit_les_montants_a_quatre_decimales(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let batch_id = lot_a_demi_centimes(&pool, &ctx).await;

    let xml = telecharger(&pool, &ctx, batch_id).await;
    assert!(
        xml.contains("<InstdAmt Ccy=\"CHF\">100.01</InstdAmt>"),
        "{xml}"
    );
    assert!(
        xml.contains("<InstdAmt Ccy=\"CHF\">200.01</InstdAmt>"),
        "{xml}"
    );
    assert_eq!(
        xml.matches("<CtrlSum>300.02</CtrlSum>").count(),
        2,
        "CtrlSum au GrpHdr et au PmtInf : {xml}"
    );
}

/// AC 11 (D4, D6) — un lot créé avant la mise à jour garde son total enregistré (la
/// somme brute) ; seul le fichier régénéré suit la règle.
#[sqlx::test(migrations = "./test-schema")]
async fn un_lot_existant_garde_son_total(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let batch_id = lot_a_demi_centimes(&pool, &ctx).await;
    sqlx::query("UPDATE payment_batches SET total_amount = 300.0100 WHERE id = ?")
        .bind(batch_id)
        .execute(&pool)
        .await
        .unwrap();

    let xml = telecharger(&pool, &ctx, batch_id).await;
    assert_eq!(xml.matches("<CtrlSum>300.02</CtrlSum>").count(), 2, "{xml}");
    let lot = payment_batches::get(&pool, ctx.seeded.company_id, batch_id)
        .await
        .unwrap()
        .expect("lot");
    assert_eq!(lot.batch.total_amount, dec!(300.0100), "total non réécrit");
    assert_eq!(lot.batch.total_amount.to_string(), "300.0100");
}

// ===========================================================================
// Story 96-1 (#1844) — un lot refuse une facture au total sous le centime
// ===========================================================================

/// Forge le total d'une facture validée (une facture d'avant la 0.17.0). La garde du
/// lot ne lit que `supplier_invoices.total_amount`.
async fn forger_total(pool: &MySqlPool, id: i64, total: Decimal) {
    sqlx::query("UPDATE supplier_invoices SET total_amount = ? WHERE id = ?")
        .bind(total)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
}

/// Le code de refus d'une facture dans `failed[]`.
fn code_de(outcome: &payment_batches::CreateBatchOutcome, sid: i64) -> Option<String> {
    outcome
        .failed
        .iter()
        .find(|f| f.supplier_invoice_id == sid)
        .map(|f| f.error_code.clone())
}

/// AC 1 et 6 — **la facture au total sous le centime est refusée**, l'autre est
/// créée (200, `failed[]`) ; `details.totalAmount` porte le total exact. Rouge sans la
/// garde (la facture entrerait dans le lot).
#[sqlx::test(migrations = "./test-schema")]
async fn une_facture_au_total_sous_le_centime_est_refusee_les_autres_creees(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    for (total, texte) in [(dec!(100.0050), "100.0050"), (dec!(100.0040), "100.0040")] {
        let bonne = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(50.00)).await;
        let sous = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("S"), dec!(100.00)).await;
        forger_total(&pool, sous, total).await;

        let outcome = payment_batches::create_batch(
            &pool,
            new_batch(&ctx, vec![bonne, sous]),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .unwrap();

        let lot = outcome.batch.as_ref().expect("lot créé avec la bonne");
        assert_eq!(lot.items.len(), 1, "{total}");
        assert_eq!(lot.items[0].supplier_invoice_id, bonne, "{total}");
        assert_eq!(lot.batch.total_amount, dec!(50.00), "{total}");
        assert_eq!(outcome.failed.len(), 1, "{total}");
        let refus = &outcome.failed[0];
        assert_eq!(refus.supplier_invoice_id, sous);
        assert_eq!(refus.error_code, "SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME");
        assert_eq!(
            refus.details.as_ref().unwrap()["totalAmount"],
            texte,
            "le total exact, à quatre décimales"
        );
    }
}

/// AC 2 — toutes les factures refusées : pas de lot.
#[sqlx::test(migrations = "./test-schema")]
async fn un_lot_dont_toutes_les_factures_sont_sous_le_centime_n_existe_pas(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let sous = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("S"), dec!(100.00)).await;
    forger_total(&pool, sous, dec!(100.0050)).await;

    let outcome = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![sous]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert!(outcome.batch.is_none());
    assert_eq!(
        code_de(&outcome, sous).as_deref(),
        Some("SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME")
    );
    assert_eq!(batch_count(&pool, &ctx).await, 0);
}

/// AC 3 et 6 — une facture au centime (`100.00`, ou `100.0000` à l'échelle de la
/// base) est acceptée : lot, fichier, confirmation et règlement au compte de la banque
/// comme en v0.25.0.
#[sqlx::test(migrations = "./test-schema")]
async fn une_facture_au_centime_reste_acceptee(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let a = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("A"), dec!(100.00)).await;
    let b = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(100.00)).await;
    forger_total(&pool, b, dec!(100.0000)).await;

    let outcome = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![a, b]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert!(outcome.failed.is_empty(), "{:?}", outcome.failed);
    let lot = outcome.batch.expect("lot créé");
    assert_eq!(lot.items.len(), 2);
    assert_eq!(lot.batch.total_amount, dec!(200.00));
    let xml = telecharger(&pool, &ctx, lot.batch.id).await;
    assert_eq!(
        xml.matches("<InstdAmt Ccy=\"CHF\">100.00</InstdAmt>")
            .count(),
        2
    );
    assert!(xml.contains("<CtrlSum>200.00</CtrlSum>"));
    payment_batches::confirm_batch(
        &pool,
        ctx.seeded.company_id,
        lot.batch.id,
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("confirmation");
    let banque = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["1100"]).await;
    assert_eq!(banque, dec!(-200.00));
}

/// AC 4 — **l'ordre des gardes** : une facture sous le centime déjà dans un lot
/// `generated`, ou retenue par un lot annulé après téléchargement, reçoit ce refus-là,
/// non le code neuf ; un IBAN invalide laisse passer le code neuf (la garde précède la
/// validation des IBAN) ; sans aucune coordonnée, `NO_PAYMENT_COORDINATES` (garde
/// antérieure).
#[sqlx::test(migrations = "./test-schema")]
async fn la_garde_du_centime_vient_apres_les_retenues_et_avant_les_iban(pool: MySqlPool) {
    let ctx = setup(&pool).await;

    // Déjà dans un lot `generated` : le lot se crée AVANT que la facture ne passe sous le centime.
    let dans_un_lot = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("L"), dec!(10.00)).await;
    payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![dans_un_lot]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    forger_total(&pool, dans_un_lot, dec!(10.0050)).await;

    // Retenue par un lot annulé (motif « débit sur le relevé ») dont le fichier avait été téléchargé.
    let (lot_telecharge, retenue, _) = lot_telecharge_de_deux(&pool, &ctx).await;
    payment_batches::release_items(
        &pool,
        ctx.seeded.company_id,
        lot_telecharge,
        payment_batches::ReleaseWhich::AllForCancel(
            payment_batches::CancelDeclaration::DebitOnStatement,
        ),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("annulation déclarée");
    forger_total(&pool, retenue, dec!(100.0050)).await;

    let iban_invalide = make_invoice(
        &pool,
        &ctx,
        Some("CH0000000000000000000"),
        None,
        Some("I"),
        dec!(20.00),
    )
    .await;
    forger_total(&pool, iban_invalide, dec!(20.0050)).await;
    let sans_coordonnees = make_invoice(&pool, &ctx, None, None, None, dec!(30.00)).await;
    forger_total(&pool, sans_coordonnees, dec!(30.0050)).await;
    let bonne = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(5.00)).await;

    let outcome = payment_batches::create_batch(
        &pool,
        new_batch(
            &ctx,
            vec![dans_un_lot, retenue, iban_invalide, sans_coordonnees, bonne],
        ),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert_eq!(
        code_de(&outcome, dans_un_lot).as_deref(),
        Some("ALREADY_IN_GENERATED_BATCH")
    );
    assert_eq!(
        code_de(&outcome, retenue).as_deref(),
        Some("SUPPLIER_INVOICE_HELD_BY_PAYMENT_BATCH")
    );
    assert_eq!(
        code_de(&outcome, iban_invalide).as_deref(),
        Some("SUPPLIER_INVOICE_TOTAL_NOT_AT_CENTIME")
    );
    assert_eq!(
        code_de(&outcome, sans_coordonnees).as_deref(),
        Some("NO_PAYMENT_COORDINATES")
    );
    assert_eq!(code_de(&outcome, bonne), None);
}

/// AC 5 — **un lot déjà créé ne change pas à sa confirmation** : la facture, validée à
/// `100.00` et mise dans le lot, passe ensuite à `100.0040` (lignes, total **et
/// écriture d'achat**, par `amener_sous_le_centime` ; la ligne du lot, par l'`UPDATE` du
/// test). La confirmation écrit au compte de la banque le TTC exact `100.0040`, alors que le
/// fichier débite `100.00`.
#[sqlx::test(migrations = "./test-schema")]
async fn un_lot_existant_garde_l_ecart_a_sa_confirmation(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let id = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("E"), dec!(100.00)).await;
    let batch_id = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![id]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .expect("lot créé")
    .batch
    .id;
    sous_centime::amener_sous_le_centime(&pool, id).await;
    // La ligne du lot, que le fichier lit, passe elle aussi à 100.0040 : `InstdAmt` 100.00
    // ne vaut alors que par l'arrondi du fichier.
    sqlx::query("UPDATE payment_batch_items SET amount = 100.0040 WHERE supplier_invoice_id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    payment_batches::confirm_batch(
        &pool,
        ctx.seeded.company_id,
        batch_id,
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("confirmation inchangée");

    let banque = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["1100"]).await;
    assert_eq!(
        banque,
        dec!(-100.0040),
        "le règlement écrit le TTC exact au compte de la banque"
    );
    let xml = telecharger(&pool, &ctx, batch_id).await;
    assert!(
        xml.contains("<InstdAmt Ccy=\"CHF\">100.00</InstdAmt>"),
        "{xml}"
    );
}

/// AC 6, mutation (d) — la garde emploie **la fonction du fichier**, `instructed_amount`,
/// et jamais une règle d'arrondi recopiée : si l'arrondi du fichier change, la garde le
/// suit. Garde de source sur le corps de `validate_invoice_for_batch`.
#[test]
fn la_garde_du_centime_emploie_la_fonction_du_fichier() {
    let source = include_str!("../src/repositories/payment_batches.rs");
    let debut = source
        .find("async fn validate_invoice_for_batch")
        .expect("validate_invoice_for_batch");
    let fin = source[debut..]
        .find("\n/// Confirme un lot `generated`")
        .expect("fin de la fonction")
        + debut;
    let corps = &source[debut..fin];
    assert!(
        corps.contains("kesh_payment::pain001::instructed_amount(total_amount)"),
        "la garde du centime doit employer `instructed_amount`"
    );
    assert!(
        !corps.contains("round_dp"),
        "aucune règle d'arrondi recopiée dans la garde"
    );
}

/// D1, AC 1 (#1441) — **parité avec l'écran**. `kesh-payment`, sans dépendance
/// interne, réécrit la règle d'arrondi ; ce test la compare à celle de l'écran
/// (`kesh-core`) : la valeur (`==`), le texte et le signe d'un zéro (`to_string()`,
/// `is_sign_negative()`, que `==` ne distingue pas), puis le **texte** que le fichier
/// écrit, relu dans le XML, contre `format_two_decimals`. Si la règle de l'écran
/// change, ce test rougit.
#[test]
fn le_montant_du_fichier_est_celui_de_l_ecran() {
    use kesh_core::types::{format_two_decimals, round_for_display};
    use kesh_payment::pain001::{
        CreditorAccount, Pain001Batch, Pain001Tx, PaymentReference, generate_pain001,
        instructed_amount,
    };

    let montants = [
        dec!(10.005),
        dec!(10.015),
        dec!(10.025),
        dec!(0.005),
        dec!(1081.00),
        dec!(500.5),
        dec!(9.994),
        dec!(9.995),
        dec!(100.0050),
        dec!(200.0050),
        dec!(0.004),
        dec!(-0.004),
        dec!(-0.0049),
        dec!(-10.005),
        dec!(-10.015),
        dec!(-10.025),
        dec!(-9.995),
        dec!(0),
    ];
    for x in montants {
        let fichier = instructed_amount(x);
        let ecran = round_for_display(x);
        assert_eq!(fichier, ecran, "valeur de {x}");
        assert_eq!(fichier.to_string(), ecran.to_string(), "texte de {x}");
        assert_eq!(
            fichier.is_sign_negative(),
            ecran.is_sign_negative(),
            "signe de {x}"
        );

        let xml = generate_pain001(&Pain001Batch {
            msg_id: "MSG-PARITE".into(),
            payment_info_id: "PMT-PARITE".into(),
            creation_dt: d(2026, 7, 1).and_hms_opt(9, 0, 0).unwrap(),
            initiating_party: "Demo PME SA".into(),
            debtor_name: "Demo PME SA".into(),
            debtor_iban: "CH9300762011623852957".into(),
            requested_execution_date: d(2026, 7, 5),
            transactions: vec![Pain001Tx {
                end_to_end_id: "PAY-PARITE".into(),
                amount: x,
                creditor_name: "Fournisseur".into(),
                creditor_account: CreditorAccount::Iban(IBAN_A.into()),
                reference: PaymentReference::Unstructured(String::new()),
            }],
        })
        .unwrap();
        // Balayage de texte : ce qui suit `<InstdAmt Ccy="CHF">`, jusqu'à `<`.
        let ouverture = "<InstdAmt Ccy=\"CHF\">";
        let debut = xml.find(ouverture).expect("InstdAmt") + ouverture.len();
        let texte = &xml[debut..debut + xml[debut..].find('<').unwrap()];
        assert_eq!(texte, format_two_decimals(x), "InstdAmt écrit pour {x}");
    }
}

// ===========================================================================
// Story 25-3-a-2 (#414) — annuler le règlement d'une facture payée par lot
// ===========================================================================

/// Crée un lot `[id]` et le confirme à `on` ; rend l'id du lot.
async fn confirmed_batch(pool: &MySqlPool, ctx: &Ctx, id: i64, on: NaiveDate) -> i64 {
    let batch_id = payment_batches::create_batch(
        pool,
        new_batch(ctx, vec![id]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .expect("lot créé")
    .batch
    .id;
    payment_batches::confirm_batch(
        pool,
        ctx.seeded.company_id,
        batch_id,
        on,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("confirmation");
    batch_id
}

/// ⛔ **Une facture payée par un lot CONFIRMÉ s'annule, et le lot n'est pas
/// modifié** (arbitrage : il reste l'historique du lot confirmé). Le champ
/// historique `last_confirmed_batch_for_invoice` le nomme.
#[sqlx::test(migrations = "./test-schema")]
async fn cancelling_a_batch_paid_settlement_leaves_the_batch_alone(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R1"), dec!(100.00)).await;
    let batch_id = confirmed_batch(&pool, &ctx, inv, d(2026, 7, 2)).await;

    let done = supplier_invoices::cancel_settlement(
        &pool,
        ctx.seeded.company_id,
        inv,
        kesh_db::entities::audit_log::Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("annulation");
    assert_eq!(done.invoice.invoice.status, "open");

    let (status, items): (String, i64) = sqlx::query_as(
        "SELECT pb.status, (SELECT COUNT(*) FROM payment_batch_items WHERE payment_batch_id = pb.id) \
         FROM payment_batches pb WHERE pb.id = ?",
    )
    .bind(batch_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (status.as_str(), items),
        ("confirmed", 1),
        "le lot est inchangé"
    );

    let last = payment_batches::last_confirmed_batch_for_invoice(&pool, ctx.seeded.company_id, inv)
        .await
        .unwrap();
    assert_eq!(last.map(|(id, _)| id), Some(batch_id));
}

/// ⛔ **La facture est bornée à la société, pas seulement le lot** (revue P1).
/// L'état est forcé à la main — aucun chemin de l'application ne met la facture
/// d'une société dans le lot d'une autre : on rattache le lot confirmé à une
/// seconde société. Sans la jointure sur `supplier_invoices.company_id`, la
/// seconde société verrait le lot sur la facture de la première.
#[sqlx::test(migrations = "./test-schema")]
async fn last_confirmed_batch_scopes_the_invoice_to_the_company(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R1"), dec!(100.00)).await;
    let batch_id = confirmed_batch(&pool, &ctx, inv, d(2026, 7, 2)).await;
    let other = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query("UPDATE payment_batches SET company_id = ? WHERE id = ?")
        .bind(other)
        .bind(batch_id)
        .execute(&pool)
        .await
        .unwrap();

    let last = payment_batches::last_confirmed_batch_for_invoice(&pool, other, inv)
        .await
        .unwrap();
    assert_eq!(last, None, "la facture n'est pas de cette société");
}

/// ⛔ **Le champ est HISTORIQUE** : après « lot confirmé → annulation →
/// règlement DIRECT », il désigne toujours l'ancien lot (qui n'a pas produit le
/// règlement courant) — c'est pourquoi le texte d'avertissement ne dit jamais
/// « payée par ce lot ». Puis, après un second lot confirmé, il désigne le plus
/// récent.
#[sqlx::test(migrations = "./test-schema")]
async fn last_confirmed_batch_is_historical_and_most_recent(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (c, u) = (ctx.seeded.company_id, ctx.seeded.admin_user_id);
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R1"), dec!(100.00)).await;
    let first = confirmed_batch(&pool, &ctx, inv, d(2026, 7, 2)).await;

    supplier_invoices::cancel_settlement(
        &pool,
        c,
        inv,
        kesh_db::entities::audit_log::Acteur::utilisateur(u),
    )
    .await
    .unwrap();
    supplier_invoices::pay(
        &pool,
        c,
        inv,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 7, 5),
        Acteur::utilisateur(u),
    )
    .await
    .expect("règlement direct");
    let last = payment_batches::last_confirmed_batch_for_invoice(&pool, c, inv)
        .await
        .unwrap();
    assert_eq!(last.map(|(id, _)| id), Some(first), "toujours l'ancien lot");

    supplier_invoices::cancel_settlement(
        &pool,
        c,
        inv,
        kesh_db::entities::audit_log::Acteur::utilisateur(u),
    )
    .await
    .unwrap();
    // Story 89-1 (M-3, M-4) : la facture reste retenue par le premier lot confirmé ;
    // elle n'entre dans un second qu'après sa libération par un administrateur.
    payment_batches::release_items(
        &pool,
        c,
        first,
        payment_batches::ReleaseWhich::One(inv),
        Acteur::utilisateur(u),
    )
    .await
    .expect("libération");
    let second = confirmed_batch(&pool, &ctx, inv, d(2026, 7, 9)).await;
    let last = payment_batches::last_confirmed_batch_for_invoice(&pool, c, inv)
        .await
        .unwrap();
    assert_eq!(last.map(|(id, _)| id), Some(second), "le plus récent");
    assert_ne!(first, second);
}

// ---------------------------------------------------------------------------
// Story 15-6b (#474, AC6) — refus à la création, garde à la confirmation
// ---------------------------------------------------------------------------

/// Relie le compte bancaire source du contexte au compte du grand livre `ledger`.
async fn link_bank(pool: &MySqlPool, ctx: &Ctx, ledger: i64) {
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(ledger)
        .bind(ctx.bank_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Le compte de banque 1020, absent du seed.
async fn ledger_1020(pool: &MySqlPool, ctx: &Ctx) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '1020', 'Banque', 'Asset', 1, 1) RETURNING id",
    )
    .bind(ctx.seeded.company_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Story 15-6b, test 13 — **création** : A (dette sur 2000) refusée par
/// facture, B (dette sur 2001) retenue ; avec A seule, aucun lot.
#[sqlx::test(migrations = "./test-schema")]
async fn create_batch_refuses_an_invoice_whose_payable_is_the_bank_ledger(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let a = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("A"), dec!(100.00)).await;
    let p2001: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '2001', 'Créanciers bis', 'Liability') RETURNING id",
    )
    .bind(ctx.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(p2001)
    .bind(ctx.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let b = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(200.00)).await;
    let payable = ctx.seeded.accounts["2000"];
    link_bank(&pool, &ctx, payable).await;

    let outcome = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![a, b]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let batch = outcome.batch.expect("B forme un lot");
    assert_eq!(batch.items.len(), 1);
    assert_eq!(batch.items[0].supplier_invoice_id, b);
    assert_eq!(outcome.failed.len(), 1);
    let failed = &outcome.failed[0];
    assert_eq!(failed.supplier_invoice_id, a);
    assert_eq!(
        failed.error_code,
        "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT"
    );
    assert_eq!(
        failed.details,
        Some(serde_json::json!({
            "bankAccountId": ctx.bank_id,
            "accountId": payable,
            "accountNumber": "2000",
            "claim": "payable",
            "role": "counterparty",
        }))
    );

    // A seule : aucun lot n'est créé — donc aucun fichier pain.001.
    let outcome = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![a]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert!(outcome.batch.is_none(), "aucun lot");
    assert_eq!(
        outcome.failed[0].error_code,
        "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT"
    );
    let batches: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payment_batches")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(batches, 1, "seul le lot de B existe");
}

/// Story 15-6b, test 14 — **écriture d'achat sans ligne de crédit** : la
/// facture va dans `failed[]` (donnée de CETTE facture), les autres restent.
#[sqlx::test(migrations = "./test-schema")]
async fn create_batch_reports_a_purchase_entry_without_credit_line_per_invoice(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let ok = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("OK"), dec!(100.00)).await;
    let bad = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("KO"), dec!(50.00)).await;
    let empty_entry: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, journal, description) \
         VALUES (?, ?, 999999, '2026-06-15', 'Achats', 'Écriture vide') RETURNING id",
    )
    .bind(ctx.seeded.company_id)
    .bind(ctx.seeded.fiscal_year_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE supplier_invoices SET purchase_journal_entry_id = ? WHERE id = ?")
        .bind(empty_entry)
        .bind(bad)
        .execute(&pool)
        .await
        .unwrap();

    let outcome = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![ok, bad]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let batch = outcome.batch.expect("lot créé avec la facture saine");
    assert_eq!(batch.items.len(), 1);
    assert_eq!(batch.items[0].supplier_invoice_id, ok);
    assert_eq!(outcome.failed.len(), 1);
    assert_eq!(outcome.failed[0].supplier_invoice_id, bad);
    assert_eq!(
        outcome.failed[0].error_code,
        "SUPPLIER_INVOICE_PURCHASE_ENTRY_MALFORMED"
    );
    assert_eq!(
        outcome.failed[0].details,
        Some(serde_json::json!({
            "reason": "no_credit_line_on_purchase_entry",
            "purchaseEntryId": empty_entry,
        }))
    );
}

/// Story 15-6b, test 15 — **confirmation, puis remède** : le compte bancaire,
/// relié au 2000 après la création, bloque la confirmation (400 contextualisé,
/// lot toujours `generated`, rien d'écrit) ; relié de nouveau au 1020, elle
/// passe.
#[sqlx::test(migrations = "./test-schema")]
async fn confirm_batch_refuses_then_passes_once_the_bank_is_relinked(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let l1020 = ledger_1020(&pool, &ctx).await;
    link_bank(&pool, &ctx, l1020).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(100.00)).await;
    let batch_id = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .expect("lot créé")
    .batch
    .id;
    let payable = ctx.seeded.accounts["2000"];
    link_bank(&pool, &ctx, payable).await;
    let entries_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&pool)
        .await
        .unwrap();

    let err = payment_batches::confirm_batch(
        &pool,
        ctx.seeded.company_id,
        batch_id,
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("la confirmation doit être refusée");
    match err {
        DbError::SettlementCounterpartyIsClaimAccount {
            account_id,
            ref account_number,
            claim: kesh_db::errors::ClaimSide::Payable,
            role: kesh_db::errors::SettlementAccountRole::Counterparty,
            batch: Some(ref ctx_batch),
        } => {
            assert_eq!(account_id, payable);
            assert_eq!(account_number.as_deref(), Some("2000"));
            assert_eq!(ctx_batch.payment_batch_id, batch_id);
            assert_eq!(ctx_batch.supplier_invoice_id, inv);
            // Story 33-1b (#926) : le refus nomme la facture par son numéro interne.
            let interne: Option<String> =
                sqlx::query_scalar("SELECT internal_number FROM supplier_invoices WHERE id = ?")
                    .bind(inv)
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            assert!(interne.is_some(), "montage : la facture est numérotée");
            assert_eq!(ctx_batch.supplier_invoice_label, interne);
        }
        other => panic!("refus contextualisé attendu, obtenu {other:?}"),
    }
    let (status,): (String,) = sqlx::query_as("SELECT status FROM payment_batches WHERE id = ?")
        .bind(batch_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "generated");
    let inv_status: String =
        sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(inv_status, "open");
    let entries_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(entries_after, entries_before, "aucun règlement écrit");

    // Le remède : relier de nouveau le compte bancaire à son compte de banque.
    link_bank(&pool, &ctx, l1020).await;
    let confirmed = payment_batches::confirm_batch(
        &pool,
        ctx.seeded.company_id,
        batch_id,
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("la confirmation passe après le remède");
    assert_eq!(confirmed.batch.status, "confirmed");
    assert_eq!(
        account_balance(&pool, ctx.seeded.company_id, payable).await,
        Decimal::ZERO
    );
}

/// Story 15-6b, revue de code P1 (findings L4 = E3) — **atomicité de la
/// confirmation** : un lot de deux factures, A (dette sur 2001) puis B (dette
/// sur 2000). Le compte bancaire, relié au 2000 après la création, laisse
/// passer A et refuse B. Le règlement de A, déjà écrit dans la transaction,
/// doit être défait avec elle : A reste `open`, aucune écriture neuve, le lot
/// reste `generated`. Le test à une seule facture (test 15) ne pouvait pas le
/// montrer — le refus y tombait avant toute écriture.
///
/// Mutation constatée rouge : `tx.rollback()` remplacé par `tx.commit()` dans
/// la branche d'échec de `confirm_batch` (l'effet d'un « commit par facture »).
#[sqlx::test(migrations = "./test-schema")]
async fn confirm_batch_rolls_back_the_invoices_settled_before_the_refused_one(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let l1020 = ledger_1020(&pool, &ctx).await;
    link_bank(&pool, &ctx, l1020).await;
    let p2001: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '2001', 'Créanciers bis', 'Liability') RETURNING id",
    )
    .bind(ctx.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let set_payable = |account: i64| {
        sqlx::query(
            "UPDATE company_invoice_settings SET default_payable_account_id = ? \
             WHERE company_id = ?",
        )
        .bind(account)
        .bind(ctx.seeded.company_id)
        .execute(&pool)
    };
    set_payable(p2001).await.unwrap();
    let a = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("A"), dec!(100.00)).await;
    let payable = ctx.seeded.accounts["2000"];
    set_payable(payable).await.unwrap();
    let b = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(200.00)).await;

    let batch_id = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![a, b]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .expect("lot créé avec A et B")
    .batch
    .id;
    // Montage : A est réglée AVANT B — sans quoi le refus tomberait avant
    // toute écriture et le test passerait à vide.
    let order: Vec<i64> = sqlx::query_scalar(
        "SELECT supplier_invoice_id FROM payment_batch_items \
         WHERE payment_batch_id = ? ORDER BY position",
    )
    .bind(batch_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(order, vec![a, b], "A doit précéder B dans le lot");

    link_bank(&pool, &ctx, payable).await;
    let entries_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&pool)
        .await
        .unwrap();

    let err = payment_batches::confirm_batch(
        &pool,
        ctx.seeded.company_id,
        batch_id,
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("la confirmation doit être refusée sur B");
    match err {
        DbError::SettlementCounterpartyIsClaimAccount {
            batch: Some(ref ctx_batch),
            ..
        } => assert_eq!(ctx_batch.supplier_invoice_id, b, "le refus nomme B"),
        other => panic!("refus contextualisé attendu, obtenu {other:?}"),
    }

    for (id, label) in [(a, "A"), (b, "B")] {
        let status: String =
            sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(status, "open", "{label} reste validée");
    }
    let entries_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        entries_after, entries_before,
        "le règlement de A est défait avec la transaction"
    );
    assert_eq!(
        account_balance(&pool, ctx.seeded.company_id, p2001).await,
        dec!(-100.00),
        "la dette de A reste entière"
    );
    let status: String = sqlx::query_scalar("SELECT status FROM payment_batches WHERE id = ?")
        .bind(batch_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "generated");
}

// ===========================================================================
// Story 29-4a (#651) — la revérification verrouillante de la création de lot
// ===========================================================================

/// Montage des courses de W17 : le contexte, une facture payable, et le compte
/// source rendu **non principal** (un principal ne se clôt pas) ; rend sa
/// version.
async fn monter_la_course(pool: &MySqlPool) -> (Ctx, i64, i32) {
    let ctx = setup(pool).await;
    let facture = make_invoice(pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(100.00)).await;
    sqlx::query("UPDATE bank_accounts SET is_primary = FALSE WHERE id = ?")
        .bind(ctx.bank_id)
        .execute(pool)
        .await
        .unwrap();
    let version: i32 = sqlx::query_scalar("SELECT version FROM bank_accounts WHERE id = ?")
        .bind(ctx.bank_id)
        .fetch_one(pool)
        .await
        .unwrap();
    (ctx, facture, version)
}

/// Lance `create_batch` en tâche (il possède sa transaction, et l'annule
/// lui-même sur erreur), puis attend qu'il soit vu sur son `INSERT INTO
/// payment_batches` — sa vue est née à l'étape (0), lecture non verrouillante
/// du compte. Panique avec l'issue si la tâche a fini sans attendre.
async fn lot_en_attente(
    pool: &MySqlPool,
    ctx: &Ctx,
    facture: i64,
) -> tokio::task::JoinHandle<Result<payment_batches::CreateBatchOutcome, DbError>> {
    let p = pool.clone();
    let nouveau = new_batch(ctx, vec![facture]);
    let user = ctx.seeded.admin_user_id;
    let tache = tokio::spawn(async move {
        payment_batches::create_batch(&p, nouveau, Acteur::utilisateur(user)).await
    });
    let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        pool,
        &["INSERT INTO payment_batches"],
        || tache.is_finished(),
    )
    .await;
    if !vue {
        panic!(
            "la création du lot a fini sans attendre : {:?}",
            tache.await.map(|r| r.map(|o| o.batch.is_some()))
        );
    }
    tache
}

/// Lots et articles écrits.
async fn lignes_de_lot(pool: &MySqlPool) -> (i64, i64) {
    let lots: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payment_batches")
        .fetch_one(pool)
        .await
        .unwrap();
    let articles: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payment_batch_items")
        .fetch_one(pool)
        .await
        .unwrap();
    (lots, articles)
}

/// T29a-3 (Story 29-4a, #651, AC3) — **la fenêtre de la création de lot est
/// fermée**. Une clôture tient la ligne du compte source en exclusif sans
/// commiter ; `create_batch` lit le compte ouvert à son étape (0) (sa vue naît
/// là, avant le commit), valide la facture, puis attend sur son `INSERT INTO
/// payment_batches` (clé étrangère vers le compte). Au commit de la clôture,
/// l'`INSERT` passe, et la revérification verrouillante lit `closed_on` posé →
/// `BankAccountClosed` ; `create_batch` annule lui-même sa transaction, rien
/// d'écrit.
///
/// **Rouge au sol** à l'étape (5) : le lot `generated` naît sur un compte clos
/// (I2 défait). Tue M29-2 et M29-3 bis (M29-3, sur la variante des
/// annulations, n'est tuée que par T-a45 étendu).
#[sqlx::test(migrations = "./test-schema")]
async fn a_batch_started_before_the_closure_is_refused(pool: MySqlPool) {
    let (ctx, facture, v) = monter_la_course(&pool).await;
    let company_id = ctx.seeded.company_id;

    // (1) La clôture tient la ligne du compte en exclusif.
    let mut cloture = pool.begin().await.unwrap();
    let r = bank_accounts::close_in_tx(&mut cloture, company_id, ctx.bank_id, v, d(2026, 6, 30))
        .await
        .unwrap();
    assert!(
        matches!(r, bank_accounts::ClosureOutcome::Done { .. }),
        "{r:?}"
    );

    // (2) et (3) La création du lot démarre et attend sur son `INSERT`.
    let lot = lot_en_attente(&pool, &ctx, facture).await;

    // (4) La clôture commite.
    cloture.commit().await.unwrap();

    // (5) Le lot est refusé, rien d'écrit.
    let r = lot.await.expect("tâche du lot").map(|o| o.batch.is_some());
    assert!(
        matches!(r, Err(DbError::BankAccountClosed { bank_account_id }) if bank_account_id == ctx.bank_id),
        "⛔ le lot commencé avant la clôture devait être refusé — reçu {r:?}"
    );
    assert_eq!(lignes_de_lot(&pool).await, (0, 0), "rien d'écrit");
}

/// T29a-12 (Story 29-4a, #651, AC3) — **la course archivage / lot est fermée**.
/// Même patron que T29a-3, l'archivage (sous la sentinelle `companies`, comme
/// la route) à la place de la clôture. La revérification lit `archived = TRUE`
/// et rend `NotFound`, que `create_batch` convertit en
/// `IllegalStateTransition` — le refus même de son étape (0) pour un compte
/// archivé (AC2). Rien d'écrit.
///
/// **Rouge au sol** : le lot naît sur un compte archivé. Tue M29-22, M29-23 et
/// M29-25 (conversion retirée : `NotFound` au lieu d'`IllegalStateTransition`).
#[sqlx::test(migrations = "./test-schema")]
async fn a_batch_started_before_the_archiving_is_refused(pool: MySqlPool) {
    let (ctx, facture, v) = monter_la_course(&pool).await;
    let company_id = ctx.seeded.company_id;

    // (1) L'archivage, sous la sentinelle, sans commiter.
    let mut archivage = pool.begin().await.unwrap();
    bank_accounts::acquire_company_sentinel_lock(&mut archivage, company_id)
        .await
        .unwrap();
    bank_accounts::archive_for_company(&mut archivage, company_id, ctx.bank_id, v)
        .await
        .unwrap();

    // (2) et (3) La création du lot démarre et attend sur son `INSERT`.
    let lot = lot_en_attente(&pool, &ctx, facture).await;

    // (4) L'archivage commite.
    archivage.commit().await.unwrap();

    // (5) Le lot est refusé par le refus de l'étape (0), rien d'écrit.
    let r = lot.await.expect("tâche du lot").map(|o| o.batch.is_some());
    assert!(
        matches!(&r, Err(DbError::IllegalStateTransition(m)) if m.contains("archivé")),
        "⛔ le lot commencé avant l'archivage devait être refusé — reçu {r:?}"
    );
    assert_eq!(lignes_de_lot(&pool).await, (0, 0), "rien d'écrit");
}

/// Story 121-2 (#1476) — **la course conversion / lot est fermée**. Même patron
/// que T29a-3 : un compte déclaré chez un prestataire pendant la création du
/// lot, qui l'a lu ordinaire à son étape (0). Le lot relit `provider` sous le
/// verrou de sa clé étrangère → `BankAccountIsProvider`, rien d'écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn s1476_a_batch_started_before_the_conversion_is_refused(pool: MySqlPool) {
    let (ctx, facture, _) = monter_la_course(&pool).await;

    let mut conversion = pool.begin().await.unwrap();
    sqlx::query(
        "UPDATE bank_accounts SET provider = 'paypal', provider_account = 'B' WHERE id = ?",
    )
    .bind(ctx.bank_id)
    .execute(&mut *conversion)
    .await
    .unwrap();
    let lot = lot_en_attente(&pool, &ctx, facture).await;
    conversion.commit().await.unwrap();

    let r = lot.await.expect("tâche du lot").map(|o| o.batch.is_some());
    assert!(
        matches!(r, Err(DbError::BankAccountIsProvider { bank_account_id }) if bank_account_id == ctx.bank_id),
        "⛔ le lot commencé avant la conversion devait être refusé — reçu {r:?}"
    );
    assert_eq!(lignes_de_lot(&pool).await, (0, 0), "rien d'écrit");
}

// ===========================================================================
// Story 30-1a (#686, AC-a9) — la création d'un lot verrouille ses factures en
// tête, par identifiant croissant
// ===========================================================================

/// Les motifs **communs** au sol et après la correction (fiche, AC-a9, P4
/// F-L2) : la lecture verrouillante d'une facture par `validate_invoice_for_batch`
/// comme le verrouillage de tête portent tous deux ces deux fragments.
const ATTENTE_SUR_FACTURE: [&str; 2] = ["FROM supplier_invoices", "FOR UPDATE"];

/// Une connexion qui tient la facture `id` en exclusif.
async fn tenir_facture(pool: &MySqlPool, id: i64) -> sqlx::Transaction<'static, sqlx::MySql> {
    let mut tenue = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM supplier_invoices WHERE id = ? FOR UPDATE")
        .bind(id)
        .fetch_one(&mut *tenue)
        .await
        .unwrap();
    tenue
}

/// Lance `create_batch` sur `ids` en tâche, puis attend de voir **au moins
/// `en_attente`** requêtes bloquées sur une facture (la sonde qui compte : deux
/// créations attendent sur le même texte préparé).
async fn lot_bloque_sur_facture(
    pool: &MySqlPool,
    ctx: &Ctx,
    ids: Vec<i64>,
    en_attente: i64,
) -> tokio::task::JoinHandle<Result<payment_batches::CreateBatchOutcome, DbError>> {
    let p = pool.clone();
    let nouveau = new_batch(ctx, ids);
    let user = ctx.seeded.admin_user_id;
    let tache = tokio::spawn(async move {
        payment_batches::create_batch(&p, nouveau, Acteur::utilisateur(user)).await
    });
    let vue = kesh_db::test_fixtures::attendre_des_requetes_en_cours(
        pool,
        &ATTENTE_SUR_FACTURE,
        en_attente,
        || tache.is_finished(),
    )
    .await;
    if !vue {
        panic!(
            "la création du lot a fini sans attendre la facture : {:?}",
            tache.await.map(|r| r.map(|o| o.batch.is_some()))
        );
    }
    tache
}

/// T-a15 (AC-a9) — **deux créations de lot simultanées ne mettent jamais la
/// même facture dans deux lots `generated`** (deux fichiers pain.001 : un
/// double paiement). Une connexion tient la facture ; A démarre et se bloque ;
/// B démarre et se bloque à son tour (la sonde attend DEUX requêtes) ; la
/// connexion relâche, A crée son lot et commite, B obtient la facture.
///
/// **Rouge au sol** : B a fait sa lecture ordinaire du compte (étape (0))
/// **avant** de se bloquer — sa vue est née ; il lit l'appartenance à un lot
/// dans cette vue, ne voit pas l'article de A, et crée un second lot. Après la
/// correction, B verrouille la facture **avant** toute lecture : sa vue naît
/// après le commit de A, et il refuse `ALREADY_IN_GENERATED_BATCH`. Tue M-a7.
///
/// Cas ajouté : une liste vide ne crée aucun lot et ne rend aucun refus (le
/// verrouillage de tête est court-circuité : `IN ()` est une erreur de syntaxe).
#[sqlx::test(migrations = "./test-schema")]
async fn two_concurrent_batches_never_take_the_same_invoice(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let facture = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(100.00)).await;

    let tenue = tenir_facture(&pool, facture).await;
    let a = lot_bloque_sur_facture(&pool, &ctx, vec![facture], 1).await;
    let b = lot_bloque_sur_facture(&pool, &ctx, vec![facture], 2).await;
    tenue.rollback().await.unwrap();

    let a = a.await.unwrap().expect("A");
    let b = b.await.unwrap().expect("B");
    let crees = [&a, &b].iter().filter(|o| o.batch.is_some()).count();
    assert_eq!(
        crees, 1,
        "⛔ la même facture dans deux lots generated : A {:?}, B {:?}",
        a.failed, b.failed
    );
    let refuse = if a.batch.is_some() { &b } else { &a };
    assert_eq!(refuse.failed.len(), 1, "{:?}", refuse.failed);
    assert_eq!(refuse.failed[0].error_code, "ALREADY_IN_GENERATED_BATCH");
    assert_eq!(lignes_de_lot(&pool).await, (1, 1));

    // Liste vide : ni lot, ni refus, ni erreur.
    let vide = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("liste vide");
    assert!(vide.batch.is_none() && vide.failed.is_empty(), "{vide:?}");
}

/// T-a12 étendu (AC-a9) — **le plan du verrouillage de tête** est un parcours
/// de la clé primaire (`range` sur `PRIMARY`) : les verrous suivent l'ordre du
/// parcours, croissant ; un parcours par `idx_supplier_invoices_company_status`
/// verrouillerait toutes les factures de la société, dans un autre ordre. Le
/// décor en porte quatre, pour que l'index de la société ne soit pas écarté
/// par accident. Chaque `?` est remplacé, dans l'ordre, et le test vérifie qu'il
/// n'en reste aucun.
#[sqlx::test(migrations = "./test-schema")]
async fn the_head_lock_of_a_batch_scans_the_primary_key(pool: MySqlPool) {
    use sqlx::Row;
    let ctx = setup(&pool).await;
    let mut ids = Vec::new();
    for prix in [dec!(10.00), dec!(20.00), dec!(30.00), dec!(40.00)] {
        ids.push(make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), prix).await);
    }
    let cibles = [ids[0], ids[2]];
    let mut lie = payment_batches::lock_invoices_sql(cibles.len());
    for id in cibles {
        lie = lie.replacen('?', &id.to_string(), 1);
    }
    lie = lie.replacen('?', &ctx.seeded.company_id.to_string(), 1);
    assert!(!lie.contains('?'), "un `?` reste à lier : {lie}");
    let lignes = sqlx::query(sqlx::AssertSqlSafe(format!("EXPLAIN {lie}")))
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(lignes.len(), 1, "{lie}");
    let cle: Option<String> = lignes[0].try_get("key").unwrap();
    let acces: Option<String> = lignes[0].try_get("type").unwrap();
    assert_eq!(cle.as_deref(), Some("PRIMARY"), "{lie}");
    assert_eq!(acces.as_deref(), Some("range"), "{lie}");
}

/// T-a16 (AC-a9) — **deux lots aux factures croisées ne s'interbloquent pas**,
/// au niveau du dépôt, **sans rejeu**. (1) Une connexion C tient la facture 1 ;
/// (2) A = {1, 2} démarre et se bloque sur 1 sans rien tenir ; (3) B = {2, 1}
/// démarre — **au sol**, B tient 2 et se bloque sur 1 — ; la sonde attend deux
/// requêtes ; (4) C relâche : A, premier en file, obtient 1, puis demande 2,
/// que tient B → **1213 au sol**. Après la correction, B trie {1, 2} et attend 1
/// sans rien tenir : aucun interblocage, A crée le lot des deux factures, B les
/// refuse toutes deux.
///
/// ⛔ **Ce qui tue M-a9, déterministe** : pendant que A et B attendent la
/// facture 1, la facture 2 doit être **libre** — personne ne tient une facture
/// avant celles d'identifiant inférieur. Une sonde `NOWAIT` le vérifie ; au sol
/// et sous M-a9 (verrous dans l'ordre de la requête), B tient 2 et la sonde
/// échoue. *Constaté à la campagne de mutations* : l'interblocage seul ne
/// suffisait pas à tuer M-a9 — MariaDB 10.11 n'a pas toujours octroyé la
/// facture 1 au premier arrivé (A), et quand B l'obtient, aucun cycle ne se
/// forme. L'hypothèse « octroi en file » de la fiche n'est donc pas tenue pour
/// acquise ; l'absence d'interblocage reste vérifiée, en complément.
#[sqlx::test(migrations = "./test-schema")]
async fn crossed_batches_do_not_deadlock(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let un = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R1"), dec!(100.00)).await;
    let deux = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R2"), dec!(50.00)).await;
    assert!(un < deux, "montage : identifiants croissants");

    let tenue = tenir_facture(&pool, un).await;
    let a = lot_bloque_sur_facture(&pool, &ctx, vec![un, deux], 1).await;
    let b = lot_bloque_sur_facture(&pool, &ctx, vec![deux, un], 2).await;
    let deux_libre = kesh_db::test_fixtures::sonde_verrou_nowait(
        &pool,
        "SELECT id FROM supplier_invoices WHERE id = ? FOR UPDATE NOWAIT",
        deux,
    )
    .await;
    tenue.rollback().await.unwrap();
    assert!(
        deux_libre,
        "⛔ une création de lot tient la facture {deux} en attendant la facture {un} : \
         les factures ne sont pas verrouillées par identifiant croissant"
    );

    let a = a.await.unwrap();
    let b = b.await.unwrap();
    let (a, b) = match (a, b) {
        (Ok(a), Ok(b)) => (a, b),
        (a, b) => panic!(
            "⛔ interblocage entre deux lots aux factures croisées — A : {:?}, B : {:?}",
            a.map(|o| o.batch.is_some()),
            b.map(|o| o.batch.is_some())
        ),
    };
    let (cree, refuse) = if a.batch.is_some() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    assert_eq!(cree.batch.as_ref().map(|l| l.items.len()), Some(2));
    assert!(refuse.batch.is_none());
    assert_eq!(refuse.failed.len(), 2, "{:?}", refuse.failed);
    assert!(
        refuse
            .failed
            .iter()
            .all(|f| f.error_code == "ALREADY_IN_GENERATED_BATCH"),
        "{:?}",
        refuse.failed
    );
    // `failed[]` garde l'ordre de la requête de B.
    let ordre: Vec<i64> = refuse
        .failed
        .iter()
        .map(|f| f.supplier_invoice_id)
        .collect();
    let attendu = if std::ptr::eq(refuse, &b) {
        vec![deux, un]
    } else {
        vec![un, deux]
    };
    assert_eq!(ordre, attendu);
}

// ---------------------------------------------------------------------------
// Story 30-1b (#686) — le règlement d'une facture fournisseur par la
// réconciliation : les verrous et les refus de l'étape 3 (AC-b6, AC-b8,
// AC-b10), et la date du paiement (AC-b16)
// ---------------------------------------------------------------------------

use kesh_db::repositories::supplier_invoices::{LockedForSettlement, SupplierSettlementRefusal};

/// `lock_for_bank_settlement_in_tx` dans une transaction neuve, puis `ROLLBACK`.
async fn refus_301b(
    pool: &MySqlPool,
    ctx: &Ctx,
    invoice_id: i64,
    bank_id: i64,
    amount: Decimal,
) -> Result<LockedForSettlement, SupplierSettlementRefusal> {
    let mut tx = pool.begin().await.unwrap();
    let r = supplier_invoices::lock_for_bank_settlement_in_tx(
        &mut tx,
        ctx.seeded.company_id,
        invoice_id,
        bank_id,
        amount,
    )
    .await
    .expect("aucune erreur de base");
    tx.rollback().await.unwrap();
    r
}

/// Les refus de l'étape 3 d'`accept_one_supplier_invoice` (AC-b6), chacun par
/// un décor qui le provoque seul : facture absente ou d'une autre société
/// (`NotFound`, indiscernables), pas à l'état validé, compte bancaire absent ou
/// archivé, clos, sans compte au grand livre, facture en lot `generated`
/// (`InGeneratedBatch`, tout compte), autre facture au montant exact en lot
/// `generated` **de ce compte** (`HeldByPaymentBatch`, garde (d)).
#[sqlx::test(migrations = "./test-schema")]
async fn lock_for_bank_settlement_refuses_each_case(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let ok = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(100.00)).await;
    let locked = refus_301b(&pool, &ctx, ok, ctx.bank_id, dec!(100.00))
        .await
        .expect("admise");
    assert_eq!(locked.invoice.id, ok);
    assert_eq!(locked.invoice.status, "open");

    assert!(matches!(
        refus_301b(&pool, &ctx, 999_999, ctx.bank_id, dec!(100.00)).await,
        Err(SupplierSettlementRefusal::NotFound)
    ));
    // La facture `ok`, demandée au nom d'une autre société : indiscernable
    // d'une facture absente.
    let other_company = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 3', 'Pme', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let mut other_tx = pool.begin().await.unwrap();
    assert!(matches!(
        supplier_invoices::lock_for_bank_settlement_in_tx(
            &mut other_tx,
            other_company,
            ok,
            ctx.bank_id,
            dec!(100.00),
        )
        .await
        .unwrap(),
        Err(SupplierSettlementRefusal::NotFound)
    ));
    other_tx.rollback().await.unwrap();

    let paid = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(100.00)).await;
    supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        paid,
        SettlementChoice::BankTransfer {
            bank_account_id: ctx.bank_id,
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert!(matches!(
        refus_301b(&pool, &ctx, paid, ctx.bank_id, dec!(100.00)).await,
        Err(SupplierSettlementRefusal::NotOpen { status }) if status == "paid"
    ));

    assert!(matches!(
        refus_301b(&pool, &ctx, ok, 999_999, dec!(100.00)).await,
        Err(SupplierSettlementRefusal::BankAccountNotFound)
    ));
    let set_bank = |sql: &'static str| {
        let pool = pool.clone();
        let id = ctx.bank_id;
        async move {
            sqlx::query(sql).bind(id).execute(&pool).await.unwrap();
        }
    };
    set_bank("UPDATE bank_accounts SET journal_account_id = NULL WHERE id = ?").await;
    assert!(matches!(
        refus_301b(&pool, &ctx, ok, ctx.bank_id, dec!(100.00)).await,
        Err(SupplierSettlementRefusal::BankAccountNotConfigured)
    ));
    set_bank("UPDATE bank_accounts SET is_primary = FALSE, closed_on = '2026-06-30' WHERE id = ?")
        .await;
    assert!(matches!(
        refus_301b(&pool, &ctx, ok, ctx.bank_id, dec!(100.00)).await,
        Err(SupplierSettlementRefusal::BankAccountClosed)
    ));
    set_bank("UPDATE bank_accounts SET archived = TRUE WHERE id = ?").await;
    assert!(matches!(
        refus_301b(&pool, &ctx, ok, ctx.bank_id, dec!(100.00)).await,
        Err(SupplierSettlementRefusal::BankAccountNotFound)
    ));
    sqlx::query(
        "UPDATE bank_accounts SET archived = FALSE, closed_on = NULL, journal_account_id = ? \
         WHERE id = ?",
    )
    .bind(ctx.seeded.accounts["1100"])
    .bind(ctx.bank_id)
    .execute(&pool)
    .await
    .unwrap();

    // En lot `generated` : refusée, quel que soit le compte du lot.
    let held = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(80.00)).await;
    let batch = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![held]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .unwrap()
    .batch
    .id;
    assert!(matches!(
        refus_301b(&pool, &ctx, held, ctx.bank_id, dec!(80.00)).await,
        Err(SupplierSettlementRefusal::InGeneratedBatch { payment_batch_id }) if payment_batch_id == batch
    ));
    // (d) — une AUTRE facture au même montant, validée, pour le débit d'un
    // montant qu'une facture du lot du compte porte : refusée.
    let other_same = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(80.00)).await;
    assert!(matches!(
        refus_301b(&pool, &ctx, other_same, ctx.bank_id, dec!(80.00)).await,
        Err(SupplierSettlementRefusal::HeldByPaymentBatch { supplier_invoice_id, payment_batch_id })
            if supplier_invoice_id == held && payment_batch_id == batch
    ));
    // Le même débit sur un autre compte n'est pas retenu par ce lot.
    let other_bank = bank_accounts::create(
        &pool,
        NewBankAccount {
            company_id: ctx.seeded.company_id,
            bank_name: "Autre banque".into(),
            iban: "CH4431999123000889012".into(),
            qr_iban: None,
            is_primary: false,
        },
    )
    .await
    .unwrap()
    .id;
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(ctx.seeded.accounts["1100"])
        .bind(other_bank)
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        refus_301b(&pool, &ctx, other_same, other_bank, dec!(80.00))
            .await
            .is_ok(),
        "lot d'un autre compte : admise"
    );
}

/// T-b22 (AC-b8) — **la garde du lot est verrouillante**. La vue de la
/// transaction d'acceptation est née (une lecture ordinaire) ; un
/// `create_batch` de la facture est validé sur une autre connexion ; puis
/// l'acceptation verrouille la facture : elle doit voir le lot (refus
/// `InGeneratedBatch`) et ne rien écrire. Rouge avec une lecture ordinaire
/// des articles (M-b8) : la vue, née avant, ne voit pas le lot.
#[sqlx::test(migrations = "./test-schema")]
async fn the_payment_batch_guard_reads_past_the_view(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(150.00)).await;

    let mut acceptance = pool.begin().await.unwrap();
    let _: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payment_batch_items")
        .fetch_one(&mut *acceptance)
        .await
        .unwrap();
    let batch = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .expect("lot créé sur l'autre connexion")
    .batch
    .id;

    let r = supplier_invoices::lock_for_bank_settlement_in_tx(
        &mut acceptance,
        ctx.seeded.company_id,
        inv,
        ctx.bank_id,
        dec!(150.00),
    )
    .await
    .unwrap();
    assert!(
        matches!(r, Err(SupplierSettlementRefusal::InGeneratedBatch { payment_batch_id }) if payment_batch_id == batch),
        "⛔ le lot validé après la naissance de la vue doit être vu : {:?}",
        r.map(|l| l.invoice.id)
    );
    acceptance.rollback().await.unwrap();
}

/// T-b34 (AC-b10, C3) — **une acceptation et un `create_batch` sur le même
/// compte ne s'interbloquent pas**, au niveau du dépôt, sans enveloppe de
/// rejeu. Décor : `a` (l'acceptation) puis `b` (le lot), `b > a`, aucun article
/// existant — l'article de `b` tombe dans l'intervalle de queue de `a` ; le TTC
/// de `b` diffère du débit (sinon la garde (d) refuserait).
///
/// Chorégraphie forcée par sondes : (1) une troisième connexion tient le compte
/// `FOR UPDATE` ; (2) `create_batch(b)` tient `b` et se bloque sur la clé
/// étrangère du compte ; (3) l'acceptation de `a` se bloque sur le compte ;
/// (4) la troisième relâche. Le code prescrit n'a pas lu les articles au point
/// (3) : aucun `1213`, les deux aboutissent. Mutant M-b23 (articles lus avant
/// le compte) : l'acceptation tient l'intervalle au point (3), l'insertion de
/// l'article de `b` l'attend, et elle attend le compte que `b` tient — `1213`.
#[sqlx::test(migrations = "./test-schema")]
async fn an_acceptance_and_a_batch_creation_on_the_same_account_do_not_deadlock(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let a = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("A"), dec!(120.00)).await;
    let b = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(70.00)).await;
    assert!(b > a);

    // (1) La troisième connexion tient le compte.
    let mut tiers = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM bank_accounts WHERE id = ? FOR UPDATE")
        .bind(ctx.bank_id)
        .fetch_one(&mut *tiers)
        .await
        .unwrap();

    // (2) `create_batch(b)` démarre et se bloque sur la clé étrangère du compte.
    let p = pool.clone();
    let nouveau = new_batch(&ctx, vec![b]);
    let user = ctx.seeded.admin_user_id;
    let lot = tokio::spawn(async move {
        payment_batches::create_batch(&p, nouveau, Acteur::utilisateur(user)).await
    });
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["INSERT INTO payment_batches"],
            || lot.is_finished(),
        )
        .await,
        "la création du lot doit attendre le compte"
    );

    // (3) L'acceptation de `a` démarre et se bloque sur le compte.
    let p = pool.clone();
    let company_id = ctx.seeded.company_id;
    let bank_id = ctx.bank_id;
    let acceptation = tokio::spawn(async move {
        let mut tx = p.begin().await.map_err(kesh_db::errors::map_db_error)?;
        let locked = supplier_invoices::lock_for_bank_settlement_in_tx(
            &mut tx,
            company_id,
            a,
            bank_id,
            dec!(120.00),
        )
        .await?;
        let locked = match locked {
            Ok(l) => l,
            Err(refus) => panic!("acceptation refusée : {refus:?}"),
        };
        supplier_invoices::pay_in_tx_as(
            &mut tx,
            company_id,
            locked.invoice.id,
            SettlementChoice::BankTransfer {
                bank_account_id: bank_id,
            },
            d(2026, 6, 25),
            kesh_db::repositories::letterings::Actor {
                user_id: user,
                api_key_id: None,
            },
        )
        .await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), DbError>(())
    });
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &[supplier_invoices::BANK_SETTLEMENT_ACCOUNT_LOCK_MARKER],
            || acceptation.is_finished(),
        )
        .await,
        "l'acceptation doit attendre le compte"
    );

    // (4) La troisième relâche.
    tiers.rollback().await.unwrap();

    let lot = lot.await.unwrap();
    let acceptation = acceptation.await.unwrap();
    assert!(
        lot.is_ok() && acceptation.is_ok(),
        "⛔ aucun interblocage attendu : lot {:?}, acceptation {:?}",
        lot.as_ref().map(|o| o.batch.is_some()),
        acceptation
    );
    assert!(lot.unwrap().batch.is_some(), "le lot de b est créé");
    let (inv, _) = supplier_invoices::get(&pool, ctx.seeded.company_id, a)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(inv.status, "paid", "a est réglée");
}

/// T-b31 (AC-b16) — la confirmation d'un lot pose `paid_at` à la **date de
/// paiement** qu'elle reçoit (minuit), non à l'heure de la confirmation.
#[sqlx::test(migrations = "./test-schema")]
async fn confirming_a_batch_sets_paid_at_to_the_payment_date(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(64.00)).await;
    let batch = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .unwrap()
    .batch
    .id;
    payment_batches::confirm_batch(
        &pool,
        ctx.seeded.company_id,
        batch,
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let (paid, _) = supplier_invoices::get(&pool, ctx.seeded.company_id, inv)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        paid.paid_at,
        Some(d(2026, 7, 2).and_hms_opt(0, 0, 0).unwrap()),
        "paid_at = la date de paiement du lot, à minuit"
    );
}

// ===========================================================================
// Story 34-11a1 (#972, AC-5) — un compte sans IBAN ne débite pas un pain.001
// ===========================================================================

/// Transforme le compte source du contexte en carte de crédit, **forgée en
/// base** (écrit avant la 34-11a2, qui ouvre la création d'une carte) : sans IBAN, ni
/// principale, quatre chiffres.
async fn forge_card(pool: &MySqlPool, ctx: &Ctx) {
    sqlx::query(
        "UPDATE bank_accounts SET account_kind = 'credit_card', iban = NULL, \
         is_primary = FALSE, card_last4 = '1234' WHERE id = ?",
    )
    .bind(ctx.bank_id)
    .execute(pool)
    .await
    .unwrap();
}

async fn batch_count(pool: &MySqlPool, ctx: &Ctx) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM payment_batches WHERE company_id = ?")
        .bind(ctx.seeded.company_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// AC-5 — `create_batch` sur un compte sans IBAN : refus nommé, rien d'écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn create_batch_refuses_an_account_without_iban(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(10.00)).await;
    forge_card(&pool, &ctx).await;

    let err = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("un compte sans IBAN ne débite pas un pain.001");
    assert!(
        matches!(err, DbError::PaymentBatchAccountHasNoIban { bank_account_id } if bank_account_id == ctx.bank_id),
        "{err:?}"
    );
    assert_eq!(batch_count(&pool, &ctx).await, 0, "aucun lot écrit");
    let (still_open, _) = supplier_invoices::get(&pool, ctx.seeded.company_id, inv)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        still_open.status, "open",
        "la facture n'est pas verrouillée"
    );
}

/// AC-5 — un lot **forgé** sur un compte devenu sans IBAN : la génération rend
/// le refus nommé, et non un échec de décodage (le 500 d'avant la 34-11a1).
#[sqlx::test(migrations = "./test-schema")]
async fn generate_pain001_refuses_an_account_without_iban(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(10.00)).await;
    let batch_id = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .unwrap()
    .batch
    .id;
    forge_card(&pool, &ctx).await;

    let err = payment_batches::download_pain001(
        &pool,
        ctx.seeded.company_id,
        batch_id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("pas de pain.001 sans IBAN débiteur");
    assert!(
        matches!(err, DbError::PaymentBatchAccountHasNoIban { bank_account_id } if bank_account_id == ctx.bank_id),
        "{err:?}"
    );
    // Story 89-1 : le refus n'a rien marqué ni gardé (transaction annulée).
    let (date, xml): (Option<chrono::NaiveDateTime>, Option<String>) = sqlx::query_as(
        "SELECT pain001_first_downloaded_at, pain001_xml FROM payment_batches WHERE id = ?",
    )
    .bind(batch_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((date, xml), (None, None));
}

/// Revue P1 (B1, E3) — le refus « sans IBAN » vient **après** « archivé » et
/// « clos » : une carte close rend `BankAccountClosed`, une carte archivée
/// `IllegalStateTransition`, comme un compte bancaire.
#[sqlx::test(migrations = "./test-schema")]
async fn create_batch_refuses_a_closed_or_archived_card_by_its_state_first(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(10.00)).await;
    forge_card(&pool, &ctx).await;

    sqlx::query("UPDATE bank_accounts SET closed_on = '2026-01-31' WHERE id = ?")
        .bind(ctx.bank_id)
        .execute(&pool)
        .await
        .unwrap();
    let err = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("carte close");
    assert!(
        matches!(err, DbError::BankAccountClosed { bank_account_id } if bank_account_id == ctx.bank_id),
        "{err:?}"
    );

    sqlx::query("UPDATE bank_accounts SET closed_on = NULL, archived = TRUE WHERE id = ?")
        .bind(ctx.bank_id)
        .execute(&pool)
        .await
        .unwrap();
    let err = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("carte archivée");
    assert!(matches!(err, DbError::IllegalStateTransition(_)), "{err:?}");
    assert_eq!(batch_count(&pool, &ctx).await, 0, "aucun lot écrit");
}

// ---------------------------------------------------------------------------
// Story 89-1 (#1873, AC 11, revue de code P1 MEDIUM-2) — les courses à deux
// transactions, rendues déterministes par la sonde de la liste des processus
// ---------------------------------------------------------------------------

/// Attend qu'une requête contenant tous les `motifs` soit en cours (bloquée sur
/// un verrou) ; panique avec l'issue de la tâche si elle a fini sans attendre.
async fn attendre_blocage<T: std::fmt::Debug>(
    pool: &MySqlPool,
    motifs: &[&str],
    tache: &tokio::task::JoinHandle<T>,
) {
    let vue = kesh_db::test_fixtures::attendre_des_requetes_en_cours(pool, motifs, 1, || {
        tache.is_finished()
    })
    .await;
    assert!(vue, "la tâche a fini sans attendre {motifs:?}");
}

/// La facture : `(statut, ligne libérée)` dans le lot.
async fn facture_et_ligne(pool: &MySqlPool, batch: i64, inv: i64) -> (String, bool) {
    let (statut, liberee): (String, i64) = sqlx::query_as(
        "SELECT si.status, pbi.released_at IS NOT NULL FROM supplier_invoices si \
         JOIN payment_batch_items pbi ON pbi.supplier_invoice_id = si.id \
         WHERE pbi.payment_batch_id = ? AND si.id = ?",
    )
    .bind(batch)
    .bind(inv)
    .fetch_one(pool)
    .await
    .unwrap();
    (statut, liberee != 0)
}

/// Un lot téléchargé de deux factures : `(lot, f1, f2)`.
async fn lot_telecharge_de_deux(pool: &MySqlPool, ctx: &Ctx) -> (i64, i64, i64) {
    let f1 = make_invoice(pool, ctx, Some(IBAN_A), None, Some("R1"), dec!(100.00)).await;
    let f2 = make_invoice(pool, ctx, Some(IBAN_A), None, Some("R2"), dec!(50.00)).await;
    let batch = payment_batches::create_batch(
        pool,
        new_batch(ctx, vec![f1, f2]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .expect("lot créé")
    .batch
    .id;
    telecharger(pool, ctx, batch).await;
    (batch, f1, f2)
}

/// AC 11 — **la libération d'abord, la confirmation ensuite** : une connexion tient
/// la facture ; la libération prend le lot et attend la facture ; la confirmation
/// attend le lot ; la connexion relâche. La libération commite, puis la
/// confirmation, qui ne règle que la facture non libérée : jamais « libérée et
/// réglée par le lot ».
#[sqlx::test(migrations = "./test-schema")]
async fn release_then_confirm_never_settles_the_released_invoice(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let c = ctx.seeded.company_id;
    let u = ctx.seeded.admin_user_id;
    let (batch, f1, f2) = lot_telecharge_de_deux(&pool, &ctx).await;

    let tenue = tenir_facture(&pool, f1).await;
    let p = pool.clone();
    let liberation = tokio::spawn(async move {
        payment_batches::release_items(
            &p,
            c,
            batch,
            payment_batches::ReleaseWhich::One(f1),
            Acteur::utilisateur(u),
        )
        .await
    });
    attendre_blocage(
        &pool,
        &["SELECT status FROM supplier_invoices", "FOR UPDATE"],
        &liberation,
    )
    .await;
    let p = pool.clone();
    let confirmation = tokio::spawn(async move {
        payment_batches::confirm_batch(&p, c, batch, d(2026, 7, 2), Acteur::utilisateur(u)).await
    });
    attendre_blocage(
        &pool,
        &["FROM payment_batches", "FOR UPDATE"],
        &confirmation,
    )
    .await;
    tenue.commit().await.unwrap();

    liberation.await.unwrap().expect("libération");
    let lot = confirmation.await.unwrap().expect("confirmation");
    assert_eq!(lot.batch.status, "confirmed");
    assert_eq!(
        facture_et_ligne(&pool, batch, f1).await,
        ("open".to_string(), true),
        "⛔ libérée, jamais réglée par le lot"
    );
    assert_eq!(
        facture_et_ligne(&pool, batch, f2).await,
        ("paid".to_string(), false)
    );
}

/// AC 11 — **la confirmation d'abord, la libération ensuite** : une connexion tient
/// la facture ; la confirmation prend le lot et attend la facture ; la libération
/// attend le lot ; la connexion relâche. La confirmation règle la facture ; la
/// libération, qui lit ensuite le lot confirmé et la facture payée, rend
/// `invoice_not_open` : jamais « réglée par le lot et libérée ».
#[sqlx::test(migrations = "./test-schema")]
async fn confirm_then_release_refuses_the_paid_invoice(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let c = ctx.seeded.company_id;
    let u = ctx.seeded.admin_user_id;
    let (batch, f1, f2) = lot_telecharge_de_deux(&pool, &ctx).await;

    let tenue = tenir_facture(&pool, f1).await;
    let p = pool.clone();
    let confirmation = tokio::spawn(async move {
        payment_batches::confirm_batch(&p, c, batch, d(2026, 7, 2), Acteur::utilisateur(u)).await
    });
    attendre_blocage(
        &pool,
        &["settlement_journal_entry_line_id", "FOR UPDATE"],
        &confirmation,
    )
    .await;
    let p = pool.clone();
    let liberation = tokio::spawn(async move {
        payment_batches::release_items(
            &p,
            c,
            batch,
            payment_batches::ReleaseWhich::One(f1),
            Acteur::utilisateur(u),
        )
        .await
    });
    attendre_blocage(&pool, &["FROM payment_batches", "FOR UPDATE"], &liberation).await;
    tenue.commit().await.unwrap();

    confirmation.await.unwrap().expect("confirmation");
    let r = liberation.await.unwrap().map(|l| l.batch.status);
    assert!(
        matches!(
            r,
            Err(DbError::PaymentBatchItemNotReleasable {
                reason: "invoice_not_open",
                ..
            })
        ),
        "⛔ une facture réglée par le lot ne se libère pas — reçu {r:?}"
    );
    assert_eq!(
        facture_et_ligne(&pool, batch, f1).await,
        ("paid".to_string(), false)
    );
    assert_eq!(
        facture_et_ligne(&pool, batch, f2).await,
        ("paid".to_string(), false)
    );
}

/// AC 11 — **l'annulation d'abord, le téléchargement ensuite**, de façon
/// déterministe (revue de code P1, MEDIUM-2 ; mutation M14) : une transaction
/// verrouille le lot et le passe `cancelled` sans commiter ; le téléchargement
/// démarre et attend ; la transaction commite. Le téléchargement rend
/// `PaymentBatchCancelled`, sans fichier gardé, sans date, sans audit : jamais
/// « annulé et fichier téléchargé ». Sans le `FOR UPDATE` du téléchargement, sa
/// lecture verrait le lot `generated` et il poserait le fichier sur un lot annulé.
#[sqlx::test(migrations = "./test-schema")]
async fn cancel_then_download_never_hands_out_the_file(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let c = ctx.seeded.company_id;
    let u = ctx.seeded.admin_user_id;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(100.00)).await;
    let batch =
        payment_batches::create_batch(&pool, new_batch(&ctx, vec![inv]), Acteur::utilisateur(u))
            .await
            .unwrap()
            .batch
            .expect("lot créé")
            .batch
            .id;

    let mut annulation = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM payment_batches WHERE id = ? FOR UPDATE")
        .bind(batch)
        .fetch_one(&mut *annulation)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE payment_batches SET status = 'cancelled', version = version + 1 WHERE id = ?",
    )
    .bind(batch)
    .execute(&mut *annulation)
    .await
    .unwrap();
    let p = pool.clone();
    let telechargement = tokio::spawn(async move {
        payment_batches::download_pain001(&p, c, batch, Acteur::utilisateur(u)).await
    });
    // Revue de code P2, LOW-3 : la sonde vise le verrou du lot lui-même, comme les deux
    // autres tests de course — une requête brève sur `payment_batches` ne la satisfait pas.
    attendre_blocage(
        &pool,
        &["FROM payment_batches", "FOR UPDATE"],
        &telechargement,
    )
    .await;
    annulation.commit().await.unwrap();

    let r = telechargement.await.unwrap().map(|xml| xml.len());
    assert!(
        matches!(r, Err(DbError::PaymentBatchCancelled { payment_batch_id }) if payment_batch_id == batch),
        "⛔ un lot annulé ne remet jamais son fichier — reçu {r:?}"
    );
    let (date, xml_pose, audits): (Option<chrono::NaiveDateTime>, i64, i64) = sqlx::query_as(
        "SELECT pain001_first_downloaded_at, pain001_xml IS NOT NULL, \
         (SELECT COUNT(*) FROM audit_log WHERE action = 'payment_batch.pain001_downloaded' \
          AND entity_id = pb.id) FROM payment_batches pb WHERE id = ?",
    )
    .bind(batch)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((date, xml_pose, audits), (None, 0, 0), "rien d'écrit");
}

// ===========================================================================
// Story 96-10 (#1880) — le lot « Créé » qui engage la facture, dans sa vue
// ===========================================================================

/// Le lot ouvert que la vue de la fiche nomme : `(id, date d'exécution)`.
async fn lot_ouvert_de(pool: &MySqlPool, ctx: &Ctx, inv: i64) -> Option<(i64, NaiveDate)> {
    supplier_invoices::get_settlement_view(pool, ctx.seeded.company_id, inv)
        .await
        .unwrap()
        .expect("facture")
        .open_payment_batch
}

/// ⛔ AC 1 — la vue nomme le lot `generated` (id et date) tant que la ligne n'est
/// pas libérée ; `None` pour une facture hors lot, un lot annulé, un lot
/// confirmé, une ligne libérée. Le refus du paiement reste celui de `pay`.
#[sqlx::test(migrations = "./test-schema")]
async fn la_vue_nomme_le_lot_cree_qui_engage_la_facture(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let hors = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R0"), dec!(10.00)).await;
    let a = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R1"), dec!(100.00)).await;
    let b = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R2"), dec!(200.00)).await;
    let c = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R3"), dec!(300.00)).await;
    assert_eq!(lot_ouvert_de(&pool, &ctx, hors).await, None, "hors lot");

    let lot_a = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![a, b]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .expect("lot")
    .batch
    .id;
    assert_eq!(
        lot_ouvert_de(&pool, &ctx, a).await,
        Some((lot_a, d(2026, 7, 1)))
    );
    assert_eq!(
        lot_ouvert_de(&pool, &ctx, b).await,
        Some((lot_a, d(2026, 7, 1)))
    );
    assert_eq!(lot_ouvert_de(&pool, &ctx, hors).await, None);

    // Le refus du paiement ne change pas.
    let err = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        a,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 7, 2),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::IllegalStateTransition(_)), "{err:?}");

    // Ligne libérée : plus de lot pour `b`, `a` reste engagée.
    telecharger(&pool, &ctx, lot_a).await;
    payment_batches::release_items(
        &pool,
        ctx.seeded.company_id,
        lot_a,
        payment_batches::ReleaseWhich::One(b),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert_eq!(lot_ouvert_de(&pool, &ctx, b).await, None, "ligne libérée");
    assert!(lot_ouvert_de(&pool, &ctx, a).await.is_some());

    // Lot confirmé : `c` payée par son lot, plus de lot « Créé ».
    let lot_c = confirmed_batch(&pool, &ctx, c, d(2026, 7, 2)).await;
    assert!(lot_c > lot_a);
    assert_eq!(lot_ouvert_de(&pool, &ctx, c).await, None, "lot confirmé");
}

/// AC 1 — un lot annulé ne nomme plus rien ; le lot d'une **autre société** n'est
/// jamais lu (mutation : la lecture sans `pb.company_id`).
#[sqlx::test(migrations = "./test-schema")]
async fn la_vue_ignore_un_lot_annule_et_un_lot_d_une_autre_societe(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let a = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R1"), dec!(100.00)).await;
    let lot = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![a]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .expect("lot")
    .batch
    .id;
    assert!(lot_ouvert_de(&pool, &ctx, a).await.is_some());

    let other = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query("UPDATE payment_batches SET company_id = ? WHERE id = ?")
        .bind(other)
        .bind(lot)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        lot_ouvert_de(&pool, &ctx, a).await,
        None,
        "le lot d'une autre société n'est jamais lu"
    );
    sqlx::query("UPDATE payment_batches SET company_id = ? WHERE id = ?")
        .bind(ctx.seeded.company_id)
        .bind(lot)
        .execute(&pool)
        .await
        .unwrap();

    payment_batches::cancel_batch(
        &pool,
        ctx.seeded.company_id,
        lot,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert_eq!(lot_ouvert_de(&pool, &ctx, a).await, None, "lot annulé");
}

// ===========================================================================
// Story 101-1 (#1843) — le compte débité est suisse ou liechtensteinois,
// ordinaire ; l'agent du débiteur s'écrit par son IID
// ===========================================================================

const IBAN_DE: &str = "DE89370400440532013000";
const IBAN_LI: &str = "LI21088100002324013AA";

/// Pose un IBAN sur le compte source du contexte (forgé en base : la saisie d'un
/// compte à IBAN étranger reste permise).
async fn poser_iban(pool: &MySqlPool, ctx: &Ctx, iban: &str) {
    sqlx::query("UPDATE bank_accounts SET iban = ? WHERE id = ?")
        .bind(iban)
        .bind(ctx.bank_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Compte de lignes écrites par une création de lot : lots, lignes, audit.
async fn ecritures_de_lot(pool: &MySqlPool, ctx: &Ctx) -> (i64, i64, i64) {
    let lots = batch_count(pool, ctx).await;
    let lignes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payment_batch_items")
        .fetch_one(pool)
        .await
        .unwrap();
    let audit: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type LIKE 'payment_batch%'",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    (lots, lignes, audit)
}

/// Refus à la création sur un IBAN étranger : `PaymentBatchAccountNotSwiss`, rien
/// d'écrit (ni lot, ni ligne, ni audit), facture non verrouillée.
#[sqlx::test(migrations = "./test-schema")]
async fn create_batch_refuse_un_compte_a_iban_etranger(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(10.00)).await;
    poser_iban(&pool, &ctx, IBAN_DE).await;
    let avant = ecritures_de_lot(&pool, &ctx).await;

    let err = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("un IBAN allemand ne débite pas un pain.001 suisse");
    assert!(
        matches!(err, DbError::PaymentBatchAccountNotSwiss { bank_account_id } if bank_account_id == ctx.bank_id),
        "{err:?}"
    );
    assert_eq!(err.error_code(), "PAYMENT_BATCH_ACCOUNT_NOT_SWISS");
    assert_eq!(ecritures_de_lot(&pool, &ctx).await, avant, "rien d'écrit");
    let (facture, _) = supplier_invoices::get(&pool, ctx.seeded.company_id, inv)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(facture.status, "open");
}

/// D2-bis : un QR-IBAN débiteur est refusé sous son propre code, rien d'écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn create_batch_refuse_un_compte_a_qr_iban(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(10.00)).await;
    poser_iban(&pool, &ctx, QR_IBAN).await;
    let avant = ecritures_de_lot(&pool, &ctx).await;

    let err = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("un QR-IBAN n'est pas un compte débité");
    assert!(
        matches!(err, DbError::PaymentBatchAccountIsQrIban { bank_account_id } if bank_account_id == ctx.bank_id),
        "{err:?}"
    );
    assert_eq!(err.error_code(), "PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN");
    assert_eq!(ecritures_de_lot(&pool, &ctx).await, avant, "rien d'écrit");
}

/// Un compte liechtensteinois ordinaire passe, et son fichier porte son IID.
#[sqlx::test(migrations = "./test-schema")]
async fn create_batch_accepte_un_compte_liechtensteinois(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(10.00)).await;
    poser_iban(&pool, &ctx, IBAN_LI).await;
    let batch_id = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .unwrap()
    .batch
    .id;
    let xml = telecharger(&pool, &ctx, batch_id).await;
    assert!(xml.contains("<Cd>CHBCC</Cd>") && xml.contains("<MmbId>08810</MmbId>"));
}

/// Un compte suisse ordinaire : le fichier nomme la banque par son IID et ne porte plus
/// `NOTPROVIDED`.
#[sqlx::test(migrations = "./test-schema")]
async fn le_fichier_d_un_compte_suisse_porte_l_iid(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let inv = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(10.00)).await;
    let batch_id = payment_batches::create_batch(
        &pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .unwrap()
    .batch
    .id;
    let xml = telecharger(&pool, &ctx, batch_id).await;
    assert!(xml.contains("<Cd>CHBCC</Cd>") && xml.contains("<MmbId>00762</MmbId>"));
    assert!(!xml.contains("NOTPROVIDED"));
}

/// D3, cas d'usage normal : un lot créé sur un compte suisse, dont le compte reçoit
/// ensuite `iban`, **rend son fichier** au premier téléchargement, avec l'ancienne
/// identification : ni erreur nommée, ni `Invariant`.
async fn telechargement_apres_changement_d_iban(pool: &MySqlPool, iban: &str) {
    let ctx = setup(pool).await;
    let inv = make_invoice(pool, &ctx, Some(IBAN_A), None, Some("R"), dec!(10.00)).await;
    let batch_id = payment_batches::create_batch(
        pool,
        new_batch(&ctx, vec![inv]),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .batch
    .unwrap()
    .batch
    .id;
    poser_iban(pool, &ctx, iban).await;
    let xml = telecharger(pool, &ctx, batch_id).await;
    assert!(xml.contains("<Othr><Id>NOTPROVIDED</Id></Othr>"), "{iban}");
    assert!(!xml.contains("<ClrSysMmbId>"), "{iban}");
}

#[sqlx::test(migrations = "./test-schema")]
async fn le_telechargement_ne_refuse_jamais_un_compte_devenu_etranger(pool: MySqlPool) {
    telechargement_apres_changement_d_iban(&pool, IBAN_DE).await;
}

#[sqlx::test(migrations = "./test-schema")]
async fn le_telechargement_ne_refuse_jamais_un_compte_devenu_a_qr_iban(pool: MySqlPool) {
    telechargement_apres_changement_d_iban(&pool, QR_IBAN).await;
}

/// Un IBAN valide (clé recalculée) de pays `pays` dont le BBAN commence par `bban`.
fn iban_valide(pays: &str, bban: &str) -> String {
    let rearrange = format!("{bban}{pays}00");
    let reste = rearrange
        .chars()
        .map(|c| c.to_digit(36).unwrap())
        .fold(0u64, |acc, v| {
            if v >= 10 {
                (acc * 100 + u64::from(v)) % 97
            } else {
                (acc * 10 + u64::from(v)) % 97
            }
        });
    format!("{pays}{:02}{bban}", 98 - reste)
}

/// AC-7 — parité : `debtor_agent_iid` (la fonction du fichier et de `create_batch`) rend
/// l'IID de `Iban::bank_clearing_number` pour un CH/LI ordinaire ; un QR-IBAN (jugé par
/// `QrIban::new`, jamais par une plage recopiée) est refusé comme tel ; un IBAN d'un
/// autre pays est refusé des deux côtés. Jeu d'IBAN **valides** seulement : les bornes
/// 29999, 30000, 31999 et 32000 ont leur clé recalculée.
#[test]
fn l_iid_du_fichier_est_celui_de_iban_bank_clearing_number() {
    use kesh_core::types::{Iban, QrIban};
    use kesh_payment::pain001::{PaymentError, debtor_agent_iid};

    let mut jeu: Vec<String> = vec![
        "CH9300762011623852957".into(), // IID à zéro de tête
        "CH5604835012345678009".into(),
        IBAN_LI.into(),
        QR_IBAN.into(),
    ];
    for iid in ["29999", "30000", "31999", "32000", "00001", "08810"] {
        jeu.push(iban_valide("CH", &format!("{iid}000000000000")));
    }
    jeu.push(iban_valide("LI", "3000000000000000A"));
    for iban in &jeu {
        let valide = Iban::new(iban).unwrap_or_else(|e| panic!("{iban} : {e:?}"));
        match QrIban::new(iban) {
            Ok(_) => assert_eq!(
                debtor_agent_iid(iban),
                Err(PaymentError::DebtorIbanIsQrIban),
                "{iban}"
            ),
            Err(_) => assert_eq!(
                debtor_agent_iid(iban).ok(),
                valide.bank_clearing_number(),
                "{iban}"
            ),
        }
    }
    // Les deux côtés refusent un IBAN d'un autre pays.
    let de = Iban::new(IBAN_DE).unwrap();
    assert_eq!(de.bank_clearing_number(), None);
    assert_eq!(
        debtor_agent_iid(IBAN_DE),
        Err(PaymentError::DebtorIbanNotSwiss)
    );
}

/// Story 106-4 (#906, AC8) — `list` pagine et trie de façon stable : à `created_at` égal,
/// l'`id` départage (ordre total), si bien que deux pages ne se chevauchent pas ; le total et
/// les lots ne comptent que la société demandée. Test de fixation : aucun code de production
/// n'a changé.
#[sqlx::test(migrations = "./test-schema")]
async fn list_pagine_avec_un_ordre_total_et_borne_a_la_societe(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let mut ids: Vec<i64> = Vec::new();
    for i in 0..7 {
        let inv = make_invoice(
            &pool,
            &ctx,
            Some(IBAN_A),
            None,
            Some(&format!("R{i}")),
            dec!(10.00),
        )
        .await;
        let outcome = payment_batches::create_batch(
            &pool,
            new_batch(&ctx, vec![inv]),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .unwrap();
        ids.push(outcome.batch.expect("lot créé").batch.id);
    }
    // Égalité forcée : seul l'`id` ordonne.
    sqlx::query(
        "UPDATE payment_batches SET created_at = '2026-01-01 00:00:00.000' WHERE company_id = ?",
    )
    .bind(ctx.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();

    // Un lot d'une autre société (insertion directe : `seed_accounting_company` ne se rappelle pas).
    let autre: i64 = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let autre_banque: i64 =
        sqlx::query("INSERT INTO bank_accounts (company_id, bank_name, iban) VALUES (?, 'Autre banque', 'CH5604835012345678009')")
            .bind(autre)
            .execute(&pool)
            .await
            .unwrap()
            .last_insert_id() as i64;
    let lot_autre: i64 = sqlx::query(
        "INSERT INTO payment_batches (company_id, bank_account_id, requested_execution_date, \
         msg_id, payment_info_id, created_at) VALUES (?, ?, '2026-07-01', 'KESH-AUTRE', 'PMT-AUTRE', '2026-01-01 00:00:00.000')",
    )
    .bind(autre)
    .bind(autre_banque)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    let mut attendu: Vec<i64> = ids.clone();
    attendu.sort_unstable_by(|a, b| b.cmp(a));
    let page = |limit: i64, offset: i64| {
        let pool = pool.clone();
        let company = ctx.seeded.company_id;
        async move {
            let (items, total) = payment_batches::list(&pool, company, limit, offset)
                .await
                .unwrap();
            (items.iter().map(|b| b.id).collect::<Vec<i64>>(), total)
        }
    };

    let (p0, total) = page(3, 0).await;
    assert_eq!(total, 7, "le total ne compte que la société demandée");
    assert_eq!(p0, attendu[0..3], "les 3 plus récents, l'id départage");
    let (p1, total) = page(3, 3).await;
    assert_eq!(total, 7);
    assert_eq!(p1, attendu[3..6], "les 3 suivants, sans doublon");
    let (p2, _) = page(3, 6).await;
    assert_eq!(p2, attendu[6..7], "un seul lot en dernière page");
    let (p3, total) = page(3, 9).await;
    assert!(p3.is_empty(), "au-delà du total : liste vide");
    assert_eq!(total, 7);
    assert!(
        !p0.iter().chain(&p1).chain(&p2).any(|id| *id == lot_autre),
        "un lot d'une autre société n'entre pas"
    );
}

// ---------------------------------------------------------------------------
// #2297 — un nom trop long pour la banque se dit à la création du lot
// ---------------------------------------------------------------------------

/// Pose le nom d'un contact par SQL : la saisie n'admet plus un nom trop long, mais une
/// ancienne version ou une sauvegarde a pu en laisser.
async fn poser_nom(pool: &MySqlPool, contact_id: i64, nom: &str) {
    sqlx::query("UPDATE contacts SET name = ? WHERE id = ?")
        .bind(nom)
        .bind(contact_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Un second fournisseur, nommé par SQL.
async fn autre_fournisseur(pool: &MySqlPool, ctx: &Ctx, nom: &str) -> i64 {
    sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', ?, FALSE, TRUE)",
    )
    .bind(ctx.seeded.company_id)
    .bind(nom)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Une facture payable du fournisseur `contact_id`.
async fn facture_de(pool: &MySqlPool, ctx: &Ctx, contact_id: i64) -> i64 {
    let id = make_invoice(pool, ctx, Some(IBAN_A), None, Some("N"), dec!(10.00)).await;
    sqlx::query("UPDATE supplier_invoices SET contact_id = ? WHERE id = ?")
        .bind(contact_id)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    id
}

async fn creer(pool: &MySqlPool, ctx: &Ctx, ids: Vec<i64>) -> payment_batches::CreateBatchOutcome {
    payment_batches::create_batch(
        pool,
        new_batch(ctx, ids),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
}

async fn telechargement(pool: &MySqlPool, ctx: &Ctx, batch_id: i64) -> Result<String, DbError> {
    payment_batches::download_pain001(
        pool,
        ctx.seeded.company_id,
        batch_id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
}

const NOM_TROP_LONG: &str = "SUPPLIER_INVOICE_CREDITOR_NAME_TOO_LONG";

/// AC-1, AC-2 — aucun lot, ni ligne, ni audit ; tous les fournisseurs en cause nommés,
/// dans l'ordre de la demande ; la facture valide n'est pas dans `failed[]`.
#[sqlx::test(migrations = "./test-schema")]
async fn a_long_creditor_name_creates_no_batch_and_names_all(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let bonne = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(50.00)).await;
    let nom1 = "x".repeat(71);
    let nom2 = "é".repeat(83);
    let c1 = autre_fournisseur(&pool, &ctx, &nom1).await;
    let c2 = autre_fournisseur(&pool, &ctx, &nom2).await;
    let f1 = facture_de(&pool, &ctx, c1).await;
    let f2 = facture_de(&pool, &ctx, c2).await;
    let avant = ecritures_de_lot(&pool, &ctx).await;

    let outcome = creer(&pool, &ctx, vec![f2, bonne, f1]).await;

    assert!(
        outcome.batch.is_none(),
        "aucun lot, même pour la facture valide"
    );
    let refus: Vec<_> = outcome
        .failed
        .iter()
        .map(|f| {
            (
                f.supplier_invoice_id,
                f.error_code.as_str(),
                f.details.clone().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        refus,
        vec![
            (
                f2,
                NOM_TROP_LONG,
                serde_json::json!({
                    "contactId": c2, "contactName": nom2, "length": 83, "maxLength": 70
                })
            ),
            (
                f1,
                NOM_TROP_LONG,
                serde_json::json!({
                    "contactId": c1, "contactName": nom1, "length": 71, "maxLength": 70
                })
            ),
        ]
    );
    assert_eq!(ecritures_de_lot(&pool, &ctx).await, avant, "rien d'écrit");
}

/// AC-3 — une facture déjà refusée pour un autre motif garde ce motif et ne bloque pas
/// le lot des autres, même si son fournisseur a un nom trop long. (Filet.)
#[sqlx::test(migrations = "./test-schema")]
async fn another_refusal_comes_before_the_name(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let bonne = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(50.00)).await;
    let long = autre_fournisseur(&pool, &ctx, &"x".repeat(71)).await;
    let sans_iban = facture_de(&pool, &ctx, long).await;
    sqlx::query("UPDATE supplier_invoices SET creditor_iban = NULL WHERE id = ?")
        .bind(sans_iban)
        .execute(&pool)
        .await
        .unwrap();
    // Le dernier des autres motifs : la dette au compte de banque du lot.
    let dette = facture_de(&pool, &ctx, long).await;
    sqlx::query(
        "UPDATE journal_entry_lines jel \
         JOIN supplier_invoices si ON si.purchase_journal_entry_id = jel.entry_id \
         SET jel.account_id = ? WHERE si.id = ? AND jel.credit > 0",
    )
    .bind(ctx.seeded.accounts["1100"])
    .bind(dette)
    .execute(&pool)
    .await
    .unwrap();

    let outcome = creer(&pool, &ctx, vec![sans_iban, dette, bonne]).await;

    let lot = outcome.batch.as_ref().expect("le lot des autres existe");
    assert_eq!(lot.items.len(), 1);
    assert_eq!(lot.items[0].supplier_invoice_id, bonne);
    assert_eq!(
        code_de(&outcome, sans_iban).as_deref(),
        Some("NO_PAYMENT_COORDINATES")
    );
    assert_eq!(
        code_de(&outcome, dette).as_deref(),
        Some("SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT")
    );
}

/// AC-1, AC-4 — le nom raccourci à 70, la même demande crée le lot des deux factures.
#[sqlx::test(migrations = "./test-schema")]
async fn the_batch_is_created_once_the_name_is_shortened(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let bonne = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(50.00)).await;
    let long = autre_fournisseur(&pool, &ctx, &"é".repeat(71)).await;
    let f = facture_de(&pool, &ctx, long).await;
    assert!(creer(&pool, &ctx, vec![f, bonne]).await.batch.is_none());

    poser_nom(&pool, long, &"é".repeat(70)).await;
    let outcome = creer(&pool, &ctx, vec![f, bonne]).await;

    assert!(outcome.failed.is_empty());
    let lot = outcome.batch.expect("lot créé");
    let ids: Vec<i64> = lot.items.iter().map(|i| i.supplier_invoice_id).collect();
    assert_eq!(ids, vec![f, bonne]);
    telecharger(&pool, &ctx, lot.batch.id).await;
}

/// AC-7 — un fichier gardé se rend à l'identique, même si les noms se sont allongés.
/// (Filet.)
#[sqlx::test(migrations = "./test-schema")]
async fn a_kept_file_ignores_a_longer_name(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let f = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(50.00)).await;
    let lot = creer(&pool, &ctx, vec![f]).await.batch.unwrap().batch.id;
    let premier = telecharger(&pool, &ctx, lot).await;
    poser_nom(&pool, ctx.supplier_id, &"x".repeat(200)).await;
    sqlx::query("UPDATE companies SET name = ? WHERE id = ?")
        .bind("y".repeat(200))
        .bind(ctx.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(telecharger(&pool, &ctx, lot).await, premier);
}

/// AC-4 — 71 caractères en base, 70 dans le fichier (un invisible retiré) : le nom passe
/// à la création et au téléchargement, celui de la société au téléchargement. (Filet.)
#[sqlx::test(migrations = "./test-schema")]
async fn a_name_that_fits_once_cleaned_creates_and_downloads(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let nom = format!("{}\u{200B}{}", "é".repeat(35), "é".repeat(35));
    poser_nom(&pool, ctx.supplier_id, &nom).await;
    sqlx::query("UPDATE companies SET name = ? WHERE id = ?")
        .bind(format!("{}\u{200B}{}", "ü".repeat(35), "ü".repeat(35)))
        .bind(ctx.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let f = make_invoice(&pool, &ctx, Some(IBAN_A), None, Some("B"), dec!(50.00)).await;
    let outcome = creer(&pool, &ctx, vec![f]).await;
    assert!(outcome.failed.is_empty(), "{:?}", outcome.failed);
    let xml = telechargement(&pool, &ctx, outcome.batch.unwrap().batch.id)
        .await
        .expect("le fichier se produit");
    assert!(xml.contains(&format!("<Nm>{}</Nm>", "é".repeat(70))));
    assert!(xml.contains(&format!("<Nm>{}</Nm>", "ü".repeat(70))));
}
