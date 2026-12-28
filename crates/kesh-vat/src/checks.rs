//! Les contrôles : de forme (ce que le XSD exige, toujours) et métier (ceux de la norme § 7 que
//! l'application de l'AFC refait à l'import, et les remarques du portail).
//!
//! Chaque constatation porte un code stable ([`FindingCode`]) et un message en français. Les
//! points de droit non confirmés sont des constantes nommées, qu'on corrige en un seul endroit.

use std::collections::BTreeSet;
use std::fmt;

use crate::amount::{Amount, TaxRate};
use crate::date::Date;
use crate::model::{ActivityId, ReportingMethod, SimpleVariant, SubmissionType, VatReturn};
use crate::xml::token;

/// Taux légaux publiés par l'AFC (TVA-0007 ; source : taux de TVA publiés par l'AFC, art. 25 LTVA),
/// en centièmes de pour cent : ceux en vigueur depuis
/// le 01.01.2024 (8,1 ; 2,6 ; 3,8) et ceux de 2018 à 2023 (7,7 ; 2,5 ; 3,7), une prestation
/// antérieure pouvant se déclarer dans une période ultérieure.
pub const PUBLISHED_RATES: [TaxRate; 6] = [
    TaxRate::new_const(810),
    TaxRate::new_const(260),
    TaxRate::new_const(380),
    TaxRate::new_const(770),
    TaxRate::new_const(250),
    TaxRate::new_const(370),
];

/// Codes d'activité techniques et leur taux (norme, tableau 15) : prestations de 2024
/// (`T0001` à `T0010`) et de 2023 (`T0011` à `T0020`) déclarées dans une période dès 2025.
pub const TECHNICAL_ACTIVITY_IDS: [(&str, TaxRate); 20] = [
    ("T0001", TaxRate::new_const(10)),
    ("T0002", TaxRate::new_const(60)),
    ("T0003", TaxRate::new_const(130)),
    ("T0004", TaxRate::new_const(210)),
    ("T0005", TaxRate::new_const(300)),
    ("T0006", TaxRate::new_const(370)),
    ("T0007", TaxRate::new_const(450)),
    ("T0008", TaxRate::new_const(530)),
    ("T0009", TaxRate::new_const(620)),
    ("T0010", TaxRate::new_const(680)),
    ("T0011", TaxRate::new_const(10)),
    ("T0012", TaxRate::new_const(60)),
    ("T0013", TaxRate::new_const(120)),
    ("T0014", TaxRate::new_const(200)),
    ("T0015", TaxRate::new_const(280)),
    ("T0016", TaxRate::new_const(350)),
    ("T0017", TaxRate::new_const(430)),
    ("T0018", TaxRate::new_const(510)),
    ("T0019", TaxRate::new_const(590)),
    ("T0020", TaxRate::new_const(650)),
];

/// Le taux fixé par la norme (tableau 15) pour un code d'activité technique ; `None` pour un code
/// à cinq chiffres ou un code technique inconnu. Seul accès à [`TECHNICAL_ACTIVITY_IDS`] (Story
/// 86-1a, AC-9) : le contrôle métier du XML et la règle du taux net de `kesh-core` le lisent.
pub fn technical_rate(id: &ActivityId) -> Option<TaxRate> {
    if !id.is_technical() {
        return None;
    }
    TECHNICAL_ACTIVITY_IDS
        .iter()
        .find(|(code, _)| *code == id.as_str())
        .map(|(_, rate)| *rate)
}

/// Premier jour d'une période qui peut se décompter en `simpleTaxRateMethod` (norme § 5.3.6 et
/// tableau 1 ; date de la norme, confirmée par son texte).
pub const SIMPLE_METHOD_FIRST_DAY: (u16, u8, u8) = (2025, 1, 1);

