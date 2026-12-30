//! Repository `vat_return_documents` — les pièces d'un décompte de TVA déposé
//! (Story 84-6a, Epic 84 « TVA-4 », conception § 6.2) : le XML envoyé, le PDF
//! rendu par le portail de l'AFC et toute autre pièce reçue.
//!
//! **Aucune suppression ni mise à jour** (conservation, art. 70 al. 2-3 LTVA) :
//! ce module n'a qu'une insertion et des lectures ; la seule écriture d'une
//! pièce hors d'ici est la restauration d'une sauvegarde complète
//! (`TABLES_TO_TRUNCATE`). L'inventaire clos est tenu par
//! `crates/kesh-api/tests/vat_returns_ecritures_closes.rs`.
//!
//! **Multi-tenant** : toute fonction filtre `company_id` ; une pièce d'une
//! autre société est indiscernable d'une pièce absente.
//!
//! **Verrous** : l'insertion se fait dans la transaction qui a pris
//! `vat_returns::lock_for_update_in_tx` (rangs 1, 2 et 4 de C-0-13, sentinelle
//! de société comprise) : le verrou partagé de clé étrangère que pose
//! l'`INSERT` sur `companies` vient alors après la sentinelle, jamais avant.
//!
//! **Horloge** : `uploaded_at` est passé par l'appelant (horloge injectable de
//! l'API), jamais le défaut SQL `CURRENT_TIMESTAMP(3)`, qui ne sert qu'aux
//! insertions directes des tests.

use chrono::NaiveDateTime;
use sqlx::{Acquire, MySql, Transaction};

use crate::entities::vat_return::VatReturnDocumentRecord;
use crate::errors::{DbError, map_db_error};
use crate::repositories::vat_returns::COLONNES_PIECES;

/// Une pièce à insérer : tout ce que la ligne porte, `uploaded_at` compris.
#[derive(Debug, Clone)]
pub struct NewVatReturnDocument<'a> {
    pub vat_return_id: i64,
    pub company_id: i64,
    /// `xml_sent`, `portal_pdf` ou `other` (contrainte `CHECK` de la table).
    pub kind: &'a str,
    /// `<sha256>.<ext>`, relatif au dossier des documents.
    pub storage_path: &'a str,
    pub original_filename: &'a str,
    pub mime_type: &'a str,
    pub size_bytes: i64,
    pub sha256: &'a str,
    /// L'instant de l'horloge injectable de l'appelant, en UTC naïf.
    pub uploaded_at: NaiveDateTime,
    pub uploaded_by: i64,
}

/// Insère une pièce et la relit. Une pièce de même empreinte sur le même
/// décompte rend `UniqueConstraintViolation` (`UNIQUE (vat_return_id,
/// sha256)`) : l'appelant la cherche d'abord par [`find_same_in_tx`].
pub async fn insert_in_tx(
    tx: &mut Transaction<'_, MySql>,
    piece: &NewVatReturnDocument<'_>,
) -> Result<VatReturnDocumentRecord, DbError> {
    let id = sqlx::query(
        "INSERT INTO vat_return_documents (vat_return_id, company_id, kind, storage_path, \
         original_filename, mime_type, size_bytes, sha256, uploaded_at, uploaded_by) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(piece.vat_return_id)
    .bind(piece.company_id)
    .bind(piece.kind)
    .bind(piece.storage_path)
    .bind(piece.original_filename)
    .bind(piece.mime_type)
    .bind(piece.size_bytes)
    .bind(piece.sha256)
    .bind(piece.uploaded_at)
    .bind(piece.uploaded_by)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .last_insert_id() as i64;
    sqlx::query_as::<_, VatReturnDocumentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES_PIECES} FROM vat_return_documents WHERE id = ? AND company_id = ?"
    )))
    .bind(id)
    .bind(piece.company_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// La pièce de même empreinte du décompte, **quel que soit son genre** (clé
/// unique `(vat_return_id, sha256)` de 84-1, sans `kind`), ou `None`.
pub async fn find_same_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    vat_return_id: i64,
    sha256: &str,
) -> Result<Option<VatReturnDocumentRecord>, DbError> {
    sqlx::query_as::<_, VatReturnDocumentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES_PIECES} FROM vat_return_documents \
         WHERE company_id = ? AND vat_return_id = ? AND sha256 = ?"
    )))
    .bind(company_id)
    .bind(vat_return_id)
    .bind(sha256)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Les pièces d'un décompte de la société, triées par `uploaded_at` puis `id`
/// croissants ; vide pour un décompte d'une autre société.
pub async fn list_by_return<'a, A>(
    acq: A,
    company_id: i64,
    vat_return_id: i64,
) -> Result<Vec<VatReturnDocumentRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnDocumentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES_PIECES} FROM vat_return_documents \
         WHERE company_id = ? AND vat_return_id = ? ORDER BY uploaded_at, id"
    )))
    .bind(company_id)
    .bind(vat_return_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// La pièce `id` du décompte `vat_return_id` de la société, ou `None` (la
/// requête filtre les trois identifiants).
pub async fn find_scoped<'a, A>(
    acq: A,
    company_id: i64,
    vat_return_id: i64,
    id: i64,
) -> Result<Option<VatReturnDocumentRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnDocumentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES_PIECES} FROM vat_return_documents \
         WHERE company_id = ? AND vat_return_id = ? AND id = ?"
    )))
    .bind(company_id)
    .bind(vat_return_id)
    .bind(id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)
}
