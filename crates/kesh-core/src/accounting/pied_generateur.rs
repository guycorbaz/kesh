//! Story 85-3 (AC-2, C-3-6) — le générateur pseudo-aléatoire **déterministe** des
//! pièces du pied, partagé par les tests de `kesh-core` (propriété `per_line`,
//! répartition) et ceux de `kesh-db` (parité SQL des deux règles) : un seul
//! générateur, aucune dépendance neuve (ni `proptest` ni `rand`).
//!
//! Congruentiel linéaire à graine fixe ; la graine s'écrit dans les messages
//! d'échec pour rejouer un cas. Compilé pour les tests seulement (`test` ou la
//! fonctionnalité `test-support`).

use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::pied::LignePied;
use super::vat_documents::PriceType;

/// Graine par défaut.
pub const GRAINE: u64 = 0x8503_2026_1211;

/// Générateur congruentiel linéaire (constantes de Knuth, MMIX).
pub struct Lcg(pub u64);

impl Lcg {
    /// Le tirage suivant (31 bits de poids fort).
    pub fn suivant(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    /// Un tirage dans `0..n`.
    pub fn sous(&mut self, n: u64) -> u64 {
        self.suivant() % n
    }
}

/// Les taux tirés : la liste suisse (actuels et précédents) et 0.
pub const TAUX: [Decimal; 6] = [
    dec!(8.10),
    dec!(2.60),
    dec!(3.80),
    dec!(7.70),
    dec!(2.50),
    dec!(0),
];

/// Un montant de 0,0000 à 100 000,0000 à **quatre décimales** (`line_total` est
/// `DECIMAL(19,4)`) ; un tirage sur deux est ramené au centime, si bien qu'au
/// moins un tiers des montants restent hors du centime (le test le vérifie).
pub fn montant(g: &mut Lcg) -> Decimal {
    let echelle = match g.sous(3) {
        0 => 100,           // jusqu'à 0,0100
        1 => 1_000_000,     // jusqu'à 100,0000
        _ => 1_000_000_000, // jusqu'à 100 000,0000
    };
    let mut dix_milliemes = g.sous(echelle + 1) as i64;
    if g.sous(2) != 0 {
        dix_milliemes -= dix_milliemes % 100;
    }
    Decimal::new(dix_milliemes, 4)
}

/// Une pièce de 1 à 12 lignes hors taxe : montants de [`montant`], taux de
/// `taux`, codes 1, 2 ou aucun, comptes 3000, 3200 ou aucun.
pub fn piece_aux_taux(g: &mut Lcg, taux: &[Decimal]) -> Vec<LignePied> {
    let n = 1 + g.sous(12) as usize;
    (0..n)
        .map(|_| {
            let montant = montant(g);
            let code = match g.sous(3) {
                0 => Some(1),
                1 => Some(2),
                _ => None,
            };
            let taux = taux[g.sous(taux.len() as u64) as usize];
            // Story 85-3 (C-3-29) : la répartition se fait par (compte, code).
            let compte = match g.sous(3) {
                0 => Some(3000),
                1 => Some(3200),
                _ => None,
            };
            LignePied {
                montant,
                taux,
                code_id: code,
                compte_id: compte,
                type_prix: PriceType::Net,
            }
        })
        .collect()
}

/// Une pièce aux taux de [`TAUX`].
pub fn piece(g: &mut Lcg) -> Vec<LignePied> {
    piece_aux_taux(g, &TAUX)
}