/// Durées admises (en mois) d'une période en méthode effective : mois, trimestre, année
/// (norme § 7.3, TVA-0003).
pub const PERIOD_MONTHS_EFFECTIVE: [i32; 3] = [1, 3, 12];
/// Durées admises en méthode des taux de la dette fiscale nette : semestre, année (norme § 7.3,
/// TVA-0003).
pub const PERIOD_MONTHS_NET_TAX_RATE: [i32; 2] = [6, 12];
/// Durées admises en méthode des taux forfaitaires : trimestre, année (**point non confirmé**,
/// conception § 11 point 3 : la périodicité du taux forfaitaire).
pub const PERIOD_MONTHS_FLAT_TAX_RATE: [i32; 2] = [3, 12];
/// Durée d'une concordance annuelle : la période fiscale, une année (norme § 7.3, TVA-0003 ; l'exercice
/// annuel tient lieu d'année civile sur requête, et Kesh n'en voit que la durée).
pub const PERIOD_MONTHS_ANNUAL_RECONCILIATION: i32 = 12;

/// Borne des montants, en centimes : quinze chiffres entiers (fiche tva3-5a, D16).
pub const MAX_ABS_CENTS: u64 = 99_999_999_999_999_999;

/// Tous les montants d'entrée, nommés par leur élément.
fn amounts(ret: &VatReturn) -> Vec<(&'static str, Amount)> {
    let t = &ret.turnover;
    let mut v: Vec<(&'static str, Option<Amount>)> = vec![
        ("totalConsideration", Some(t.total_consideration)),
        (
            "suppliesToForeignCountries",
            t.supplies_to_foreign_countries,
        ),
        ("suppliesAbroad", t.supplies_abroad),
        (
            "transferNotificationProcedure",
            t.transfer_notification_procedure,
        ),
        ("suppliesExemptFromTax", t.supplies_exempt_from_tax),
        ("reductionOfConsideration", t.reduction_of_consideration),
        (
            "amountVariousDeduction",
            t.various_deduction.as_ref().map(|d| d.amount),
        ),
        ("payableTax", ret.payable_tax),
        ("subsidies", ret.other_flows.subsidies),
        ("donations", ret.other_flows.donations),
    ];
    match &ret.method {
        ReportingMethod::Effective(e) => {
            v.extend([
                ("opted", e.opted),
                (
                    "inputTaxMaterialAndServices",
                    e.input_tax_material_and_services,
                ),
                ("inputTaxInvestments", e.input_tax_investments),
                (
                    "subsequentInputTaxDeduction",
                    e.subsequent_input_tax_deduction,
                ),
                ("inputTaxCorrections", e.input_tax_corrections),
                ("inputTaxReductions", e.input_tax_reductions),
            ]);
            v.extend(
                e.supplies_per_tax_rate
                    .iter()
                    .map(|l| ("turnover", Some(l.turnover))),
            );
            v.extend(
                e.acquisition_tax
                    .iter()
                    .map(|l| ("turnover", Some(l.turnover))),
            );
        }
        ReportingMethod::SimpleTaxRate(s) => {
            v.push(("inputTaxCorrections", s.input_tax_corrections));
            v.extend(
                s.supplies_per_activity
                    .iter()
                    .map(|l| ("turnover", Some(l.turnover))),
            );
            v.extend(
                s.acquisition_tax
                    .iter()
                    .map(|l| ("turnover", Some(l.turnover))),
            );
        }
    }
    v.into_iter()
        .filter_map(|(n, a)| a.map(|a| (n, a)))
        .collect()
}

/// TVA-0005 compte-t-il les bases des acquisitions (38x) ? **Non** : le texte du contrôle (§ 7.5)
/// dit « chiffres 300 – 34x », le chiffre 200 ne comprend pas les acquisitions, et un fichier ainsi
/// contrôlé a été importé par le portail sans refus ; le tableau 27 (§ 6.4), qui liste aussi
/// `acquisitionTax`, diverge du texte. **Point non confirmé** (fiche tva3-5a, D17).
pub const TVA_0005_COUNTS_ACQUISITIONS: bool = false;

/// Nombre maximal de lignes `suppliesPerTaxRate` (XSD : `maxOccurs="100"`).
pub const MAX_SUPPLY_LINES: usize = 100;

/// Remarque toujours rendue : le portail de l'AFC signale à tort un écart sur 500/510.
pub const PORTAL_500_510_NOTICE: &str = "Le portail de l'AFC peut afficher un avertissement \
d'écart sur le chiffre 500 ou 510 à l'import de ce fichier. Cet avertissement est connu et faux : \
le montant du fichier est égal à la somme des chiffres, calculée selon la norme eCH-0217.";

