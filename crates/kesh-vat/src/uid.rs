//! Numéro d'identification des entreprises (IDE / UID), au motif d'eCH-0108 v7.
//!
//! `Uid::parse` contrôle le **motif** (`CHE[1-9][0-9]{8}`), que le XSD exige ; le **chiffre de
//! contrôle** est un contrôle métier, fait par [`crate::generate`] (fiche tva3-5a, D5), parce que
//! l'exemple officiel de la norme porte un UID dont le chiffre de contrôle est faux.

use std::fmt;

use crate::amount::ParseError;

/// Poids du modulo 11 de l'IDE, appliqués aux huit premiers chiffres.
pub const UID_WEIGHTS: [u32; 8] = [5, 4, 3, 2, 7, 6, 5, 4];

/// UID normalisé, `CHE` suivi de neuf chiffres, sans séparateur (`CHE100000012`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Uid(String);

impl Uid {
    /// Lit un UID sous sa forme courante (`CHE-100.000.012`, `CHE100000012`,
    /// `CHE-100.000.012 MWST`) : retire les tirets, points et espaces, puis le suffixe `MWST`,
    /// `TVA` ou `IVA`, et contrôle le motif `CHE[1-9][0-9]{8}`.
    pub fn parse(s: &str) -> Result<Uid, ParseError> {
        let compact: String = s
            .chars()
            .filter(|c| !matches!(c, '-' | '.' | ' '))
            .collect();
        let u = ["MWST", "TVA", "IVA"]
            .iter()
            .find_map(|x| compact.strip_suffix(x))
            .unwrap_or(&compact);
        let ok = u.len() == 12
            && u.starts_with("CHE")
            && u[3..].bytes().all(|b| b.is_ascii_digit())
            && u.as_bytes()[3] != b'0';
        if !ok {
            return Err(ParseError(format!(
                "UID invalide : {s:?} (attendu CHE suivi de 9 chiffres, le premier non nul)"
            )));
        }
        Ok(Uid(u.to_string()))
    }

    /// Forme normalisée, celle qu'écrit le XML.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Chiffre de contrôle attendu (modulo 11), ou `None` si le reste vaut 10 : un tel numéro
    /// n'est jamais attribué.
    pub fn expected_check_digit(&self) -> Option<u32> {
        let d: Vec<u32> = self.0[3..].bytes().map(|b| u32::from(b - b'0')).collect();
        let sum: u32 = d[..8].iter().zip(UID_WEIGHTS).map(|(a, w)| a * w).sum();
        match (11 - sum % 11) % 11 {
            10 => None,
            c => Some(c),
        }
    }

    /// Vrai si le neuvième chiffre est le chiffre de contrôle attendu.
    pub fn has_valid_check_digit(&self) -> bool {
        let last = u32::from(self.0.as_bytes()[11] - b'0');
        self.expected_check_digit() == Some(last)
    }
}

impl fmt::Display for Uid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_and_normalisation() {
        // 1,0,0,0,0,0,0,1 : somme pondérée 9, contrôle (11 − 9) = 2.
        assert_eq!(
            Uid::parse("CHE-100.000.012").unwrap().as_str(),
            "CHE100000012"
        );
        assert_eq!(
            Uid::parse("CHE-100.000.012 MWST").unwrap().as_str(),
            "CHE100000012"
        );
        assert_eq!(
            Uid::parse("CHE100000012 TVA").unwrap().as_str(),
            "CHE100000012"
        );
        assert!(
            Uid::parse("CHE-012.345.678").is_err(),
            "premier chiffre nul"
        );
        assert!(Uid::parse("CHE-100.000.01").is_err(), "huit chiffres");
        assert!(Uid::parse("ADM-100.000.012").is_err(), "catégorie");
        assert!(Uid::parse("CHE-100.000.01a").is_err());
    }

    #[test]
    fn check_digit() {
        assert!(
            Uid::parse("CHE-100.000.012")
                .unwrap()
                .has_valid_check_digit()
        );
        assert!(
            !Uid::parse("CHE-100.000.013")
                .unwrap()
                .has_valid_check_digit()
        );
        // Contrôle attendu 2, porté 9.
        let ex = Uid::parse("CHE100000019").unwrap();
        assert_eq!(ex.expected_check_digit(), Some(2));
        assert!(!ex.has_valid_check_digit());
        // Somme pondérée ≡ 1 (mod 11) : le contrôle vaudrait 10, aucun chiffre ne convient.
        // 1,0,1,0,0,0,0,1 → 5 + 3 + 4 = 12 ≡ 1.
        let ten = Uid::parse("CHE101000010").unwrap();
        assert_eq!(ten.expected_check_digit(), None);
        assert!(!ten.has_valid_check_digit());
    }
}
