//! Story 94-5 (#1524, D7) — la révocation d'une clé passe, pour `api_keys` comme pour
//! `mcp_keys`, par **le même chemin** (`repositories/revocation_cle.rs`) : mêmes refus
//! (`OptimisticLockConflict` : version périmée, autre société, déjà révoquée), même effet
//! (`revoked_at` posé, `version` + 1), sur chacune des deux tables.

use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{
    ApiKeyScope, Language, McpScope, McpScopes, NewApiKey, NewCompany, NewMcpKey, NewUser, OrgType,
    Role, SendValidation,
};
use kesh_db::errors::DbError;
use kesh_db::repositories::{api_keys, companies, mcp_keys, users};
use sqlx::MySqlPool;

async fn company(pool: &MySqlPool, name: &str) -> i64 {
    companies::create(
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
    .expect("société")
    .id
}

async fn admin(pool: &MySqlPool, company_id: i64) -> i64 {
    users::create(
        pool,
        NewUser {
            username: format!("admin-{company_id}"),
            password_hash: "$argon2id$v=19$m=19456,t=2,p=1$dGVzdA$dGVzdA".into(),
            role: Role::Admin,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .expect("utilisateur")
    .id
}

/// Le scénario commun : version périmée, autre société, bonne version, déjà révoquée.
/// `revoquer` est la `revoke_in_tx` publique de la table testée ; `relire` rend
/// `(revoked_at posé, version)`.
macro_rules! scenario {
    ($pool:expr, $a:expr, $b:expr, $id:expr, $version:expr, $revoquer:path, $relire:expr) => {{
        let mut tx = $pool.begin().await.unwrap();
        let err = $revoquer(&mut tx, $a, $id, $version + 1)
            .await
            .expect_err("version périmée");
        assert!(matches!(err, DbError::OptimisticLockConflict), "{err:?}");
        let err = $revoquer(&mut tx, $b, $id, $version)
            .await
            .expect_err("autre société");
        assert!(matches!(err, DbError::OptimisticLockConflict), "{err:?}");
        $revoquer(&mut tx, $a, $id, $version).await.unwrap();
        let err = $revoquer(&mut tx, $a, $id, $version + 1)
            .await
            .expect_err("déjà révoquée");
        assert!(matches!(err, DbError::OptimisticLockConflict), "{err:?}");
        tx.commit().await.unwrap();
        let (revoquee, version_lue) = $relire.await;
        assert!(revoquee, "revoked_at doit être posé");
        assert_eq!(version_lue, $version + 1);
    }};
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_revocation_d_une_cle_d_api_suit_le_chemin_commun(pool: MySqlPool) {
    let a = company(&pool, "A").await;
    let b = company(&pool, "B").await;
    let u = admin(&pool, a).await;
    let mut tx = pool.begin().await.unwrap();
    let k = api_keys::create_in_tx(
        &mut tx,
        NewApiKey {
            company_id: a,
            created_by_user_id: u,
            name: "pat".into(),
            key_hash: "1".repeat(64),
            scope: ApiKeyScope::Read,
            expires_at: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    scenario!(pool, a, b, k.id, k.version, api_keys::revoke_in_tx, async {
        let r = api_keys::find_by_id_for_company(&pool, a, k.id)
            .await
            .unwrap()
            .unwrap();
        (r.revoked_at.is_some(), r.version)
    });
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_revocation_d_une_cle_mcp_suit_le_chemin_commun(pool: MySqlPool) {
    let a = company(&pool, "A").await;
    let b = company(&pool, "B").await;
    let u = admin(&pool, a).await;
    let mut tx = pool.begin().await.unwrap();
    let k = mcp_keys::create_in_tx(
        &mut tx,
        NewMcpKey {
            company_id: a,
            created_by_user_id: u,
            name: "agent".into(),
            key_hash: "2".repeat(64),
            scopes: McpScopes::new([McpScope::BooksRead]).unwrap(),
            send_validation: SendValidation::Required,
            expires_at: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    scenario!(pool, a, b, k.id, k.version, mcp_keys::revoke_in_tx, async {
        let r = mcp_keys::find_by_id_for_company(&pool, a, k.id)
            .await
            .unwrap()
            .unwrap();
        (r.revoked_at.is_some(), r.version)
    });
}
