//! Ouverture et validation d'une transaction de route (Story 81-6, AC-8).
//!
//! Les routes `mcp_keys`, `mcp_prompts`, `vat_codes` et `vat_settings` portaient chacune une
//! copie de ces deux fonctions ; elles les importent d'ici (`use super::tx::{begin, commit};`).
//! Les messages d'erreur sont ceux des copies : `begin tx: …` et `commit tx: …`, en
//! [`AppError::Internal`].
//!
//! Les autres routes ouvrent ou valident leurs transactions en ligne, au même message pour
//! la plupart : leur passage à ce module est une dette tracée, hors de la Story 81-6.

use sqlx::{MySql, Transaction};

use crate::AppState;
use crate::errors::AppError;

/// L'erreur d'une étape de transaction (`begin`, `commit`) : `AppError::Internal` au
/// message `<étape> tx: <erreur>`.
fn interne(etape: &str, e: sqlx::Error) -> AppError {
    AppError::Internal(format!("{etape} tx: {e}"))
}

/// Ouvre une transaction sur le pool de l'application.
///
/// # Errors
///
/// [`AppError::Internal`] (`begin tx: …`) si le pool ne la donne pas.
pub(crate) async fn begin(state: &AppState) -> Result<Transaction<'static, MySql>, AppError> {
    state.pool.begin().await.map_err(|e| interne("begin", e))
}

/// Valide une transaction.
///
/// # Errors
///
/// [`AppError::Internal`] (`commit tx: …`) si la validation échoue.
pub(crate) async fn commit(tx: Transaction<'_, MySql>) -> Result<(), AppError> {
    tx.commit().await.map_err(|e| interne("commit", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AC-8, C-6-5 — les deux messages exacts des anciennes copies, en `Internal`.
    #[test]
    fn les_messages_sont_ceux_des_copies() {
        for etape in ["begin", "commit"] {
            let attendu = format!("{etape} tx: {}", sqlx::Error::PoolClosed);
            let e = interne(etape, sqlx::Error::PoolClosed);
            assert!(
                matches!(&e, AppError::Internal(m) if *m == attendu),
                "{etape} : {e:?}"
            );
        }
    }
}
