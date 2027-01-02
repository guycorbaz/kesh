//! Les justificatifs d'une écriture (Story 55-3a, #1607) — ce qui la justifie :
//! le PDF d'une facture client, celui d'un avoir, le document d'une facture
//! fournisseur, les pièces du dépôt d'un décompte de TVA (Story tva4b-2), les
//! pièces jointes à l'écriture elle-même (Story 41-4b).
//!
//! Un justificatif se rattache à une écriture par **neuf** chemins, d'où les
//! neuf branches d'une seule union, définie **une fois** ici ([`union_des_rattachements`]) et lue par deux
//! fonctions :
//!
//! - [`entries_with_documents`] — l'ensemble des écritures d'une période qui ont
//!   au moins un justificatif : **au plus une** requête par rapport (journal,
//!   grand livre — lu pour l'écran seul, #1741), aucune requête par écriture ni par compte, aucune liste `IN` ;
//! - [`documents_of_entry`] — la liste des justificatifs d'une écriture, lue au
//!   clic par `GET /api/v1/journal-entries/{id}/documents`.
//!
//! Le même constructeur garantit que le booléen `hasDocuments` du rapport,
//! quand le rapport le lit, est vrai **si et seulement si** la liste de
//! l'écriture est non vide.
//!
//! # Les règles de rattachement
//!
//! | Branche | Colonne | Règle |
//! |---|---|---|
//! | facture de vente | `invoices.journal_entry_id` | validée, ou annulée **et** figée |
//! | facture réglée | `invoice_settlements.journal_entry_id` → `invoice_id` | même règle que la facture |
//! | avoir | `credit_notes.journal_entry_id` | non brouillon |
//! | document fournisseur (achat) | `supplier_invoices.purchase_journal_entry_id` ← `imported_supplier_invoices` | document `completed` |
//! | document fournisseur (règlement) | `supplier_invoices.settlement_journal_entry_id` ← idem | idem ; tous les documents d'un règlement groupé |
//! | pièce du dépôt (tva4b-2) | `vat_returns.settlement_entry_id` ← `vat_return_documents` | tout genre de pièce, tout statut du décompte ; les pièces de **cette** version seulement |
//! | pièce jointe (41-4b) | `journal_entry_documents.journal_entry_id` | toute pièce rattachée ; une pièce à rattacher (`NULL`) n'est le justificatif d'aucune écriture |
//! | facture client d'une transition de TVA | `audit_log.details_json` → `entries[]` (`journalEntryId`, `pieceId`) | même règle que la facture |
//! | document fournisseur d'une transition de TVA | idem ← `imported_supplier_invoices` | document `completed` |
//!
//! L'écriture de décompte montre les pièces du décompte qui la désigne (C-2-6) :
//! celle d'une version remplacée garde les siennes, celle du rectificatif ne
//! montre pas les pièces de la version qu'il remplace. Une écriture de décompte
//! **annulée** et sa contre-passation n'ont pas de pièce **du dépôt** (le lien
//! est remis à `NULL`, C-2-7).
//!
//! L'écriture d'une **transition de TVA** (convenu ↔ reçu, Story 87-3a) n'a de
//! lien vers sa facture que dans la trace `vat_transition.posted` du journal
//! d'audit : les deux dernières branches la lisent comme
//! [`kesh_db::repositories::vat_mode_transitions::ecritures_de_transition`] —
//! toute écriture nommée, contre-passée ou non. Sa contre-passation, que la
//! trace ne nomme pas, n'a pas de justificatif, comme celle d'une facture. Une
//! trace d'une autre forme (`entries` absent, d'un autre type, incomplet) ne
//! rattache rien et ne fait pas échouer la lecture. Une sauvegarde restaurée
//! remplace les écritures sans remplacer le journal d'audit : l'écriture nommée
//! ne compte, ici comme au dépôt, que si son numéro et sa date sont ceux de la
//! trace (à défaut, si elle a la forme d'une correction du 1er janvier). Même lecture que le dépôt
//! pour les traces que Kesh écrit (identifiants entiers, genres exacts) ; pour
//! une trace posée autrement, le SQL est un peu plus tolérant (un identifiant en
//! chaîne, une casse du genre) et refuse un JSON trop imbriqué.
//!
//! Pièce revenue en **brouillon** après la contre-passation de sa transition :
//! la facture client n'est plus montrée (règle du statut), le document de la
//! facture fournisseur l'est encore (seul son propre statut compte). Une pièce
//! supprimée ne montre rien.
//!
//! Une facture **annulée jamais figée** n'a pas de PDF : pas de justificatif.
//! Une facture **validée non figée** en est un : l'écran la signale « PDF pas
//! encore émis », sans la lire (D12 : afficher n'est pas figer) — d'où
//! [`PdfStatus`], lu dans la même requête (`pdf_storage_path IS NOT NULL`, la
//! règle d'`is_frozen` de `kesh-api`, puis `pdf_origin`).
//!
//! Le fournisseur suit deux branches plutôt qu'un `OR` : chacune garde l'index
//! de sa colonne.
//!
//! ⚠️ **Filtre de société sur chaque table de chaque branche** (défense en
//! profondeur, KF-002) : les clés étrangères ne visent que l'écriture, si bien
//! que le schéma admet une ligne d'une société qui pointe l'écriture d'une
//! autre.
//!
//! ⚠️ **Écart assumé avec le détail d'une écriture** : un règlement fournisseur
//! groupé rend ici **tous** ses documents ; le détail
//! (`find_source_document_of_entry`, `LIMIT 1`) n'en montre qu'un.

