//! État d'une opération dans un relevé CSV (#2372).
//!
//! Colonne État réglée au profil, trois issues : un état **exécuté** s'importe,
//! un état **annulé, refusé ou en attente** est écarté et montré, tout autre
//! mot (ou une cellule vide) rend la ligne invalide. Kesh ne devine pas : ces
//! mots sont une hypothèse, aucun fichier réel n'a été vu.
//!
//! Colonne **non réglée** : [`UnreadStateWatch`] signale celles dont le titre
//! ressemble à un état et qui portent au moins un mot d'annulation, de refus ou
//! d'attente. Rien n'est écarté, comme avant.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::csv::parser::parse_amount;
use crate::csv::profile::{ColumnMapping, CsvProfile};
use crate::csv::unread::{UnreadColumnWatch, fold, title_words};
use crate::error::{CsvLineError, CsvLineErrorCode};
use crate::types::UnreadColumn;

/// Nombre maximal de lignes écartées **listées** ; toutes sont comptées.
pub const MAX_SET_ASIDE_ROWS: usize = 100;

/// Opérations exécutées, repliées par [`folded`]. Un mot douteux n'y entre pas :
/// inconnu, il bloque la ligne.
const DONE: [&str; 29] = [
    "completed",
    "complete",
    "booked",
    "executed",
    "settled",
    "posted",
    "termine",
    "terminee",
    "execute",
    "executee",
    "effectue",
    "effectuee",
    "comptabilise",
    "comptabilisee",
    "abgeschlossen",
    "ausgefuhrt",
    "ausgefuehrt",
    "durchgefuhrt",
    "durchgefuehrt",
    "gebucht",
    "verbucht",
    "completato",
    "completata",
    "eseguito",
    "eseguita",
    "effettuato",
    "effettuata",
    "contabilizzato",
    "contabilizzata",
];

/// Opérations annulées, refusées, expirées ou en attente, repliées de même.
const NOT_DONE: [&str; 33] = [
    "reverted",
    "pending",
    "declined",
    "failed",
    "cancelled",
    "canceled",
    "rejected",
    "expired",
    "annule",
    "annulee",
    "refuse",
    "refusee",
    "rejete",
    "rejetee",
    "echoue",
    "echouee",
    "expire",
    "expiree",
    "en attente",
    "storniert",
    "abgelehnt",
    "fehlgeschlagen",
    "ausstehend",
    "vorgemerkt",
    "abgelaufen",
    "annullato",
    "annullata",
    "rifiutato",
    "rifiutata",
    "scaduto",
    "scaduta",
    "in attesa",
    "in sospeso",
];

/// Une opération écartée, telle que le fichier l'écrit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetAsideRow {
    /// Numéro de ligne du CSV, ou rang de l'écriture dans un relevé CAMT.053, à
    /// partir de 1.
    pub line: usize,
    pub state: String,
    /// Texte de la cellule date ; `None` si elle est vide.
    pub date: Option<String>,
    /// La même date, si elle se lit au format du profil.
    pub booking_date: Option<NaiveDate>,
    /// Montant au signe du compte ; `None` s'il est vide ou illisible.
    pub amount: Option<Decimal>,
    pub details: String,
    /// Référence de l'opération, si le profil en lit une : avec la date et le
    /// montant, elle retrouve une transaction déjà importée.
    pub reference: Option<String>,
}

/// Les opérations écartées d'un relevé : les [`MAX_SET_ASIDE_ROWS`] premières lignes,
/// et le nombre des opérations.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetAsideRows {
    pub rows: Vec<SetAsideRow>,
    /// Les lignes d'un CSV, ou les écritures d'un CAMT.053 : un groupe compte pour une,
    /// même s'il a plusieurs lignes dans `rows`.
    pub total: usize,
    /// Des lignes manquent dans `rows`.
    pub truncated: bool,
}

impl SetAsideRows {
    pub fn is_empty(&self) -> bool {
        self.total == 0
    }

