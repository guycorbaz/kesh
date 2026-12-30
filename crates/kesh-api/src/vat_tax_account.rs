//! Le compte de TVA désigné d'un genre (Story 82-1a, AC-3 ; décision C-82-0-5,
//! partagée avec 82-5a).
//!
//! **Une seule fonction choisit ce compte** : [`compte_tva_designe`], sur les
//! réglages de facturation que l'appelant a lus **dans sa transaction** par
//! `company_invoice_settings::find_by_company` (C-82-1a-11). Elle rend le compte
//! **lu**, pour que chaque appelant en tire ce qu'il juge : l'assistant de TVA
//! (82-1a) son rôle et son type pour les contrôles de 81-4b, le codage des
//! documents (82-5a) son archivage et son imputabilité. Chacun garde sa table de
//! refus.
//!
//! Le compte se choisit **par le rôle**, jamais par le numéro (1170/1171 et
//! 2200/2201 : l'impôt anticipé n'est pas la TVA, Story 18-1).

use kesh_db::entities::{Account, AccountRole, CompanyInvoiceSettings};
use kesh_db::repositories::accounts;
use sqlx::MySqlConnection;

use crate::errors::AppError;

/// Le compte de TVA désigné pour un rôle.
#[derive(Debug, Clone)]
pub enum CompteTvaDesigne {
    /// Le compte désigné, lu dans la société, du rôle demandé. Archivé ou non
    /// imputable, il reste désigné : c'est à l'appelant d'en juger. En boîte :
    /// les deux autres variantes sont vides.
    Designe(Box<Account>),
    /// Colonne nulle, ou compte introuvable dans la société.
    NonDesigne,
    /// Un compte désigné, d'un autre rôle.
    MauvaisRole,
}

/// La colonne des réglages qui désigne le compte de `role` : impôt préalable
/// (`VatRecoverable`) ou TVA due (`VatPayable`) ; `None` pour tout autre rôle.
pub fn colonne_du_role(
    reglages: &CompanyInvoiceSettings,
    role: AccountRole,
) -> Option<Option<i64>> {
    match role {
        AccountRole::VatRecoverable => Some(reglages.default_vat_recoverable_account_id),
        AccountRole::VatPayable => Some(reglages.default_vat_payable_account_id),
        _ => None,
    }
}

/// Le compte de TVA que `reglages` désigne pour `role` (`VatRecoverable` à
/// l'achat, `VatPayable` à la vente), lu dans `company_id` sur `conn` (la
/// transaction de l'appelant). Tout autre rôle → [`AppError::Internal`]. Ne lit
/// pas les réglages : l'appelant les lit par `find_by_company` et n'appelle pas
/// cette fonction si la société n'en a pas.
pub async fn compte_tva_designe(
    conn: &mut MySqlConnection,
    company_id: i64,
    reglages: &CompanyInvoiceSettings,
    role: AccountRole,
) -> Result<CompteTvaDesigne, AppError> {
    let Some(colonne) = colonne_du_role(reglages, role) else {
        return Err(AppError::Internal(format!(
            "compte_tva_designe : rôle {} hors liste (VatRecoverable, VatPayable)",
            role.as_str()
        )));
    };
    let Some(id) = colonne else {
        return Ok(CompteTvaDesigne::NonDesigne);
    };
    let Some(compte) = accounts::find_by_id_in_company(&mut *conn, id, company_id).await? else {
        return Ok(CompteTvaDesigne::NonDesigne);
    };
    if compte.role == Some(role) {
        Ok(CompteTvaDesigne::Designe(Box::new(compte)))
    } else {
        Ok(CompteTvaDesigne::MauvaisRole)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kesh_db::repositories::company_invoice_settings;
    use kesh_db::test_fixtures::seed_accounting_company;
    use sqlx::MySqlPool;

    async fn compte(pool: &MySqlPool, company_id: i64, numero: &str, role: Option<&str>) -> i64 {
        sqlx::query_scalar(
            "INSERT INTO accounts (company_id, number, name, account_type, role) \
             VALUES (?, ?, 'Compte', 'Asset', ?) RETURNING id",
        )
        .bind(company_id)
        .bind(numero)
        .bind(role)
        .fetch_one(pool)
        .await
        .unwrap()
    }

    async fn designer(pool: &MySqlPool, company_id: i64, colonne: &str, id: Option<i64>) {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE company_invoice_settings SET {colonne} = ? WHERE company_id = ?"
        )))
        .bind(id)
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap();
    }

    async fn lire(
        pool: &MySqlPool,
        company_id: i64,
        role: AccountRole,
    ) -> Result<CompteTvaDesigne, AppError> {
        let mut tx = pool.begin().await.unwrap();
        let reglages = company_invoice_settings::find_by_company(&mut *tx, company_id)
            .await
            .unwrap()
            .expect("réglages du semis");
        let r = compte_tva_designe(&mut tx, company_id, &reglages, role).await;
        tx.rollback().await.unwrap();
        r
    }

    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn les_trois_issues_et_un_role_hors_liste(pool: MySqlPool) {
        let s = seed_accounting_company(&pool).await.unwrap();
        let cid = s.company_id;
        let ip = compte(&pool, cid, "1170", Some("VatRecoverable")).await;
        // Désigné, du bon rôle.
        designer(&pool, cid, "default_vat_recoverable_account_id", Some(ip)).await;
        match lire(&pool, cid, AccountRole::VatRecoverable).await.unwrap() {
            CompteTvaDesigne::Designe(a) => assert_eq!(a.id, ip),
            autre => panic!("{autre:?}"),
        }
        // Désigné, d'un autre rôle (le compte d'impôt préalable demandé comme
        // TVA due).
        designer(&pool, cid, "default_vat_payable_account_id", Some(ip)).await;
        assert!(matches!(
            lire(&pool, cid, AccountRole::VatPayable).await.unwrap(),
            CompteTvaDesigne::MauvaisRole
        ));
        // Colonne nulle.
        designer(&pool, cid, "default_vat_payable_account_id", None).await;
        assert!(matches!(
            lire(&pool, cid, AccountRole::VatPayable).await.unwrap(),
            CompteTvaDesigne::NonDesigne
        ));
        // Un rôle hors liste.
        assert!(matches!(
            lire(&pool, cid, AccountRole::Receivable).await,
            Err(AppError::Internal(_))
        ));
    }

    #[sqlx::test(migrations = "../kesh-db/test-schema")]
    async fn un_compte_d_une_autre_societe_n_est_pas_designe(pool: MySqlPool) {
        let s = seed_accounting_company(&pool).await.unwrap();
        let autre: i64 = sqlx::query_scalar(
            "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
             VALUES ('Autre', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR') RETURNING id",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        let etranger = compte(&pool, autre, "1170", Some("VatRecoverable")).await;
        // La désignation croisée se simule par des réglages lus puis modifiés en
        // mémoire : la fonction ne se fie pas à la base pour l'isolation.
        let mut tx = pool.begin().await.unwrap();
        let mut reglages = company_invoice_settings::find_by_company(&mut *tx, s.company_id)
            .await
            .unwrap()
            .unwrap();
        reglages.default_vat_recoverable_account_id = Some(etranger);
        let r = compte_tva_designe(
            &mut tx,
            s.company_id,
            &reglages,
            AccountRole::VatRecoverable,
        )
        .await
        .unwrap();
        tx.rollback().await.unwrap();
        assert!(matches!(r, CompteTvaDesigne::NonDesigne));
    }
}
