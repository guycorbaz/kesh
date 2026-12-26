//! kesh-vat — le décompte de TVA suisse au format **eCH-0217 2.0.0**, le XML que le portail de
//! l'AFC importe.
//!
//! La crate est **pure** : ni I/O, ni base, ni horloge, ni dépendance. Elle reçoit les chiffres du
//! formulaire dans une structure typée ([`VatReturn`]), les contrôle et écrit le XML
//! ([`generate`]). Les montants sont des centimes entiers, les taux des centièmes de pour cent :
//! jamais de flottant.
//!
//! # Ce qu'elle couvre
//!
//! - `generalInformation` : UID, nom, horodatage, période, `typeOfSubmission` 1 (premier dépôt),
//!   2 (décompte rectificatif) ou 3 (concordance annuelle), `formOfReporting` (convenu, reçu),
//!   `businessReferenceId`, `sendingApplication` ;
//! - `effectiveReportingMethod` (méthode effective) et `simpleTaxRateMethod` (taux de la dette
//!   fiscale nette et taux forfaitaires, périodes dès le 01.01.2025) ;
//! - les contrôles de forme du XSD, et les contrôles métier TVA-0003 (en avertissement), TVA-0005,
//!   TVA-0006, TVA-0007, le chiffre de contrôle de l'UID et les codes d'activité techniques ;
//! - les remarques du portail : **une seule ligne 383** (agrégée, [`tax::merge_acquisitions`]) et
//!   le **faux écart sur 500/510** ([`checks::PORTAL_500_510_NOTICE`]) ;
//! - l'arrondi final de 500/510 au centime, ou, au choix, aux 5 centimes en faveur de l'assujetti ;
//! - les **constantes de droit** de la TDFN et du taux forfaitaire, en un seul endroit, avec le
//!   registre de celles qui restent à confirmer ([`droit`]), et le taux fixé par la norme d'un code
//!   d'activité technique ([`checks::technical_rate`]).
//!
//! # Ce qu'elle ne couvre pas
//!
//! - `netTaxRateMethod` et `flatTaxRateMethod` (périodes jusqu'au 31.12.2024) ;
//! - TVA-0001 (validité XSD : vérifiée par les tests, pas à l'exécution), TVA-0002 (méthode
//!   enregistrée à l'AFC), TVA-0004 (un seul premier dépôt par période), TVA-0008 (taux nets
//!   accordés), TVA-0009 (UID enregistré) : ils exigent des données que l'appelant détient ;
//! - le calcul des chiffres depuis le grand livre, qui revient à l'appelant.
//!
//! # Exemple
//!
//! ```
//! use kesh_vat::*;
//!
//! let ret = VatReturn {
//!     general: GeneralInformation {
//!         uid: Uid::parse("CHE-100.000.012").unwrap(),
//!         organisation_name: "Exemple Sàrl".into(),
//!         generation_time: Timestamp::parse("2026-01-15T08:00:00Z").unwrap(),
//!         reporting_period_from: Date::parse("2025-10-01").unwrap(),
//!         reporting_period_till: Date::parse("2025-12-31").unwrap(),
//!         type_of_submission: SubmissionType::FirstFiling,
//!         form_of_reporting: FormOfReporting::Agreed,
//!         business_reference_id: "2025-T4".into(),
//!         sending_application: SendingApplication {
//!             manufacturer: "Kesh".into(),
//!             product: "Kesh".into(),
//!             product_version: "0.23.0".into(),
//!         },
//!     },
//!     turnover: TurnoverComputation {
//!         total_consideration: Amount::from_cents(1_000_000),
//!         supplies_to_foreign_countries: None,
//!         supplies_abroad: None,
//!         transfer_notification_procedure: None,
//!         supplies_exempt_from_tax: None,
//!         reduction_of_consideration: None,
//!         various_deduction: None,
//!     },
//!     method: ReportingMethod::Effective(EffectiveMethod {
//!         gross_or_net: GrossOrNet::Net,
//!         opted: None,
//!         supplies_per_tax_rate: vec![RatedTurnover {
//!             tax_rate: TaxRate::parse("8.1").unwrap(),
//!             turnover: Amount::from_cents(1_000_000),
//!         }],
//!         acquisition_tax: vec![],
//!         input_tax_material_and_services: Some(Amount::from_cents(12_345)),
//!         input_tax_investments: None,
//!         subsequent_input_tax_deduction: None,
//!         input_tax_corrections: None,
//!         input_tax_reductions: None,
//!     }),
//!     payable_tax: None,
//!     other_flows: OtherFlowsOfFunds::default(),
//! };
//! let d = generate(&ret, &Options::default()).unwrap();
//! assert_eq!(d.payable_tax, Amount::from_cents(68_655)); // 810.00 − 123.45
//! assert!(d.xml.contains("<eCH-0217:payableTax>686.55</eCH-0217:payableTax>"));
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod amount;
pub mod checks;
pub mod date;
pub mod droit;
pub mod model;
pub mod tax;
pub mod uid;
pub mod xml;

