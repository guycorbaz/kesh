//! Tests d'intégration des factures fournisseurs & règlement binaire (Story 12.2, #191).
//!
//! Vérifie bout-en-bout (DB éphémère) que :
//! - `create` poste l'écriture d'achat (D charge / D 1171 / C 2000), total = TTC, statut `open` ;
//! - `pay` (compte interne / virement) poste D 2000 / C contrepartie → **solde 2000 = 0**, statut `paid` ;
//! - `cancel` contre-passe l'écriture d'achat, statut `cancelled` ;
//! - les cas interdits sont refusés (config absente, déjà payée/annulée, compte étranger, non-fournisseur).
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une DB éphémère par test).

/// Story 35-5a0 — la date du jour de l'horloge de test.
#[allow(dead_code)]
#[path = "support/jour.rs"]
mod jour;

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::contact::{ContactType, NewContact};
use kesh_db::entities::{
    NewBankAccount, NewSupplierInvoice, NewSupplierInvoiceLine, SettlementChoice,
};
use kesh_db::errors::DbError;
use kesh_db::repositories::{bank_accounts, contacts, supplier_invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

#[path = "support/document_group.rs"]
mod document_group;
use document_group::{lignes_du_groupe, poser_groupe_document};

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

/// Contexte de test : compte 1171 dédié, settings (payable=2000, recoverable=1171),
/// fournisseur, et le compte de charge 4000.
struct Ctx {
    seeded: SeededCompany,
    supplier_id: i64,
    /// id du compte 1171 (impôt préalable / TVA récupérable).
    recoverable_id: i64,
}

async fn setup(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.unwrap();

    // Compte 1171 dédié (impôt préalable, Asset) — distinct de 2000 pour isoler le solde créanciers.
    let recoverable_id = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, '1171', 'Impôt préalable', 'Asset')",
    )
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    // Config : créanciers 2000 + TVA récupérable 1171 (le seed a posé recoverable=2000, on corrige).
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
            default_payment_terms: Some("30".into()),
            default_payment_terms_days: None,
            language: None,
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .expect("create supplier")
    .id;

    Ctx {
        seeded,
        supplier_id,
        recoverable_id,
    }
}

/// Story 48-12a (#975) — un numéro du fournisseur unique par appel : la règle
/// anti-doublon refuse le même numéro du même fournisseur dans la même année.
fn numero_unique(prefixe: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    format!("{prefixe}-{}", N.fetch_add(1, Ordering::Relaxed))
}

fn one_line(ctx: &Ctx, unit_price: Decimal, vat_rate: Decimal) -> NewSupplierInvoice {
    NewSupplierInvoice {
        prices_include_vat: false,
        company_id: ctx.seeded.company_id,
        contact_id: ctx.supplier_id,
        supplier_invoice_number: Some(numero_unique("FF-2026")),
        invoice_date: d(2026, 6, 15),
        due_date: Some(d(2026, 7, 15)),
        creditor_iban: None,
        creditor_qr_iban: None,
        payment_reference: None,
        expected_payment_amount: None,
        project_id: None,
        lines: vec![NewSupplierInvoiceLine {
            vat_code_id: None,
            vat_amount: None,
            declared_base_amount: None,
            description: "Prestation".into(),
            quantity: dec!(1),
            unit_price,
            vat_rate,
            expense_account_id: ctx.seeded.accounts["4000"],
        }],
    }
}

/// Solde net d'un compte (Σ débit - Σ crédit) sur toutes les écritures de la company.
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
async fn create_posts_purchase_entry_open(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(1000.00), dec!(8.10)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("create supplier invoice");

    assert_eq!(created.invoice.status, "open");
    // TTC = 1000 + 81 = 1081.
    assert_eq!(created.invoice.total_amount, dec!(1081.00));
    assert!(
        created
            .invoice
            .purchase_journal_entry_id
            .is_some_and(|id| id > 0)
    );

    // D 4000=1000, D 1171=81, C 2000=1081.
    let charge = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["4000"]).await;
    let vat = account_balance(&pool, ctx.seeded.company_id, ctx.recoverable_id).await;
    let payable = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["2000"]).await;
    assert_eq!(charge, dec!(1000.00));
    assert_eq!(vat, dec!(81.00));
    assert_eq!(payable, dec!(-1081.00)); // crédité.
}

#[sqlx::test(migrations = "./test-schema")]
async fn pay_internal_account_settles_payable_to_zero(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(1000.00), dec!(8.10)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();

    let paid = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("pay internal");

    assert_eq!(paid.invoice.status, "paid");
    assert_eq!(
        paid.invoice.settlement_type.as_deref(),
        Some("internal_account")
    );
    assert!(paid.invoice.paid_at.is_some());

    // Solde créanciers 2000 = 0 (C 1081 à l'achat, D 1081 au règlement).
    let payable = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["2000"]).await;
    assert_eq!(payable, dec!(0.00));
    // Caisse 1000 créditée de 1081.
    let cash = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["1000"]).await;
    assert_eq!(cash, dec!(-1081.00));
}

#[sqlx::test(migrations = "./test-schema")]
async fn pay_bank_transfer_uses_journal_account(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    // Compte bancaire lié au compte grand livre 1100.
    let bank = bank_accounts::create(
        &pool,
        NewBankAccount {
            company_id: ctx.seeded.company_id,
            bank_name: "Banque Test".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(ctx.seeded.accounts["1100"])
        .bind(bank.id)
        .execute(&pool)
        .await
        .unwrap();

    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(500.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();

    let paid = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::BankTransfer {
            bank_account_id: bank.id,
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("pay bank transfer");

    assert_eq!(paid.invoice.status, "paid");
    assert_eq!(
        paid.invoice.settlement_type.as_deref(),
        Some("bank_transfer")
    );
    assert_eq!(paid.invoice.settlement_bank_account_id, Some(bank.id));

    // Solde 2000 = 0 ; banque 1100 créditée de 500 (taux 0 → pas de TVA).
    let payable = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["2000"]).await;
    assert_eq!(payable, dec!(0.00));
    let bank_bal = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["1100"]).await;
    assert_eq!(bank_bal, dec!(-500.00));
}

#[sqlx::test(migrations = "./test-schema")]
async fn cancel_reverses_purchase_entry(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(1000.00), dec!(8.10)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();

    let cancelled = supplier_invoices::cancel(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("cancel");
    assert_eq!(cancelled.invoice.status, "cancelled");

    // Après contre-passation, tous les comptes touchés reviennent à 0.
    let charge = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["4000"]).await;
    let vat = account_balance(&pool, ctx.seeded.company_id, ctx.recoverable_id).await;
    let payable = account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["2000"]).await;
    assert_eq!(charge, dec!(0.00));
    assert_eq!(vat, dec!(0.00));
    assert_eq!(payable, dec!(0.00));

    // Story 25-3-c (#454) : une VRAIE contre-passation, liée à l'achat — que
    // le grand livre présente désormais comme déjà contre-passée.
    let purchase = created
        .invoice
        .purchase_journal_entry_id
        .expect("écriture d'achat");
    let reverses: Option<i64> = sqlx::query_scalar(
        "SELECT reverses_entry_id FROM journal_entries \
         WHERE company_id = ? AND reverses_entry_id IS NOT NULL",
    )
    .bind(ctx.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reverses, Some(purchase));
    let blocker = kesh_db::repositories::journal_entries::reversal_blocker(
        &mut pool.acquire().await.unwrap(),
        ctx.seeded.company_id,
        purchase,
    )
    .await
    .unwrap();
    assert_eq!(
        blocker.map(|h| h.0),
        Some(kesh_db::errors::ReversalBlocker::AlreadyReversed)
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn create_without_payable_account_fails_config(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    // Retirer le compte créanciers configuré.
    sqlx::query("UPDATE company_invoice_settings SET default_payable_account_id = NULL WHERE company_id = ?")
        .bind(ctx.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();

    let err = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(1000.00), dec!(8.10)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::ConfigurationRequired(_)));
}

#[sqlx::test(migrations = "./test-schema")]
async fn pay_cancelled_invoice_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    supplier_invoices::cancel(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();

    let err = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::IllegalStateTransition(_)));
}

/// ⛔ **Un compte de charge du MAUVAIS TYPE est refusé à la création.**
///
/// Jumeau du test ci-dessous, sur l'autre moitié du même `match`. Le commentaire
/// de la garde affirme « de type Expense (AC6 — sinon l'écriture débiterait un
/// Passif/Actif) » : sans ce test, cette moitié-là n'était tenue par **rien**.
///
/// ⛔ Relevé en passe 5 de revue de code de la Story 24-5 (#375), finding P5-7 —
/// par mutation : remplacer `Some((true, true, ref t)) if t == "Expense"` par
/// `Some((true, true, _))` laissait les 20 tests du binaire au vert. Défaut
/// préexistant, mais la passe 4 avait réécrit ce `match` et son commentaire sans
/// voir que la moitié de ce qu'il affirme n'était exercée par personne.
#[sqlx::test(migrations = "./test-schema")]
async fn create_with_non_expense_account_is_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;

    // 1000 est un Asset, actif et postable : seul le TYPE doit le faire refuser.
    let mut new = one_line(&ctx, dec!(100.00), dec!(0));
    new.lines[0].expense_account_id = ctx.seeded.accounts["1000"];

    let err = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, DbError::InactiveOrInvalidAccounts),
        "got {err:?}"
    );
}

/// ⛔ **Un compte de CHARGE non imputable est refusé à la création.**
///
/// Le type ne suffit pas : les comptes de clôture 9000/9100/9200 sont eux-mêmes
/// typés `Expense` — c'est le fait fondateur de la Story 24-5 — donc la garde
/// `t == "Expense"` les laissait passer. Ce flux écrit avec
/// `enforce_postable = false` : le `SELECT active, postable, account_type` est
/// le seul contrôle.
///
/// ⛔ Trouvé APRÈS la passe 4 de revue de code (#375), en refaisant l'énumération
/// exhaustive des appels à `journal_entries::create_in_tx` que cette passe avait
/// déclarée « rapide ». Cinquième chemin d'écriture de la story.
#[sqlx::test(migrations = "./test-schema")]
async fn create_with_non_postable_expense_account_is_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;

    // Le compte de charge de `one_line` reste ACTIF et de type Expense — c'est
    // `postable` seul qui doit refuser.
    sqlx::query("UPDATE accounts SET postable = FALSE WHERE id = ?")
        .bind(ctx.seeded.accounts["4000"])
        .execute(&pool)
        .await
        .unwrap();

    let err = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    // Story 15-5a (#429) — réécrit à dessein : le refus porte son vrai nom et
    // nomme le compte (auparavant `InactiveOrInvalidAccounts`).
    assert_eq!(
        named_non_postable(&err),
        vec![(ctx.seeded.accounts["4000"], "4000".to_string())],
        "got {err:?}"
    );
}

/// Story 15-5a — `(id, numéro)` des comptes nommés par un `AccountsNotPostable`,
/// ou panique sur toute autre erreur.
fn named_non_postable(err: &DbError) -> Vec<(i64, String)> {
    match err {
        DbError::AccountsNotPostable(list) => list
            .iter()
            .map(|a| (a.account_id, a.account_number.clone()))
            .collect(),
        other => panic!("attendu AccountsNotPostable, obtenu {other:?}"),
    }
}

/// Story 15-5a — un second compte de charge, actif et imputable.
async fn second_expense_account(pool: &MySqlPool, ctx: &Ctx, number: &str) -> i64 {
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, 'Charge 2', 'Expense')",
    )
    .bind(ctx.seeded.company_id)
    .bind(number)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

async fn set_flag(pool: &MySqlPool, account_id: i64, column: &str, value: bool) {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE accounts SET {column} = ? WHERE id = ?"
    )))
    .bind(value)
    .bind(account_id)
    .execute(pool)
    .await
    .unwrap();
}

/// Story 15-5a (AC4) — un compte de charge ARCHIVÉ reste
/// `InactiveOrInvalidAccounts` (cause (a)).
#[sqlx::test(migrations = "./test-schema")]
async fn create_with_archived_expense_account_is_inactive_or_invalid(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    set_flag(&pool, ctx.seeded.accounts["4000"], "active", false).await;
    let err = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, DbError::InactiveOrInvalidAccounts),
        "got {err:?}"
    );
}

/// Story 15-5a (AC4, finding M4) — un compte d'ACTIF non imputable proposé
/// comme compte de charge cumule (a) mauvais type et (b) non imputable : la
/// cause (a) prime.
#[sqlx::test(migrations = "./test-schema")]
async fn create_with_non_postable_asset_as_expense_is_inactive_or_invalid(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    set_flag(&pool, ctx.seeded.accounts["1000"], "postable", false).await;
    let mut new = one_line(&ctx, dec!(100.00), dec!(0));
    new.lines[0].expense_account_id = ctx.seeded.accounts["1000"];
    let err = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, DbError::InactiveOrInvalidAccounts),
        "got {err:?}"
    );
}

/// Story 15-5a (AC4, C22) — deux lignes sur deux comptes de charge non
/// imputables : UN seul refus les nomme tous deux, triés par numéro.
#[sqlx::test(migrations = "./test-schema")]
async fn create_with_two_non_postable_expense_lines_names_both(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let other = second_expense_account(&pool, &ctx, "4400").await;
    let first = ctx.seeded.accounts["4000"];
    set_flag(&pool, first, "postable", false).await;
    set_flag(&pool, other, "postable", false).await;

    let mut new = one_line(&ctx, dec!(100.00), dec!(0));
    let mut second = new.lines[0].clone();
    second.expense_account_id = other;
    // Ordre des lignes inverse de l'ordre des numéros : le refus trie.
    new.lines.insert(0, second);
    let err = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert_eq!(
        named_non_postable(&err),
        vec![(first, "4000".to_string()), (other, "4400".to_string())]
    );
}

/// Story 15-5a (C22) — ordre des passes : la FORME de toutes les lignes est
/// jugée avant les COMPTES. Ligne 1 au compte non imputable, ligne 2 de
/// quantité nulle → refus de forme.
#[sqlx::test(migrations = "./test-schema")]
async fn create_form_of_later_line_wins_over_non_postable_account(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    set_flag(&pool, ctx.seeded.accounts["4000"], "postable", false).await;
    let other = second_expense_account(&pool, &ctx, "4400").await;

    let mut new = one_line(&ctx, dec!(100.00), dec!(0));
    let mut bad = new.lines[0].clone();
    bad.expense_account_id = other;
    bad.quantity = dec!(0);
    new.lines.push(bad);
    let err = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, DbError::IllegalStateTransition(_)),
        "got {err:?}"
    );
}

/// Story 15-5a (C22) — ligne 1 au compte ARCHIVÉ, ligne 2 de prix négatif →
/// refus de forme (seul changement d'ordre observable de la story).
#[sqlx::test(migrations = "./test-schema")]
async fn create_form_of_later_line_wins_over_archived_account(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    set_flag(&pool, ctx.seeded.accounts["4000"], "active", false).await;
    let other = second_expense_account(&pool, &ctx, "4400").await;

    let mut new = one_line(&ctx, dec!(100.00), dec!(0));
    let mut bad = new.lines[0].clone();
    bad.expense_account_id = other;
    bad.unit_price = dec!(-5);
    new.lines.push(bad);
    let err = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, DbError::IllegalStateTransition(_)),
        "got {err:?}"
    );
}

/// Story 15-5a (AC4) — règlement fournisseur sur un compte interne ARCHIVÉ :
/// `InactiveOrInvalidAccounts` (cause (a)).
#[sqlx::test(migrations = "./test-schema")]
async fn pay_with_archived_account_is_inactive_or_invalid(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    set_flag(&pool, ctx.seeded.accounts["1000"], "active", false).await;
    let err = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, DbError::InactiveOrInvalidAccounts),
        "got {err:?}"
    );
}

/// ⛔ **Un compte de contrepartie NON IMPUTABLE est refusé.**
///
/// Jumeau du test de `invoice_settlement.rs` : `pay` écrit sans la garde de
/// postabilité de la 14-3b, donc son `SELECT active, postable` est le seul
/// contrôle. Ici l'écran filtrait déjà `active && postable`, si bien que le trou
/// n'était atteignable que par appel direct à l'API — raison de plus pour que le
/// test existe : *rien d'autre n'en fait foi.*
///
/// ⛔ Trouvé par le grep de propagation du finding P3-1 (passe 3 de revue de code
/// de la Story 24-5, #375), qui a rendu ce site à côté de son jumeau client.
#[sqlx::test(migrations = "./test-schema")]
async fn pay_with_non_postable_account_is_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();

    // Le compte reste ACTIF — c'est `postable` seul qui doit refuser.
    sqlx::query("UPDATE accounts SET postable = FALSE WHERE id = ?")
        .bind(ctx.seeded.accounts["1000"])
        .execute(&pool)
        .await
        .unwrap();

    let err = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    // Story 15-5a (#429) — réécrit à dessein : `AccountsNotPostable` nommant le
    // compte (auparavant `InactiveOrInvalidAccounts`).
    assert_eq!(
        named_non_postable(&err),
        vec![(ctx.seeded.accounts["1000"], "1000".to_string())],
        "got {err:?}"
    );
}