use std::collections::{BTreeMap, HashSet};

use chrono::NaiveDate;
use kesh_core::accounting::vat_mode_transition::GenrePiece;
use kesh_db::repositories::vat_mode_transitions::{
    ACTION_TRANSITION, ENTITE_TRANSITION, FORME_D_UNE_CORRECTION,
};
use serde::Serialize;
use sqlx::MySqlPool;

use crate::errors::ReportError;

/// Le genre d'un justificatif ; l'ordre de déclaration est l'ordre
/// d'affichage (facture, avoir, document fournisseur, pièce du dépôt d'un
/// décompte de TVA, pièce jointe à l'écriture).
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "camelCase")]
pub enum EntryDocumentKind {
    /// PDF d'une facture client (`GET /api/v1/invoices/{id}/pdf`).
    Invoice,
    /// PDF d'un avoir (`GET /api/v1/credit-notes/{id}/pdf`).
    CreditNote,
    /// Document importé d'une facture fournisseur
    /// (`GET /api/v1/supplier-invoices/{id}/source-document`).
    SupplierDocument,
    /// Pièce du dépôt d'un décompte de TVA, justificatif de son écriture de
    /// décompte (Story tva4b-2 ;
    /// `GET /api/v1/vat-returns/{vatReturnId}/documents/{id}`).
    VatReturnDocument,
    /// Pièce jointe à l'écriture (Story 41-4b ;
    /// `GET /api/v1/journal-entry-documents/{id}`).
    EntryDocument,
}

impl EntryDocumentKind {
    /// Le code de la colonne `kind` de l'union (voir [`union_des_rattachements`]).
    fn depuis_code(code: i64) -> Result<Self, ReportError> {
        match code {
            0 => Ok(Self::Invoice),
            1 => Ok(Self::CreditNote),
            2 => Ok(Self::SupplierDocument),
            3 => Ok(Self::VatReturnDocument),
            4 => Ok(Self::EntryDocument),
            autre => Err(ReportError::CorruptData(format!(
                "genre de justificatif inconnu : {autre}"
            ))),
        }
    }
}

