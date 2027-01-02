//! Colonnes qu'un profil CSV ne lit pas et qui changeraient l'import : leur
//! titre les fait reconnaître, leurs cellules disent si elles comptent. Sans
//! ligne de titres, aucune.

use crate::types::UnreadColumn;

/// Longueur maximale d'un titre de colonne repris du fichier, en caractères.
const MAX_TITLE_CHARS: usize = 60;

/// Surveille, au fil des lignes, les colonnes non lues d'un même genre.
pub(super) struct UnreadColumnWatch {
    /// `(colonne, a porté une cellule qui compte)`.
    columns: Vec<(UnreadColumn, bool)>,
}

impl UnreadColumnWatch {
    /// `titles` : la dernière ligne ignorée du fichier, s'il y en a une.
    /// `skipped` : les colonnes à ne pas surveiller. `recognized` juge un titre.
    pub(super) fn new(
        titles: Option<&csv::StringRecord>,
        skipped: &[usize],
        recognized: fn(&str) -> bool,
    ) -> Self {
        let columns = titles
            .into_iter()
            .flat_map(|t| (0..t.len()).filter_map(move |i| Some((i, title_at(t, i)?))))
            .filter(|(i, title)| !skipped.contains(i) && recognized(title))
            .map(|(index, title)| (UnreadColumn { index, title }, false))
            .collect();
        Self { columns }
    }

    /// Regarde une ligne ; `counts` juge une cellule, sans ses espaces de bord.
    pub(super) fn observe(&mut self, record: &csv::StringRecord, counts: impl Fn(&str) -> bool) {
        for (column, seen) in self.columns.iter_mut().filter(|(_, seen)| !seen) {
            *seen = record.get(column.index).is_some_and(|c| counts(c.trim()));
        }
    }

    /// Les colonnes qui ont porté au moins une cellule qui compte.
    pub(super) fn into_columns(self) -> Vec<UnreadColumn> {
        self.columns
            .into_iter()
            .filter_map(|(column, seen)| seen.then_some(column))
            .collect()
    }
}

/// Le titre de la colonne `i`, s'il n'est pas vide.
pub(super) fn title_at(titles: &csv::StringRecord, i: usize) -> Option<String> {
    let title = titles.get(i)?.trim();
    (!title.is_empty()).then(|| title.chars().take(MAX_TITLE_CHARS).collect())
}

/// Les mots d'un titre, en minuscules sans accents. « TransactionFee » en fait
/// deux : une majuscule après une minuscule ouvre un mot.
pub(super) fn title_words(title: &str) -> Vec<String> {
    let mut spaced = String::with_capacity(title.len());
    let mut after_lowercase = false;
    for c in title.chars() {
        if after_lowercase && c.is_uppercase() {
            spaced.push(' ');
        }
        after_lowercase = c.is_lowercase();
        spaced.push(c);
    }
    fold(&spaced)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// Minuscules sans accents, pour les seules lettres que portent ces titres et les
/// états ; un
/// accent écrit à part (Unicode décomposé) est retiré.
pub(super) fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| !('\u{0300}'..='\u{036F}').contains(c))
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'ì' | 'î' | 'ï' => 'i',
            'ò' | 'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            other => other,
        })
        .collect()
}