/// ⛔ **Story 25-3-c (#454) — une facture PAYÉE s'annule**, et son règlement en
/// est DÉTACHÉ (arbitrage du 2026-09-26) : il reste au grand livre, sans
/// contre-passation, sans propriétaire — un paiement sans facture. Ce test
/// posait l'ancien comportement (refus) ; il est réécrit, non supprimé.
#[sqlx::test(migrations = "./test-schema")]
async fn cancel_paid_invoice_detaches_its_settlement(pool: MySqlPool) {
    use kesh_db::errors::ReversalBlocker;
    use kesh_db::repositories::journal_entries;

    let ctx = setup(&pool).await;
    let (c, u) = (ctx.seeded.company_id, ctx.seeded.admin_user_id);
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(8.10)),
        Acteur::utilisateur(u),
    )
    .await
    .unwrap();
    let paid = supplier_invoices::pay(
        &pool,
        c,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 6, 20),
        Acteur::utilisateur(u),
    )
    .await
    .unwrap();
    let settlement = paid.invoice.settlement_journal_entry_id.unwrap();

    let cancelled = supplier_invoices::cancel(&pool, c, created.invoice.id, Acteur::utilisateur(u))
        .await
        .expect("une facture payée s'annule");
    let inv = &cancelled.invoice;
    assert_eq!(inv.status, "cancelled");
    assert!(inv.settlement_type.is_none());
    assert!(inv.settlement_bank_account_id.is_none());
    assert!(inv.settlement_account_id.is_none());
    assert!(
        inv.settlement_journal_entry_id.is_none(),
        "règlement détaché"
    );
    assert!(inv.paid_at.is_none());

    // L'écriture de règlement existe toujours, et n'est pas contre-passée.
    assert_eq!(
        count(
            &pool,
            &format!("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = {settlement}")
        )
        .await,
        0
    );
    // Soldes : charge et TVA à zéro, 2000 débiteur du TTC, caisse créditée.
    let ttc = dec!(108.10);
    assert_eq!(
        account_balance(&pool, c, ctx.seeded.accounts["4000"]).await,
        dec!(0.00)
    );
    assert_eq!(
        account_balance(&pool, c, ctx.recoverable_id).await,
        dec!(0.00)
    );
    assert_eq!(
        account_balance(&pool, c, ctx.seeded.accounts["2000"]).await,
        ttc
    );
    assert_eq!(
        account_balance(&pool, c, ctx.seeded.accounts["1000"]).await,
        -ttc
    );

    // ⛔ La preuve du détachement : plus de propriétaire, et la
    // contre-passation à la main passe.
    let motifs =
        journal_entries::reversal_blockers(&mut pool.acquire().await.unwrap(), c, settlement)
            .await
            .unwrap();
    assert!(
        !motifs
            .iter()
            .any(|(b, _, _)| *b == ReversalBlocker::OwnedBySupplierInvoice),
        "le règlement n'appartient plus à la facture : {motifs:?}"
    );
    // ⛔ Story 15-8a (#532, C-15-8-20) — mais il ne se MODIFIE pas : c'est une
    // sortie de banque réelle. Plus aucune colonne ne le référence ; la garde
    // de modification le reconnaît à la trace d'audit de l'annulation (dette
    // #541). Chemin réel (create → pay → cancel), et non une trace posée à la
    // main : c'est aussi ce qui vérifie la comparaison `JSON_VALUE(...) = ?`.
    {
        use kesh_db::entities::{NewJournalEntry, NewJournalEntryLine};
        use kesh_db::errors::ModificationGuard;
        let attendu = ModificationGuard::DetachedSupplierSettlement {
            supplier_invoice_id: created.invoice.id,
            // Story 33-1b (#926) : la forme courte, le numéro interne d'abord.
            supplier_invoice_label: created.invoice.internal_number.clone(),
        };
        let mut conn = pool.acquire().await.unwrap();
        let garde = journal_entries::modification_guard(&mut conn, c, settlement)
            .await
            .unwrap();
        drop(conn);
        assert_eq!(garde, Some(attendu.clone()));

        let current = journal_entries::find_by_id(&pool, c, settlement)
            .await
            .unwrap()
            .unwrap();
        let corps = NewJournalEntry {
            company_id: c,
            entry_date: current.entry.entry_date,
            journal: current.entry.journal,
            description: "Tentative de réécriture".into(),
            project_id: None,
            lines: current
                .lines
                .iter()
                .map(|l| NewJournalEntryLine {
                    account_id: l.account_id,
                    debit: l.debit,
                    credit: l.credit,
                    project_id: l.project_id,
                    foreign: None,
                    vat: None,
                })
                .collect(),
        };
        let err = journal_entries::update(
            &pool,
            c,
            settlement,
            current.entry.version,
            kesh_db::entities::audit_log::Acteur::utilisateur(u),
            corps,
        )
        .await
        .expect_err("le paiement détaché ne se modifie pas");
        assert!(
            matches!(&err, DbError::EntryNotModifiable(g) if *g == attendu),
            "got {err:?}"
        );
    }

    journal_entries::reverse(
        &pool,
        c,
        settlement,
        kesh_db::entities::audit_log::Acteur::utilisateur(u),
        crate::jour::aujourd_hui_test(),
    )
    .await
    .expect("un paiement sans facture se contre-passe depuis sa fiche");

    // L'audit garde le lien que la colonne a perdu.
    let details: serde_json::Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'supplier_invoice.cancelled' \
         AND entity_id = ?",
    )
    .bind(created.invoice.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["previousStatus"], "paid");
    assert_eq!(details["settlementJournalEntryId"], settlement);
    assert_eq!(details["settlementType"], "internal_account");

    // L'annulation du règlement n'a plus d'objet.
    let err =
        supplier_invoices::cancel_settlement(&pool, c, created.invoice.id, Acteur::utilisateur(u))
            .await
            .expect_err("plus de règlement");
    assert!(
        matches!(
            err,
            DbError::SettlementNotCancellable {
                blocker: kesh_db::errors::SettlementCancelBlocker::SupplierInvoiceNotPaid
            }
        ),
        "got {err:?}"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn create_non_supplier_contact_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    // Contact client (is_supplier=false).
    let client_id = contacts::create(
        &pool,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: ctx.seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: "Client SA".into(),
            first_name: None,
            last_name: None,
            is_client: true,
            is_supplier: false,
            address: None,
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

    let mut new = one_line(&ctx, dec!(100.00), dec!(0));
    new.contact_id = client_id;
    let err = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::IllegalStateTransition(_)));
}

#[sqlx::test(migrations = "./test-schema")]
async fn pay_foreign_internal_account_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();

    // Compte appartenant à une AUTRE company (company minimale, sans user pour
    // éviter le conflit uq_users_username global).
    let other_company_id = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Ailleurs\n1200 Genève', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let foreign_account_id = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, '1000', 'Caisse autre', 'Asset')",
    )
    .bind(other_company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let err = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: foreign_account_id,
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::InactiveOrInvalidAccounts));
}

#[sqlx::test(migrations = "./test-schema")]
async fn pay_already_paid_invoice_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let internal = SettlementChoice::InternalAccount {
        account_id: ctx.seeded.accounts["1000"],
    };
    supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        internal,
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    // Double paiement refusé.
    let err = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        internal,
        d(2026, 6, 21),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::IllegalStateTransition(_)));
}

#[sqlx::test(migrations = "./test-schema")]
async fn create_with_date_outside_fiscal_year_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let mut new = one_line(&ctx, dec!(100.00), dec!(0));
    new.invoice_date = d(2099, 1, 1); // hors de tout exercice ouvert.
    let err = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::FiscalYearInvalid));
}

#[sqlx::test(migrations = "./test-schema")]
async fn pay_with_date_outside_fiscal_year_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let err = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2099, 1, 1),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::FiscalYearInvalid));
}

/// Helper Story 19-3 : insère un projet analytique et retourne son id.
async fn make_project(pool: &MySqlPool, company_id: i64, code: &str, archived: bool) -> i64 {
    sqlx::query(
        "INSERT INTO projects (company_id, code, name, archived, version) VALUES (?, ?, ?, ?, 0)",
    )
    .bind(company_id)
    .bind(code)
    .bind(code)
    .bind(archived)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Story 19-3 — le projet document-level est propagé sur TOUTES les lignes de
/// l'écriture d'achat.
#[sqlx::test(migrations = "./test-schema")]
async fn create_with_project_tags_all_purchase_lines(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let project_id = make_project(&pool, ctx.seeded.company_id, "RENOV", false).await;

    let mut new = one_line(&ctx, dec!(100), dec!(8.1));
    new.project_id = Some(project_id);
    let created = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert_eq!(created.invoice.project_id, Some(project_id));

    // Toutes les lignes de l'écriture d'achat portent le projet.
    let tags: Vec<Option<i64>> =
        sqlx::query_scalar("SELECT project_id FROM journal_entry_lines WHERE entry_id = ?")
            .bind(created.invoice.purchase_journal_entry_id)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(!tags.is_empty());
    assert!(
        tags.iter().all(|t| *t == Some(project_id)),
        "toutes les lignes d'achat doivent porter project_id={project_id}, got {tags:?}"
    );
}

/// Story 19-3 — un projet archivé est refusé (dépense sur projet clos interdite).
#[sqlx::test(migrations = "./test-schema")]
async fn create_with_archived_project_is_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let project_id = make_project(&pool, ctx.seeded.company_id, "OLD", true).await;

    let mut new = one_line(&ctx, dec!(100), dec!(8.1));
    new.project_id = Some(project_id);
    let err = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, kesh_db::errors::DbError::IllegalStateTransition(_)),
        "projet archivé → IllegalStateTransition, got {err:?}"
    );
}

/// Story 19-3 — le règlement hérite du projet de la facture (toutes les lignes de
/// l'écriture de règlement portent project_id).
#[sqlx::test(migrations = "./test-schema")]
async fn pay_with_project_tags_settlement_entry(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let project_id = make_project(&pool, ctx.seeded.company_id, "RENOV", false).await;
    let mut new = one_line(&ctx, dec!(1000.00), dec!(8.10));
    new.project_id = Some(project_id);
    let created = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();

    let paid = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("pay");
    let settlement_je = paid
        .invoice
        .settlement_journal_entry_id
        .expect("settlement je");

    let tags: Vec<Option<i64>> =
        sqlx::query_scalar("SELECT project_id FROM journal_entry_lines WHERE entry_id = ?")
            .bind(settlement_je)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(!tags.is_empty());
    assert!(
        tags.iter().all(|t| *t == Some(project_id)),
        "settlement: {tags:?}"
    );
}

/// Story 19-3 — après annulation, le net (Σ débit − Σ crédit) des lignes taguées du
/// projet est **nul** (la contre-passation reprend le projet).
#[sqlx::test(migrations = "./test-schema")]
async fn cancel_nets_project_to_zero(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let project_id = make_project(&pool, ctx.seeded.company_id, "RENOV", false).await;
    let mut new = one_line(&ctx, dec!(1000.00), dec!(8.10));
    new.project_id = Some(project_id);
    let created = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();

    supplier_invoices::cancel(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("cancel");

    // Net par projet = 0 (achat + contre-passation s'annulent).
    let net: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit) - SUM(credit), 0) FROM journal_entry_lines WHERE project_id = ?",
    )
    .bind(project_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        net,
        dec!(0.00),
        "net par projet doit être nul après annulation"
    );
}

/// Story 19-3 — un projet inexistant (ou d'une autre company) est rejeté (scoping
/// `find_by_id_in_tx(tx, company_id, pid)` → None → NotFound).
#[sqlx::test(migrations = "./test-schema")]
async fn create_with_unknown_project_is_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let mut new = one_line(&ctx, dec!(100), dec!(8.1));
    new.project_id = Some(999_999); // n'existe pas / hors company
    let err = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, kesh_db::errors::DbError::NotFound),
        "got {err:?}"
    );
}

/// Story 19-3 — payer une facture dont le projet a été archivé APRÈS le tag reste
/// possible (la garde d'archivage n'est qu'à la création ; le règlement propage le tag).
#[sqlx::test(migrations = "./test-schema")]
async fn pay_succeeds_when_project_archived_after_tagging(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let project_id = make_project(&pool, ctx.seeded.company_id, "RENOV", false).await;
    let mut new = one_line(&ctx, dec!(500.00), dec!(8.10));
    new.project_id = Some(project_id);
    let created = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();

    // Archiver le projet après coup.
    sqlx::query("UPDATE projects SET archived = TRUE WHERE id = ?")
        .bind(project_id)
        .execute(&pool)
        .await
        .unwrap();

    // Le paiement doit réussir et propager le projet au règlement.
    let paid = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("pay doit réussir même si le projet est archivé");
    let settlement_je = paid.invoice.settlement_journal_entry_id.unwrap();
    let tags: Vec<Option<i64>> =
        sqlx::query_scalar("SELECT project_id FROM journal_entry_lines WHERE entry_id = ?")
            .bind(settlement_je)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert!(tags.iter().all(|t| *t == Some(project_id)));
}

// ===========================================================================
// Story 25-3-a-2 (#414) — annuler un règlement fournisseur
// ===========================================================================

use kesh_db::errors::{ReversalBlocker, SettlementCancelBlocker};
use kesh_db::repositories::journal_entries::{self, CancellationDating, ReversalAuthority};
use kesh_db::repositories::{accounts, fiscal_years};

/// Facture créée à `inv_date` puis réglée en espèces (1000) à `paid_on` ; rend
/// `(id, écriture d'achat, écriture de règlement)`.
async fn paid_invoice(
    pool: &MySqlPool,
    ctx: &Ctx,
    inv_date: NaiveDate,
    paid_on: NaiveDate,
) -> (i64, i64, i64) {
    let mut new = one_line(ctx, dec!(100.00), dec!(0));
    new.invoice_date = inv_date;
    new.due_date = Some(inv_date);
    let created = supplier_invoices::create_validated(
        pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("création");
    let paid = supplier_invoices::pay(
        pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        paid_on,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("règlement");
    (
        created.invoice.id,
        created
            .invoice
            .purchase_journal_entry_id
            .expect("écriture d'achat"),
        paid.invoice
            .settlement_journal_entry_id
            .expect("écriture de règlement"),
    )
}

async fn count(pool: &MySqlPool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
        .expect(sql)
}

/// ⛔ **Le geste nominal** : `paid → open`, colonnes de règlement vidées,
/// contre-passation liée, créanciers rétablis, deux lignes d'audit.
#[sqlx::test(migrations = "./test-schema")]
async fn cancel_settlement_reopens_and_clears_the_columns(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, _, entry) = paid_invoice(&pool, &ctx, d(2026, 6, 15), d(2026, 6, 20)).await;

    let done = supplier_invoices::cancel_settlement(
        &pool,
        ctx.seeded.company_id,
        id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("annulation");

    let inv = &done.invoice.invoice;
    assert_eq!(inv.status, "open");
    assert!(inv.settlement_type.is_none());
    assert!(inv.settlement_bank_account_id.is_none());
    assert!(inv.settlement_account_id.is_none());
    assert!(inv.settlement_journal_entry_id.is_none());
    assert!(inv.paid_at.is_none());
    let reverses: Option<i64> =
        sqlx::query_scalar("SELECT reverses_entry_id FROM journal_entries WHERE id = ?")
            .bind(done.reversal_journal_entry_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reverses, Some(entry), "une vraie contre-passation, liée");
    assert_eq!(
        account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["2000"]).await,
        dec!(-100.00),
        "la dette envers le fournisseur renaît"
    );
    assert_eq!(
        account_balance(&pool, ctx.seeded.company_id, ctx.seeded.accounts["1000"]).await,
        dec!(0.00),
        "la caisse est rendue"
    );
    assert_eq!(
        count(
            &pool,
            &format!(
                "SELECT COUNT(*) FROM audit_log WHERE action = 'supplier_invoice.settlement_cancelled' \
                 AND entity_id = {id}"
            )
        )
        .await,
        1
    );
}

/// ⛔ **Deux cycles complets** : payer, annuler, payer, annuler. La première
/// écriture de règlement, sortie de la colonne, ressort en `ALREADY_REVERSED`
/// et ne gêne pas le second cycle.
#[sqlx::test(migrations = "./test-schema")]
async fn two_full_cycles_pay_cancel_pay_cancel(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, _, first) = paid_invoice(&pool, &ctx, d(2026, 6, 15), d(2026, 6, 20)).await;
    let (c, u) = (ctx.seeded.company_id, ctx.seeded.admin_user_id);
    supplier_invoices::cancel_settlement(&pool, c, id, Acteur::utilisateur(u))
        .await
        .expect("première annulation");
    let repaid = supplier_invoices::pay(
        &pool,
        c,
        id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 6, 25),
        Acteur::utilisateur(u),
    )
    .await
    .expect("second règlement");
    let second = repaid.invoice.settlement_journal_entry_id.unwrap();
    assert_ne!(first, second);
    supplier_invoices::cancel_settlement(&pool, c, id, Acteur::utilisateur(u))
        .await
        .expect("seconde annulation");

    let blocker = journal_entries::reversal_blocker(&mut pool.acquire().await.unwrap(), c, first)
        .await
        .unwrap();
    assert_eq!(blocker.map(|h| h.0), Some(ReversalBlocker::AlreadyReversed));
}

/// Rang 1 : une facture non payée — et la seconde annulation du même règlement.
#[sqlx::test(migrations = "./test-schema")]
async fn not_paid_is_refused_with_its_code(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (c, u) = (ctx.seeded.company_id, ctx.seeded.admin_user_id);
    let open = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(50.00), dec!(0)),
        Acteur::utilisateur(u),
    )
    .await
    .unwrap()
    .invoice
    .id;
    let err = supplier_invoices::cancel_settlement(&pool, c, open, Acteur::utilisateur(u))
        .await
        .expect_err("facture validée");
    assert!(
        matches!(
            err,
            DbError::SettlementNotCancellable {
                blocker: SettlementCancelBlocker::SupplierInvoiceNotPaid
            }
        ),
        "got {err:?}"
    );

    let (id, _, _) = paid_invoice(&pool, &ctx, d(2026, 6, 15), d(2026, 6, 20)).await;
    supplier_invoices::cancel_settlement(&pool, c, id, Acteur::utilisateur(u))
        .await
        .unwrap();
    let err = supplier_invoices::cancel_settlement(&pool, c, id, Acteur::utilisateur(u))
        .await
        .expect_err("double annulation");
    assert!(
        matches!(
            err,
            DbError::SettlementNotCancellable {
                blocker: SettlementCancelBlocker::SupplierInvoiceNotPaid
            }
        ),
        "got {err:?}"
    );
}