pub use amount::{Amount, ParseError, TaxRate};
pub use checks::{Finding, FindingCode, technical_rate};
pub use date::{Date, Timestamp};
pub use model::{
    ActivityId, ActivityTurnover, EffectiveMethod, FormOfReporting, GeneralInformation, GrossOrNet,
    OtherFlowsOfFunds, RatedTurnover, ReportingMethod, SendingApplication, SimpleTaxRateMethod,
    SimpleVariant, SubmissionType, TurnoverComputation, VariousDeduction, VatReturn,
};
pub use tax::{ExactAmount, Overflow, Rounding};
pub use uid::Uid;

/// Les réglages de la génération.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// Arrondi de 500/510 quand la crate le calcule (`VatReturn::payable_tax` à `None`).
    pub rounding: Rounding,
    /// Contrôles métier (TVA-0003, -0005, -0006, -0007, UID, codes d'activité, taux en double,
    /// méthode simple avant 2025). Vrai par défaut. **Le code de production le laisse à vrai** :
    /// seule la régénération de l'exemple officiel de la norme, aux chiffres de remplissage, les
    /// coupe. Les contrôles de forme se font toujours.
    pub business_checks: bool,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            rounding: Rounding::Cent,
            business_checks: true,
        }
    }
}

/// Un décompte accepté.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    /// Le fichier XML, UTF-8 sans BOM.
    pub xml: String,
    /// Le montant de 500 (positif) ou 510 (négatif), tel qu'écrit.
    pub payable_tax: Amount,
    /// Avertissements : le fichier est écrit, mais un point est à vérifier.
    pub warnings: Vec<Finding>,
    /// Remarques constantes à montrer à l'écran de dépôt (le faux écart 500/510 du portail).
    pub notices: Vec<Finding>,
}

/// Un décompte refusé : tous les refus, réunis, et les avertissements constatés.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejection {
    /// Refus : aucun fichier n'est écrit.
    pub errors: Vec<Finding>,
    /// Avertissements constatés en même temps.
    pub warnings: Vec<Finding>,
}

impl std::fmt::Display for Rejection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let all: Vec<String> = self.errors.iter().map(Finding::to_string).collect();
        write!(f, "décompte refusé : {}", all.join(" ; "))
    }
}

impl std::error::Error for Rejection {}

