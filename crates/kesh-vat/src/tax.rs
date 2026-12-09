//! Le calcul de l'impôt (chiffres 500/510), sans arrondi intermédiaire (norme § 6.2), **exact**.
//!
//! Le calcul se fait en entiers, en 10⁻¹² franc, **groupé par taux** : les bases d'un même taux
//! s'additionnent exactement, puis une seule division par taux distinct (fiche tva3-5a, D11).
//! Une division nette (`÷ 10 000`) ou de la méthode simple est exacte à cette échelle. Une division
//! brute (`÷ (10 000 + t)`) garde son **reste** ; les restes se somment exactement sur le plus petit
//! multiple commun des dénominateurs bruts. Le résultat, [`ExactAmount`], est la partie entière
//! (plancher) de la valeur exacte et un drapeau « reste non nul » : cela suffit pour arrondir juste,
//! puisqu'une frontière d'arrondi (demi-centime, 5 centimes) est un entier à cette échelle.
//!
//! Toute l'arithmétique est contrôlée : un débordement rend [`Overflow`], jamais une valeur fausse.

use std::collections::BTreeMap;

use crate::amount::{Amount, TaxRate};
use crate::model::{GrossOrNet, RatedTurnover, ReportingMethod};

/// 10⁻¹² franc par centime : 10¹⁰.
pub const UNITS_PER_CENT: i128 = 10_000_000_000;

/// Débordement de l'arithmétique entière : le calcul n'est pas représentable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overflow;

/// Montant exact avant l'arrondi final : `floor_units` est le plancher de la valeur exacte en
/// 10⁻¹² franc, `inexact` dit si la valeur dépasse ce plancher (reste non nul).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct ExactAmount {
    floor_units: i128,
    inexact: bool,
}

impl ExactAmount {
    /// Valeur exacte entière, en 10⁻¹² franc.
    pub fn from_units(units: i128) -> ExactAmount {
        ExactAmount {
            floor_units: units,
            inexact: false,
        }
    }

    /// Valeur exacte d'un montant en centimes.
    pub fn from_amount(a: Amount) -> ExactAmount {
        ExactAmount::from_units(i128::from(a.cents()) * UNITS_PER_CENT)
    }

    /// Plancher de la valeur exacte, en 10⁻¹² franc.
    pub fn floor_units(self) -> i128 {
        self.floor_units
    }

    /// Vrai si la valeur est un entier de 10⁻¹² franc.
    pub fn is_exact(self) -> bool {
        !self.inexact
    }

    /// Vrai si la valeur tombe exactement sur un demi-centime (égalité de l'arrondi au centime).
    pub fn is_half_cent_tie(self) -> bool {
        !self.inexact && self.floor_units.rem_euclid(UNITS_PER_CENT) == UNITS_PER_CENT / 2
    }

    fn checked_add(self, other: ExactAmount) -> Result<ExactAmount, Overflow> {
        // Deux restes non nuls peuvent dépasser une unité : ce cas n'arrive pas ici, les restes
        // bruts étant sommés ensemble (`tax_of`) avant d'être ajoutés au reste.
        debug_assert!(!(self.inexact && other.inexact));
        Ok(ExactAmount {
            floor_units: self
                .floor_units
                .checked_add(other.floor_units)
                .ok_or(Overflow)?,
            inexact: self.inexact || other.inexact,
        })
    }
}

/// L'arrondi final de 500/510 (norme § 6.2.1 ; TVA-0006).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Rounding {
    /// Au centime, demi loin de zéro : l'arrondi commercial du glossaire de la norme (« 5 à 9 au
    /// chiffre supérieur »), appliqué à la valeur absolue. Le défaut. À un demi-centime exact, TVA-0006
    /// refuse le voisin le plus proche de zéro (950,54 pour 950,545 ; −950,54 pour −950,545).
    #[default]
    Cent,
    /// Aux 5 centimes **inférieurs** : en faveur de l'assujetti, qu'il paie (950,54 → 950,50) ou
    /// qu'il reçoive (−950,51 → −950,55). Réglage `round_payable_to_5ct`.
    FiveCentsInFavour,
}

