//! La garde du contact d'une pièce (Story 80-1a, extraite de
//! `routes/invoices.rs`) : le contact existe, appartient à la société et n'est
//! pas archivé. Elle rend un **résultat neutre** ([`ContactRefusal`]) que chaque
//! appelant traduit en son propre code : la facture garde ses messages et son
//! `VALIDATION_ERROR`, la fiche de bail rend `LEASE_TENANT_INVALID` ou
//! `LEASE_TENANT_ARCHIVED`.
//!
//! Hors de `services/` et sur un `&MySqlPool` : la garde
//! `ac10_vi_services_sans_axum_ni_app_state` (`tests/services_motif.rs`)
//! interdit `AppState` sous `services/`.

use kesh_db::entities::contact::Contact;
use kesh_db::errors::DbError;
use kesh_db::repositories::contacts;
use sqlx::MySqlPool;

/// Pourquoi un contact ne peut pas être celui d'une pièce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactRefusal {
    /// Introuvable, ou d'une autre société (indiscernables, anti-IDOR).
    Unknown,
    /// Archivé (`active = false`).
    Archived,
}

/// Le contact `contact_id` de la société `company_id`, s'il peut être celui
/// d'une pièce ; sinon la cause du refus. Une erreur de la base reste une
/// erreur (`Err`), distincte d'un refus.
pub async fn contact_of_company(
    pool: &MySqlPool,
    contact_id: i64,
    company_id: i64,
) -> Result<Result<Contact, ContactRefusal>, DbError> {
    Ok(
        match contacts::find_by_id_in_company(pool, contact_id, company_id).await? {
            None => Err(ContactRefusal::Unknown),
            Some(c) if !c.active => Err(ContactRefusal::Archived),
            Some(c) => Ok(c),
        },
    )
}
