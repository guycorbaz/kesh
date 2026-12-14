//! Tests d'intégration du repo `dunning_levels` (Story 21-3, #231).

use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{Language, NewCompany, NewDunningLevel, OrgType, UpdateDunningLevel};
use kesh_db::errors::DbError;
use kesh_db::repositories::dunning_levels::DunningLevelDependents;
use kesh_db::repositories::{companies, dunning_levels, invoice_reminders};
use rust_decimal::Decimal;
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

/// Crée un niveau via une tx (les tests n'ont pas besoin du sentinel lock —
/// DB éphémère sérialisée).
async fn create_level(pool: &MySqlPool, company_id: i64, delay: i32, fee: &str) -> i64 {
    let mut tx = pool.begin().await.unwrap();
    let created = dunning_levels::create_for_company(
        &mut tx,
        &NewDunningLevel {
            company_id,
            delay_days: delay,
            fee_amount: fee.parse::<Decimal>().unwrap(),
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    created.id
}

#[sqlx::test(migrations = "./test-schema")]
async fn create_appends_at_next_level_number(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Append Co").await;
    create_level(&pool, company_id, 10, "0.00").await;
    create_level(&pool, company_id, 10, "20.00").await;
    create_level(&pool, company_id, 10, "40.00").await;

    let levels = dunning_levels::list_all_by_company(&pool, company_id)
        .await
        .unwrap();
    let nums: Vec<i16> = levels.iter().map(|l| l.level_number).collect();
    assert_eq!(nums, vec![1, 2, 3]);
    assert_eq!(
        dunning_levels::count_for_company(&pool, company_id)
            .await
            .unwrap(),
        3
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn update_stale_version_conflicts(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Update Co").await;
    let id = create_level(&pool, company_id, 10, "0.00").await;

    let mut tx = pool.begin().await.unwrap();
    let result = dunning_levels::update_for_company(
        &mut tx,
        company_id,
        id,
        &UpdateDunningLevel {
            delay_days: 15,
            fee_amount: Decimal::ZERO,
        },
        99, // version périmée
    )
    .await;
    assert!(matches!(result, Err(DbError::OptimisticLockConflict)));
}

/// H1 (validate P1) : la renumérotation à la suppression bumpe `version` — le
/// verrou optimiste n'est pas contournable pour un niveau déplacé.
#[sqlx::test(migrations = "./test-schema")]
async fn delete_renumbers_and_bumps_version_of_shifted_levels(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Renumber Co").await;
    create_level(&pool, company_id, 10, "0.00").await; // niveau 1
    let id2 = create_level(&pool, company_id, 10, "20.00").await; // niveau 2
    create_level(&pool, company_id, 10, "40.00").await; // niveau 3

    // Snapshot du niveau 3 AVANT suppression du niveau 2.
    let before = dunning_levels::list_all_by_company(&pool, company_id)
        .await
        .unwrap();
    let level3 = before.iter().find(|l| l.level_number == 3).unwrap().clone();
    assert_eq!(level3.version, 0);

    // Supprime le niveau 2.
    let mut tx = pool.begin().await.unwrap();
    dunning_levels::delete_and_renumber(&mut tx, company_id, id2, 0)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    // L'ex-niveau 3 est devenu niveau 2, contiguïté préservée...
    let after = dunning_levels::list_all_by_company(&pool, company_id)
        .await
        .unwrap();
    let nums: Vec<i16> = after.iter().map(|l| l.level_number).collect();
    assert_eq!(nums, vec![1, 2]);
    let shifted = after.iter().find(|l| l.id == level3.id).unwrap();
    assert_eq!(shifted.level_number, 2);
    // ...et sa version a été bumpée (H1).
    assert!(
        shifted.version > level3.version,
        "version doit être bumpée par la renumérotation"
    );

    // Un update avec l'ancien expected_version (0) est désormais rejeté.
    let mut tx = pool.begin().await.unwrap();
    let stale = dunning_levels::update_for_company(
        &mut tx,
        company_id,
        level3.id,
        &UpdateDunningLevel {
            delay_days: 99,
            fee_amount: Decimal::ZERO,
        },
        0,
    )
    .await;
    assert!(matches!(stale, Err(DbError::OptimisticLockConflict)));
}

#[sqlx::test(migrations = "./test-schema")]
async fn fee_over_max_rejected_by_check(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Fee Co").await;
    let mut tx = pool.begin().await.unwrap();
    let result = dunning_levels::create_for_company(
        &mut tx,
        &NewDunningLevel {
            company_id,
            delay_days: 10,
            fee_amount: "10000.01".parse::<Decimal>().unwrap(),
        },
    )
    .await;
    assert!(
        result.is_err(),
        "frais > 10000 doit être rejeté par le CHECK DB"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn levels_isolated_per_company(pool: MySqlPool) {
    let a = create_test_company(&pool, "Co A").await;
    let b = create_test_company(&pool, "Co B").await;
    create_level(&pool, a, 10, "0.00").await;
    create_level(&pool, a, 10, "20.00").await;
    create_level(&pool, b, 7, "5.00").await;

    assert_eq!(
        dunning_levels::count_for_company(&pool, a).await.unwrap(),
        2
    );
    assert_eq!(
        dunning_levels::count_for_company(&pool, b).await.unwrap(),
        1
    );
    // b repart à level_number 1 (isolation).
    let b_levels = dunning_levels::list_all_by_company(&pool, b).await.unwrap();
    assert_eq!(b_levels[0].level_number, 1);
}

// ---------------------------------------------------------------------------
// fix-2071 (#2071) — `count_dependents_in_tx` : ce qui interdit la suppression.
// ---------------------------------------------------------------------------

/// Modèle d'e-mail inséré directement (donnée existante).
async fn insert_template(pool: &MySqlPool, company_id: i64, kind: &str, lang: &str, level: i16) {
    sqlx::query(
        "INSERT INTO email_templates (company_id, template_type, language, subject, body, \
         level_number) VALUES (?, ?, ?, 'Sujet', 'Corps', ?)",
    )
    .bind(company_id)
    .bind(kind)
    .bind(lang)
    .bind(level)
    .execute(pool)
    .await
    .unwrap();
}

/// `M` n'est plus un paramètre : le dépôt le lit (nombre de niveaux créés par `create_level`).
async fn dependents(pool: &MySqlPool, company_id: i64, k: i16) -> DunningLevelDependents {
    let mut tx = pool.begin().await.unwrap();
    let d = dunning_levels::count_dependents_in_tx(&mut tx, company_id, k)
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    d
}

/// La table dérivée du comptage reprend la définition du niveau courant de
/// `current_level_in_tx` : sur un jeu à historique complet, le compte de chaque `K`
/// égale le nombre de factures dont le niveau courant (lu par `current_level_in_tx`)
/// vérifie `K <= c < M`.
#[sqlx::test(migrations = "./test-schema")]
async fn count_dependents_matches_current_level(pool: MySqlPool) {
    let cid = create_test_company(&pool, "Coherence Co").await;
    for _ in 0..3 {
        create_level(&pool, cid, 10, "0.00").await;
    }
    let jeu: [&[(i16, bool)]; 6] = [
        &[(1, false), (2, false)],             // c = 2
        &[(1, false), (2, false), (3, false)], // c = 3 = M, terminale
        &[(1, false), (2, false), (3, true)],  // c = 2
        &[(1, false), (2, true), (3, true)],   // c = 1
        &[(1, false)],                         // c = 1
        &[],                                   // jamais rappelée
    ];
    let mut ids = Vec::new();
    for reminders in jeu {
        ids.push(
            kesh_db::test_fixtures::seed_reminded_invoice(&pool, cid, reminders)
                .await
                .unwrap(),
        );
    }
    let mut tx = pool.begin().await.unwrap();
    let mut courants = Vec::new();
    for id in &ids {
        courants.push(
            invoice_reminders::current_level_in_tx(&mut tx, cid, *id)
                .await
                .unwrap(),
        );
    }
    tx.rollback().await.unwrap();
    assert_eq!(courants, vec![2, 3, 2, 1, 1, 0]);

    let m = 3i64;
    for k in 1..=3i16 {
        let attendu = courants
            .iter()
            .filter(|c| **c >= k && i64::from(**c) < m)
            .count() as i64;
        assert_eq!(dependents(&pool, cid, k).await.invoices, attendu, "K = {k}");
    }
    // Valeurs écrites en clair : K=1 → 4, K=2 → 2, K=3 → 0.
    assert_eq!(dependents(&pool, cid, 1).await.invoices, 4);
    assert_eq!(dependents(&pool, cid, 2).await.invoices, 2);
    assert_eq!(dependents(&pool, cid, 3).await.invoices, 0);
}

/// Modèles comptés : `invoice_reminder`, `K <= level_number <= M`, une ligne par
/// langue ; ni le générique (0), ni `invoice_send`, ni un niveau non configuré.
#[sqlx::test(migrations = "./test-schema")]
async fn count_dependents_counts_reminder_templates_in_range(pool: MySqlPool) {
    let cid = create_test_company(&pool, "Templates Co").await;
    for _ in 0..3 {
        create_level(&pool, cid, 10, "0.00").await; // M = 3
    }
    insert_template(&pool, cid, "invoice_send", "FR", 0).await;
    // Donnée forgée (l'API n'écrit `invoice_send` qu'au niveau 0) : prouve le filtre de type.
    insert_template(&pool, cid, "invoice_send", "DE", 2).await;
    insert_template(&pool, cid, "invoice_reminder", "FR", 0).await;
    insert_template(&pool, cid, "invoice_reminder", "FR", 2).await;
    insert_template(&pool, cid, "invoice_reminder", "DE", 2).await;
    insert_template(&pool, cid, "invoice_reminder", "FR", 4).await; // non configuré si M = 3

    assert_eq!(dependents(&pool, cid, 1).await.templates, 2);
    assert_eq!(dependents(&pool, cid, 2).await.templates, 2);
    assert_eq!(dependents(&pool, cid, 3).await.templates, 0);
    assert_eq!(dependents(&pool, cid, 1).await.invoices, 0);
    // M = 4 : le modèle du niveau 4 devient configuré, donc compté pour K = 3.
    create_level(&pool, cid, 10, "0.00").await;
    assert_eq!(dependents(&pool, cid, 3).await.templates, 1);
}

/// Le comptage ne voit jamais une autre société (modèles comme factures).
#[sqlx::test(migrations = "./test-schema")]
async fn count_dependents_isolated_by_company(pool: MySqlPool) {
    let a = create_test_company(&pool, "Iso A").await;
    let b = create_test_company(&pool, "Iso B").await;
    for _ in 0..3 {
        create_level(&pool, a, 10, "0.00").await;
        create_level(&pool, b, 10, "0.00").await;
    }
    insert_template(&pool, b, "invoice_reminder", "FR", 1).await;
    kesh_db::test_fixtures::seed_reminded_invoice(&pool, b, &[(1, false)])
        .await
        .unwrap();

    assert_eq!(
        dependents(&pool, a, 1).await,
        DunningLevelDependents::default()
    );
    let db = dependents(&pool, b, 1).await;
    assert_eq!((db.templates, db.invoices), (1, 1), "sonde positive");
}