/// Contrôle le décompte et écrit son XML.
///
/// Dans l'ordre : contrôles de forme (toujours) ; contrôles métier si
/// [`Options::business_checks`] (TVA-0007 sur les lignes d'origine) ; agrégation des lignes
/// `acquisitionTax` en une seule (ligne 383, avertissement si des taux différents sont réunis) ;
/// 500/510 calculé sur les lignes écrites avec [`Options::rounding`], ou contrôlé s'il est fourni
/// (TVA-0006 : arrondi commercial au centime ou aux 5 centimes en faveur de l'assujetti, sur les
/// **lignes écrites**, comme l'AFC le recalcule ; `rounding` est alors ignoré). Tous les refus
/// sont réunis. L'écran du formulaire affiche [`Declaration::payable_tax`], qui est celui du XML.
pub fn generate(ret: &VatReturn, opts: &Options) -> Result<Declaration, Rejection> {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    checks::form(ret, &mut errors);
    if opts.business_checks {
        checks::business(ret, &mut errors, &mut warnings);
    }
    let overflow = || {
        Finding::new(
            FindingCode::CalculationOverflow,
            "le calcul de l'impôt dépasse les entiers représentables",
        )
    };

    // Ligne 383 : une seule ligne écrite, quelle que soit la méthode.
    let mut written = ret.clone();
    let acquisitions = match &mut written.method {
        ReportingMethod::Effective(e) => &mut e.acquisition_tax,
        ReportingMethod::SimpleTaxRate(s) => &mut s.acquisition_tax,
    };
    match tax::merge_acquisitions(acquisitions) {
        Err(tax::Overflow) => errors.push(overflow()),
        Ok(None) => {}
        Ok(Some(m)) => {
            if m.rates.len() > 1 {
                let rates = m
                    .rates
                    .iter()
                    .map(|r| format!("{r} %"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let diff = format_exact(m.merged_tax.floor_units() - m.original_tax.floor_units());
                warnings.push(
                    Finding::new(
                        FindingCode::Portal383MixedRates,
                        format!(
                            "le portail ne garde qu'une ligne d'impôt sur les acquisitions : les \
                             taux {rates} sont réunis en une ligne à {} % de base {} ; écart \
                             d'impôt {diff} franc",
                            m.line.tax_rate, m.line.turnover
                        ),
                    )
                    .with("rates", rates)
                    .with("rate", m.line.tax_rate)
                    .with("turnover", m.line.turnover)
                    .with("difference", diff),
                );
            }
            *acquisitions = vec![m.line];
        }
    }

    let payable = match (ret.payable_tax, tax::exact_tax(&written.method)) {
        (_, Err(tax::Overflow)) => {
            errors.push(overflow());
            None
        }
        (None, Ok(exact)) => match tax::round(exact, opts.rounding) {
            Ok(p) => Some(p),
            Err(tax::Overflow) => {
                errors.push(overflow());
                None
            }
        },
        (Some(p), Ok(exact)) => {
            if opts.business_checks {
                match tax::admissible_roundings(exact) {
                    Err(tax::Overflow) => errors.push(overflow()),
                    Ok(admissible) if !admissible.contains(&p) => {
                        let [cent, five] = admissible;
                        errors.push(
                            Finding::new(
                                FindingCode::Tva0006,
                                format!(
                                    "payableTax {p} : le calcul sur les lignes écrites donne {cent} \
                                     (au centime) ou {five} (aux 5 centimes en faveur de \
                                     l'assujetti)"
                                ),
                            )
                            .with("payable", p)
                            .with("cent", cent)
                            .with("five_cents", five),
                        );
                    }
                    Ok(_) => {}
                }
            }
            Some(p)
        }
    };

    // D16 : les montants **calculés** (500/510 quand la crate le calcule, base 383 issue d'une
    // agrégation) restent dans la borne des entrées ; un montant d'entrée est déjà contrôlé par
    // `checks::form`. Limite connue : une ligne 383 d'entrée hors borne, agrégée avec une autre au
    // même taux, est signalée deux fois (en entrée et en ligne écrite).
    let mut computed: Vec<(&'static str, Amount)> = Vec::new();
    if ret.payable_tax.is_none() {
        computed.extend(payable.map(|p| ("payableTax", p)));
    }
    let (given, written_lines) = match (&ret.method, &written.method) {
        (ReportingMethod::Effective(a), ReportingMethod::Effective(b)) => {
            (&a.acquisition_tax, &b.acquisition_tax)
        }
        (ReportingMethod::SimpleTaxRate(a), ReportingMethod::SimpleTaxRate(b)) => {
            (&a.acquisition_tax, &b.acquisition_tax)
        }
        _ => unreachable!("la méthode écrite est un clone de la méthode d'entrée"),
    };
    if given != written_lines {
        computed.extend(written_lines.iter().map(|l| ("acquisitionTax", l.turnover)));
    }
    for (name, a) in computed {
        if a.cents().unsigned_abs() > checks::MAX_ABS_CENTS {
            errors.push(
                Finding::new(
                    FindingCode::Form,
                    format!(
                        "{name} : montant calculé {a} hors de la borne de quinze chiffres entiers"
                    ),
                )
                .with("element", name)
                .with("rule", "amount_bound")
                .with("amount", a),
            );
        }
    }

    match payable {
        Some(payable) if errors.is_empty() => Ok(Declaration {
            xml: xml::write(&written, payable),
            payable_tax: payable,
            warnings,
            notices: vec![Finding::new(
                FindingCode::Portal500510FalseDifference,
                checks::PORTAL_500_510_NOTICE,
            )],
        }),
        _ => {
            debug_assert!(!errors.is_empty(), "un refus porte au moins une erreur");
            Err(Rejection { errors, warnings })
        }
    }
}

/// Montant exact en francs, à six décimales (pour un message).
fn format_exact(v: i128) -> String {
    // 10⁻¹² franc → 10⁻⁶ franc, arrondi vers zéro : suffisant pour dire un écart sous le centime.
    let micro = v / 1_000_000;
    let sign = if micro < 0 { "-" } else { "" };
    let a = micro.unsigned_abs();
    format!("{sign}{}.{:06}", a / 1_000_000, a % 1_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_formatting() {
        assert_eq!(format_exact(0), "0.000000");
        assert_eq!(format_exact(-4_200_000_000), "-0.004200");
        assert_eq!(format_exact(1_500_000_000_000), "1.500000");
    }
}
