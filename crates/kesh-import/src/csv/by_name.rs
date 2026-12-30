//! Lecture d'un CSV par les **noms** de ses colonnes (Story 38-11a).
//!
//! Le CSV bancaire de la Story 8-2 se lit par indices, réglés dans un profil.
//! Les exports des prestataires de paiement (PayPal, puis Wise et Stripe, Epics
//! 39 et 40) ont un en-tête stable mais un ordre et un nombre de colonnes qui
//! varient d'un compte à l'autre : ils se lisent par noms. Ce module localise
//! les colonnes voulues dans la ligne d'en-tête et rend les cellules d'un
//! enregistrement par le nom de leur colonne.
//!
//! Règles communes :
//!
//! - les noms se comparent après `trim` et **sans casse** ;
//! - une colonne **requise** absente fait refuser le fichier, et le refus
//!   nomme **toutes** les requises absentes, dans l'ordre de leur déclaration ;
//! - une colonne **facultative** absente se lit comme une cellule vide ;
//! - deux colonnes d'en-tête portant le nom d'une colonne lue (requise ou
//!   facultative) font refuser le fichier : laquelle lire serait une
//!   supposition. Un doublon parmi les colonnes **ignorées** ne gêne pas.
//!
//! Aucun I/O, aucune dépendance interne.

use crate::error::MAX_CSV_LINE_ERRORS;

/// Refus d'un en-tête lu par noms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderByNameError {
    /// Les colonnes requises absentes de l'en-tête, toutes, dans l'ordre de
    /// leur déclaration (graphie de la déclaration, non celle du fichier).
    Missing(Vec<String>),
    /// Une colonne lue apparaît deux fois dans l'en-tête (graphie de la
    /// déclaration).
    Duplicate(String),
}

/// Les enregistrements d'un CSV lu par noms, avant tout contrôle de colonnes.
#[derive(Debug, Default)]
pub(crate) struct RawRecords {
    /// L'en-tête : le premier enregistrement non vide.
    pub header: Option<csv::StringRecord>,
    /// Les enregistrements de données `(numéro de ligne du fichier, cellules)`,
    /// de même largeur que l'en-tête ; 1 = l'en-tête.
    pub records: Vec<(usize, csv::StringRecord)>,
    /// Les lignes de largeur différente de l'en-tête ou illisibles
    /// `(numéro de ligne, valeur à citer)`, dans l'ordre du fichier : les
    /// [`MAX_CSV_LINE_ERRORS`] premières, les seules qu'un refus puisse citer.
    pub malformed: Vec<(usize, String)>,
}

impl RawRecords {
    /// Garde une ligne écartée, jusqu'au plafond.
    fn push_malformed(&mut self, line: usize, value: String) {
        if self.malformed.len() < MAX_CSV_LINE_ERRORS {
            self.malformed.push((line, value));
        }
    }
}

/// Découpe un texte CSV (virgule, guillemets doubles) en en-tête et
/// enregistrements : lignes entièrement vides sautées, numéro de ligne celui
/// du fichier. `flexible(true)` : la largeur se contrôle ici, ce qui permet de
/// sauter une ligne vide (fin de fichier) avant de la compter fausse.
pub(crate) fn read_records(text: &str) -> RawRecords {
    read_records_bytes(text.as_bytes())
}

/// [`read_records`] sur des octets. Un enregistrement que le crate `csv` ne
/// sait pas rendre (octets hors UTF-8 : impossible depuis un texte décodé) est
/// écarté avec les lignes de mauvaise largeur, et la lecture continue.
fn read_records_bytes(bytes: &[u8]) -> RawRecords {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(bytes);
    let mut lines = LineCounter::new(bytes);
    let mut raw = RawRecords::default();
    for result in reader.records() {
        match result {
            Ok(record) => {
                let line = lines.line_of(record.position());
                if record.iter().all(|c| c.trim().is_empty()) {
                    continue;
                }
                match &raw.header {
                    None => raw.header = Some(record),
                    Some(h) if record.len() != h.len() => {
                        raw.push_malformed(line, record.len().to_string());
                    }
                    Some(_) => raw.records.push((line, record)),
                }
            }
            Err(e) => {
                let line = lines.line_of(e.position());
                raw.push_malformed(line, e.to_string());
            }
        }
    }
    raw
}

