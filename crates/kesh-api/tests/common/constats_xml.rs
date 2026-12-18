//! Les constatations de la crate `kesh-vat`, **provoquées** par des appels
//! directs à `kesh_vat::generate` sur des `VatReturn` construits (Story 83-5b,
//! AC-9) : chaque `FindingCode` atteignable, et chaque couple (code, règle) que
//! la crate émet. La garde G34 (`textes_coherents.rs`) en tire, pour chaque
//! constatation rendue, les valeurs qu'elle porte — les variables d'une clé de
//! message n'en sont qu'un sous-ensemble — et l'inventaire clos des codes et
//! des couples provoqués.
//!
//! `CALCULATION_OVERFLOW` n'est atteint par aucune entrée construite : les
//! calculs de la crate sont en `i128` (`crates/kesh-vat/src/tax.rs`, `tax_of` :
//! base en `i64` × taux ≤ 10 000 × 10⁶, loin de 1,7·10³⁸), et les montants
//! d'entrée bornés par `checks::form` (`MAX_ABS_CENTS`) ; il est exempté de
//! l'inventaire ([`CODES_EXEMPTES`]).
//!
//! Inclus par `#[path = "common/constats_xml.rs"] mod constats_xml;` — pas par
//! `mod common;`. Fixtures fictives (UID de la plage `CHE10000…`).

#![allow(dead_code)]

use kesh_vat::{
    ActivityId, ActivityTurnover, Amount, Date, EffectiveMethod, Finding, FindingCode,
    FormOfReporting, GeneralInformation, GrossOrNet, Options, OtherFlowsOfFunds, RatedTurnover,
    ReportingMethod, Rounding, SendingApplication, SimpleTaxRateMethod, SimpleVariant,
    SubmissionType, TaxRate, Timestamp, TurnoverComputation, Uid, VatReturn,
};

/// Les douze codes de la crate. Le `match` de [`rang`] est exhaustif sans
/// joker : un code ajouté à la crate ne compile pas sans sa place ici.
pub const TOUS_LES_CODES: [FindingCode; 12] = [
    FindingCode::Form,
    FindingCode::Tva0003,
    FindingCode::Tva0005,
    FindingCode::Tva0006,
    FindingCode::Tva0007,
    FindingCode::UidCheckDigit,
    FindingCode::ActivityId,
    FindingCode::SimpleMethodBefore2025,
    FindingCode::DuplicateRate,
    FindingCode::Portal383MixedRates,
    FindingCode::Portal500510FalseDifference,
    FindingCode::CalculationOverflow,
];

/// La place d'un code dans [`TOUS_LES_CODES`].
pub fn rang(code: FindingCode) -> usize {
    match code {
        FindingCode::Form => 0,
        FindingCode::Tva0003 => 1,
        FindingCode::Tva0005 => 2,
        FindingCode::Tva0006 => 3,
        FindingCode::Tva0007 => 4,
        FindingCode::UidCheckDigit => 5,
        FindingCode::ActivityId => 6,
        FindingCode::SimpleMethodBefore2025 => 7,
        FindingCode::DuplicateRate => 8,
        FindingCode::Portal383MixedRates => 9,
        FindingCode::Portal500510FalseDifference => 10,
        FindingCode::CalculationOverflow => 11,
    }
}

/// Les codes qu'aucune entrée construite n'atteint (voir l'en-tête).
pub const CODES_EXEMPTES: [FindingCode; 1] = [FindingCode::CalculationOverflow];

/// Les couples (code, règle) que la crate émet, relevés à la tête par
/// `grep -n '"rule"' crates/kesh-vat/src/checks.rs crates/kesh-vat/src/lib.rs`
/// (dix sites, neuf couples distincts : `amount_bound` est émis à deux sites).
pub const COUPLES_DE_LA_CRATE: [(FindingCode, &str); 9] = [
    (FindingCode::Form, "length"),
    (FindingCode::Form, "xml_char"),
    (FindingCode::Form, "period_order"),
    (FindingCode::Form, "amount_bound"),
    (FindingCode::Form, "max_lines"),
    (FindingCode::Tva0003, "month_bounds"),
    (FindingCode::Tva0003, "duration"),
    (FindingCode::ActivityId, "unknown_technical_id"),
    (FindingCode::ActivityId, "technical_rate"),
];

fn chf(cents: i64) -> Amount {
    Amount::from_cents(cents)
}

fn taux(h: u32) -> TaxRate {
    TaxRate::from_hundredths(h).unwrap()
}

/// Un décompte juste, en méthode effective, du deuxième trimestre 2025 : une
/// vente de 1000 au taux normal.
pub fn decompte_juste() -> VatReturn {
    VatReturn {
        general: GeneralInformation {
            uid: Uid::parse("CHE100000012").unwrap(),
            organisation_name: "Société Fictive SA".into(),
            generation_time: Timestamp::parse("2026-01-15T10:00:00Z").unwrap(),
            reporting_period_from: Date::new(2025, 4, 1).unwrap(),
            reporting_period_till: Date::new(2025, 6, 30).unwrap(),
            type_of_submission: SubmissionType::FirstFiling,
            form_of_reporting: FormOfReporting::Agreed,
            business_reference_id: "kesh-2025-04-01_2025-06-30-1".into(),
            sending_application: SendingApplication {
                manufacturer: "Kesh".into(),
                product: "Kesh".into(),
                product_version: "0.0.0".into(),
            },
        },
        turnover: TurnoverComputation {
            total_consideration: chf(100_000),
            supplies_to_foreign_countries: None,
            supplies_abroad: None,
            transfer_notification_procedure: None,
            supplies_exempt_from_tax: None,
            reduction_of_consideration: None,
            various_deduction: None,
        },
        method: ReportingMethod::Effective(EffectiveMethod {
            gross_or_net: GrossOrNet::Net,
            opted: None,
            supplies_per_tax_rate: vec![RatedTurnover {
                tax_rate: taux(810),
                turnover: chf(100_000),
            }],
            acquisition_tax: Vec::new(),
            input_tax_material_and_services: None,
            input_tax_investments: None,
            subsequent_input_tax_deduction: None,
            input_tax_corrections: None,
            input_tax_reductions: None,
        }),
        payable_tax: None,
        other_flows: OtherFlowsOfFunds::default(),
    }
}

