//! Repository `journal_entry_documents` — les pièces jointes aux écritures
//! (Story 41-3, Epic 41, #235).
//!
//! Une pièce **survit à l'écriture** qu'elle justifiait : [`detach_in_tx`],
//! appelée par `journal_entries::delete_in_tx` avant le `DELETE`, la détache et
//! recopie le numéro, la date et le libellé de l'écriture. La clé étrangère
//! (`ON DELETE SET NULL`) détacherait aussi, mais sans ce contexte.
//!
//! **Multi-tenant** : toute fonction filtre `company_id`.
//!
//! **Société de l'écriture** : la base n'impose pas qu'une pièce et son écriture
//! soient de la même société. [`insert_in_tx`] et [`attach_in_tx`] le vérifient
//! sous le verrou de l'écriture ([`lock_entry_in_tx`]) : une ligne qui les
//! mêlerait échapperait à [`detach_in_tx`] et sortirait dans l'export d'une autre
//! société (Story 41-4a).
//!
//! **Ordre des verrous** (Epic 41) : l'écriture, son exercice et les postérieurs
//! ([`lock_entry_in_tx`]), ses lignes, les faits des gels, puis la pièce, **en
//! dernier**.
//!
//! **Horloge** : `uploaded_at` est passé par l'appelant (horloge injectable de
//! l'API), jamais le défaut SQL `CURRENT_TIMESTAMP(3)`, qui ne sert qu'aux
//! insertions directes des tests.

use chrono::{NaiveDate, NaiveDateTime};
use sqlx::{MySql, MySqlConnection, MySqlPool, Transaction};

use crate::entities::JournalEntry;
use crate::entities::journal_entry_document::JournalEntryDocument;
use crate::errors::{DbError, map_db_error};
use crate::repositories::fiscal_years;
use crate::repositories::journal_entries::Lecture;

/// Les colonnes de [`JournalEntryDocument`], dans l'ordre de la table.
const COLONNES: &str = "id, company_id, journal_entry_id, storage_path, original_filename, \
     size_bytes, sha256, uploaded_at, uploaded_by, former_entry_number, former_entry_date, \
     former_entry_description";

/// Une pièce à joindre : tout ce que la ligne porte, `uploaded_at` compris. Les
/// champs `former_entry_…` naissent vides.
#[derive(Debug, Clone)]
pub struct NewJournalEntryDocument<'a> {
    pub company_id: i64,
    pub journal_entry_id: i64,
    /// `<sha256>.<ext>`, relatif au dossier des documents.
    pub storage_path: &'a str,
    pub original_filename: &'a str,
    pub size_bytes: i64,
    pub sha256: &'a str,
    /// L'instant de l'horloge injectable de l'appelant, en UTC naïf.
    pub uploaded_at: NaiveDateTime,
    pub uploaded_by: i64,
}