/// Arrondit un montant exact en centimes. `Err` si le résultat dépasse un `i64`.
///
/// Fondement : pour un entier `x` et `0 ≤ f < 1`, `⌊(x + f) / c⌋ = ⌊x / c⌋` (c entier positif).
pub fn round(exact: ExactAmount, rounding: Rounding) -> Result<Amount, Overflow> {
    let (u, inexact) = (exact.floor_units, exact.inexact);
    let half = UNITS_PER_CENT / 2;
    let cents = match rounding {
        Rounding::Cent if u >= 0 => u
            .checked_add(half)
            .ok_or(Overflow)?
            .div_euclid(UNITS_PER_CENT),
        Rounding::Cent => {
            // |v| = −u (exact) ou dans ]−u − 1, −u[ (reste non nul).
            let neg = u.checked_neg().ok_or(Overflow)?;
            let abs_floor = if inexact {
                neg.checked_sub(1).ok_or(Overflow)?
            } else {
                neg
            };
            -abs_floor
                .checked_add(half)
                .ok_or(Overflow)?
                .div_euclid(UNITS_PER_CENT)
        }
        Rounding::FiveCentsInFavour => u.div_euclid(5 * UNITS_PER_CENT) * 5,
    };
    i64::try_from(cents)
        .map(Amount::from_cents)
        .map_err(|_| Overflow)
}

/// Les arrondis que TVA-0006 admet pour une valeur exacte : au centime (arrondi commercial,
/// demi loin de zéro) et aux 5 centimes en faveur de l'assujetti (norme § 6.2.1, § 7.5).
pub fn admissible_roundings(exact: ExactAmount) -> Result<[Amount; 2], Overflow> {
    Ok([
        round(exact, Rounding::Cent)?,
        round(exact, Rounding::FiveCentsInFavour)?,
    ])
}

/// Bases cumulées par taux, en centimes.
fn by_rate(
    lines: impl Iterator<Item = (TaxRate, Amount)>,
) -> Result<BTreeMap<u32, i128>, Overflow> {
    let mut m: BTreeMap<u32, i128> = BTreeMap::new();
    for (rate, base) in lines {
        let e = m.entry(rate.hundredths()).or_default();
        *e = e.checked_add(i128::from(base.cents())).ok_or(Overflow)?;
    }
    Ok(m)
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Impôt exact de bases cumulées par taux. `gross` : bases TVA comprise (÷ (100 + t)).
fn tax_of(groups: &BTreeMap<u32, i128>, gross: bool) -> Result<ExactAmount, Overflow> {
    let mut units: i128 = 0;
    if !gross {
        for (&r, &base) in groups {
            // base × 10¹⁰ × r / 10⁴ = base × r × 10⁶ : exact.
            let t = base
                .checked_mul(i128::from(r))
                .and_then(|x| x.checked_mul(1_000_000))
                .ok_or(Overflow)?;
            units = units.checked_add(t).ok_or(Overflow)?;
        }
        return Ok(ExactAmount::from_units(units));
    }
    // Brut : quotient plancher et reste par taux, puis restes sommés sur le ppcm des dénominateurs.
    let mut parts: Vec<(i128, i128)> = Vec::new(); // (reste, dénominateur)
    let mut lcm: i128 = 1;
    for (&r, &base) in groups {
        let r = i128::from(r);
        let num = base
            .checked_mul(UNITS_PER_CENT)
            .and_then(|x| x.checked_mul(r))
            .ok_or(Overflow)?;
        let d = 10_000 + r;
        units = units.checked_add(num.div_euclid(d)).ok_or(Overflow)?;
        let rem = num.rem_euclid(d);
        if rem != 0 {
            lcm = (lcm / gcd(lcm, d)).checked_mul(d).ok_or(Overflow)?;
            parts.push((rem, d));
        }
    }
    let mut rem_sum: i128 = 0;
    for (rem, d) in parts {
        let t = rem.checked_mul(lcm / d).ok_or(Overflow)?;
        rem_sum = rem_sum.checked_add(t).ok_or(Overflow)?;
    }
    units = units.checked_add(rem_sum.div_euclid(lcm)).ok_or(Overflow)?;
    Ok(ExactAmount {
        floor_units: units,
        inexact: rem_sum.rem_euclid(lcm) != 0,
    })
}

fn rated(lines: &[RatedTurnover]) -> impl Iterator<Item = (TaxRate, Amount)> + '_ {
    lines.iter().map(|l| (l.tax_rate, l.turnover))
}