/// L'état du PDF d'une facture, à la lecture de la liste.
///
/// Énumération **ouverte** : l'epic « PDF marqués » (aperçu) pourra y ajouter une
/// valeur ; un client ne lit le PDF d'une facture que pour `frozen`.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PdfStatus {
    /// PDF émis, figé : `GET /invoices/{id}/pdf` le sert sans rien écrire.
    Frozen,
    /// Pas de PDF figé : `GET /invoices/{id}/pdf` le **figerait**, sauf avec
    /// `?freeze=false`, qui refuse ; l'écran
    /// affiche « PDF pas encore émis », sans rien lire.
    NotFrozen,
    /// Facture émise hors de Kesh, sans son original (Story 115-3a, #1609) :
    /// Kesh ne rend jamais ce PDF, `GET /invoices/{id}/pdf` refuse.
    Missing,
}

/// Un justificatif d'une écriture.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EntryDocument {
    /// `invoice` | `creditNote` | `supplierDocument` | `vatReturnDocument` |
    /// `entryDocument`.
    pub kind: EntryDocumentKind,
    /// Identifiant pour la route de lecture : facture, avoir, facture
    /// fournisseur, pièce du dépôt, pièce jointe.
    pub id: i64,
    /// Numéro : facture, avoir ; numéro interne de la facture fournisseur, à
    /// défaut le sien ; `null` pour une pièce du dépôt (elle n'en a pas, C-2-9)
    /// et pour une pièce jointe.
    pub number: Option<String>,
    /// Nom du fichier importé (document fournisseur), nom d'origine de la pièce
    /// du dépôt ou de la pièce jointe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// État du PDF d'une facture (facture seulement) : `frozen`, `notFrozen`
    /// ou `missing`.
    /// Il vaut **à la lecture de la liste**.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pdf_status: Option<PdfStatus>,
    /// Le décompte de la pièce, pour sa route de lecture (pièce du dépôt
    /// seulement).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_return_id: Option<i64>,
    /// Le genre de la pièce : `xml_sent` | `portal_pdf` | `other` (pièce du
    /// dépôt seulement ; à ne pas confondre avec `kind`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_kind: Option<String>,
}

/// Le filtre d'écritures d'une union : ce qui varie entre les deux lectures.
#[derive(Debug, Clone, Copy)]
enum FiltreEcritures {
    /// Les écritures datées dans `[from, to]` (index
    /// `idx_journal_entries_company_date`).
    Periode(NaiveDate, NaiveDate),
    /// Une seule écriture.
    Ecriture(i64),
}

impl FiltreEcritures {
    /// Le prédicat SQL sur `je`, ses paramètres liés par [`lier`].
    fn predicat(self) -> &'static str {
        match self {
            Self::Periode(..) => "je.entry_date BETWEEN ? AND ?",
            Self::Ecriture(_) => "je.id = ?",
        }
    }
}

/// Une ligne de l'union.
#[derive(Debug, sqlx::FromRow)]
struct LigneUnion {
    entry_id: i64,
    kind: i64,
    doc_id: i64,
    number: Option<String>,
    file_name: Option<String>,
    /// `1` figée, `0` non figée, `2` original manquant ; `NULL` hors facture.
    frozen: Option<i64>,
    /// Le décompte de la pièce ; `NULL` hors pièce du dépôt.
    parent_id: Option<i64>,
    /// Le genre de la pièce ; `NULL` hors pièce du dépôt.
    piece_kind: Option<String>,
}

/// Règle d'une facture justificative : validée, ou annulée **et** figée (une
/// facture annulée jamais figée n'a pas de PDF).
const REGLE_FACTURE: &str =
    "(i.status = 'validated' OR (i.status = 'cancelled' AND i.pdf_storage_path IS NOT NULL))";

