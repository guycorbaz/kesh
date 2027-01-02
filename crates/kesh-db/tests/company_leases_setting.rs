//! Story 80-6, lot B (refs #223) — le réglage « Gérer des loyers et des baux » au dépôt :
//! `companies::update_leases_settings` (version jugée sous verrou, valeur inchangée sans
//! écriture, audit avant et après).

use kesh_db::entities::{Company, CompanyUpdate};
use kesh_db::errors::DbError;
use kesh_db::repositories::companies;
use kesh_db::test_fixtures::seed_accounting_company;
use serde_json::{Value, json};
use sqlx::MySqlPool;

async fn lire(pool: &MySqlPool, company_id: i64) -> Company {
    companies::find_by_id(pool, company_id)
        .await
        .unwrap()
        .unwrap()
}

/// Les détails des entrées `company.updated`, dans l'ordre.
async fn audits(pool: &MySqlPool) -> Vec<Value> {
    let details: Vec<Vec<u8>> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'company.updated' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    details
        .iter()
        .map(|d| serde_json::from_slice(d).unwrap())
        .collect()
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_case_se_coche_et_se_decoche(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let depart = lire(&pool, s.company_id).await;
    assert!(!depart.manages_leases, "décochée au départ");

    let cochee = companies::update_leases_settings(
        &pool,
        s.admin_user_id,
        s.company_id,
        depart.version,
        true,
    )
    .await
    .unwrap();
    assert!(cochee.manages_leases);
    assert_eq!(cochee.version, depart.version + 1);
    assert!(lire(&pool, s.company_id).await.manages_leases, "relue");

    let decochee = companies::update_leases_settings(
        &pool,
        s.admin_user_id,
        s.company_id,
        cochee.version,
        false,
    )
    .await
    .unwrap();
    assert!(!decochee.manages_leases);
    assert_eq!(decochee.version, depart.version + 2);

    assert_eq!(
        audits(&pool).await,
        vec![
            json!({ "before": { "managesLeases": false }, "after": { "managesLeases": true } }),
            json!({ "before": { "managesLeases": true }, "after": { "managesLeases": false } }),
        ]
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn valeur_inchangee_n_ecrit_rien(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let depart = lire(&pool, s.company_id).await;
    let rendue = companies::update_leases_settings(
        &pool,
        s.admin_user_id,
        s.company_id,
        depart.version,
        false,
    )
    .await
    .unwrap();
    assert_eq!(rendue.version, depart.version);
    assert_eq!(lire(&pool, s.company_id).await.version, depart.version);
    assert!(audits(&pool).await.is_empty(), "aucune trace");
}

/// AC-8 — la version se juge avant la valeur : périmée, elle est refusée même si la valeur
/// demandée est déjà en place.
#[sqlx::test(migrations = "./test-schema")]
async fn version_perimee_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let depart = lire(&pool, s.company_id).await;
    for valeur in [true, false] {
        let refus = companies::update_leases_settings(
            &pool,
            s.admin_user_id,
            s.company_id,
            depart.version + 1,
            valeur,
        )
        .await;
        assert!(
            matches!(refus, Err(DbError::OptimisticLockConflict)),
            "valeur {valeur} : {refus:?}"
        );
    }
    let apres = lire(&pool, s.company_id).await;
    assert_eq!(
        (apres.manages_leases, apres.version),
        (false, depart.version)
    );
    assert!(audits(&pool).await.is_empty());
}

/// La case ne passe pas par `CompanyUpdate`, remplacement complet : une autre section des
/// Paramètres ne la perd pas.
#[sqlx::test(migrations = "./test-schema")]
async fn une_mise_a_jour_du_nom_garde_la_case(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = lire(&pool, s.company_id).await;
    let c =
        companies::update_leases_settings(&pool, s.admin_user_id, s.company_id, c.version, true)
            .await
            .unwrap();
    let renommee = companies::update(
        &pool,
        c.id,
        c.version,
        CompanyUpdate {
            name: "Nom corrigé SA".to_string(),
            first_name: c.first_name.clone(),
            last_name: c.last_name.clone(),
            address_structured: c.structured_address(),
            ide_number: c.ide_number.clone(),
            org_type: c.org_type,
            accounting_language: c.accounting_language,
            instance_language: c.instance_language,
            email: c.email.clone(),
            phone: c.phone.clone(),
            website: c.website.clone(),
        },
    )
    .await
    .unwrap();
    assert_eq!(renommee.name, "Nom corrigé SA");
    assert!(renommee.manages_leases);
}
