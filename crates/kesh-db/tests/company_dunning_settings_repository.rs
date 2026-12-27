//! Tests d'intégration du repo `company_dunning_settings` + seed (Story 21-3, #231).

use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{
    CompanyDunningSettingsUpdate, Language, NewCompany, NewDunningLevel, OrgType,
};
use kesh_db::errors::DbError;
use kesh_db::repositories::{companies, company_dunning_settings, dunning_levels};
use sqlx::MySqlPool;

async fn create_test_company(pool: &MySqlPool, name: &str) -> i64 {
    companies::create(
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
    .expect("create test company")
    .id
}

async fn create_admin(pool: &MySqlPool, company_id: i64) -> i64 {
    let result = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES (?, ?, 'Admin', TRUE, ?)",
    )
    .bind(format!("admin_{company_id}"))
    .bind("$argon2id$v=19$m=19456,t=2,p=1$QUJDRA$YWJjZGVmZ2hpams")
    .bind(company_id)
    .execute(pool)
    .await
    .expect("create admin user for test");
    result.last_insert_id() as i64
}

#[sqlx::test(migrations = "./test-schema")]
async fn get_or_create_is_idempotent(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "GOC Co").await;
    let s1 = company_dunning_settings::get_or_create_default(&pool, company_id)
        .await
        .unwrap();
    let s2 = company_dunning_settings::get_or_create_default(&pool, company_id)
        .await
        .unwrap();
    assert_eq!(s1.company_id, s2.company_id);
    assert_eq!(s1.version, s2.version);
    assert!(
        s1.seeded_at.is_none(),
        "get_or_create ne seede PAS (seeded_at reste NULL)"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn update_no_op_and_version_and_conflict(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Upd Co").await;
    let admin = create_admin(&pool, company_id).await;
    let s = company_dunning_settings::get_or_create_default(&pool, company_id)
        .await
        .unwrap();

    // No-op (même grâce) → version inchangée.
    let noop = company_dunning_settings::update(
        &pool,
        company_id,
        s.version,
        admin,
        CompanyDunningSettingsUpdate {
            grace_period_days: s.grace_period_days,
            fee_income_account_id: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(noop.version, s.version);

    // Vrai changement → version +1.
    let bumped = company_dunning_settings::update(
        &pool,
        company_id,
        s.version,
        admin,
        CompanyDunningSettingsUpdate {
            grace_period_days: s.grace_period_days + 3,
            fee_income_account_id: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(bumped.version, s.version + 1);
    assert_eq!(bumped.grace_period_days, s.grace_period_days + 3);

    // Version périmée → conflit.
    let stale = company_dunning_settings::update(
        &pool,
        company_id,
        s.version, // périmé maintenant
        admin,
        CompanyDunningSettingsUpdate {
            grace_period_days: 99,
            fee_income_account_id: None,
        },
    )
    .await;
    assert!(matches!(stale, Err(DbError::OptimisticLockConflict)));
}

#[sqlx::test(migrations = "./test-schema")]
async fn seed_creates_three_levels_and_stamps_seeded_at(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Seed Co").await;

    let mut tx = pool.begin().await.unwrap();
    let settings = company_dunning_settings::ensure_seeded_in_tx(&mut tx, company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    assert!(settings.seeded_at.is_some(), "seed pose seeded_at");
    assert_eq!(settings.grace_period_days, 5);
    let levels = dunning_levels::list_all_by_company(&pool, company_id)
        .await
        .unwrap();
    assert_eq!(levels.len(), 3);
    assert_eq!(levels[0].level_number, 1);
    // Story 90-3 (#1876, Q1 = A) : les niveaux d'origine sont sans frais, délais 10/10/10.
    for level in &levels {
        assert_eq!(
            level.fee_amount.to_string(),
            "0.00",
            "niveau {}",
            level.level_number
        );
        assert_eq!(level.delay_days, 10);
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn seed_is_idempotent(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Idem Co").await;
    for _ in 0..2 {
        let mut tx = pool.begin().await.unwrap();
        company_dunning_settings::ensure_seeded_in_tx(&mut tx, company_id)
            .await
            .unwrap();
        tx.commit().await.unwrap();
    }
    // Toujours 3 niveaux (pas de doublon).
    assert_eq!(
        dunning_levels::count_for_company(&pool, company_id)
            .await
            .unwrap(),
        3
    );
}

/// D7 : une fois seedé, vider `dunning_levels` = désactivation VOLONTAIRE →
/// un nouvel appel au seed NE ressuscite PAS les défauts.
#[sqlx::test(migrations = "./test-schema")]
async fn seed_does_not_resurrect_after_manual_empty(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "NoResurrect Co").await;

    let mut tx = pool.begin().await.unwrap();
    company_dunning_settings::ensure_seeded_in_tx(&mut tx, company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    // L'utilisateur vide volontairement les niveaux.
    sqlx::query("DELETE FROM dunning_levels WHERE company_id = ?")
        .bind(company_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        dunning_levels::count_for_company(&pool, company_id)
            .await
            .unwrap(),
        0
    );

    // Nouvel accès config → PAS de résurrection (seeded_at déjà posé).
    let mut tx = pool.begin().await.unwrap();
    company_dunning_settings::ensure_seeded_in_tx(&mut tx, company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(
        dunning_levels::count_for_company(&pool, company_id)
            .await
            .unwrap(),
        0,
        "vide = désactivé, pas de résurrection"
    );
}

/// #2290 : un niveau créé par l'API avant le premier accès ne bloque pas le semis ;
/// Kesh garde ce niveau, n'en ajoute aucun, et note le semis comme fait.
#[sqlx::test(migrations = "./test-schema")]
async fn seed_keeps_the_levels_created_before_it_2290(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "ApiFirst Co").await;
    let mut tx = pool.begin().await.unwrap();
    dunning_levels::create_for_company(
        &mut tx,
        &NewDunningLevel {
            company_id,
            delay_days: 20,
            fee_amount: rust_decimal::Decimal::ZERO,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    let mut tx = pool.begin().await.unwrap();
    let settings = company_dunning_settings::ensure_seeded_in_tx(&mut tx, company_id)
        .await
        .expect("le semis n'échoue pas sur un niveau existant");
    tx.commit().await.unwrap();

    assert!(settings.seeded_at.is_some(), "le semis est noté comme fait");
    let levels = dunning_levels::list_all_by_company(&pool, company_id)
        .await
        .unwrap();
    assert_eq!(levels.len(), 1, "aucun niveau ajouté : {levels:?}");
    assert_eq!((levels[0].level_number, levels[0].delay_days), (1, 20));
}

/// H1 (code-review) : si un Admin personnalise la grâce (`update`) AVANT le 1er
/// seed (PUT avant GET), le seed lazy NE DOIT PAS écraser cette valeur.
#[sqlx::test(migrations = "./test-schema")]
async fn seed_preserves_grace_customized_before_seeding(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "PutFirst Co").await;
    let admin = create_admin(&pool, company_id).await;

    // L'Admin personnalise la grâce à 15 AVANT tout GET/seed (seeded_at reste NULL).
    let s = company_dunning_settings::get_or_create_default(&pool, company_id)
        .await
        .unwrap();
    let updated = company_dunning_settings::update(
        &pool,
        company_id,
        s.version,
        admin,
        CompanyDunningSettingsUpdate {
            grace_period_days: 15,
            fee_income_account_id: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(updated.grace_period_days, 15);
    assert!(updated.seeded_at.is_none(), "pas encore seedé");

    // Puis le 1er GET déclenche le seed.
    let mut tx = pool.begin().await.unwrap();
    let seeded = company_dunning_settings::ensure_seeded_in_tx(&mut tx, company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    // La grâce personnalisée (15) est PRÉSERVÉE, pas écrasée par le défaut 5.
    assert_eq!(
        seeded.grace_period_days, 15,
        "le seed ne doit pas écraser la grâce personnalisée"
    );
    assert!(seeded.seeded_at.is_some());
    assert_eq!(
        dunning_levels::count_for_company(&pool, company_id)
            .await
            .unwrap(),
        3
    );
}

/// Story 118-8 (#2272) — la grâce d'une société sans ligne de réglages
/// (`DEFAULT_GRACE_PERIOD_DAYS`) est celle que la ligne prend à sa création : le `DEFAULT` de la colonne.
#[sqlx::test(migrations = "./test-schema")]
async fn default_grace_is_the_column_default(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Grace Co").await;
    let s = company_dunning_settings::get_or_create_default(&pool, company_id)
        .await
        .unwrap();
    assert_eq!(
        s.grace_period_days,
        company_dunning_settings::DEFAULT_GRACE_PERIOD_DAYS
    );
}
