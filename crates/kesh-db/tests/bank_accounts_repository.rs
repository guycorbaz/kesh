//! Tests d'intégration pour `repositories::bank_accounts`.

use kesh_db::entities::Acteur;
use kesh_db::entities::account::AccountType;
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{Language, NewAccount, NewBankAccount, NewCompany, OrgType};
use kesh_db::errors::DbError;
use kesh_db::repositories::bank_accounts::{BankAccountListFilter, BankAccountPutFields};
use kesh_db::repositories::company_invoice_settings::ClaimAccounts;
use kesh_db::repositories::{accounts, bank_accounts, companies};
use sqlx::MySqlPool;

async fn create_test_company(pool: &MySqlPool) -> i64 {
    companies::create(
        pool,
        NewCompany {
            name: "Test SA".into(),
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
    .id
}

#[sqlx::test(migrations = "./test-schema")]
async fn create_and_find_primary(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;

    let created = bank_accounts::create(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();

    assert!(created.id > 0);
    assert_eq!(created.bank_name, "UBS");
    assert!(created.is_primary);

    let found = bank_accounts::find_primary(&pool, company_id)
        .await
        .unwrap();
    assert!(found.is_some());
    assert_eq!(
        found.unwrap().iban.as_deref(),
        Some("CH9300762011623852957")
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn find_primary_returns_none_when_empty(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let found = bank_accounts::find_primary(&pool, company_id)
        .await
        .unwrap();
    assert!(found.is_none());
}

#[sqlx::test(migrations = "./test-schema")]
async fn list_by_company(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;

    bank_accounts::create(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();

    let list = bank_accounts::list_by_company(&pool, company_id, Default::default())
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].bank_name, "UBS");
}

#[sqlx::test(migrations = "./test-schema")]
async fn upsert_primary_creates_then_updates(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;

    // First call creates
    let created = bank_accounts::upsert_primary(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(created.bank_name, "UBS");

    // Second call updates
    let updated = bank_accounts::upsert_primary(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "PostFinance".into(),
            iban: "CH1809000000306547981".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(updated.bank_name, "PostFinance");
    assert_eq!(updated.id, created.id); // Same row updated

    // Only one account in DB
    let list = bank_accounts::list_by_company(&pool, company_id, Default::default())
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
}

/// KF-004 : second appel `upsert_primary` avec payload identique → pas de bump
/// version, `updated_at` inchangé. Pas d'assertion audit_log : `bank_accounts`
/// n'écrit pas d'audit log v0.1.
#[sqlx::test(migrations = "./test-schema")]
async fn upsert_primary_no_op_returns_unchanged_entity(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;

    let created = bank_accounts::upsert_primary(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    let version_initial = created.version;
    let updated_at_initial = created.updated_at;

    let result = bank_accounts::upsert_primary(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();

    assert_eq!(
        result.version, version_initial,
        "version doit être inchangée"
    );
    assert_eq!(
        result.updated_at, updated_at_initial,
        "updated_at doit être inchangé"
    );
    assert_eq!(result.id, created.id);
}

/// KF-004 régression : second appel avec `iban` modifié → bump version.
#[sqlx::test(migrations = "./test-schema")]
async fn upsert_primary_partial_change_bumps_version(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;

    let created = bank_accounts::upsert_primary(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    let version_initial = created.version;

    let updated = bank_accounts::upsert_primary(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH1809000000306547981".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(updated.version, version_initial + 1);
    assert_eq!(updated.iban.as_deref(), Some("CH1809000000306547981"));
}

#[sqlx::test(migrations = "./test-schema")]
async fn fk_constraint_rejects_missing_company(pool: MySqlPool) {
    let result = bank_accounts::create(
        &pool,
        NewBankAccount {
            company_id: 999_999,
            bank_name: "Test".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await;
    assert!(result.is_err());
}

// ============================================================
// Story 8-5a-zero — `set_journal_account_id_for_company` tests
// ============================================================

/// Helper : crée un user pour pouvoir appeler `accounts::create` (qui logge
/// audit_log avec un user_id réel).
async fn create_test_user(pool: &MySqlPool, company_id: i64, username: &str) -> i64 {
    use kesh_db::entities::{NewUser, Role};
    use kesh_db::repositories::users;

    users::create(
        pool,
        NewUser {
            username: username.into(),
            password_hash: "$argon2id$v=19$m=65536,t=3,p=4$abcdefgh$ijklmnop".into(),
            role: Role::Admin,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id
}

/// Helper : crée un compte du plan comptable (Asset par défaut).
async fn create_account(
    pool: &MySqlPool,
    company_id: i64,
    user_id: i64,
    number: &str,
    name: &str,
    account_type: AccountType,
) -> i64 {
    accounts::create(
        pool,
        Acteur::utilisateur(user_id),
        NewAccount {
            company_id,
            number: number.into(),
            name: name.into(),
            account_type,
            parent_id: None,
            role: None,
            postable: true,
            currency: None,
            own_fx_accounts: None,
            mirror_account_id: None,
            default_vat_code_id: None,
        },
    )
    .await
    .unwrap()
    .id
}

/// Helper : crée un bank_account primary CHF.
async fn create_bank_account(pool: &MySqlPool, company_id: i64) -> i64 {
    bank_accounts::create(
        pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap()
    .id
}

/// AC #76 — happy path : `set_journal_account_id_for_company` met à jour la
/// colonne et bumpe la version.
#[sqlx::test(migrations = "./test-schema")]
async fn set_journal_account_id_updates_column_and_bumps_version(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let account_id = create_account(
        &pool,
        company_id,
        user_id,
        "1020",
        "Caisse banque",
        AccountType::Asset,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;

    let pre = bank_accounts::find_by_id_for_company(&pool, company_id, bank_account_id)
        .await
        .unwrap()
        .expect("bank_account exists");
    assert_eq!(pre.journal_account_id, None);
    let pre_version = pre.version;

    let mut tx = pool.begin().await.unwrap();
    let (updated, before) = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(account_id),
        pre_version,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    assert_eq!(updated.journal_account_id, Some(account_id));
    assert_eq!(updated.version, pre_version + 1);
    assert_eq!(
        before.journal_account_id, None,
        "before snapshot pre-update"
    );
    assert_eq!(before.version, pre_version, "before version pre-bump");

    // Régression DB : la row est bien mise à jour après commit.
    let post = bank_accounts::find_by_id_for_company(&pool, company_id, bank_account_id)
        .await
        .unwrap()
        .expect("bank_account exists");
    assert_eq!(post.journal_account_id, Some(account_id));
    assert_eq!(post.version, pre_version + 1);
}

/// AC #77 — optimistic lock : version mismatch retourne
/// `OptimisticLockConflict`.
#[sqlx::test(migrations = "./test-schema")]
async fn set_journal_account_id_returns_optimistic_lock_conflict_on_version_mismatch(
    pool: MySqlPool,
) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let account_id = create_account(
        &pool,
        company_id,
        user_id,
        "1020",
        "Caisse banque",
        AccountType::Asset,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;

    let pre = bank_accounts::find_by_id_for_company(&pool, company_id, bank_account_id)
        .await
        .unwrap()
        .unwrap();

    let mut tx = pool.begin().await.unwrap();
    let result = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(account_id),
        pre.version + 99, // version mismatch volontaire
        &ClaimAccounts::default(),
    )
    .await;
    let _ = tx.rollback().await;

    assert!(matches!(result, Err(DbError::OptimisticLockConflict)));
}

/// Multi-tenant safety : un caller `company_B` ne peut PAS modifier un
/// bank_account de `company_A` — retourne `NotFound`.
#[sqlx::test(migrations = "./test-schema")]
async fn set_journal_account_id_does_not_leak_cross_tenant(pool: MySqlPool) {
    let company_a = create_test_company(&pool).await;
    let company_b = companies::create(
        &pool,
        NewCompany {
            name: "Other SA".into(),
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

    let user_a = create_test_user(&pool, company_a, "admin_a").await;
    let account_a = create_account(
        &pool,
        company_a,
        user_a,
        "1020",
        "Caisse banque",
        AccountType::Asset,
    )
    .await;
    let bank_a = create_bank_account(&pool, company_a).await;

    let pre = bank_accounts::find_by_id_for_company(&pool, company_a, bank_a)
        .await
        .unwrap()
        .unwrap();

    // Caller = company_b, target = bank_account de company_a → 404 NotFound.
    let mut tx = pool.begin().await.unwrap();
    let result = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_b,
        bank_a,
        Some(account_a),
        pre.version,
        &ClaimAccounts::default(),
    )
    .await;
    let _ = tx.rollback().await;

    assert!(matches!(result, Err(DbError::NotFound)));
}

/// Délier (set None) un bank_account précédemment lié.
#[sqlx::test(migrations = "./test-schema")]
async fn set_journal_account_id_to_null_unlinks_successfully(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let account_id = create_account(
        &pool,
        company_id,
        user_id,
        "1020",
        "Caisse banque",
        AccountType::Asset,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;

    let pre = bank_accounts::find_by_id_for_company(&pool, company_id, bank_account_id)
        .await
        .unwrap()
        .unwrap();

    // Step 1 : link.
    let mut tx = pool.begin().await.unwrap();
    let (linked, _before) = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(account_id),
        pre.version,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(linked.journal_account_id, Some(account_id));

    // Step 2 : unlink (set None).
    let mut tx = pool.begin().await.unwrap();
    let (unlinked, _before) = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        None,
        linked.version,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    assert_eq!(unlinked.journal_account_id, None);
    assert_eq!(unlinked.version, linked.version + 1);
}

/// Régression entité : `find_by_id_for_company` retourne `journal_account_id`
/// quand il est posé. Vérifie que l'extension SELECT SQL fonctionne.
#[sqlx::test(migrations = "./test-schema")]
async fn find_by_id_for_company_returns_journal_account_id_when_set(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let account_id = create_account(
        &pool,
        company_id,
        user_id,
        "1030",
        "Banque",
        AccountType::Asset,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;

    let pre = bank_accounts::find_by_id_for_company(&pool, company_id, bank_account_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(pre.journal_account_id, None);

    let mut tx = pool.begin().await.unwrap();
    let _ = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(account_id),
        pre.version,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    let post = bank_accounts::find_by_id_for_company(&pool, company_id, bank_account_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(post.journal_account_id, Some(account_id));
}

/// KF-004 court-circuit no-op : si le `journal_account_id` ne change pas,
/// la fonction retourne l'entité inchangée sans bumper version.
#[sqlx::test(migrations = "./test-schema")]
async fn set_journal_account_id_no_op_short_circuits_without_bump(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let account_id = create_account(
        &pool,
        company_id,
        user_id,
        "1020",
        "Caisse banque",
        AccountType::Asset,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;

    // Setup : link une première fois.
    let pre = bank_accounts::find_by_id_for_company(&pool, company_id, bank_account_id)
        .await
        .unwrap()
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let (linked, _before) = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(account_id),
        pre.version,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let version_after_link = linked.version;

    // Re-call avec la même valeur → no-op short-circuit.
    let mut tx = pool.begin().await.unwrap();
    let (unchanged, before) = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(account_id),
        version_after_link,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    assert_eq!(
        unchanged.version, version_after_link,
        "version doit rester inchangée"
    );
    assert_eq!(unchanged.journal_account_id, Some(account_id));
    // No-op : `before` et `updated` doivent référencer le même état.
    assert_eq!(
        before.version, unchanged.version,
        "no-op : before == updated"
    );
    assert_eq!(before.journal_account_id, unchanged.journal_account_id);
}

/// AC #75 — Pass 1 code review Sonnet 4.6 (P-M1) : la migration
/// `20260507200001_bank_account_journal_link.sql` crée la colonne
/// `journal_account_id BIGINT NULL` (sans FK DB-level). La nullabilité
/// se vérifie par INSERT direct avec valeur NULL ; l'absence de FK se
/// vérifie par INSERT direct avec un id pointant vers une row inexistante
/// du plan comptable (la défense est applicative, scopée multi-tenant
/// dans le handler — KF-002).
#[sqlx::test(migrations = "./test-schema")]
async fn migration_creates_journal_account_id_column_nullable(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;

    // (a) Introspection : la colonne existe et est nullable.
    let is_nullable: String = sqlx::query_scalar(
        "SELECT IS_NULLABLE FROM INFORMATION_SCHEMA.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'bank_accounts' \
         AND COLUMN_NAME = 'journal_account_id'",
    )
    .fetch_one(&pool)
    .await
    .expect("colonne journal_account_id doit exister après migration");
    assert_eq!(
        is_nullable, "YES",
        "journal_account_id doit être nullable (IS_NULLABLE = 'YES')"
    );

    // (b) NULL accepté : INSERT avec journal_account_id explicitement NULL.
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, qr_iban, is_primary, journal_account_id) \
         VALUES (?, ?, ?, NULL, FALSE, NULL)",
    )
    .bind(company_id)
    .bind("BankNullExplicit")
    .bind("CH4431999123000889012")
    .execute(&pool)
    .await
    .expect("INSERT bank_account avec journal_account_id NULL doit réussir");

    let null_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bank_accounts WHERE company_id = ? AND journal_account_id IS NULL",
    )
    .bind(company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        null_count >= 1,
        "au moins un bank_account avec journal_account_id=NULL doit exister"
    );

    // (c) Pas de FK DB-level : INSERT avec un id pointant vers une row
    // inexistante de la table `accounts` doit réussir au niveau DB. La
    // défense d'intégrité est applicative (handler `accounts::find_by_id_in_company`).
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, qr_iban, is_primary, journal_account_id) \
         VALUES (?, ?, ?, NULL, FALSE, ?)",
    )
    .bind(company_id)
    .bind("BankUnknownAccount")
    .bind("CH1809000000306547981")
    .bind(999_999_999_i64) // id volontairement inexistant
    .execute(&pool)
    .await
    .expect(
        "INSERT bank_account avec journal_account_id pointant vers une row inexistante doit \
         réussir (pas de FK DB, défense applicative — pattern Kesh multi-tenant)",
    );
}

/// P-H2 (Pass 1 code review Sonnet 4.6) : un client avec `expected_version`
/// stale sur un no-op (target == existing.journal_account_id) DOIT
/// recevoir `OptimisticLockConflict`, pas un 200 OK silencieux. La
/// version est validée AVANT le court-circuit no-op.
#[sqlx::test(migrations = "./test-schema")]
async fn set_journal_account_id_no_op_with_stale_version_returns_conflict(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let account_id = create_account(
        &pool,
        company_id,
        user_id,
        "1020",
        "Caisse banque",
        AccountType::Asset,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;

    // Setup : link une fois pour avoir une row avec journal_account_id posé
    // et une version > 1.
    let pre = bank_accounts::find_by_id_for_company(&pool, company_id, bank_account_id)
        .await
        .unwrap()
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let (linked, _) = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(account_id),
        pre.version,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(linked.version, pre.version + 1);

    // No-op (target == existing) MAIS avec une `expected_version` stale
    // (= pre.version, pas linked.version).
    let mut tx = pool.begin().await.unwrap();
    let result = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(account_id),
        pre.version, // version stale
        &ClaimAccounts::default(),
    )
    .await;
    let _ = tx.rollback().await;

    assert!(
        matches!(result, Err(DbError::OptimisticLockConflict)),
        "no-op avec version stale doit retourner OptimisticLockConflict, got: {result:?}"
    );
}

// ===========================================================================
// Story v014-1 — Tests contrat archived invariants (F5 Pass 1 code review,
// MANDATORY FINDING-6 Pass 3 Opus)
// ===========================================================================

/// Helper : insère un bank_account avec `archived=true` directement en DB
/// (bypasse `archive_for_company` qui exige tx). Utilisé par les tests
/// contrat pour préparer l'état "compte déjà archivé".
async fn create_archived_bank_account(pool: &MySqlPool, company_id: i64, iban: &str) -> i64 {
    let ba = bank_accounts::create(
        pool,
        NewBankAccount {
            company_id,
            bank_name: "Archived Bank".into(),
            iban: iban.into(),
            qr_iban: None,
            is_primary: false,
        },
    )
    .await
    .unwrap();
    sqlx::query("UPDATE bank_accounts SET archived = TRUE WHERE id = ?")
        .bind(ba.id)
        .execute(pool)
        .await
        .unwrap();
    ba.id
}

#[sqlx::test(migrations = "./test-schema")]
async fn archived_invariants_find_primary_excludes_archived(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;

    // Crée un primary actif.
    let primary = bank_accounts::create(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "Active Primary".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();

    // find_primary retourne le compte actif.
    let found = bank_accounts::find_primary(&pool, company_id)
        .await
        .unwrap();
    assert!(found.is_some());
    assert_eq!(found.unwrap().id, primary.id);

    // Archive le primary (UPDATE direct car archive_for_company exige tx).
    sqlx::query("UPDATE bank_accounts SET archived = TRUE WHERE id = ?")
        .bind(primary.id)
        .execute(&pool)
        .await
        .unwrap();

    // find_primary retourne désormais None (filtre archived=FALSE — F1 Pass 3 Opus
    // → garantit que invoice_pdf.rs:83 ne renvoie jamais un primary archivé).
    let found_after = bank_accounts::find_primary(&pool, company_id)
        .await
        .unwrap();
    assert!(
        found_after.is_none(),
        "find_primary doit exclure le primary archivé (F1 Pass 3 Opus)"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn archived_invariants_find_by_id_returns_archived(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let archived_id =
        create_archived_bank_account(&pool, company_id, "CH9300762011623852957").await;

    // Contrat F6 Pass 3 Opus : find_by_id_for_company NE filtre PAS archived
    // (les call sites décident). Ce contrat est nécessaire pour que les call
    // sites de mutation puissent eux-mêmes décider de rejeter avec 404
    // anti-énumération KF-002.
    let found = bank_accounts::find_by_id_for_company(&pool, company_id, archived_id)
        .await
        .unwrap();
    assert!(
        found.is_some(),
        "find_by_id_for_company doit retourner la row même si archivée (contrat F6 Pass 3 Opus)"
    );
    assert!(found.unwrap().archived);
}

#[sqlx::test(migrations = "./test-schema")]
async fn archived_invariants_list_by_company_filters_or_includes(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;

    // Crée 1 actif + 1 archivé.
    bank_accounts::create(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "Active".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    create_archived_bank_account(&pool, company_id, "CH4431999123000889012").await;

    // include_archived=false (défaut UI) : exclut.
    let active_only = bank_accounts::list_by_company(&pool, company_id, Default::default())
        .await
        .unwrap();
    assert_eq!(active_only.len(), 1);
    assert!(!active_only[0].archived);

    // include_archived=true (export ZIP souveraineté) : retourne tout.
    let all = bank_accounts::list_by_company(&pool, company_id, BankAccountListFilter::ALL)
        .await
        .unwrap();
    assert_eq!(all.len(), 2);
}

#[sqlx::test(migrations = "./test-schema")]
async fn archived_invariants_set_journal_account_id_on_archived_returns_not_found(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let archived_id =
        create_archived_bank_account(&pool, company_id, "CH9300762011623852957").await;

    let mut tx = pool.begin().await.unwrap();
    let result = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        archived_id,
        Some(1),
        1,
        &ClaimAccounts::default(),
    )
    .await;
    let _ = tx.rollback().await;

    // F2 Pass 3 Opus : compte archivé → DbError::NotFound (anti-énumération
    // KF-002). Le handler convertit en AppError::BankAccountNotFound (404).
    assert!(
        matches!(result, Err(DbError::NotFound)),
        "set_journal_account_id sur compte archivé doit retourner NotFound (F2 Pass 3 Opus), got: {result:?}"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn archived_invariants_update_for_company_on_archived_returns_not_found(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let archived_id =
        create_archived_bank_account(&pool, company_id, "CH9300762011623852957").await;

    let new = NewBankAccount {
        company_id,
        bank_name: "Updated".into(),
        iban: "CH4431999123000889012".into(),
        qr_iban: None,
        is_primary: false,
    };
    let mut tx = pool.begin().await.unwrap();
    let result = bank_accounts::update_for_company(
        &mut tx,
        company_id,
        archived_id,
        &new,
        BankAccountPutFields {
            journal_account_id: None,
            description: None,
            iban: Some("CH4431999123000889012"),
            card_last4: None,
            fee_account_id: None,
            payout_bank_account_id: None,
            provider: None,
            provider_account: None,
        },
        1,
        &ClaimAccounts::default(),
    )
    .await;
    let _ = tx.rollback().await;

    assert!(
        matches!(result, Err(DbError::NotFound)),
        "update_for_company sur compte archivé doit retourner NotFound (F6 Pass 3 Opus), got: {result:?}"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn archived_invariants_archive_for_company_on_already_archived_returns_not_found(
    pool: MySqlPool,
) {
    let company_id = create_test_company(&pool).await;
    let archived_id =
        create_archived_bank_account(&pool, company_id, "CH9300762011623852957").await;

    let mut tx = pool.begin().await.unwrap();
    let result = bank_accounts::archive_for_company(&mut tx, company_id, archived_id, 1).await;
    let _ = tx.rollback().await;

    // Cohérent avec F6 Pass 3 Opus : idempotence non-supportée v0.1 (L1) —
    // un DELETE sur compte déjà archivé retourne 404 plutôt que 200 idempotent.
    assert!(
        matches!(result, Err(DbError::NotFound)),
        "archive_for_company sur compte déjà archivé doit retourner NotFound (F6 Pass 3 Opus), got: {result:?}"
    );
}

// ---------------------------------------------------------------------------
// Story 15-5b (AC12, #427) — `DbError::AccountsNotPostable` rendue par le
// dépôt, sous le verrou de la ligne, seulement si le compte lié change.
// ---------------------------------------------------------------------------

async fn set_not_postable(pool: &MySqlPool, account_id: i64) {
    sqlx::query("UPDATE accounts SET postable = FALSE, version = version + 1 WHERE id = ?")
        .bind(account_id)
        .execute(pool)
        .await
        .expect("set not postable");
}

fn assert_not_postable<T: std::fmt::Debug>(res: Result<T, DbError>, account_id: i64, number: &str) {
    match res {
        Err(DbError::AccountsNotPostable(list)) => {
            let v: Vec<(i64, String)> = list
                .iter()
                .map(|a| (a.account_id, a.account_number.clone()))
                .collect();
            assert_eq!(v, vec![(account_id, number.to_string())]);
        }
        other => panic!("attendu AccountsNotPostable, obtenu {other:?}"),
    }
}

fn bank_payload(company_id: i64) -> NewBankAccount {
    NewBankAccount {
        company_id,
        bank_name: "UBS".into(),
        iban: "CH9300762011623852957".into(),
        qr_iban: None,
        is_primary: true,
    }
}

/// AC12 — `set_journal_account_id_for_company` : un nouveau compte non
/// imputable est refusé ; le même compte, devenu non imputable une fois lié,
/// court-circuite sans contrôle.
#[sqlx::test(migrations = "./test-schema")]
async fn set_journal_account_id_guards_only_a_changed_account(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let linked = create_account(
        &pool,
        company_id,
        user_id,
        "1020",
        "Banque",
        AccountType::Asset,
    )
    .await;
    let target = create_account(
        &pool,
        company_id,
        user_id,
        "1021",
        "Banque 2",
        AccountType::Asset,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;

    let mut tx = pool.begin().await.unwrap();
    let (after, _) = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(linked),
        1,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    set_not_postable(&pool, linked).await;
    set_not_postable(&pool, target).await;

    let mut tx = pool.begin().await.unwrap();
    let res = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(target),
        after.version,
        &ClaimAccounts::default(),
    )
    .await;
    drop(tx);
    assert_not_postable(res, target, "1021");

    let mut tx = pool.begin().await.unwrap();
    bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(linked),
        after.version,
        &ClaimAccounts::default(),
    )
    .await
    .expect("inchangé : no-op, sans contrôle");
}

/// AC12 — `update_for_company` : idem, et la version périmée passe avant.
#[sqlx::test(migrations = "./test-schema")]
async fn update_for_company_guards_only_a_changed_account(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let linked = create_account(
        &pool,
        company_id,
        user_id,
        "1020",
        "Banque",
        AccountType::Asset,
    )
    .await;
    let target = create_account(
        &pool,
        company_id,
        user_id,
        "1021",
        "Banque 2",
        AccountType::Asset,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;

    let mut tx = pool.begin().await.unwrap();
    let (after, _) = bank_accounts::update_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        &bank_payload(company_id),
        BankAccountPutFields {
            journal_account_id: Some(linked),
            description: None,
            iban: Some("CH9300762011623852957"),
            card_last4: None,
            fee_account_id: None,
            payout_bank_account_id: None,
            provider: None,
            provider_account: None,
        },
        1,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    set_not_postable(&pool, linked).await;
    set_not_postable(&pool, target).await;

    // Version périmée : 409 d'abord.
    let mut tx = pool.begin().await.unwrap();
    let res = bank_accounts::update_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        &bank_payload(company_id),
        BankAccountPutFields {
            journal_account_id: Some(target),
            description: None,
            iban: Some("CH9300762011623852957"),
            card_last4: None,
            fee_account_id: None,
            payout_bank_account_id: None,
            provider: None,
            provider_account: None,
        },
        after.version + 7,
        &ClaimAccounts::default(),
    )
    .await;
    drop(tx);
    assert!(
        matches!(res, Err(DbError::OptimisticLockConflict)),
        "attendu OptimisticLockConflict, obtenu {res:?}"
    );

    let mut tx = pool.begin().await.unwrap();
    let res = bank_accounts::update_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        &bank_payload(company_id),
        BankAccountPutFields {
            journal_account_id: Some(target),
            description: None,
            iban: Some("CH9300762011623852957"),
            card_last4: None,
            fee_account_id: None,
            payout_bank_account_id: None,
            provider: None,
            provider_account: None,
        },
        after.version,
        &ClaimAccounts::default(),
    )
    .await;
    drop(tx);
    assert_not_postable(res, target, "1021");

    let mut tx = pool.begin().await.unwrap();
    bank_accounts::update_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        &bank_payload(company_id),
        BankAccountPutFields {
            journal_account_id: Some(linked),
            description: None,
            iban: Some("CH9300762011623852957"),
            card_last4: None,
            fee_account_id: None,
            payout_bank_account_id: None,
            provider: None,
            provider_account: None,
        },
        after.version,
        &ClaimAccounts::default(),
    )
    .await
    .expect("compte inchangé : accepté");
}

/// Test 3 (Story 15-7a1, AC 3) — `upsert_primary_in_tx` rend ce qu'il a
/// réellement fait : `Created`, `Updated { before, after }`, `Unchanged` (sans
/// annuler : la transaction reste utilisable) ; et ne commite jamais.
#[sqlx::test(migrations = "./test-schema")]
async fn upsert_primary_in_tx_reports_created_updated_unchanged(pool: MySqlPool) {
    use bank_accounts::UpsertPrimaryOutcome;

    let company_id = create_test_company(&pool).await;
    let payload = |bank: &str| NewBankAccount {
        company_id,
        bank_name: bank.into(),
        iban: "CH9300762011623852957".into(),
        qr_iban: None,
        is_primary: true,
    };

    // Rollback après `Created` ⇒ aucune ligne (aucun commit interne).
    let mut tx = pool.begin().await.unwrap();
    let outcome = bank_accounts::upsert_primary_in_tx(&mut tx, payload("UBS"), Default::default())
        .await
        .unwrap();
    assert!(
        matches!(outcome, UpsertPrimaryOutcome::Created(_)),
        "{outcome:?}"
    );
    tx.rollback().await.unwrap();
    assert!(
        bank_accounts::find_primary(&pool, company_id)
            .await
            .unwrap()
            .is_none(),
        "rollback après Created : aucune ligne"
    );

    // Created, commité.
    let mut tx = pool.begin().await.unwrap();
    let created =
        match bank_accounts::upsert_primary_in_tx(&mut tx, payload("UBS"), Default::default())
            .await
            .unwrap()
        {
            UpsertPrimaryOutcome::Created(a) => a,
            other => panic!("Created attendu, obtenu {other:?}"),
        };
    tx.commit().await.unwrap();
    assert_eq!(created.bank_name, "UBS");

    // Updated { before, after }.
    let mut tx = pool.begin().await.unwrap();
    let (before, after) = match bank_accounts::upsert_primary_in_tx(
        &mut tx,
        payload("PostFinance"),
        Default::default(),
    )
    .await
    .unwrap()
    {
        UpsertPrimaryOutcome::Updated { before, after } => (before, after),
        other => panic!("Updated attendu, obtenu {other:?}"),
    };
    tx.commit().await.unwrap();
    assert_eq!(before.bank_name, "UBS", "before = valeurs d'avant");
    assert_eq!(before.version, created.version);
    assert_eq!(after.bank_name, "PostFinance");
    assert_eq!(after.version, before.version + 1);

    // Unchanged : version inchangée, transaction toujours utilisable.
    let mut tx = pool.begin().await.unwrap();
    let unchanged = match bank_accounts::upsert_primary_in_tx(
        &mut tx,
        payload("PostFinance"),
        Default::default(),
    )
    .await
    .unwrap()
    {
        UpsertPrimaryOutcome::Unchanged(a) => a,
        other => panic!("Unchanged attendu, obtenu {other:?}"),
    };
    assert_eq!(
        unchanged.version, after.version,
        "no-op : version inchangée"
    );
    let still_usable: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM bank_accounts WHERE company_id = ?")
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await
            .expect("transaction toujours utilisable après Unchanged");
    assert_eq!(still_usable, 1);
    tx.rollback().await.unwrap();
}

/// Revue P1 (B-3) — `upsert_primary_in_tx` ne commite pas non plus sur
/// `Updated` : un rollback de l'appelant rend le compte d'avant, version
/// comprise. (Le test 3 ne le prouvait que pour `Created`.)
#[sqlx::test(migrations = "./test-schema")]
async fn upsert_primary_in_tx_updated_is_not_committed(pool: MySqlPool) {
    use bank_accounts::UpsertPrimaryOutcome;

    let company_id = create_test_company(&pool).await;
    let payload = |bank: &str| NewBankAccount {
        company_id,
        bank_name: bank.into(),
        iban: "CH9300762011623852957".into(),
        qr_iban: None,
        is_primary: true,
    };
    let original = bank_accounts::upsert_primary(&pool, payload("UBS"))
        .await
        .expect("compte principal initial");

    let mut tx = pool.begin().await.unwrap();
    let outcome =
        bank_accounts::upsert_primary_in_tx(&mut tx, payload("PostFinance"), Default::default())
            .await
            .unwrap();
    assert!(
        matches!(outcome, UpsertPrimaryOutcome::Updated { .. }),
        "{outcome:?}"
    );
    tx.rollback().await.unwrap();

    let post = bank_accounts::find_primary(&pool, company_id)
        .await
        .unwrap()
        .expect("compte principal toujours présent");
    assert_eq!(
        post.bank_name, "UBS",
        "rollback après Updated : valeurs d'avant"
    );
    assert_eq!(post.version, original.version, "rollback : version d'avant");
}

/// Revue P1 (B-3) — l'enveloppe pool `upsert_primary`, sur erreur, rend
/// l'erreur d'origine (rollback *best-effort*) et n'écrit rien. L'erreur est
/// provoquée par une société inexistante (clé étrangère, à l'`INSERT`).
///
/// ⚠️ Angle mort assumé (revue P1, A-2) : la branche
/// `OptimisticLockConflict` de `upsert_primary_in_tx` n'est exercée par aucun
/// test. Elle suit un `SELECT … FOR UPDATE` dans la même transaction, qui
/// tient le X-lock sur la ligne : la version ne peut pas changer entre la
/// lecture et l'`UPDATE`, et la branche n'est pas atteignable depuis un test
/// sans modifier le code. Son contrat (« sans annuler ») est tenu par lecture.
#[sqlx::test(migrations = "./test-schema")]
async fn upsert_primary_returns_original_error_and_writes_nothing(pool: MySqlPool) {
    let missing_company = i64::MAX - 7;
    let err = bank_accounts::upsert_primary(
        &pool,
        NewBankAccount {
            company_id: missing_company,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .expect_err("société inexistante : clé étrangère");
    assert!(
        matches!(err, DbError::ForeignKeyViolation(_)),
        "erreur d'origine attendue, obtenu {err:?}"
    );
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bank_accounts WHERE company_id = ?")
        .bind(missing_company)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

// ---------------------------------------------------------------------------
// Story 15-6c (#474) — un compte bancaire ne se lie pas au compte de créance
// désigné (`DbError::BankAccountLedgerIsClaimAccount`), sous le verrou de la
// ligne, après la postabilité, seulement si le compte lié change.
// ---------------------------------------------------------------------------

/// Test 5 (AC4) — `set_journal_account_id_for_company` avec des
/// `ClaimAccounts` désignant la cible : refus, rien d'écrit, `version`
/// inchangée — côté débiteurs comme côté créanciers. Avec des `claims` vides,
/// la même cible est acceptée.
#[sqlx::test(migrations = "./test-schema")]
async fn set_journal_account_id_refuses_a_designated_claim_account(pool: MySqlPool) {
    use kesh_db::errors::ClaimSide;
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let receivable = create_account(
        &pool,
        company_id,
        user_id,
        "1100",
        "Débiteurs",
        AccountType::Asset,
    )
    .await;
    let payable = create_account(
        &pool,
        company_id,
        user_id,
        "2000",
        "Créanciers",
        AccountType::Liability,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;
    let claims = ClaimAccounts {
        receivable: Some(receivable),
        payable: Some(payable),
    };

    for (target, number, side) in [
        (receivable, "1100", ClaimSide::Receivable),
        (payable, "2000", ClaimSide::Payable),
    ] {
        let mut tx = pool.begin().await.unwrap();
        let res = bank_accounts::set_journal_account_id_for_company(
            &mut tx,
            company_id,
            bank_account_id,
            Some(target),
            1,
            &claims,
        )
        .await;
        drop(tx);
        match res {
            Err(DbError::BankAccountLedgerIsClaimAccount {
                account_id,
                account_number,
                claim,
            }) => {
                assert_eq!(account_id, target);
                assert_eq!(account_number.as_deref(), Some(number));
                assert_eq!(claim, side);
            }
            other => panic!("attendu BankAccountLedgerIsClaimAccount, obtenu {other:?}"),
        }
        let row = bank_accounts::find_by_id_for_company(&pool, company_id, bank_account_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(row.journal_account_id, None, "rien n'est écrit");
        assert_eq!(row.version, 1, "version inchangée");
    }

    // Mêmes cibles, `claims` vides : acceptées (la garde ne joue que sur les
    // comptes que la route a lus dans les réglages).
    let mut tx = pool.begin().await.unwrap();
    let (linked, _) = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(receivable),
        1,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(linked.journal_account_id, Some(receivable));
}

/// Story 15-6c (AC4 ; revue de code P1, A5) — **exemption « inchangé »**, au
/// niveau du dépôt : un compte bancaire **déjà** lié au compte débiteurs
/// (donnée antérieure, posée ici avec des `claims` vides) reste modifiable.
/// Le remplacement qui renvoie le même compte lié (`update_for_company`) passe
/// et écrit les autres champs ; le lien au même compte
/// (`set_journal_account_id_for_company`) court-circuite en no-op — alors même
/// que `claims` désigne ce compte.
#[sqlx::test(migrations = "./test-schema")]
async fn already_linked_claim_account_is_exempt_in_the_repository(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let receivable = create_account(
        &pool,
        company_id,
        user_id,
        "1100",
        "Débiteurs",
        AccountType::Asset,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;
    // Donnée antérieure : le lien fautif, posé sans la garde.
    let mut tx = pool.begin().await.unwrap();
    bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(receivable),
        1,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let claims = ClaimAccounts {
        receivable: Some(receivable),
        payable: None,
    };

    // Remplacement : autre nom, même compte lié → accepté.
    let mut payload = bank_payload(company_id);
    payload.bank_name = "Raiffeisen".into();
    let mut tx = pool.begin().await.unwrap();
    let (after, _) = bank_accounts::update_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        &payload,
        BankAccountPutFields {
            journal_account_id: Some(receivable),
            description: None,
            iban: Some("CH9300762011623852957"),
            card_last4: None,
            fee_account_id: None,
            payout_bank_account_id: None,
            provider: None,
            provider_account: None,
        },
        2,
        &claims,
    )
    .await
    .expect("le compte lié inchangé n'est pas contrôlé");
    tx.commit().await.unwrap();
    assert_eq!(after.bank_name, "Raiffeisen");
    assert_eq!(after.journal_account_id, Some(receivable));
    assert_eq!(after.version, 3);

    // Lien au même compte → no-op, sans refus ni nouvelle version.
    let mut tx = pool.begin().await.unwrap();
    let (updated, before) = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        bank_account_id,
        Some(receivable),
        3,
        &claims,
    )
    .await
    .expect("le lien inchangé court-circuite avant la garde");
    tx.commit().await.unwrap();
    assert_eq!(updated.version, before.version, "no-op : version inchangée");
    assert_eq!(updated.journal_account_id, Some(receivable));
}

/// Test 11 (AC2) — **sérialisation, côté compte bancaire**. Une transaction
/// tenue à la main verrouille la ligne des réglages (`FOR UPDATE`) et y désigne
/// le compte X sans valider ; le lien démarre, lit les réglages en
/// `LOCK IN SHARE MODE` et **attend**. Une fois la désignation validée, il lit
/// X et refuse.
///
/// ⚠️ L'attente est prouvée par `attendre_une_requete_en_cours` sur le texte
/// `FROM company_invoice_settings` + `LOCK IN SHARE MODE` — couplé à la forme
/// du verrou de `claim_accounts_in_share_mode` : changer l'une, c'est changer
/// l'autre. Sans ce verrou (lecture simple), le lien lirait l'ancien réglage,
/// passerait, et la désignation concurrente aussi.
#[sqlx::test(migrations = "./test-schema")]
async fn bank_link_waits_for_a_concurrent_receivable_designation(pool: MySqlPool) {
    use kesh_db::repositories::company_invoice_settings;
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "admin").await;
    let x = create_account(
        &pool,
        company_id,
        user_id,
        "1100",
        "Débiteurs",
        AccountType::Asset,
    )
    .await;
    let bank_account_id = create_bank_account(&pool, company_id).await;
    sqlx::query("INSERT IGNORE INTO company_invoice_settings (company_id) VALUES (?)")
        .bind(company_id)
        .execute(&pool)
        .await
        .unwrap();

    // (1) La désignation concurrente, non validée, qui tient la ligne.
    let mut concurrent = pool.begin().await.unwrap();
    sqlx::query("SELECT company_id FROM company_invoice_settings WHERE company_id = ? FOR UPDATE")
        .bind(company_id)
        .execute(&mut *concurrent)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_receivable_account_id = ? WHERE company_id = ?",
    )
    .bind(x)
    .bind(company_id)
    .execute(&mut *concurrent)
    .await
    .unwrap();

    // (2) Le lien démarre et attend.
    let p = pool.clone();
    let lien = tokio::spawn(async move {
        let mut tx = p.begin().await.unwrap();
        let claims = company_invoice_settings::claim_accounts_in_share_mode(&mut tx, company_id)
            .await
            .unwrap();
        bank_accounts::set_journal_account_id_for_company(
            &mut tx,
            company_id,
            bank_account_id,
            Some(x),
            1,
            &claims,
        )
        .await
        .map(|(updated, _)| updated.journal_account_id)
    });
    let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["FROM company_invoice_settings", "LOCK IN SHARE MODE"],
        || lien.is_finished(),
    )
    .await;
    if !vue {
        panic!("le lien a fini sans attendre le verrou : {:?}", lien.await);
    }

    // (3) La désignation est validée.
    concurrent.commit().await.unwrap();

    let result = lien.await.expect("tâche du lien");
    assert!(
        matches!(
            result,
            Err(DbError::BankAccountLedgerIsClaimAccount { account_id, .. }) if account_id == x
        ),
        "le lien devait attendre la désignation puis refuser — reçu {result:?}"
    );
}

// ===========================================================================
// Story 26-2a (#622) — description optionnelle du compte bancaire.
// ===========================================================================

/// Pose une description **par SQL**, hors de tout chemin du dépôt.
async fn set_description_sql(pool: &MySqlPool, id: i64, description: &str) {
    sqlx::query("UPDATE bank_accounts SET description = ? WHERE id = ?")
        .bind(description)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
}

async fn description_of(pool: &MySqlPool, id: i64) -> Option<String> {
    sqlx::query_scalar("SELECT description FROM bank_accounts WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// AC2 — toutes les lectures hydratent la description (une seule liste de
/// colonnes, macro `columns!`) : `find_primary`, `find_by_id_for_company`,
/// `list_by_company` (deux variantes), `find_by_id_in_tx`.
#[sqlx::test(migrations = "./test-schema")]
async fn description_hydratee_par_toutes_les_lectures(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let id = create_bank_account(&pool, company_id).await;
    set_description_sql(&pool, id, "Personnel").await;
    let attendu = Some("Personnel".to_string());

    let primary = bank_accounts::find_primary(&pool, company_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(primary.description, attendu);
    let by_id = bank_accounts::find_by_id_for_company(&pool, company_id, id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(by_id.description, attendu);
    for filter in [BankAccountListFilter::default(), BankAccountListFilter::ALL] {
        let list = bank_accounts::list_by_company(&pool, company_id, filter)
            .await
            .unwrap();
        assert_eq!(list[0].description, attendu);
    }
    let mut tx = pool.begin().await.unwrap();
    let in_tx = bank_accounts::find_by_id_in_tx(&mut tx, company_id, id)
        .await
        .unwrap();
    assert_eq!(in_tx.description, attendu);
    assert_eq!(in_tx.display_name(), "UBS — Personnel");
}

/// AC2 (C-26-2-20) — `find_by_id_in_tx` est scopée par société : un id d'une
/// autre société → `NotFound`, comme un id inconnu.
#[sqlx::test(migrations = "./test-schema")]
async fn find_by_id_in_tx_est_scopee_par_societe(pool: MySqlPool) {
    let company_a = create_test_company(&pool).await;
    let company_b = create_test_company(&pool).await;
    let id_a = create_bank_account(&pool, company_a).await;

    let mut tx = pool.begin().await.unwrap();
    let res = bank_accounts::find_by_id_in_tx(&mut tx, company_b, id_a).await;
    assert!(matches!(res, Err(DbError::NotFound)), "obtenu {res:?}");
    let res = bank_accounts::find_by_id_in_tx(&mut tx, company_a, id_a + 10_000).await;
    assert!(matches!(res, Err(DbError::NotFound)), "obtenu {res:?}");
    assert!(
        bank_accounts::find_by_id_in_tx(&mut tx, company_a, id_a)
            .await
            .is_ok()
    );
}

/// AC2/AC4 — `update_for_company` écrit la description (`PUT`), et une
/// description `None` l'**efface** (remplacement complet, C-26-2-8).
#[sqlx::test(migrations = "./test-schema")]
async fn update_for_company_ecrit_puis_efface_la_description(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let id = create_bank_account(&pool, company_id).await;

    let mut tx = pool.begin().await.unwrap();
    let (after, before) = bank_accounts::update_for_company(
        &mut tx,
        company_id,
        id,
        &bank_payload(company_id),
        BankAccountPutFields {
            journal_account_id: None,
            description: Some("Épargne"),
            iban: Some("CH9300762011623852957"),
            card_last4: None,
            fee_account_id: None,
            payout_bank_account_id: None,
            provider: None,
            provider_account: None,
        },
        1,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(before.description, None);
    assert_eq!(after.description.as_deref(), Some("Épargne"));
    assert_eq!(description_of(&pool, id).await.as_deref(), Some("Épargne"));

    let mut tx = pool.begin().await.unwrap();
    let (after, _) = bank_accounts::update_for_company(
        &mut tx,
        company_id,
        id,
        &bank_payload(company_id),
        BankAccountPutFields {
            journal_account_id: None,
            description: None,
            iban: Some("CH9300762011623852957"),
            card_last4: None,
            fee_account_id: None,
            payout_bank_account_id: None,
            provider: None,
            provider_account: None,
        },
        after.version,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(after.description, None);
    assert_eq!(description_of(&pool, id).await, None);
}

/// AC2 — l'upsert de l'onboarding (défense en profondeur, C-26-2-22) : un
/// changement de banque rend `Updated` et **conserve** la description (cible
/// de M5).
#[sqlx::test(migrations = "./test-schema")]
async fn upsert_primary_conserve_la_description(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let id = create_bank_account(&pool, company_id).await;
    set_description_sql(&pool, id, "Personnel").await;

    let mut tx = pool.begin().await.unwrap();
    let outcome = bank_accounts::upsert_primary_in_tx(
        &mut tx,
        NewBankAccount {
            company_id,
            bank_name: "PostFinance".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
        // Story 34-1 : champs absents — la description posée reste (C-e341-34).
        bank_accounts::PrimaryDetails::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let bank_accounts::UpsertPrimaryOutcome::Updated { before, after } = outcome else {
        panic!("attendu Updated, obtenu {outcome:?}");
    };
    assert_eq!(before.description.as_deref(), Some("Personnel"));
    assert_eq!(after.bank_name, "PostFinance");
    assert_eq!(after.description.as_deref(), Some("Personnel"));
    assert_eq!(
        description_of(&pool, id).await.as_deref(),
        Some("Personnel")
    );
}

/// AC2 — le `PATCH` (lien au grand livre) ne touche pas la description.
#[sqlx::test(migrations = "./test-schema")]
async fn set_journal_account_id_conserve_la_description(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, company_id, "u26").await;
    let ledger = create_account(
        &pool,
        company_id,
        user_id,
        "1020",
        "Banque",
        AccountType::Asset,
    )
    .await;
    let id = create_bank_account(&pool, company_id).await;
    set_description_sql(&pool, id, "Personnel").await;

    let mut tx = pool.begin().await.unwrap();
    let (after, _) = bank_accounts::set_journal_account_id_for_company(
        &mut tx,
        company_id,
        id,
        Some(ledger),
        1,
        &ClaimAccounts::default(),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(after.journal_account_id, Some(ledger));
    assert_eq!(after.description.as_deref(), Some("Personnel"));
    assert_eq!(
        description_of(&pool, id).await.as_deref(),
        Some("Personnel")
    );
}

/// AC2 — l'archivage (`DELETE`) ne touche pas la description.
#[sqlx::test(migrations = "./test-schema")]
async fn archive_for_company_conserve_la_description(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let id = create_bank_account(&pool, company_id).await;
    set_description_sql(&pool, id, "Personnel").await;

    let mut tx = pool.begin().await.unwrap();
    let (after, _) = bank_accounts::archive_for_company(&mut tx, company_id, id, 1)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert!(after.archived);
    assert_eq!(after.description.as_deref(), Some("Personnel"));
    assert_eq!(
        description_of(&pool, id).await.as_deref(),
        Some("Personnel")
    );
}

/// AC2 — `bank_accounts::create` (création par le dépôt) ne connaît pas la
/// description : le compte créé n'en a pas, et un compte décrit voisin garde
/// la sienne.
#[sqlx::test(migrations = "./test-schema")]
async fn create_ne_touche_pas_la_description(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let voisin = create_bank_account(&pool, company_id).await;
    set_description_sql(&pool, voisin, "Personnel").await;

    let cree = bank_accounts::create(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH5604835012345678009".into(),
            qr_iban: None,
            is_primary: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(cree.description, None);
    assert_eq!(description_of(&pool, cree.id).await, None);
    assert_eq!(
        description_of(&pool, voisin).await.as_deref(),
        Some("Personnel")
    );
}

/// AC2 — la démotion de l'ancien principal, par appel **direct** de
/// `flip_primary_off_for_company` (cible de M12) : relu `is_primary = false`,
/// description intacte.
#[sqlx::test(migrations = "./test-schema")]
async fn flip_primary_off_conserve_la_description(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let ancien = create_bank_account(&pool, company_id).await;
    set_description_sql(&pool, ancien, "Personnel").await;

    let mut tx = pool.begin().await.unwrap();
    let (updated, before) = bank_accounts::flip_primary_off_for_company(&mut tx, company_id, -1)
        .await
        .unwrap()
        .expect("un principal à démoter");
    tx.commit().await.unwrap();
    assert_eq!(before.id, ancien);
    assert!(!updated.is_primary);
    assert_eq!(updated.description.as_deref(), Some("Personnel"));
    let relu = bank_accounts::find_by_id_for_company(&pool, company_id, ancien)
        .await
        .unwrap()
        .unwrap();
    assert!(!relu.is_primary);
    assert_eq!(relu.description.as_deref(), Some("Personnel"));
}

// ===========================================================================
// Story 28-4a (#642) — le compte bancaire clos
// ===========================================================================

mod compte_clos {
    use super::*;
    use chrono::NaiveDate;
    use kesh_db::entities::{BankImportSourceFormat, NewBankImport, NewBankTransaction};
    use kesh_db::repositories::bank_accounts::{ClosureOutcome, ClosureRefusal};
    use kesh_db::repositories::bank_imports;

    fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    /// Un compte bancaire non principal (IBAN distinct de `create_bank_account`).
    async fn compte_secondaire(pool: &MySqlPool, company_id: i64, iban: &str) -> i64 {
        bank_accounts::create(
            pool,
            NewBankAccount {
                company_id,
                bank_name: "PostFinance".into(),
                iban: iban.into(),
                qr_iban: None,
                is_primary: false,
            },
        )
        .await
        .unwrap()
        .id
    }

    /// Pose `closed_on` par SQL direct (montage).
    async fn clore_sql(pool: &MySqlPool, id: i64) {
        sqlx::query("UPDATE bank_accounts SET closed_on = '2026-01-31' WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
    }

    async fn version(pool: &MySqlPool, id: i64) -> i32 {
        sqlx::query_scalar("SELECT version FROM bank_accounts WHERE id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    /// Un import d'une transaction `pending` sur `bank_account_id`, dans `tx`.
    async fn importer(
        tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
        company_id: i64,
        bank_account_id: i64,
        user_id: i64,
        hash: &str,
    ) -> Result<(), DbError> {
        importer_au_format(
            tx,
            company_id,
            bank_account_id,
            user_id,
            hash,
            BankImportSourceFormat::Camt053V04,
        )
        .await
    }

    /// Story v016-2a (#816, AC-14) — le même import, au format choisi : un
    /// relevé saisi à la main (`Manual`) passe par la même garde du dépôt.
    async fn importer_au_format(
        tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
        company_id: i64,
        bank_account_id: i64,
        user_id: i64,
        hash: &str,
        source_format: BankImportSourceFormat,
    ) -> Result<(), DbError> {
        bank_imports::create_with_transactions(
            tx,
            NewBankImport {
                company_id,
                bank_account_id,
                filename: "releve.xml".into(),
                file_hash: format!("{hash:0>64}"),
                source_format,
                statement_id: Some("CLOS-1".into()),
                period_from: ymd(2026, 1, 1),
                period_to: ymd(2026, 1, 31),
                opening_balance: None,
                closing_balance: None,
                transaction_count: 1,
                imported_by_user_id: user_id,
            },
            vec![NewBankTransaction {
                company_id,
                bank_account_id,
                booking_date: ymd(2026, 1, 15),
                value_date: Some(ymd(2026, 1, 15)),
                amount: rust_decimal::Decimal::new(-1500, 2),
                currency: "CHF".into(),
                reference: None,
                details: "Frais".into(),
                end_to_end_id: None,
                transaction_id: None,
                counterparty_iban: None,
                counterparty_name: None,
                counterparty_email: None,
                provider_type: None,
            }],
        )
        .await
        .map(|_| ())
    }

    async fn compter(pool: &MySqlPool, sql: &str, id: i64) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    /// T-a1 (AC1) — la contrainte `chk_bank_accounts_closed_not_primary` :
    /// un principal ne se clôt pas, un clos ne devient pas principal (SQL
    /// direct, sans passer par le dépôt).
    #[sqlx::test(migrations = "./test-schema")]
    async fn la_contrainte_interdit_un_principal_clos(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let principal = create_bank_account(&pool, company_id).await;
        let err = sqlx::query("UPDATE bank_accounts SET closed_on = '2026-01-31' WHERE id = ?")
            .bind(principal)
            .execute(&pool)
            .await
            .expect_err("un principal ne se clôt pas");
        assert!(
            err.to_string()
                .contains("chk_bank_accounts_closed_not_primary"),
            "{err}"
        );
        let autre = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        clore_sql(&pool, autre).await;
        let err = sqlx::query("UPDATE bank_accounts SET is_primary = TRUE WHERE id = ?")
            .bind(autre)
            .execute(&pool)
            .await
            .expect_err("un clos ne devient pas principal");
        assert!(
            err.to_string()
                .contains("chk_bank_accounts_closed_not_primary"),
            "{err}"
        );
    }

    /// T-a2 à T-a5 (AC2) — les quatre combinaisons du filtre de liste, sur un
    /// compte ouvert, un clos, un archivé et un archivé clos.
    #[sqlx::test(migrations = "./test-schema")]
    async fn le_filtre_de_liste_et_ses_quatre_combinaisons(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let ouvert = create_bank_account(&pool, company_id).await;
        let clos = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        clore_sql(&pool, clos).await;
        let archive =
            create_archived_bank_account(&pool, company_id, "CH5604835012345678009").await;
        let archive_clos =
            create_archived_bank_account(&pool, company_id, "CH9300762011623852957").await;
        clore_sql(&pool, archive_clos).await;

        let ids = |filter: BankAccountListFilter| {
            let pool = pool.clone();
            async move {
                let mut v: Vec<i64> = bank_accounts::list_by_company(&pool, company_id, filter)
                    .await
                    .unwrap()
                    .into_iter()
                    .map(|b| b.id)
                    .collect();
                v.sort_unstable();
                v
            }
        };
        let trie = |mut v: Vec<i64>| {
            v.sort_unstable();
            v
        };
        // T-a2 — défaut : ni archivés ni clos.
        assert_eq!(ids(BankAccountListFilter::default()).await, vec![ouvert]);
        // T-a3 — + clos non archivés.
        assert_eq!(
            ids(BankAccountListFilter {
                include_archived: false,
                include_closed: true
            })
            .await,
            trie(vec![ouvert, clos])
        );
        // T-a4 — + archivés, clos ou non.
        assert_eq!(
            ids(BankAccountListFilter {
                include_archived: true,
                include_closed: false
            })
            .await,
            trie(vec![ouvert, archive, archive_clos])
        );
        // T-a5 — tout.
        assert_eq!(
            ids(BankAccountListFilter::ALL).await,
            trie(vec![ouvert, clos, archive, archive_clos])
        );
        // `closed_on` hydraté par la macro `columns!`.
        let relu = bank_accounts::find_by_id_for_company(&pool, company_id, clos)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(relu.closed_on, Some(ymd(2026, 1, 31)));
    }

    /// T-a8 (AC2) — un compte clos ne compte pas parmi les « autres comptes
    /// actifs » : il n'empêche plus l'archivage du principal.
    #[sqlx::test(migrations = "./test-schema")]
    async fn un_compte_clos_n_empeche_pas_d_archiver_le_principal(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let principal = create_bank_account(&pool, company_id).await;
        let autre = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        let mut tx = pool.begin().await.unwrap();
        assert_eq!(
            bank_accounts::count_other_active_for_company(&mut tx, company_id, principal)
                .await
                .unwrap(),
            1
        );
        tx.rollback().await.unwrap();
        clore_sql(&pool, autre).await;
        let mut tx = pool.begin().await.unwrap();
        assert_eq!(
            bank_accounts::count_other_active_for_company(&mut tx, company_id, principal)
                .await
                .unwrap(),
            0,
            "le compte clos ne compte plus"
        );
    }

    /// T-a9 (AC2, C-28-4-7) — le compte comptable d'un compte clos reste « lié
    /// à une banque » : `first_active_bank_account_linked_to` le voit.
    #[sqlx::test(migrations = "./test-schema")]
    async fn le_compte_lie_d_un_compte_clos_reste_lie(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let user_id = create_test_user(&pool, company_id, "u").await;
        let ledger = create_account(
            &pool,
            company_id,
            user_id,
            "1020",
            "Banque",
            AccountType::Asset,
        )
        .await;
        let clos = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        sqlx::query("UPDATE bank_accounts SET journal_account_id = ? WHERE id = ?")
            .bind(ledger)
            .bind(clos)
            .execute(&pool)
            .await
            .unwrap();
        clore_sql(&pool, clos).await;
        let mut tx = pool.begin().await.unwrap();
        let lie = bank_accounts::first_active_bank_account_linked_to(&mut tx, company_id, ledger)
            .await
            .unwrap();
        assert_eq!(lie.map(|(id, _)| id), Some(clos));
    }

    /// Clôture et réouverture au dépôt : l'ordre des refus, et l'effet (rien
    /// d'autre que `closed_on` et `version`).
    #[sqlx::test(migrations = "./test-schema")]
    async fn cloture_et_reouverture_au_depot(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let principal = create_bank_account(&pool, company_id).await;
        let autre = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;

        // Le principal : refusé avant tout décompte.
        let mut tx = pool.begin().await.unwrap();
        let r = bank_accounts::close_in_tx(
            &mut tx,
            company_id,
            principal,
            version(&pool, principal).await,
            ymd(2026, 1, 31),
        )
        .await
        .unwrap();
        assert!(matches!(
            r,
            ClosureOutcome::Refused(ClosureRefusal::Primary)
        ));
        tx.rollback().await.unwrap();

        // Version périmée.
        let mut tx = pool.begin().await.unwrap();
        let err = bank_accounts::close_in_tx(&mut tx, company_id, autre, 99, ymd(2026, 1, 31))
            .await
            .expect_err("version");
        assert!(matches!(err, DbError::OptimisticLockConflict));
        tx.rollback().await.unwrap();

        // Rouvrir un compte ouvert.
        let mut tx = pool.begin().await.unwrap();
        let r =
            bank_accounts::reopen_in_tx(&mut tx, company_id, autre, version(&pool, autre).await)
                .await
                .unwrap();
        assert!(matches!(
            r,
            ClosureOutcome::Refused(ClosureRefusal::NotClosed)
        ));
        tx.rollback().await.unwrap();

        // Clore.
        let v = version(&pool, autre).await;
        let mut tx = pool.begin().await.unwrap();
        let ClosureOutcome::Done { after, before } =
            bank_accounts::close_in_tx(&mut tx, company_id, autre, v, ymd(2026, 1, 31))
                .await
                .unwrap()
        else {
            panic!("clôture attendue");
        };
        tx.commit().await.unwrap();
        assert_eq!(before.closed_on, None);
        assert_eq!(after.closed_on, Some(ymd(2026, 1, 31)));
        assert_eq!(after.version, v + 1);
        assert!(!after.archived && !after.is_primary);
        assert_eq!(after.journal_account_id, before.journal_account_id);

        // Déjà clos.
        let mut tx = pool.begin().await.unwrap();
        let err = bank_accounts::close_in_tx(&mut tx, company_id, autre, v + 1, ymd(2026, 2, 1))
            .await
            .expect_err("déjà clos");
        assert!(matches!(
            err,
            DbError::BankAccountClosed { bank_account_id } if bank_account_id == autre
        ));
        tx.rollback().await.unwrap();

        // Rouvrir : `closed_on` remis à NULL, le compte ne devient pas principal.
        let mut tx = pool.begin().await.unwrap();
        let ClosureOutcome::Done { after, .. } =
            bank_accounts::reopen_in_tx(&mut tx, company_id, autre, v + 1)
                .await
                .unwrap()
        else {
            panic!("réouverture attendue");
        };
        tx.commit().await.unwrap();
        assert_eq!(after.closed_on, None);
        assert!(!after.is_primary);
        assert_eq!(after.version, v + 2);
    }

    /// Les décomptes de la clôture : une transaction `pending` (rejetée
    /// comprise) et un lot `generated` la refusent.
    #[sqlx::test(migrations = "./test-schema")]
    async fn la_cloture_refuse_les_pending_et_les_lots_ouverts(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let user_id = create_test_user(&pool, company_id, "u").await;
        let autre = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        let mut tx = pool.begin().await.unwrap();
        importer(&mut tx, company_id, autre, user_id, "a")
            .await
            .unwrap();
        tx.commit().await.unwrap();
        // Rejetée : toujours `pending`.
        sqlx::query("UPDATE bank_transactions SET auto_match_rejected_at = NOW(3)")
            .execute(&pool)
            .await
            .unwrap();
        let mut tx = pool.begin().await.unwrap();
        let r = bank_accounts::close_in_tx(
            &mut tx,
            company_id,
            autre,
            version(&pool, autre).await,
            ymd(2026, 1, 31),
        )
        .await
        .unwrap();
        assert!(matches!(
            r,
            ClosureOutcome::Refused(ClosureRefusal::PendingTransactions { pending_count: 1 })
        ));
        tx.rollback().await.unwrap();

        sqlx::query("UPDATE bank_transactions SET status = 'reconciled'")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO payment_batches (company_id, bank_account_id, status, \
             requested_execution_date, msg_id, payment_info_id) \
             VALUES (?, ?, 'generated', '2026-02-01', 'M', 'P')",
        )
        .bind(company_id)
        .bind(autre)
        .execute(&pool)
        .await
        .unwrap();
        let mut tx = pool.begin().await.unwrap();
        let r = bank_accounts::close_in_tx(
            &mut tx,
            company_id,
            autre,
            version(&pool, autre).await,
            ymd(2026, 1, 31),
        )
        .await
        .unwrap();
        assert!(matches!(
            r,
            ClosureOutcome::Refused(ClosureRefusal::OpenPaymentBatches { batch_count: 1 })
        ));
    }

    /// T-a46 (AC6-bis) — l'import, au dépôt : un compte **archivé** rend
    /// `NotFound`, un compte **clos** `BankAccountClosed` ; aucune ligne écrite.
    #[sqlx::test(migrations = "./test-schema")]
    async fn l_import_refuse_l_archive_et_le_clos_au_depot(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let user_id = create_test_user(&pool, company_id, "u").await;
        let archive =
            create_archived_bank_account(&pool, company_id, "CH5604835012345678009").await;
        let clos = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        clore_sql(&pool, clos).await;

        let mut tx = pool.begin().await.unwrap();
        let err = importer(&mut tx, company_id, archive, user_id, "a")
            .await
            .expect_err("archivé");
        assert!(matches!(err, DbError::NotFound), "{err:?}");
        tx.rollback().await.unwrap();

        let mut tx = pool.begin().await.unwrap();
        let err = importer(&mut tx, company_id, clos, user_id, "b")
            .await
            .expect_err("clos");
        assert!(
            matches!(err, DbError::BankAccountClosed { bank_account_id } if bank_account_id == clos),
            "{err:?}"
        );
        tx.rollback().await.unwrap();

        for table in ["bank_imports", "bank_transactions"] {
            let n: i64 =
                sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            assert_eq!(n, 0, "{table}");
        }
    }

    /// T-a31 (AC7, premier volet) — **déterministe** : un import a inséré son
    /// entête et sa transaction `pending` sans commiter ; il tient, par la clé
    /// étrangère, un verrou partagé sur la ligne du compte. La clôture lancée
    /// en parallèle **attend** sur sa première instruction (`FOR UPDATE`), puis,
    /// au commit de l'import, ses décomptes — lus APRÈS le verrou — voient la
    /// transaction et refusent. Si la prémisse InnoDB (verrou partagé du parent
    /// à l'`INSERT` d'un enfant) était fausse, la sonde paniquerait au bout de
    /// dix secondes : le test la vérifie aussi. Tue M6 (décompte lu avant le
    /// verrou : la vue naîtrait avant l'attente et ne verrait pas l'import).
    #[sqlx::test(migrations = "./test-schema")]
    async fn une_cloture_attend_un_import_en_cours_puis_le_voit(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let user_id = create_test_user(&pool, company_id, "u").await;
        let autre = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        let v = version(&pool, autre).await;

        let mut import = pool.begin().await.unwrap();
        importer(&mut import, company_id, autre, user_id, "a")
            .await
            .unwrap();

        let p = pool.clone();
        let cloture = tokio::spawn(async move {
            let mut tx = p.begin().await.unwrap();
            let r =
                bank_accounts::close_in_tx(&mut tx, company_id, autre, v, ymd(2026, 1, 31)).await;
            if matches!(r, Ok(ClosureOutcome::Done { .. })) {
                tx.commit().await.unwrap();
            }
            r
        });
        let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["FROM bank_accounts", "archived = FALSE FOR UPDATE"],
            || cloture.is_finished(),
        )
        .await;
        if !vue {
            panic!(
                "la clôture a fini sans attendre l'import : {:?}",
                cloture.await.map(|r| r.map(|_| ()))
            );
        }
        import.commit().await.unwrap();

        let r = cloture.await.expect("tâche de clôture").expect("clôture");
        assert!(
            matches!(
                r,
                ClosureOutcome::Refused(ClosureRefusal::PendingTransactions { pending_count: 1 })
            ),
            "la clôture devait voir l'import commité — reçu {r:?}"
        );
        assert_eq!(
            compter(
                &pool,
                "SELECT COUNT(*) FROM bank_accounts WHERE id = ? AND closed_on IS NULL",
                autre
            )
            .await,
            1,
            "le compte reste ouvert"
        );
    }

    // -----------------------------------------------------------------------
    // Story 29-4a (#651) — la revérification verrouillante de l'import
    // -----------------------------------------------------------------------

    /// L'empreinte de fichier que [`importer`] écrit pour `hash`.
    fn empreinte(hash: &str) -> String {
        format!("{hash:0>64}")
    }

    /// Lance en tâche un import dont la **vue naît avant** l'écriture, comme en
    /// production : la recherche de doublons de la route
    /// (`find_by_company_and_hash`, lecture non verrouillante) précède
    /// `create_with_transactions` dans la même transaction. La tâche commite
    /// si l'import réussit (ce que fait la route), et l'annule **explicitement**
    /// sinon — un abandon par `drop` est asynchrone (`routes/bank_imports.rs`)
    /// et laisserait les comptages suivants dépendre de l'ordonnancement.
    fn import_en_tache(
        pool: &MySqlPool,
        company_id: i64,
        bank_account_id: i64,
        user_id: i64,
        hash: &'static str,
    ) -> tokio::task::JoinHandle<Result<(), DbError>> {
        import_en_tache_au_format(
            pool,
            company_id,
            bank_account_id,
            user_id,
            hash,
            BankImportSourceFormat::Camt053V04,
        )
    }

    /// Story v016-2a (AC-14) — [`import_en_tache`] au format choisi.
    fn import_en_tache_au_format(
        pool: &MySqlPool,
        company_id: i64,
        bank_account_id: i64,
        user_id: i64,
        hash: &'static str,
        source_format: BankImportSourceFormat,
    ) -> tokio::task::JoinHandle<Result<(), DbError>> {
        let p = pool.clone();
        tokio::spawn(async move {
            let mut tx = p.begin().await.unwrap();
            let doublon =
                bank_imports::find_by_company_and_hash(&mut *tx, company_id, &empreinte(hash))
                    .await
                    .unwrap();
            assert!(doublon.is_none(), "montage : aucun doublon");
            let r = importer_au_format(
                &mut tx,
                company_id,
                bank_account_id,
                user_id,
                hash,
                source_format,
            )
            .await;
            if r.is_ok() {
                tx.commit().await.unwrap();
            } else {
                tx.rollback().await.unwrap();
            }
            r
        })
    }

    /// Attend que la tâche soit vue sur la requête `motif`, ou panique avec son
    /// issue si elle a fini sans attendre.
    async fn attendre_l_ecrivain<T: std::fmt::Debug>(
        pool: &MySqlPool,
        motif: &str,
        tache: &mut tokio::task::JoinHandle<T>,
    ) {
        let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(pool, &[motif], || {
            tache.is_finished()
        })
        .await;
        if !vue {
            panic!(
                "l'écrivain a fini sans attendre sur « {motif} » : {:?}",
                tache.await
            );
        }
    }

    /// Les lignes d'import écrites (entêtes, transactions).
    async fn lignes_d_import(pool: &MySqlPool) -> (i64, i64) {
        let entetes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bank_imports")
            .fetch_one(pool)
            .await
            .unwrap();
        let transactions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bank_transactions")
            .fetch_one(pool)
            .await
            .unwrap();
        (entetes, transactions)
    }

    /// T29a-2 (Story 29-4a, #651, AC3) — **la fenêtre de l'import est fermée**.
    /// Une clôture tient la ligne du compte en exclusif sans commiter ; un
    /// import dont la vue est née **avant** son commit (recherche de doublons)
    /// passe la garde non verrouillante de tête — le compte y est ouvert —,
    /// puis attend sur son `INSERT` d'entête (clé étrangère vers le compte).
    /// Au commit de la clôture, l'`INSERT` passe, et la revérification
    /// verrouillante qui le suit lit le dernier état commité : `closed_on` posé
    /// → `BankAccountClosed`, rien d'écrit.
    ///
    /// **Rouge au sol** à l'étape (5) : l'import aboutit sur le compte clos.
    /// Tue M29-1 (appel retiré) et M29-3 bis (la revérification de la variante
    /// « archivé » redevenue lecture de la vue ; M29-3, sur la variante des
    /// annulations, n'est tuée que par T-a45 étendu). ⚠️ L'étape (3) passe aussi au sol : l'`INSERT` y attend déjà la
    /// clôture.
    #[sqlx::test(migrations = "./test-schema")]
    async fn un_import_commence_avant_la_cloture_est_refuse(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let user_id = create_test_user(&pool, company_id, "u").await;
        let autre = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        let v = version(&pool, autre).await;

        // (1) La clôture tient la ligne du compte en exclusif.
        let mut cloture = pool.begin().await.unwrap();
        let r = bank_accounts::close_in_tx(&mut cloture, company_id, autre, v, ymd(2026, 1, 31))
            .await
            .unwrap();
        assert!(matches!(r, ClosureOutcome::Done { .. }), "{r:?}");

        // (2) et (3) L'import démarre, vue née avant le commit, et attend.
        let mut import = import_en_tache(&pool, company_id, autre, user_id, "a");
        attendre_l_ecrivain(&pool, "INSERT INTO bank_imports", &mut import).await;

        // (4) La clôture commite.
        cloture.commit().await.unwrap();

        // (5) L'import est refusé, rien d'écrit.
        let r = import.await.expect("tâche d'import");
        assert!(
            matches!(r, Err(DbError::BankAccountClosed { bank_account_id }) if bank_account_id == autre),
            "⛔ l'import commencé avant la clôture devait être refusé — reçu {r:?}"
        );
        assert_eq!(lignes_d_import(&pool).await, (0, 0), "rien d'écrit");
    }

    /// T29a-11 (Story 29-4a, #651, AC3) — **la course archivage / import est
    /// fermée** (L5 de la route d'archivage). Même patron que T29a-2,
    /// l'archivage à la place de la clôture : une transaction prend la
    /// sentinelle `companies` (comme la route) et archive un compte sans
    /// transaction, sans commiter ; l'import, vue née avant, attend sur son
    /// `INSERT` ; au commit de l'archivage, la revérification lit `archived =
    /// TRUE` → `NotFound` (que la route traduit en `404
    /// BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND`), rien d'écrit.
    ///
    /// **Rouge au sol** : l'import aboutit sur un compte archivé. Tue M29-22
    /// (`archived` retiré de la variante) et M29-23 (l'import appelle la
    /// revérification des annulations, qui ne lit pas `archived`).
    #[sqlx::test(migrations = "./test-schema")]
    async fn un_import_commence_avant_l_archivage_est_refuse(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let user_id = create_test_user(&pool, company_id, "u").await;
        let autre = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        let v = version(&pool, autre).await;

        // (1) L'archivage, sous la sentinelle, sans commiter.
        let mut archivage = pool.begin().await.unwrap();
        bank_accounts::acquire_company_sentinel_lock(&mut archivage, company_id)
            .await
            .unwrap();
        bank_accounts::archive_for_company(&mut archivage, company_id, autre, v)
            .await
            .unwrap();

        // (2) et (3) L'import démarre, vue née avant le commit, et attend.
        let mut import = import_en_tache(&pool, company_id, autre, user_id, "a");
        attendre_l_ecrivain(&pool, "INSERT INTO bank_imports", &mut import).await;

        // (4) L'archivage commite.
        archivage.commit().await.unwrap();

        // (5) L'import est refusé comme sur un compte inexistant, rien d'écrit.
        let r = import.await.expect("tâche d'import");
        assert!(
            matches!(r, Err(DbError::NotFound)),
            "⛔ l'import commencé avant l'archivage devait être refusé — reçu {r:?}"
        );
        assert_eq!(lignes_d_import(&pool).await, (0, 0), "rien d'écrit");
    }

    /// Story v016-2a (#816, AC-14) — un relevé **saisi à la main** (`source_format
    /// = Manual`) hérite de la garde du dépôt : refusé au dépôt sur un compte
    /// archivé (`NotFound`) ou clos (`BankAccountClosed`), rien d'écrit.
    #[sqlx::test(migrations = "./test-schema")]
    async fn un_releve_saisi_refuse_l_archive_et_le_clos_au_depot(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let user_id = create_test_user(&pool, company_id, "u").await;
        let archive =
            create_archived_bank_account(&pool, company_id, "CH5604835012345678009").await;
        let clos = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        clore_sql(&pool, clos).await;

        let mut tx = pool.begin().await.unwrap();
        let err = importer_au_format(
            &mut tx,
            company_id,
            archive,
            user_id,
            "a",
            BankImportSourceFormat::Manual,
        )
        .await
        .expect_err("archivé");
        assert!(matches!(err, DbError::NotFound), "{err:?}");
        tx.rollback().await.unwrap();

        let mut tx = pool.begin().await.unwrap();
        let err = importer_au_format(
            &mut tx,
            company_id,
            clos,
            user_id,
            "b",
            BankImportSourceFormat::Manual,
        )
        .await
        .expect_err("clos");
        assert!(
            matches!(err, DbError::BankAccountClosed { bank_account_id } if bank_account_id == clos),
            "{err:?}"
        );
        tx.rollback().await.unwrap();
        assert_eq!(lignes_d_import(&pool).await, (0, 0), "rien d'écrit");
    }

    /// Story v016-2a (#816, AC-14) — **un compte clos entre le pré-vol et la
    /// création** : patron de [`un_import_commence_avant_la_cloture_est_refuse`],
    /// pour un relevé saisi à la main. La clôture tient la ligne du compte ; le
    /// relevé, vue née avant le commit, attend sur son `INSERT` ; au commit de la
    /// clôture, la revérification verrouillante refuse, rien d'écrit.
    #[sqlx::test(migrations = "./test-schema")]
    async fn un_releve_saisi_commence_avant_la_cloture_est_refuse(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let user_id = create_test_user(&pool, company_id, "u").await;
        let autre = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        let v = version(&pool, autre).await;

        let mut cloture = pool.begin().await.unwrap();
        let r = bank_accounts::close_in_tx(&mut cloture, company_id, autre, v, ymd(2026, 1, 31))
            .await
            .unwrap();
        assert!(matches!(r, ClosureOutcome::Done { .. }), "{r:?}");

        let mut import = import_en_tache_au_format(
            &pool,
            company_id,
            autre,
            user_id,
            "m",
            BankImportSourceFormat::Manual,
        );
        attendre_l_ecrivain(&pool, "INSERT INTO bank_imports", &mut import).await;

        cloture.commit().await.unwrap();

        let r = import.await.expect("tâche de saisie");
        assert!(
            matches!(r, Err(DbError::BankAccountClosed { bank_account_id }) if bank_account_id == autre),
            "⛔ le relevé saisi commencé avant la clôture devait être refusé — reçu {r:?}"
        );
        assert_eq!(lignes_d_import(&pool).await, (0, 0), "rien d'écrit");
    }

    /// T29a-1 (Story 29-4a, #651, AC1) — la forme du verrou : chacune des deux
    /// revérifications est une **égalité sur la clé primaire** (`key =
    /// PRIMARY`, accès `const`) — un verrou d'enregistrement partagé sans
    /// intervalle, celui que pose un `INSERT` à clé étrangère vers le compte.
    /// L'`EXPLAIN` exige des valeurs : chaque `?` de la constante est remplacé,
    /// dans l'ordre, par l'identifiant du compte puis de la société, et le
    /// test vérifie qu'il n'en reste aucun.
    #[sqlx::test(migrations = "./test-schema")]
    async fn les_reverifications_lisent_la_cle_primaire(pool: MySqlPool) {
        use sqlx::Row;
        let company_id = create_test_company(&pool).await;
        let compte = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        for sql in [
            bank_accounts::RECHECK_OPEN_LOCKED_SQL,
            bank_accounts::RECHECK_OPEN_UNARCHIVED_LOCKED_SQL,
            // Story 74-1 (#1468, AC9) — le rejugement du compte de prestataire.
            bank_accounts::RECHECK_NOT_PROVIDER_LOCKED_SQL,
        ] {
            let lie =
                sql.replacen('?', &compte.to_string(), 1)
                    .replacen('?', &company_id.to_string(), 1);
            assert!(!lie.contains('?'), "un `?` reste à lier : {lie}");
            let lignes = sqlx::query(sqlx::AssertSqlSafe(format!("EXPLAIN {lie}")))
                .fetch_all(&pool)
                .await
                .unwrap();
            assert_eq!(lignes.len(), 1, "{sql}");
            let cle: Option<String> = lignes[0].try_get("key").unwrap();
            let acces: Option<String> = lignes[0].try_get("type").unwrap();
            assert_eq!(cle.as_deref(), Some("PRIMARY"), "{sql}");
            assert_eq!(acces.as_deref(), Some("const"), "{sql}");
        }
    }

    /// Story 74-1 (#1468, AC9) — le rejugement du compte de prestataire :
    /// `BankAccountIsProvider` sur un compte dont `provider` est posé, `Ok` sur
    /// un compte ordinaire, `NotFound` sur le compte d'une autre société (bras
    /// défensif).
    #[sqlx::test(migrations = "./test-schema")]
    async fn le_rejugement_refuse_un_compte_de_prestataire(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let ordinaire = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;
        let paypal = compte_secondaire(&pool, company_id, "CH9300762011623852957").await;
        sqlx::query(
            "UPDATE bank_accounts SET provider = 'paypal', provider_account = 'PayPal www' \
             WHERE id = ?",
        )
        .bind(paypal)
        .execute(&pool)
        .await
        .unwrap();
        let autre_societe = create_test_company(&pool).await;

        let mut tx = pool.begin().await.unwrap();
        let r = bank_accounts::recheck_not_provider_locked_in_tx(&mut tx, company_id, paypal).await;
        assert!(
            matches!(r, Err(DbError::BankAccountIsProvider { bank_account_id }) if bank_account_id == paypal),
            "{r:?}"
        );
        let r =
            bank_accounts::recheck_not_provider_locked_in_tx(&mut tx, company_id, ordinaire).await;
        assert!(r.is_ok(), "{r:?}");
        let r = bank_accounts::recheck_not_provider_locked_in_tx(&mut tx, autre_societe, ordinaire)
            .await;
        assert!(matches!(r, Err(DbError::NotFound)), "{r:?}");
        tx.rollback().await.unwrap();
    }

    /// La sonde de file de T29a-6 et T29a-7 : une lecture partagée `NOWAIT` de
    /// la ligne du compte, sur une connexion tierce. Elle réussit tant que la
    /// ligne n'est tenue qu'en partagé, et échoue aussitôt (`1205`) dès qu'une
    /// demande **exclusive** est en file — une demande neuve est jugée contre
    /// les demandes en attente comme contre les verrous accordés (établi en T0
    /// de la Story 29-4a sur MariaDB 10.11.16). Aucun privilège : ni
    /// `information_schema.INNODB_TRX` ni `PROCESS`.
    const SONDE_PARTAGEE: &str =
        "SELECT id FROM bank_accounts WHERE id = ? LOCK IN SHARE MODE NOWAIT";

    /// La clôture de `compte`, en tâche, **sans enveloppe de rejeu** (un
    /// interblocage doit se voir) ; commite si elle aboutit.
    fn cloture_en_tache(
        pool: &MySqlPool,
        company_id: i64,
        compte: i64,
        v: i32,
    ) -> tokio::task::JoinHandle<Result<ClosureOutcome, DbError>> {
        let p = pool.clone();
        tokio::spawn(async move {
            let mut tx = p.begin().await.unwrap();
            let r =
                bank_accounts::close_in_tx(&mut tx, company_id, compte, v, ymd(2026, 1, 31)).await;
            if matches!(r, Ok(ClosureOutcome::Done { .. })) {
                tx.commit().await.unwrap();
            }
            r
        })
    }

    /// Étapes (1 bis) à (3) de T29a-6 et T29a-7 : la sonde de référence — avant
    /// tout lancement de la clôture, elle **doit** réussir (seul l'écrivain
    /// tient la ligne, en partagé), faute de quoi le montage ne prouverait
    /// rien —, puis la clôture lancée, puis la sonde en boucle (10 ms, bornée à
    /// 10 s) jusqu'à ce qu'elle échoue : la demande exclusive de la clôture est
    /// alors **dans la file** de la ligne. Interrompue si la clôture finit sans
    /// attendre.
    async fn cloture_en_file(
        pool: &MySqlPool,
        company_id: i64,
        compte: i64,
    ) -> tokio::task::JoinHandle<Result<ClosureOutcome, DbError>> {
        assert!(
            kesh_db::test_fixtures::sonde_verrou_nowait(pool, SONDE_PARTAGEE, compte).await,
            "montage : la sonde de référence doit réussir quand seul l'écrivain tient le compte \
             en partagé"
        );
        let v = version(pool, compte).await;
        let mut cloture = cloture_en_tache(pool, company_id, compte, v);
        let debut = std::time::Instant::now();
        while kesh_db::test_fixtures::sonde_verrou_nowait(pool, SONDE_PARTAGEE, compte).await {
            if cloture.is_finished() {
                panic!(
                    "la clôture a fini sans attendre l'écrivain : {:?}",
                    (&mut cloture).await
                );
            }
            assert!(
                debut.elapsed() < std::time::Duration::from_secs(10),
                "la demande exclusive de la clôture n'a pas été vue en file"
            );
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        cloture
    }

    /// T29a-6 (Story 29-4a, #651, AC3) — **l'autre ordre, import** : l'écrivain
    /// a inséré son entête (verrou partagé du compte par la clé étrangère), une
    /// clôture est **en file** derrière lui en exclusif, puis l'écrivain
    /// revérifie. La prémisse P-d (2) : la redemande d'un partagé déjà tenu est
    /// satisfaite **sans attente** même derrière un exclusif en file — sinon
    /// InnoDB verrait un cycle écrivain / clôture. L'écrivain insère ensuite sa
    /// transaction `pending` (ordre de production « entête → revérification →
    /// transactions ») et commite ; la clôture, servie après, voit la `pending`
    /// et refuse. Si la redemande se mettait en file, la clôture (plus légère,
    /// non rejouée ici) rendrait `1213` à l'étape (6), ou l'écrivain l'erreur à
    /// l'étape (4). Tue M29-19 pour la variante (revérification en `FOR
    /// UPDATE` : la demande exclusive d'un détenteur partagé derrière un
    /// exclusif en file attend — cycle).
    #[sqlx::test(migrations = "./test-schema")]
    async fn un_import_insere_reverifie_sans_attendre_la_cloture_en_file(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let user_id = create_test_user(&pool, company_id, "u").await;
        let autre = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;

        // (1) L'entête, par le SQL de l'`INSERT`, sans revérification.
        let mut ecrivain = pool.begin().await.unwrap();
        let import_id = sqlx::query(
            "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
             source_format, period_from, period_to, transaction_count, imported_by_user_id) \
             VALUES (?, ?, 'releve.xml', ?, 'CAMT053_V04', '2026-01-01', '2026-01-31', 1, ?)",
        )
        .bind(company_id)
        .bind(autre)
        .bind(empreinte("a"))
        .bind(user_id)
        .execute(&mut *ecrivain)
        .await
        .unwrap()
        .last_insert_id() as i64;

        // (1 bis) à (3) La clôture, en file derrière le partagé de l'écrivain.
        let cloture = cloture_en_file(&pool, company_id, autre).await;

        // (4) La revérification passe sans attendre.
        let r = tokio::time::timeout(
            std::time::Duration::from_secs(2),
            bank_accounts::recheck_open_unarchived_locked_in_tx(&mut ecrivain, company_id, autre),
        )
        .await;
        assert!(
            matches!(r, Ok(Ok(()))),
            "⛔ P-d (2) : la redemande du partagé tenu devait passer sans attente — reçu {r:?}"
        );

        // (4 bis) La transaction `pending` de l'import, même prémisse.
        tokio::time::timeout(
            std::time::Duration::from_secs(2),
            sqlx::query(
                "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, \
                 booking_date, amount, currency, details) \
                 VALUES (?, ?, ?, '2026-01-15', -15.00, 'CHF', 'Frais')",
            )
            .bind(company_id)
            .bind(import_id)
            .bind(autre)
            .execute(&mut *ecrivain),
        )
        .await
        .expect("l'`INSERT` des transactions ne doit pas attendre")
        .unwrap();

        // (5) L'écrivain commite ; (6) la clôture voit la `pending` et refuse.
        ecrivain.commit().await.unwrap();
        let r = cloture.await.expect("tâche de clôture");
        assert!(
            matches!(
                r,
                Ok(ClosureOutcome::Refused(
                    ClosureRefusal::PendingTransactions { pending_count: 1 }
                ))
            ),
            "⛔ la clôture devait voir l'import commité, sans interblocage — reçu {r:?}"
        );
    }

    /// T29a-7 (Story 29-4a, #651, AC3) — **l'autre ordre, lot** : patron de
    /// T29a-6, l'`INSERT INTO payment_batches` (un lot `generated`) à la place
    /// de l'entête d'import. La revérification passe sans attendre derrière la
    /// clôture en file ; au commit de l'écrivain, la clôture voit le lot
    /// ouvert (I2) et refuse.
    #[sqlx::test(migrations = "./test-schema")]
    async fn un_lot_insere_reverifie_sans_attendre_la_cloture_en_file(pool: MySqlPool) {
        let company_id = create_test_company(&pool).await;
        let autre = compte_secondaire(&pool, company_id, "CH4431999123000889012").await;

        // (1) Le lot, par le SQL de l'`INSERT`, sans revérification.
        let mut ecrivain = pool.begin().await.unwrap();
        sqlx::query(
            "INSERT INTO payment_batches (company_id, bank_account_id, status, \
             requested_execution_date, msg_id, payment_info_id) \
             VALUES (?, ?, 'generated', '2026-02-01', 'M', 'P')",
        )
        .bind(company_id)
        .bind(autre)
        .execute(&mut *ecrivain)
        .await
        .unwrap();

        // (1 bis) à (3) La clôture, en file derrière le partagé de l'écrivain.
        let cloture = cloture_en_file(&pool, company_id, autre).await;

        // (4) La revérification passe sans attendre.
        let r = tokio::time::timeout(
            std::time::Duration::from_secs(2),
            bank_accounts::recheck_open_unarchived_locked_in_tx(&mut ecrivain, company_id, autre),
        )
        .await;
        assert!(
            matches!(r, Ok(Ok(()))),
            "⛔ P-d (2) : la redemande du partagé tenu devait passer sans attente — reçu {r:?}"
        );

        // (5) L'écrivain commite ; (6) la clôture voit le lot et refuse.
        ecrivain.commit().await.unwrap();
        let r = cloture.await.expect("tâche de clôture");
        assert!(
            matches!(
                r,
                Ok(ClosureOutcome::Refused(
                    ClosureRefusal::OpenPaymentBatches { batch_count: 1 }
                ))
            ),
            "⛔ la clôture devait voir le lot commité, sans interblocage — reçu {r:?}"
        );
    }
}

// ===========================================================================
// Story 34-11a1 (#972) — un compte sans IBAN : schéma (AC-1, AC-4) et entité
// (AC-3). Aucune route ne crée encore de compte sans IBAN : les cartes sont
// forgées en base.
// ===========================================================================

/// `INSERT` brut d'une ligne `bank_accounts` ; rend le résultat (`Err` si la
/// base refuse).
async fn forge_row(
    pool: &MySqlPool,
    company_id: i64,
    kind: &str,
    iban: Option<&str>,
    qr_iban: Option<&str>,
    is_primary: bool,
    card_last4: Option<&str>,
) -> Result<i64, DbError> {
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, account_kind, iban, qr_iban, \
         is_primary, card_last4) VALUES (?, 'Forgé', ?, ?, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(kind)
    .bind(iban)
    .bind(qr_iban)
    .bind(is_primary)
    .bind(card_last4)
    .execute(pool)
    .await
    .map(|r| r.last_insert_id() as i64)
    .map_err(kesh_db::errors::map_db_error)
}

fn assert_check(r: Result<i64, DbError>, contrainte: &str) {
    match r {
        Err(DbError::CheckConstraintViolation(msg)) => assert!(
            msg.contains(contrainte),
            "refus attendu par {contrainte}, reçu : {msg}"
        ),
        other => panic!("refus attendu par {contrainte}, reçu : {other:?}"),
    }
}

/// AC-4 — une carte n'est jamais principale : la QR-facture, qui lit l'IBAN du
/// principal, ne peut donc pas rencontrer un IBAN nul.
#[sqlx::test(migrations = "./test-schema")]
async fn sans_iban_une_carte_n_est_jamais_principale(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    assert_check(
        forge_row(
            &pool,
            company_id,
            "credit_card",
            None,
            None,
            true,
            Some("1234"),
        )
        .await,
        "chk_bank_accounts_card_shape",
    );
    // La même carte, non principale, est admise.
    forge_row(
        &pool,
        company_id,
        "credit_card",
        None,
        None,
        false,
        Some("1234"),
    )
    .await
    .expect("carte non principale admise");
    assert!(
        bank_accounts::find_primary(&pool, company_id)
            .await
            .unwrap()
            .is_none()
    );
}

/// AC-1 (C-e341-17) — les invariants du schéma, un par contrainte.
#[sqlx::test(migrations = "./test-schema")]
async fn sans_iban_les_invariants_du_schema(pool: MySqlPool) {
    const IBAN: &str = "CH9300762011623852957";
    const QR: &str = "CH4431999123000889012";
    let c = create_test_company(&pool).await;
    // Un compte bancaire a un IBAN.
    assert_check(
        forge_row(&pool, c, "bank", None, None, false, None).await,
        "chk_bank_accounts_bank_has_iban",
    );
    // Une carte n'a ni IBAN ni QR-IBAN.
    assert_check(
        forge_row(&pool, c, "credit_card", Some(IBAN), None, false, None).await,
        "chk_bank_accounts_card_shape",
    );
    assert_check(
        forge_row(&pool, c, "credit_card", None, Some(QR), false, None).await,
        "chk_bank_accounts_card_shape",
    );
    // Les quatre chiffres ne vont qu'à une carte, et sont quatre chiffres.
    assert_check(
        forge_row(&pool, c, "bank", Some(IBAN), None, false, Some("1234")).await,
        "chk_bank_accounts_card_last4",
    );
    // ⚠️ Pas de `"1234 "` : MariaDB retire en silence l'espace final d'un
    // `CHAR(4)`, la valeur stockée est `1234`, valide (constaté au gate).
    // Revue P2 (B1, E1, A5) : les chiffres non ASCII — pleine chasse, arabo-indiens —
    // sont refusés sous la collation de la table (REGEXP à l'octet).
    for mauvais in ["123", "12a4", " 123", "１２３４", "١٢٣٤"] {
        assert_check(
            forge_row(&pool, c, "credit_card", None, None, false, Some(mauvais)).await,
            "chk_bank_accounts_card_last4",
        );
    }
    // Le type est fermé, À L'OCTET (revue P1, E1) : sous `utf8mb4_unicode_ci`,
    // insensible à la casse et PAD SPACE, un `IN` ordinaire admettrait `BANK` ou
    // `bank ` — que le décodage exact de l'entité refuserait ensuite (500 sur toute
    // liste de comptes).
    // Revue P2 (B1, B2, E1) : aussi la tabulation et le NUL finaux, la chaîne vide, et
    // l'accent (`bänk` = `bank` sous `utf8mb4_unicode_ci`). Une valeur « bancaire » à la
    // collation près reçoit un IBAN, pour que seul le domaine du type la refuse.
    for (mauvais, bancaire) in [
        ("paypal", false),
        ("BANK", true),
        ("Bank", true),
        ("bank ", true),
        ("bank\t", true),
        ("bank\0", true),
        ("bänk", true),
        ("", false),
        ("Credit_Card", false),
        ("credit_card ", false),
    ] {
        let iban = bancaire.then_some(IBAN);
        assert_check(
            forge_row(&pool, c, mauvais, iban, None, false, None).await,
            "chk_bank_accounts_account_kind",
        );
    }
    // Un IBAN vide reste refusé (contrainte d'origine, inchangée).
    assert_check(
        forge_row(&pool, c, "bank", Some("  "), None, false, None).await,
        "chk_bank_accounts_iban_nonempty",
    );
    // Une carte sans quatre chiffres est admise (le schéma ne les exige pas).
    forge_row(&pool, c, "credit_card", None, None, false, None)
        .await
        .expect("carte sans quatre chiffres admise");
}

/// AC-3 — l'entité lit une carte : IBAN `None`, type, quatre chiffres ; et un
/// compte créé par le dépôt est `bank` (défaut de la colonne).
#[sqlx::test(migrations = "./test-schema")]
async fn sans_iban_l_entite_lit_une_carte(pool: MySqlPool) {
    use kesh_db::entities::BankAccountKind;
    let company_id = create_test_company(&pool).await;
    let banque = bank_accounts::create(
        &pool,
        NewBankAccount {
            company_id,
            bank_name: "UBS".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(banque.account_kind, BankAccountKind::Bank);
    assert_eq!(banque.iban.as_deref(), Some("CH9300762011623852957"));
    assert_eq!(banque.card_last4, None);

    let carte_id = forge_row(
        &pool,
        company_id,
        "credit_card",
        None,
        None,
        false,
        Some("1234"),
    )
    .await
    .unwrap();
    let carte = bank_accounts::find_by_id_for_company(&pool, company_id, carte_id)
        .await
        .unwrap()
        .expect("carte lue");
    assert_eq!(carte.iban, None);
    assert_eq!(carte.account_kind, BankAccountKind::CreditCard);
    assert_eq!(carte.card_last4.as_deref(), Some("1234"));

    let liste = bank_accounts::list_by_company(&pool, company_id, Default::default())
        .await
        .unwrap();
    assert_eq!(liste.len(), 2, "la carte est listée sans échec de décodage");
}

// ============================================================
// Story 40-9 — devise du compte du plan lue dans la seule société
// ============================================================

/// Story 40-9 (C1, revue P1 du correctif `fix-40`, LOW-3) : la devise du compte
/// du plan d'un compte bancaire ne se lit que sur un compte de **la même
/// société**. Un lien incohérent (posé en SQL : `journal_account_id` n'a pas de
/// clé étrangère) vers un compte en EUR d'une autre société se lit `None`, par
/// `find_payout_destinations` (revue Stripe) comme par `list_provider_balances`
/// (import) ; un lien cohérent vers un compte en EUR de la société se lit
/// `Some("EUR")` — sans ce témoin, un `None` ne prouverait rien.
#[sqlx::test(migrations = "./test-schema")]
async fn devise_du_compte_du_plan_lue_dans_la_seule_societe(pool: MySqlPool) {
    let societe = create_test_company(&pool).await;
    let autre = create_test_company(&pool).await;
    let user_autre = create_test_user(&pool, autre, "autre").await;
    let user = create_test_user(&pool, societe, "soi").await;
    let etranger = create_account(
        &pool,
        autre,
        user_autre,
        "1031",
        "EUR d'ailleurs",
        AccountType::Asset,
    )
    .await;
    let propre = create_account(
        &pool,
        societe,
        user,
        "1032",
        "EUR d'ici",
        AccountType::Asset,
    )
    .await;
    sqlx::query("UPDATE accounts SET currency = 'EUR' WHERE id IN (?, ?)")
        .bind(etranger)
        .bind(propre)
        .execute(&pool)
        .await
        .unwrap();
    let mut ids = Vec::new();
    for (iban, ledger, label) in [
        ("CH9300762011623852957", etranger, "Stripe incohérent"),
        ("CH5604835012345678009", propre, "Stripe cohérent"),
    ] {
        let id = bank_accounts::create(
            &pool,
            NewBankAccount {
                company_id: societe,
                bank_name: "Stripe".into(),
                iban: iban.into(),
                qr_iban: None,
                is_primary: false,
            },
        )
        .await
        .unwrap()
        .id;
        sqlx::query(
            "UPDATE bank_accounts SET provider = 'stripe', provider_account = ?, \
             journal_account_id = ? WHERE id = ?",
        )
        .bind(label)
        .bind(ledger)
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
        ids.push(id);
    }

    let lus = bank_accounts::find_payout_destinations(&pool, societe, &ids)
        .await
        .unwrap();
    let devise = |id: i64| {
        lus.iter()
            .find(|(b, _)| b.id == id)
            .map(|(_, d)| d.ledger_currency.clone())
            .expect("compte rendu")
    };
    assert_eq!(
        devise(ids[1]),
        Some("EUR".to_string()),
        "témoin : lien cohérent"
    );
    assert_eq!(
        devise(ids[0]),
        None,
        "revue : compte du plan d'une autre société"
    );

    let soldes =
        bank_accounts::list_provider_balances(&pool, societe, "stripe", "Stripe incohérent")
            .await
            .unwrap();
    assert_eq!(soldes.len(), 1);
    assert_eq!(
        soldes[0].ledger_currency, None,
        "import : compte du plan d'une autre société"
    );
    let soldes = bank_accounts::list_provider_balances(&pool, societe, "stripe", "Stripe cohérent")
        .await
        .unwrap();
    assert_eq!(
        soldes[0].ledger_currency,
        Some("EUR".to_string()),
        "témoin : lien cohérent"
    );
}
