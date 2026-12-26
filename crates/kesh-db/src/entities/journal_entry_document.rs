//! Entité `JournalEntryDocument` — une pièce jointe à une écriture (Story 41-3,
//! Epic 41, #235).

use chrono::{NaiveDate, NaiveDateTime};

/// Une pièce : un fichier du dossier des documents, nommé par son contenu, et
/// l'écriture qu'il justifie.
///
/// `journal_entry_id` à `None` : l'écriture a disparu, la pièce est **à
/// rattacher**. Les trois champs `former_entry_…` gardent alors le numéro, la
/// date et le libellé que l'écriture portait à sa suppression ; ils sont `None`
/// tant que la pièce est jointe. Le dépôt tient cette règle, aucun `CHECK` ne la
/// porte.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct JournalEntryDocument {
    pub id: i64,
    pub company_id: i64,
    pub journal_entry_id: Option<i64>,
    /// `<sha256>.<ext>`, relatif au dossier des documents.
    pub storage_path: String,
    pub original_filename: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub uploaded_at: NaiveDateTime,
    pub uploaded_by: i64,
    pub former_entry_number: Option<i64>,
    pub former_entry_date: Option<NaiveDate>,
    pub former_entry_description: Option<String>,
}