/// Code stable d'une constatation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FindingCode {
    /// Forme exigée par le XSD (longueurs, nombre de lignes, période).
    Form,
    /// TVA-0003 : durée ou bornes de la période inhabituelles (avertissement).
    Tva0003,
    /// TVA-0005 : 200 − 289 ≠ somme des chiffres d'affaires par taux.
    Tva0005,
    /// TVA-0006 : `payableTax` mal calculé.
    Tva0006,
    /// TVA-0007 : taux non publié par l'AFC.
    Tva0007,
    /// Chiffre de contrôle de l'UID faux.
    UidCheckDigit,
    /// Code d'activité technique inconnu ou à un autre taux que le sien.
    ActivityId,
    /// `simpleTaxRateMethod` pour une période antérieure au 01.01.2025.
    SimpleMethodBefore2025,
    /// Deux lignes au même taux (ou au même couple activité, taux) : la norme veut un cumul.
    DuplicateRate,
    /// Lignes 383 de taux différents réunies en une seule (avertissement).
    Portal383MixedRates,
    /// Faux écart du portail sur 500/510 (remarque constante).
    Portal500510FalseDifference,
    /// Calcul non représentable en entiers (montants ou taux hors de toute mesure).
    CalculationOverflow,
}

impl FindingCode {
    /// Code en texte, stable (pour l'API et l'audit).
    pub fn as_str(self) -> &'static str {
        match self {
            FindingCode::Form => "FORM",
            FindingCode::Tva0003 => "TVA-0003",
            FindingCode::Tva0005 => "TVA-0005",
            FindingCode::Tva0006 => "TVA-0006",
            FindingCode::Tva0007 => "TVA-0007",
            FindingCode::UidCheckDigit => "UID_CHECK_DIGIT",
            FindingCode::ActivityId => "ACTIVITY_ID",
            FindingCode::SimpleMethodBefore2025 => "SIMPLE_METHOD_BEFORE_2025",
            FindingCode::DuplicateRate => "DUPLICATE_RATE",
            FindingCode::Portal383MixedRates => "PORTAL_383_MIXED_RATES",
            FindingCode::Portal500510FalseDifference => "PORTAL_500_510_FALSE_DIFFERENCE",
            FindingCode::CalculationOverflow => "CALCULATION_OVERFLOW",
        }
    }
}

impl fmt::Display for FindingCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Une constatation : refus, avertissement ou remarque, selon la liste qui la porte.
///
/// L'écran traduit par [`Finding::code`] et [`Finding::params`] (clés i18n des quatre locales) ;
/// [`Finding::message`] n'est qu'un repli en français (fiche tva3-5a, D15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Code stable.
    pub code: FindingCode,
    /// Message de repli, en français.
    pub message: String,
    /// Valeurs nommées du message (`("rate", "8.1")`…), pour une traduction.
    pub params: Vec<(&'static str, String)>,
}

impl Finding {
    pub(crate) fn new(code: FindingCode, message: impl Into<String>) -> Finding {
        Finding {
            code,
            message: message.into(),
            params: Vec::new(),
        }
    }

    pub(crate) fn with(mut self, name: &'static str, value: impl ToString) -> Finding {
        self.params.push((name, value.to_string()));
        self
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} : {}", self.code, self.message)
    }
}

/// Caractère admis dans un texte XML 1.0 (production `Char`), hors blancs que `xs:token` réduit.
fn xml_char(c: char) -> bool {
    let u = c as u32;
    u == 0x9 || u == 0xA || u == 0xD || (u >= 0x20 && u != 0xFFFE && u != 0xFFFF)
}