    /// Ajoute une opération, d'une ligne ou de plusieurs.
    pub(crate) fn push(&mut self, rows: Vec<SetAsideRow>) {
        self.total += 1;
        let room = MAX_SET_ASIDE_ROWS - self.rows.len();
        self.truncated |= rows.len() > room;
        self.rows.extend(rows.into_iter().take(room));
    }
}

/// Un mot qui dit une opération annulée, refusée ou en attente.
pub(crate) fn not_done(word: &str) -> bool {
    NOT_DONE.contains(&folded(word).as_str())
}

/// L'état tel que l'aperçu le montre : 255 octets au plus, sans couper un caractère.
pub(crate) fn shown_state(state: &str) -> String {
    state[..state.floor_char_boundary(255)].to_string()
}

/// Ce que l'état d'une ligne décide.
pub(super) enum RowState {
    Import,
    SetAside(SetAsideRow),
    Unknown(CsvLineError),
}

pub(super) fn row_state(record: &csv::StringRecord, line: usize, profile: &CsvProfile) -> RowState {
    let cm = &profile.column_mapping;
    let Some(column) = cm.state else {
        return RowState::Import;
    };
    // Une ligne qui n'atteint pas la colonne n'a pas un état vide : elle est trop
    // courte, et `parse_row` le dira (`max_index` compte la colonne État).
    if record.len() <= column {
        return RowState::Import;
    }
    let cell = |i: usize| record.get(i).map(str::trim).filter(|s| !s.is_empty());
    let state = cell(column);
    match state.map(folded).as_deref() {
        Some(s) if DONE.contains(&s) => RowState::Import,
        Some(s) if NOT_DONE.contains(&s) => RowState::SetAside(SetAsideRow {
            line,
            state: shown_state(state.unwrap_or_default()),
            date: cell(cm.date).map(String::from),
            booking_date: cell(cm.date)
                .and_then(|d| NaiveDate::parse_from_str(d, &profile.date_format).ok())
                .filter(|d| crate::annee_recevable(*d)),
            amount: signed_amount(cm, &cell, profile.decimal_separator),
            details: cm.details.and_then(cell).unwrap_or_default().to_string(),
            reference: cm.reference.and_then(cell).map(String::from),
        }),
        _ => RowState::Unknown(CsvLineError::new(
            line,
            CsvLineErrorCode::UnknownState,
            state.map(String::from),
        )),
    }
}

/// Une cellule d'état sans casse, sans accents, et avec une seule espace ordinaire
/// entre deux mots.
fn folded(cell: &str) -> String {
    let words: Vec<String> = cell.split_whitespace().map(fold).collect();
    words.join(" ")
}

/// Le montant à montrer, sans aucun contrôle : la ligne ne s'importe pas. Dans
/// deux colonnes, un débit sort et un crédit entre.
fn signed_amount<'r>(
    cm: &ColumnMapping,
    cell: &impl Fn(usize) -> Option<&'r str>,
    decimal_separator: char,
) -> Option<Decimal> {
    let read = |i: usize| parse_amount(cell(i)?, decimal_separator).ok();
    match cm.debit_credit_split {
        Some((debit, credit)) => read(debit).map(|d| -d.abs()).or_else(|| read(credit)),
        None => read(cm.amount?),
    }
}

/// Surveille les colonnes dont le titre ressemble à un état et que le profil ne
/// lit pas **comme tel** : lue comme détails ou comme référence, une colonne
/// d'état n'écarte rien. Si le profil lit une colonne État, aucune.
pub(super) struct UnreadStateWatch(UnreadColumnWatch);

impl UnreadStateWatch {
    pub(super) fn new(titles: Option<&csv::StringRecord>, profile: &CsvProfile) -> Self {
        let titles = titles.filter(|_| profile.column_mapping.state.is_none());
        let read: Vec<usize> = profile
            .column_mapping
            .all_indices()
            .into_iter()
            .filter(|(name, _)| !["details", "reference"].contains(name))
            .map(|(_, i)| i)
            .collect();
        Self(UnreadColumnWatch::new(titles, &read, looks_like_state))
    }