/// Verrouille l'écriture `entry_id` de la société, **son exercice**, puis les
/// exercices postérieurs (`FOR UPDATE`) : `false` si l'écriture n'existe pas,
/// ou est d'une autre société.
///
/// **Premier acte** de tout geste sur une pièce attachée : une écriture qui se
/// supprime au même moment est attendue, puis vue disparue. Aucune lecture
/// ordinaire ne la précède dans la transaction, qui lirait sinon une image
/// prise avant l'attente.
///
/// L'ordre est celui de la suppression (`journal_entries::delete_in_tx`) et de
/// la modification : écriture, exercice, exercices postérieurs, et seulement
/// ensuite les lignes. La création tient l'exercice puis insère ses lignes :
/// lire les lignes avant lui tiendrait, pour la **dernière** écriture,
/// l'intervalle où elle insère, et les deux s'attendraient.
///
/// Restent des cycles hérités, les mêmes qu'à la suppression, défendus par le
/// rejeu des deux côtés : les gestes qui tiennent l'exercice **avant** une
/// écriture existante (dépôt d'un décompte de TVA, dévalidation d'une facture
/// fournisseur annulée, règlement).
pub async fn lock_entry_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entry_id: i64,
) -> Result<bool, DbError> {
    let debut: Option<NaiveDate> = sqlx::query_scalar(
        "SELECT fy.start_date FROM journal_entries je \
         JOIN fiscal_years fy ON fy.id = je.fiscal_year_id \
         WHERE je.id = ? AND je.company_id = ? FOR UPDATE",
    )
    .bind(entry_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let Some(debut) = debut else {
        return Ok(false);
    };
    fiscal_years::find_later_closed_in_tx(tx, company_id, debut).await?;
    Ok(true)
}

/// Insère une pièce et la relit. L'écriture est verrouillée et sa société
/// contrôlée ici même : inconnue ou d'une autre société, `NotFound`, rien n'est
/// écrit. Une pièce de même empreinte sur la même écriture rend
/// `UniqueConstraintViolation` (`UNIQUE (journal_entry_id, sha256)`) ;
/// l'instruction seule a échoué, la transaction peut continuer.
pub async fn insert_in_tx(
    tx: &mut Transaction<'_, MySql>,
    piece: &NewJournalEntryDocument<'_>,
) -> Result<JournalEntryDocument, DbError> {
    if !lock_entry_in_tx(tx, piece.company_id, piece.journal_entry_id).await? {
        return Err(DbError::NotFound);
    }
    let id = sqlx::query(
        "INSERT INTO journal_entry_documents (company_id, journal_entry_id, storage_path, \
         original_filename, size_bytes, sha256, uploaded_at, uploaded_by) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(piece.company_id)
    .bind(piece.journal_entry_id)
    .bind(piece.storage_path)
    .bind(piece.original_filename)
    .bind(piece.size_bytes)
    .bind(piece.sha256)
    .bind(piece.uploaded_at)
    .bind(piece.uploaded_by)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .last_insert_id() as i64;
    find_in_tx(tx, piece.company_id, id, Lecture::Verrouillante)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("pièce {id} introuvable après son insertion")))
}

/// Une pièce de la société, sans verrou.
pub async fn find_by_id(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<JournalEntryDocument>, DbError> {
    sqlx::query_as::<_, JournalEntryDocument>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM journal_entry_documents WHERE id = ? AND company_id = ?"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .map_err(map_db_error)
}

/// La fin d'une requête selon la lecture demandée : `FOR UPDATE`, ou rien.
fn verrou(lecture: Lecture) -> &'static str {
    match lecture {
        Lecture::Verrouillante => " FOR UPDATE",
        Lecture::Conseil => "",
    }
}

/// Une pièce de la société, dans la transaction. [`Lecture::Verrouillante`] :
/// l'état courant, tenu jusqu'à la fin — le dernier verrou d'un geste.
pub async fn find_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    lecture: Lecture,
) -> Result<Option<JournalEntryDocument>, DbError> {
    sqlx::query_as::<_, JournalEntryDocument>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM journal_entry_documents WHERE id = ? AND company_id = ?{}",
        verrou(lecture)
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// La pièce de l'écriture qui porte déjà ce contenu (`sha256`).
///
/// Sous le verrou de l'écriture, la lecture ordinaire ([`Lecture::Conseil`])
/// suffit, et ne pose aucun verrou d'intervalle qu'une insertion voisine
/// attendrait. [`Lecture::Verrouillante`] sert après une violation d'unicité :
/// l'image déjà prise ne montrerait pas la ligne en cause.
pub async fn find_same_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entry_id: i64,
    sha256: &str,
    lecture: Lecture,
) -> Result<Option<JournalEntryDocument>, DbError> {
    sqlx::query_as::<_, JournalEntryDocument>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM journal_entry_documents \
         WHERE company_id = ? AND journal_entry_id = ? AND sha256 = ?{}",
        verrou(lecture)
    )))
    .bind(company_id)
    .bind(entry_id)
    .bind(sha256)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Le nombre de pièces d'une écriture ; exact sous le verrou de l'écriture,