fn bounded_token(errors: &mut Vec<Finding>, name: &str, value: &str, min: usize, max: usize) {
    let t = token(value);
    let n = t.chars().count();
    if n < min || n > max {
        errors.push(
            Finding::new(
                FindingCode::Form,
                format!("{name} : {n} caractères, attendu de {min} à {max}"),
            )
            .with("element", name)
            .with("rule", "length")
            .with("length", n)
            .with("min", min)
            .with("max", max),
        );
    }
    if let Some(c) = value.chars().find(|&c| !xml_char(c)) {
        errors.push(
            Finding::new(
                FindingCode::Form,
                format!("{name} : caractère interdit en XML (U+{:04X})", c as u32),
            )
            .with("element", name)
            .with("rule", "xml_char")
            .with("codepoint", format!("U+{:04X}", c as u32)),
        );
    }
}

/// Contrôles de forme : faits toujours, ils garantissent que le fichier suit le XSD.
pub(crate) fn form(ret: &VatReturn, errors: &mut Vec<Finding>) {
    let g = &ret.general;
    bounded_token(errors, "organisationName", &g.organisation_name, 1, 255);
    bounded_token(
        errors,
        "businessReferenceId",
        &g.business_reference_id,
        1,
        50,
    );
    let app = &g.sending_application;
    bounded_token(errors, "manufacturer", &app.manufacturer, 1, 30);
    bounded_token(errors, "product", &app.product, 1, 30);
    bounded_token(errors, "productVersion", &app.product_version, 1, 10);
    if let Some(v) = &ret.turnover.various_deduction {
        bounded_token(errors, "descriptionVariousDeduction", &v.description, 0, 50);
    }
    if g.reporting_period_from > g.reporting_period_till {
        errors.push(
            Finding::new(
                FindingCode::Form,
                format!(
                    "reportingPeriodFrom ({}) postérieure à reportingPeriodTill ({})",
                    g.reporting_period_from, g.reporting_period_till
                ),
            )
            .with("element", "reportingPeriodFrom")
            .with("rule", "period_order"),
        );
    }
    for (name, a) in amounts(ret) {
        if a.cents().unsigned_abs() > MAX_ABS_CENTS {
            errors.push(
                Finding::new(
                    FindingCode::Form,
                    format!("{name} : montant {a} hors de la borne de quinze chiffres entiers"),
                )
                .with("element", name)
                .with("rule", "amount_bound")
                .with("amount", a),
            );
        }
    }
    let lines = match &ret.method {
        ReportingMethod::Effective(e) => e.supplies_per_tax_rate.len(),
        ReportingMethod::SimpleTaxRate(s) => s.supplies_per_activity.len(),
    };
    if lines > MAX_SUPPLY_LINES {
        errors.push(
            Finding::new(
                FindingCode::Form,
                format!("suppliesPerTaxRate : {lines} lignes, {MAX_SUPPLY_LINES} au plus"),
            )
            .with("element", "suppliesPerTaxRate")
            .with("rule", "max_lines")
            .with("lines", lines),
        );
    }
}

/// Centimes signés, écrits en francs à deux décimales (valeur `i128`).
fn show_cents(c: i128) -> String {
    let sign = if c < 0 { "-" } else { "" };
    let a = c.unsigned_abs();
    format!("{sign}{}.{:02}", a / 100, a % 100)
}

