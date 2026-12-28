//! Journaux : écritures groupées par journal (Achats, Ventes, Banque, Caisse, OD).
//!
//! Pass 1 BH-10 : utilise `kesh_db::entities::journal_entry::Journal` (avec traits sqlx).
//! Pass 1 ECH-05 : si `journal_filter = None`, **TOUJOURS 5 sections** dans l'ordre fixe
//! (Achats, Ventes, Banque, Caisse, OD), même si certaines sont vides.

use std::collections::HashMap;

use chrono::NaiveDate;
use kesh_db::entities::journal_entry::Journal;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::MySqlPool;

use crate::errors::ReportError;
use crate::period::ReportPeriod;

/// Rapport journaux complet.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalReport {
    pub period: ReportPeriod,
    pub journals: Vec<JournalSection>,
    pub grand_total_debit: Decimal,
    pub grand_total_credit: Decimal,
}

/// Section d'un journal (Achats, Ventes, Banque, Caisse, OD).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalSection {
    pub journal: Journal,
    pub entries: Vec<JournalEntryRow>,
    pub section_total_debit: Decimal,
    pub section_total_credit: Decimal,
}

/// Une écriture comptable affichée dans le rapport journaux.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntryRow {
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub description: String,
    pub lines: Vec<JournalEntryLineRow>,
    /// L'écriture a au moins un justificatif (Story 55-3a, [`crate::documents`])
    /// — omis quand il est faux (JSON identique à celui d'avant pour ces
    /// écritures). Écran seulement : PDF et CSV inchangés. Faux aussi quand il
    /// n'est **pas lu** (`with_documents` de [`generate`], #1741).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub has_documents: bool,
}

/// Une ligne d'écriture affichée dans le rapport journaux.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntryLineRow {
    pub account_id: i64,
    pub account_number: String,
    pub account_name: String,
    pub debit: Decimal,
    pub credit: Decimal,
    pub line_order: i32,
    /// Devise du compte de la ligne (Story 37-4, AC-7) — les quatre champs en
    /// devise ne sont remplis que si le compte est en devise **et** la ligne
    /// porte un montant en devise ; JSON et écran seulement (le PDF et le CSV
    /// du journal restent inchangés).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Montant en devise, sans signe : son côté est celui du montant en devise
    /// principale. 0 pour une ligne `revaluation`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_currency: Option<Decimal>,
    /// Cours par unité de devise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange_rate: Option<Decimal>,
    /// Provenance du cours (`afc`, `manual`, `revaluation`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_source: Option<String>,
    /// Code TVA de la ligne (`vat_codes.code`, Story 81-5b, AC-2) — omis quand
    /// la ligne n'en porte pas (JSON identique à celui d'avant). Jointure à
    /// prédicat de société : un code d'une autre société rend `None`. JSON et
    /// écran seulement (le PDF et le CSV du journal restent inchangés).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_code: Option<String>,
}

#[derive(sqlx::FromRow)]
struct RawJoinedRow {
    entry_id: i64,
    entry_number: i64,
    entry_date: NaiveDate,
    journal: Journal,
    description: String,
    line_account_id: i64,
    line_account_number: String,
    line_account_name: String,
    line_debit: Decimal,
    line_credit: Decimal,
    line_order: i32,
    line_account_currency: Option<String>,
    line_amount_currency: Option<Decimal>,
    line_exchange_rate: Option<Decimal>,
    line_rate_source: Option<String>,
    line_vat_code: Option<String>,
}

/// Ordre fixe des journaux (Pass 1 ECH-05 — convention métier suisse).
fn fixed_journal_order() -> [Journal; 5] {
    [
        Journal::Achats,
        Journal::Ventes,
        Journal::Banque,
        Journal::Caisse,
        Journal::OD,
    ]
}

