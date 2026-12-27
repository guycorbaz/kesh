//! Story 85-2 (Epic 85, TVA-5) — les énumérations des documents codés.
//!
//! Trois types purs, sans I/O, persistés en texte (migration
//! `20261216000001_vat_documents.sql`, contraintes `CHECK` à l'octet) :
//!
//! - [`PriceType`] — le type du prix d'un article ou d'une ligne de facture ou
//!   d'avoir : hors taxe (`net`) ou taxe comprise (`gross`). La ligne garde le
//!   type saisi (décision du 2026-12-06) ;
//! - [`VatRounding`] — la règle d'arrondi de la TVA, figée sur la pièce : par
//!   ligne (`per_line`, celle des pièces existantes) ou par taux (`per_rate`) ;
//! - [`PriceDisplay`] — l'affichage des prix d'une société, hors taxe ou taxe
//!   comprise (story 8.3 de l'Epic 88). Concept distinct de [`PriceType`] :
//!   les deux évoluent séparément (C-2-9).
//!
//! Toutes les valeurs sont déclarées dès la migration (principe 7) ; servir une
//! valeur relève des stories qui l'emploient (85-3, 85-4a, Epic 88). Lecture en
//! base par `#[sqlx(try_from = "String")]` dans `kesh-db` (une valeur inconnue
//! est refusée), écriture par [`as_str`](PriceType::as_str).

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Une valeur d'énumération inconnue, gardée telle quelle avec le nom du type.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{genre} inconnu : {valeur}")]
pub struct UnknownVatDocumentValue {
    /// Nom du type (`PriceType`, `VatRounding`, `PriceDisplay`).
    pub genre: &'static str,
    /// La valeur refusée.
    pub valeur: String,
}

/// Déclare une énumération textuelle : `as_str`, `Display`, `FromStr`,
/// `TryFrom<String>`, la liste `ALL` de ses valeurs, et sa valeur par défaut
/// (celle de la colonne en base : le comportement actuel).
macro_rules! enum_textuelle {
    (
        $(#[$meta:meta])*
        $nom:ident { $( $(#[$vmeta:meta])* $variante:ident = $texte:literal ),+ $(,)? }
        defaut $defaut:ident
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum $nom {
            $( $(#[$vmeta])* #[serde(rename = $texte)] $variante, )+
        }

        impl $nom {
            /// Toutes les valeurs, dans l'ordre de déclaration.
            pub const ALL: &'static [Self] = &[ $( Self::$variante ),+ ];

            /// Valeur en base et au HTTP.
            pub fn as_str(&self) -> &'static str {
                match self {
                    $( Self::$variante => $texte, )+
                }
            }
        }

        impl Default for $nom {
            /// Le défaut de la colonne en base.
            fn default() -> Self {
                Self::$defaut
            }
        }

        impl fmt::Display for $nom {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl std::str::FromStr for $nom {
            type Err = UnknownVatDocumentValue;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $( $texte => Ok(Self::$variante), )+
                    autre => Err(UnknownVatDocumentValue {
                        genre: stringify!($nom),
                        valeur: autre.to_string(),
                    }),
                }
            }
        }

        /// Lecture d'une colonne texte par `#[sqlx(try_from = "String")]`.
        impl TryFrom<String> for $nom {
            type Error = UnknownVatDocumentValue;
            fn try_from(s: String) -> Result<Self, Self::Error> {
                s.parse()
            }
        }
    };
}

enum_textuelle! {
    /// Type du prix d'un article ou d'une ligne de facture ou d'avoir.
    PriceType {
        /// Prix hors taxe : la TVA s'ajoute au pied.
        Net = "net",
        /// Prix taxe comprise : la TVA s'extrait au pied (story 8.3 de l'Epic 88).
        Gross = "gross",
    }
    defaut Net
}

enum_textuelle! {
    /// Règle d'arrondi de la TVA d'une facture ou d'un avoir, figée sur la pièce.
    VatRounding {
        /// Arrondi au centime ligne par ligne (les pièces d'avant l'Epic 85).
        PerLine = "per_line",
        /// Arrondi au centime par taux, puis aux 5 centimes (85-3).
        PerRate = "per_rate",
    }
    defaut PerLine
}

enum_textuelle! {
    /// Affichage des prix d'une société, à l'écran et sur les factures.
    PriceDisplay {
        /// Prix affichés hors taxe.
        Net = "net",
        /// Prix affichés taxe comprise (story 8.3 de l'Epic 88).
        Gross = "gross",
    }
    defaut Net
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    /// Vérifie, pour un type : toutes les valeurs, l'aller-retour
    /// `as_str`/`FromStr`/`TryFrom<String>`/JSON, le refus d'une valeur inconnue
    /// (casse comprise), et le défaut.
    fn verifie<T>(attendues: &[&str], defaut: &str, inconnues: &[&str])
    where
        T: FromStr<Err = UnknownVatDocumentValue>
            + TryFrom<String, Error = UnknownVatDocumentValue>
            + Copy
            + PartialEq
            + fmt::Debug
            + Serialize
            + Default
            + fmt::Display,
    {
        for texte in attendues {
            let v = T::from_str(texte).unwrap();
            assert_eq!(v.to_string(), *texte);
            assert_eq!(T::try_from(texte.to_string()).unwrap(), v);
            assert_eq!(serde_json::to_value(v).unwrap(), *texte);
        }
        assert_eq!(T::default().to_string(), defaut);
        for texte in inconnues {
            let e = T::from_str(texte).unwrap_err();
            assert_eq!(e.valeur, *texte);
            assert!(T::try_from(texte.to_string()).is_err());
        }
    }

    #[test]
    fn price_type_toutes_les_valeurs() {
        assert_eq!(PriceType::ALL, &[PriceType::Net, PriceType::Gross]);
        let textes: Vec<&str> = PriceType::ALL.iter().map(|v| v.as_str()).collect();
        assert_eq!(textes, ["net", "gross"]);
        verifie::<PriceType>(&textes, "net", &["brut", "Net", "NET", "", "net "]);
        assert_eq!(
            serde_json::from_str::<PriceType>("\"gross\"").unwrap(),
            PriceType::Gross
        );
    }

    #[test]
    fn vat_rounding_toutes_les_valeurs() {
        assert_eq!(
            VatRounding::ALL,
            &[VatRounding::PerLine, VatRounding::PerRate]
        );
        let textes: Vec<&str> = VatRounding::ALL.iter().map(|v| v.as_str()).collect();
        assert_eq!(textes, ["per_line", "per_rate"]);
        verifie::<VatRounding>(&textes, "per_line", &["x", "perLine", "PER_LINE"]);
        assert_eq!(
            serde_json::from_str::<VatRounding>("\"per_rate\"").unwrap(),
            VatRounding::PerRate
        );
    }

    #[test]
    fn price_display_toutes_les_valeurs() {
        assert_eq!(PriceDisplay::ALL, &[PriceDisplay::Net, PriceDisplay::Gross]);
        let textes: Vec<&str> = PriceDisplay::ALL.iter().map(|v| v.as_str()).collect();
        assert_eq!(textes, ["net", "gross"]);
        verifie::<PriceDisplay>(&textes, "net", &["brut", "Gross"]);
    }

    #[test]
    fn le_refus_nomme_le_type() {
        let e = VatRounding::from_str("x").unwrap_err();
        assert_eq!(e.genre, "VatRounding");
        assert_eq!(e.to_string(), "VatRounding inconnu : x");
    }
}