/// Contrôles métier, sauf TVA-0006 (fait par `generate`, qui connaît l'impôt des lignes écrites).
pub(crate) fn business(ret: &VatReturn, errors: &mut Vec<Finding>, warnings: &mut Vec<Finding>) {
    let g = &ret.general;
    if !g.uid.has_valid_check_digit() {
        errors.push(
            Finding::new(
                FindingCode::UidCheckDigit,
                format!("UID {} : chiffre de contrôle faux", g.uid),
            )
            .with("uid", &g.uid),
        );
    }

    // TVA-0005 : 299 = somme des chiffres d'affaires par taux (§ 6.3 et 6.4).
    let (supplies, rated_lines): (i128, Vec<TaxRate>) = match &ret.method {
        ReportingMethod::Effective(e) => (
            e.supplies_per_tax_rate
                .iter()
                .map(|l| i128::from(l.turnover.cents()))
                .sum(),
            e.supplies_per_tax_rate
                .iter()
                .chain(&e.acquisition_tax)
                .map(|l| l.tax_rate)
                .collect(),
        ),
        ReportingMethod::SimpleTaxRate(s) => (
            s.supplies_per_activity
                .iter()
                .map(|l| i128::from(l.turnover.cents()))
                .sum(),
            s.acquisition_tax.iter().map(|l| l.tax_rate).collect(),
        ),
    };
    let acquisitions: i128 = if TVA_0005_COUNTS_ACQUISITIONS {
        match &ret.method {
            ReportingMethod::Effective(e) => &e.acquisition_tax,
            ReportingMethod::SimpleTaxRate(s) => &s.acquisition_tax,
        }
        .iter()
        .map(|l| i128::from(l.turnover.cents()))
        .sum()
    } else {
        0
    };
    let supplies = supplies + acquisitions;
    let taxable = ret.turnover.taxable_turnover_cents();
    if taxable != supplies {
        let (t, s) = (show_cents(taxable), show_cents(supplies));
        errors.push(
            Finding::new(
                FindingCode::Tva0005,
                format!("200 − 289 = {t}, mais la somme des chiffres d'affaires par taux vaut {s}"),
            )
            .with("taxable", t)
            .with("supplies", s),
        );
    }

    // TVA-0007 : taux légaux publiés (les taux nets de la méthode simple relèvent de TVA-0008).
    for r in rated_lines {
        if !PUBLISHED_RATES.contains(&r) {
            errors.push(
                Finding::new(
                    FindingCode::Tva0007,
                    format!("taux {r} % non publié par l'AFC"),
                )
                .with("rate", r),
            );
        }
    }

    match &ret.method {
        ReportingMethod::Effective(e) => {
            let mut seen = BTreeSet::new();
            for l in &e.supplies_per_tax_rate {
                if !seen.insert(l.tax_rate) {
                    errors.push(
                        Finding::new(
                            FindingCode::DuplicateRate,
                            format!(
                                "deux lignes suppliesPerTaxRate au taux {} % : les cumuler",
                                l.tax_rate
                            ),
                        )
                        .with("rate", l.tax_rate),
                    );
                }
            }
        }
        ReportingMethod::SimpleTaxRate(s) => {
            let first = Date::new(
                SIMPLE_METHOD_FIRST_DAY.0,
                SIMPLE_METHOD_FIRST_DAY.1,
                SIMPLE_METHOD_FIRST_DAY.2,
            )
            .expect("constante valide");
            if g.reporting_period_from < first {
                errors.push(
                    Finding::new(
                        FindingCode::SimpleMethodBefore2025,
                        format!(
                            "simpleTaxRateMethod pour une période qui commence le {} : réservée \
                             aux périodes dès le {first}",
                            g.reporting_period_from
                        ),
                    )
                    .with("from", g.reporting_period_from),
                );
            }
            let mut seen = BTreeSet::new();
            for l in &s.supplies_per_activity {
                if !seen.insert((l.activity_id.as_str(), l.tax_rate)) {
                    errors.push(
                        Finding::new(
                            FindingCode::DuplicateRate,
                            format!(
                                "deux lignes pour l'activité {} au taux {} % : les cumuler",
                                l.activity_id, l.tax_rate
                            ),
                        )
                        .with("activity", &l.activity_id)
                        .with("rate", l.tax_rate),
                    );
                }
                if l.activity_id.is_technical() {
                    match technical_rate(&l.activity_id) {
                        None => errors.push(
                            Finding::new(
                                FindingCode::ActivityId,
                                format!("code d'activité technique inconnu : {}", l.activity_id),
                            )
                            .with("activity", &l.activity_id)
                            .with("rule", "unknown_technical_id"),
                        ),
                        Some(rate) if rate != l.tax_rate => errors.push(
                            Finding::new(
                                FindingCode::ActivityId,
                                format!(
                                    "le code technique {} porte le taux {rate} %, non {} %",
                                    l.activity_id, l.tax_rate
                                ),
                            )
                            .with("activity", &l.activity_id)
                            .with("rule", "technical_rate")
                            .with("expected_rate", rate)
                            .with("rate", l.tax_rate),
                        ),
                        Some(_) => {}
                    }
                }
            }
        }
    }

    period(ret, warnings);
}