/// ⛔ **Le socle — l'autorité fournisseur ne couvre QUE l'écriture de
/// règlement.** Appel DIRECT de la variante sur l'écriture d'ACHAT de la même
/// facture : refusé en `OWNED_BY_SUPPLIER_INVOICE`, comme sans autorité. Le
/// témoin positif — la même autorité sur l'écriture de règlement — passe.
#[sqlx::test(migrations = "./test-schema")]
async fn supplier_authority_never_covers_the_purchase_entry(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, purchase, settlement) =
        paid_invoice(&pool, &ctx, d(2026, 6, 15), d(2026, 6, 20)).await;
    let authority = ReversalAuthority::SupplierSettlement {
        supplier_invoice_id: id,
    };

    let mut tx = pool.begin().await.unwrap();
    let err = journal_entries::reverse_owned_in_tx(
        &mut tx,
        ctx.seeded.company_id,
        purchase,
        kesh_db::entities::audit_log::Acteur::utilisateur(ctx.seeded.admin_user_id),
        authority,
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect_err("l'écriture d'achat ne se contre-passe pas au titre du règlement");
    assert!(
        matches!(
            err,
            DbError::EntryNotReversable {
                blocker: ReversalBlocker::OwnedBySupplierInvoice,
                ..
            }
        ),
        "got {err:?}"
    );
    drop(tx);

    let mut tx = pool.begin().await.unwrap();
    journal_entries::reverse_owned_in_tx(
        &mut tx,
        ctx.seeded.company_id,
        settlement,
        kesh_db::entities::audit_log::Acteur::utilisateur(ctx.seeded.admin_user_id),
        authority,
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect("témoin : l'écriture de règlement, elle, se contre-passe");
}

/// ⛔ **Composition et rollback** : dans une transaction fournie, le geste
/// écrit (lecture positive), puis l'abandon efface tout.
#[sqlx::test(migrations = "./test-schema")]
async fn cancel_settlement_composes_and_rolls_back(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, _, entry) = paid_invoice(&pool, &ctx, d(2026, 6, 15), d(2026, 6, 20)).await;
    let avant = count(&pool, "SELECT COUNT(*) FROM journal_entries").await;
    {
        let mut tx = pool.begin().await.unwrap();
        supplier_invoices::cancel_settlement_in_tx(
            &mut tx,
            ctx.seeded.company_id,
            id,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
            CancellationDating::Today(crate::jour::aujourd_hui_test()),
        )
        .await
        .expect("annulation dans la transaction");
        let inside: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
                .bind(entry)
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        assert_eq!(inside, 1, "DANS la transaction, la contre-passation existe");
        let status: String =
            sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
                .bind(id)
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        assert_eq!(
            status, "open",
            "DANS la transaction, la facture est rouverte"
        );
    }
    assert_eq!(
        count(&pool, "SELECT COUNT(*) FROM journal_entries").await,
        avant
    );
    let status: String = sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "paid", "rien n'a survécu à l'abandon");
}

/// ⛔ **La vue de règlement décrit un seul état** (revue P1) : la facture et
/// son motif de refus viennent de la même lecture — `paid` et annulable,
/// puis, après l'annulation, `open` et `SUPPLIER_INVOICE_NOT_PAID` ; une autre
/// société n'y lit rien. ⚠️ Ce test ne prouve pas l'instantané lui-même (aucun
/// point d'entrée ne permet d'intercaler une écriture entre deux lectures) :
/// il prouve que la vue assemble la facture et ses champs, cohérents entre eux.
#[sqlx::test(migrations = "./test-schema")]
async fn settlement_view_reads_the_invoice_and_its_motive_together(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let c = ctx.seeded.company_id;
    let (id, _, _) = paid_invoice(&pool, &ctx, d(2026, 6, 15), d(2026, 6, 20)).await;

    let view = supplier_invoices::get_settlement_view(&pool, c, id)
        .await
        .unwrap()
        .expect("facture");
    assert_eq!(view.invoice.status, "paid");
    assert!(!view.lines.is_empty(), "les lignes suivent");
    assert!(
        view.settlement_cancel_blocker.is_none(),
        "{:?}",
        view.settlement_cancel_blocker
    );
    assert_eq!(view.last_confirmed_batch, None, "réglée hors lot");

    supplier_invoices::cancel_settlement(
        &pool,
        c,
        id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let view = supplier_invoices::get_settlement_view(&pool, c, id)
        .await
        .unwrap()
        .expect("facture");
    assert_eq!(view.invoice.status, "open");
    assert!(matches!(
        view.settlement_cancel_blocker,
        Some((SettlementCancelBlocker::SupplierInvoiceNotPaid, None, None))
    ));

    let other = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    assert!(
        supplier_invoices::get_settlement_view(&pool, other, id)
            .await
            .unwrap()
            .is_none(),
        "autre société"
    );
}

/// ⛔ **Étanchéité multi-tenant** : table par table, rien n'est écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn another_company_cannot_cancel_the_settlement(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, _, _) = paid_invoice(&pool, &ctx, d(2026, 6, 15), d(2026, 6, 20)).await;
    let other = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let tables = [
        "journal_entries",
        "journal_entry_lines",
        "supplier_invoices",
        "audit_log",
    ];
    let mut avant = Vec::new();
    for t in tables {
        avant.push(count(&pool, &format!("SELECT COUNT(*) FROM {t}")).await);
    }
    let err = supplier_invoices::cancel_settlement(
        &pool,
        other,
        id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("autre société");
    assert!(matches!(err, DbError::NotFound), "got {err:?}");
    let mut conn = pool.acquire().await.unwrap();
    let err = supplier_invoices::supplier_settlement_cancel_blocker(
        &mut conn,
        other,
        id,
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect_err("autre société — lecture");
    assert!(matches!(err, DbError::NotFound), "got {err:?}");
    for (t, n) in tables.iter().zip(avant) {
        assert_eq!(
            count(&pool, &format!("SELECT COUNT(*) FROM {t}")).await,
            n,
            "rien d'écrit dans {t}"
        );
    }
}

/// Rang 2 bis (Story 15-1a2-0) : pose le groupe `document` sur les deux lignes
/// du compte créanciers (2000) — l'achat et son paiement, somme nulle —, puis
/// le verrou de période ENSUITE, à `le_plus_recent` (D4). Rend la clé.
async fn figer(
    pool: &MySqlPool,
    ctx: &Ctx,
    achat: i64,
    paiement: i64,
    le_plus_recent: NaiveDate,
) -> i64 {
    let cle = poser_groupe_document(pool, ctx.seeded.accounts["2000"], &[achat, paiement]).await;
    kesh_db::repositories::companies::lock_books(
        pool,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
        ctx.seeded.company_id,
        le_plus_recent,
        crate::jour::aujourd_hui_test(),
    )
    .await
    .expect("verrou de période");
    cle
}

/// Monte un règlement fournisseur dans un exercice raccourci à
/// `D = aujourd'hui − 60 j`, avec ou sans exercice couvrant le jour, compte de
/// caisse archivé et exercice du règlement clos selon `motifs`. Même calendrier
/// que le montage client de la 25-3-a-1 (raccourcissement en SQL, dit tel).
async fn monter(pool: &MySqlPool, motifs: &[SettlementCancelBlocker]) -> (Ctx, i64) {
    kesh_db::test_fixtures::truncate_all(pool)
        .await
        .expect("truncate");
    let ctx = setup(pool).await;
    // Story 35-5a0 (D4, revue P2) : le jour de l'horloge de test.
    let today = crate::jour::aujourd_hui_test();
    let dd = today - chrono::Duration::days(60);
    sqlx::query("UPDATE fiscal_years SET end_date = ? WHERE id = ?")
        .bind(dd)
        .bind(ctx.seeded.fiscal_year_id)
        .execute(pool)
        .await
        .expect("raccourcir l'exercice");
    if !motifs.contains(&SettlementCancelBlocker::NoOpenFiscalYearToday) {
        fiscal_years::create(
            pool,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
            kesh_db::entities::NewFiscalYear {
                company_id: ctx.seeded.company_id,
                name: "Courant".into(),
                start_date: dd + chrono::Duration::days(1),
                end_date: d(2030, 12, 31),
            },
        )
        .await
        .expect("exercice courant");
    }
    let (id, achat, paiement) = paid_invoice(
        pool,
        &ctx,
        dd - chrono::Duration::days(20),
        dd - chrono::Duration::days(10),
    )
    .await;
    if motifs.contains(&SettlementCancelBlocker::DocumentLetteringInClosedPeriods) {
        figer(pool, &ctx, achat, paiement, dd - chrono::Duration::days(10)).await;
    }
    if motifs.contains(&SettlementCancelBlocker::AccountArchived) {
        let caisse = ctx.seeded.accounts["1000"];
        let version: i32 = sqlx::query_scalar("SELECT version FROM accounts WHERE id = ?")
            .bind(caisse)
            .fetch_one(pool)
            .await
            .unwrap();
        accounts::archive(
            pool,
            caisse,
            version,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect("archivage de la caisse");
    }
    if motifs.contains(&SettlementCancelBlocker::FiscalYearClosed) {
        fiscal_years::close(
            pool,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
            ctx.seeded.company_id,
            ctx.seeded.fiscal_year_id,
        )
        .await
        .expect("clôture");
    }
    (ctx, id)
}

/// ⛔ **La queue commune, par le chemin fournisseur** : chaque motif atteignable
/// seul, et la paire compte archivé + exercice du jour absent — la lecture
/// annonce le motif, l'écriture refuse pour CE MÊME motif.
///
/// Rang **2 bis** (Story 15-1a2-0, AC2 c) : seul, puis contre chacun de ses
/// voisins de la queue. ⛔ La tête `SupplierInvoiceNotPaid` × 2 bis **n'existe
/// pas** : une facture non payée n'a pas de règlement, donc pas de groupe
/// `document` — nommée ici, non montée.
///
/// Story 63-1 (AC-11) : la queue sous `Today` reste testée (D7, #1759) — lecture
/// et clic par la forme `_in_tx` sous `Today` ; le geste de la fiche, daté de
/// l'origine, est joué par [`s631_tail_motives_through_the_supplier_gesture`].
#[sqlx::test(migrations = "./test-schema")]
async fn tail_motives_through_the_supplier_path(pool: MySqlPool) {
    queue_fournisseur(&pool, false).await;
}

/// Story 63-1 (#1753, AC-9, AC-11, D2) — **le geste de la fiche**
/// (`supplier_invoices::cancel_settlement`, sans date) et la lecture sous
/// `OriginDate` : mêmes cas ; « aucun exercice ouvert au jour » n'est plus un
/// motif (lecture `None`, clic accepté), et ne masque plus rien dans les paires.
/// Tue M2 et M5 au niveau du dépôt.
#[sqlx::test(migrations = "./test-schema")]
async fn s631_tail_motives_through_the_supplier_gesture(pool: MySqlPool) {
    queue_fournisseur(&pool, true).await;
}

/// Les cas de la queue par le chemin fournisseur : sous `Today` (lecture, puis
/// clic par `cancel_settlement_in_tx`, transaction annulée) ou, `fiche`, sous
/// `OriginDate` (lecture, puis clic par le geste public).
async fn queue_fournisseur(pool: &MySqlPool, fiche: bool) {
    use SettlementCancelBlocker::*;
    let pool = pool.clone();
    let cas: [(&[SettlementCancelBlocker], SettlementCancelBlocker); 8] = [
        (&[FiscalYearClosed], FiscalYearClosed),
        (&[AccountArchived], AccountArchived),
        (&[NoOpenFiscalYearToday], NoOpenFiscalYearToday),
        (&[AccountArchived, NoOpenFiscalYearToday], AccountArchived),
        (
            &[DocumentLetteringInClosedPeriods],
            DocumentLetteringInClosedPeriods,
        ),
        (
            &[FiscalYearClosed, DocumentLetteringInClosedPeriods],
            FiscalYearClosed,
        ),
        (
            &[DocumentLetteringInClosedPeriods, AccountArchived],
            DocumentLetteringInClosedPeriods,
        ),
        (
            &[DocumentLetteringInClosedPeriods, NoOpenFiscalYearToday],
            DocumentLetteringInClosedPeriods,
        ),
    ];
    for (motifs, attendu) in cas {
        let (ctx, id) = monter(&pool, motifs).await;
        let dating = if fiche {
            CancellationDating::OriginDate
        } else {
            CancellationDating::Today(crate::jour::aujourd_hui_test())
        };
        let mut conn = pool.acquire().await.unwrap();
        let lu = supplier_invoices::supplier_settlement_cancel_blocker(
            &mut conn,
            ctx.seeded.company_id,
            id,
            dating,
        )
        .await
        .expect("lecture");
        drop(conn);
        // Sous `OriginDate`, l'exercice du jour ne compte plus : le cas
        // `NoOpenFiscalYearToday` seul n'a aucun motif, et le clic passe.
        if fiche && attendu == NoOpenFiscalYearToday {
            assert!(lu.is_none(), "lecture, motifs {motifs:?} : {lu:?}");
            supplier_invoices::cancel_settlement(
                &pool,
                ctx.seeded.company_id,
                id,
                Acteur::utilisateur(ctx.seeded.admin_user_id),
            )
            .await
            .expect("sans exercice au jour, l'annulation datée de l'origine passe");
            continue;
        }
        assert_eq!(
            lu.as_ref().map(|h| h.0),
            Some(attendu),
            "lecture, motifs {motifs:?}"
        );
        if attendu == AccountArchived {
            assert_eq!(lu.and_then(|h| h.2).as_deref(), Some("1000"));
        }
        let err = if fiche {
            supplier_invoices::cancel_settlement(
                &pool,
                ctx.seeded.company_id,
                id,
                Acteur::utilisateur(ctx.seeded.admin_user_id),
            )
            .await
            .expect_err("refusée")
        } else {
            let mut tx = pool.begin().await.unwrap();
            let err = supplier_invoices::cancel_settlement_in_tx(
                &mut tx,
                ctx.seeded.company_id,
                id,
                Acteur::utilisateur(ctx.seeded.admin_user_id),
                dating,
            )
            .await
            .expect_err("refusée");
            tx.rollback().await.unwrap();
            err
        };
        let ok = match attendu {
            FiscalYearClosed => matches!(
                err,
                DbError::SettlementNotCancellable {
                    blocker: FiscalYearClosed
                }
            ),
            DocumentLetteringInClosedPeriods => matches!(
                err,
                DbError::SettlementNotCancellable {
                    blocker: DocumentLetteringInClosedPeriods
                }
            ),
            AccountArchived => matches!(err, DbError::ReversalAccountsArchived(_)),
            NoOpenFiscalYearToday => matches!(err, DbError::FiscalYearInvalid),
            _ => false,
        };
        assert!(ok, "écriture, motifs {motifs:?} : reçu {err:?}");
    }
}

/// ⛔ **Une clôture concurrente attend l'annulation** — même garde que la
/// 25-3-a-1 (étape 1-bis ici), même preuve par entrelacement : la clôture n'est
/// validée qu'une fois l'annulation vue en attente d'un verrou sur l'exercice.
#[sqlx::test(migrations = "./test-schema")]
async fn a_concurrent_close_waits_for_the_cancellation(pool: MySqlPool) {
    let (ctx, id) = monter(&pool, &[]).await;
    let mut closing = pool.begin().await.unwrap();
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(ctx.seeded.fiscal_year_id)
        .execute(&mut *closing)
        .await
        .unwrap();
    let p = pool.clone();
    let (c, u) = (ctx.seeded.company_id, ctx.seeded.admin_user_id);
    let annulation = tokio::spawn(async move {
        supplier_invoices::cancel_settlement(&p, c, id, Acteur::utilisateur(u)).await
    });
    let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["fiscal_years", "FOR UPDATE"],
        || annulation.is_finished(),
    )
    .await;
    if !vue {
        panic!(
            "l'annulation a fini sans attendre de verrou : {:?}",
            annulation.await.map(|r| r.map(|_| ()))
        );
    }
    closing.commit().await.unwrap();
    let result = annulation.await.expect("tâche").map(|_| ());
    assert!(
        matches!(
            result,
            Err(DbError::SettlementNotCancellable {
                blocker: SettlementCancelBlocker::FiscalYearClosed
            })
        ),
        "l'annulation devait attendre la clôture puis refuser — reçu {result:?}"
    );
}

// ---------------------------------------------------------------------------
// Story 25-3-c (#454) — annuler une facture fournisseur, même payée
// ---------------------------------------------------------------------------

/// ⛔ **Le socle — l'autorité ACHAT ne couvre QUE l'écriture d'achat.** Appel
/// DIRECT sur l'écriture de RÈGLEMENT : refusé en `OWNED_BY_SUPPLIER_INVOICE`,
/// comme sans autorité. Le témoin positif — l'écriture d'achat — passe.
#[sqlx::test(migrations = "./test-schema")]
async fn purchase_authority_never_covers_the_settlement_entry(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, purchase, settlement) =
        paid_invoice(&pool, &ctx, d(2026, 6, 15), d(2026, 6, 20)).await;
    let authority = ReversalAuthority::SupplierPurchase {
        supplier_invoice_id: id,
    };

    let mut tx = pool.begin().await.unwrap();
    let err = journal_entries::reverse_owned_in_tx(
        &mut tx,
        ctx.seeded.company_id,
        settlement,
        kesh_db::entities::audit_log::Acteur::utilisateur(ctx.seeded.admin_user_id),
        authority,
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect_err("le règlement ne se contre-passe pas au titre de l'achat");
    assert!(
        matches!(
            err,
            DbError::EntryNotReversable {
                blocker: ReversalBlocker::OwnedBySupplierInvoice,
                ..
            }
        ),
        "got {err:?}"
    );
    drop(tx);

    let mut tx = pool.begin().await.unwrap();
    journal_entries::reverse_owned_in_tx(
        &mut tx,
        ctx.seeded.company_id,
        purchase,
        kesh_db::entities::audit_log::Acteur::utilisateur(ctx.seeded.admin_user_id),
        authority,
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect("témoin : l'écriture d'achat, elle, se contre-passe");
}

/// Engage la facture dans un lot `generated` — état produit en production par
/// `payment_batches::create_batch`, forgé ici en SQL (le lot n'est pas l'objet
/// du test, seul son statut compte).
async fn engager_dans_un_lot(pool: &MySqlPool, ctx: &Ctx, supplier_invoice_id: i64) {
    let bank = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary) \
         VALUES (?, 'Banque lot', 'CH9300762011623852957', FALSE)",
    )
    .bind(ctx.seeded.company_id)
    .execute(pool)
    .await
    .expect("compte bancaire")
    .last_insert_id() as i64;
    let batch = sqlx::query(
        "INSERT INTO payment_batches (company_id, bank_account_id, status, \
         requested_execution_date, total_amount, msg_id, payment_info_id) \
         VALUES (?, ?, 'generated', '2026-06-30', 100, 'MSG-25-3-C', 'PMT-25-3-C')",
    )
    .bind(ctx.seeded.company_id)
    .bind(bank)
    .execute(pool)
    .await
    .expect("lot")
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO payment_batch_items (payment_batch_id, supplier_invoice_id, position, \
         end_to_end_id, amount) VALUES (?, ?, 1, 'E2E-25-3-C', 100)",
    )
    .bind(batch)
    .bind(supplier_invoice_id)
    .execute(pool)
    .await
    .expect("ligne de lot");
}