/// Les neuf branches de l'union, chacune jointe à `journal_entries`, bornée par
/// `je.company_id = ?` et par `filtre`, avec le filtre de société sur **chaque**
/// table. Colonnes : `entry_id`, `kind` (0 facture, 1 avoir, 2 document
/// fournisseur, 3 pièce du dépôt, 4 pièce jointe), `doc_id`, `number`, `file_name`, `frozen`,
/// `parent_id` et `piece_kind` (le décompte et le genre de la pièce, `NULL`
/// hors de la sixième branche).
///
/// Le texte vide d'une branche porte le jeu et la collation des colonnes en face : sans
/// elle, `CAST(NULL AS CHAR)` prend celle de la session, et l'union est refusée
/// (« Illegal mix of collations ») quand les deux diffèrent (#1385).
///
/// Paramètres, par branche et dans l'ordre : la société, puis ceux du filtre
/// ([`lier`]).
fn union_des_rattachements(filtre: FiltreEcritures) -> String {
    let p = filtre.predicat();
    let hors_piece = "CAST(NULL AS SIGNED) AS parent_id, CAST(NULL AS CHAR(16) CHARACTER SET utf8mb4) COLLATE utf8mb4_unicode_ci AS piece_kind";
    let colonnes_facture = format!(
        "je.id AS entry_id, CAST(0 AS SIGNED) AS kind, i.id AS doc_id, \
         i.invoice_number AS number, CAST(NULL AS CHAR(255) CHARACTER SET utf8mb4) COLLATE utf8mb4_unicode_ci AS file_name, \
         CAST(CASE WHEN i.pdf_storage_path IS NOT NULL THEN 1 \
                   WHEN i.pdf_origin = 'external' THEN 2 ELSE 0 END AS SIGNED) AS frozen, \
         {hors_piece}"
    );
    let colonnes_fournisseur = format!(
        "je.id AS entry_id, CAST(2 AS SIGNED) AS kind, si.id AS doc_id, \
         COALESCE(si.internal_number, si.supplier_invoice_number) AS number, \
         isi.original_filename AS file_name, CAST(NULL AS SIGNED) AS frozen, {hors_piece}"
    );
    let fournisseur = |colonne: &str| {
        format!(
            "SELECT {colonnes_fournisseur} \
             FROM supplier_invoices si \
             JOIN journal_entries je ON je.id = si.{colonne} \
             JOIN imported_supplier_invoices isi ON isi.supplier_invoice_id = si.id \
             WHERE je.company_id = ? AND {p} \
               AND si.company_id = je.company_id \
               AND isi.company_id = je.company_id \
               AND isi.status = 'completed'"
        )
    };
    // Les écritures nommées par les traces d'une transition de TVA, leur pièce du
    // genre `genre`. `STRAIGHT_JOIN` impose l'ordre : les traces d'abord, par
    // l'index `(entity_type, entity_id)` — quelques lignes, une par année
    // confirmée —, puis leurs entrées, puis l'écriture et la pièce
    // par leur clé.
    let transition = |genre: GenrePiece| {
        format!(
            "audit_log al \
             STRAIGHT_JOIN JSON_TABLE( \
                 CASE WHEN JSON_VALID(al.details_json) THEN al.details_json END, \
                 '$.entries[*]' COLUMNS ( \
                     entry_id BIGINT PATH '$.journalEntryId' NULL ON EMPTY NULL ON ERROR, \
                     genre VARCHAR(32) PATH '$.pieceKind' NULL ON EMPTY NULL ON ERROR, \
                     piece_id BIGINT PATH '$.pieceId' NULL ON EMPTY NULL ON ERROR, \
                     numero BIGINT PATH '$.entryNumber' NULL ON EMPTY NULL ON ERROR, \
                     jour DATE PATH '$.entryDate' NULL ON EMPTY NULL ON ERROR \
                 )) vt \
             STRAIGHT_JOIN journal_entries je ON je.id = vt.entry_id \
                 AND al.company_id = je.company_id \
                 AND ((je.entry_number = vt.numero AND je.entry_date = vt.jour) \
                      OR ((vt.numero IS NULL OR vt.jour IS NULL) \
                          AND je.entry_date = MAKEDATE(al.entity_id, 1) \
                          AND {FORME_D_UNE_CORRECTION})) \
                 AND al.entity_type = '{ENTITE_TRANSITION}' \
                 AND al.action = '{ACTION_TRANSITION}' \
                 AND vt.genre = '{}'",
            genre.as_str()
        )
    };
    [
        // 1. La facture de vente.
        format!(
            "SELECT {colonnes_facture} \
             FROM invoices i \
             JOIN journal_entries je ON je.id = i.journal_entry_id \
             WHERE je.company_id = ? AND {p} \
               AND i.company_id = je.company_id \
               AND {REGLE_FACTURE}"
        ),
        // 2. La facture réglée (règlement simple ou groupé, tout type).
        format!(
            "SELECT {colonnes_facture} \
             FROM invoice_settlements s \
             JOIN journal_entries je ON je.id = s.journal_entry_id \
             JOIN invoices i ON i.id = s.invoice_id \
             WHERE je.company_id = ? AND {p} \
               AND s.company_id = je.company_id \
               AND i.company_id = je.company_id \
               AND {REGLE_FACTURE}"
        ),
        // 3. L'avoir (un brouillon n'est pas une pièce comptable).
        format!(
            "SELECT je.id AS entry_id, CAST(1 AS SIGNED) AS kind, cn.id AS doc_id, \
                    cn.credit_note_number AS number, CAST(NULL AS CHAR(255) CHARACTER SET utf8mb4) COLLATE utf8mb4_unicode_ci AS file_name, \
                    CAST(NULL AS SIGNED) AS frozen, {hors_piece} \
             FROM credit_notes cn \
             JOIN journal_entries je ON je.id = cn.journal_entry_id \
             WHERE je.company_id = ? AND {p} \
               AND cn.company_id = je.company_id \
               AND cn.status <> 'draft'"
        ),
        // 4. et 5. Le document fournisseur, par l'achat puis par le règlement.
        fournisseur("purchase_journal_entry_id"),
        fournisseur("settlement_journal_entry_id"),
        // 6. Les pièces du dépôt, justificatifs de l'écriture de décompte
        //    (Story tva4b-2) : celles du décompte qui la désigne, tout genre.
        format!(
            "SELECT je.id AS entry_id, CAST(3 AS SIGNED) AS kind, vrd.id AS doc_id, \
                    CAST(NULL AS CHAR(255) CHARACTER SET utf8mb4) COLLATE utf8mb4_unicode_ci AS number, vrd.original_filename AS file_name, \
                    CAST(NULL AS SIGNED) AS frozen, vr.id AS parent_id, \
                    vrd.kind AS piece_kind \
             FROM vat_returns vr \
             JOIN journal_entries je ON je.id = vr.settlement_entry_id \
             JOIN vat_return_documents vrd ON vrd.vat_return_id = vr.id \
             WHERE je.company_id = ? AND {p} \
               AND vr.company_id = je.company_id \
               AND vrd.company_id = je.company_id"
        ),
        // 7. Les pièces jointes à l'écriture (Story 41-4b) ; une pièce à
        //    rattacher (`journal_entry_id` nul) n'est jointe à aucune.
        format!(
            "SELECT je.id AS entry_id, CAST(4 AS SIGNED) AS kind, jed.id AS doc_id, \
                    CAST(NULL AS CHAR(255) CHARACTER SET utf8mb4) COLLATE utf8mb4_unicode_ci AS number, jed.original_filename AS file_name, \
                    CAST(NULL AS SIGNED) AS frozen, {hors_piece} \
             FROM journal_entry_documents jed \
             JOIN journal_entries je ON je.id = jed.journal_entry_id \
             WHERE je.company_id = ? AND {p} \
               AND jed.company_id = je.company_id"
        ),
        // 8. La facture client d'une transition de TVA (art. 106 OTVA).
        format!(
            "SELECT {colonnes_facture} \
             FROM {} \
             STRAIGHT_JOIN invoices i ON i.id = vt.piece_id \
             WHERE je.company_id = ? AND {p} \
               AND i.company_id = je.company_id \
               AND {REGLE_FACTURE}",
            transition(GenrePiece::Facture)
        ),
        // 9. Le document de la facture fournisseur d'une transition de TVA.
        format!(
            "SELECT {colonnes_fournisseur} \
             FROM {} \
             STRAIGHT_JOIN supplier_invoices si ON si.id = vt.piece_id \
             STRAIGHT_JOIN imported_supplier_invoices isi ON isi.supplier_invoice_id = si.id \
             WHERE je.company_id = ? AND {p} \
               AND si.company_id = je.company_id \
               AND isi.company_id = je.company_id \
               AND isi.status = 'completed'",
            transition(GenrePiece::FactureFournisseur)
        ),
    ]
    .join(" UNION ALL ")
}