/// que prend tout geste qui en ajoute une.
pub async fn count_by_entry_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entry_id: i64,
) -> Result<i64, DbError> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_documents \
         WHERE company_id = ? AND journal_entry_id = ?",
    )
    .bind(company_id)
    .bind(entry_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Les pièces à rattacher d'une société (leur écriture a disparu), par `id`.
pub async fn list_unattached(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<Vec<JournalEntryDocument>, DbError> {
    sqlx::query_as::<_, JournalEntryDocument>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM journal_entry_documents \
         WHERE company_id = ? AND journal_entry_id IS NULL ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Rattache la pièce `id` à l'écriture `entry_id` et vide le contexte de
/// l'ancienne écriture. L'écriture est verrouillée et sa société contrôlée ici
/// même : inconnue ou d'une autre société, `NotFound`, rien n'est écrit ; de même
/// pour une pièce inconnue. Même contenu déjà sur l'écriture :
/// `UniqueConstraintViolation`, la transaction peut continuer.
///
/// ⚠️ « Encore à rattacher » n'est **pas** contrôlé ici : la règle tient à la
/// pièce que l'appelant a lue verrouillée ([`find_in_tx`]).
pub async fn attach_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    entry_id: i64,
) -> Result<JournalEntryDocument, DbError> {
    if !lock_entry_in_tx(tx, company_id, entry_id).await? {
        return Err(DbError::NotFound);
    }
    sqlx::query(
        "UPDATE journal_entry_documents \
         SET journal_entry_id = ?, former_entry_number = NULL, former_entry_date = NULL, \
             former_entry_description = NULL \
         WHERE id = ? AND company_id = ?",
    )
    .bind(entry_id)
    .bind(id)
    .bind(company_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    find_in_tx(tx, company_id, id, Lecture::Verrouillante)
        .await?
        .ok_or(DbError::NotFound)
}

/// Supprime la ligne d'une pièce ; `false` si elle n'existe pas. **Le fichier
/// reste** au dossier des documents : Kesh n'y efface rien.
pub async fn delete_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<bool, DbError> {
    Ok(
        sqlx::query("DELETE FROM journal_entry_documents WHERE id = ? AND company_id = ?")
            .bind(id)
            .bind(company_id)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?
            .rows_affected()
            == 1,
    )
}

/// Détache toutes les pièces d'une écriture qui va disparaître : elles passent
/// **à rattacher**, avec le numéro, la date et le libellé que `entry` porte.
/// Rend le nombre de pièces détachées ; `0` pour une écriture sans pièce, sans
/// rien écrire.
///
/// `entry` est l'écriture relue **sous son verrou** (`FOR UPDATE`), juste avant
/// sa suppression : c'est ce qui rend le contexte exact à cet instant, et ce
/// qui empêche une pièce d'arriver entre cet `UPDATE` et le `DELETE` (joindre
/// verrouille l'écriture d'abord).
pub async fn detach_in_tx(
    tx: &mut Transaction<'_, MySql>,
    entry: &JournalEntry,
) -> Result<u64, DbError> {
    Ok(sqlx::query(
        "UPDATE journal_entry_documents \
         SET journal_entry_id = NULL, former_entry_number = ?, former_entry_date = ?, \
             former_entry_description = ? \
         WHERE company_id = ? AND journal_entry_id = ?",
    )
    .bind(entry.entry_number)
    .bind(entry.entry_date)
    .bind(&entry.description)
    .bind(entry.company_id)
    .bind(entry.id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected())
}

/// Toutes les pièces d'une société, jointes et à rattacher, triées par `id`
/// (export CSV).
pub async fn list_all_by_company_on(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<Vec<JournalEntryDocument>, DbError> {
    sqlx::query_as::<_, JournalEntryDocument>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM journal_entry_documents WHERE company_id = ? ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(conn)
    .await
    .map_err(map_db_error)
}