/// Monte une facture fournisseur dont l'ACHAT est daté dans un exercice
/// raccourci à `D = aujourd'hui − 60 j` (même calendrier que [`monter`]),
/// payée ou non, puis applique les motifs demandés : exercice clos, compte de
/// charge 4000 archivé, aucun exercice couvrant le jour, lot `generated`.
async fn monter_achat(
    pool: &MySqlPool,
    motifs: &[SettlementCancelBlocker],
    payee: bool,
) -> (Ctx, i64) {
    kesh_db::test_fixtures::truncate_all(pool)
        .await
        .expect("truncate");
    let ctx = setup(pool).await;
    // Story 35-5a0 (D4, revue P2) : le jour de l'horloge de test.
    let today = crate::jour::aujourd_hui_test();
    let dd = today - chrono::Duration::days(60);
    sqlx::query("UPDATE fiscal_years SET end_date = ? WHERE id = ?")
        .bind(dd)
        .bind(ctx.seeded.fiscal_year_id)
        .execute(pool)
        .await
        .expect("raccourcir l'exercice");
    if !motifs.contains(&SettlementCancelBlocker::NoOpenFiscalYearToday) {
        fiscal_years::create(
            pool,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
            kesh_db::entities::NewFiscalYear {
                company_id: ctx.seeded.company_id,
                name: "Courant".into(),
                start_date: dd + chrono::Duration::days(1),
                end_date: d(2030, 12, 31),
            },
        )
        .await
        .expect("exercice courant");
    }
    let id = if payee {
        let (id, achat, paiement) = paid_invoice(
            pool,
            &ctx,
            dd - chrono::Duration::days(20),
            dd - chrono::Duration::days(10),
        )
        .await;
        if motifs.contains(&SettlementCancelBlocker::DocumentLetteringInClosedPeriods) {
            figer(pool, &ctx, achat, paiement, dd - chrono::Duration::days(10)).await;
        }
        id
    } else {
        assert!(
            !motifs.contains(&SettlementCancelBlocker::DocumentLetteringInClosedPeriods),
            "montage : un groupe `document` suppose une facture payée"
        );
        let mut new = one_line(&ctx, dec!(100.00), dec!(0));
        new.invoice_date = dd - chrono::Duration::days(20);
        new.due_date = Some(new.invoice_date);
        supplier_invoices::create_validated(
            pool,
            new,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect("création")
        .invoice
        .id
    };
    if motifs.contains(&SettlementCancelBlocker::SupplierInvoiceInPaymentBatch) {
        engager_dans_un_lot(pool, &ctx, id).await;
    }
    if motifs.contains(&SettlementCancelBlocker::AccountArchived) {
        let charge = ctx.seeded.accounts["4000"];
        let version: i32 = sqlx::query_scalar("SELECT version FROM accounts WHERE id = ?")
            .bind(charge)
            .fetch_one(pool)
            .await
            .unwrap();
        accounts::archive(
            pool,
            charge,
            version,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect("archivage du compte de charge");
    }
    // Story 63-1 (#1754, AC-8 b) : la borne du verrou au jour de l'achat (seuil
    // inclusif) — posée en SQL, après les écritures ; payée, le paiement
    // (`dd − 10`) reste au-dessus, le groupe n'est pas figé.
    if motifs.contains(&SettlementCancelBlocker::PeriodLocked) {
        sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
            .bind(dd - chrono::Duration::days(20))
            .bind(ctx.seeded.company_id)
            .execute(pool)
            .await
            .unwrap();
    }
    if motifs.contains(&SettlementCancelBlocker::FiscalYearClosed) {
        fiscal_years::close(
            pool,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
            ctx.seeded.company_id,
            ctx.seeded.fiscal_year_id,
        )
        .await
        .expect("clôture");
    }
    (ctx, id)
}

/// ⛔ **La précédence de l'annulation d'une facture, lecture ET clic.** Chaque
/// motif atteignable seul, puis les paires où le lot est en concurrence : le
/// lot passe TOUJOURS en dernier. La lecture annonce le motif, l'écriture
/// refuse pour ce même motif.
///
/// Rang **2 bis** (Story 15-1a2-0, AC2 c), sur une facture **payée** : seul,
/// puis contre l'exercice clos, le compte archivé et l'exercice du jour.
/// ⛔ Le rang 6 (`SupplierInvoiceInPaymentBatch`) × 2 bis est
/// **INATTEIGNABLE**, nommé et non monté : il suppose une facture payée dans un
/// lot `generated`, et `supplier_invoices.rs` l'écrit — « une facture `paid` ne
/// peut pas être dans un lot `generated` » (`create_batch` exige `open`, `pay`
/// et `cancel` refusent une facture en lot `generated`, `confirm_batch` règle
/// et confirme dans la même transaction). [`engager_dans_un_lot`] forge un lot
/// sur n'importe quelle facture : « montable » serait toujours vrai.
///
/// Story 63-1 (#1754, AC-8 b et c, AC-9, AC-11, D2) : l'annulation d'une facture
/// est datée de l'achat, et le bloqueur n'a plus d'autre datation. Les lignes
/// `NoOpenFiscalYearToday` (aucun exercice ne couvre le jour) deviennent
/// « lecture `None`, clic accepté » : le rang 5 est inatteignable pour cette
/// famille (D7, #1759). Les lignes `PeriodLocked` (achat au jour de la borne)
/// s'ajoutent : annoncé par la lecture, refusé au clic par le socle
/// (`DbError::PeriodLocked`), après le compte archivé et avant le lot. Tue M3 et
/// M6 au niveau du dépôt.
#[sqlx::test(migrations = "./test-schema")]
async fn invoice_cancel_motives_and_their_precedence(pool: MySqlPool) {
    use SettlementCancelBlocker::*;
    let cas: [(&[SettlementCancelBlocker], bool, SettlementCancelBlocker); 16] = [
        (&[PeriodLocked], false, PeriodLocked),
        (&[PeriodLocked], true, PeriodLocked),
        (&[AccountArchived, PeriodLocked], false, AccountArchived),
        (
            &[PeriodLocked, SupplierInvoiceInPaymentBatch],
            false,
            PeriodLocked,
        ),
        (&[FiscalYearClosed, PeriodLocked], false, FiscalYearClosed),
        (
            &[DocumentLetteringInClosedPeriods],
            true,
            DocumentLetteringInClosedPeriods,
        ),
        (
            &[FiscalYearClosed, DocumentLetteringInClosedPeriods],
            true,
            FiscalYearClosed,
        ),
        (
            &[DocumentLetteringInClosedPeriods, AccountArchived],
            true,
            DocumentLetteringInClosedPeriods,
        ),
        (
            &[DocumentLetteringInClosedPeriods, NoOpenFiscalYearToday],
            true,
            DocumentLetteringInClosedPeriods,
        ),
        (&[FiscalYearClosed], false, FiscalYearClosed),
        (&[FiscalYearClosed], true, FiscalYearClosed),
        (&[AccountArchived], false, AccountArchived),
        (&[NoOpenFiscalYearToday], false, NoOpenFiscalYearToday),
        (
            &[SupplierInvoiceInPaymentBatch],
            false,
            SupplierInvoiceInPaymentBatch,
        ),
        (
            &[FiscalYearClosed, SupplierInvoiceInPaymentBatch],
            false,
            FiscalYearClosed,
        ),
        (
            &[AccountArchived, SupplierInvoiceInPaymentBatch],
            false,
            AccountArchived,
        ),
    ];
    for (motifs, payee, attendu) in cas {
        let (ctx, id) = monter_achat(&pool, motifs, payee).await;
        let mut conn = pool.acquire().await.unwrap();
        let lu = supplier_invoices::supplier_invoice_cancel_blocker(
            &mut conn,
            ctx.seeded.company_id,
            id,
        )
        .await
        .expect("lecture");
        drop(conn);
        // Story 63-1 : sans exercice au jour, l'annulation datée de l'achat passe.
        if attendu == NoOpenFiscalYearToday {
            assert!(lu.is_none(), "lecture, motifs {motifs:?} : {lu:?}");
            supplier_invoices::cancel(
                &pool,
                ctx.seeded.company_id,
                id,
                Acteur::utilisateur(ctx.seeded.admin_user_id),
            )
            .await
            .expect("sans exercice au jour, l'annulation datée de l'achat passe");
            continue;
        }
        assert_eq!(
            lu.as_ref().map(|h| h.0),
            Some(attendu),
            "lecture, motifs {motifs:?} (payée : {payee})"
        );
        if attendu == AccountArchived {
            assert_eq!(lu.as_ref().and_then(|h| h.2.as_deref()), Some("4000"));
        }
        if attendu == PeriodLocked {
            let borne = crate::jour::aujourd_hui_test() - chrono::Duration::days(80);
            assert_eq!(
                lu.and_then(|h| h.2),
                Some(borne.to_string()),
                "la BORNE accompagne le motif"
            );
        }
        let err = supplier_invoices::cancel(
            &pool,
            ctx.seeded.company_id,
            id,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect_err("refusée");
        let ok = match attendu {
            FiscalYearClosed | DocumentLetteringInClosedPeriods | SupplierInvoiceInPaymentBatch => {
                matches!(
                    err,
                    DbError::SupplierInvoiceNotCancellable { blocker } if blocker == attendu
                )
            }
            AccountArchived => matches!(err, DbError::ReversalAccountsArchived(_)),
            PeriodLocked => matches!(err, DbError::PeriodLocked { .. }),
            _ => false,
        };
        assert!(ok, "écriture, motifs {motifs:?} : reçu {err:?}");
    }
}

/// Rang 1 : une facture déjà annulée — la seconde annulation.
#[sqlx::test(migrations = "./test-schema")]
async fn a_second_cancellation_is_refused_with_its_code(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (c, u) = (ctx.seeded.company_id, ctx.seeded.admin_user_id);
    let id = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(50.00), dec!(0)),
        Acteur::utilisateur(u),
    )
    .await
    .unwrap()
    .invoice
    .id;
    supplier_invoices::cancel(&pool, c, id, Acteur::utilisateur(u))
        .await
        .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let lu = supplier_invoices::supplier_invoice_cancel_blocker(&mut conn, c, id)
        .await
        .unwrap();
    drop(conn);
    assert_eq!(
        lu.map(|h| h.0),
        Some(SettlementCancelBlocker::SupplierInvoiceCancelled)
    );
    let err = supplier_invoices::cancel(&pool, c, id, Acteur::utilisateur(u))
        .await
        .expect_err("double annulation");
    assert!(
        matches!(
            err,
            DbError::SupplierInvoiceNotCancellable {
                blocker: SettlementCancelBlocker::SupplierInvoiceCancelled
            }
        ),
        "got {err:?}"
    );
}

/// ⛔ **Une clôture concurrente attend l'annulation de la facture** — et, une
/// fois validée, la fait refuser. Prouve le verrou de l'écriture d'achat ET de
/// son exercice, et qu'aucune lecture non verrouillante ne le précède (sinon
/// l'instantané, figé avant l'attente, relirait l'exercice « ouvert »).
#[sqlx::test(migrations = "./test-schema")]
async fn a_concurrent_close_waits_for_the_invoice_cancellation(pool: MySqlPool) {
    let (ctx, id) = monter_achat(&pool, &[], true).await;
    let mut closing = pool.begin().await.unwrap();
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(ctx.seeded.fiscal_year_id)
        .execute(&mut *closing)
        .await
        .unwrap();
    let p = pool.clone();
    let (c, u) = (ctx.seeded.company_id, ctx.seeded.admin_user_id);
    let annulation =
        tokio::spawn(
            async move { supplier_invoices::cancel(&p, c, id, Acteur::utilisateur(u)).await },
        );
    let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["fiscal_years", "FOR UPDATE"],
        || annulation.is_finished(),
    )
    .await;
    if !vue {
        panic!(
            "l'annulation a fini sans attendre de verrou : {:?}",
            annulation.await.map(|r| r.map(|_| ()))
        );
    }
    closing.commit().await.unwrap();
    let result = annulation.await.expect("tâche").map(|_| ());
    assert!(
        matches!(
            result,
            Err(DbError::SupplierInvoiceNotCancellable {
                blocker: SettlementCancelBlocker::FiscalYearClosed
            })
        ),
        "l'annulation devait attendre la clôture puis refuser — reçu {result:?}"
    );
}