fn signed(a: Option<Amount>, negate: bool) -> ExactAmount {
    let u = a
        .map(|a| ExactAmount::from_amount(a).floor_units)
        .unwrap_or(0);
    ExactAmount::from_units(if negate { -u } else { u })
}

/// Impôt exact de 500/510 tel que la norme le calcule depuis les éléments du fichier
/// (tableaux 22 et 25, fiche tva3-5a, D12) :
/// - effective : `+ 3xx + 38x − 400 − 405 − 410 + 415 + 420` ;
/// - simple : `+ 3xx + 38x + 415`.
///
/// Calcule sur les lignes **telles qu'elles sont données**. [`crate::generate`] écrit une seule
/// ligne 383 ([`merge_acquisitions`]) et contrôle 500/510 **sur les seules lignes écrites**
/// (fiche tva3-5a, D10).
pub fn exact_tax(method: &ReportingMethod) -> Result<ExactAmount, Overflow> {
    let mut total = match method {
        ReportingMethod::Effective(e) => {
            let gross = e.gross_or_net == GrossOrNet::Gross;
            tax_of(&by_rate(rated(&e.supplies_per_tax_rate))?, gross)?
        }
        ReportingMethod::SimpleTaxRate(s) => tax_of(
            &by_rate(
                s.supplies_per_activity
                    .iter()
                    .map(|l| (l.tax_rate, l.turnover)),
            )?,
            false,
        )?,
    };
    let exact_parts: Vec<ExactAmount> = match method {
        ReportingMethod::Effective(e) => vec![
            tax_of(&by_rate(rated(&e.acquisition_tax))?, false)?,
            signed(e.input_tax_material_and_services, true),
            signed(e.input_tax_investments, true),
            signed(e.subsequent_input_tax_deduction, true),
            signed(e.input_tax_corrections, false),
            signed(e.input_tax_reductions, false),
        ],
        ReportingMethod::SimpleTaxRate(s) => vec![
            tax_of(&by_rate(rated(&s.acquisition_tax))?, false)?,
            signed(s.input_tax_corrections, false),
        ],
    };
    for p in exact_parts {
        total = total.checked_add(p)?;
    }
    Ok(total)
}

/// Résultat de l'agrégation des lignes `acquisitionTax` en une seule (ligne 383).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergedAcquisition {
    /// La ligne unique à écrire.
    pub line: RatedTurnover,
    /// Taux distincts réunis, triés ; un seul élément si aucun mélange.
    pub rates: Vec<TaxRate>,
    /// Impôt exact des lignes d'origine.
    pub original_tax: ExactAmount,
    /// Impôt exact de la ligne écrite.
    pub merged_tax: ExactAmount,
}