/// Le nombre de branches de [`union_des_rattachements`] : les paramètres se
/// lient une fois par branche.
const BRANCHES: usize = 9;

/// Lie les paramètres de l'union : pour chaque branche, la société puis le
/// filtre.
fn lier<'q, O>(
    mut requete: sqlx::query::QueryAs<'q, sqlx::MySql, O, sqlx::mysql::MySqlArguments>,
    company_id: i64,
    filtre: FiltreEcritures,
) -> sqlx::query::QueryAs<'q, sqlx::MySql, O, sqlx::mysql::MySqlArguments> {
    for _ in 0..BRANCHES {
        requete = requete.bind(company_id);
        requete = match filtre {
            FiltreEcritures::Periode(from, to) => requete.bind(from).bind(to),
            FiltreEcritures::Ecriture(id) => requete.bind(id),
        };
    }
    requete
}

/// Les écritures de la société datées dans `[from, to]` qui ont **au moins un**
/// justificatif — **une** requête, quelle que soit la taille de la période.
///
/// Appelée au plus une fois par `journal_report::generate` et une fois par
/// `general_ledger::generate`, hors de toute boucle et seulement si le rapport
/// lit les justificatifs ; l'ensemble est lu ensuite (`contains`).
pub async fn entries_with_documents(
    pool: &MySqlPool,
    company_id: i64,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<HashSet<i64>, ReportError> {
    let filtre = FiltreEcritures::Periode(from, to);
    let sql = format!(
        "SELECT DISTINCT d.entry_id FROM ({}) AS d",
        union_des_rattachements(filtre)
    );
    let ids: Vec<(i64,)> = lier(
        sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str())),
        company_id,
        filtre,
    )
    .fetch_all(pool)
    .await
    .map_err(kesh_db::errors::map_db_error)?;
    Ok(ids.into_iter().map(|(id,)| id).collect())
}