fn effective(r: &mut VatReturn) -> &mut EffectiveMethod {
    match &mut r.method {
        ReportingMethod::Effective(e) => e,
        ReportingMethod::SimpleTaxRate(_) => unreachable!("méthode effective"),
    }
}

/// Un décompte en méthode des taux de la dette fiscale nette, d'une activité.
fn decompte_simple(activite: &str, h: u32, du: (u16, u8, u8)) -> VatReturn {
    let mut r = decompte_juste();
    r.general.reporting_period_from = Date::new(du.0, du.1, du.2).unwrap();
    r.general.reporting_period_till = Date::new(du.0, du.1 + 5, 30).unwrap();
    r.method = ReportingMethod::SimpleTaxRate(SimpleTaxRateMethod {
        variant: SimpleVariant::NetTaxRate,
        supplies_per_activity: vec![ActivityTurnover {
            activity_id: ActivityId::parse(activite).unwrap(),
            tax_rate: taux(h),
            turnover: chf(100_000),
        }],
        acquisition_tax: Vec::new(),
        input_tax_corrections: None,
    });
    r
}

/// Les décomptes qui provoquent chaque constatation, nommés.
pub fn decomptes_provocateurs() -> Vec<(&'static str, VatReturn)> {
    let mut v = Vec::new();
    v.push(("juste (remarque 500/510)", decompte_juste()));

    let mut r = decompte_juste();
    r.general.organisation_name = String::new();
    v.push(("FORM length", r));

    let mut r = decompte_juste();
    r.general.organisation_name = "Société\u{1}".into();
    v.push(("FORM xml_char", r));

    let mut r = decompte_juste();
    r.general.reporting_period_from = Date::new(2025, 7, 1).unwrap();
    v.push(("FORM period_order", r));

    let mut r = decompte_juste();
    r.turnover.total_consideration = chf(100_000_000_000_000_000);
    v.push(("FORM amount_bound", r));

    let mut r = decompte_juste();
    effective(&mut r).supplies_per_tax_rate = (0..101)
        .map(|i| RatedTurnover {
            tax_rate: taux(100 + i),
            turnover: chf(1),
        })
        .collect();
    v.push(("FORM max_lines", r));

    let mut r = decompte_juste();
    r.general.reporting_period_from = Date::new(2025, 4, 15).unwrap();
    v.push(("TVA-0003 month_bounds", r));

    let mut r = decompte_juste();
    r.general.reporting_period_till = Date::new(2025, 5, 31).unwrap();
    v.push(("TVA-0003 duration", r));

    let mut r = decompte_juste();
    r.turnover.total_consideration = chf(200_000);
    v.push(("TVA-0005", r));

    let mut r = decompte_juste();
    r.payable_tax = Some(chf(1));
    v.push(("TVA-0006", r));

    let mut r = decompte_juste();
    effective(&mut r).supplies_per_tax_rate[0].tax_rate = taux(500);
    v.push(("TVA-0007", r));

    let mut r = decompte_juste();
    r.general.uid = Uid::parse("CHE100000013").unwrap();
    v.push(("UID_CHECK_DIGIT", r));

    v.push((
        "ACTIVITY_ID unknown_technical_id",
        decompte_simple("T0099", 50, (2025, 1, 1)),
    ));
    v.push((
        "ACTIVITY_ID technical_rate",
        decompte_simple("T0001", 9999, (2025, 1, 1)),
    ));
    v.push((
        "SIMPLE_METHOD_BEFORE_2025",
        decompte_simple("12345", 50, (2024, 1, 1)),
    ));

    let mut r = decompte_juste();
    effective(&mut r).supplies_per_tax_rate = vec![
        RatedTurnover {
            tax_rate: taux(810),
            turnover: chf(50_000),
        },
        RatedTurnover {
            tax_rate: taux(810),
            turnover: chf(50_000),
        },
    ];
    v.push(("DUPLICATE_RATE", r));

    let mut r = decompte_juste();
    effective(&mut r).acquisition_tax = vec![
        RatedTurnover {
            tax_rate: taux(810),
            turnover: chf(10_000),
        },
        RatedTurnover {
            tax_rate: taux(260),
            turnover: chf(10_000),
        },
    ];
    v.push(("PORTAL_383_MIXED_RATES", r));
    v
}

/// Toutes les constatations provoquées (refus, avertissements et remarques),
/// chacune avec le nom de son décompte.
pub fn constatations_provoquees() -> Vec<(&'static str, Finding)> {
    let options = Options {
        rounding: Rounding::Cent,
        business_checks: true,
    };
    let mut out = Vec::new();
    for (nom, r) in decomptes_provocateurs() {
        match kesh_vat::generate(&r, &options) {
            Ok(d) => out.extend(d.warnings.into_iter().chain(d.notices).map(|f| (nom, f))),
            Err(rej) => out.extend(rej.errors.into_iter().chain(rej.warnings).map(|f| (nom, f))),
        }
    }
    out
}

/// La règle d'une constatation, s'il y en a une.
pub fn regle(f: &Finding) -> Option<&str> {
    f.params
        .iter()
        .find(|(n, _)| *n == "rule")
        .map(|(_, v)| v.as_str())
}