    /// Regarde une ligne du fichier, valide ou non : une opération en attente peut
    /// n'avoir ni date ni montant.
    pub(super) fn observe(&mut self, record: &csv::StringRecord) {
        self.0
            .observe(record, |cell| NOT_DONE.contains(&folded(cell).as_str()));
    }

    pub(super) fn into_columns(self) -> Vec<UnreadColumn> {
        self.0.into_columns()
    }
}

/// Le titre annonce-t-il un état ? Un mot composé allemand suffit
/// (« Buchungsstatus »).
fn looks_like_state(title: &str) -> bool {
    const WORDS: [&str; 6] = ["state", "statut", "etat", "zustand", "stato", "stati"];
    title_words(title)
        .iter()
        .any(|w| WORDS.contains(&w.as_str()) || w.ends_with("status"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv::parser::{ParseCsvOutcome, parse_csv, parse_csv_collect};
    use crate::csv::profile::DebitSign;
    use rust_decimal_macros::dec;

    /// date 0, libellé 1, montant 2, état 3.
    fn profile(state: Option<usize>) -> CsvProfile {
        let mut p: CsvProfile = CsvProfile {
            bank_name: "Test".to_string(),
            filename_pattern: None,
            column_mapping: serde_json::from_str(r#"{"date":0,"amount":2,"details":1}"#).unwrap(),
            date_format: "%Y-%m-%d".to_string(),
            decimal_separator: '.',
            field_separator: ',',
            encoding: None,
            header_row_count: 1,
            debit_sign: DebitSign::Positive,
        };
        p.column_mapping.state = state;
        p
    }

    fn read(rows: &str, state: Option<usize>) -> ParseCsvOutcome {
        let csv = format!("Date,Description,Amount,State\n{rows}");
        parse_csv_collect(csv.as_bytes(), &profile(state))
    }

    /// Annulée, ou en attente sans date ni montant : écartée et montrée, et le
    /// reste du fichier s'importe.
    #[test]
    fn operations_not_carried_out_are_set_aside() {
        let rows = "2026-08-03,Top-up,100.00,COMPLETED\n\
                    2026-08-04,Shop,-20.00,REVERTED\n\
                    ,Hotel,,Pending\n";
        let ParseCsvOutcome::AllValid(s) = read(rows, Some(3)) else {
            panic!("AllValid attendu")
        };
        assert_eq!(s.sum_transactions(), dec!(100.00));
        assert_eq!(s.set_aside.total, 2);
        assert_eq!(
            s.set_aside.rows,
            [
                SetAsideRow {
                    line: 3,
                    state: "REVERTED".to_string(),
                    date: Some("2026-08-04".to_string()),
                    booking_date: NaiveDate::from_ymd_opt(2026, 8, 4),
                    amount: Some(dec!(-20.00)),
                    details: "Shop".to_string(),
                    reference: None,
                },
                SetAsideRow {
                    line: 4,
                    state: "Pending".to_string(),
                    date: None,
                    booking_date: None,
                    amount: None,
                    details: "Hotel".to_string(),
                    reference: None,
                },
            ]
        );
    }

    /// L'état se lit en entier, et se montre sur 255 octets au plus.
    #[test]
    fn the_shown_state_is_at_most_255_bytes() {
        let long = format!("en{}attente", "\u{a0}".repeat(300));
        let ParseCsvOutcome::AllValid(s) = read(&format!("2026-08-04,A,2.00,{long}\n"), Some(3))
        else {
            panic!("AllValid attendu")
        };
        assert_eq!(s.set_aside.rows[0].state, long[..254]);
    }

    /// Un état inconnu ou vide : ligne invalide, montrée, jamais importée seule.
    #[test]
    fn an_unknown_or_empty_state_is_a_line_error() {
        for (cell, value) in [
            ("ON HOLD", Some("ON HOLD")),
            (" ", None),
            // « Validé » : approuvé peut-être, pas encore exécuté.
            ("Validé", Some("Validé")),
            ("VALIDÉE", Some("VALIDÉE")),
            ("Validated", Some("Validated")),
            ("Validiert", Some("Validiert")),
            ("Convalidato", Some("Convalidato")),
        ] {
            let rows = format!("2026-08-03,A,1.00,COMPLETED\n2026-08-04,B,2.00,{cell}\n");
            let ParseCsvOutcome::PartialFailure { valid, errors, .. } = read(&rows, Some(3)) else {
                panic!("PartialFailure attendu : {cell:?}")
            };
            assert_eq!(valid.transactions.len(), 1);
            assert!(valid.set_aside.is_empty());
            assert_eq!(errors[0].code, CsvLineErrorCode::UnknownState);
            assert_eq!((errors[0].line, errors[0].value.as_deref()), (3, value));
        }
    }

    /// Sans réglage, rien ne change : la ligne annulée s'importe comme avant.
    #[test]
    fn without_a_state_column_nothing_changes() {
        let ParseCsvOutcome::AllValid(s) = read("2026-08-04,Shop,-20.00,REVERTED\n", None) else {
            panic!("AllValid attendu")
        };
        assert_eq!(s.transactions.len(), 1);
        assert!(s.set_aside.is_empty());
    }

    /// Une ligne trop courte le reste : son état n'est pas « vide ».
    #[test]
    fn a_row_without_the_column_is_too_short() {
        let rows = "2026-08-03,A,1.00,COMPLETED\nTotal,1.00\n";
        let ParseCsvOutcome::PartialFailure { errors, .. } = read(rows, Some(3)) else {
            panic!("PartialFailure attendu")
        };
        assert_eq!(errors[0].code, CsvLineErrorCode::RowTooShort);
    }

    /// Il ne lui manque que l'état : trop courte aussi, non « état inconnu », et
    /// l'opération n'entre pas.
    #[test]
    fn a_row_that_only_lacks_the_state_is_too_short() {
        let rows = "2026-08-03,A,1.00,COMPLETED\n2026-08-04,B,2.00\n";
        let ParseCsvOutcome::PartialFailure { valid, errors, .. } = read(rows, Some(3)) else {
            panic!("PartialFailure attendu")
        };
        assert_eq!(valid.transactions.len(), 1);
        assert_eq!(errors[0].code, CsvLineErrorCode::RowTooShort);
    }

    /// Une colonne n'a qu'un rôle, l'état et les frais compris.
    #[test]
    fn one_column_cannot_hold_two_roles() {
        let conflict = |p: CsvProfile| p.validate().is_err();
        assert!(!conflict(profile(Some(3))));
        assert!(conflict(profile(Some(2))), "état et montant");
        let mut p = profile(Some(3));
        p.column_mapping.fee = Some(4);
        assert!(!conflict(p.clone()));
        p.column_mapping.fee = Some(3);
        assert!(conflict(p), "état et frais");
        let mut p = profile(None);
        p.column_mapping.fee = Some(1);
        assert!(conflict(p), "frais et détails");
    }

    /// Colonne non lue : une opération en attente sans date, donc sur une ligne
    /// invalide, avertit aussi.
    #[test]
    fn a_pending_operation_without_a_date_is_reported_too() {
        let rows = "2026-08-03,A,1.00,COMPLETED\n,Hotel,,PENDING\n";
        let ParseCsvOutcome::PartialFailure { valid, .. } = read(rows, None) else {
            panic!("PartialFailure attendu")
        };
        assert_eq!(valid.unread_state_columns.len(), 1);
    }

    /// Une date illisible se montre telle quelle ; la référence suit.
    #[test]
    fn an_unreadable_date_keeps_its_text() {
        let mut p = profile(Some(3));
        p.column_mapping.details = None;
        p.column_mapping.reference = Some(1);
        let csv = "Date,Ref,Amount,State\nbientôt,R-1,-20.00,PENDING\n";
        let s = parse_csv(csv.as_bytes(), &p).unwrap();
        let row = &s.set_aside.rows[0];
        assert_eq!(
            (row.date.as_deref(), row.booking_date),
            (Some("bientôt"), None)
        );
        assert_eq!(row.reference.as_deref(), Some("R-1"));
    }

    /// Une année qu'aucun relevé ne porte n'est pas rendue comme une date ; le
    /// texte du fichier reste.
    #[test]
    fn an_unacceptable_year_is_not_a_date() {
        let s = read("0026-08-04,Shop,-20.00,PENDING\n", Some(3));
        let ParseCsvOutcome::AllValid(s) = s else {
            panic!("AllValid attendu : {s:?}")
        };
        let row = &s.set_aside.rows[0];
        assert_eq!(
            (row.date.as_deref(), row.booking_date),
            (Some("0026-08-04"), None)
        );
    }

    /// L'avertissement : titre d'un état, un mot connu au moins, colonne non
    /// réglée.
    #[test]
    fn an_unread_state_column_is_reported() {
        let reported = |title: &str, state: &str, read: Option<usize>| {
            let csv = format!(
                "Date,Description,Amount,{title}\n\
                 2026-08-03,A,1.00,COMPLETED\n2026-08-04,B,2.00,{state}\n"
            );
            parse_csv(csv.as_bytes(), &profile(read))
                .unwrap()
                .unread_state_columns
        };
        assert_eq!(
            reported("State", "Reverted", None),
            [UnreadColumn {
                index: 3,
                title: "State".to_string()
            }]
        );
        for title in [
            "Status",
            "Statut",
            "État",
            "ETAT",
            "Zustand",
            "Buchungsstatus",
            "Stato",
            "PaymentStatus",
        ] {
            assert_eq!(reported(title, "PENDING", None).len(), 1, "{title}");
        }
        for name in ["details", "reference", "counterparty"] {
            let mut p = profile(None);
            p.column_mapping.details = (name == "details").then_some(3);
            p.column_mapping.reference = (name == "reference").then_some(3);
            p.column_mapping.counterparty = (name == "counterparty").then_some(3);
            let csv = "Date,Description,Amount,State\n2026-08-04,B,2.00,REVERTED\n";
            let columns = parse_csv(csv.as_bytes(), &p).unwrap().unread_state_columns;
            assert_eq!(columns.is_empty(), name == "counterparty", "{name}");
        }
        assert!(reported("State", "COMPLETED", None).is_empty(), "exécutées");
        assert!(reported("State", "VD", None).is_empty(), "un canton");
        assert!(reported("Statement", "PENDING", None).is_empty(), "titre");
        assert!(reported("State", "PENDING", Some(3)).is_empty(), "réglée");
    }

    /// Tout est écarté : ce n'est pas un fichier vide.
    #[test]
    fn everything_set_aside_is_not_an_empty_file() {
        let ParseCsvOutcome::AllValid(s) = read("2026-08-04,Shop,-20.00,FAILED\n", Some(3)) else {
            panic!("AllValid attendu")
        };
        assert!(s.transactions.is_empty());
        assert_eq!(s.set_aside.total, 1);
    }

    #[test]
    fn the_list_is_capped_but_the_count_is_not() {
        let rows = "2026-08-04,Shop,-20.00,DECLINED\n".repeat(MAX_SET_ASIDE_ROWS + 5);
        let s = parse_csv(
            format!("Date,Description,Amount,State\n{rows}").as_bytes(),
            &profile(Some(3)),
        )
        .unwrap();
        assert_eq!(s.set_aside.rows.len(), MAX_SET_ASIDE_ROWS);
        assert_eq!(s.set_aside.total, MAX_SET_ASIDE_ROWS + 5);
    }

    /// Colonnes débit et crédit : le débit sort, quel que soit son signe écrit.
    #[test]
    fn a_debit_is_shown_as_money_out() {
        let mut p = profile(Some(3));
        p.column_mapping.details = None;
        p.column_mapping.amount = None;
        p.column_mapping.debit_credit_split = Some((1, 2));
        let csv =
            "Date,Debit,Credit,State\n2026-08-04,20.00,,CANCELED\n2026-08-04,,5.00,CANCELED\n";
        let s = parse_csv(csv.as_bytes(), &p).unwrap();
        let amounts: Vec<_> = s.set_aside.rows.iter().map(|r| r.amount).collect();
        assert_eq!(amounts, [Some(dec!(-20.00)), Some(dec!(5.00))]);
    }

    /// Chaque mot, tel qu'une banque peut l'écrire. La liste est recopiée ici
    /// exprès : un mot retiré du code fait échouer l'essai.
    #[test]
    fn every_known_word_is_read() {
        let done = "Completed Complete Booked Executed Settled Posted Terminé Terminée Exécuté \
            Exécutée Effectué Effectuée Comptabilisé Comptabilisée Abgeschlossen \
            Ausgeführt Ausgefuehrt Durchgeführt Durchgefuehrt Gebucht Verbucht Completato \
            Completata Eseguito Eseguita Effettuato Effettuata Contabilizzato Contabilizzata";
        let not_done = "Reverted Pending Declined Failed Cancelled Canceled Rejected Expired \
            Annulé Annulée Refusé Refusée Rejeté Rejetée Échoué Échouée Expiré Expirée \
            En_attente Storniert Abgelehnt Fehlgeschlagen Ausstehend Vorgemerkt Abgelaufen \
            Annullato Annullata Rifiutato Rifiutata Scaduto Scaduta In_attesa In_sospeso";
        let mut wrong = Vec::new();
        for (words, import) in [(done, true), (not_done, false)] {
            for word in words.split_whitespace().map(|w| w.replace('_', " ")) {
                let rows = format!("2026-08-03,A,1.00,Completed\n2026-08-04,B,2.00,{word}\n");
                let good = match read(&rows, Some(3)) {
                    ParseCsvOutcome::AllValid(s) => s.set_aside.is_empty() == import,
                    _ => false,
                };
                if !good {
                    wrong.push(word);
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
        let count = |words: &str| words.split_whitespace().count();
        assert_eq!((count(done), count(not_done)), (29, 33));
    }

    /// Casse, accents et espaces insécables ne comptent pas, colonne réglée ou non.
    #[test]
    fn state_cells_are_folded_like_titles() {
        let mut wrong = Vec::new();
        for cell in [
            "ANNULE",
            "ANNULÉE",
            "Annule\u{0301}",
            "REFUSE",
            "\u{00A0}PENDING\u{00A0}",
            "En\u{00A0}attente",
            "en\u{202F}attente",
            "In  attesa",
        ] {
            let rows = format!("2026-08-03,A,1.00,Termine\n2026-08-04,B,2.00,{cell}\n");
            let set_aside = matches!(
                read(&rows, Some(3)),
                ParseCsvOutcome::AllValid(s) if s.set_aside.total == 1
            );
            let reported = matches!(
                read(&rows, None),
                ParseCsvOutcome::AllValid(s) if s.unread_state_columns.len() == 1
            );
            if !set_aside || !reported {
                wrong.push((cell, set_aside, reported));
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// Les deux listes sont repliées comme une cellule et ne se recoupent pas.
    #[test]
    fn the_word_lists_are_folded_and_disjoint() {
        for w in DONE.iter().chain(&NOT_DONE) {
            assert_eq!(*w, folded(w));
        }
        assert!(!DONE.iter().any(|w| NOT_DONE.contains(w)));
    }
}
