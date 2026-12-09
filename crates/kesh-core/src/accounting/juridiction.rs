//! Juridiction fiscale d'un code, d'un taux, d'une inscription (Story 81-1c,
//! note sur la TVA étrangère, TVA-1.1).
//!
//! Une juridiction est un code de pays ISO 3166-1 alpha-2, **deux lettres
//! majuscules ASCII** — la forme que contrôle la base
//! (`BINARY jurisdiction REGEXP '^[A-Z]{2}$'`). `CH` désigne le décompte suisse,
//! seul tenu par Kesh aujourd'hui : les autres juridictions n'existent que comme
//! structure (aucun code, taux ni inscription étranger ne se crée par l'API ou
//! par l'écran en 81-1c).
//!
//! Sans I/O.

use std::fmt;
use std::str::FromStr;

/// Une juridiction fiscale (ISO 3166-1 alpha-2, deux lettres majuscules ASCII).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Juridiction([u8; 2]);

impl Juridiction {
    /// La Suisse : le décompte de l'AFC.
    pub const CH: Juridiction = Juridiction(*b"CH");

    /// La représentation persistée et JSON (`"CH"`).
    pub fn as_str(&self) -> &str {
        // Construite uniquement depuis deux octets ASCII majuscules.
        std::str::from_utf8(&self.0).unwrap_or("??")
    }

    /// `true` pour la Suisse.
    pub fn est_suisse(&self) -> bool {
        *self == Self::CH
    }
}

impl fmt::Display for Juridiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Juridiction {
    type Err = String;

    /// Lecture **à l'octet** : deux lettres majuscules ASCII, rien d'autre
    /// (`ch`, `C`, `CHE`, `C1` refusés), comme la contrainte de la base.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.as_bytes() {
            [a, b] if a.is_ascii_uppercase() && b.is_ascii_uppercase() => Ok(Juridiction([*a, *b])),
            _ => Err(format!(
                "juridiction invalide « {s} » : deux lettres majuscules (ISO 3166-1 alpha-2)"
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formes_admises_et_refusees() {
        assert_eq!("CH".parse::<Juridiction>(), Ok(Juridiction::CH));
        let de: Juridiction = "DE".parse().unwrap();
        assert_eq!(de.as_str(), "DE");
        assert_eq!(de.to_string(), "DE");
        assert!(!de.est_suisse());
        assert!(Juridiction::CH.est_suisse());
        for faux in ["ch", "C", "CHE", "C1", "", "Ch", "É1", " CH"] {
            assert!(faux.parse::<Juridiction>().is_err(), "{faux} admis");
        }
    }
}
