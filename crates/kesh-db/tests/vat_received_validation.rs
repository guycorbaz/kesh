//! Story 87-1a (AC-3, AC-17, T-d4) — les comptes candidats d'un rôle différé :
//! comptes **de la société**, du rôle, actifs, imputables, en CHF, triés par
//! identifiant ; la lecture verrouillante de la validation et la lecture simple
//! de l'écran partagent la même requête. Les tests de bout en bout des trois
//! validations (T-d1 à T-d14, T-a1 à T-a5) sont dans
//! `crates/kesh-api/tests/vat_received_e2e.rs` (montage HTTP commun des tests
//! de la TVA). Fixtures fictives. Pré-requis : MariaDB démarré.

use kesh_core::chart_of_accounts::AccountRole;
use kesh_db::repositories::vat_received::{
    deferred_account_candidates, deferred_account_candidates_in_tx,
};
use kesh_db::test_fixtures::seed_accounting_company;
use sqlx::MySqlPool;

/// Un compte du rôle donné ; rend son identifiant.
async fn compte(
    pool: &MySqlPool,
    company_id: i64,
    numero: &str,
    role: &str,
    (actif, imputable, devise): (bool, bool, Option<&str>),
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, role, active, postable, \
         currency) VALUES (?, ?, 'Compte fictif', 'Liability', ?, ?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .bind(role)
    .bind(actif)
    .bind(imputable)
    .bind(devise)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn lus(pool: &MySqlPool, company_id: i64, role: AccountRole) -> (Vec<i64>, Vec<i64>) {
    let mut conn = pool.acquire().await.unwrap();
    let simple = deferred_account_candidates(&mut conn, company_id, role)
        .await
        .unwrap();
    drop(conn);
    let mut tx = pool.begin().await.unwrap();
    let verrou = deferred_account_candidates_in_tx(&mut tx, company_id, role)
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    (simple, verrou)
}

/// T-d4 (au dépôt), AC-17 — archivé, non imputable, en devise, d'une autre
/// société : jamais candidat ; un candidat valide plus un archivé → le valide ;
/// deux valides → les deux, triés.
#[sqlx::test(migrations = "./test-schema")]
async fn les_candidats_sont_les_comptes_actifs_imputables_en_chf_de_la_societe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let cid = s.company_id;
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) VALUES ('Autre société fictive', 'Rue 1', 'Independant', 'FR', \
         'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let role = AccountRole::VatPayableDeferred;
    assert_eq!(lus(&pool, cid, role).await, (vec![], vec![]));
    compte(
        &pool,
        cid,
        "2201",
        "VatPayableDeferred",
        (false, true, None),
    )
    .await;
    compte(
        &pool,
        cid,
        "2202",
        "VatPayableDeferred",
        (true, false, None),
    )
    .await;
    compte(
        &pool,
        cid,
        "2203",
        "VatPayableDeferred",
        (true, true, Some("EUR")),
    )
    .await;
    compte(
        &pool,
        autre,
        "2204",
        "VatPayableDeferred",
        (true, true, None),
    )
    .await;
    compte(
        &pool,
        cid,
        "2205",
        "VatRecoverableDeferred",
        (true, true, None),
    )
    .await;
    assert_eq!(
        lus(&pool, cid, role).await,
        (vec![], vec![]),
        "aucun candidat : archivé, non imputable, en devise, autre société, autre rôle"
    );
    let valide = compte(&pool, cid, "2206", "VatPayableDeferred", (true, true, None)).await;
    assert_eq!(lus(&pool, cid, role).await, (vec![valide], vec![valide]));
    let second = compte(&pool, cid, "2207", "VatPayableDeferred", (true, true, None)).await;
    assert_eq!(
        lus(&pool, cid, role).await,
        (vec![valide, second], vec![valide, second])
    );
    // L'autre société ne voit que le sien.
    let (sien, _) = lus(&pool, autre, role).await;
    assert_eq!(sien.len(), 1);
}