/// Numéro de ligne d'un enregistrement dans le fichier (#1611).
///
/// `Position::line` ne le donne pas : le crate `csv` pose la position d'un
/// enregistrement **avant** de sauter les fins de ligne qui le précèdent
/// (lignes vides, `\n` d'un `\r\n`). On part de son octet, on saute ces fins de
/// ligne, et l'on compte les `\n` jusque-là, en un seul passage sur le fichier.
pub(crate) struct LineCounter<'a> {
    bytes: &'a [u8],
    /// Octet jusqu'où les `\n` sont comptés.
    at: usize,
    /// Ligne de cet octet (1 = la première).
    line: usize,
}

impl<'a> LineCounter<'a> {
    /// Un compteur en tête de `bytes`, les octets donnés au lecteur `csv`.
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            at: 0,
            line: 1,
        }
    }

    /// La ligne où commence l'enregistrement posé en `position` ; les
    /// positions se demandent dans l'ordre du fichier.
    pub(crate) fn line_of(&mut self, position: Option<&csv::Position>) -> usize {
        let from = position.map_or(self.at, |p| p.byte() as usize);
        let from = from.clamp(self.at, self.bytes.len());
        let breaks = self.bytes[from..]
            .iter()
            .take_while(|b| matches!(b, b'\r' | b'\n'))
            .count();
        let start = from + breaks;
        self.line += self.bytes[self.at..start]
            .iter()
            .filter(|b| **b == b'\n')
            .count();
        self.at = start;
        self.line
    }
}

/// Forme comparable d'un nom de colonne : `trim`, puis minuscules.
pub(crate) fn normalize(name: &str) -> String {
    name.trim().to_lowercase()
}

/// Les colonnes d'un en-tête que l'appelant veut lire, localisées par nom.
///
/// Construite par [`ColumnsByName::locate`] ; les cellules se lisent par
/// [`ColumnsByName::cell`].
#[derive(Debug, Clone)]
pub struct ColumnsByName {
    /// `(nom normalisé, indice dans l'en-tête)` de chaque colonne déclarée ;
    /// indice `None` pour une facultative absente.
    columns: Vec<(String, Option<usize>)>,
}