/// Les justificatifs de l'écriture `entry_id` de la société, **dédoublonnés**
/// par `(genre, identifiant)` et **triés** (genre, puis identifiant) ; vide si
/// elle n'en a aucun, ou si elle n'est pas de la société.
///
/// Ne lit que la base : aucun PDF n'est lu ni figé. `pdf_status` vaut à la
/// lecture.
pub async fn documents_of_entry(
    pool: &MySqlPool,
    company_id: i64,
    entry_id: i64,
) -> Result<Vec<EntryDocument>, ReportError> {
    let filtre = FiltreEcritures::Ecriture(entry_id);
    let sql = union_des_rattachements(filtre);
    let lignes: Vec<LigneUnion> = lier(
        sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str())),
        company_id,
        filtre,
    )
    .fetch_all(pool)
    .await
    .map_err(kesh_db::errors::map_db_error)?;

    let mut uniques: BTreeMap<(EntryDocumentKind, i64), EntryDocument> = BTreeMap::new();
    for l in lignes {
        debug_assert_eq!(l.entry_id, entry_id);
        let kind = EntryDocumentKind::depuis_code(l.kind)?;
        let pdf_status = match (kind, l.frozen) {
            (EntryDocumentKind::Invoice, Some(1)) => Some(PdfStatus::Frozen),
            (EntryDocumentKind::Invoice, Some(2)) => Some(PdfStatus::Missing),
            (EntryDocumentKind::Invoice, _) => Some(PdfStatus::NotFrozen),
            _ => None,
        };
        let (vat_return_id, document_kind) = match kind {
            EntryDocumentKind::VatReturnDocument => (l.parent_id, l.piece_kind),
            _ => (None, None),
        };
        uniques
            .entry((kind, l.doc_id))
            .or_insert_with(|| EntryDocument {
                kind,
                id: l.doc_id,
                number: l.number,
                file_name: l.file_name,
                pdf_status,
                vat_return_id,
                document_kind,
            });
    }
    Ok(uniques.into_values().collect())
}

