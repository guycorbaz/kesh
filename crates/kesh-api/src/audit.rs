//! Pont d'audit `CurrentUser` → `NewAuditLogEntry` (Story 17-2a, DC5).
//!
//! **Pourquoi ici et pas dans kesh-db** : `from_current_user` dépend de
//! [`CurrentUser`] (kesh-api). kesh-db ne peut PAS dépendre de kesh-api
//! (cycle de crates). Les constructeurs « bas niveau » `NewAuditLogEntry::user`
//! / `::api_key` (qui ne prennent que des `i64`) vivent dans kesh-db ; ce
//! trait d'extension les sélectionne selon `CurrentUser.api_key_id`
//! (correction F-OPUS-1 : la frontière `api_key` vs `user` est « a-t-on un
//! `&CurrentUser` en scope », pas kesh-api vs kesh-db).

use kesh_db::entities::audit_log::{Acteur, NewAuditLogEntry};

use crate::middleware::auth::CurrentUser;

/// Audit **best-effort** d'un geste de l'administrateur sans entité métier (sauvegarde,
/// e-mail d'essai) : une transaction à elle seule, et un échec d'écriture est journalisé
/// (`warn!`) sans empêcher la réponse. L'entrée est construite au site d'appel, l'action
/// écrite en toutes lettres (garde `audit_label_registry`).
///
/// Extraite de `routes/backup_schedule.rs` par la Story 66-1a (F10), pour l'e-mail d'essai.
pub(crate) async fn emit_audit(pool: &sqlx::MySqlPool, entree: NewAuditLogEntry) {
    let action = entree.action.clone();
    let resultat = async {
        let mut tx = pool.begin().await.map_err(kesh_db::errors::map_db_error)?;
        kesh_db::repositories::audit_log::insert_in_tx(&mut tx, entree).await?;
        tx.commit().await.map_err(kesh_db::errors::map_db_error)?;
        Ok::<(), kesh_db::errors::DbError>(())
    }
    .await;
    if let Err(e) = resultat {
        tracing::warn!(error = ?e, action, "audit non écrit — non bloquant");
    }
}

impl CurrentUser {
    /// L'acteur de la requête : son utilisateur et, pour une clé d'API, la clé
    /// (Story 110-2, #431). Ce qu'une route passe à un dépôt qui écrit au
    /// journal, à la place de `current_user.user_id` : une construction unique,
    /// que `From<&CurrentUser>` réutilise.
    pub fn acteur(&self) -> Acteur {
        Acteur {
            user_id: self.user_id,
            api_key_id: self.api_key_id,
        }
    }
}

/// L'acteur d'une requête authentifiée (Story 35-8a1, #431) : son utilisateur,
/// et la clé d'API quand la requête en porte une — ce qu'un dépôt converti
/// reçoit à la place d'un `user_id` nu.
impl From<&CurrentUser> for Acteur {
    fn from(user: &CurrentUser) -> Self {
        user.acteur()
    }
}

/// Extension de [`NewAuditLogEntry`] pour construire une entrée d'audit à
/// partir du `CurrentUser` courant, en propageant automatiquement
/// l'attribution `actor_type` (`User` si JWT, `ApiKey` si PAT).
pub trait AuditActor {
    /// Construit une entrée d'audit attribuée au `CurrentUser` :
    /// - chemin JWT (`api_key_id = None`) → `actor_type = User` (sémantique
    ///   historique préservée — invariant de non-régression).
    /// - chemin PAT (`api_key_id = Some(id)`) → `actor_type = ApiKey`,
    ///   `actor_api_key_id = Some(id)`, `user_id = créateur de la clé`.
    fn from_current_user(
        user: &CurrentUser,
        action: impl Into<String>,
        entity_type: impl Into<String>,
        entity_id: i64,
        details_json: Option<serde_json::Value>,
    ) -> NewAuditLogEntry;
}

impl AuditActor for NewAuditLogEntry {
    fn from_current_user(
        user: &CurrentUser,
        action: impl Into<String>,
        entity_type: impl Into<String>,
        entity_id: i64,
        details_json: Option<serde_json::Value>,
    ) -> NewAuditLogEntry {
        // Story 35-8a1 : le `match` de `for_actor` n'est plus refait ici.
        NewAuditLogEntry::par(
            Acteur::from(user),
            action,
            entity_type,
            entity_id,
            details_json,
        )
    }
}