impl ColumnsByName {
    /// Localise dans `header` les colonnes `required` puis `optional`.
    ///
    /// # Erreurs
    ///
    /// - [`HeaderByNameError::Duplicate`] si une colonne déclarée apparaît
    ///   plus d'une fois dans l'en-tête (premier doublon rencontré dans
    ///   l'ordre des déclarations) ;
    /// - [`HeaderByNameError::Missing`] si une ou plusieurs requises
    ///   manquent (toutes listées).
    ///
    /// Le doublon se contrôle avant les absentes : un en-tête qui a les deux
    /// défauts est refusé pour son doublon.
    pub fn locate<'h>(
        header: impl IntoIterator<Item = &'h str>,
        required: &[&str],
        optional: &[&str],
    ) -> Result<Self, HeaderByNameError> {
        let header: Vec<String> = header.into_iter().map(normalize).collect();
        let mut columns = Vec::with_capacity(required.len() + optional.len());
        let mut missing = Vec::new();
        for (name, is_required) in required
            .iter()
            .map(|n| (n, true))
            .chain(optional.iter().map(|n| (n, false)))
        {
            let wanted = normalize(name);
            let mut found = header
                .iter()
                .enumerate()
                .filter(|(_, h)| **h == wanted)
                .map(|(i, _)| i);
            let index = found.next();
            if found.next().is_some() {
                return Err(HeaderByNameError::Duplicate((*name).to_string()));
            }
            if index.is_none() && is_required {
                missing.push((*name).to_string());
            }
            columns.push((wanted, index));
        }
        if !missing.is_empty() {
            return Err(HeaderByNameError::Missing(missing));
        }
        Ok(Self { columns })
    }

    /// La cellule de la colonne `name` dans `record`, après `trim` ;
    /// `None` si elle est vide, si la colonne (facultative) est absente de
    /// l'en-tête, ou si l'enregistrement est plus court que l'en-tête.
    ///
    /// `name` doit être l'un des noms passés à [`ColumnsByName::locate`] :
    /// un nom non déclaré est une faute de programmation (assertion en
    /// débogage, `None` en production).
    pub fn cell<'r>(&self, record: &'r csv::StringRecord, name: &str) -> Option<&'r str> {
        let wanted = normalize(name);
        let entry = self.columns.iter().find(|(n, _)| *n == wanted);
        debug_assert!(entry.is_some(), "colonne non déclarée : {name}");
        let index = entry.and_then(|(_, i)| *i)?;
        let value = record.get(index)?.trim();
        (!value.is_empty()).then_some(value)
    }

    /// `true` si la colonne `name` (déclarée) est présente dans l'en-tête.
    pub fn has(&self, name: &str) -> bool {
        let wanted = normalize(name);
        self.columns
            .iter()
            .any(|(n, i)| *n == wanted && i.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_records_numbers_lines_skips_blanks_and_flags_bad_widths() {
        let raw = read_records("a,b\n1,2\n3\n4,5\n,\n\n");
        assert_eq!(raw.header.unwrap().iter().collect::<Vec<_>>(), ["a", "b"]);
        let lines: Vec<usize> = raw.records.iter().map(|(l, _)| *l).collect();
        assert_eq!(lines, [2, 4]);
        assert_eq!(raw.malformed, [(3, "1".to_string())]);
    }

    #[test]
    fn read_records_keeps_a_multiline_quoted_cell_in_one_record() {
        let raw = read_records("a,b\n\"x\ny\",2\nz,3\n");
        assert_eq!(raw.records.len(), 2);
        assert_eq!(raw.records[0].1.get(0), Some("x\ny"));
        assert_eq!(raw.records[1].0, 4);
        assert!(raw.malformed.is_empty());
        assert!(read_records("").header.is_none());
    }

    /// #1470 — la branche `Err` du crate `csv` : l'enregistrement illisible est
    /// écarté à sa ligne, la lecture continue.
    #[test]
    fn an_unreadable_record_is_malformed_at_its_line_and_reading_goes_on() {
        let raw = read_records_bytes(b"a,b\r\n\r\n\xFF,2\r\n3,4\r\n");
        assert_eq!(raw.malformed.len(), 1);
        assert_eq!(raw.malformed[0].0, 3);
        assert!(raw.malformed[0].1.contains("UTF-8"), "{:?}", raw.malformed);
        let lines: Vec<usize> = raw.records.iter().map(|(l, _)| *l).collect();
        assert_eq!(lines, [4]);
    }

    /// #1612 — les lignes de mauvaise largeur gardées sont plafonnées à la
    /// lecture ; la lecture, elle, va au bout.
    #[test]
    fn malformed_lines_are_capped_while_reading() {
        let text = format!("a,b\n{}1,2\n", "x\n".repeat(150));
        let raw = read_records(&text);
        let lines: Vec<usize> = raw.malformed.iter().map(|(l, _)| *l).collect();
        assert_eq!(lines, (2..102).collect::<Vec<_>>());
        assert_eq!(raw.records.len(), 1);
        assert_eq!(raw.records[0].0, 152);
    }

    fn rec(cells: &[&str]) -> csv::StringRecord {
        csv::StringRecord::from(cells.to_vec())
    }

    #[test]
    fn locates_by_name_in_any_order_trimmed_without_case() {
        let cols = ColumnsByName::locate([" net ", "GROSS", "Autre"], &["Gross", "Net"], &["Fee"])
            .unwrap();
        let r = rec(&[" 3.00 ", "4.00", "x"]);
        assert_eq!(cols.cell(&r, "Gross"), Some("4.00"));
        assert_eq!(cols.cell(&r, "net"), Some("3.00"));
        assert_eq!(cols.cell(&r, "Fee"), None, "facultative absente = vide");
        assert!(!cols.has("Fee"));
        assert!(cols.has("Gross"));
    }

    #[test]
    fn empty_cell_and_short_record_are_none() {
        let cols = ColumnsByName::locate(["A", "B"], &["A", "B"], &[]).unwrap();
        assert_eq!(cols.cell(&rec(&["  ", "x"]), "A"), None);
        assert_eq!(cols.cell(&rec(&["x"]), "B"), None);
    }

    #[test]
    fn all_missing_required_are_listed_in_declaration_order() {
        let err = ColumnsByName::locate(["B"], &["A", "B", "C"], &["D"]).unwrap_err();
        assert_eq!(
            err,
            HeaderByNameError::Missing(vec!["A".to_string(), "C".to_string()])
        );
    }

    #[test]
    fn duplicate_of_a_read_column_is_refused() {
        let err = ColumnsByName::locate(["A", " a "], &["A"], &[]).unwrap_err();
        assert_eq!(err, HeaderByNameError::Duplicate("A".to_string()));
        let err = ColumnsByName::locate(["A", "O", "o"], &["A"], &["O"]).unwrap_err();
        assert_eq!(err, HeaderByNameError::Duplicate("O".to_string()));
    }

    #[test]
    fn duplicate_of_an_ignored_column_is_accepted() {
        let cols = ColumnsByName::locate(["A", "", "", "X", "X"], &["A"], &[]).unwrap();
        assert_eq!(cols.cell(&rec(&["1", "", "", "", ""]), "A"), Some("1"));
    }
}
