//! Collecte plafonnée des erreurs de ligne d'un export lu par noms de colonnes
//! (PayPal, Wise, Stripe) : une seule définition pour les trois lecteurs.
//!
//! Chaque lecteur garde son type d'erreur (codes et champs propres) ; il en dit
//! ici la ligne et la forme de l'erreur de largeur ([`LineError`]).

use crate::error::MAX_CSV_LINE_ERRORS;

/// Une erreur de ligne d'un lecteur.
pub(crate) trait LineError {
    /// Numéro de ligne dans le fichier (1 = l'en-tête).
    fn line(&self) -> usize;
    /// L'erreur `FIELD_COUNT` d'une ligne de mauvaise largeur ou illisible.
    fn field_count(line: usize, value: &str) -> Self;
}

/// Les erreurs de ligne des premières lignes fautives du fichier, au plus
/// [`MAX_CSV_LINE_ERRORS`] rendues (#1612).
///
/// Les lignes de mauvaise largeur se collectent avant les erreurs de contenu :
/// refuser une erreur au plafond écarterait celles des premières lignes. La
/// collecte garde donc jusqu'au double, puis ne retient que les premières.
pub(crate) struct LineErrors<E>(Vec<E>);

impl<E: LineError> LineErrors<E> {
    /// Une collecte ouverte sur les lignes écartées par
    /// [`crate::csv::read_records`] (`RawRecords::malformed`).
    pub(crate) fn of_malformed(malformed: &[(usize, String)]) -> Self {
        let mut errors = Self(Vec::new());
        for (line, value) in malformed {
            errors.push(E::field_count(*line, value));
        }
        errors
    }

    /// Ajoute une erreur ; la mémoire reste bornée au double du plafond.
    pub(crate) fn push(&mut self, error: E) {
        self.0.push(error);
        if self.0.len() >= 2 * MAX_CSV_LINE_ERRORS {
            self.keep_first();
        }
    }

    /// Range par ligne (tri stable : à ligne égale, l'ordre de la collecte) et
    /// ne garde que les [`MAX_CSV_LINE_ERRORS`] premières.
    fn keep_first(&mut self) {
        self.0.sort_by_key(E::line);
        self.0.truncate(MAX_CSV_LINE_ERRORS);
    }

    /// Aucune erreur collectée.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Les premières erreurs, dans l'ordre des lignes du fichier (à ligne égale, dans
    /// l'ordre de leur collecte).
    pub(crate) fn into_sorted(mut self) -> Vec<E> {
        self.keep_first();
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl LineError for usize {
        fn line(&self) -> usize {
            *self
        }
        fn field_count(line: usize, _value: &str) -> Self {
            line
        }
    }

    /// #1612 — au-delà du double du plafond, la coupe en cours de collecte
    /// garde les premières lignes du fichier, non les premières collectées.
    #[test]
    fn trimming_while_collecting_keeps_the_first_lines() {
        let malformed: Vec<_> = (1000..1250).map(|line| (line, String::new())).collect();
        let mut errors = LineErrors::<usize>::of_malformed(&malformed);
        for line in 2..152 {
            errors.push(line);
            assert!(errors.0.len() < 2 * MAX_CSV_LINE_ERRORS);
        }
        assert_eq!(errors.into_sorted(), (2..102).collect::<Vec<_>>());
    }
}