/// TVA-0003 : la période, en avertissement (l'AFC admet des dérogations que Kesh ne connaît pas).
fn period(ret: &VatReturn, warnings: &mut Vec<Finding>) {
    let g = &ret.general;
    let (from, till) = (g.reporting_period_from, g.reporting_period_till);
    if from > till {
        return; // déjà refusé par les contrôles de forme
    }
    if from.day() != 1 || !till.is_last_day_of_month() {
        warnings.push(
            Finding::new(
                FindingCode::Tva0003,
                format!(
                    "la période {from} – {till} ne commence pas un 1er ou ne finit pas le dernier \
                     jour d'un mois : admis seulement par dérogation (début ou fin \
                     d'assujettissement)"
                ),
            )
            .with("rule", "month_bounds")
            .with("from", from)
            .with("till", till),
        );
        return;
    }
    let months = till.month_index() - from.month_index() + 1;
    let (allowed, label, method): (&[i32], &str, &str) =
        if g.type_of_submission == SubmissionType::AnnualReconciliation {
            (
                std::slice::from_ref(&PERIOD_MONTHS_ANNUAL_RECONCILIATION),
                "une concordance annuelle",
                "annual_reconciliation",
            )
        } else {
            match &ret.method {
                ReportingMethod::Effective(_) => (
                    &PERIOD_MONTHS_EFFECTIVE,
                    "la méthode effective",
                    "effective",
                ),
                ReportingMethod::SimpleTaxRate(s) => match s.variant {
                    SimpleVariant::NetTaxRate => (
                        &PERIOD_MONTHS_NET_TAX_RATE,
                        "la méthode des taux de la dette fiscale nette",
                        "net_tax_rate",
                    ),
                    SimpleVariant::FlatTaxRate => (
                        &PERIOD_MONTHS_FLAT_TAX_RATE,
                        "la méthode des taux forfaitaires",
                        "flat_tax_rate",
                    ),
                },
            }
        };
    if !allowed.contains(&months) {
        let list = allowed
            .iter()
            .map(i32::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        warnings.push(
            Finding::new(
                FindingCode::Tva0003,
                format!(
                    "période de {months} mois ({from} – {till}) : {label} attend {list} mois, \
                     sauf dérogation accordée par l'AFC"
                ),
            )
            .with("rule", "duration")
            .with("method", method)
            .with("from", from)
            .with("till", till)
            .with("months", months)
            .with("allowed", list),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_are_consistent() {
        // Codes techniques : vingt, uniques, en ordre.
        let ids: BTreeSet<&str> = TECHNICAL_ACTIVITY_IDS.iter().map(|(i, _)| *i).collect();
        assert_eq!(ids.len(), 20);
        for (i, (id, _)) in TECHNICAL_ACTIVITY_IDS.iter().enumerate() {
            assert_eq!(*id, format!("T{:04}", i + 1));
        }
        assert_eq!(
            PUBLISHED_RATES
                .iter()
                .map(|r| r.to_string())
                .collect::<Vec<_>>(),
            ["8.1", "2.6", "3.8", "7.7", "2.5", "3.7"]
        );
    }

    #[test]
    fn technical_rate_lit_le_tableau_15() {
        let id = |s: &str| ActivityId::parse(s).unwrap();
        assert_eq!(technical_rate(&id("T0005")), Some(TaxRate::new_const(300)));
        assert_eq!(technical_rate(&id("T0001")), Some(TaxRate::new_const(10)));
        assert_eq!(technical_rate(&id("T0020")), Some(TaxRate::new_const(650)));
        assert_eq!(technical_rate(&id("T0021")), None);
        assert_eq!(technical_rate(&id("T0000")), None);
        assert_eq!(technical_rate(&id("12345")), None);
        for (code, taux) in TECHNICAL_ACTIVITY_IDS {
            assert_eq!(technical_rate(&id(code)), Some(taux), "{code}");
        }
    }

    #[test]
    fn xml_chars() {
        assert!(xml_char('a') && xml_char('\t') && xml_char('é') && xml_char('😀'));
        assert!(!xml_char('\u{0}') && !xml_char('\u{1f}') && !xml_char('\u{fffe}'));
    }
}
