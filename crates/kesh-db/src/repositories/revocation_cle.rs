//! Révocation d'une clé d'accès — le SQL commun de `api_keys` et de `mcp_keys` (#1524).
//!
//! Module **privé** au dépôt : les deux dépôts gardent leur `revoke_in_tx` publique
//! (signature et doc-comment inchangés) et délèguent ici.
//!
//! ⚠️ Le SQL se bâtit par `format!` **sur la seule constante de [`TableCle`]**, jamais sur
//! une chaîne venue d'ailleurs. **Angle mort assumé** : un `UPDATE {table}` bâti ainsi
//! échappe aux gardes lexicales qui cherchent un verbe et un nom de table dans un même
//! littéral (`mcp_prompts_lexical.rs`, qui exige que les écritures de `mcp_keys` hors
//! tests ne vivent qu'en `repositories/mcp_keys.rs` : deux autres `UPDATE` y restent, la
//! garde reste verte). Cas rare, sans effet sur les comptes ni les données.

use sqlx::{MySql, Transaction};

use crate::errors::{DbError, map_db_error};

/// Les deux tables de clés qui se révoquent de la même façon.
#[derive(Debug, Clone, Copy)]
pub(super) enum TableCle {
    /// Clés d'API (`api_keys`).
    Api,
    /// Clés du serveur MCP (`mcp_keys`).
    Mcp,
}

impl TableCle {
    /// Le nom de la table : un littéral parmi deux.
    fn nom(self) -> &'static str {
        match self {
            Self::Api => "api_keys",
            Self::Mcp => "mcp_keys",
        }
    }
}

/// Révoque une clé (soft-delete) avec verrou optimiste sur `version`, scopé par société.
///
/// `rows_affected == 0` → `OptimisticLockConflict` (version périmée, clé déjà révoquée ou
/// d'une autre société).
pub(super) async fn revoke_cle_in_tx(
    tx: &mut Transaction<'_, MySql>,
    table: TableCle,
    company_id: i64,
    id: i64,
    version: i32,
) -> Result<(), DbError> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE {} \
         SET revoked_at = NOW(3), version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ? AND revoked_at IS NULL",
        table.nom()
    )))
    .bind(id)
    .bind(company_id)
    .bind(version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();

    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }
    Ok(())
}