/// Agrège les lignes d'impôt sur les acquisitions en une seule (fiche tva3-5a, D8) :
/// - aucune ligne : `None` ;
/// - un seul taux : la somme exacte des bases ;
/// - plusieurs taux : une ligne au taux le plus élevé, dont la base est l'impôt exact total divisé
///   par ce taux, arrondie au centime (demi loin de zéro). L'écart d'impôt qui en résulte est au
///   plus d'un demi-centime de base multiplié par le taux, soit moins d'un centime.
pub fn merge_acquisitions(lines: &[RatedTurnover]) -> Result<Option<MergedAcquisition>, Overflow> {
    if lines.is_empty() {
        return Ok(None);
    }
    let groups = by_rate(rated(lines))?;
    let original = tax_of(&groups, false)?; // net : exact
    let rates: Vec<TaxRate> = groups
        .keys()
        .map(|&h| TaxRate::from_hundredths(h).expect("taux déjà borné"))
        .collect();
    let (rate, base) = if groups.len() == 1 {
        let (&r, &base) = groups.iter().next().expect("un groupe");
        (r, base)
    } else {
        let top = *groups.keys().next_back().expect("au moins deux groupes");
        // base (centimes) = impôt (10⁻¹² fr.) × 10 000 / (taux × 10¹⁰) = impôt / (taux × 10⁶).
        let div = i128::from(top) * 1_000_000;
        let o = original.floor_units;
        let q = o
            .checked_abs()
            .ok_or(Overflow)?
            .checked_add(div / 2)
            .ok_or(Overflow)?
            / div;
        (top, o.signum() * q)
    };
    let line = RatedTurnover {
        tax_rate: TaxRate::from_hundredths(rate).expect("taux déjà borné"),
        turnover: Amount::from_cents(i64::try_from(base).map_err(|_| Overflow)?),
    };
    let merged = tax_of(
        &by_rate(std::iter::once((line.tax_rate, line.turnover)))?,
        false,
    )?;
    Ok(Some(MergedAcquisition {
        line,
        rates,
        original_tax: original,
        merged_tax: merged,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rt(h: u32, cents: i64) -> RatedTurnover {
        RatedTurnover {
            tax_rate: TaxRate::from_hundredths(h).unwrap(),
            turnover: Amount::from_cents(cents),
        }
    }

    fn ex(cents: i64, extra: i128) -> ExactAmount {
        ExactAmount::from_units(i128::from(cents) * UNITS_PER_CENT + extra)
    }

    #[test]
    fn rounding_examples_of_the_norm() {
        let r = |e, m| round(e, m).unwrap();
        // § 6.2.1 : 950,54 → 950,50 ; −950,51 → −950,55.
        assert_eq!(
            r(ex(95_054, 0), Rounding::FiveCentsInFavour),
            Amount::from_cents(95_050)
        );
        assert_eq!(
            r(ex(-95_051, 0), Rounding::FiveCentsInFavour),
            Amount::from_cents(-95_055)
        );
        assert_eq!(
            r(ex(95_055, 0), Rounding::FiveCentsInFavour),
            Amount::from_cents(95_055)
        );
        // Au centime, demi loin de zéro.
        let half = UNITS_PER_CENT / 2;
        assert_eq!(r(ex(1002, half), Rounding::Cent), Amount::from_cents(1003));
        assert_eq!(
            r(ex(1002, half - 1), Rounding::Cent),
            Amount::from_cents(1002)
        );
        assert_eq!(
            r(ex(-1002, -half), Rounding::Cent),
            Amount::from_cents(-1003)
        );
        assert_eq!(
            r(ex(-1002, -half + 1), Rounding::Cent),
            Amount::from_cents(-1002)
        );
        assert_eq!(
            r(ExactAmount::default(), Rounding::FiveCentsInFavour),
            Amount::ZERO
        );
    }

    #[test]
    fn inexact_values_round_on_the_right_side() {
        let half = UNITS_PER_CENT / 2;
        // v un peu au-dessus de −10,025 (plancher −10,025, reste) : |v| < 10,025 → −10,02.
        let just_above = ExactAmount {
            floor_units: -1003 * UNITS_PER_CENT + half,
            inexact: true,
        };
        assert_eq!(
            round(just_above, Rounding::Cent).unwrap(),
            Amount::from_cents(-1002)
        );
        // v un peu au-dessous de −10,025 (plancher −10,025 − 1 unité, reste) : → −10,03.
        let just_below = ExactAmount {
            floor_units: -1003 * UNITS_PER_CENT + half - 1,
            inexact: true,
        };
        assert_eq!(
            round(just_below, Rounding::Cent).unwrap(),
            Amount::from_cents(-1003)
        );
        // v un peu au-dessus de +10,025 − 1 unité, mais sous 10,025 : 10,02.
        let below = ExactAmount {
            floor_units: 1002 * UNITS_PER_CENT + half - 1,
            inexact: true,
        };
        assert_eq!(
            round(below, Rounding::Cent).unwrap(),
            Amount::from_cents(1002)
        );
        // v un peu au-dessus de −10,05 (plancher −10,05, reste) : aux 5 ct vers le bas, −10,05.
        let neg5 = ExactAmount {
            floor_units: -1005 * UNITS_PER_CENT,
            inexact: true,
        };
        assert_eq!(
            round(neg5, Rounding::FiveCentsInFavour).unwrap(),
            Amount::from_cents(-1005)
        );
    }

    #[test]
    fn gross_remainders_sum_exactly_across_rates() {
        // Deux taux bruts dont les restes se complètent : la somme doit être exacte.
        // 1 centime brut à 8,1 % : 10¹⁰ × 810 / 10 810 ; à 2,6 % : 10¹⁰ × 260 / 10 260.
        let g = by_rate(
            [
                (TaxRate::new_const(810), Amount::from_cents(10_810)),
                (TaxRate::new_const(260), Amount::from_cents(1_026)),
            ]
            .into_iter(),
        )
        .unwrap();
        let t = tax_of(&g, true).unwrap();
        assert_eq!(t, ExactAmount::from_units((810 + 26) * UNITS_PER_CENT));
        // Valeur non entière : plancher et reste.
        let g = by_rate([(TaxRate::new_const(810), Amount::from_cents(1))].into_iter()).unwrap();
        let t = tax_of(&g, true).unwrap();
        assert!(!t.is_exact());
        assert_eq!(t.floor_units(), 810 * UNITS_PER_CENT / 10_810);
        // Négatif : plancher vers −∞.
        let g = by_rate([(TaxRate::new_const(810), Amount::from_cents(-1))].into_iter()).unwrap();
        let t = tax_of(&g, true).unwrap();
        assert_eq!(t.floor_units(), (-810 * UNITS_PER_CENT).div_euclid(10_810));
    }

    #[test]
    fn half_cent_ties_round_away_from_zero_only() {
        // 12 345,00 à 8,1 % net = 999,945 : demi-centime exact → 999,95 ; −999,945 → −999,95.
        let e = ExactAmount::from_units(1_234_500 * 810 * 1_000_000);
        assert!(e.is_half_cent_tie());
        let adm = admissible_roundings(e).unwrap();
        assert_eq!(
            adm,
            [Amount::from_cents(99_995), Amount::from_cents(99_990)]
        );
        let neg = ExactAmount::from_units(-1_234_500 * 810 * 1_000_000);
        let adm = admissible_roundings(neg).unwrap();
        assert_eq!(
            adm,
            [Amount::from_cents(-99_995), Amount::from_cents(-99_995)]
        );
        assert!(!ex(1, 1).is_half_cent_tie());
    }

    #[test]
    fn gross_negative_on_a_boundary_with_and_without_remainder() {
        // Même partie entière (−10,025 fr.), avec ou sans reste : deux arrondis différents.
        let floor = -1003 * UNITS_PER_CENT + UNITS_PER_CENT / 2;
        let exact = ExactAmount::from_units(floor);
        let with_rest = ExactAmount {
            floor_units: floor,
            inexact: true,
        };
        assert_eq!(
            round(exact, Rounding::Cent).unwrap(),
            Amount::from_cents(-1003)
        );
        assert_eq!(
            round(with_rest, Rounding::Cent).unwrap(),
            Amount::from_cents(-1002)
        );
        // Une valeur brute négative réelle porte bien un reste : −1 centime brut à 8,1 %.
        let g = by_rate([(TaxRate::new_const(810), Amount::from_cents(-1))].into_iter()).unwrap();
        assert!(!tax_of(&g, true).unwrap().is_exact());
    }

    #[test]
    fn rounding_extremes_report_overflow_without_panicking() {
        for r in [Rounding::Cent, Rounding::FiveCentsInFavour] {
            assert_eq!(round(ExactAmount::from_units(i128::MAX), r), Err(Overflow));
            assert_eq!(round(ExactAmount::from_units(i128::MIN), r), Err(Overflow));
            assert_eq!(
                round(ExactAmount::from_units(i128::MIN + 1), r),
                Err(Overflow)
            );
        }
        let near_min = ExactAmount {
            floor_units: i128::MIN + 1,
            inexact: true,
        };
        assert_eq!(round(near_min, Rounding::Cent), Err(Overflow));
    }

    #[test]
    fn overflow_is_reported() {
        let max = Amount::from_cents(i64::MAX);
        let g = by_rate(
            [
                (TaxRate::new_const(10_000), max),
                (TaxRate::new_const(10_000), max),
            ]
            .into_iter(),
        )
        .unwrap();
        let t = tax_of(&g, false).unwrap(); // tient en i128
        assert_eq!(round(t, Rounding::Cent), Err(Overflow));
    }

    #[test]
    fn merge_same_rate_sums_exactly() {
        let m = merge_acquisitions(&[rt(810, 10_000), rt(810, 2_345)])
            .unwrap()
            .unwrap();
        assert_eq!(m.line, rt(810, 12_345));
        assert_eq!(m.rates.len(), 1);
        assert_eq!(m.original_tax, m.merged_tax);
        assert!(merge_acquisitions(&[]).unwrap().is_none());
    }

    #[test]
    fn merge_mixed_signs_and_a_zero_total() {
        // +100,00 à 8,1 % (8,10) et −400,00 à 2,6 % (−10,40) : −2,30 ; base −28,395… → −28,40.
        let m = merge_acquisitions(&[rt(810, 10_000), rt(260, -40_000)])
            .unwrap()
            .unwrap();
        assert_eq!(m.line, rt(810, -2_840));
        assert_eq!(
            m.original_tax,
            ExactAmount::from_units(-230 * UNITS_PER_CENT)
        );
        // Impôt total nul avec des lignes non nulles : base nulle au taux le plus élevé.
        // 26,00 à 8,1 % (2,106) et −81,00 à 2,6 % (−2,106) : 0.
        let z = merge_acquisitions(&[rt(810, 2_600), rt(260, -8_100)])
            .unwrap()
            .unwrap();
        assert_eq!(z.line, rt(810, 0));
        assert_eq!(z.merged_tax, ExactAmount::default());
    }

    #[test]
    fn merge_mixed_rates_keeps_the_tax_within_a_cent() {
        // 100,00 à 8,1 % (8,10) + 50,00 à 2,6 % (1,30) = 9,40 ; base à 8,1 % : 116,0494 → 116,05.
        let m = merge_acquisitions(&[rt(810, 10_000), rt(260, 5_000)])
            .unwrap()
            .unwrap();
        assert_eq!(m.line, rt(810, 11_605));
        assert_eq!(
            m.rates,
            vec![TaxRate::new_const(260), TaxRate::new_const(810)]
        );
        assert_eq!(
            m.original_tax,
            ExactAmount::from_units(940 * UNITS_PER_CENT)
        );
        let diff = (m.merged_tax.floor_units() - m.original_tax.floor_units()).abs();
        assert!(diff < UNITS_PER_CENT, "écart {diff}");
        // Négatif (concordance) : symétrique.
        let n = merge_acquisitions(&[rt(810, -10_000), rt(260, -5_000)])
            .unwrap()
            .unwrap();
        assert_eq!(n.line, rt(810, -11_605));
    }
}
