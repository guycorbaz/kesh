//! Articles du catalogue (Story 70-1a, #1832, au service de #223) : le **type**
//! d'un article (F7, décision D6) et la **règle du prix en vigueur à une date**
//! (F2, décisions D5 et DP4).
//!
//! Zéro I/O : le dépôt (`kesh-db`) lit l'historique des prix datés, cette
//! règle choisit le prix. La même règle est écrite une seconde fois en SQL,
//! pour le tri `sortBy=UnitPrice` d'une page de liste
//! (`kesh_db::repositories::products`, clé de tri au prix en vigueur) ; un test
//! du dépôt les tient égales.

use chrono::NaiveDate;
use rust_decimal::Decimal;

/// Le type d'un article (F7). Liste **fixe, tenue dans le code** : la base le
/// stocke en `VARCHAR(32)` sans `ENUM` ni `CHECK` de liste, si bien qu'un type
/// neuf est une release sans migration.
///
/// ⚠️ Un code inconnu **lu** en base (écrit par une version plus récente, puis
/// retour en arrière) passe tel quel, sans erreur : seule l'**écriture** d'un
/// code inconnu est refusée ([`ProductType::from_code`] rend `None`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProductType {
    /// Marchandise.
    Goods,
    /// Prestation de service.
    Service,
    /// Loyer.
    Rent,
    /// Abonnement.
    Subscription,
    /// Cotisation.
    Membership,
    /// Autre — le type des articles repris par la migration, sans deviner.
    Other,
}

impl ProductType {
    /// Tous les types, dans l'ordre que rend `GET /api/v1/product-types`.
    pub const ALL: [ProductType; 6] = [
        ProductType::Goods,
        ProductType::Service,
        ProductType::Rent,
        ProductType::Subscription,
        ProductType::Membership,
        ProductType::Other,
    ];

    /// Le type d'un article créé sans type, et celui des articles repris.
    pub const DEFAULT: ProductType = ProductType::Other;

    /// Le code stocké en base et échangé par l'API.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Goods => "goods",
            Self::Service => "service",
            Self::Rent => "rent",
            Self::Subscription => "subscription",
            Self::Membership => "membership",
            Self::Other => "other",
        }
    }

    /// Le type d'un code, à l'octet près ; `None` pour un code inconnu.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.code() == code)
    }

    /// Le taux de TVA **proposé** à la création d'un article de ce type — une
    /// proposition de l'écran, jamais une valeur imposée ni appliquée par le
    /// serveur (F7, DP14). Seul le loyer en porte une : 0 %, le loyer étant
    /// exclu du champ de l'impôt sauf option (art. 21 LTVA).
    #[must_use]
    pub fn proposed_vat_rate(self) -> Option<Decimal> {
        match self {
            Self::Rent => Some(Decimal::ZERO),
            Self::Goods | Self::Service | Self::Subscription | Self::Membership | Self::Other => {
                None
            }
        }
    }
}

/// Une entrée de l'historique des prix d'un article : le prix vaut à partir de
/// `valid_from` (inclus).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatedPrice {
    /// Premier jour où le prix s'applique.
    pub valid_from: NaiveDate,
    /// Le prix unitaire.
    pub unit_price: Decimal,
}

/// Le prix en vigueur à `date` (F2) : celui de l'entrée dont la date de validité
/// est **la plus grande parmi celles ≤ `date`** — une entrée datée de `date`
/// s'applique dès ce jour. **Avant la première entrée**, le premier prix
/// s'applique (DP4) : un article a toujours un prix.
///
/// L'ordre de `history` n'importe pas. `None` pour un historique **vide**
/// seulement, ce qui est une violation d'invariant que l'appelant traite en
/// erreur interne, jamais en prix nul.
#[must_use]
pub fn price_at(history: &[DatedPrice], date: NaiveDate) -> Option<Decimal> {
    let en_vigueur = history
        .iter()
        .filter(|e| e.valid_from <= date)
        .max_by_key(|e| e.valid_from);
    // DP4 : avant la première entrée, le premier prix.
    let retenue = en_vigueur.or_else(|| history.iter().min_by_key(|e| e.valid_from));
    retenue.map(|e| e.unit_price)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    /// Trois entrées : 100 au 2027-01-01, 200 au 2027-02-01, 300 au 2027-04-01.
    fn historique() -> Vec<DatedPrice> {
        vec![
            DatedPrice {
                valid_from: d(2027, 1, 1),
                unit_price: dec!(100),
            },
            DatedPrice {
                valid_from: d(2027, 2, 1),
                unit_price: dec!(200),
            },
            DatedPrice {
                valid_from: d(2027, 4, 1),
                unit_price: dec!(300),
            },
        ]
    }

    #[test]
    fn avant_la_premiere_entree_le_premier_prix() {
        assert_eq!(price_at(&historique(), d(2026, 6, 30)), Some(dec!(100)));
    }

    #[test]
    fn date_egale_a_la_seconde_entree_cette_entree() {
        assert_eq!(price_at(&historique(), d(2027, 2, 1)), Some(dec!(200)));
    }

    #[test]
    fn date_entre_deux_entrees_la_precedente() {
        assert_eq!(price_at(&historique(), d(2027, 3, 15)), Some(dec!(200)));
    }

    #[test]
    fn date_apres_la_derniere_la_derniere() {
        assert_eq!(price_at(&historique(), d(2030, 1, 1)), Some(dec!(300)));
    }

    #[test]
    fn entrees_dans_le_desordre() {
        let mut h = historique();
        h.reverse();
        h.swap(0, 1);
        assert_eq!(price_at(&h, d(2027, 3, 15)), Some(dec!(200)));
        assert_eq!(price_at(&h, d(2026, 1, 1)), Some(dec!(100)));
        assert_eq!(price_at(&h, d(2027, 4, 1)), Some(dec!(300)));
    }

    #[test]
    fn historique_vide_none() {
        assert_eq!(price_at(&[], d(2027, 1, 1)), None);
    }

    #[test]
    fn codes_aller_retour_et_inconnu() {
        for t in ProductType::ALL {
            assert_eq!(ProductType::from_code(t.code()), Some(t));
        }
        assert_eq!(ProductType::from_code("RENT"), None);
        assert_eq!(ProductType::from_code("rent "), None);
        assert_eq!(ProductType::from_code(""), None);
        assert_eq!(ProductType::DEFAULT.code(), "other");
    }

    #[test]
    fn seul_le_loyer_propose_un_taux() {
        for t in ProductType::ALL {
            let attendu = (t == ProductType::Rent).then_some(Decimal::ZERO);
            assert_eq!(t.proposed_vat_rate(), attendu, "{}", t.code());
        }
    }
}