#[cfg(test)]
mod tests {
    //! Gardes de construction de l'union ; les appels réels vivent dans
    //! `tests/documents.rs` (AC-5 : aucun appel d'`entries_with_documents` dans
    //! `src/` hors des deux rapports).
    use super::*;

    /// Chaque branche lie la société puis son filtre : autant de `?` que
    /// `BRANCHES` × (1 + paramètres du filtre).
    #[test]
    fn l_union_a_autant_de_parametres_que_lier_en_pose() {
        let jour = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let periode = union_des_rattachements(FiltreEcritures::Periode(jour, jour));
        assert_eq!(periode.matches('?').count(), BRANCHES * 3);
        let ecriture = union_des_rattachements(FiltreEcritures::Ecriture(1));
        assert_eq!(ecriture.matches('?').count(), BRANCHES * 2);
        assert_eq!(ecriture.matches(" UNION ALL ").count(), BRANCHES - 1);
    }

    /// Le filtre de société de chaque table de chaque branche (KF-002).
    #[test]
    fn chaque_table_porte_le_filtre_de_societe() {
        let sql = union_des_rattachements(FiltreEcritures::Ecriture(1));
        for filtre in [
            "i.company_id = je.company_id",
            "s.company_id = je.company_id",
            "cn.company_id = je.company_id",
            "si.company_id = je.company_id",
            "isi.company_id = je.company_id",
            "vr.company_id = je.company_id",
            "vrd.company_id = je.company_id",
            "jed.company_id = je.company_id",
            "al.company_id = je.company_id",
        ] {
            assert!(sql.contains(filtre), "{filtre} absent");
        }
        // Les tables que plusieurs branches lisent : le filtre dans chacune.
        for (filtre, n) in [
            (" i.company_id = je.company_id", 3),
            (" si.company_id = je.company_id", 3),
            (" isi.company_id = je.company_id", 3),
            (" al.company_id = je.company_id", 2),
        ] {
            assert_eq!(sql.matches(filtre).count(), n, "{filtre}");
        }
        assert_eq!(sql.matches("WHERE je.company_id = ?").count(), BRANCHES);
    }

    #[test]
    fn genres_dans_l_ordre_d_affichage() {
        assert!(EntryDocumentKind::Invoice < EntryDocumentKind::CreditNote);
        assert!(EntryDocumentKind::CreditNote < EntryDocumentKind::SupplierDocument);
        assert!(EntryDocumentKind::SupplierDocument < EntryDocumentKind::VatReturnDocument);
        assert!(EntryDocumentKind::VatReturnDocument < EntryDocumentKind::EntryDocument);
        assert_eq!(
            EntryDocumentKind::depuis_code(3).unwrap(),
            EntryDocumentKind::VatReturnDocument
        );
        assert_eq!(
            EntryDocumentKind::depuis_code(4).unwrap(),
            EntryDocumentKind::EntryDocument
        );
        assert!(EntryDocumentKind::depuis_code(5).is_err());
        assert_eq!(
            serde_json::to_value(EntryDocumentKind::EntryDocument).unwrap(),
            "entryDocument"
        );
        assert_eq!(
            serde_json::to_value(EntryDocumentKind::VatReturnDocument).unwrap(),
            "vatReturnDocument"
        );
    }
}