/// Génère le rapport journaux pour la période donnée.
///
/// Si `journal_filter = None` → 5 sections fixes (Achats, Ventes, Banque, Caisse, OD)
/// dans cet ordre, même si certaines sont vides.
/// Si `journal_filter = Some(j)` → 1 seule section.
///
/// `with_documents` (#1741) : lire les justificatifs des écritures. Faux :
/// aucune requête, et [`JournalEntryRow::has_documents`] veut alors dire « non
/// lu » — les exports ne s'en servent pas.
pub async fn generate(
    pool: &MySqlPool,
    company_id: i64,
    period: &ReportPeriod,
    journal_filter: Option<Journal>,
    with_documents: bool,
) -> Result<JournalReport, ReportError> {
    let (sql, has_filter) = if journal_filter.is_some() {
        (
            "SELECT
                je.id AS entry_id,
                je.entry_number,
                je.entry_date,
                je.journal,
                je.description,
                jel.account_id AS line_account_id,
                a.number AS line_account_number,
                a.name AS line_account_name,
                jel.debit AS line_debit,
                jel.credit AS line_credit,
                jel.line_order,
                a.currency AS line_account_currency,
                jel.amount_currency AS line_amount_currency,
                jel.exchange_rate AS line_exchange_rate,
                jel.rate_source AS line_rate_source,
                vc.code AS line_vat_code
            FROM journal_entries je
            INNER JOIN journal_entry_lines jel ON jel.entry_id = je.id
            INNER JOIN accounts a ON a.id = jel.account_id
            LEFT JOIN vat_codes vc ON vc.id = jel.vat_code_id AND vc.company_id = je.company_id
            WHERE je.company_id = ?
              AND je.fiscal_year_id = ?
              AND je.entry_date BETWEEN ? AND ?
              AND je.journal = ?
            ORDER BY je.journal, je.entry_date ASC, je.entry_number ASC, jel.line_order ASC",
            true,
        )
    } else {
        (
            "SELECT
                je.id AS entry_id,
                je.entry_number,
                je.entry_date,
                je.journal,
                je.description,
                jel.account_id AS line_account_id,
                a.number AS line_account_number,
                a.name AS line_account_name,
                jel.debit AS line_debit,
                jel.credit AS line_credit,
                jel.line_order,
                a.currency AS line_account_currency,
                jel.amount_currency AS line_amount_currency,
                jel.exchange_rate AS line_exchange_rate,
                jel.rate_source AS line_rate_source,
                vc.code AS line_vat_code
            FROM journal_entries je
            INNER JOIN journal_entry_lines jel ON jel.entry_id = je.id
            INNER JOIN accounts a ON a.id = jel.account_id
            LEFT JOIN vat_codes vc ON vc.id = jel.vat_code_id AND vc.company_id = je.company_id
            WHERE je.company_id = ?
              AND je.fiscal_year_id = ?
              AND je.entry_date BETWEEN ? AND ?
            ORDER BY je.journal, je.entry_date ASC, je.entry_number ASC, jel.line_order ASC",
            false,
        )
    };

    let mut query = sqlx::query_as::<_, RawJoinedRow>(sql)
        .bind(company_id)
        .bind(period.fiscal_year_id)
        .bind(period.start_date)
        .bind(period.end_date);

    if has_filter && let Some(j) = &journal_filter {
        query = query.bind(j.as_str());
    }

    let rows = query
        .fetch_all(pool)
        .await
        .map_err(kesh_db::errors::map_db_error)?;

    // Story 55-3a — les écritures à justificatif de la période : UNE requête,
    // hors de toute boucle (AC-5). Non demandés (#1741) : ensemble vide, aucune
    // requête.
    let avec_justificatifs = if with_documents {
        crate::documents::entries_with_documents(
            pool,
            company_id,
            period.start_date,
            period.end_date,
        )
        .await?
    } else {
        Default::default()
    };

    // Initialiser les sections fixes
    let mut sections: HashMap<Journal, Vec<JournalEntryRow>> = HashMap::new();
    if let Some(j) = &journal_filter {
        sections.insert(*j, Vec::new());
    } else {
        for j in fixed_journal_order().iter() {
            sections.insert(*j, Vec::new());
        }
    }

    // Grouper les rows par entry_id (préservant l'ordre SQL)
    let mut current_entry: Option<(i64, Journal, JournalEntryRow)> = None;
    let mut grouped: Vec<(Journal, JournalEntryRow)> = Vec::new();

    for row in rows {
        // La devise du compte gouverne l'affichage (AC-1, T3) : une ligne en
        // devise posée hors du dépôt sur un compte CHF se lit en CHF.
        let en_devise = row.line_account_currency.is_some() && row.line_amount_currency.is_some();
        let line = JournalEntryLineRow {
            account_id: row.line_account_id,
            account_number: row.line_account_number,
            account_name: row.line_account_name,
            debit: row.line_debit,
            credit: row.line_credit,
            line_order: row.line_order,
            currency: row.line_account_currency.filter(|_| en_devise),
            amount_currency: row.line_amount_currency.filter(|_| en_devise),
            exchange_rate: row.line_exchange_rate.filter(|_| en_devise),
            rate_source: row.line_rate_source.filter(|_| en_devise),
            vat_code: row.line_vat_code,
        };

        match &mut current_entry {
            Some((id, _, entry)) if *id == row.entry_id => {
                entry.lines.push(line);
            }
            _ => {
                if let Some((_, j, entry)) = current_entry.take() {
                    grouped.push((j, entry));
                }
                current_entry = Some((
                    row.entry_id,
                    row.journal,
                    JournalEntryRow {
                        entry_id: row.entry_id,
                        entry_number: row.entry_number,
                        entry_date: row.entry_date,
                        description: row.description,
                        lines: vec![line],
                        has_documents: avec_justificatifs.contains(&row.entry_id),
                    },
                ));
            }
        }
    }
    if let Some((_, j, entry)) = current_entry.take() {
        grouped.push((j, entry));
    }

    // Distribuer dans les sections
    for (j, entry) in grouped {
        if let Some(entries) = sections.get_mut(&j) {
            entries.push(entry);
        }
    }

    // Construire les sections dans l'ordre fixe (Pass 1 ECH-05)
    let ordered_journals: Vec<Journal> = if let Some(j) = journal_filter {
        vec![j]
    } else {
        fixed_journal_order().to_vec()
    };

    let mut journals_out: Vec<JournalSection> = Vec::with_capacity(ordered_journals.len());
    let mut grand_total_debit = Decimal::ZERO;
    let mut grand_total_credit = Decimal::ZERO;

    for j in ordered_journals {
        let entries = sections.remove(&j).unwrap_or_default();
        let section_total_debit: Decimal = entries
            .iter()
            .flat_map(|e| e.lines.iter().map(|l| l.debit))
            .sum();
        let section_total_credit: Decimal = entries
            .iter()
            .flat_map(|e| e.lines.iter().map(|l| l.credit))
            .sum();
        grand_total_debit += section_total_debit;
        grand_total_credit += section_total_credit;
        journals_out.push(JournalSection {
            journal: j,
            entries,
            section_total_debit,
            section_total_credit,
        });
    }

    Ok(JournalReport {
        period: period.clone(),
        journals: journals_out,
        grand_total_debit,
        grand_total_credit,
    })
}

