//! La validation des paramètres communs des lectures de TVA — Story 87-4
//! (C-4-9, C-4-25).
//!
//! Règle R6 (`services/mod.rs`) : la validation de la demande vit dans le
//! service. Le paramètre `year` d'une requête (`?year=`) se juge ici, une seule
//! fois pour les trois lectures qui l'exigent (`GET /vat-returns`, la
//! concordance annuelle, l'échéancier) ; l'année d'un chemin aussi
//! ([`annee_du_chemin`], déplacée de `routes/vat_settings.rs`, qui la
//! réexporte). Aucune lecture, aucune exigence : des fonctions pures.

use crate::errors::AppError;

/// L'année d'un chemin, de 1000 à 9999 ; sinon `400 VALIDATION_ERROR` qui nomme
/// `year`. Réemployée par les routes des périodes de TVA (Story 83-1b).
pub(crate) fn annee_du_chemin(brut: &str) -> Result<i32, AppError> {
    brut.parse::<i32>()
        .ok()
        .filter(|y| (1000..=9999).contains(y))
        .ok_or_else(|| {
            AppError::Validation(format!(
                "year : « {brut} » n'est pas une année de 1000 à 9999"
            ))
        })
}

/// Le paramètre de requête `year`, requis et unique, borné par
/// [`annee_du_chemin`] : absent → `400` « year : paramètre requis » ; répété →
/// « year : le paramètre ne peut être donné qu'une fois ». Les autres
/// paramètres sont ignorés.
pub(crate) fn annee_unique(paires: &[(String, String)]) -> Result<i32, AppError> {
    let mut annees = paires.iter().filter(|(n, _)| n == "year");
    match (annees.next(), annees.next()) {
        (Some((_, v)), None) => annee_du_chemin(v),
        (None, _) => Err(AppError::Validation("year : paramètre requis".to_string())),
        (Some(_), Some(_)) => Err(AppError::Validation(
            "year : le paramètre ne peut être donné qu'une fois".to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    fn message(r: Result<i32, AppError>) -> String {
        match r {
            Err(AppError::Validation(m)) => m,
            autre => panic!("{autre:?}"),
        }
    }

    #[test]
    fn annee_unique_messages() {
        assert_eq!(
            annee_unique(&p(&[("year", "2027"), ("x", "1")])).unwrap(),
            2027
        );
        assert_eq!(message(annee_unique(&p(&[]))), "year : paramètre requis");
        assert_eq!(
            message(annee_unique(&p(&[("year", "2027"), ("year", "2028")]))),
            "year : le paramètre ne peut être donné qu'une fois"
        );
        assert_eq!(
            message(annee_unique(&p(&[("year", "abc")]))),
            "year : « abc » n'est pas une année de 1000 à 9999"
        );
        assert!(annee_unique(&p(&[("year", "99999")])).is_err());
    }
}
