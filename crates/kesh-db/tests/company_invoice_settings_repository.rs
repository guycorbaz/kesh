//! Tests pour le repository company_invoice_settings (Story 2.6).

use kesh_db::entities::Acteur;
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{CompanyInvoiceSettingsUpdate, Journal, Language, NewCompany, OrgType};
use kesh_db::repositories::{accounts, companies, company_invoice_settings};
use sqlx::MySqlPool;

#[sqlx::test(migrations = "./test-schema")]
async fn test_insert_with_defaults_finds_accounts_1100_3000(pool: MySqlPool) {
    // Create a company
    let company = companies::create(
        &pool,
        NewCompany {
            name: "Test Co".to_string(),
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
    .expect("Failed to create company");

    // Load the PME chart of accounts (includes 1100 and 3000)
    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("Failed to load chart");
    accounts::bulk_create_from_chart(&pool, company.id, &chart, "fr")
        .await
        .expect("Failed to create accounts from chart");

    // Call insert_with_defaults
    let settings = company_invoice_settings::insert_with_defaults(&pool, company.id)
        .await
        .expect("Failed to insert with defaults");

    // Verify the settings were created with the correct account IDs (not None)
    assert_eq!(settings.company_id, company.id);
    assert!(
        settings.default_receivable_account_id.is_some(),
        "Account 1100 should be found"
    );
    assert!(
        settings.default_revenue_account_id.is_some(),
        "Account 3000 should be found"
    );
    assert_eq!(settings.invoice_number_format, "F-{YEAR}-{SEQ:04}");
    assert_eq!(settings.default_sales_journal.as_str(), "Ventes");
}

/// P8 / C1 — calling insert_with_defaults twice on the same company must be idempotent.
/// The second call exercises the `rows_affected == 0` branch (DUPLICATE KEY) and the
/// JOIN-on-active-accounts validation introduced by P16. It must return the existing
/// settings row, not error and not corrupt state.
#[sqlx::test(migrations = "./test-schema")]
async fn test_insert_with_defaults_is_idempotent_on_existing_row(pool: MySqlPool) {
    let company = companies::create(
        &pool,
        NewCompany {
            name: "Idem Co".to_string(),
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
    .expect("Failed to create company");

    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("Failed to load chart");
    accounts::bulk_create_from_chart(&pool, company.id, &chart, "fr")
        .await
        .expect("Failed to create accounts from chart");

    // First call: inserts the row (rows_affected == 1).
    let first = company_invoice_settings::insert_with_defaults(&pool, company.id)
        .await
        .expect("first insert should succeed");

    // Second call: exercises rows_affected == 0 path. Must succeed and return same row.
    let second = company_invoice_settings::insert_with_defaults(&pool, company.id)
        .await
        .expect("second insert should be idempotent");

    assert_eq!(
        first.company_id, second.company_id,
        "Idempotent call must return the same settings row (same company_id PK)"
    );
    assert_eq!(
        first.default_receivable_account_id, second.default_receivable_account_id,
        "Account references must match across idempotent calls"
    );
    assert_eq!(
        first.default_revenue_account_id,
        second.default_revenue_account_id,
    );
}

/// P8 / P16 — if the FK accounts have been deactivated after the row was inserted,
/// the idempotent path must fail with InactiveOrInvalidAccounts (FK liveness check).
#[sqlx::test(migrations = "./test-schema")]
async fn test_insert_with_defaults_rejects_when_referenced_accounts_inactive(pool: MySqlPool) {
    let company = companies::create(
        &pool,
        NewCompany {
            name: "Stale FK Co".to_string(),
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
    .expect("Failed to create company");

    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("Failed to load chart");
    accounts::bulk_create_from_chart(&pool, company.id, &chart, "fr")
        .await
        .expect("Failed to create accounts from chart");

    company_invoice_settings::insert_with_defaults(&pool, company.id)
        .await
        .expect("seed insert should succeed");

    // Deactivate the referenced accounts (1100 and 3000) without removing them.
    sqlx::query(
        "UPDATE accounts SET active = FALSE WHERE company_id = ? AND number IN ('1100', '3000')",
    )
    .bind(company.id)
    .execute(&pool)
    .await
    .expect("Failed to deactivate accounts");

    // Re-call must reject because the JOIN on accounts.active=TRUE finds no row.
    let result = company_invoice_settings::insert_with_defaults(&pool, company.id).await;
    assert!(
        matches!(
            result,
            Err(kesh_db::errors::DbError::InactiveOrInvalidAccounts)
        ),
        "Expected InactiveOrInvalidAccounts when referenced accounts are inactive, got: {:?}",
        result
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn test_insert_with_defaults_rejects_missing_accounts(pool: MySqlPool) {
    // Create a company without any accounts
    let company = companies::create(
        &pool,
        NewCompany {
            name: "Empty Co".to_string(),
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
    .expect("Failed to create company");

    // Call insert_with_defaults with no accounts
    // E2-001 Fix: Now that P1-004+P1-007 added early NULL validation,
    // insert_with_defaults should reject with InactiveOrInvalidAccounts error
    let result = company_invoice_settings::insert_with_defaults(&pool, company.id).await;

    // Verify the error is correctly rejected
    assert!(result.is_err(), "Expected Err when accounts are missing");
    match result {
        Err(kesh_db::errors::DbError::InactiveOrInvalidAccounts) => {
            // Expected behavior: fail-fast when accounts don't exist
        }
        _ => panic!(
            "Expected InactiveOrInvalidAccounts error, got: {:?}",
            result
        ),
    }
}

async fn create_admin_user(pool: &MySqlPool, company_id: i64) -> i64 {
    let result = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES (?, ?, 'Admin', TRUE, ?)",
    )
    .bind(format!("admin_{}", company_id))
    .bind("$argon2id$v=19$m=19456,t=2,p=1$QUJDRA$YWJjZGVmZ2hpams")
    .bind(company_id)
    .execute(pool)
    .await
    .expect("create admin user for test");
    result.last_insert_id() as i64
}

/// KF-004 : payload identique à l'état persisté → pas de bump version,
/// `updated_at` inchangé, **aucune entrée audit_log `company_invoice_settings.updated`**.
#[sqlx::test(migrations = "./test-schema")]
async fn update_no_op_returns_unchanged_entity_no_audit(pool: MySqlPool) {
    let company = companies::create(
        &pool,
        NewCompany {
            name: "NoOp Co".into(),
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
    .unwrap();
    let admin_user_id = create_admin_user(&pool, company.id).await;

    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("chart");
    accounts::bulk_create_from_chart(&pool, company.id, &chart, "fr")
        .await
        .unwrap();
    let settings = company_invoice_settings::insert_with_defaults(&pool, company.id)
        .await
        .unwrap();
    let version_initial = settings.version;
    let updated_at_initial = settings.updated_at;

    let result = company_invoice_settings::update(
        &pool,
        company.id,
        version_initial,
        admin_user_id,
        CompanyInvoiceSettingsUpdate {
            default_product_price_type: Default::default(),
            price_display: Default::default(),
            invoice_number_format: settings.invoice_number_format.clone(),
            default_receivable_account_id: settings.default_receivable_account_id,
            default_revenue_account_id: settings.default_revenue_account_id,
            default_vat_payable_account_id: settings.default_vat_payable_account_id,
            default_vat_recoverable_account_id: settings.default_vat_recoverable_account_id,
            default_vat_decompte_account_id: settings.default_vat_decompte_account_id,
            default_sales_journal: settings.default_sales_journal,
            journal_entry_description_template: settings.journal_entry_description_template.clone(),
            credit_note_number_format: settings.credit_note_number_format.clone(),
            supplier_internal_number_format: settings.supplier_internal_number_format.clone(),
            default_payable_account_id: settings.default_payable_account_id,
            default_rounding_account_id: settings.default_rounding_account_id,
            round_to_5_centimes: true,
            minimum_invoice_amount: None,
            default_discount_account_id: settings.default_discount_account_id,
            default_bank_fees_account_id: settings.default_bank_fees_account_id,
            default_bad_debt_account_id: settings.default_bad_debt_account_id,
            group_settlement_max_difference: settings.group_settlement_max_difference,
            difference_rounding_threshold: settings.difference_rounding_threshold,
        },
    )
    .await
    .unwrap();

    assert_eq!(result.version, version_initial);
    assert_eq!(result.updated_at, updated_at_initial);

    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'company_invoice_settings' AND entity_id = ? AND action = 'company_invoice_settings.updated'",
    )
    .bind(company.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count.0, 0);
}

/// KF-004 régression : modifier `invoice_number_format` → bump version + audit log.
#[sqlx::test(migrations = "./test-schema")]
async fn update_partial_change_bumps_version(pool: MySqlPool) {
    let company = companies::create(
        &pool,
        NewCompany {
            name: "Partial Co".into(),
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
    .unwrap();
    let admin_user_id = create_admin_user(&pool, company.id).await;

    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("chart");
    accounts::bulk_create_from_chart(&pool, company.id, &chart, "fr")
        .await
        .unwrap();
    let settings = company_invoice_settings::insert_with_defaults(&pool, company.id)
        .await
        .unwrap();
    let version_initial = settings.version;

    let result = company_invoice_settings::update(
        &pool,
        company.id,
        version_initial,
        admin_user_id,
        CompanyInvoiceSettingsUpdate {
            default_product_price_type: Default::default(),
            price_display: Default::default(),
            invoice_number_format: "F-{YEAR}-{SEQ:05}".into(),
            default_receivable_account_id: settings.default_receivable_account_id,
            default_revenue_account_id: settings.default_revenue_account_id,
            default_vat_payable_account_id: settings.default_vat_payable_account_id,
            default_vat_recoverable_account_id: settings.default_vat_recoverable_account_id,
            default_vat_decompte_account_id: settings.default_vat_decompte_account_id,
            default_sales_journal: Journal::Ventes,
            journal_entry_description_template: settings.journal_entry_description_template.clone(),
            credit_note_number_format: settings.credit_note_number_format.clone(),
            supplier_internal_number_format: settings.supplier_internal_number_format.clone(),
            default_payable_account_id: settings.default_payable_account_id,
            default_rounding_account_id: settings.default_rounding_account_id,
            round_to_5_centimes: true,
            minimum_invoice_amount: None,
            default_discount_account_id: settings.default_discount_account_id,
            default_bank_fees_account_id: settings.default_bank_fees_account_id,
            default_bad_debt_account_id: settings.default_bad_debt_account_id,
            group_settlement_max_difference: settings.group_settlement_max_difference,
            difference_rounding_threshold: settings.difference_rounding_threshold,
        },
    )
    .await
    .unwrap();
    assert_eq!(result.version, version_initial + 1);
    assert_eq!(result.invoice_number_format, "F-{YEAR}-{SEQ:05}");

    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'company_invoice_settings' AND entity_id = ? AND action = 'company_invoice_settings.updated'",
    )
    .bind(company.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count.0, 1);
}

// ---------------------------------------------------------------------------
// Story 18-1a — comptes TVA par défaut
// ---------------------------------------------------------------------------

/// Helper : id d'un compte par numéro pour une company.
async fn account_id_by_number(pool: &MySqlPool, company_id: i64, number: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT id FROM accounts WHERE company_id = ? AND number = ?")
        .bind(company_id)
        .bind(number)
        .fetch_one(pool)
        .await
        .unwrap_or_else(|_| panic!("compte {number} introuvable pour company {company_id}"))
}

/// AC4/AC5 (a) — round-trip des 3 comptes TVA via `update()`.
#[sqlx::test(migrations = "./test-schema")]
async fn update_vat_accounts_round_trip(pool: MySqlPool) {
    let company = companies::create(
        &pool,
        NewCompany {
            name: "VAT RT Co".into(),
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
    .unwrap();
    let admin_user_id = create_admin_user(&pool, company.id).await;

    // Le plan PME contient désormais 1171 (Asset) + 2206 (Liability) + 2200 (Liability).
    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("chart");
    accounts::bulk_create_from_chart(&pool, company.id, &chart, "fr")
        .await
        .unwrap();
    let settings = company_invoice_settings::insert_with_defaults(&pool, company.id)
        .await
        .unwrap();

    // Avant configuration : les 3 champs sont NULL.
    assert_eq!(settings.default_vat_payable_account_id, None);
    assert_eq!(settings.default_vat_recoverable_account_id, None);
    assert_eq!(settings.default_vat_decompte_account_id, None);

    let vat_payable = account_id_by_number(&pool, company.id, "2200").await; // Liability
    let vat_recoverable = account_id_by_number(&pool, company.id, "1171").await; // Asset
    let vat_decompte = account_id_by_number(&pool, company.id, "2206").await; // Liability

    let result = company_invoice_settings::update(
        &pool,
        company.id,
        settings.version,
        admin_user_id,
        CompanyInvoiceSettingsUpdate {
            default_product_price_type: Default::default(),
            price_display: Default::default(),
            invoice_number_format: settings.invoice_number_format.clone(),
            default_receivable_account_id: settings.default_receivable_account_id,
            default_revenue_account_id: settings.default_revenue_account_id,
            default_vat_payable_account_id: Some(vat_payable),
            default_vat_recoverable_account_id: Some(vat_recoverable),
            default_vat_decompte_account_id: Some(vat_decompte),
            default_sales_journal: settings.default_sales_journal,
            journal_entry_description_template: settings.journal_entry_description_template.clone(),
            credit_note_number_format: settings.credit_note_number_format.clone(),
            supplier_internal_number_format: settings.supplier_internal_number_format.clone(),
            default_payable_account_id: settings.default_payable_account_id,
            default_rounding_account_id: settings.default_rounding_account_id,
            round_to_5_centimes: true,
            minimum_invoice_amount: None,
            default_discount_account_id: settings.default_discount_account_id,
            default_bank_fees_account_id: settings.default_bank_fees_account_id,
            default_bad_debt_account_id: settings.default_bad_debt_account_id,
            group_settlement_max_difference: settings.group_settlement_max_difference,
            difference_rounding_threshold: settings.difference_rounding_threshold,
        },
    )
    .await
    .unwrap();

    assert_eq!(result.version, settings.version + 1);
    assert_eq!(result.default_vat_payable_account_id, Some(vat_payable));
    assert_eq!(
        result.default_vat_recoverable_account_id,
        Some(vat_recoverable)
    );
    assert_eq!(result.default_vat_decompte_account_id, Some(vat_decompte));

    // Re-lecture indépendante : les colonnes sont bien persistées et relues
    // (COLUMNS / FromRow couvrent les 3 nouveaux champs).
    let reread = company_invoice_settings::get_or_create_default(&pool, company.id)
        .await
        .unwrap();
    assert_eq!(reread.default_vat_payable_account_id, Some(vat_payable));
    assert_eq!(
        reread.default_vat_recoverable_account_id,
        Some(vat_recoverable)
    );
    assert_eq!(reread.default_vat_decompte_account_id, Some(vat_decompte));

    // AC8 (d) — non-régression : receivable/revenue inchangés.
    assert_eq!(
        reread.default_receivable_account_id,
        settings.default_receivable_account_id
    );
    assert_eq!(
        reread.default_revenue_account_id,
        settings.default_revenue_account_id
    );
}

/// AC8 (c) — anti-IDOR / FK : un compte d'une AUTRE company ne peut pas être
/// désigné comme compte TVA (la contrainte FK `fk_cis_vat_*` rejette tout id
/// hors `accounts`). La validation d'appartenance company stricte vit dans le
/// handler route (`validate_account`) ; ce test couvre le garde-fou DB FK.
#[sqlx::test(migrations = "./test-schema")]
async fn update_vat_account_foreign_id_rejected_by_fk(pool: MySqlPool) {
    let company_a = companies::create(
        &pool,
        NewCompany {
            name: "IDOR A".into(),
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
    .unwrap();
    let admin_a = create_admin_user(&pool, company_a.id).await;
    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("chart");
    accounts::bulk_create_from_chart(&pool, company_a.id, &chart, "fr")
        .await
        .unwrap();
    let settings_a = company_invoice_settings::insert_with_defaults(&pool, company_a.id)
        .await
        .unwrap();

    // Un id qui n'existe dans aucune company → FK violation attendue.
    let nonexistent_account_id: i64 = 9_999_999;

    let result = company_invoice_settings::update(
        &pool,
        company_a.id,
        settings_a.version,
        admin_a,
        CompanyInvoiceSettingsUpdate {
            default_product_price_type: Default::default(),
            price_display: Default::default(),
            invoice_number_format: settings_a.invoice_number_format.clone(),
            default_receivable_account_id: settings_a.default_receivable_account_id,
            default_revenue_account_id: settings_a.default_revenue_account_id,
            default_vat_payable_account_id: Some(nonexistent_account_id),
            default_vat_recoverable_account_id: None,
            default_vat_decompte_account_id: None,
            default_sales_journal: settings_a.default_sales_journal,
            journal_entry_description_template: settings_a
                .journal_entry_description_template
                .clone(),
            credit_note_number_format: settings_a.credit_note_number_format.clone(),
            supplier_internal_number_format: settings_a.supplier_internal_number_format.clone(),
            default_payable_account_id: settings_a.default_payable_account_id,
            default_rounding_account_id: settings_a.default_rounding_account_id,
            round_to_5_centimes: true,
            minimum_invoice_amount: None,
            default_discount_account_id: settings_a.default_discount_account_id,
            default_bank_fees_account_id: settings_a.default_bank_fees_account_id,
            default_bad_debt_account_id: settings_a.default_bad_debt_account_id,
            group_settlement_max_difference: settings_a.group_settlement_max_difference,
            difference_rounding_threshold: settings_a.difference_rounding_threshold,
        },
    )
    .await;

    assert!(
        result.is_err(),
        "un account_id inexistant doit être rejeté par la FK fk_cis_vat_payable, got {result:?}"
    );
}

/// AC1 — les comptes 1171 (Asset, parent 10) et 2206 (Liability, parent 20)
/// sont seedés par `bulk_create_from_chart` (nouvelle install) dans les 3 plans.
#[sqlx::test(migrations = "./test-schema")]
async fn chart_seed_includes_new_vat_accounts(pool: MySqlPool) {
    for org in ["Pme", "Independant", "Association"] {
        let company = companies::create(
            &pool,
            NewCompany {
                name: format!("Seed {org}"),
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
        .unwrap();
        let chart = kesh_core::chart_of_accounts::load_chart(org).expect("chart");
        accounts::bulk_create_from_chart(&pool, company.id, &chart, "fr")
            .await
            .unwrap();

        let row_1171: (String, Option<i64>) = sqlx::query_as(
            "SELECT account_type, parent_id FROM accounts WHERE company_id = ? AND number = '1171'",
        )
        .bind(company.id)
        .fetch_one(&pool)
        .await
        .unwrap_or_else(|_| panic!("1171 absent du plan {org}"));
        assert_eq!(row_1171.0, "Asset", "1171 doit être Asset ({org})");
        let parent_10 = account_id_by_number(&pool, company.id, "10").await;
        assert_eq!(row_1171.1, Some(parent_10), "1171 parent = 10 ({org})");

        let row_2206: (String, Option<i64>) = sqlx::query_as(
            "SELECT account_type, parent_id FROM accounts WHERE company_id = ? AND number = '2206'",
        )
        .bind(company.id)
        .fetch_one(&pool)
        .await
        .unwrap_or_else(|_| panic!("2206 absent du plan {org}"));
        assert_eq!(row_2206.0, "Liability", "2206 doit être Liability ({org})");
        let parent_20 = account_id_by_number(&pool, company.id, "20").await;
        assert_eq!(row_2206.1, Some(parent_20), "2206 parent = 20 ({org})");
    }
}

/// AC2/AC3 (b) — la **migration data** (INSERT idempotent par company) crée
/// 1171/2206 pour une company existante qui ne les a pas, avec le bon parent et
/// la locale comptable, sans toucher les comptes existants, et de façon
/// idempotente au re-run.
///
/// On simule une install antérieure en insérant manuellement seulement les
/// comptes parents 10/20 (pas 1171/2206), puis on rejoue **le SQL de backfill**
/// de la migration `20260614000001_vat_accounts_config.sql`.
#[sqlx::test(migrations = "./test-schema")]
async fn migration_backfill_creates_vat_accounts_idempotently(pool: MySqlPool) {
    // Company avec locale comptable DE pour vérifier le CASE de libellé.
    let company = companies::create(
        &pool,
        NewCompany {
            name: "Legacy DE".into(),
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
            accounting_language: Language::De,
            instance_language: Language::De,
        },
    )
    .await
    .unwrap();

    // Install antérieure : seulement les comptes parents 10 et 20 (Asset/Liability).
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '10', 'Umlaufvermögen', 'Asset'), (?, '20', 'Kurzfristiges Fremdkapital', 'Liability')",
    )
    .bind(company.id)
    .bind(company.id)
    .execute(&pool)
    .await
    .unwrap();

    // SQL de backfill identique à la migration (locale via CASE accounting_language,
    // garde « company sans plan » via `EXISTS (… accounts …)`).
    let backfill_1171 = "INSERT INTO accounts (company_id, number, name, account_type, parent_id, active, version) \
        SELECT c.id, '1171', \
            CASE c.accounting_language WHEN 'DE' THEN 'Vorsteuer' WHEN 'IT' THEN 'Imposta precedente' WHEN 'EN' THEN 'Input VAT' ELSE 'Impôt préalable' END, \
            'Asset', (SELECT p.id FROM accounts p WHERE p.company_id = c.id AND p.number = '10'), TRUE, 1 \
        FROM companies c \
        WHERE EXISTS (SELECT 1 FROM accounts a2 WHERE a2.company_id = c.id) AND NOT EXISTS (SELECT 1 FROM accounts a WHERE a.company_id = c.id AND a.number = '1171')";
    let backfill_2206 = "INSERT INTO accounts (company_id, number, name, account_type, parent_id, active, version) \
        SELECT c.id, '2206', \
            CASE c.accounting_language WHEN 'DE' THEN 'MWST-Abrechnung' WHEN 'IT' THEN 'Rendiconto IVA' WHEN 'EN' THEN 'VAT settlement' ELSE 'Décompte TVA' END, \
            'Liability', (SELECT p.id FROM accounts p WHERE p.company_id = c.id AND p.number = '20'), TRUE, 1 \
        FROM companies c \
        WHERE EXISTS (SELECT 1 FROM accounts a2 WHERE a2.company_id = c.id) AND NOT EXISTS (SELECT 1 FROM accounts a WHERE a.company_id = c.id AND a.number = '2206')";

    sqlx::query(backfill_1171).execute(&pool).await.unwrap();
    sqlx::query(backfill_2206).execute(&pool).await.unwrap();

    // 1171 créé : Asset, parent 10, libellé DE.
    let r1: (String, String, Option<i64>) = sqlx::query_as(
        "SELECT account_type, name, parent_id FROM accounts WHERE company_id = ? AND number = '1171'",
    )
    .bind(company.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(r1.0, "Asset");
    assert_eq!(
        r1.1, "Vorsteuer",
        "libellé DE attendu (CASE accounting_language)"
    );
    let parent_10 = account_id_by_number(&pool, company.id, "10").await;
    assert_eq!(r1.2, Some(parent_10));

    // 2206 créé : Liability, parent 20, libellé DE.
    let r2: (String, String) = sqlx::query_as(
        "SELECT account_type, name FROM accounts WHERE company_id = ? AND number = '2206'",
    )
    .bind(company.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(r2.0, "Liability");
    assert_eq!(r2.1, "MWST-Abrechnung");

    // Idempotence : re-run du backfill ne crée pas de doublon (NOT EXISTS).
    sqlx::query(backfill_1171).execute(&pool).await.unwrap();
    sqlx::query(backfill_2206).execute(&pool).await.unwrap();

    let count_1171: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM accounts WHERE company_id = ? AND number = '1171'",
    )
    .bind(company.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let count_2206: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM accounts WHERE company_id = ? AND number = '2206'",
    )
    .bind(company.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count_1171, 1, "1171 ne doit pas être dupliqué au re-run");
    assert_eq!(count_2206, 1, "2206 ne doit pas être dupliqué au re-run");

    // AC3 — aucun compte existant (10/20) altéré.
    let parent_20 = account_id_by_number(&pool, company.id, "20").await;
    assert!(parent_10 > 0 && parent_20 > 0);
}

/// Régression Pass 3 (Opus) + Pass 4 (Sonnet) — le backfill se déclenche sur la
/// PRÉSENCE D'UN PLAN COMPTABLE, pas sur le flag `is_stub`.
///
/// - Une company SANS plan (stub bootstrap, 0 compte) est EXCLUE : sinon le garde de
///   seed onboarding `if existing == 0` verrait `existing == 2` et sauterait le seed
///   du plan COMPLET, laissant la company privée de ses comptes de base (HIGH Pass 3).
///   Elle recevra `1171`/`2206` via `bulk_create_from_chart` à l'onboarding.
/// - Une company AVEC un plan mais `is_stub` ENCORE TRUE (état mid-onboarding : le plan
///   est seedé à `set_accounting_language` AVANT que `set_coordinates` repasse is_stub
///   à FALSE) DOIT être backfillée — sinon un upgrade pendant cette fenêtre la priverait
///   définitivement des comptes TVA (MEDIUM Pass 4). Tester `is_stub = FALSE` l'aurait raté.
#[sqlx::test(migrations = "./test-schema")]
async fn migration_backfill_keys_on_chart_presence_not_stub_flag(pool: MySqlPool) {
    // Helper : crée une company avec parents 10/20, puis force is_stub à la valeur voulue.
    async fn seed_company(pool: &MySqlPool, name: &str, with_chart: bool, is_stub: bool) -> i64 {
        let c = companies::create(
            pool,
            NewCompany {
                name: name.into(),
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
        .unwrap();
        if with_chart {
            sqlx::query(
                "INSERT INTO accounts (company_id, number, name, account_type) \
                 VALUES (?, '10', 'Actif circulant', 'Asset'), (?, '20', 'Capitaux étrangers CT', 'Liability')",
            )
            .bind(c.id)
            .bind(c.id)
            .execute(pool)
            .await
            .unwrap();
        }
        if is_stub {
            sqlx::query("UPDATE companies SET is_stub = TRUE WHERE id = ?")
                .bind(c.id)
                .execute(pool)
                .await
                .unwrap();
        }
        c.id
    }

    // a) onboardée : plan présent, is_stub = FALSE → DOIT être backfillée.
    let onboarded = seed_company(&pool, "Onboardée", true, false).await;
    // b) stub bootstrap : 0 compte, is_stub = TRUE → DOIT être exclue.
    let stub = seed_company(&pool, "Stub bootstrap", false, true).await;
    // c) mid-onboarding : plan présent MAIS is_stub encore TRUE → DOIT être backfillée.
    let mid_onboarding = seed_company(&pool, "Mid-onboarding", true, true).await;

    // Backfill identique à la migration (garde `EXISTS (… accounts …)`).
    let backfill_1171 = "INSERT INTO accounts (company_id, number, name, account_type, parent_id, active, version) \
        SELECT c.id, '1171', 'Impôt préalable', 'Asset', \
            (SELECT p.id FROM accounts p WHERE p.company_id = c.id AND p.number = '10'), TRUE, 1 \
        FROM companies c \
        WHERE EXISTS (SELECT 1 FROM accounts a2 WHERE a2.company_id = c.id) AND NOT EXISTS (SELECT 1 FROM accounts a WHERE a.company_id = c.id AND a.number = '1171')";
    let backfill_2206 = "INSERT INTO accounts (company_id, number, name, account_type, parent_id, active, version) \
        SELECT c.id, '2206', 'Décompte TVA', 'Liability', \
            (SELECT p.id FROM accounts p WHERE p.company_id = c.id AND p.number = '20'), TRUE, 1 \
        FROM companies c \
        WHERE EXISTS (SELECT 1 FROM accounts a2 WHERE a2.company_id = c.id) AND NOT EXISTS (SELECT 1 FROM accounts a WHERE a.company_id = c.id AND a.number = '2206')";
    sqlx::query(backfill_1171).execute(&pool).await.unwrap();
    sqlx::query(backfill_2206).execute(&pool).await.unwrap();

    let vat_count = |company_id: i64| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM accounts WHERE company_id = ? AND number IN ('1171', '2206')",
            )
            .bind(company_id)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };

    assert_eq!(
        vat_count(onboarded).await,
        2,
        "company onboardée (plan présent) doit recevoir 1171 + 2206"
    );
    assert_eq!(
        vat_count(stub).await,
        0,
        "stub sans plan ne doit recevoir AUCUN compte TVA (seed à l'onboarding)"
    );
    assert_eq!(
        vat_count(mid_onboarding).await,
        2,
        "company mid-onboarding (plan présent, is_stub encore TRUE) doit être backfillée"
    );
}

// ─── Story 14-3b (chantier C) : résolution des comptes de facturation par rôle ───

/// Société + plan PME seedé (rôles inclus via `bulk_create_from_chart`).
async fn company_with_pme_chart(pool: &MySqlPool, name: &str) -> i64 {
    let company = companies::create(
        pool,
        NewCompany {
            name: name.to_string(),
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
    .expect("create company");
    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("load chart");
    accounts::bulk_create_from_chart(pool, company.id, &chart, "fr")
        .await
        .expect("seed chart");
    company.id
}

/// AC-C / AC-E — plan RENUMÉROTÉ : le compte de créances porte le rôle
/// `Receivable` sur un numéro ≠ 1100 → la résolution PAR RÔLE le trouve quand
/// même (contrairement à l'ancien lookup `WHERE number = '1100'`).
#[sqlx::test(migrations = "./test-schema")]
async fn insert_with_defaults_resolves_receivable_by_role_when_renumbered(pool: MySqlPool) {
    let company_id = company_with_pme_chart(&pool, "Renum Co").await;

    // Renuméroter le compte de créances (rôle Receivable) : 1100 → 1055.
    let receivable_id: i64 =
        sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? AND number = '1100'")
            .bind(company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query("UPDATE accounts SET number = '1055' WHERE id = ?")
        .bind(receivable_id)
        .execute(&pool)
        .await
        .unwrap();

    let settings = company_invoice_settings::insert_with_defaults(&pool, company_id)
        .await
        .expect("résolution par rôle malgré la renumérotation");
    assert_eq!(
        settings.default_receivable_account_id,
        Some(receivable_id),
        "le compte de créances doit être résolu par son rôle, pas par le numéro 1100"
    );
}

/// AC-C / AC-E — fail-fast : un plan sans compte ACTIF portant le rôle
/// `Receivable` fait échouer l'init de config en `InactiveOrInvalidAccounts`
/// (logique inchangée par rapport à l'ancien lookup par numéro).
#[sqlx::test(migrations = "./test-schema")]
async fn insert_with_defaults_fails_fast_when_no_receivable_role(pool: MySqlPool) {
    let company_id = company_with_pme_chart(&pool, "No Receivable Co").await;

    // Retirer le rôle Receivable (le compte 1100 reste actif mais n'est plus
    // le compte de créances) → aucun compte actif ne porte plus ce rôle.
    sqlx::query("UPDATE accounts SET role = NULL WHERE company_id = ? AND number = '1100'")
        .bind(company_id)
        .execute(&pool)
        .await
        .unwrap();

    let result = company_invoice_settings::insert_with_defaults(&pool, company_id).await;
    assert!(
        matches!(
            result,
            Err(kesh_db::errors::DbError::InactiveOrInvalidAccounts)
        ),
        "plan sans rôle Receivable actif → InactiveOrInvalidAccounts, obtenu {:?}",
        result
    );
}

/// AC-E (« fail-fast miroir des DEUX fonctions ») — variante tx-level
/// `insert_with_defaults_in_tx` (utilisée par l'onboarding Path B `onboarding.rs`).
/// Miroir de `insert_with_defaults_fails_fast_when_no_receivable_role` : sans compte
/// actif portant le rôle `Receivable`, l'init de config échoue en
/// `InactiveOrInvalidAccounts` sans écrire de ligne. Contrairement à la variante
/// pool (qui rollback elle-même), le rollback est ici à la charge de l'appelant.
///
/// ⚠️ Depuis la Story 15-7a1, la variante pool **délègue** à celle-ci : le
/// « miroir » de ces deux tests prouve la délégation, plus une parité de corps.
#[sqlx::test(migrations = "./test-schema")]
async fn insert_with_defaults_in_tx_fails_fast_when_no_receivable_role(pool: MySqlPool) {
    let company_id = company_with_pme_chart(&pool, "No Receivable Co (tx)").await;

    // Retirer le rôle Receivable (le compte 1100 reste actif mais n'est plus
    // le compte de créances) → aucun compte actif ne porte plus ce rôle.
    sqlx::query("UPDATE accounts SET role = NULL WHERE company_id = ? AND number = '1100'")
        .bind(company_id)
        .execute(&pool)
        .await
        .unwrap();

    let mut tx = pool.begin().await.unwrap();
    let result = company_invoice_settings::insert_with_defaults_in_tx(&mut tx, company_id).await;
    assert!(
        matches!(
            result,
            Err(kesh_db::errors::DbError::InactiveOrInvalidAccounts)
        ),
        "variante _in_tx : plan sans rôle Receivable actif → InactiveOrInvalidAccounts, obtenu {:?}",
        result
    );
    // Le caller possède la tx → rollback explicite (la fonction ne le fait pas).
    tx.rollback().await.unwrap();
}

/// Story 25-4-c3-a1 (#476) — le compte de différences d'arrondi traverse
/// `update` et la relecture (COLUMNS / FromRow / UPDATE), et changer **lui seul**
/// n'est pas un no-op : `version` bouge, l'audit est écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn update_rounding_account_round_trip(pool: MySqlPool) {
    let company = company_with_pme_chart(&pool, "Arrondi Co").await;
    let admin_user_id = create_admin_user(&pool, company).await;
    let settings = company_invoice_settings::insert_with_defaults(&pool, company)
        .await
        .unwrap();
    // Story 25-4-c3-a2 : le plan PME marque 6940, désigné d'office.
    assert_eq!(
        settings.default_rounding_account_id,
        Some(account_id_by_number(&pool, company, "6940").await),
        "le compte marqué du plan est désigné à la création"
    );
    // On le change pour une autre charge du plan PME.
    let rounding = account_id_by_number(&pool, company, "6900").await;

    let result = company_invoice_settings::update(
        &pool,
        company,
        settings.version,
        admin_user_id,
        CompanyInvoiceSettingsUpdate {
            default_product_price_type: Default::default(),
            price_display: Default::default(),
            invoice_number_format: settings.invoice_number_format.clone(),
            default_receivable_account_id: settings.default_receivable_account_id,
            default_revenue_account_id: settings.default_revenue_account_id,
            default_vat_payable_account_id: settings.default_vat_payable_account_id,
            default_vat_recoverable_account_id: settings.default_vat_recoverable_account_id,
            default_vat_decompte_account_id: settings.default_vat_decompte_account_id,
            default_sales_journal: settings.default_sales_journal,
            journal_entry_description_template: settings.journal_entry_description_template.clone(),
            credit_note_number_format: settings.credit_note_number_format.clone(),
            supplier_internal_number_format: settings.supplier_internal_number_format.clone(),
            default_payable_account_id: settings.default_payable_account_id,
            default_rounding_account_id: Some(rounding),
            round_to_5_centimes: true,
            minimum_invoice_amount: None,
            default_discount_account_id: settings.default_discount_account_id,
            default_bank_fees_account_id: settings.default_bank_fees_account_id,
            default_bad_debt_account_id: settings.default_bad_debt_account_id,
            group_settlement_max_difference: settings.group_settlement_max_difference,
            difference_rounding_threshold: settings.difference_rounding_threshold,
        },
    )
    .await
    .unwrap();
    assert_eq!(
        result.version,
        settings.version + 1,
        "changer le seul compte d'arrondi n'est pas un no-op"
    );
    assert_eq!(result.default_rounding_account_id, Some(rounding));

    let reread = company_invoice_settings::get_or_create_default(&pool, company)
        .await
        .unwrap();
    assert_eq!(reread.default_rounding_account_id, Some(rounding));

    let audited: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'company_invoice_settings' \
         AND JSON_EXTRACT(details_json, '$.after.defaultRoundingAccountId') = ?",
    )
    .bind(rounding)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audited, 1, "l'audit porte le compte d'arrondi");
}

/// Une société d'une forme juridique donnée, avec son plan livré semé.
async fn company_with_chart(pool: &MySqlPool, name: &str, org_type: OrgType) -> i64 {
    let company = companies::create(
        pool,
        NewCompany {
            name: name.to_string(),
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
            org_type,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .expect("create company");
    let chart = kesh_core::chart_of_accounts::load_chart(org_type.as_str()).expect("load chart");
    accounts::bulk_create_from_chart(pool, company.id, &chart, "fr")
        .await
        .expect("seed chart");
    company.id
}

/// Story 25-4-c3-a2 (#476) — pour **chaque** plan livré, la création des réglages
/// désigne d'office le compte marqué du plan (`6940`), par les deux variantes.
///
/// ⚠️ Depuis la Story 15-7a1, la variante pool **délègue** à la variante `_in_tx` :
/// ce test ne prouve plus une parité entre deux corps, seulement que la
/// délégation rend le même résultat. Ne pas le compter comme garde de parité.
#[sqlx::test(migrations = "./test-schema")]
async fn insert_with_defaults_designates_the_charts_rounding_account(pool: MySqlPool) {
    for (i, org_type) in [OrgType::Pme, OrgType::Association, OrgType::Independant]
        .into_iter()
        .enumerate()
    {
        let pool_variant = company_with_chart(&pool, &format!("Arrondi pool {i}"), org_type).await;
        let settings = company_invoice_settings::insert_with_defaults(&pool, pool_variant)
            .await
            .expect("insert_with_defaults");
        assert_eq!(
            settings.default_rounding_account_id,
            Some(account_id_by_number(&pool, pool_variant, "6940").await),
            "{org_type:?} (pool)"
        );

        let tx_variant = company_with_chart(&pool, &format!("Arrondi tx {i}"), org_type).await;
        let mut tx = pool.begin().await.unwrap();
        let (settings, _inserted) =
            company_invoice_settings::insert_with_defaults_in_tx(&mut tx, tx_variant)
                .await
                .expect("insert_with_defaults_in_tx");
        tx.commit().await.unwrap();
        assert_eq!(
            settings.default_rounding_account_id,
            Some(account_id_by_number(&pool, tx_variant, "6940").await),
            "{org_type:?} (tx)"
        );
    }
}

/// Story 25-4-c3-a2 — le compte d'arrondi est **facultatif** : renuméroté ou
/// archivé entre la création des comptes et celle des réglages, il est laissé
/// `NULL`, et la création des réglages réussit.
#[sqlx::test(migrations = "./test-schema")]
async fn insert_with_defaults_leaves_rounding_null_when_the_account_is_gone(pool: MySqlPool) {
    for (label, sql) in [
        (
            "renuméroté",
            "UPDATE accounts SET number = '6941' WHERE company_id = ? AND number = '6940'",
        ),
        (
            "archivé",
            "UPDATE accounts SET active = FALSE WHERE company_id = ? AND number = '6940'",
        ),
    ] {
        let company = company_with_chart(&pool, &format!("Arrondi {label}"), OrgType::Pme).await;
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(company)
            .execute(&pool)
            .await
            .expect(label);
        let settings = company_invoice_settings::insert_with_defaults(&pool, company)
            .await
            .unwrap_or_else(|e| panic!("{label} : la création des réglages doit réussir ({e:?})"));
        assert_eq!(settings.default_rounding_account_id, None, "{label}");
    }
}

/// Story 25-4-c3-a2 — une société qui a **déjà** ses réglages n'est pas touchée :
/// `INSERT IGNORE`, aucune mise à jour.
#[sqlx::test(migrations = "./test-schema")]
async fn insert_with_defaults_does_not_touch_existing_settings(pool: MySqlPool) {
    let company = company_with_chart(&pool, "Arrondi existant", OrgType::Pme).await;
    let first = company_invoice_settings::insert_with_defaults(&pool, company)
        .await
        .unwrap();
    // L'utilisateur a vidé le réglage depuis.
    sqlx::query(
        "UPDATE company_invoice_settings SET default_rounding_account_id = NULL WHERE company_id = ?",
    )
    .bind(company)
    .execute(&pool)
    .await
    .unwrap();
    let again = company_invoice_settings::insert_with_defaults(&pool, company)
        .await
        .unwrap();
    assert!(first.default_rounding_account_id.is_some());
    assert_eq!(
        again.default_rounding_account_id, None,
        "un second appel ne réécrit pas le réglage que l'utilisateur a vidé"
    );
}

/// Story 25-4-d1 (#384) — pour **chaque** plan livré, la création des réglages
/// désigne d'office les comptes des natures d'écart soldé que le plan marque,
/// par les deux variantes. Le plan des associations ne marque pas d'escompte :
/// son 3800 est « Autres produits », et le réglage reste vide.
///
/// ⚠️ Depuis la Story 15-7a1, la variante pool **délègue** à la variante `_in_tx` :
/// le passage « par les deux variantes » prouve la délégation, plus une parité.
#[sqlx::test(migrations = "./test-schema")]
async fn insert_with_defaults_designates_the_charts_write_off_accounts(pool: MySqlPool) {
    for (i, (org_type, discount)) in [
        (OrgType::Pme, Some("3800")),
        (OrgType::Association, None),
        (OrgType::Independant, Some("3800")),
    ]
    .into_iter()
    .enumerate()
    {
        for variant in ["pool", "tx"] {
            let company =
                company_with_chart(&pool, &format!("Solde {variant} {i}"), org_type).await;
            let settings = if variant == "pool" {
                company_invoice_settings::insert_with_defaults(&pool, company)
                    .await
                    .expect("insert_with_defaults")
            } else {
                let mut tx = pool.begin().await.unwrap();
                let (settings, _inserted) =
                    company_invoice_settings::insert_with_defaults_in_tx(&mut tx, company)
                        .await
                        .expect("insert_with_defaults_in_tx");
                tx.commit().await.unwrap();
                settings
            };
            let expected_discount = match discount {
                Some(number) => Some(account_id_by_number(&pool, company, number).await),
                None => None,
            };
            assert_eq!(
                settings.default_discount_account_id, expected_discount,
                "{org_type:?} ({variant}) : escompte"
            );
            assert_eq!(
                settings.default_bank_fees_account_id,
                Some(account_id_by_number(&pool, company, "6900").await),
                "{org_type:?} ({variant}) : frais bancaires"
            );
            assert_eq!(
                settings.default_bad_debt_account_id,
                Some(account_id_by_number(&pool, company, "3805").await),
                "{org_type:?} ({variant}) : pertes sur créances"
            );
            // Relu depuis la base : la ligne porte bien les trois comptes.
            let reread = company_invoice_settings::get_or_create_default(&pool, company)
                .await
                .unwrap();
            assert_eq!(
                reread.default_bad_debt_account_id,
                settings.default_bad_debt_account_id
            );
            assert_eq!(
                reread.default_bank_fees_account_id,
                settings.default_bank_fees_account_id
            );
            assert_eq!(
                reread.default_discount_account_id,
                settings.default_discount_account_id
            );
        }
    }
}

/// Story 25-4-d1 — les comptes des natures sont **facultatifs** : archivé entre
/// la création des comptes et celle des réglages, le compte est laissé `NULL`,
/// les autres sont désignés, et la création réussit.
#[sqlx::test(migrations = "./test-schema")]
async fn insert_with_defaults_leaves_a_write_off_account_null_when_it_is_gone(pool: MySqlPool) {
    let company = company_with_chart(&pool, "Solde archivé", OrgType::Pme).await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE company_id = ? AND number = '6900'")
        .bind(company)
        .execute(&pool)
        .await
        .unwrap();
    let settings = company_invoice_settings::insert_with_defaults(&pool, company)
        .await
        .expect("la création des réglages doit réussir");
    assert_eq!(settings.default_bank_fees_account_id, None);
    assert_eq!(
        settings.default_bad_debt_account_id,
        Some(account_id_by_number(&pool, company, "3805").await)
    );
    assert!(settings.default_discount_account_id.is_some());
    assert!(settings.default_rounding_account_id.is_some());
}

/// Story 25-4-d1 — une société qui a **déjà** ses réglages n'est pas touchée :
/// les comptes des natures qu'elle a vidés ne sont pas réécrits.
#[sqlx::test(migrations = "./test-schema")]
async fn insert_with_defaults_does_not_touch_existing_write_off_settings(pool: MySqlPool) {
    let company = company_with_chart(&pool, "Solde existant", OrgType::Pme).await;
    let first = company_invoice_settings::insert_with_defaults(&pool, company)
        .await
        .unwrap();
    assert!(first.default_discount_account_id.is_some());
    assert!(first.default_bank_fees_account_id.is_some());
    assert!(first.default_bad_debt_account_id.is_some());
    sqlx::query(
        "UPDATE company_invoice_settings SET default_discount_account_id = NULL, \
         default_bank_fees_account_id = NULL, default_bad_debt_account_id = NULL \
         WHERE company_id = ?",
    )
    .bind(company)
    .execute(&pool)
    .await
    .unwrap();
    let again = company_invoice_settings::insert_with_defaults(&pool, company)
        .await
        .unwrap();
    assert_eq!(again.default_discount_account_id, None);
    assert_eq!(again.default_bank_fees_account_id, None);
    assert_eq!(again.default_bad_debt_account_id, None);
}

/// Story 25-4-d1 (#384) — chacun des trois comptes des natures traverse `update`
/// et la relecture (COLUMNS / FromRow / UPDATE), et changer **lui seul** n'est
/// pas un no-op : `version` bouge, l'audit porte la nouvelle valeur.
#[sqlx::test(migrations = "./test-schema")]
async fn update_write_off_accounts_round_trip(pool: MySqlPool) {
    let company = company_with_pme_chart(&pool, "Solde Co").await;
    let admin_user_id = create_admin_user(&pool, company).await;
    let target = account_id_by_number(&pool, company, "4000").await;

    for (field, json_key) in [
        ("discount", "defaultDiscountAccountId"),
        ("bank_fees", "defaultBankFeesAccountId"),
        ("bad_debt", "defaultBadDebtAccountId"),
    ] {
        let settings = company_invoice_settings::get_or_create_default(&pool, company)
            .await
            .unwrap();
        let mut changes = CompanyInvoiceSettingsUpdate {
            default_product_price_type: Default::default(),
            price_display: Default::default(),
            invoice_number_format: settings.invoice_number_format.clone(),
            default_receivable_account_id: settings.default_receivable_account_id,
            default_revenue_account_id: settings.default_revenue_account_id,
            default_vat_payable_account_id: settings.default_vat_payable_account_id,
            default_vat_recoverable_account_id: settings.default_vat_recoverable_account_id,
            default_vat_decompte_account_id: settings.default_vat_decompte_account_id,
            default_sales_journal: settings.default_sales_journal,
            journal_entry_description_template: settings.journal_entry_description_template.clone(),
            credit_note_number_format: settings.credit_note_number_format.clone(),
            supplier_internal_number_format: settings.supplier_internal_number_format.clone(),
            default_payable_account_id: settings.default_payable_account_id,
            default_rounding_account_id: settings.default_rounding_account_id,
            round_to_5_centimes: settings.round_to_5_centimes,
            minimum_invoice_amount: settings.minimum_invoice_amount,
            default_discount_account_id: settings.default_discount_account_id,
            default_bank_fees_account_id: settings.default_bank_fees_account_id,
            default_bad_debt_account_id: settings.default_bad_debt_account_id,
            group_settlement_max_difference: settings.group_settlement_max_difference,
            difference_rounding_threshold: settings.difference_rounding_threshold,
        };
        match field {
            "discount" => changes.default_discount_account_id = Some(target),
            "bank_fees" => changes.default_bank_fees_account_id = Some(target),
            _ => changes.default_bad_debt_account_id = Some(target),
        }
        let result = company_invoice_settings::update(
            &pool,
            company,
            settings.version,
            admin_user_id,
            changes,
        )
        .await
        .unwrap();
        assert_eq!(
            result.version,
            settings.version + 1,
            "{field} : pas un no-op"
        );

        let reread = company_invoice_settings::get_or_create_default(&pool, company)
            .await
            .unwrap();
        let value = match field {
            "discount" => reread.default_discount_account_id,
            "bank_fees" => reread.default_bank_fees_account_id,
            _ => reread.default_bad_debt_account_id,
        };
        assert_eq!(value, Some(target), "{field} relu");

        let audited: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'company_invoice_settings' \
             AND JSON_EXTRACT(details_json, '$.after.{json_key}') = ?"
        )))
        .bind(target)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(audited >= 1, "{field} : l'audit porte le compte");
    }
}

/// Test 4 (Story 15-7a1, AC 4) — `insert_with_defaults_in_tx` rend
/// `(réglages, inséré)` : `true` au premier appel, `false` au second sur la même
/// société ; l'enveloppe pool rend les mêmes réglages ; et
/// `InactiveOrInvalidAccounts` traverse l'enveloppe **inchangée**.
#[sqlx::test(migrations = "./test-schema")]
async fn insert_with_defaults_in_tx_reports_whether_it_inserted(pool: MySqlPool) {
    let company = company_with_pme_chart(&pool, "Inséré ou non").await;

    let mut tx = pool.begin().await.unwrap();
    let (first, inserted) = company_invoice_settings::insert_with_defaults_in_tx(&mut tx, company)
        .await
        .expect("premier appel");
    assert!(inserted, "premier appel : la ligne est insérée");
    let (second, inserted_again) =
        company_invoice_settings::insert_with_defaults_in_tx(&mut tx, company)
            .await
            .expect("second appel");
    assert!(!inserted_again, "second appel : la ligne existait déjà");
    assert_eq!(second.company_id, first.company_id);
    assert_eq!(
        second.default_receivable_account_id,
        first.default_receivable_account_id
    );
    tx.commit().await.unwrap();

    let via_pool = company_invoice_settings::insert_with_defaults(&pool, company)
        .await
        .expect("enveloppe pool");
    assert_eq!(via_pool.company_id, first.company_id);
    assert_eq!(via_pool.version, first.version);
    assert_eq!(
        via_pool.default_receivable_account_id,
        first.default_receivable_account_id
    );
    assert_eq!(
        via_pool.default_revenue_account_id,
        first.default_revenue_account_id
    );

    // Société sans compte débiteurs : l'erreur traverse l'enveloppe telle quelle.
    let bare = companies::create(
        &pool,
        NewCompany {
            name: "Sans comptes".into(),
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
    let result = company_invoice_settings::insert_with_defaults(&pool, bare).await;
    assert!(
        matches!(
            result,
            Err(kesh_db::errors::DbError::InactiveOrInvalidAccounts)
        ),
        "obtenu {result:?}"
    );
}

// ─── Story 15-6c (#474) : un compte de créance ne se désigne pas lié à un compte bancaire ───

/// Le corps d'un `update` qui renvoie les réglages tels qu'ils sont, sauf le
/// compte débiteurs.
fn update_with_receivable(
    s: &kesh_db::entities::CompanyInvoiceSettings,
    receivable: Option<i64>,
) -> CompanyInvoiceSettingsUpdate {
    CompanyInvoiceSettingsUpdate {
        default_product_price_type: Default::default(),
        price_display: Default::default(),
        invoice_number_format: s.invoice_number_format.clone(),
        default_receivable_account_id: receivable,
        default_revenue_account_id: s.default_revenue_account_id,
        default_vat_payable_account_id: s.default_vat_payable_account_id,
        default_vat_recoverable_account_id: s.default_vat_recoverable_account_id,
        default_vat_decompte_account_id: s.default_vat_decompte_account_id,
        default_sales_journal: s.default_sales_journal,
        journal_entry_description_template: s.journal_entry_description_template.clone(),
        credit_note_number_format: s.credit_note_number_format.clone(),
        supplier_internal_number_format: s.supplier_internal_number_format.clone(),
        default_payable_account_id: s.default_payable_account_id,
        default_rounding_account_id: s.default_rounding_account_id,
        round_to_5_centimes: s.round_to_5_centimes,
        minimum_invoice_amount: s.minimum_invoice_amount,
        default_discount_account_id: s.default_discount_account_id,
        default_bank_fees_account_id: s.default_bank_fees_account_id,
        default_bad_debt_account_id: s.default_bad_debt_account_id,
        group_settlement_max_difference: s.group_settlement_max_difference,
        difference_rounding_threshold: s.difference_rounding_threshold,
    }
}

/// Société PME, ses réglages par défaut, un Admin, le compte `1020` (actif, non
/// désigné) et un compte bancaire **non lié**.
async fn claim_setup(
    pool: &MySqlPool,
) -> (
    i64,
    i64,
    i64,
    i64,
    kesh_db::entities::CompanyInvoiceSettings,
) {
    let company_id = company_with_pme_chart(pool, "Créance SA").await;
    let user_id = create_admin_user(pool, company_id).await;
    let settings = company_invoice_settings::insert_with_defaults(pool, company_id)
        .await
        .unwrap();
    let x = account_id_by_number(pool, company_id, "1020").await;
    assert_ne!(settings.default_receivable_account_id, Some(x));
    let bank_account_id = kesh_db::repositories::bank_accounts::create(
        pool,
        kesh_db::entities::NewBankAccount {
            company_id,
            bank_name: "Banque X".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap()
    .id;
    (company_id, user_id, x, bank_account_id, settings)
}

fn assert_linked_refusal(
    res: &Result<kesh_db::entities::CompanyInvoiceSettings, kesh_db::errors::DbError>,
    x: i64,
    bank_account_id: i64,
) {
    match res {
        Err(kesh_db::errors::DbError::ClaimAccountLinkedToBankAccount {
            account_id,
            account_number,
            claim,
            bank_account_id: b,
            bank_label,
        }) => {
            assert_eq!(*account_id, x);
            assert_eq!(account_number.as_deref(), Some("1020"));
            assert_eq!(*claim, kesh_db::errors::ClaimSide::Receivable);
            assert_eq!(*b, bank_account_id);
            assert_eq!(bank_label, "Banque X");
        }
        other => panic!(
            "attendu ClaimAccountLinkedToBankAccount, obtenu {:?}",
            other.as_ref().map(|s| s.version)
        ),
    }
}

/// Test 12 (AC2, AC5) — **sérialisation, côté réglages, conflit de ligne** :
/// une transaction tenue à la main relie le compte bancaire au compte X sans
/// valider ; `update` désignant X comme compte débiteurs attend sur la lecture
/// verrouillante de `bank_accounts`, puis, le lien validé, refuse.
///
/// ⚠️ Ce test **n'épingle pas** le `FOR UPDATE` de `before` : il passe aussi
/// avec une lecture simple (le PUT attend ici sur la ligne bancaire, pas sur
/// les réglages). C'est le test suivant (12 bis) qui l'épingle. Motif d'attente
/// couplé à la forme du verrou de `first_active_bank_account_linked_to`.
#[sqlx::test(migrations = "./test-schema")]
async fn settings_update_waits_for_a_concurrent_bank_link(pool: MySqlPool) {
    let (company_id, user_id, x, bank_account_id, settings) = claim_setup(&pool).await;

    // (1) Le lien concurrent, non validé.
    let mut concurrent = pool.begin().await.unwrap();
    sqlx::query(
        "UPDATE bank_accounts SET journal_account_id = ?, version = version + 1 WHERE id = ?",
    )
    .bind(x)
    .bind(bank_account_id)
    .execute(&mut *concurrent)
    .await
    .unwrap();

    // (2) La désignation démarre et attend.
    let p = pool.clone();
    let changes = update_with_receivable(&settings, Some(x));
    let version = settings.version;
    let tache = tokio::spawn(async move {
        company_invoice_settings::update(&p, company_id, version, user_id, changes).await
    });
    let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["FROM bank_accounts", "LOCK IN SHARE MODE"],
        || tache.is_finished(),
    )
    .await;
    if !vue {
        panic!(
            "la désignation a fini sans attendre le lien : {:?}",
            tache.await.map(|r| r.map(|s| s.version))
        );
    }

    // (3) Le lien est validé.
    concurrent.commit().await.unwrap();

    let result = tache.await.expect("tâche de la désignation");
    assert_linked_refusal(&result, x, bank_account_id);
}

/// Test 12 bis (AC2) — **sérialisation, côté réglages, sur le `FOR UPDATE` de
/// `before`** (finding F1 de la validation P3, choix C-15-6-27). Une
/// transaction tenue à la main prend le verrou **S** des réglages
/// (`claim_accounts_in_share_mode`), sans encore lier ; `update` désignant X
/// doit **attendre au `FOR UPDATE`** de `before`. L'attente vue, la transaction
/// tenue lie le compte bancaire à X — rien de ce que tient la désignation (un S
/// posé par l'`INSERT IGNORE`) ne la bloque — et valide ; la désignation lit
/// alors le lien et refuse.
///
/// C'est le seul test qui ferme la course que ce verrou ferme : sans le
/// `FOR UPDATE`, la désignation ne s'arrête pas à `before` (le motif n'est pas
/// vu) mais à son `UPDATE`, ou l'échange finit en interblocage 1213 — jamais
/// sur le refus attendu.
#[sqlx::test(migrations = "./test-schema")]
async fn settings_update_waits_at_before_for_a_bank_gesture_holding_the_settings(pool: MySqlPool) {
    let (company_id, user_id, x, bank_account_id, settings) = claim_setup(&pool).await;

    // (1) Le geste bancaire tient la ligne des réglages en S.
    let mut concurrent = pool.begin().await.unwrap();
    let claims =
        company_invoice_settings::claim_accounts_in_share_mode(&mut concurrent, company_id)
            .await
            .unwrap();
    assert_eq!(claims.receivable, settings.default_receivable_account_id);

    // (2) La désignation démarre et attend au `FOR UPDATE` de `before`.
    let p = pool.clone();
    let changes = update_with_receivable(&settings, Some(x));
    let version = settings.version;
    let tache = tokio::spawn(async move {
        company_invoice_settings::update(&p, company_id, version, user_id, changes).await
    });
    let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["FROM company_invoice_settings", "FOR UPDATE"],
        || tache.is_finished(),
    )
    .await;
    if !vue {
        panic!(
            "la désignation a fini sans attendre les réglages : {:?}",
            tache.await.map(|r| r.map(|s| s.version))
        );
    }

    // (3) Le geste bancaire lie le compte à X et valide.
    sqlx::query(
        "UPDATE bank_accounts SET journal_account_id = ?, version = version + 1 WHERE id = ?",
    )
    .bind(x)
    .bind(bank_account_id)
    .execute(&mut *concurrent)
    .await
    .unwrap();
    concurrent.commit().await.unwrap();

    let result = tache.await.expect("tâche de la désignation");
    assert_linked_refusal(&result, x, bank_account_id);
}

// ===========================================================================
// Story 31-5 (#707, AC1) — `lock_vat_role_accounts_in_tx` : la lecture des
// comptes de TVA de la démonstration. Les états (ii) à (iv) se posent par
// `UPDATE` direct : le test éprouve la LECTURE, non les routes qui y mènent.
// ===========================================================================

/// Une société au plan PME chargé ; rend son id.
async fn pme_company_with_chart(pool: &MySqlPool) -> i64 {
    let company = companies::create(
        pool,
        NewCompany {
            name: "TVA Démo Synthétique SA".to_string(),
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
    .expect("société");
    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("plan PME");
    accounts::bulk_create_from_chart(pool, company.id, &chart, "fr")
        .await
        .expect("comptes du plan");
    company.id
}

/// Le compte qui porte `role` (colonne brute `role`, relue en base).
async fn account_with_role(pool: &MySqlPool, company_id: i64, role: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT id FROM accounts WHERE company_id = ? AND role = ?")
        .bind(company_id)
        .bind(role)
        .fetch_one(pool)
        .await
        .unwrap_or_else(|e| panic!("compte du rôle {role} : {e}"))
}

async fn read_vat_role_accounts(
    pool: &MySqlPool,
    company_id: i64,
) -> company_invoice_settings::VatRoleAccounts {
    let mut tx = pool.begin().await.unwrap();
    let found = company_invoice_settings::lock_vat_role_accounts_in_tx(&mut tx, company_id)
        .await
        .expect("lecture des comptes de TVA");
    tx.rollback().await.unwrap();
    found
}

/// (i) Chemin heureux : les trois rôles retenus, chacun égal au compte qui le porte.
#[sqlx::test(migrations = "./test-schema")]
async fn vat_role_accounts_happy_path(pool: MySqlPool) {
    let company_id = pme_company_with_chart(&pool).await;
    let found = read_vat_role_accounts(&pool, company_id).await;
    assert_eq!(
        found,
        company_invoice_settings::VatRoleAccounts {
            payable: Some(account_with_role(&pool, company_id, "VatPayable").await),
            recoverable: Some(account_with_role(&pool, company_id, "VatRecoverable").await),
            settlement: Some(account_with_role(&pool, company_id, "VatSettlement").await),
        }
    );
}

/// (ii) Le compte `VatPayable` retypé en `Asset` (la règle du RÔLE le permet) :
/// la règle du RÉGLAGE l'écarte — `payable == None`, les deux autres retenus.
#[sqlx::test(migrations = "./test-schema")]
async fn vat_role_accounts_reject_payable_of_wrong_type(pool: MySqlPool) {
    let company_id = pme_company_with_chart(&pool).await;
    let payable = account_with_role(&pool, company_id, "VatPayable").await;
    sqlx::query("UPDATE accounts SET account_type = 'Asset' WHERE id = ?")
        .bind(payable)
        .execute(&pool)
        .await
        .unwrap();
    let found = read_vat_role_accounts(&pool, company_id).await;
    assert_eq!(found.payable, None, "TVA due portée par un actif : écartée");
    assert_eq!(
        found.recoverable,
        Some(account_with_role(&pool, company_id, "VatRecoverable").await)
    );
    assert_eq!(
        found.settlement,
        Some(account_with_role(&pool, company_id, "VatSettlement").await)
    );
}

/// (iii) Le compte `VatRecoverable` rendu non imputable : `recoverable == None`.
#[sqlx::test(migrations = "./test-schema")]
async fn vat_role_accounts_reject_non_postable_recoverable(pool: MySqlPool) {
    let company_id = pme_company_with_chart(&pool).await;
    let recoverable = account_with_role(&pool, company_id, "VatRecoverable").await;
    sqlx::query("UPDATE accounts SET postable = FALSE WHERE id = ?")
        .bind(recoverable)
        .execute(&pool)
        .await
        .unwrap();
    let found = read_vat_role_accounts(&pool, company_id).await;
    assert_eq!(
        found.recoverable, None,
        "impôt préalable non imputable : écarté"
    );
    assert_eq!(
        found.payable,
        Some(account_with_role(&pool, company_id, "VatPayable").await)
    );
    assert_eq!(
        found.settlement,
        Some(account_with_role(&pool, company_id, "VatSettlement").await)
    );
}

/// (iv) Le compte `VatSettlement` archivé (sa colonne `singleton_role` devient
/// `NULL`) : `settlement == None`, sans erreur.
#[sqlx::test(migrations = "./test-schema")]
async fn vat_role_accounts_skip_archived_settlement(pool: MySqlPool) {
    let company_id = pme_company_with_chart(&pool).await;
    let settlement = account_with_role(&pool, company_id, "VatSettlement").await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(settlement)
        .execute(&pool)
        .await
        .unwrap();
    let found = read_vat_role_accounts(&pool, company_id).await;
    assert_eq!(found.settlement, None, "décompte archivé : non lu");
    assert_eq!(
        found.payable,
        Some(account_with_role(&pool, company_id, "VatPayable").await)
    );
    assert_eq!(
        found.recoverable,
        Some(account_with_role(&pool, company_id, "VatRecoverable").await)
    );
}

// ===========================================================================
// Story 32-1a (#716, E1) — `designate_vat_accounts_in_tx` : « jamais
// d'écrasement » et « idempotent », sur les trois colonnes. Montage en trois
// transactions distinctes, pour qu'aucun verrou ne s'attende lui-même :
// (t1) la ligne de réglages créée et commitée ; (u) les `UPDATE` directs sur le
// pool, après ce commit ; (t2), (t3) la lecture verrouillante des rôles puis la
// désignation, chacune commitée.
// ===========================================================================

/// Les trois colonnes de TVA de la ligne de réglages, et sa `version`.
async fn vat_columns_and_version(
    pool: &MySqlPool,
    company_id: i64,
) -> (Option<i64>, Option<i64>, Option<i64>, i32) {
    sqlx::query_as(
        "SELECT default_vat_payable_account_id, default_vat_recoverable_account_id, \
         default_vat_decompte_account_id, version \
         FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .expect("ligne de réglages")
}

/// (t1) — la ligne de réglages créée par `insert_with_defaults_in_tx`, commitée.
async fn create_settings_row(pool: &MySqlPool, company_id: i64) {
    let mut tx = pool.begin().await.unwrap();
    company_invoice_settings::insert_with_defaults_in_tx(&mut tx, company_id)
        .await
        .expect("ligne de réglages");
    tx.commit().await.unwrap();
}

/// (t2)/(t3) — la séquence de `seed_demo` : lecture verrouillante des rôles de
/// TVA, puis désignation ; rend les comptes des rôles.
async fn designate_vat(
    pool: &MySqlPool,
    company_id: i64,
) -> company_invoice_settings::VatRoleAccounts {
    let mut tx = pool.begin().await.unwrap();
    let roles = company_invoice_settings::lock_vat_role_accounts_in_tx(&mut tx, company_id)
        .await
        .expect("lecture des comptes de TVA");
    company_invoice_settings::designate_vat_accounts_in_tx(&mut tx, company_id, &roles)
        .await
        .expect("désignation des comptes de TVA");
    tx.commit().await.unwrap();
    roles
}

/// L'id du compte `number` de la société, après avoir vérifié qu'il est une
/// valeur **légitime** du réglage : imputable et du type `expected`.
async fn legitimate_account(
    pool: &MySqlPool,
    company_id: i64,
    number: &str,
    expected: &str,
) -> i64 {
    let (id, account_type, postable): (i64, String, bool) = sqlx::query_as(
        "SELECT id, account_type, postable FROM accounts WHERE company_id = ? AND number = ?",
    )
    .bind(company_id)
    .bind(number)
    .fetch_one(pool)
    .await
    .unwrap_or_else(|e| panic!("compte {number} : {e}"));
    assert!(postable, "montage : le compte {number} doit être imputable");
    assert_eq!(
        account_type, expected,
        "montage : le compte {number} doit être du type {expected}"
    );
    id
}

/// Une valeur posée sur chacune des trois colonnes n'est jamais écrasée par la
/// désignation — chacune une valeur que la route accepterait, distincte du
/// compte du rôle (sans quoi l'égalité finale ne prouverait rien).
#[sqlx::test(migrations = "./test-schema")]
async fn designate_vat_never_overwrites_a_set_value(pool: MySqlPool) {
    let company_id = pme_company_with_chart(&pool).await;
    create_settings_row(&pool, company_id).await;

    // (u) — trois valeurs légitimes, posées après le commit de (t1).
    let payable = legitimate_account(&pool, company_id, "2000", "Liability").await;
    let recoverable = legitimate_account(&pool, company_id, "1170", "Asset").await;
    let decompte = legitimate_account(&pool, company_id, "2201", "Liability").await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_vat_recoverable_account_id = ?, default_vat_decompte_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(payable)
    .bind(recoverable)
    .bind(decompte)
    .bind(company_id)
    .execute(&pool)
    .await
    .unwrap();

    // Montage : les valeurs posées diffèrent des comptes que les rôles désignent.
    let roles = read_vat_role_accounts(&pool, company_id).await;
    assert!(
        roles.payable.is_some() && roles.recoverable.is_some() && roles.settlement.is_some(),
        "montage : les trois rôles de TVA doivent être lus, rendu {roles:?}"
    );
    assert_ne!(roles.payable, Some(payable), "montage : TVA due");
    assert_ne!(
        roles.recoverable,
        Some(recoverable),
        "montage : impôt préalable"
    );
    assert_ne!(roles.settlement, Some(decompte), "montage : décompte");

    // (t2)
    designate_vat(&pool, company_id).await;

    let (p, r, d, _) = vat_columns_and_version(&pool, company_id).await;
    assert_eq!(p, Some(payable), "TVA due : la valeur posée est écrasée");
    assert_eq!(
        r,
        Some(recoverable),
        "impôt préalable : la valeur posée est écrasée"
    );
    assert_eq!(d, Some(decompte), "décompte : la valeur posée est écrasée");
}

/// Sur une ligne aux trois colonnes `NULL`, la désignation pose les comptes des
/// rôles ; rejouée, elle ne change ni les colonnes ni `version`.
#[sqlx::test(migrations = "./test-schema")]
async fn designate_vat_fills_nulls_and_is_idempotent(pool: MySqlPool) {
    let company_id = pme_company_with_chart(&pool).await;
    create_settings_row(&pool, company_id).await;

    // Montage : sans quoi « remplit les NULL » passerait à vide.
    let (p0, r0, d0, _) = vat_columns_and_version(&pool, company_id).await;
    assert_eq!(
        (p0, r0, d0),
        (None, None, None),
        "montage : la ligne de réglages créée ne doit poser aucun compte de TVA"
    );

    // (t2)
    let roles = designate_vat(&pool, company_id).await;
    assert!(
        roles.payable.is_some() && roles.recoverable.is_some() && roles.settlement.is_some(),
        "montage : les trois rôles de TVA doivent être lus, rendu {roles:?}"
    );
    let apres_t2 = vat_columns_and_version(&pool, company_id).await;
    assert_eq!(
        (apres_t2.0, apres_t2.1, apres_t2.2),
        (roles.payable, roles.recoverable, roles.settlement),
        "les trois colonnes égalent les comptes des rôles"
    );

    // (t3)
    designate_vat(&pool, company_id).await;
    let apres_t3 = vat_columns_and_version(&pool, company_id).await;
    assert_eq!(
        apres_t3, apres_t2,
        "rejouée, la désignation ne change ni les colonnes ni `version`"
    );
}

/// #732 (point 3) — la désignation est bornée à SA société : sur deux sociétés au plan
/// PME, désigner les comptes de TVA de A laisse les trois colonnes de B à `NULL` et
/// sa `version` intacte ; la `version` de A ne bouge pas non plus (le doc-comment de
/// `designate_vat_accounts_in_tx` : « N'incrémente pas `version` »).
#[sqlx::test(migrations = "./test-schema")]
async fn designate_vat_is_bounded_to_its_own_company(pool: MySqlPool) {
    let a = pme_company_with_chart(&pool).await;
    let b = pme_company_with_chart(&pool).await;
    assert_ne!(a, b, "montage : deux sociétés");
    create_settings_row(&pool, a).await;
    create_settings_row(&pool, b).await;

    // Montage : sans quoi « B reste à NULL » passerait à vide.
    let b_avant = vat_columns_and_version(&pool, b).await;
    assert_eq!(
        (b_avant.0, b_avant.1, b_avant.2),
        (None, None, None),
        "montage : les trois colonnes de TVA de B sont à NULL"
    );
    let a_avant = vat_columns_and_version(&pool, a).await;
    assert_eq!(
        (a_avant.0, a_avant.1, a_avant.2),
        (None, None, None),
        "montage : les trois colonnes de TVA de A sont à NULL"
    );

    let roles = designate_vat(&pool, a).await;
    assert!(
        roles.payable.is_some() && roles.recoverable.is_some() && roles.settlement.is_some(),
        "montage : les trois rôles de TVA de A sont lus, rendu {roles:?}"
    );

    let a_apres = vat_columns_and_version(&pool, a).await;
    assert_eq!(
        (a_apres.0, a_apres.1, a_apres.2),
        (roles.payable, roles.recoverable, roles.settlement),
        "A reçoit ses trois comptes"
    );
    assert_eq!(a_apres.3, a_avant.3, "la version de A est inchangée");
    let b_apres = vat_columns_and_version(&pool, b).await;
    assert_eq!(
        (b_apres.0, b_apres.1, b_apres.2),
        (None, None, None),
        "la désignation de A ne touche pas les colonnes de B"
    );
    assert_eq!(b_apres.3, b_avant.3, "la version de B est intacte");
}

/// #732 (point 2) — la séquence des numéros que le doc-comment de
/// `lock_vat_role_accounts_in_tx` écrit pour le plan PME, ordre des verrous de la
/// transaction de `final_body` : `VatRecoverable`, `VatPayable`, `VatSettlement`
/// (`lock_vat_role_accounts_in_tx`), puis `Receivable`, `DefaultRevenue`, `Payable`
/// (`complete_default_accounts_in_tx`), puis l'arrondi, puis les natures
/// `Discount`, `BankFees`, `BadDebt` (`chart_designated_accounts`, qui les écrit EN DUR
/// dans cet ordre, sans parcourir `WriteOffNature::ALL`).
///
/// Ce test tient **le plan** : un plan PME modifié (`pme.json`) ou un rôle réattribué
/// le fait rougir, de même qu'un `WriteOffNature::ALL` réordonné (seconde assertion :
/// la phrase du commentaire de production qui dit `ALL` égal à cet ordre).
///
/// ⛔ ANGLE MORT ASSUMÉ (Q3) : il ne tient PAS l'ordre réel des verrous, c'est-à-dire
/// l'ordre des appels dans `lock_vat_role_accounts_in_tx`, `complete_default_accounts_in_tx`
/// et `chart_designated_accounts` : deux champs permutés dans cette dernière (l'escompte et
/// les frais bancaires) changent l'ordre des verrous sans rien rougir ici. MariaDB
/// n'expose pas l'ordre des verrous InnoDB de façon portable.
#[sqlx::test(migrations = "./test-schema")]
async fn pme_chart_lock_sequence_matches_the_documented_numbers(pool: MySqlPool) {
    use kesh_core::chart_of_accounts::{
        WriteOffNature, rounding_difference_number, write_off_account_number,
    };

    let company_id = pme_company_with_chart(&pool).await;
    let chart = kesh_core::chart_of_accounts::load_chart("Pme").expect("plan PME");

    let mut numbers: Vec<String> = Vec::new();
    for role in [
        "VatRecoverable",
        "VatPayable",
        "VatSettlement",
        "Receivable",
        "DefaultRevenue",
        "Payable",
    ] {
        let number: String =
            sqlx::query_scalar("SELECT number FROM accounts WHERE company_id = ? AND role = ?")
                .bind(company_id)
                .bind(role)
                .fetch_one(&pool)
                .await
                .unwrap_or_else(|e| panic!("compte du rôle {role} : {e}"));
        numbers.push(number);
    }
    numbers.push(
        rounding_difference_number(&chart)
            .expect("le plan PME marque un compte d'arrondi")
            .to_string(),
    );
    // L'ordre écrit en dur par `chart_designated_accounts`.
    for nature in [
        WriteOffNature::Discount,
        WriteOffNature::BankFees,
        WriteOffNature::BadDebt,
    ] {
        numbers.push(
            write_off_account_number(&chart, nature)
                .unwrap_or_else(|| panic!("le plan PME marque la nature {nature:?}"))
                .to_string(),
        );
    }
    assert_eq!(
        numbers,
        [
            "1171", "2200", "2206", "1100", "3000", "2000", "6940", "3800", "6900", "3805"
        ],
        "la séquence par numéro du doc-comment de `lock_vat_role_accounts_in_tx`"
    );

    // La phrase du commentaire de production (`chart_designated_accounts`) : « les
    // natures dans l'ordre de `WriteOffNature::ALL` ».
    assert_eq!(
        WriteOffNature::ALL,
        [
            WriteOffNature::Discount,
            WriteOffNature::BankFees,
            WriteOffNature::BadDebt
        ],
        "`WriteOffNature::ALL` : l'ordre que `chart_designated_accounts` écrit en dur"
    );
}

// ─── Story 36-19 (#1200, refs #987) : la finalisation complète les comptes vides ───

/// Les dix comptes désignés de `s`, dans l'ordre de
/// `company_invoice_settings::DESIGNATED_ACCOUNT_COLUMNS`.
fn designated_ids(s: &kesh_db::entities::CompanyInvoiceSettings) -> [Option<i64>; 10] {
    [
        s.default_receivable_account_id,
        s.default_revenue_account_id,
        s.default_vat_payable_account_id,
        s.default_vat_recoverable_account_id,
        s.default_vat_decompte_account_id,
        s.default_payable_account_id,
        s.default_rounding_account_id,
        s.default_discount_account_id,
        s.default_bank_fees_account_id,
        s.default_bad_debt_account_id,
    ]
}

/// Les **numéros** des dix comptes désignés : deux sociétés de même plan ont des
/// identifiants différents, pas des numéros différents.
async fn designated_numbers(
    pool: &MySqlPool,
    s: &kesh_db::entities::CompanyInvoiceSettings,
) -> Vec<Option<String>> {
    let mut numbers = Vec::new();
    for id in designated_ids(s) {
        numbers.push(match id {
            Some(id) => Some(
                sqlx::query_scalar::<_, String>("SELECT number FROM accounts WHERE id = ?")
                    .bind(id)
                    .fetch_one(pool)
                    .await
                    .unwrap(),
            ),
            None => None,
        });
    }
    numbers
}

/// La finalisation des réglages (l'enveloppe `insert_with_defaults_in_tx`, que la
/// démonstration appelle) dans sa propre transaction : commit sur succès,
/// `rollback` sur refus — comme la route.
async fn finalize_settings(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<(kesh_db::entities::CompanyInvoiceSettings, bool), kesh_db::errors::DbError> {
    let mut tx = pool.begin().await.unwrap();
    let res = company_invoice_settings::insert_with_defaults_in_tx(&mut tx, company_id).await;
    if res.is_ok() {
        tx.commit().await.unwrap();
    } else {
        tx.rollback().await.unwrap();
    }
    res
}

/// Le corps d'un `update` qui ne change que le format de numéro de facture.
fn update_with_number_format(
    s: &kesh_db::entities::CompanyInvoiceSettings,
    format: &str,
) -> CompanyInvoiceSettingsUpdate {
    let mut changes = update_with_receivable(s, s.default_receivable_account_id);
    changes.invoice_number_format = format.to_string();
    changes
}

/// Relie un compte bancaire neuf de la société au compte `account_id`.
async fn link_new_bank_account(pool: &MySqlPool, company_id: i64, account_id: i64) -> i64 {
    let bank_account_id = kesh_db::repositories::bank_accounts::create(
        pool,
        kesh_db::entities::NewBankAccount {
            company_id,
            bank_name: "Banque Y".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap()
    .id;
    sqlx::query(
        "UPDATE bank_accounts SET journal_account_id = ?, version = version + 1 WHERE id = ?",
    )
    .bind(account_id)
    .bind(bank_account_id)
    .execute(pool)
    .await
    .unwrap();
    bank_account_id
}

/// Crée un sous-compte sous `parent_number`, ce qui rend le parent non imputable
/// (`accounts::create`) sans lui retirer son rôle.
async fn create_sub_account(
    pool: &MySqlPool,
    company_id: i64,
    user_id: i64,
    parent_number: &str,
    number: &str,
    account_type: kesh_db::entities::AccountType,
) {
    let parent = account_id_by_number(pool, company_id, parent_number).await;
    accounts::create(
        pool,
        Acteur::utilisateur(user_id),
        kesh_db::entities::NewAccount {
            company_id,
            number: number.into(),
            name: format!("Sous-compte {number}"),
            account_type,
            parent_id: Some(parent),
            role: None,
            postable: true,
            // Story 37-1 : un compte en CHF, sans comptes de différence propres.
            currency: None,
            own_fx_accounts: None,
            mirror_account_id: None,
            default_vat_code_id: None,
        },
    )
    .await
    .expect("création du sous-compte");
    let postable: bool = sqlx::query_scalar("SELECT postable FROM accounts WHERE id = ?")
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap();
    assert!(
        !postable,
        "montage : le parent {parent_number} n'est plus imputable"
    );
}

/// T-D1 (AC1) — une ligne **vierge** (créée par `get_or_create_default`, le `GET`
/// des réglages) est complétée comme une ligne neuve : mêmes sept comptes que la
/// finalisation d'une société de même plan sans `GET`, TVA vide, `version` 2 ; la
/// ligne neuve garde `version` 1 (C-36-19-7, tue M10).
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_completes_a_blank_row_like_a_fresh_one(pool: MySqlPool) {
    let blank = company_with_pme_chart(&pool, "Vierge SA").await;
    let pre = company_invoice_settings::get_or_create_default(&pool, blank)
        .await
        .unwrap();
    assert_eq!(designated_ids(&pre), [None; 10], "montage : ligne vierge");
    assert_eq!(pre.version, 1, "montage : ligne vierge");

    let (completed, inserted) = finalize_settings(&pool, blank)
        .await
        .expect("une ligne vierge se complète");
    // Revue P1, B1/E5 : l'enveloppe rend « posés » pour une ligne vierge
    // complétée — c'est ce qui fait désigner la TVA à la démonstration.
    assert!(inserted, "ligne vierge complétée : comptes posés");

    let fresh = company_with_pme_chart(&pool, "Neuve SA").await;
    let (neuve, inserted_fresh) = finalize_settings(&pool, fresh).await.unwrap();
    assert!(inserted_fresh, "montage : ligne neuve");
    let attendus = designated_numbers(&pool, &neuve).await;
    assert_eq!(
        attendus,
        [
            Some("1100"),
            Some("3000"),
            None,
            None,
            None,
            Some("2000"),
            Some("6940"),
            Some("3800"),
            Some("6900"),
            Some("3805"),
        ]
        .map(|n| n.map(String::from)),
        "montage : les sept comptes d'une ligne neuve, TVA vide"
    );
    assert_eq!(designated_numbers(&pool, &completed).await, attendus);
    assert_eq!(completed.invoice_number_format, neuve.invoice_number_format);
    assert_eq!(completed.default_sales_journal, neuve.default_sales_journal);
    assert_eq!(
        completed.journal_entry_description_template,
        neuve.journal_entry_description_template
    );
    assert_eq!(completed.version, 2, "complément d'une ligne existante");
    assert_eq!(neuve.version, 1, "ligne neuve : personne ne l'a lue");

    let reread = company_invoice_settings::get_or_create_default(&pool, blank)
        .await
        .unwrap();
    assert_eq!(designated_ids(&reread), designated_ids(&completed), "relu");
    assert_eq!(reread.version, 2, "relu");
}

/// T-D2 (AC2) — une ligne **enregistrée** par un `PUT` (débiteurs = 1020) : le
/// débiteurs choisi est gardé, le produit complété, les facultatifs (arrondi
/// compris) restent vides ; aucune autre colonne ne change.
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_keeps_a_designation_and_leaves_saved_optionals_empty(pool: MySqlPool) {
    let company = company_with_pme_chart(&pool, "Enregistrée SA").await;
    let user_id = create_admin_user(&pool, company).await;
    let pre = company_invoice_settings::get_or_create_default(&pool, company)
        .await
        .unwrap();
    let chosen = account_id_by_number(&pool, company, "1020").await;
    let saved = company_invoice_settings::update(
        &pool,
        company,
        pre.version,
        user_id,
        update_with_receivable(&pre, Some(chosen)),
    )
    .await
    .unwrap();
    assert_eq!(saved.version, 2, "montage : ligne enregistrée");

    let (after, inserted) = finalize_settings(&pool, company)
        .await
        .expect("une désignation valable ne fait pas refuser");
    assert!(!inserted);
    let mut attendus = designated_ids(&saved);
    attendus[1] = Some(account_id_by_number(&pool, company, "3000").await);
    assert_eq!(
        designated_ids(&after),
        attendus,
        "débiteurs gardé, produit complété, le reste inchangé (arrondi vide)"
    );
    assert_eq!(after.default_receivable_account_id, Some(chosen));
    assert_eq!(after.default_rounding_account_id, None);
    assert_eq!(after.invoice_number_format, saved.invoice_number_format);
    assert_eq!(after.round_to_5_centimes, saved.round_to_5_centimes);
}

/// T-D2b (AC2 bis) — une ligne de `version` 2 aux **dix comptes vides** (un `PUT`
/// qui n'a changé que le format) est enregistrée, non vierge : débiteurs et
/// produit complétés, les cinq facultatifs restent vides (tue M9).
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_completes_only_the_mandatory_accounts_of_a_saved_empty_row(pool: MySqlPool) {
    let company = company_with_pme_chart(&pool, "Format SA").await;
    let user_id = create_admin_user(&pool, company).await;
    let pre = company_invoice_settings::get_or_create_default(&pool, company)
        .await
        .unwrap();
    let saved = company_invoice_settings::update(
        &pool,
        company,
        pre.version,
        user_id,
        update_with_number_format(&pre, "FA-{YEAR}-{SEQ:04}"),
    )
    .await
    .unwrap();
    assert_eq!(saved.version, 2, "montage");
    assert_eq!(
        designated_ids(&saved),
        [None; 10],
        "montage : dix comptes vides"
    );

    let (after, _) = finalize_settings(&pool, company)
        .await
        .expect("les deux obligatoires se complètent");
    let mut attendus = [None; 10];
    attendus[0] = Some(account_id_by_number(&pool, company, "1100").await);
    attendus[1] = Some(account_id_by_number(&pool, company, "3000").await);
    assert_eq!(
        designated_ids(&after),
        attendus,
        "créanciers, arrondi, escompte, frais bancaires, pertes restés vides"
    );
    assert_eq!(after.invoice_number_format, "FA-{YEAR}-{SEQ:04}");
}

/// T-D3 (AC3) — débiteurs et produit désignés et actifs, **aucun** compte ne
/// portant plus le rôle `Receivable` : la finalisation aboutit sans rien écrire.
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_does_not_need_a_role_for_a_designated_account(pool: MySqlPool) {
    let company = company_with_pme_chart(&pool, "Sans rôle SA").await;
    let (first, inserted) = finalize_settings(&pool, company).await.unwrap();
    assert!(inserted, "montage");
    sqlx::query("UPDATE accounts SET role = NULL WHERE company_id = ? AND number = '1100'")
        .bind(company)
        .execute(&pool)
        .await
        .unwrap();

    let (again, inserted_again) = finalize_settings(&pool, company)
        .await
        .expect("un débiteurs désigné et actif suffit");
    assert!(!inserted_again);
    assert_eq!(designated_ids(&again), designated_ids(&first));
    assert_eq!(again.version, first.version, "rien d'écrit");
    assert_eq!(again.updated_at, first.updated_at, "rien d'écrit");
}

/// T-D4d (AC4 bis d) — le compte de rôle **créanciers** est lié à un compte
/// bancaire : sur une ligne vierge comme sur une ligne neuve, la finalisation
/// aboutit, débiteurs et produit posés, **créanciers vide** (tue M6b).
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_leaves_payable_empty_when_its_role_account_is_bank_linked(pool: MySqlPool) {
    for blank_first in [true, false] {
        let company = company_with_pme_chart(&pool, &format!("Lié {blank_first}")).await;
        if blank_first {
            company_invoice_settings::get_or_create_default(&pool, company)
                .await
                .unwrap();
        }
        let payable_role = account_id_by_number(&pool, company, "2000").await;
        link_new_bank_account(&pool, company, payable_role).await;

        let (s, _) = finalize_settings(&pool, company)
            .await
            .unwrap_or_else(|e| panic!("vierge={blank_first} : la finalisation aboutit ({e:?})"));
        assert_eq!(
            s.default_payable_account_id, None,
            "vierge={blank_first} : créanciers lié jamais désigné"
        );
        assert_eq!(
            s.default_receivable_account_id,
            Some(account_id_by_number(&pool, company, "1100").await),
            "vierge={blank_first}"
        );
        assert_eq!(
            s.default_revenue_account_id,
            Some(account_id_by_number(&pool, company, "3000").await),
            "vierge={blank_first}"
        );
    }
}

/// T-D4g (AC4 bis g) — un sous-compte créé sous le compte de rôle **créanciers**
/// le rend non imputable : la finalisation aboutit, créanciers vide (tue M11,
/// créanciers).
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_leaves_payable_empty_when_its_role_account_is_not_postable(pool: MySqlPool) {
    let company = company_with_pme_chart(&pool, "Scindé SA").await;
    let user_id = create_admin_user(&pool, company).await;
    create_sub_account(
        &pool,
        company,
        user_id,
        "2000",
        "2001",
        kesh_db::entities::AccountType::Liability,
    )
    .await;

    let (s, inserted) = finalize_settings(&pool, company)
        .await
        .expect("un facultatif inutilisable ne fait pas refuser");
    assert!(inserted);
    assert_eq!(
        s.default_payable_account_id, None,
        "un compte non imputable n'est jamais désigné"
    );
    assert!(s.default_receivable_account_id.is_some());
}

/// La fonction neuve de la finalisation dans sa propre transaction : commit sur
/// succès, `rollback` sur refus — comme la route.
async fn complete_defaults(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<company_invoice_settings::DefaultAccountsOutcome, kesh_db::errors::DbError> {
    let mut tx = pool.begin().await.unwrap();
    let res = company_invoice_settings::complete_default_accounts_in_tx(&mut tx, company_id).await;
    if res.is_ok() {
        tx.commit().await.unwrap();
    } else {
        tx.rollback().await.unwrap();
    }
    res
}

/// `(version, dix comptes)` de la ligne des réglages, `None` si elle est absente.
async fn settings_row_state(pool: &MySqlPool, company_id: i64) -> Option<(i32, [Option<i64>; 10])> {
    sqlx::query_as::<_, kesh_db::entities::CompanyInvoiceSettings>(
        "SELECT company_id, invoice_number_format, default_receivable_account_id, \
         default_revenue_account_id, default_vat_payable_account_id, \
         default_vat_recoverable_account_id, default_vat_decompte_account_id, \
         default_sales_journal, journal_entry_description_template, \
         credit_note_number_format, supplier_internal_number_format, default_payable_account_id, \
         default_rounding_account_id, round_to_5_centimes, minimum_invoice_amount, \
         default_discount_account_id, default_bank_fees_account_id, default_bad_debt_account_id, \
         group_settlement_max_difference, difference_rounding_threshold, default_product_price_type, \
         price_display, version, created_at, updated_at \
         FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .unwrap()
    .map(|s| (s.version, designated_ids(&s)))
}

fn unavailable(
    items: &[(
        kesh_db::errors::DefaultInvoiceSetting,
        kesh_db::errors::DefaultInvoiceAccountCause,
    )],
) -> Vec<kesh_db::errors::UnavailableDefaultInvoiceAccount> {
    items
        .iter()
        .map(
            |(setting, cause)| kesh_db::errors::UnavailableDefaultInvoiceAccount {
                setting: *setting,
                cause: cause.clone(),
            },
        )
        .collect()
}

/// T-D4 (AC4 a, b, c, e) — chaque refus nomme le réglage obligatoire en défaut et
/// sa cause, débiteurs d'abord ; rien n'est écrit (ligne absente si elle était
/// neuve) ; l'enveloppe rend `InactiveOrInvalidAccounts` pour chacun.
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_refusal_names_the_setting_and_its_cause(pool: MySqlPool) {
    use kesh_db::errors::DbError;
    use kesh_db::errors::DefaultInvoiceAccountCause as Cause;
    use kesh_db::errors::DefaultInvoiceSetting::{Receivable, Revenue};

    // (a) débiteurs vide, rôle absent — ligne vierge, puis ligne neuve.
    for blank_first in [true, false] {
        let c = company_with_pme_chart(&pool, &format!("Sans rôle {blank_first}")).await;
        if blank_first {
            company_invoice_settings::get_or_create_default(&pool, c)
                .await
                .unwrap();
        }
        sqlx::query("UPDATE accounts SET role = NULL WHERE company_id = ? AND number = '1100'")
            .bind(c)
            .execute(&pool)
            .await
            .unwrap();
        let avant = settings_row_state(&pool, c).await;
        match complete_defaults(&pool, c).await {
            Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
                v,
                unavailable(&[(Receivable, Cause::NoRoleAccount)]),
                "(a) vierge={blank_first}"
            ),
            other => panic!("(a) vierge={blank_first} : obtenu {other:?}"),
        }
        assert_eq!(
            settings_row_state(&pool, c).await,
            avant,
            "(a) vierge={blank_first} : rien d'écrit"
        );
        if !blank_first {
            assert_eq!(avant, None, "(a) ligne neuve absente après rollback");
        }
        assert!(matches!(
            finalize_settings(&pool, c).await,
            Err(DbError::InactiveOrInvalidAccounts)
        ));
    }

    // (b) produit désigné archivé.
    let c = company_with_pme_chart(&pool, "Produit archivé").await;
    finalize_settings(&pool, c).await.unwrap();
    sqlx::query("UPDATE accounts SET active = FALSE WHERE company_id = ? AND number = '3000'")
        .bind(c)
        .execute(&pool)
        .await
        .unwrap();
    let avant = settings_row_state(&pool, c).await;
    match complete_defaults(&pool, c).await {
        Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
            v,
            unavailable(&[(
                Revenue,
                Cause::DesignatedArchived {
                    account_number: "3000".into()
                }
            )]),
            "(b)"
        ),
        other => panic!("(b) : obtenu {other:?}"),
    }
    assert_eq!(
        settings_row_state(&pool, c).await,
        avant,
        "(b) rien d'écrit"
    );
    assert!(matches!(
        finalize_settings(&pool, c).await,
        Err(DbError::InactiveOrInvalidAccounts)
    ));

    // (c) compte de rôle débiteurs lié à un compte bancaire, ligne vierge.
    let c = company_with_pme_chart(&pool, "Débiteurs lié").await;
    company_invoice_settings::get_or_create_default(&pool, c)
        .await
        .unwrap();
    let receivable = account_id_by_number(&pool, c, "1100").await;
    link_new_bank_account(&pool, c, receivable).await;
    let avant = settings_row_state(&pool, c).await;
    match complete_defaults(&pool, c).await {
        Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
            v,
            unavailable(&[(
                Receivable,
                Cause::RoleAccountLinkedToBankAccount {
                    account_number: "1100".into(),
                    bank_label: "Banque Y".into(),
                }
            )]),
            "(c)"
        ),
        other => panic!("(c) : obtenu {other:?}"),
    }
    assert_eq!(
        settings_row_state(&pool, c).await,
        avant,
        "(c) rien d'écrit"
    );
    assert!(matches!(
        finalize_settings(&pool, c).await,
        Err(DbError::InactiveOrInvalidAccounts)
    ));

    // (e) débiteurs et produit vides, aucun des deux rôles : deux causes, dans
    // l'ordre (tue M5b).
    let c = company_with_pme_chart(&pool, "Deux rôles").await;
    company_invoice_settings::get_or_create_default(&pool, c)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE accounts SET role = NULL WHERE company_id = ? AND number IN ('1100', '3000')",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    let avant = settings_row_state(&pool, c).await;
    match complete_defaults(&pool, c).await {
        Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
            v,
            unavailable(&[
                (Receivable, Cause::NoRoleAccount),
                (Revenue, Cause::NoRoleAccount)
            ]),
            "(e)"
        ),
        other => panic!("(e) : obtenu {other:?}"),
    }
    assert_eq!(
        settings_row_state(&pool, c).await,
        avant,
        "(e) rien d'écrit"
    );
    // Revue P1, A7 : l'enveloppe, pour (e) aussi.
    assert!(matches!(
        finalize_settings(&pool, c).await,
        Err(DbError::InactiveOrInvalidAccounts)
    ));

    // (h) deux causes **différentes** (revue P1, E6) : débiteurs désigné archivé,
    // produit vide sans rôle — les deux examinés, débiteurs d'abord.
    let c = company_with_pme_chart(&pool, "Deux causes").await;
    let user_id = create_admin_user(&pool, c).await;
    let pre = company_invoice_settings::get_or_create_default(&pool, c)
        .await
        .unwrap();
    let chosen = account_id_by_number(&pool, c, "1020").await;
    company_invoice_settings::update(
        &pool,
        c,
        pre.version,
        user_id,
        update_with_receivable(&pre, Some(chosen)),
    )
    .await
    .unwrap();
    sqlx::query("UPDATE accounts SET active = FALSE WHERE company_id = ? AND number = '1020'")
        .bind(c)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET role = NULL WHERE company_id = ? AND number = '3000'")
        .bind(c)
        .execute(&pool)
        .await
        .unwrap();
    let avant = settings_row_state(&pool, c).await;
    match complete_defaults(&pool, c).await {
        Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
            v,
            unavailable(&[
                (
                    Receivable,
                    Cause::DesignatedArchived {
                        account_number: "1020".into()
                    }
                ),
                (Revenue, Cause::NoRoleAccount)
            ]),
            "(h)"
        ),
        other => panic!("(h) : obtenu {other:?}"),
    }
    assert_eq!(
        settings_row_state(&pool, c).await,
        avant,
        "(h) rien d'écrit"
    );

    // (i) compte désigné d'une **autre** société (revue P1, B6/E3) : la cause ne
    // dit pas « archivé ».
    let c = company_with_pme_chart(&pool, "Autre société A").await;
    let other = company_with_pme_chart(&pool, "Autre société B").await;
    company_invoice_settings::get_or_create_default(&pool, c)
        .await
        .unwrap();
    let foreign = account_id_by_number(&pool, other, "1100").await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_receivable_account_id = ?, version = 2 \
         WHERE company_id = ?",
    )
    .bind(foreign)
    .bind(c)
    .execute(&pool)
    .await
    .unwrap();
    match complete_defaults(&pool, c).await {
        Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
            v,
            unavailable(&[(Receivable, Cause::DesignatedOutsideCompany)]),
            "(i)"
        ),
        other => panic!("(i) : obtenu {other:?}"),
    }
}

/// T-D4a (revue P1, E2 ; mutation M15) — le compte **déjà désigné** est relu
/// sous verrou partagé : la transaction ouvre d'abord un cliché (lecture simple
/// des comptes), le compte de produit désigné est ensuite archivé et validé sur
/// le pool, et la fonction, appelée dans la même transaction, le voit archivé.
/// Une lecture simple lirait le cliché, où il était encore actif.
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_reads_the_designated_account_under_lock(pool: MySqlPool) {
    use kesh_db::errors::DbError;
    use kesh_db::errors::DefaultInvoiceAccountCause as Cause;
    use kesh_db::errors::DefaultInvoiceSetting::Revenue;

    let c = company_with_pme_chart(&pool, "Cliché désigné SA").await;
    let (first, _) = finalize_settings(&pool, c).await.unwrap();
    let revenue = account_id_by_number(&pool, c, "3000").await;
    assert_eq!(first.default_revenue_account_id, Some(revenue), "montage");

    let mut tx = pool.begin().await.unwrap();
    let active_in_snapshot: bool = sqlx::query_scalar("SELECT active FROM accounts WHERE id = ?")
        .bind(revenue)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert!(active_in_snapshot, "montage : cliché pris, 3000 actif");

    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(revenue)
        .execute(&pool)
        .await
        .unwrap();

    let res = company_invoice_settings::complete_default_accounts_in_tx(&mut tx, c).await;
    tx.rollback().await.unwrap();
    match res {
        Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
            v,
            unavailable(&[(
                Revenue,
                Cause::DesignatedArchived {
                    account_number: "3000".into()
                }
            )])
        ),
        other => panic!("obtenu {other:?}"),
    }
}

/// T-D4f (AC4 f) — un sous-compte créé sous le compte de rôle **débiteurs**, puis
/// sous celui du **produit** : refus, cause « non imputable » (tue M11 sur les
/// deux obligatoires).
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_refuses_a_mandatory_role_account_that_is_not_postable(pool: MySqlPool) {
    use kesh_db::entities::AccountType;
    use kesh_db::errors::DbError;
    use kesh_db::errors::DefaultInvoiceAccountCause as Cause;
    use kesh_db::errors::DefaultInvoiceSetting::{Receivable, Revenue};

    for (setting, parent, child, account_type) in [
        (Receivable, "1100", "1101", AccountType::Asset),
        (Revenue, "3000", "3001", AccountType::Revenue),
    ] {
        let c = company_with_pme_chart(&pool, &format!("Scindé {parent}")).await;
        let user_id = create_admin_user(&pool, c).await;
        create_sub_account(&pool, c, user_id, parent, child, account_type).await;
        match complete_defaults(&pool, c).await {
            Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
                v,
                unavailable(&[(
                    setting,
                    Cause::RoleAccountNotPostable {
                        account_number: parent.into()
                    }
                )]),
                "{parent}"
            ),
            other => panic!("{parent} : obtenu {other:?}"),
        }
        assert_eq!(
            settings_row_state(&pool, c).await,
            None,
            "{parent} : rien d'écrit"
        );
    }
}

/// T-D4s (V3-1) — la lecture de `postable` du candidat est **verrouillante** : la
/// transaction ouvre d'abord un cliché (lecture non verrouillante des comptes),
/// un sous-compte est ensuite créé et validé sous le compte de rôle débiteurs, et
/// la fonction, appelée dans la même transaction, le voit non imputable. Une
/// lecture simple lirait le cliché, où il l'était encore (tue M14).
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_reads_the_candidates_postable_flag_under_lock(pool: MySqlPool) {
    use kesh_db::errors::DbError;
    use kesh_db::errors::DefaultInvoiceAccountCause as Cause;
    use kesh_db::errors::DefaultInvoiceSetting::Receivable;

    let c = company_with_pme_chart(&pool, "Cliché SA").await;
    let user_id = create_admin_user(&pool, c).await;
    let mut tx = pool.begin().await.unwrap();
    let postable_in_snapshot: bool = sqlx::query_scalar(
        "SELECT postable FROM accounts WHERE company_id = ? AND number = '1100'",
    )
    .bind(c)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    assert!(
        postable_in_snapshot,
        "montage : cliché pris, 1100 imputable"
    );

    create_sub_account(
        &pool,
        c,
        user_id,
        "1100",
        "1101",
        kesh_db::entities::AccountType::Asset,
    )
    .await;

    let res = company_invoice_settings::complete_default_accounts_in_tx(&mut tx, c).await;
    tx.rollback().await.unwrap();
    match res {
        Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
            v,
            unavailable(&[(
                Receivable,
                Cause::RoleAccountNotPostable {
                    account_number: "1100".into()
                }
            )])
        ),
        other => panic!("obtenu {other:?}"),
    }
}

/// T-D5 (AC5) — un appel répété sur une ligne complétée rend « inchangé » :
/// aucune écriture, `version` et `updated_at` égaux (tue M13).
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_is_idempotent_on_a_completed_row(pool: MySqlPool) {
    use company_invoice_settings::DefaultAccountsOutcome;

    let c = company_with_pme_chart(&pool, "Rejeu SA").await;
    company_invoice_settings::get_or_create_default(&pool, c)
        .await
        .unwrap();
    let first = complete_defaults(&pool, c).await.expect("complément");
    let DefaultAccountsOutcome::Completed { before, after } = &first else {
        panic!("premier appel : complément attendu, obtenu {first:?}");
    };
    assert_eq!(designated_ids(before), [None; 10]);
    assert_eq!(after.version, 2);

    let again = complete_defaults(&pool, c).await.expect("rejeu");
    let DefaultAccountsOutcome::Unchanged(s) = &again else {
        panic!("rejeu : « inchangé » attendu, obtenu {again:?}");
    };
    assert_eq!(designated_ids(s), designated_ids(after));
    assert_eq!(s.version, after.version, "aucun UPDATE");
    assert_eq!(s.updated_at, after.updated_at, "aucun UPDATE");
}

// ─── Intégration de la v0.18.0 dans l'Epic 37 : la finalisation (36-19) et les
// gardes de devise de la 37-1 (AC-4) ───

/// Pose, par SQL, la devise `currency` sur le compte `account_id`.
async fn set_account_currency(pool: &MySqlPool, account_id: i64, currency: &str) {
    sqlx::query("UPDATE accounts SET currency = ? WHERE id = ?")
        .bind(currency)
        .bind(account_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Pose, par SQL, le mode multi-devises et les trois comptes de différence de la
/// société (`None` laisse le réglage vide).
async fn set_company_fx_accounts(
    pool: &MySqlPool,
    company_id: i64,
    gain: Option<i64>,
    loss: Option<i64>,
    transit: Option<i64>,
) {
    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = TRUE, fx_gain_account_id = ?, \
         fx_loss_account_id = ?, fx_transit_account_id = ? WHERE id = ?",
    )
    .bind(gain)
    .bind(loss)
    .bind(transit)
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
}

/// Un compte de rôle obligatoire **en devise** n'est pas désigné d'office : refus,
/// cause « en devise », rien d'écrit — la finalisation ne contourne pas la garde
/// `ACCOUNT_IN_FOREIGN_CURRENCY` du `PUT` des réglages (Story 37-1, AC-4).
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_refuses_a_mandatory_role_account_in_foreign_currency(pool: MySqlPool) {
    use kesh_db::errors::DbError;
    use kesh_db::errors::DefaultInvoiceAccountCause as Cause;
    use kesh_db::errors::DefaultInvoiceSetting::{Receivable, Revenue};

    for (setting, number) in [(Receivable, "1100"), (Revenue, "3000")] {
        let c = company_with_pme_chart(&pool, &format!("Devise {number}")).await;
        let id = account_id_by_number(&pool, c, number).await;
        set_account_currency(&pool, id, "EUR").await;
        match complete_defaults(&pool, c).await {
            Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
                v,
                unavailable(&[(
                    setting,
                    Cause::RoleAccountInForeignCurrency {
                        account_number: number.into(),
                        currency: "EUR".into(),
                    }
                )]),
                "{number}"
            ),
            other => panic!("{number} : obtenu {other:?}"),
        }
        assert_eq!(
            settings_row_state(&pool, c).await,
            None,
            "{number} : rien d'écrit"
        );
    }
}

/// Le compte de produit par défaut n'est jamais un compte de gains ou de pertes de
/// change — de la société, ou propre à un compte en devise (Story 37-1, AC-4,
/// FR-37-1-12, la règle du `PUT` : `accounts::designation_refusal_in_tx`). Le
/// compte de **conversion**, lui, n'est pas écarté (revue P1 de l'intégration de la
/// v0.18.0, M1) : le `PUT` le désigne sans refus, la finalisation de même.
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_refuses_a_revenue_role_account_that_is_an_fx_account(pool: MySqlPool) {
    use kesh_db::errors::DefaultInvoiceAccountCause as Cause;
    use kesh_db::errors::DefaultInvoiceSetting::Revenue;
    use kesh_db::errors::{DbError, FxDesignation};

    for designation in [FxDesignation::Gain, FxDesignation::Loss] {
        let c = company_with_pme_chart(&pool, &format!("Différence {designation:?}")).await;
        let revenue = account_id_by_number(&pool, c, "3000").await;
        let some = Some(revenue);
        match designation {
            FxDesignation::Gain => set_company_fx_accounts(&pool, c, some, None, None).await,
            _ => set_company_fx_accounts(&pool, c, None, some, None).await,
        }
        match complete_defaults(&pool, c).await {
            Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
                v,
                unavailable(&[(
                    Revenue,
                    Cause::RoleAccountIsFxAccount {
                        account_number: "3000".into(),
                        designation,
                        holder_number: None,
                    }
                )]),
                "{designation:?}"
            ),
            other => panic!("{designation:?} : obtenu {other:?}"),
        }
        assert_eq!(settings_row_state(&pool, c).await, None, "rien d'écrit");
    }

    // Compte de gains **propre** à un compte en devise (1020 en EUR) : la cause
    // nomme le compte en devise qui le désigne (L1).
    let c = company_with_pme_chart(&pool, "Différence propre").await;
    let revenue = account_id_by_number(&pool, c, "3000").await;
    let loss = account_id_by_number(&pool, c, "6900").await;
    let holder = account_id_by_number(&pool, c, "1020").await;
    set_company_fx_accounts(&pool, c, None, None, None).await;
    sqlx::query(
        "UPDATE accounts SET currency = 'EUR', fx_gain_account_id = ?, fx_loss_account_id = ? \
         WHERE id = ?",
    )
    .bind(revenue)
    .bind(loss)
    .bind(holder)
    .execute(&pool)
    .await
    .unwrap();
    match complete_defaults(&pool, c).await {
        Err(DbError::DefaultInvoiceAccountsUnavailable(v)) => assert_eq!(
            v,
            unavailable(&[(
                Revenue,
                Cause::RoleAccountIsFxAccount {
                    account_number: "3000".into(),
                    designation: FxDesignation::Gain,
                    holder_number: Some("1020".into()),
                }
            )])
        ),
        other => panic!("propre : obtenu {other:?}"),
    }
}

/// Les réglages **autres que le produit par défaut** admettent un compte de gains
/// ou de pertes de change, et le compte de conversion — la règle du `PUT` des
/// réglages (FR-37-1-12 ; revue P1 de l'intégration de la v0.18.0, M1, qui
/// retire l'écart de la finalisation). Seul un compte **en devise** laisse un
/// réglage facultatif vide.
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_designates_fx_accounts_to_non_revenue_settings(pool: MySqlPool) {
    let c = company_with_pme_chart(&pool, "Facultatifs de change").await;
    let payable = account_with_role(&pool, c, "Payable").await;
    let rounding = account_id_by_number(&pool, c, "6940").await;
    let gains = account_id_by_number(&pool, c, "6950").await;
    let receivable = account_id_by_number(&pool, c, "1100").await;
    // Débiteurs (obligatoire, actif) : compte de conversion de la société — le cas
    // (a) de la revue ; arrondi : compte de pertes de change ; gains : 6950.
    set_company_fx_accounts(&pool, c, Some(gains), Some(rounding), Some(receivable)).await;
    let outcome = complete_defaults(&pool, c).await.expect("finalisation");
    let s = outcome.settings();
    assert_eq!(
        s.default_receivable_account_id,
        Some(receivable),
        "compte de conversion"
    );
    assert_eq!(
        s.default_revenue_account_id,
        Some(account_id_by_number(&pool, c, "3000").await)
    );
    assert_eq!(s.default_payable_account_id, Some(payable));
    assert_eq!(
        s.default_rounding_account_id,
        Some(rounding),
        "compte de pertes de change"
    );

    // Créanciers (facultatif, passif) : compte de conversion — désigné de même.
    let p = company_with_pme_chart(&pool, "Créanciers de conversion").await;
    let payable = account_with_role(&pool, p, "Payable").await;
    set_company_fx_accounts(&pool, p, None, None, Some(payable)).await;
    let outcome = complete_defaults(&pool, p)
        .await
        .expect("finalisation créanciers");
    assert_eq!(outcome.settings().default_payable_account_id, Some(payable));

    // Le cas que la revue P1 a nommé : 6900 « Charges financières », compte des
    // frais bancaires des trois plans livrés, choisi comme compte des pertes de
    // change avant la fin de l'assistant — le réglage de frais bancaires est posé,
    // comme le `PUT` l'accepterait.
    let f = company_with_pme_chart(&pool, "Frais bancaires pertes de change").await;
    let charges = account_id_by_number(&pool, f, "6900").await;
    let gains = account_id_by_number(&pool, f, "6950").await;
    set_company_fx_accounts(&pool, f, Some(gains), Some(charges), None).await;
    let outcome = complete_defaults(&pool, f)
        .await
        .expect("finalisation 6900");
    assert_eq!(
        outcome.settings().default_bank_fees_account_id,
        Some(charges)
    );
}

/// Un compte **en devise** laisse vide le réglage facultatif qu'il aurait reçu
/// (créanciers, arrondi), sans refus ; les obligatoires sont posés.
#[sqlx::test(migrations = "./test-schema")]
async fn finalize_leaves_an_optional_setting_empty_on_an_fx_candidate(pool: MySqlPool) {
    let c = company_with_pme_chart(&pool, "Facultatifs en devise").await;
    let rounding = account_id_by_number(&pool, c, "6940").await;
    set_company_fx_accounts(&pool, c, None, None, None).await;
    set_account_currency(&pool, rounding, "EUR").await;
    let outcome = complete_defaults(&pool, c).await.expect("finalisation");
    let s = outcome.settings();
    assert_eq!(
        s.default_receivable_account_id,
        Some(account_id_by_number(&pool, c, "1100").await)
    );
    assert_eq!(
        s.default_revenue_account_id,
        Some(account_id_by_number(&pool, c, "3000").await)
    );
    assert_eq!(s.default_rounding_account_id, None, "compte en devise");
    assert_eq!(
        s.default_bank_fees_account_id,
        Some(account_id_by_number(&pool, c, "6900").await)
    );

    // Témoin : sans désignation de change, les deux sont posés.
    let t = company_with_pme_chart(&pool, "Facultatifs témoin").await;
    let outcome = complete_defaults(&pool, t)
        .await
        .expect("finalisation témoin");
    assert_eq!(
        outcome.settings().default_payable_account_id,
        Some(account_with_role(&pool, t, "Payable").await)
    );
    assert_eq!(
        outcome.settings().default_rounding_account_id,
        Some(account_id_by_number(&pool, t, "6940").await)
    );

    // Créanciers en devise : vide de même.
    let d = company_with_pme_chart(&pool, "Créanciers en devise").await;
    set_account_currency(&pool, account_with_role(&pool, d, "Payable").await, "USD").await;
    let outcome = complete_defaults(&pool, d)
        .await
        .expect("finalisation devise");
    assert_eq!(outcome.settings().default_payable_account_id, None);
}

/// Story 82-1a (C-82-1a-11) — `find_by_company` lit sans créer : ligne absente →
/// `None`, et aucune ligne n'est créée ; ligne présente → ses réglages. Dans une
/// transaction comme sur le pool.
#[sqlx::test(migrations = "./test-schema")]
async fn find_by_company_lit_sans_creer(pool: MySqlPool) {
    let c = company_with_pme_chart(&pool, "Sans réglages").await;
    let lignes = |pool: MySqlPool| async move {
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM company_invoice_settings WHERE company_id = ?",
        )
        .bind(c)
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    assert_eq!(lignes(pool.clone()).await, 0);
    assert!(
        company_invoice_settings::find_by_company(&pool, c)
            .await
            .unwrap()
            .is_none()
    );
    let mut tx = pool.begin().await.unwrap();
    assert!(
        company_invoice_settings::find_by_company(&mut *tx, c)
            .await
            .unwrap()
            .is_none()
    );
    tx.rollback().await.unwrap();
    assert_eq!(lignes(pool.clone()).await, 0, "aucune ligne créée");

    let posee = company_invoice_settings::insert_with_defaults(&pool, c)
        .await
        .unwrap();
    let lue = company_invoice_settings::find_by_company(&pool, c)
        .await
        .unwrap()
        .expect("ligne présente");
    assert_eq!(lue.company_id, c);
    assert_eq!(
        lue.default_vat_payable_account_id,
        posee.default_vat_payable_account_id
    );
    assert_eq!(lue.version, posee.version);
    // Une autre société ne voit pas cette ligne.
    let autre = company_with_pme_chart(&pool, "Autre").await;
    assert!(
        company_invoice_settings::find_by_company(&pool, autre)
            .await
            .unwrap()
            .is_none()
    );
}

// ─── Story 101-9a (#2050) : le seuil du compte d'arrondi ───

/// T2 — `update` écrit le seuil (relu par `get_or_create_default`, version + 1)
/// et l'instantané d'audit le porte, avant et après.
#[sqlx::test(migrations = "./test-schema")]
async fn update_writes_the_difference_rounding_threshold(pool: MySqlPool) {
    let c = company_with_pme_chart(&pool, "Seuil Co").await;
    let admin = create_admin_user(&pool, c).await;
    let s = company_invoice_settings::insert_with_defaults(&pool, c)
        .await
        .unwrap();
    assert_eq!(
        s.difference_rounding_threshold,
        rust_decimal::Decimal::new(5, 2),
        "défaut de la colonne"
    );
    let mut changes = update_with_receivable(&s, s.default_receivable_account_id);
    changes.difference_rounding_threshold = rust_decimal::Decimal::new(25, 2);
    let after = company_invoice_settings::update(&pool, c, s.version, admin, changes)
        .await
        .unwrap();
    assert_eq!(after.version, s.version + 1);
    assert_eq!(
        after.difference_rounding_threshold,
        rust_decimal::Decimal::new(25, 2)
    );
    let relu = company_invoice_settings::get_or_create_default(&pool, c)
        .await
        .unwrap();
    assert_eq!(
        relu.difference_rounding_threshold,
        rust_decimal::Decimal::new(25, 2)
    );
    let details: serde_json::Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log \
         WHERE action = 'company_invoice_settings.updated' AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    let at = |side: &str| -> rust_decimal::Decimal {
        details[side]["differenceRoundingThreshold"]
            .as_str()
            .unwrap_or_else(|| panic!("{side} : {details}"))
            .parse()
            .unwrap()
    };
    assert_eq!(at("before"), rust_decimal::Decimal::new(5, 2));
    assert_eq!(at("after"), rust_decimal::Decimal::new(25, 2));
}

/// T2, AC7 — la `CHECK` de la colonne : 0 et 1 acceptés à l'`UPDATE` direct,
/// 1.0001 et −0.0001 refusés (test de comportement, sans `information_schema`).
#[sqlx::test(migrations = "./test-schema")]
async fn the_difference_rounding_threshold_check_bounds_the_column(pool: MySqlPool) {
    let c = company_with_pme_chart(&pool, "Seuil CHECK").await;
    company_invoice_settings::insert_with_defaults(&pool, c)
        .await
        .unwrap();
    async fn set(pool: &MySqlPool, c: i64, v: &str) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE company_invoice_settings SET difference_rounding_threshold = ? \
             WHERE company_id = ?",
        )
        .bind(v.parse::<rust_decimal::Decimal>().unwrap())
        .bind(c)
        .execute(pool)
        .await
        .map(|_| ())
    }
    for ok in ["0", "1", "0.0001", "0.9999"] {
        set(&pool, c, ok)
            .await
            .unwrap_or_else(|e| panic!("{ok} : {e}"));
    }
    for bad in ["1.0001", "-0.0001"] {
        let err = set(&pool, c, bad).await.expect_err(bad);
        assert!(
            err.to_string()
                .contains("chk_company_invoice_settings_rounding_threshold"),
            "{bad} : {err}"
        );
    }
}