/// ⛔ **Composition et rollback** : dans une transaction fournie, le geste
/// écrit (lecture positive), puis l'abandon efface tout.
#[sqlx::test(migrations = "./test-schema")]
async fn cancel_composes_and_rolls_back(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, _, _) = paid_invoice(&pool, &ctx, d(2026, 6, 15), d(2026, 6, 20)).await;
    let tables = ["journal_entries", "journal_entry_lines", "audit_log"];
    let mut avant = Vec::new();
    for t in tables {
        avant.push(count(&pool, &format!("SELECT COUNT(*) FROM {t}")).await);
    }
    let mut tx = pool.begin().await.unwrap();
    let done = supplier_invoices::cancel_in_tx(
        &mut tx,
        ctx.seeded.company_id,
        id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("annulation dans la transaction");
    assert_eq!(done.invoice.status, "cancelled");
    let dedans: String = sqlx::query_scalar("SELECT status FROM supplier_invoices WHERE id = ?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(dedans, "cancelled", "lecture positive dans la transaction");
    tx.rollback().await.unwrap();

    let apres: (String, Option<i64>) = sqlx::query_as(
        "SELECT status, settlement_journal_entry_id FROM supplier_invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(apres.0, "paid");
    assert!(apres.1.is_some(), "le règlement est toujours attaché");
    for (t, n) in tables.iter().zip(avant) {
        assert_eq!(
            count(&pool, &format!("SELECT COUNT(*) FROM {t}")).await,
            n,
            "rien ne reste dans {t}"
        );
    }
}

/// ⛔ **Étanchéité multi-tenant** : table par table, rien n'est écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn another_company_cannot_cancel_the_invoice(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let (id, _, _) = paid_invoice(&pool, &ctx, d(2026, 6, 15), d(2026, 6, 20)).await;
    let other = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let tables = [
        "journal_entries",
        "journal_entry_lines",
        "supplier_invoices",
        "audit_log",
    ];
    let mut avant = Vec::new();
    for t in tables {
        avant.push(count(&pool, &format!("SELECT COUNT(*) FROM {t}")).await);
    }
    let err = supplier_invoices::cancel(
        &pool,
        other,
        id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("autre société");
    assert!(matches!(err, DbError::NotFound), "got {err:?}");
    let mut conn = pool.acquire().await.unwrap();
    let err = supplier_invoices::supplier_invoice_cancel_blocker(&mut conn, other, id)
        .await
        .expect_err("autre société — lecture");
    assert!(matches!(err, DbError::NotFound), "got {err:?}");
    for (t, n) in tables.iter().zip(avant) {
        assert_eq!(
            count(&pool, &format!("SELECT COUNT(*) FROM {t}")).await,
            n,
            "rien d'écrit dans {t}"
        );
    }
}

/// Une facture à DEUX lignes de comptes différents, taguée projet : la
/// contre-passation du socle reprend le projet sur CHAQUE ligne.
#[sqlx::test(migrations = "./test-schema")]
async fn cancel_keeps_the_project_on_every_line(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let project_id = make_project(&pool, ctx.seeded.company_id, "DEUX", false).await;
    let mut new = one_line(&ctx, dec!(100.00), dec!(8.10));
    new.project_id = Some(project_id);
    new.lines.push(NewSupplierInvoiceLine {
        vat_code_id: None,
        vat_amount: None,
        declared_base_amount: None,
        description: "Seconde".into(),
        quantity: dec!(1),
        unit_price: dec!(50.00),
        vat_rate: dec!(0),
        expense_account_id: ctx.seeded.accounts["4000"],
    });
    let created = supplier_invoices::create_validated(
        &pool,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    supplier_invoices::cancel(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let sans_projet = count(
        &pool,
        &format!(
            "SELECT COUNT(*) FROM journal_entry_lines jel \
             JOIN journal_entries je ON je.id = jel.entry_id \
             WHERE je.reverses_entry_id = {} AND (jel.project_id IS NULL OR jel.project_id <> {project_id})",
            created
                .invoice
                .purchase_journal_entry_id
                .expect("écriture d'achat")
        ),
    )
    .await;
    assert_eq!(
        sans_projet, 0,
        "chaque ligne de la contre-passation porte le projet"
    );
}

// ---------------------------------------------------------------------------
// Story 15-5d (#429) — la garde À L'USAGE des comptes de réglage, côté achat
// ---------------------------------------------------------------------------

/// Les créanciers et la TVA récupérable désignés dans les réglages, contrôlés
/// au moment où la saisie y écrit : `DesignatedAccountsNotPostable` (AC1, AC7).
/// Montage de ce fichier (`setup` : créanciers `2000`, TVA récupérable `1171`) ;
/// la saisie fournisseur n'a pas d'étape d'arrondi. Chaque compte de test est
/// désigné **avant** d'être rendu non imputable.
mod garde_usage_comptes_reglage {
    use super::*;
    use kesh_db::entities::{AccountRole, AccountType, AccountUpdate};
    use kesh_db::errors::DesignatedSetting;
    use kesh_db::repositories::accounts;
    use kesh_db::test_fixtures::{attendre_une_requete_en_cours, sonde_verrou_nowait};

    const ACCESSEUR: &[&str] = &[
        "FROM accounts FORCE INDEX (PRIMARY) WHERE company_id",
        "LOCK IN SHARE MODE",
    ];
    const SONDE_EXERCICE: &str = "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE NOWAIT";
    /// Motifs de `fiscal_years::find_open_covering_date`.
    const EXERCICE: &[&str] = &["FROM fiscal_years", "FOR UPDATE"];
    const SONDE_COMPTE: &str = "SELECT id FROM accounts WHERE id = ? FOR UPDATE NOWAIT";

    async fn set_postable(pool: &MySqlPool, account_id: i64, postable: bool) {
        sqlx::query("UPDATE accounts SET postable = ? WHERE id = ?")
            .bind(postable)
            .bind(account_id)
            .execute(pool)
            .await
            .unwrap();
    }

    fn designated_rejected(err: DbError) -> Vec<(i64, String)> {
        match err {
            DbError::DesignatedAccountsNotPostable(list) => list
                .iter()
                .map(|a| (a.account_id, a.account_number.clone()))
                .collect(),
            other => panic!("attendu DesignatedAccountsNotPostable, obtenu {other:?}"),
        }
    }

    /// Aucune facture fournisseur et aucune écriture pour la société.
    async fn assert_nothing_written(pool: &MySqlPool, ctx: &Ctx) {
        for sql in [
            "SELECT COUNT(*) FROM supplier_invoices WHERE company_id = ?",
            "SELECT COUNT(*) FROM journal_entries WHERE company_id = ?",
        ] {
            let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
                .bind(ctx.seeded.company_id)
                .fetch_one(pool)
                .await
                .unwrap();
            assert_eq!(n, 0, "rien ne doit être écrit : {sql}");
        }
    }

    /// Créanciers non imputables → saisie refusée, rien d'écrit.
    #[sqlx::test(migrations = "./test-schema")]
    async fn payable_not_postable_refuses_the_entry(pool: MySqlPool) {
        let ctx = setup(&pool).await;
        let payable = ctx.seeded.accounts["2000"];
        set_postable(&pool, payable, false).await;

        let err = supplier_invoices::create_validated(
            &pool,
            one_line(&ctx, dec!(100.00), dec!(0)),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect_err("refusée");
        assert_eq!(err.error_code(), "ACCOUNT_NOT_POSTABLE");
        assert_eq!(
            designated_rejected(err),
            vec![(payable, "2000".to_string())]
        );
        assert_nothing_written(&pool, &ctx).await;
    }

    /// TVA récupérable non imputable : avec TVA → refusée ; sans TVA → acceptée.
    #[sqlx::test(migrations = "./test-schema")]
    async fn vat_recoverable_not_postable_refuses_only_when_vat_is_written(pool: MySqlPool) {
        let ctx = setup(&pool).await;
        set_postable(&pool, ctx.recoverable_id, false).await;

        let err = supplier_invoices::create_validated(
            &pool,
            one_line(&ctx, dec!(100.00), dec!(8.10)),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect_err("avec TVA : refusée");
        assert_eq!(
            designated_rejected(err),
            vec![(ctx.recoverable_id, "1171".to_string())]
        );
        assert_nothing_written(&pool, &ctx).await;

        supplier_invoices::create_validated(
            &pool,
            one_line(&ctx, dec!(100.00), dec!(0)),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect("sans TVA : la TVA récupérable n'est pas écrite, la saisie passe");
    }

    /// Ordre des refus — aucun exercice ouvert ET créanciers non imputables →
    /// `FiscalYearInvalid` (le verrou précède l'exercice, le refus non).
    #[sqlx::test(migrations = "./test-schema")]
    async fn no_open_fiscal_year_comes_before_the_guard(pool: MySqlPool) {
        let ctx = setup(&pool).await;
        sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
            .bind(ctx.seeded.fiscal_year_id)
            .execute(&pool)
            .await
            .unwrap();
        set_postable(&pool, ctx.seeded.accounts["2000"], false).await;

        let err = supplier_invoices::create_validated(
            &pool,
            one_line(&ctx, dec!(100.00), dec!(8.10)),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect_err("refusée");
        assert!(
            matches!(err, DbError::FiscalYearInvalid),
            "attendu FiscalYearInvalid, obtenu {err:?}"
        );
    }

    /// **Test de place 2** — achat : le verrou des comptes désignés précède
    /// l'exercice, et il lit la ligne FRAÎCHE (finding F3-2, C43, C87).
    ///
    /// La bloqueuse exécute l'`UPDATE accounts SET postable = FALSE` des
    /// créanciers sans conclure ; la saisie est vue en attente sur l'accesseur ;
    /// une sonde sur l'exercice réussit ; la bloqueuse valide ; la saisie lit la
    /// ligne fraîche et refuse. Sous l'ordre fautif (verrou après l'exercice),
    /// la sonde échoue.
    #[sqlx::test(migrations = "./test-schema")]
    async fn place_2_purchase_lock_precedes_fiscal_year_and_reads_fresh(pool: MySqlPool) {
        let ctx = setup(&pool).await;
        let payable = ctx.seeded.accounts["2000"];

        let mut bloqueuse = pool.begin().await.unwrap();
        sqlx::query("UPDATE accounts SET postable = FALSE WHERE id = ?")
            .bind(payable)
            .execute(&mut *bloqueuse)
            .await
            .unwrap();
        let (p, new, u) = (
            pool.clone(),
            one_line(&ctx, dec!(100.00), dec!(8.10)),
            ctx.seeded.admin_user_id,
        );
        let tache = tokio::spawn(async move {
            supplier_invoices::create_validated(&p, new, Acteur::utilisateur(u)).await
        });
        let vue = attendre_une_requete_en_cours(&pool, ACCESSEUR, || tache.is_finished()).await;
        assert!(
            vue,
            "la saisie n'a pas été vue en attente sur l'accesseur : {:?}",
            tache.await.map(|r| r.map(|_| ()))
        );
        assert!(
            sonde_verrou_nowait(&pool, SONDE_EXERCICE, ctx.seeded.fiscal_year_id).await,
            "la saisie ne doit pas encore tenir l'exercice"
        );
        bloqueuse.commit().await.unwrap();

        let err = tache.await.expect("tâche").expect_err("refusée");
        assert_eq!(
            designated_rejected(err),
            vec![(payable, "2000".to_string())]
        );
        assert_nothing_written(&pool, &ctx).await;
    }

    /// **Test de mode — achat** (revue de code P1, E2) : le verrou des comptes
    /// désignés de la saisie est **partagé**, patron du test de mode 4 de la
    /// vente. L'accesseur est commun aux deux flux ; ce test couvre le site
    /// d'achat lui-même (ses candidats, sa place).
    ///
    /// La bloqueuse reproduit ce que tient un règlement fournisseur à
    /// l'insertion de ses lignes : l'exercice en exclusif, les créanciers (et
    /// la TVA récupérable) en partagé. La saisie est vue en attente **sur
    /// l'exercice** — donc passée l'accesseur malgré les partagés de la
    /// bloqueuse. Sous un accesseur en `FOR UPDATE`, elle attendrait sur les
    /// comptes, et `attendre_une_requete_en_cours` paniquerait.
    #[sqlx::test(migrations = "./test-schema")]
    async fn mode_purchase_lock_is_shared(pool: MySqlPool) {
        let ctx = setup(&pool).await;
        let payable = ctx.seeded.accounts["2000"];
        let recoverable = ctx.recoverable_id;

        let mut bloqueuse = pool.begin().await.unwrap();
        sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
            .bind(ctx.seeded.fiscal_year_id)
            .fetch_all(&mut *bloqueuse)
            .await
            .unwrap();
        // ⛔ `name` est lu À DESSEIN (C-15-5d-1) : `SELECT id … LOCK IN SHARE
        // MODE` est couvert par l'index secondaire `fk_accounts_parent` et ne
        // verrouillerait pas la ligne de la clé primaire.
        sqlx::query("SELECT id, name FROM accounts WHERE id IN (?, ?) LOCK IN SHARE MODE")
            .bind(payable)
            .bind(recoverable)
            .fetch_all(&mut *bloqueuse)
            .await
            .unwrap();
        // Le montage lui-même est vérifié : les deux lignes sont bien tenues.
        for compte in [payable, recoverable] {
            assert!(
                !sonde_verrou_nowait(&pool, SONDE_COMPTE, compte).await,
                "la bloqueuse doit tenir le compte {compte} en partagé"
            );
        }
        let (p, new, u) = (
            pool.clone(),
            one_line(&ctx, dec!(100.00), dec!(8.10)),
            ctx.seeded.admin_user_id,
        );
        let tache = tokio::spawn(async move {
            supplier_invoices::create_validated(&p, new, Acteur::utilisateur(u)).await
        });
        let vue = attendre_une_requete_en_cours(&pool, EXERCICE, || tache.is_finished()).await;
        assert!(
            vue,
            "la saisie a fini sans attendre l'exercice : {:?}",
            tache.await.map(|r| r.map(|_| ()))
        );
        bloqueuse.rollback().await.unwrap();

        tache
            .await
            .expect("tâche")
            .expect("la saisie réussit une fois l'exercice rendu");
    }

    // -----------------------------------------------------------------------
    // Story 35-3 (#537) — le TYPE des comptes désignés, revérifié à l'usage
    // -----------------------------------------------------------------------

    /// Modifie un compte par `accounts::update` (le chemin réel), avec
    /// `confirm_retype`.
    async fn update_account(
        pool: &MySqlPool,
        ctx: &Ctx,
        account_id: i64,
        account_type: AccountType,
        role: Option<AccountRole>,
    ) {
        let a = accounts::find_by_id(pool, account_id)
            .await
            .unwrap()
            .expect("compte");
        accounts::update(
            pool,
            account_id,
            a.version,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
            AccountUpdate {
                name: a.name,
                account_type,
                role,
                postable: a.postable,
                currency: Default::default(),
                own_fx_accounts: Default::default(),
                mirror: kesh_db::entities::MirrorChange::Unchanged,
                default_vat_code: Default::default(),
                parent: Default::default(),
            },
            true,
        )
        .await
        .expect("accounts::update : le retypage d'un compte désigné passe");
    }

    fn wrong_type(err: DbError) -> Vec<(i64, String, DesignatedSetting, AccountType, AccountType)> {
        match err {
            DbError::DesignatedAccountsWrongType(list) => list
                .iter()
                .map(|a| {
                    (
                        a.account_id,
                        a.account_number.clone(),
                        a.setting,
                        a.expected_type,
                        a.actual_type,
                    )
                })
                .collect(),
            other => panic!("attendu DesignatedAccountsWrongType, obtenu {other:?}"),
        }
    }

    /// AC4 — les créanciers portent le rôle *Dettes fournisseurs*, sont retypés
    /// en ACTIF en le gardant : la saisie est refusée, rien n'est écrit.
    #[sqlx::test(migrations = "./test-schema")]
    async fn ac4_payable_retyped_asset_is_refused(pool: MySqlPool) {
        let ctx = setup(&pool).await;
        let payable = ctx.seeded.accounts["2000"];
        update_account(
            &pool,
            &ctx,
            payable,
            AccountType::Liability,
            Some(AccountRole::Payable),
        )
        .await;
        // #1066 : le rôle est vu POSÉ (et le compte au passif) avant le retypage.
        let before = accounts::find_by_id(&pool, payable).await.unwrap().unwrap();
        assert_eq!(before.role, Some(AccountRole::Payable), "rôle posé");
        assert_eq!(before.account_type, AccountType::Liability);
        update_account(
            &pool,
            &ctx,
            payable,
            AccountType::Asset,
            Some(AccountRole::Payable),
        )
        .await;
        let role = accounts::find_by_id(&pool, payable)
            .await
            .unwrap()
            .unwrap()
            .role;
        assert_eq!(role, Some(AccountRole::Payable), "le rôle reste posé");

        let err = supplier_invoices::create_validated(
            &pool,
            one_line(&ctx, dec!(100.00), dec!(0)),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect_err("refusée");
        assert_eq!(err.error_code(), "DESIGNATED_ACCOUNT_WRONG_TYPE");
        assert_eq!(
            wrong_type(err),
            vec![(
                payable,
                "2000".to_string(),
                DesignatedSetting::Payable,
                AccountType::Liability,
                AccountType::Asset,
            )]
        );
        assert_nothing_written(&pool, &ctx).await;
    }

    /// AC4 — la TVA récupérable retypée en PASSIF : refusée avec TVA ; sans
    /// TVA, elle n'est pas écrite et la saisie passe.
    #[sqlx::test(migrations = "./test-schema")]
    async fn ac4_vat_recoverable_retyped_liability_is_refused_only_when_vat_is_written(
        pool: MySqlPool,
    ) {
        let ctx = setup(&pool).await;
        update_account(
            &pool,
            &ctx,
            ctx.recoverable_id,
            AccountType::Liability,
            None,
        )
        .await;

        let err = supplier_invoices::create_validated(
            &pool,
            one_line(&ctx, dec!(100.00), dec!(8.10)),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect_err("avec TVA : refusée");
        assert_eq!(
            wrong_type(err),
            vec![(
                ctx.recoverable_id,
                "1171".to_string(),
                DesignatedSetting::VatRecoverable,
                AccountType::Asset,
                AccountType::Liability,
            )]
        );
        assert_nothing_written(&pool, &ctx).await;

        supplier_invoices::create_validated(
            &pool,
            one_line(&ctx, dec!(100.00), dec!(0)),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect("sans TVA : la TVA récupérable n'est pas écrite, la saisie passe");
    }

    /// AC4, AC7 (V3-3, M8) — créanciers `2000` retypés en actif ET TVA
    /// récupérable `1171` retypée en passif : un refus, rangé PAR NUMÉRO (`1171`
    /// puis `2000`) alors que l'ordre des rôles donnerait `2000` puis `1171`.
    #[sqlx::test(migrations = "./test-schema")]
    async fn ac4_two_retyped_purchase_accounts_are_ordered_by_number(pool: MySqlPool) {
        let ctx = setup(&pool).await;
        let payable = ctx.seeded.accounts["2000"];
        update_account(&pool, &ctx, payable, AccountType::Asset, None).await;
        update_account(
            &pool,
            &ctx,
            ctx.recoverable_id,
            AccountType::Liability,
            None,
        )
        .await;

        let err = supplier_invoices::create_validated(
            &pool,
            one_line(&ctx, dec!(100.00), dec!(8.10)),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect_err("refusée");
        let numeros: Vec<String> = wrong_type(err).into_iter().map(|r| r.1).collect();
        assert_eq!(numeros, vec!["1171".to_string(), "2000".to_string()]);
        assert_nothing_written(&pool, &ctx).await;
    }
}

// ---------------------------------------------------------------------------
// Story 15-6b (#474, AC4) — un règlement ne vise pas le compte qu'il solde
// ---------------------------------------------------------------------------

/// Le règlement fournisseur refusé ne laisse rien : facture `open`, version
/// inchangée, aucune écriture neuve.
async fn assert_supplier_nothing_written(
    pool: &MySqlPool,
    invoice_id: i64,
    (entries_before, version_before): (i64, i32),
) {
    let (status, version, settlement): (String, i32, Option<i64>) = sqlx::query_as(
        "SELECT status, version, settlement_journal_entry_id FROM supplier_invoices WHERE id = ?",
    )
    .bind(invoice_id)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(status, "open");
    assert_eq!(version, version_before);
    assert!(settlement.is_none());
    let entries: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(entries, entries_before, "aucune écriture neuve");
}

async fn supplier_before(pool: &MySqlPool, invoice_id: i64) -> (i64, i32) {
    let entries: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap();
    let version: i32 = sqlx::query_scalar("SELECT version FROM supplier_invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(pool)
        .await
        .unwrap();
    (entries, version)
}

fn assert_payable_refusal(err: &DbError, payable: i64) {
    match err {
        DbError::SettlementCounterpartyIsClaimAccount {
            account_id,
            account_number,
            claim: kesh_db::errors::ClaimSide::Payable,
            role: kesh_db::errors::SettlementAccountRole::Counterparty,
            batch: None,
        } => {
            assert_eq!(*account_id, payable);
            assert_eq!(account_number.as_deref(), Some("2000"));
        }
        other => panic!("refus de contrepartie attendu, obtenu {other:?}"),
    }
}

/// Story 15-6b, test 5 — **compte interne = 2000** : `D 2000 / C 2000` refusé.
#[sqlx::test(migrations = "./test-schema")]
async fn pay_with_the_payable_account_as_internal_account_is_refused(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let payable = ctx.seeded.accounts["2000"];
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(500.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let before = supplier_before(&pool, created.invoice.id).await;

    let err = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount {
            account_id: payable,
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("la dette comme contrepartie doit être refusée");
    assert_payable_refusal(&err, payable);
    assert_supplier_nothing_written(&pool, created.invoice.id, before).await;
}

/// Story 15-6b, test 6 — **virement sur un compte bancaire lié au 2000** : même
/// refus. (La fixture `pay_bank_transfer_uses_journal_account` lie au 1100 :
/// elle reste valide, le compte soldé est 2000.)
#[sqlx::test(migrations = "./test-schema")]
async fn pay_by_a_bank_account_linked_to_the_payable_account_is_refused(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let payable = ctx.seeded.accounts["2000"];
    let bank = bank_accounts::create(
        &pool,
        NewBankAccount {
            company_id: ctx.seeded.company_id,
            bank_name: "Banque Test".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
        .bind(payable)
        .bind(bank.id)
        .execute(&pool)
        .await
        .unwrap();
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(500.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let before = supplier_before(&pool, created.invoice.id).await;

    let err = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::BankTransfer {
            bank_account_id: bank.id,
        },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("un compte bancaire lié à la dette doit être refusé");
    assert_payable_refusal(&err, payable);
    assert_supplier_nothing_written(&pool, created.invoice.id, before).await;
}

/// Story 15-1a-ii (AC9 (d), R6, C106) — l'annulation d'une facture
/// fournisseur validée et non payée contre-passe son achat : la ligne
/// fournisseurs (`2000`, passif, lettrable) et son miroir forment un groupe
/// `reversal`. L'origine reste l'écriture d'**achat** de la facture (motif
/// `OwnedBySupplierInvoice`) : ce groupe ne se dissout pas à la main —
/// `dissolve_group_in_tx` en mode `Manual` (celui de `DELETE /letterings`)
/// rend `LetteringLineOwnedByDocument`, sans quoi la paire resterait ouverte
/// pour toujours (R5 interdit de la relettrer).
#[sqlx::test(migrations = "./test-schema")]
async fn supplier_invoice_cancel_letters_a_pair_that_cannot_be_dissolved_by_hand(pool: MySqlPool) {
    use kesh_db::repositories::letterings::{self, Actor, Mode};
    let (ctx, id) = monter_achat(&pool, &[], false).await;
    let achat: i64 =
        sqlx::query_scalar("SELECT purchase_journal_entry_id FROM supplier_invoices WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    supplier_invoices::cancel(
        &pool,
        ctx.seeded.company_id,
        id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("annulation");

    let fournisseurs = ctx.seeded.accounts["2000"];
    let (ligne, key, origin): (i64, Option<i64>, Option<String>) = sqlx::query_as(
        "SELECT id, lettering_key, lettering_origin FROM journal_entry_lines \
         WHERE entry_id = ? AND account_id = ?",
    )
    .bind(achat)
    .bind(fournisseurs)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        key,
        Some(ligne),
        "la ligne fournisseurs de l'achat est lettrée"
    );
    assert_eq!(origin.as_deref(), Some("reversal"));
    let miroir: Option<i64> = sqlx::query_scalar(
        "SELECT jel.lettering_key FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE je.reverses_entry_id = ? AND jel.account_id = ?",
    )
    .bind(achat)
    .bind(fournisseurs)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(miroir, key, "avec son miroir");

    let mut tx = pool.begin().await.unwrap();
    let r = letterings::dissolve_group_in_tx(
        &mut tx,
        ctx.seeded.company_id,
        ligne,
        Mode::Manual,
        Actor {
            user_id: ctx.seeded.admin_user_id,
            api_key_id: None,
        },
    )
    .await;
    tx.rollback().await.unwrap();
    assert!(
        matches!(
            r,
            Err(DbError::LetteringLineOwnedByDocument {
                blocker: kesh_db::errors::ReversalBlocker::OwnedBySupplierInvoice,
                ..
            })
        ),
        "obtenu {r:?}"
    );
}

/// Story 15-1a2-0 (#518, AC5) — achat et paiement par les gestes, groupe sur les
/// deux lignes créanciers, verrou ENSUITE : l'annulation du **paiement** et
/// celle de la **facture** sont refusées au rang 2 bis, chacune dans sa
/// famille ; rien n'est écrit, la facture reste `paid` ; les deux prédicteurs
/// le disent.
#[sqlx::test(migrations = "./test-schema")]
async fn supplier_cancels_are_refused_under_a_frozen_lettering(pool: MySqlPool) {
    use SettlementCancelBlocker::DocumentLetteringInClosedPeriods as Fige;
    let ctx = setup(&pool).await;
    // Story 35-5a0 (D4, revue P2) : le jour de l'horloge de test.
    let dd = crate::jour::aujourd_hui_test() - chrono::Duration::days(60);
    let (id, achat, paiement) = paid_invoice(
        &pool,
        &ctx,
        dd - chrono::Duration::days(20),
        dd - chrono::Duration::days(10),
    )
    .await;
    let cle = figer(
        &pool,
        &ctx,
        achat,
        paiement,
        dd - chrono::Duration::days(10),
    )
    .await;
    let company_id = ctx.seeded.company_id;
    let user = ctx.seeded.admin_user_id;

    let mut conn = pool.acquire().await.unwrap();
    let paiement_lu = supplier_invoices::supplier_settlement_cancel_blocker(
        &mut conn,
        company_id,
        id,
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect("prédicteur du paiement");
    let facture_lue = supplier_invoices::supplier_invoice_cancel_blocker(&mut conn, company_id, id)
        .await
        .expect("prédicteur de la facture");
    drop(conn);
    assert_eq!(
        paiement_lu.map(|h| h.0),
        Some(Fige),
        "settlementCancelBlockedBy"
    );
    assert_eq!(facture_lue.map(|h| h.0), Some(Fige), "cancelBlockedBy");

    let tables = ["journal_entries", "audit_log"];
    let mut avant = Vec::new();
    for t in tables {
        avant.push(count(&pool, &format!("SELECT COUNT(*) FROM {t}")).await);
    }

    let err =
        supplier_invoices::cancel_settlement(&pool, company_id, id, Acteur::utilisateur(user))
            .await
            .expect_err("paiement figé");
    assert!(
        matches!(err, DbError::SettlementNotCancellable { blocker: Fige }),
        "{err:?}"
    );
    let err = supplier_invoices::cancel(&pool, company_id, id, Acteur::utilisateur(user))
        .await
        .expect_err("facture figée");
    assert!(
        matches!(
            err,
            DbError::SupplierInvoiceNotCancellable { blocker: Fige }
        ),
        "{err:?}"
    );

    for (t, n) in tables.iter().zip(avant) {
        assert_eq!(
            count(&pool, &format!("SELECT COUNT(*) FROM {t}")).await,
            n,
            "rien d'écrit dans {t}"
        );
    }
    let (status, reglement): (String, Option<i64>) = sqlx::query_as(
        "SELECT status, settlement_journal_entry_id FROM supplier_invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(status, "paid", "la facture reste payée");
    assert_eq!(reglement, Some(paiement), "son règlement reste attaché");
    assert_eq!(
        lignes_du_groupe(&pool, cle).await,
        2,
        "les marques sont intactes"
    );
}

// ---------------------------------------------------------------------------
// Story 28-4a (#642) — le compte bancaire clos : T-a48 (b) et (c)
// ---------------------------------------------------------------------------
mod compte_bancaire_clos {
    use super::*;

    /// Comme [`monter`], mais la facture est payée **par virement** vers un
    /// compte bancaire ouvert (non principal) : sans quoi la garde du compte
    /// clos ne passe pas, et le test ne verrait pas sa position — le défaut
    /// des tests d'entrelacement existants, réglés en espèces. Achat à
    /// `D − 20`, paiement à `D − 10`, dans l'exercice seedé raccourci à `D`.
    async fn monter_par_virement(pool: &MySqlPool) -> (Ctx, i64) {
        let ctx = setup(pool).await;
        // Story 35-5a0 (D4) — le jour du montage, celui de l'horloge de test,
        // que reçoit aussi le paiement ci-dessous (bloqueurs de la vue).
        let today = crate::jour::aujourd_hui_test();
        let dd = today - chrono::Duration::days(60);
        sqlx::query("UPDATE fiscal_years SET end_date = ? WHERE id = ?")
            .bind(dd)
            .bind(ctx.seeded.fiscal_year_id)
            .execute(pool)
            .await
            .expect("raccourcir l'exercice");
        fiscal_years::create(
            pool,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
            kesh_db::entities::NewFiscalYear {
                company_id: ctx.seeded.company_id,
                name: "Courant".into(),
                start_date: dd + chrono::Duration::days(1),
                end_date: d(2030, 12, 31),
            },
        )
        .await
        .expect("exercice courant");
        let bank = bank_accounts::create(
            pool,
            NewBankAccount {
                company_id: ctx.seeded.company_id,
                bank_name: "Banque Test".into(),
                iban: "CH9300762011623852957".into(),
                qr_iban: None,
                is_primary: false,
            },
        )
        .await
        .unwrap();
        sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
            .bind(ctx.seeded.accounts["1100"])
            .bind(bank.id)
            .execute(pool)
            .await
            .unwrap();
        let mut new = one_line(&ctx, dec!(100.00), dec!(0));
        new.invoice_date = dd - chrono::Duration::days(20);
        new.due_date = Some(new.invoice_date);
        let created = supplier_invoices::create_validated(
            pool,
            new,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect("création");
        supplier_invoices::pay(
            pool,
            ctx.seeded.company_id,
            created.invoice.id,
            SettlementChoice::BankTransfer {
                bank_account_id: bank.id,
            },
            dd - chrono::Duration::days(10),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect("paiement par virement");
        (ctx, created.invoice.id)
    }

    /// Lance `geste` pendant qu'une clôture de l'exercice seedé est en cours,
    /// ne valide la clôture qu'une fois le geste vu en attente d'un verrou sur
    /// `fiscal_years`, et rend son issue.
    async fn pendant_une_cloture<F>(pool: &MySqlPool, ctx: &Ctx, geste: F) -> Result<(), DbError>
    where
        F: std::future::Future<Output = Result<(), DbError>> + Send + 'static,
    {
        let mut closing = pool.begin().await.unwrap();
        sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
            .bind(ctx.seeded.fiscal_year_id)
            .execute(&mut *closing)
            .await
            .unwrap();
        let tache = tokio::spawn(geste);
        let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
            pool,
            &["fiscal_years", "FOR UPDATE"],
            || tache.is_finished(),
        )
        .await;
        if !vue {
            panic!(
                "le geste a fini sans attendre de verrou : {:?}",
                tache.await
            );
        }
        closing.commit().await.unwrap();
        tache.await.expect("tâche")
    }

    /// Le compte bancaire du paiement de la facture `id` (montage).
    async fn compte_du_paiement(pool: &MySqlPool, id: i64) -> i64 {
        sqlx::query_scalar("SELECT settlement_bank_account_id FROM supplier_invoices WHERE id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .expect("compte du paiement")
    }

    async fn archiver(pool: &MySqlPool, bank: i64) {
        sqlx::query("UPDATE bank_accounts SET archived = TRUE WHERE id = ?")
            .bind(bank)
            .execute(pool)
            .await
            .unwrap();
    }

    /// Revue P1 (E-2) — l'« Interdit » des annulations, W29 : le règlement d'une
    /// facture payée par virement vers un compte **archivé** s'annule. Tue la
    /// mutation « `ensure_open_unarchived_in_tx` » au site W29.
    #[sqlx::test(migrations = "./test-schema")]
    async fn w29_annule_un_virement_vers_un_compte_archive(pool: MySqlPool) {
        let (ctx, id) = monter_par_virement(&pool).await;
        archiver(&pool, compte_du_paiement(&pool, id).await).await;
        let done = supplier_invoices::cancel_settlement(
            &pool,
            ctx.seeded.company_id,
            id,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect("annulation du paiement vers un compte archivé");
        assert_eq!(done.invoice.invoice.status, "open");
    }

    /// Revue P1 (E-2) — idem, W28 : la facture payée par virement vers un compte
    /// **archivé** s'annule. Tue la mutation au site W28.
    #[sqlx::test(migrations = "./test-schema")]
    async fn w28_annule_une_facture_payee_vers_un_compte_archive(pool: MySqlPool) {
        let (ctx, id) = monter_par_virement(&pool).await;
        archiver(&pool, compte_du_paiement(&pool, id).await).await;
        let done = supplier_invoices::cancel(
            &pool,
            ctx.seeded.company_id,
            id,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect("annulation de la facture payée vers un compte archivé");
        assert_eq!(done.invoice.status, "cancelled");
    }

    /// T-a48 (b) (AC7, second volet, W29) — l'annulation du règlement d'une
    /// facture payée par virement attend la clôture concurrente de l'exercice
    /// du règlement, puis refuse. Garde avancée avant (1-bis) : la vue naîtrait
    /// avant l'attente et l'annulation passerait (tue M38).
    #[sqlx::test(migrations = "./test-schema")]
    async fn w29_attend_la_cloture_par_virement(pool: MySqlPool) {
        let (ctx, id) = monter_par_virement(&pool).await;
        let p = pool.clone();
        let (c, u) = (ctx.seeded.company_id, ctx.seeded.admin_user_id);
        let result = pendant_une_cloture(&pool, &ctx, async move {
            supplier_invoices::cancel_settlement(&p, c, id, Acteur::utilisateur(u))
                .await
                .map(|_| ())
        })
        .await;
        assert!(
            matches!(
                result,
                Err(DbError::SettlementNotCancellable {
                    blocker: SettlementCancelBlocker::FiscalYearClosed
                })
            ),
            "l'annulation devait attendre la clôture puis refuser — reçu {result:?}"
        );
    }

    /// T-a48 (c) (AC7, second volet, W28) — l'annulation d'une facture payée
    /// par virement attend la clôture concurrente de l'exercice d'**achat**,
    /// puis refuse. Garde avancée avant le verrou de l'écriture d'achat et de
    /// son exercice : l'annulation passerait (tue M39).
    #[sqlx::test(migrations = "./test-schema")]
    async fn w28_attend_la_cloture_par_virement(pool: MySqlPool) {
        let (ctx, id) = monter_par_virement(&pool).await;
        let p = pool.clone();
        let (c, u) = (ctx.seeded.company_id, ctx.seeded.admin_user_id);
        let result = pendant_une_cloture(&pool, &ctx, async move {
            supplier_invoices::cancel(&p, c, id, Acteur::utilisateur(u))
                .await
                .map(|_| ())
        })
        .await;
        assert!(
            matches!(
                result,
                Err(DbError::SupplierInvoiceNotCancellable {
                    blocker: SettlementCancelBlocker::FiscalYearClosed
                })
            ),
            "l'annulation devait attendre la clôture puis refuser — reçu {result:?}"
        );
    }
}

/// T-b29 (Story 30-1b, #686, AC-b16) — le paiement depuis la fiche pose
/// `paid_at` à la **date du paiement** saisie (minuit), et non à l'heure de
/// l'enregistrement : la même date que l'écriture de règlement.
#[sqlx::test(migrations = "./test-schema")]
async fn pay_sets_paid_at_to_the_payment_date(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let account_id = ctx.seeded.accounts["1000"];
    let paid = supplier_invoices::pay(
        &pool,
        ctx.seeded.company_id,
        created.invoice.id,
        SettlementChoice::InternalAccount { account_id },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    assert_eq!(
        paid.invoice.paid_at,
        Some(d(2026, 6, 20).and_hms_opt(0, 0, 0).unwrap()),
        "paid_at = la date du paiement, à minuit"
    );
}

// ---------------------------------------------------------------------------
// Story v017-3b (#687) — une ligne de facture fournisseur naît au centime.
// ---------------------------------------------------------------------------

/// Une ligne de la facture de test : quantité, prix, taux, compte 4000.
fn line(
    ctx: &Ctx,
    quantity: Decimal,
    unit_price: Decimal,
    vat_rate: Decimal,
) -> NewSupplierInvoiceLine {
    NewSupplierInvoiceLine {
        vat_code_id: None,
        vat_amount: None,
        declared_base_amount: None,
        description: "Prestation".into(),
        quantity,
        unit_price,
        vat_rate,
        expense_account_id: ctx.seeded.accounts["4000"],
    }
}

/// La facture de test, aux lignes données.
fn with_lines(ctx: &Ctx, lines: Vec<NewSupplierInvoiceLine>) -> NewSupplierInvoice {
    NewSupplierInvoice {
        prices_include_vat: false,
        lines,
        ..one_line(ctx, dec!(1), dec!(0))
    }
}

/// Ce que la création écrit : factures, écritures, traces `supplier_invoice.created`.
async fn written(pool: &MySqlPool, company_id: i64) -> (i64, i64, i64) {
    let count = |sql: &'static str| async move {
        sqlx::query_scalar::<_, i64>(sql)
            .bind(company_id)
            .fetch_one(pool)
            .await
            .unwrap()
    };
    (
        count("SELECT COUNT(*) FROM supplier_invoices WHERE company_id = ?").await,
        count("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?").await,
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM audit_log WHERE action = 'supplier_invoice.created'",
        )
        .fetch_one(pool)
        .await
        .unwrap(),
    )
}

/// AC-4 (v017-3b) — le refus au niveau du dépôt : la ligne fautive est nommée
/// par son rang 1-based et son montant normalisé, et rien n'est écrit.
/// Tue M3 (l'appel retiré de `create_in_tx`).
#[sqlx::test(migrations = "./test-schema")]
async fn create_refuses_a_line_not_in_centimes(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let company = ctx.seeded.company_id;
    let avant = written(&pool, company).await;

    let cas: [(Vec<NewSupplierInvoiceLine>, usize, Decimal); 3] = [
        (
            vec![line(&ctx, dec!(3), dec!(33.3333), dec!(0))],
            1,
            dec!(99.9999),
        ),
        (
            vec![
                line(&ctx, dec!(1), dec!(10.00), dec!(8.1)),
                line(&ctx, dec!(1.5), dec!(3.333), dec!(0)),
            ],
            2,
            dec!(4.9995),
        ),
        // Deux lignes sous le centime dont la SOMME l'est (0.01) : la règle
        // porte sur chaque ligne, non sur le total (validation P1, R7).
        (
            vec![
                line(&ctx, dec!(1), dec!(0.005), dec!(0)),
                line(&ctx, dec!(1), dec!(0.005), dec!(0)),
            ],
            1,
            dec!(0.005),
        ),
    ];
    for (lines, rang, montant) in cas {
        let err = supplier_invoices::create_validated(
            &pool,
            with_lines(&ctx, lines),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect_err("la ligne n'est pas au centime");
        match err {
            DbError::SupplierLineNotInCentimes { line, line_total } => {
                assert_eq!(line, rang);
                assert_eq!(line_total, montant);
                assert_eq!(line_total.to_string(), montant.normalize().to_string());
            }
            other => panic!("attendu SupplierLineNotInCentimes, reçu {other:?}"),
        }
        assert_eq!(written(&pool, company).await, avant, "rien n'est écrit");
    }
}

/// AC-4 (v017-3b, validation P2, R1) — un produit négatif ET sous le centime
/// sort en refus de **positivité**, jamais en « pas au centime ». Tue M10.
#[sqlx::test(migrations = "./test-schema")]
async fn create_judges_positivity_before_the_centime(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    for (q, p) in [(dec!(-1), dec!(33.3333)), (dec!(1), dec!(-0.005))] {
        let err = supplier_invoices::create_validated(
            &pool,
            with_lines(&ctx, vec![line(&ctx, q, p, dec!(0))]),
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect_err("ligne négative");
        match err {
            DbError::IllegalStateTransition(m) => {
                assert!(m.contains("strictement positifs"), "{m}")
            }
            other => panic!("attendu le refus de positivité pour {q} × {p}, reçu {other:?}"),
        }
    }
}

/// AC-4 (v017-3b) — invariant : une facture créée a un TTC au centime, que la
/// ligne créanciers de son écriture d'achat égale.
#[sqlx::test(migrations = "./test-schema")]
async fn a_created_invoice_has_a_total_in_centimes(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let cas = vec![
        vec![line(&ctx, dec!(1), dec!(99.95), dec!(0))],
        vec![line(&ctx, dec!(2), dec!(0.125), dec!(8.1))],
        vec![
            line(&ctx, dec!(3), dec!(12.35), dec!(2.6)),
            line(&ctx, dec!(0.5), dec!(7.30), dec!(8.1)),
            line(&ctx, dec!(4), dec!(2.5000), dec!(0)),
        ],
    ];
    for (i, lines) in cas.into_iter().enumerate() {
        let mut new = with_lines(&ctx, lines);
        new.supplier_invoice_number = Some(format!("FF-C-{i}"));
        let created = supplier_invoices::create_validated(
            &pool,
            new,
            Acteur::utilisateur(ctx.seeded.admin_user_id),
        )
        .await
        .expect("lignes au centime");
        let total = created.invoice.total_amount;
        assert!(
            total.normalize().scale() <= 2,
            "TTC {total} sous le centime"
        );
        let payable: Decimal = sqlx::query_scalar(
            "SELECT credit FROM journal_entry_lines WHERE entry_id = ? AND credit > 0",
        )
        .bind(created.invoice.purchase_journal_entry_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(payable, total, "la ligne créanciers égale le TTC");
    }
}

/// D9 (v017-3b) — la passe de forme, seule : l'ordre positivité → centime →
/// TVA, ligne par ligne, et les `line_total` rendus.
#[test]
fn purchase_lines_form_orders_its_refusals() {
    let l = |q: Decimal, p: Decimal, t: Decimal| NewSupplierInvoiceLine {
        vat_code_id: None,
        vat_amount: None,
        declared_base_amount: None,
        description: "x".into(),
        quantity: q,
        unit_price: p,
        vat_rate: t,
        expense_account_id: 1,
    };
    assert_eq!(
        supplier_invoices::purchase_lines_form(&[l(dec!(2), dec!(0.125), dec!(8.1))], false)
            .unwrap(),
        vec![dec!(0.250)]
    );
    // Centime avant la TVA, sur la même ligne.
    assert!(matches!(
        supplier_invoices::purchase_lines_form(&[l(dec!(3), dec!(33.3333), dec!(101))], false),
        Err(DbError::SupplierLineNotInCentimes { line: 1, .. })
    ));
    // La TVA d'une ligne antérieure avant le centime d'une ligne ultérieure.
    assert!(matches!(
        supplier_invoices::purchase_lines_form(
            &[
                l(dec!(1), dec!(1), dec!(101)),
                l(dec!(3), dec!(33.3333), dec!(0)),
            ],
            false
        ),
        Err(DbError::IllegalStateTransition(_))
    ));
    // Positivité avant le centime.
    assert!(matches!(
        supplier_invoices::purchase_lines_form(&[l(dec!(-1), dec!(33.3333), dec!(0))], false),
        Err(DbError::IllegalStateTransition(_))
    ));
}

/// Story 111-1 (#825, T3) — défense en profondeur : un produit `quantité × prix`
/// que `Decimal` ne représente pas est un refus 400 (`SupplierLineOutOfRange`,
/// rang 1-based), jamais une panique. `Decimal::MAX` seul, au prix 1, ne
/// déborderait pas : le prix vaut 2 (mutation M20).
#[test]
fn purchase_lines_form_refuses_an_unrepresentable_product() {
    let l = |q: Decimal, p: Decimal| NewSupplierInvoiceLine {
        vat_code_id: None,
        vat_amount: None,
        declared_base_amount: None,
        description: "x".into(),
        quantity: q,
        unit_price: p,
        vat_rate: dec!(0),
        expense_account_id: 1,
    };
    assert!(matches!(
        supplier_invoices::purchase_lines_form(&[l(Decimal::MAX, dec!(2))], false),
        Err(DbError::SupplierLineOutOfRange { line: 1 })
    ));
    assert!(matches!(
        supplier_invoices::purchase_lines_form(
            &[l(dec!(1), dec!(1)), l(Decimal::MAX, Decimal::MAX),],
            false
        ),
        Err(DbError::SupplierLineOutOfRange { line: 2 })
    ));
}

/// Story 111-1 (#825, T3) — un appel direct à `create_draft_in_tx` dont `Σ HT`
/// déborde `Decimal` rend `SupplierInvoiceTotalOutOfRange` : ni panique, ni
/// brouillon écrit (mutation M21).
#[sqlx::test(migrations = "./test-schema")]
async fn create_draft_with_an_overflowing_total_is_refused(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let mut new = one_line(&ctx, dec!(1), dec!(0));
    // Deux lignes de 5·10^28 : chacune tient, leur somme dépasse 7,9·10^28.
    let ligne = |ctx: &Ctx| NewSupplierInvoiceLine {
        vat_code_id: None,
        vat_amount: None,
        declared_base_amount: None,
        description: "Énorme".into(),
        quantity: dec!(1),
        unit_price: dec!(50000000000000000000000000000),
        vat_rate: dec!(0),
        expense_account_id: ctx.seeded.accounts["4000"],
    };
    new.lines = vec![ligne(&ctx), ligne(&ctx)];
    let mut tx = pool.begin().await.unwrap();
    let err = supplier_invoices::create_draft_in_tx(
        &mut tx,
        new,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect_err("le total déborde");
    assert!(
        matches!(err, DbError::SupplierInvoiceTotalOutOfRange),
        "{err:?}"
    );
    drop(tx);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM supplier_invoices")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "rien d'écrit");
}

/// Story 111-1 (#825, R2-111-1-2) — la promesse du manuel (« sa validation reste
/// possible ») : un brouillon d'avant les plafonds de route, dont une ligne
/// totalise 2·10^12 (au-dessus du plafond de ligne), inséré directement par le
/// dépôt, se **valide** : la validation ne rejuge pas les plafonds.
#[sqlx::test(migrations = "./test-schema")]
async fn a_draft_above_the_route_caps_can_still_be_validated(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let u = ctx.seeded.admin_user_id;
    let mut new = one_line(&ctx, dec!(2000000000000), dec!(0));
    new.due_date = None;
    let mut tx = pool.begin().await.unwrap();
    let draft = supplier_invoices::create_draft_in_tx(&mut tx, new, Acteur::utilisateur(u))
        .await
        .expect("le dépôt ne plafonne pas");
    let validated = supplier_invoices::validate_in_tx(
        &mut tx,
        ctx.seeded.company_id,
        draft.invoice.id,
        draft.invoice.version,
        Acteur::utilisateur(u),
    )
    .await
    .expect("la validation ne rejuge pas les plafonds");
    assert_eq!(validated.invoice.status, "open");
    assert_eq!(validated.invoice.total_amount, dec!(2000000000000));
    tx.commit().await.unwrap();
}

/// Story 85-7a (AC-1, AC-2, AC-5, AC-9) — la TVA facturée et la base déclarée
/// dans la passe de forme : `vatAmount` ≥ 0 au centime, base déclarée > 0 au
/// centime, la ligne de TVA seule (quantité 1, taux 0, pas de TVA saisie), et en
/// TTC une TVA saisie inférieure au brut.
#[test]
fn purchase_lines_form_judges_the_invoiced_vat() {
    use kesh_db::errors::RefusDocumentTva as R;
    let l = |q: Decimal, p: Decimal, t: Decimal, va: Option<Decimal>, b: Option<Decimal>| {
        NewSupplierInvoiceLine {
            vat_code_id: None,
            vat_amount: va,
            declared_base_amount: b,
            description: "x".into(),
            quantity: q,
            unit_price: p,
            vat_rate: t,
            expense_account_id: 1,
        }
    };
    let refus = |lines: &[NewSupplierInvoiceLine], ttc| match supplier_invoices::purchase_lines_form(
        lines, ttc,
    ) {
        Err(DbError::VatDocumentRefused(r)) => r,
        autre => panic!("refus attendu : {autre:?}"),
    };
    let ligne = |va| l(dec!(1), dec!(108.10), dec!(8.1), va, None);
    // TVA saisie négative ou sous le centime.
    assert_eq!(
        refus(&[ligne(Some(dec!(-1)))], false),
        R::SupplierLineField {
            line: 1,
            field: "vatAmount"
        }
    );
    assert_eq!(
        refus(&[ligne(Some(dec!(8.105)))], false),
        R::SupplierLineField {
            line: 1,
            field: "vatAmount"
        }
    );
    // TTC : la TVA égale au brut est refusée, juste en dessous admise ; en HT, rien.
    assert_eq!(
        refus(&[ligne(Some(dec!(108.10)))], true),
        R::SupplierLineVatNotBelowGross { line: 1 }
    );
    assert!(supplier_invoices::purchase_lines_form(&[ligne(Some(dec!(108.09)))], true).is_ok());
    assert!(supplier_invoices::purchase_lines_form(&[ligne(Some(dec!(108.10)))], false).is_ok());
    // TVA seule : base > 0 au centime, pas de TVA saisie > 0, taux 0, quantité 1.
    let seule = |q, t, va, b| l(q, dec!(81), t, va, Some(b));
    assert_eq!(
        refus(&[seule(dec!(1), dec!(0), None, dec!(0))], false),
        R::SupplierLineField {
            line: 1,
            field: "declaredBaseAmount"
        }
    );
    assert_eq!(
        refus(
            &[seule(dec!(1), dec!(0), Some(dec!(81)), dec!(1000))],
            false
        ),
        R::SupplierLineVatNotAllowed { line: 1 }
    );
    assert_eq!(
        refus(&[seule(dec!(1), dec!(8.1), None, dec!(1000))], false),
        R::SupplierLineField {
            line: 1,
            field: "vatRate"
        }
    );
    assert_eq!(
        refus(&[seule(dec!(2), dec!(0), None, dec!(1000))], false),
        R::SupplierLineField {
            line: 1,
            field: "quantity"
        }
    );
    // 0 saisi admis sur une TVA seule (sans effet).
    assert!(
        supplier_invoices::purchase_lines_form(
            &[seule(dec!(1), dec!(0), Some(dec!(0)), dec!(1000))],
            true
        )
        .is_ok()
    );
}

// ---------------------------------------------------------------------------
// Story 34-8 (#938) — les enveloppes rendent ce qu'elles ont écrit
// ---------------------------------------------------------------------------

/// AC-1 (Story 34-8, #938) — les cinq enveloppes rendent la **vue** lue dans leur
/// transaction, avant le commit : elle égale, champ à champ, une relecture par
/// [`supplier_invoices::get_settlement_view`] qui la suit. La vue porte les motifs
/// de refus (`settlement_cancel_blocker`, `invoice_cancel_blocker`), que
/// `SupplierInvoiceWithLines` n'avait pas.
#[sqlx::test(migrations = "./test-schema")]
async fn the_wrappers_return_the_view_of_what_they_wrote(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let c = ctx.seeded.company_id;
    let u = ctx.seeded.admin_user_id;
    let relue = |id: i64| {
        let pool = pool.clone();
        async move {
            supplier_invoices::get_settlement_view(&pool, c, id)
                .await
                .unwrap()
                .expect("facture")
        }
    };

    let draft = supplier_invoices::create_draft(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(u),
    )
    .await
    .unwrap();
    let id = draft.invoice.id;

    let validated =
        supplier_invoices::validate(&pool, c, id, draft.invoice.version, Acteur::utilisateur(u))
            .await
            .unwrap();
    assert_eq!(validated.invoice.status, "open");
    assert!(validated.invoice.internal_number.is_some(), "numéro posé");
    assert!(validated.invoice_cancel_blocker.is_none());
    assert_eq!(format!("{validated:?}"), format!("{:?}", relue(id).await));

    let unvalidated = supplier_invoices::unvalidate(
        &pool,
        c,
        id,
        validated.invoice.version,
        kesh_db::entities::Acteur::utilisateur(u),
    )
    .await
    .unwrap();
    assert_eq!(unvalidated.invoice.status, "draft");
    assert_eq!(format!("{unvalidated:?}"), format!("{:?}", relue(id).await));

    let validated = supplier_invoices::validate(
        &pool,
        c,
        id,
        unvalidated.invoice.version,
        Acteur::utilisateur(u),
    )
    .await
    .unwrap();
    let paid = supplier_invoices::pay(
        &pool,
        c,
        id,
        SettlementChoice::InternalAccount {
            account_id: ctx.seeded.accounts["1000"],
        },
        d(2026, 6, 20),
        Acteur::utilisateur(u),
    )
    .await
    .unwrap();
    assert_eq!(validated.invoice.status, "open");
    assert_eq!(paid.invoice.status, "paid");
    assert!(
        paid.settlement_cancel_blocker.is_none(),
        "{:?}",
        paid.settlement_cancel_blocker
    );
    assert_eq!(format!("{paid:?}"), format!("{:?}", relue(id).await));

    let done = supplier_invoices::cancel_settlement(&pool, c, id, Acteur::utilisateur(u))
        .await
        .unwrap();
    assert_eq!(done.invoice.invoice.status, "open");
    assert!(matches!(
        done.invoice.settlement_cancel_blocker,
        Some((SettlementCancelBlocker::SupplierInvoiceNotPaid, None, None))
    ));
    assert!(done.reversal_journal_entry_id > 0);
    assert_eq!(
        format!("{:?}", done.invoice),
        format!("{:?}", relue(id).await)
    );

    let cancelled = supplier_invoices::cancel(&pool, c, id, Acteur::utilisateur(u))
        .await
        .unwrap();
    assert_eq!(cancelled.invoice.status, "cancelled");
    assert!(cancelled.invoice_cancel_blocker.is_some(), "déjà annulée");
    assert_eq!(format!("{cancelled:?}"), format!("{:?}", relue(id).await));
}

/// Un témoin écrit dans la transaction : un compte `9999` ; rend son nombre
/// d'occurrences, une fois la transaction terminée.
async fn temoins(pool: &MySqlPool, company_id: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM accounts WHERE company_id = ? AND number = '9999'")
        .bind(company_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn ecrire_temoin(tx: &mut sqlx::Transaction<'_, sqlx::MySql>, company_id: i64) {
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '9999', 'Témoin 34-8', 'Asset')",
    )
    .bind(company_id)
    .execute(&mut **tx)
    .await
    .unwrap();
}

/// AC-5 (Story 34-8, #938 ; mutation M5) — **pas de commit sans réponse** : une
/// vue absente après une écriture réussie est un `DbError::Invariant`, et la
/// transaction est annulée (le témoin écrit dedans n'a pas survécu).
#[sqlx::test(migrations = "./test-schema")]
async fn commit_with_view_rolls_back_when_the_view_is_missing(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let c = ctx.seeded.company_id;
    let mut tx = pool.begin().await.unwrap();
    ecrire_temoin(&mut tx, c).await;
    let err = supplier_invoices::commit_with_view(tx, c, Ok::<(), DbError>(()), |_| 999_999_999)
        .await
        .expect_err("aucune facture : aucune vue");
    assert!(matches!(err, DbError::Invariant(_)), "{err:?}");
    assert_eq!(temoins(&pool, c).await, 0, "la transaction est annulée");
}

/// AC-1 (Story 34-8) — sur `Err`, la transaction est annulée, l'erreur rendue
/// telle quelle, et `view_id` n'est pas appelée ; sur `Ok`, la vue est lue et la
/// transaction validée.
#[sqlx::test(migrations = "./test-schema")]
async fn commit_with_view_rolls_back_on_error_and_commits_with_the_view(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let c = ctx.seeded.company_id;
    let id = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap()
    .invoice
    .id;

    let mut tx = pool.begin().await.unwrap();
    ecrire_temoin(&mut tx, c).await;
    let err = supplier_invoices::commit_with_view(
        tx,
        c,
        Err::<(), DbError>(DbError::NotFound),
        |_| -> i64 { panic!("view_id appelée sur Err") },
    )
    .await
    .expect_err("l'erreur passe");
    assert!(matches!(err, DbError::NotFound), "{err:?}");
    assert_eq!(temoins(&pool, c).await, 0, "annulée sur Err");

    let mut tx = pool.begin().await.unwrap();
    ecrire_temoin(&mut tx, c).await;
    let (view, rendu) = supplier_invoices::commit_with_view(tx, c, Ok::<_, DbError>(7), |_| id)
        .await
        .unwrap();
    assert_eq!(rendu, 7);
    assert_eq!(view.invoice.id, id);
    assert_eq!(temoins(&pool, c).await, 1, "validée sur Ok");
}

/// Revue P1 de la 34-8 (B-3 ; mutation M7) — **une lecture de vue en échec annule la
/// transaction**, comme une vue absente. La lecture échoue sans que la facture
/// manque : la transaction rattache l'écriture d'achat d'une facture validée à une
/// autre société, si bien que `supplier_invoice_cancel_blocker` ne la trouve plus
/// (`DbError::NotFound`, au rang 2 de `settlement_entry_cancel_blocker`). Le témoin et
/// ce rattachement n'ont pas survécu.
///
/// ⚠️ Le montage ne retire pas l'écriture d'achat (`purchase_journal_entry_id = NULL`) :
/// la contrainte `chk_supplier_invoices_entry_iff_not_draft` le refuse, ce qui a fait
/// échouer le premier montage — et a rendu la première mesure de M7 vide, rouge pour
/// une raison sans lien avec la mutation.
#[sqlx::test(migrations = "./test-schema")]
async fn commit_with_view_rolls_back_when_the_view_cannot_be_read(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let c = ctx.seeded.company_id;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let id = created.invoice.id;
    let achat = created
        .invoice
        .purchase_journal_entry_id
        .expect("facture validée : écriture d'achat");
    let autre = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre 34-8', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    let mut tx = pool.begin().await.unwrap();
    ecrire_temoin(&mut tx, c).await;
    let fait = sqlx::query("UPDATE journal_entries SET company_id = ? WHERE id = ?")
        .bind(autre)
        .bind(achat)
        .execute(&mut *tx)
        .await
        .expect("montage : l'écriture d'achat passée à une autre société");
    assert_eq!(fait.rows_affected(), 1, "montage : une ligne");
    let err = supplier_invoices::commit_with_view(tx, c, Ok::<(), DbError>(()), |_| id)
        .await
        .expect_err("la vue ne se lit pas");
    assert!(matches!(err, DbError::NotFound), "{err:?}");
    assert_eq!(temoins(&pool, c).await, 0, "la transaction est annulée");
    let societe: i64 = sqlx::query_scalar("SELECT company_id FROM journal_entries WHERE id = ?")
        .bind(achat)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        societe, c,
        "le rattachement à l'autre société n'a pas survécu"
    );
}

/// Story 37-3a (AC-5) — un compte de règlement **interne en devise** (par
/// ailleurs actif, imputable, distinct des créanciers ; société multi-devises,
/// compte passé en `USD` par SQL) est refusé au paiement d'une facture
/// fournisseur, sous son nom (`AccountInForeignCurrency`, compte et devise) :
/// le règlement s'écrit en CHF. Rien n'est écrit — aucune écriture de plus, la
/// facture reste `open` sans règlement. Sans l'appel de
/// `refuse_foreign_currency_accounts_in_tx` (étape 3 ter de `pay_in_tx_as`), le
/// refus viendrait du contrôle central de l'écriture (`AccountRequiresCurrency`) ;
/// revue de code P1.
#[sqlx::test(migrations = "./test-schema")]
async fn pay_with_foreign_currency_internal_account_is_rejected(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let c = ctx.seeded.company_id;
    let created = supplier_invoices::create_validated(
        &pool,
        one_line(&ctx, dec!(100.00), dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap();
    let usd = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '1090', 'Compte courant USD', 'Asset')",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query("UPDATE companies SET multi_currency_enabled = TRUE WHERE id = ?")
        .bind(c)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET currency = 'USD' WHERE id = ?")
        .bind(usd)
        .execute(&pool)
        .await
        .unwrap();
    let entries_sql = format!("SELECT COUNT(*) FROM journal_entries WHERE company_id = {c}");
    let entries_before = count(&pool, &entries_sql).await;

    let err = supplier_invoices::pay(
        &pool,
        c,
        created.invoice.id,
        SettlementChoice::InternalAccount { account_id: usd },
        d(2026, 6, 20),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    match err {
        DbError::AccountInForeignCurrency {
            account_id: Some(id),
            ref currency,
        } => {
            assert_eq!(id, usd);
            assert_eq!(currency, "USD");
        }
        other => panic!("attendu AccountInForeignCurrency, reçu {other:?}"),
    }
    assert_eq!(count(&pool, &entries_sql).await, entries_before);
    let (status, settlement): (String, Option<i64>) = sqlx::query_as(
        "SELECT status, settlement_journal_entry_id FROM supplier_invoices WHERE id = ?",
    )
    .bind(created.invoice.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((status.as_str(), settlement), ("open", None));
}

/// Story 63-1 (#1754, AC-12, D1) — **l'annulation de la facture tient l'exercice
/// de l'achat, et non celui du jour** : la facture payée de `monter` (achat et
/// paiement dans l'exercice raccourci à `aujourd'hui − 60 j`, un exercice
/// « Courant » ouvert qui couvre le jour), annulée par `cancel_in_tx`,
/// transaction tenue ouverte. Une sonde `FOR UPDATE NOWAIT` d'une autre
/// connexion trouve l'exercice de l'achat **tenu** — une clôture concurrente
/// attendrait l'annulation, qui passe dans cet exercice (première branche de
/// l'AC-12 ; la seconde, la clôture d'abord, est
/// `a_concurrent_close_waits_for_the_invoice_cancellation`) — et l'exercice du
/// jour **libre** : datée de l'achat, la contre-passation n'y écrit plus (sous
/// `Today`, l'inverse y tombait et le tenait). Tue M3.
#[sqlx::test(migrations = "./test-schema")]
async fn s631_ac12_l_annulation_tient_l_exercice_de_l_achat_et_non_celui_du_jour(pool: MySqlPool) {
    let (ctx, id) = monter(&pool, &[]).await;
    let courant: i64 =
        sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ? AND name = 'Courant'")
            .bind(ctx.seeded.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let sonde = "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE NOWAIT";
    let mut tx = pool.begin().await.unwrap();
    supplier_invoices::cancel_in_tx(
        &mut tx,
        ctx.seeded.company_id,
        id,
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("annulation dans la transaction");
    let libre_achat =
        kesh_db::test_fixtures::sonde_verrou_nowait(&pool, sonde, ctx.seeded.fiscal_year_id).await;
    let libre_du_jour = kesh_db::test_fixtures::sonde_verrou_nowait(&pool, sonde, courant).await;
    let (date, exercice): (NaiveDate, i64) = sqlx::query_as(
        "SELECT r.entry_date, r.fiscal_year_id FROM journal_entries r \
         JOIN supplier_invoices s ON s.purchase_journal_entry_id = r.reverses_entry_id \
         WHERE s.id = ?",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    let achat: NaiveDate = sqlx::query_scalar(
        "SELECT je.entry_date FROM journal_entries je \
         JOIN supplier_invoices s ON s.purchase_journal_entry_id = je.id WHERE s.id = ?",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(
        (date, exercice),
        (achat, ctx.seeded.fiscal_year_id),
        "l'inverse est datée de l'achat, dans son exercice"
    );
    assert_eq!(
        (!libre_achat, !libre_du_jour),
        (true, false),
        "(exercice de l'achat tenu, exercice du jour libre)"
    );
}

// ---------------------------------------------------------------------------
// Story 96-9 (#1879) — `openPaymentBatchId` : le lot `generated` qui porte la
// facture, rendu par la liste (la définition est `OPEN_BATCH_LINE_SQL`).
// ---------------------------------------------------------------------------

/// Une facture validée neuve ; rend `(id, numéro du fournisseur)`.
async fn s969_facture(pool: &MySqlPool, ctx: &Ctx, prix: Decimal) -> (i64, String) {
    let c = supplier_invoices::create_validated(
        pool,
        one_line(ctx, prix, dec!(0)),
        Acteur::utilisateur(ctx.seeded.admin_user_id),
    )
    .await
    .expect("facture");
    (c.invoice.id, c.invoice.supplier_invoice_number.unwrap())
}

/// Un compte bancaire de la société du contexte.
async fn s969_compte(pool: &MySqlPool, ctx: &Ctx) -> i64 {
    bank_accounts::create(
        pool,
        NewBankAccount {
            company_id: ctx.seeded.company_id,
            bank_name: "Banque Test".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap()
    .id
}

/// Un lot de test : `libere` pose `released_at` de la ligne ; `suivi` et
/// `telecharge` posent l'état du fichier (`pain001_download_tracked`,
/// `pain001_first_downloaded_at`).
#[derive(Clone, Copy, Debug)]
struct S969Lot {
    statut: &'static str,
    libere: bool,
    suivi: bool,
    telecharge: bool,
}

/// Un lot de forme `forme` qui porte `facture`. Rend le numéro du lot.
async fn s969_lot(pool: &MySqlPool, ctx: &Ctx, compte: i64, facture: i64, forme: S969Lot) -> i64 {
    let S969Lot {
        statut,
        libere,
        suivi,
        telecharge,
    } = forme;
    let lot = sqlx::query(
        "INSERT INTO payment_batches (company_id, bank_account_id, status, \
         requested_execution_date, total_amount, msg_id, payment_info_id, \
         pain001_download_tracked, pain001_first_downloaded_at) \
         VALUES (?, ?, ?, '2026-06-01', 1, CONCAT('MSG-', UUID_SHORT()), \
         CONCAT('PMT-', UUID_SHORT()), ?, IF(?, NOW(3), NULL))",
    )
    .bind(ctx.seeded.company_id)
    .bind(compte)
    .bind(statut)
    .bind(suivi)
    .bind(telecharge)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO payment_batch_items (payment_batch_id, supplier_invoice_id, position, \
         end_to_end_id, amount, released_at) \
         VALUES (?, ?, 1, CONCAT('E2E-', UUID_SHORT()), 1, IF(?, NOW(3), NULL))",
    )
    .bind(lot)
    .bind(facture)
    .bind(libere)
    .execute(pool)
    .await
    .unwrap();
    lot
}

const GENERATED: S969Lot = S969Lot {
    statut: "generated",
    libere: false,
    suivi: true,
    telecharge: false,
};

/// Le champ lu dans la liste pour la facture `id`.
async fn s969_champ(pool: &MySqlPool, ctx: &Ctx, id: i64) -> Option<i64> {
    let (items, _) = supplier_invoices::list(pool, ctx.seeded.company_id, &[], 100, 0)
        .await
        .unwrap();
    items
        .iter()
        .find(|i| i.id == id)
        .expect("la facture est listée")
        .open_payment_batch_id
}

/// AC 1 — lot `generated` non libéré : son numéro. Tue M2 (champ toujours `None`).
#[sqlx::test(migrations = "./test-schema")]
async fn s969_liste_rend_le_lot_generated(pool: MySqlPool) {
    let ctx = setup(&pool).await;
    let compte = s969_compte(&pool, &ctx).await;
    let (id, _) = s969_facture(&pool, &ctx, dec!(10)).await;
    assert_eq!(s969_champ(&pool, &ctx, id).await, None, "sans lot");
    let lot = s969_lot(&pool, &ctx, compte, id, GENERATED).await;
    assert_eq!(s969_champ(&pool, &ctx, id).await, Some(lot));
}

/// AC 1 — tout ce que `OPEN_BATCH_LINE_SQL` ne retient pas rend `None` : ligne
/// libérée d'un lot `generated`, lot `confirmed`, lot `cancelled` (ligne libérée,
/// puis ligne non libérée non téléchargée). Tue M1 (sous-requête sans le prédicat).
#[sqlx::test(migrations = "./test-schema")]
async fn s969_liste_ne_rend_pas_ce_que_le_predicat_ne_retient_pas(pool: MySqlPool) {
    use kesh_db::repositories::payment_batches::HOLDING_BATCH_LINE_SQL;
    let ctx = setup(&pool).await;
    let compte = s969_compte(&pool, &ctx).await;
    let forme = |statut, libere, telecharge| S969Lot {
        statut,
        libere,
        suivi: true,
        telecharge,
    };
    let cas = [
        forme("generated", true, false),
        forme("confirmed", false, true),
        forme("cancelled", true, false),
        forme("cancelled", false, false),
    ];
    // Lots annulés à ligne non libérée dont le fichier retient la facture : le champ
    // reste `None` (la facture est retenue, non « en cours »). Téléchargé, puis suivi: false.
    let retenus = [
        S969Lot {
            statut: "cancelled",
            libere: false,
            suivi: true,
            telecharge: true,
        },
        S969Lot {
            statut: "cancelled",
            libere: false,
            suivi: false,
            telecharge: false,
        },
    ];
    for lot in retenus {
        let (id, _) = s969_facture(&pool, &ctx, dec!(10)).await;
        s969_lot(&pool, &ctx, compte, id, lot).await;
        let retenue: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*) {HOLDING_BATCH_LINE_SQL} AND pbi.supplier_invoice_id = ?"
        )))
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(retenue, 1, "sonde : la facture est bien retenue");
        assert_eq!(
            s969_champ(&pool, &ctx, id).await,
            None,
            "annulé retenu : {lot:?}"
        );
    }
    for lot in cas {
        let (statut, libere) = (lot.statut, lot.libere);
        let (id, _) = s969_facture(&pool, &ctx, dec!(10)).await;
        s969_lot(&pool, &ctx, compte, id, lot).await;
        assert_eq!(
            s969_champ(&pool, &ctx, id).await,
            None,
            "{statut}, libérée={libere} : aucun lot « en cours »"
        );
        if statut == "cancelled" && !libere {
            // Sonde : la ligne est bien non libérée, et non retenue.
            let non_liberee: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM payment_batch_items \
                 WHERE supplier_invoice_id = ? AND released_at IS NULL",
            )
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
            let retenue: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT COUNT(*) {HOLDING_BATCH_LINE_SQL} AND pbi.supplier_invoice_id = ?"
            )))
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
            assert_eq!((non_liberee, retenue), (1, 0), "sonde du cas annulé");
        }
    }
}

/// AC 1 — deux lots, deux factures : chacune son lot ; AC 2 — page 2 et `q`.
#[sqlx::test(migrations = "./test-schema")]
async fn s969_liste_chacune_son_lot_page_2_et_recherche(pool: MySqlPool) {
    use kesh_db::repositories::supplier_invoices::SupplierInvoiceListFilter;
    let ctx = setup(&pool).await;
    let compte = s969_compte(&pool, &ctx).await;
    let (a, num_a) = s969_facture(&pool, &ctx, dec!(10)).await;
    let (b, num_b) = s969_facture(&pool, &ctx, dec!(20)).await;
    let (libre, _) = s969_facture(&pool, &ctx, dec!(30)).await;
    let lot_a = s969_lot(&pool, &ctx, compte, a, GENERATED).await;
    let telecharge = S969Lot {
        telecharge: true,
        ..GENERATED
    };
    let lot_b = s969_lot(&pool, &ctx, compte, b, telecharge).await;
    assert_ne!(lot_a, lot_b);
    let attendu = [(a, Some(lot_a)), (b, Some(lot_b)), (libre, None)];
    // Une ligne par page : les trois pages rendent le champ juste.
    for page in 0..3 {
        let (items, total) = supplier_invoices::list(&pool, ctx.seeded.company_id, &[], 1, page)
            .await
            .unwrap();
        assert_eq!((items.len(), total), (1, 3));
        let (id, champ) = (items[0].id, items[0].open_payment_batch_id);
        let (_, voulu) = attendu.iter().find(|(i, _)| *i == id).unwrap();
        assert_eq!(champ, *voulu, "page {page}, facture {id}");
    }
    // `q` : le numéro de la facture B ne rend qu'elle, avec son lot.
    let (items, total) = supplier_invoices::list_filtered(
        &pool,
        ctx.seeded.company_id,
        SupplierInvoiceListFilter {
            q: Some(num_b.as_str()),
            ..Default::default()
        },
        100,
        0,
    )
    .await
    .unwrap();
    assert_eq!(total, 1);
    assert_eq!(
        items
            .iter()
            .map(|i| (i.id, i.open_payment_batch_id))
            .collect::<Vec<_>>(),
        vec![(b, Some(lot_b))]
    );
    assert_ne!(num_a, num_b);
}
