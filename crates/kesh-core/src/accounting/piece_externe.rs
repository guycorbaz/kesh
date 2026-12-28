//! La facture **émise ailleurs** (Story 115-3b, refs #1609) : ses montants
//! imprimés, comparés au pied que Kesh calcule.
//!
//! Seul endroit où vivent les deux bornes : la création, la validation et la
//! lecture d'un brouillon passent par [`comparer`].

use rust_decimal::Decimal;

use super::pied::{ArrondiPied, Pied};

/// Un centime.
const CENTIME: Decimal = Decimal::from_parts(1, 0, 0, false, 2);
/// Nombre de centimes d'écart de TVA admis au plus, quel que soit le nombre de
/// lignes taxées.
const ECART_TVA_MAX_CENTIMES: usize = 5;
/// Écart admis sur le total, écart de TVA compris.
const ECART_TOTAL_MAX: Decimal = Decimal::from_parts(5, 0, 0, false, 2);

/// Ce que l'écart d'une facture externe dépasse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusExterne {
    /// La TVA imprimée s'écarte trop de la TVA calculée. Jugée la première : son
    /// écart explique souvent celui du total.
    Tva,
    /// Le total imprimé s'écarte trop du total calculé.
    Total,
}

/// Les montants de l'original face à ceux de Kesh. Chaque écart vaut original
/// moins calcul.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparaisonExterne {
    pub total_original: Decimal,
    pub total_calcule: Decimal,
    pub tva_originale: Decimal,
    pub tva_calculee: Decimal,
    /// `None` : les deux écarts sont admis.
    pub refus: Option<RefusExterne>,
}

impl ComparaisonExterne {
    pub fn ecart_total(&self) -> Decimal {
        self.total_original - self.total_calcule
    }

    pub fn ecart_tva(&self) -> Decimal {
        self.tva_originale - self.tva_calculee
    }

    /// L'arrondi de la pièce : l'écart de total s'il est admis, sinon rien.
    pub fn arrondi(&self) -> ArrondiPied {
        ArrondiPied::Fige(match self.refus {
            None => self.ecart_total(),
            Some(_) => Decimal::ZERO,
        })
    }
}

/// Compare le total et la TVA de l'original au **brut** de `pied` (son arrondi
/// n'est pas lu).
///
/// `lignes_taxees` : les lignes dont le montant **et** le taux sont positifs.
/// Chacune peut arrondir sa TVA d'un centime autrement que Kesh ; sans aucune, la
/// TVA de l'original est nulle ou fausse.
pub fn comparer(
    pied: &Pied,
    lignes_taxees: usize,
    total_original: Decimal,
    tva_originale: Decimal,
) -> ComparaisonExterne {
    let mut c = ComparaisonExterne {
        total_original,
        total_calcule: pied.brut,
        tva_originale,
        tva_calculee: pied.par_taux.iter().map(|t| t.tva).sum(),
        refus: None,
    };
    let borne_tva = CENTIME * Decimal::from(lignes_taxees.min(ECART_TVA_MAX_CENTIMES));
    if c.ecart_tva().abs() > borne_tva {
        c.refus = Some(RefusExterne::Tva);
    } else if c.ecart_total().abs() > ECART_TOTAL_MAX {
        c.refus = Some(RefusExterne::Total);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::super::pied::TauxPied;
    use super::*;
    use rust_decimal_macros::dec;

    fn pied(brut: Decimal, tva: Decimal) -> Pied {
        Pied {
            net: brut - tva,
            par_taux: vec![TauxPied {
                taux: dec!(8.10),
                net: brut - tva,
                tva,
                brut,
                par_code: Vec::new(),
            }],
            brut,
            // Ne doit pas entrer dans la comparaison.
            arrondi: dec!(0.03),
            total: brut + dec!(0.03),
        }
    }

    fn refus(taxees: usize, d_tva: Decimal, d_total: Decimal) -> Option<RefusExterne> {
        let p = pied(dec!(108.10), dec!(8.10));
        comparer(&p, taxees, p.brut + d_total, dec!(8.10) + d_tva).refus
    }

    #[test]
    fn la_borne_de_tva_suit_les_lignes_taxees_et_plafonne() {
        for (taxees, admis, refuse) in [
            (0, dec!(0), dec!(0.01)),
            (1, dec!(0.01), dec!(0.02)),
            (3, dec!(0.03), dec!(0.04)),
            (5, dec!(0.05), dec!(0.06)),
            (12, dec!(0.05), dec!(0.06)),
        ] {
            for signe in [dec!(1), dec!(-1)] {
                assert_eq!(refus(taxees, admis * signe, dec!(0)), None, "{taxees}");
                assert_eq!(
                    refus(taxees, refuse * signe, dec!(0)),
                    Some(RefusExterne::Tva),
                    "{taxees}"
                );
            }
        }
    }

    #[test]
    fn la_borne_du_total_vaut_cinq_centimes_dans_les_deux_sens() {
        for signe in [dec!(1), dec!(-1)] {
            assert_eq!(refus(1, dec!(0), dec!(0.05) * signe), None);
            assert_eq!(
                refus(1, dec!(0), dec!(0.0501) * signe),
                Some(RefusExterne::Total)
            );
        }
    }

    #[test]
    fn la_tva_se_juge_la_premiere() {
        assert_eq!(refus(1, dec!(1), dec!(1)), Some(RefusExterne::Tva));
    }

    #[test]
    fn l_arrondi_est_l_ecart_admis_fraction_de_centime_comprise() {
        let p = pied(dec!(100.0049), dec!(0));
        let c = comparer(&p, 1, dec!(100.00), dec!(0));
        assert_eq!(c.arrondi(), ArrondiPied::Fige(dec!(-0.0049)));
        assert_eq!(p.avec_arrondi(c.arrondi()).total, dec!(100.00));
        let c = comparer(&p, 1, dec!(101.00), dec!(0));
        assert_eq!(c.arrondi(), ArrondiPied::Fige(dec!(0)));
    }
}