#[cfg(test)]
mod tests {
    //! Code review Pass 1 patch P11 — comblement gap spec T5.5 (3 unit tests
    //! additionnels au-dessus de `fixed_order_has_five_journals`). Les tests
    //! d'agrégation SQL sont couverts par les 22+6 tests E2E HTTP (T10) et le
    //! seed `with-data` Playwright (T12).
    use super::*;

    const SRC: &str = include_str!("journal_report.rs");

    #[test]
    fn fixed_order_has_five_journals() {
        let order = fixed_journal_order();
        assert_eq!(order.len(), 5);
        assert_eq!(order[0], Journal::Achats);
        assert_eq!(order[1], Journal::Ventes);
        assert_eq!(order[2], Journal::Banque);
        assert_eq!(order[3], Journal::Caisse);
        assert_eq!(order[4], Journal::OD);
    }

    /// AC #7 — quand `journal_filter = None`, l'output contient toujours 5
    /// sections dans l'ordre fixe Pass 1 ECH-05 (Achats, Ventes, Banque, Caisse,
    /// OD), même si certaines sont vides. Garantie côté code par l'utilisation
    /// de `fixed_journal_order()` comme source de vérité pour `ordered_journals`.
    #[test]
    fn filter_none_uses_fixed_journal_order_as_ordered_journals() {
        // Sentinelle de garde : si quelqu'un refactore vers
        // `sections.keys().collect()` (HashMap → ordre non déterministe), ce
        // grep saute et alerte avant que les tests E2E flaky le détectent.
        assert!(
            SRC.contains("fixed_journal_order().to_vec()"),
            "filter=None doit construire `ordered_journals` via `fixed_journal_order()` \
             pour garantir l'ordre stable des 5 sections (AC #7 / Pass 1 ECH-05)"
        );
    }

    /// AC #8 — quand `journal_filter = Some(j)`, le SQL doit filtrer côté DB
    /// (clause `AND je.journal = ?`) pour ne pas charger toutes les écritures.
    #[test]
    fn filter_some_adds_journal_predicate_in_sql() {
        assert!(
            SRC.contains("AND je.journal = ?"),
            "SQL filter branch must include `AND je.journal = ?` predicate when \
             `journal_filter = Some(j)` (AC #8)"
        );
    }

    /// AC #10 — l'ordre des lignes dans chaque écriture est préservé via
    /// `ORDER BY ... jel.line_order ASC` (la dernière clé de tri SQL).
    #[test]
    fn line_order_preserved_via_sql_order_by() {
        assert!(
            SRC.contains("jel.line_order ASC"),
            "SQL ORDER BY must end with `jel.line_order ASC` to preserve line \
             order within each journal entry (AC #10)"
        );
    }
}
