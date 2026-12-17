//! Chaque refus et chaque avertissement, nommé par son code (fiche tva3-5a, AC5 à AC8).

mod common;

use common::*;
use kesh_vat::*;

fn rejected(ret: &VatReturn) -> Rejection {
    generate(ret, &Options::default()).expect_err("refus attendu")
}

fn codes(f: &[Finding]) -> Vec<FindingCode> {
    f.iter().map(|x| x.code).collect()
}

fn only_error(ret: &VatReturn, code: FindingCode) -> Rejection {
    let r = rejected(ret);
    assert_eq!(codes(&r.errors), vec![code], "{:?}", r.errors);
    r
}

fn warnings_of(ret: &VatReturn) -> Vec<Finding> {
    generate(ret, &Options::default())
        .unwrap_or_else(|r| panic!("{r}"))
        .warnings
}

fn effective_mut(ret: &mut VatReturn) -> &mut EffectiveMethod {
    match &mut ret.method {
        ReportingMethod::Effective(e) => e,
        _ => unreachable!("cas effectif attendu"),
    }
}

fn simple_mut(ret: &mut VatReturn) -> &mut SimpleTaxRateMethod {
    match &mut ret.method {
        ReportingMethod::SimpleTaxRate(s) => s,
        _ => unreachable!("cas simple attendu"),
    }
}

// --- Forme (toujours) -------------------------------------------------------------------------

/// Un seul refus, de forme, sur cet élément et cette règle (le code seul ne dit pas lequel).
fn form_error(ret: &VatReturn, element: &str, rule: &str) {
    let r = only_error(ret, FindingCode::Form);
    let p = &r.errors[0].params;
    assert!(p.contains(&("element", element.to_string())), "{p:?}");
    assert!(p.contains(&("rule", rule.to_string())), "{p:?}");
}

fn no_business() -> Options {
    Options {
        business_checks: false,
        ..Options::default()
    }
}

#[test]
fn form_lengths_and_characters() {
    let mut ret = effective_net_first_filing();
    ret.general.organisation_name = "x".repeat(256);
    form_error(&ret, "organisationName", "length");
    // 255 après réduction des blancs : admis.
    ret.general.organisation_name = format!("  {}  ", "x".repeat(255));
    assert!(generate(&ret, &Options::default()).is_ok());

    let mut ret = effective_net_first_filing();
    ret.general.business_reference_id = " \t ".into();
    form_error(&ret, "businessReferenceId", "length");
    ret.general.business_reference_id = "x".repeat(50);
    assert!(generate(&ret, &Options::default()).is_ok());
    ret.general.business_reference_id = "x".repeat(51);
    form_error(&ret, "businessReferenceId", "length");

    let mut ret = effective_net_first_filing();
    ret.general.sending_application.product_version = "0.23.0-beta".into(); // 11
    form_error(&ret, "productVersion", "length");
    ret.general.sending_application.product_version = "0.23.0-rc1".into(); // 10 : admis
    assert!(generate(&ret, &Options::default()).is_ok());

    let mut ret = effective_net_first_filing();
    ret.general.organisation_name = "Atelier\u{1}Fictif".into();
    form_error(&ret, "organisationName", "xml_char");
    // Une tabulation est un blanc XML : réduite, admise.
    ret.general.organisation_name = "Atelier\tFictif".into();
    assert!(generate(&ret, &Options::default()).is_ok());

    let mut ret = effective_net_first_filing();
    ret.turnover.various_deduction = Some(VariousDeduction {
        amount: chf("0"),
        description: "d".repeat(51),
    });
    form_error(&ret, "descriptionVariousDeduction", "length");
    // Chaîne vide : admise (minLength 0), écrite comme chaîne vide explicite.
    ret.turnover.various_deduction = Some(VariousDeduction {
        amount: chf("0"),
        description: String::new(),
    });
    let d = generate(&ret, &Options::default()).unwrap();
    assert!(
        d.xml.contains(
            "<eCH-0217:descriptionVariousDeduction></eCH-0217:descriptionVariousDeduction>"
        )
    );
}

#[test]
fn form_period_lines_and_amount_bounds() {
    let mut ret = effective_net_first_filing();
    ret.general.reporting_period_from = Date::parse("2026-01-01").unwrap();
    form_error(&ret, "reportingPeriodFrom", "period_order");

    // 101 lignes, dans les deux méthodes (100 admises).
    let mut ret = effective_net_first_filing();
    effective_mut(&mut ret).supplies_per_tax_rate = (0..101).map(|_| line("8.1", "0")).collect();
    let r = generate(&ret, &no_business()).unwrap_err();
    assert_eq!(codes(&r.errors), vec![FindingCode::Form]);
    let p = &r.errors[0].params;
    assert!(p.contains(&("rule", "max_lines".to_string())), "{p:?}");
    assert!(
        p.contains(&("element", "suppliesPerTaxRate".to_string())),
        "{p:?}"
    );
    effective_mut(&mut ret).supplies_per_tax_rate.pop();
    assert!(generate(&ret, &no_business()).is_ok());
    let mut ret = simple_net_tax_rate();
    simple_mut(&mut ret).supplies_per_activity = (0..101)
        .map(|i| activity(&format!("{:05}", 10_000 + i), "6.2", "0"))
        .collect();
    let r = generate(&ret, &no_business()).unwrap_err();
    assert_eq!(codes(&r.errors), vec![FindingCode::Form]);
    let p = &r.errors[0].params;
    assert!(p.contains(&("rule", "max_lines".to_string())), "{p:?}");
    assert!(
        p.contains(&("element", "suppliesPerTaxRate".to_string())),
        "{p:?}"
    );
    simple_mut(&mut ret).supplies_per_activity.pop();
    assert!(generate(&ret, &no_business()).is_ok());
    // Période d'un jour (from = till) : admise par la forme (avertie par TVA-0003).
    let mut ret = effective_net_first_filing();
    ret.general.reporting_period_from = Date::parse("2025-12-31").unwrap();
    assert!(generate(&ret, &Options::default()).is_ok());

    let mut ret = effective_net_first_filing();
    ret.other_flows.donations = Some(Amount::from_cents(100_000_000_000_000_000));
    form_error(&ret, "donations", "amount_bound");
    ret.other_flows.donations = Some(Amount::from_cents(99_999_999_999_999_999));
    assert!(generate(&ret, &Options::default()).is_ok());
}

#[test]
fn form_checks_hold_even_without_business_checks() {
    let mut ret = effective_net_first_filing();
    ret.general.organisation_name = String::new();
    ret.general.uid = Uid::parse("CHE101000010").unwrap(); // refus métier, coupé
    let r = generate(&ret, &no_business()).unwrap_err();
    assert_eq!(codes(&r.errors), vec![FindingCode::Form]);
}

// --- Métier ---------------------------------------------------------------------------------

#[test]
fn tva_0005_taxable_turnover() {
    let mut ret = effective_net_first_filing();
    ret.turnover.total_consideration = chf("150000.01");
    let r = only_error(&ret, FindingCode::Tva0005);
    assert!(
        r.errors[0].message.contains("124000.01"),
        "{}",
        r.errors[0].message
    );
    // Méthode simple aussi.
    let mut ret = simple_net_tax_rate();
    ret.turnover.total_consideration = chf("64499.99");
    only_error(&ret, FindingCode::Tva0005);
}

#[test]
fn tva_0005_does_not_count_acquisitions() {
    // D17 : une ligne 383 n'entre pas dans 299.
    let mut ret = effective_net_first_filing();
    effective_mut(&mut ret).acquisition_tax = vec![line("8.1", "50000")];
    assert!(generate(&ret, &Options::default()).is_ok());
}

#[test]
fn tva_0006_payable_tax_given() {
    let mut ret = effective_net_first_filing();
    ret.payable_tax = Some(chf("5515"));
    assert!(generate(&ret, &Options::default()).is_ok());
    ret.payable_tax = Some(chf("5515.05"));
    only_error(&ret, FindingCode::Tva0006);
    // Les deux arrondis sont admis : 99,69936 → 99,70 ou 99,65.
    let mut ret = effective_gross_corrective();
    let mut e = effective(GrossOrNet::Net);
    e.supplies_per_tax_rate = vec![line("8.1", "1234.56")];
    e.input_tax_material_and_services = Some(chf("0.30"));
    ret.method = ReportingMethod::Effective(e);
    ret.turnover = turnover("1234.56");
    for ok in ["99.70", "99.65"] {
        ret.payable_tax = Some(chf(ok));
        let d = generate(&ret, &Options::default()).unwrap();
        assert_eq!(
            d.payable_tax,
            chf(ok),
            "rounding ignoré quand le montant est fourni"
        );
    }
    ret.payable_tax = Some(chf("99.69"));
    only_error(&ret, FindingCode::Tva0006);
}

#[test]
fn tva_0006_half_cent_tie_rounds_away_from_zero() {
    // 12 345,00 à 8,1 % net = 999,945 exactement : arrondi commercial (glossaire de la norme).
    let mut ret = effective_gross_corrective();
    let mut e = effective(GrossOrNet::Net);
    e.supplies_per_tax_rate = vec![line("8.1", "12345")];
    ret.method = ReportingMethod::Effective(e);
    ret.turnover = turnover("12345");
    assert_eq!(
        generate(&ret, &Options::default()).unwrap().payable_tax,
        chf("999.95")
    );
    for ok in ["999.95", "999.90"] {
        ret.payable_tax = Some(chf(ok));
        assert!(generate(&ret, &Options::default()).is_ok(), "{ok}");
    }
    ret.payable_tax = Some(chf("999.94"));
    only_error(&ret, FindingCode::Tva0006);
    // En négatif aussi (avoir) : −999,945 → −999,95 (loin de zéro, en faveur de l'assujetti).
    let mut e = effective(GrossOrNet::Net);
    e.supplies_per_tax_rate = vec![line("8.1", "-12345")];
    ret.method = ReportingMethod::Effective(e);
    ret.turnover = turnover("-12345");
    ret.payable_tax = None;
    assert_eq!(
        generate(&ret, &Options::default()).unwrap().payable_tax,
        chf("-999.95")
    );
    ret.payable_tax = Some(chf("-999.94"));
    only_error(&ret, FindingCode::Tva0006);
}

#[test]
fn tva_0006_is_checked_on_the_written_383_line_not_the_original_lines() {
    // Le seul cas où les deux calculs divergent (common::effective_mixed_383) : 5 280,16 écrit,
    // 5 280,17 sur les lignes d'origine, refusé.
    let mut ret = effective_mixed_383();
    let d = generate(&ret, &Options::default()).unwrap();
    assert_eq!(d.payable_tax, chf("5280.16"));
    assert!(
        d.xml
            .contains("<eCH-0217:turnover>100.80</eCH-0217:turnover>")
    );
    ret.payable_tax = Some(chf("5280.16"));
    assert!(generate(&ret, &Options::default()).is_ok());
    ret.payable_tax = Some(chf("5280.17"));
    only_error(&ret, FindingCode::Tva0006);
}

#[test]
fn computed_payable_tax_stays_within_the_bound() {
    // Treize lignes de 999 999 999 999 999 fr. à 8,1 %, chacune dans la borne : l'impôt calculé,
    // environ 1,05 × 10¹⁵ fr., la dépasse. Contrôles métier coupés (taux en double, TVA-0005)
    // pour isoler la borne des montants calculés (D16).
    let mut ret = effective_net_first_filing();
    effective_mut(&mut ret).supplies_per_tax_rate =
        (0..13).map(|_| line("8.1", "999999999999999")).collect();
    let r = generate(&ret, &no_business()).unwrap_err();
    assert_eq!(codes(&r.errors), vec![FindingCode::Form], "{:?}", r.errors);
    let p = &r.errors[0].params;
    assert!(p.contains(&("element", "payableTax".to_string())), "{p:?}");
    // Un 500 fourni hors borne n'est signalé qu'une fois (par la forme, comme une entrée).
    let mut ret = effective_net_first_filing();
    ret.payable_tax = Some(Amount::from_cents(100_000_000_000_000_000));
    let r = generate(&ret, &no_business()).unwrap_err();
    assert_eq!(r.errors.len(), 1, "{:?}", r.errors);
}

#[test]
fn calculation_overflow_is_a_refusal() {
    // Cent taux bruts distincts (contrôles métier coupés) : le dénominateur commun déborde.
    let mut ret = effective_gross_corrective();
    let mut e = effective(GrossOrNet::Gross);
    e.supplies_per_tax_rate = (1..=100)
        .map(|h| RatedTurnover {
            tax_rate: TaxRate::from_hundredths(h).unwrap(),
            turnover: chf("0.01"),
        })
        .collect();
    ret.method = ReportingMethod::Effective(e);
    ret.turnover = turnover("1");
    let r = generate(&ret, &no_business()).unwrap_err();
    assert_eq!(codes(&r.errors), vec![FindingCode::CalculationOverflow]);
}

#[test]
fn computed_amounts_stay_within_the_bound() {
    // Deux lignes 383 au même taux, chacune dans la borne : la ligne écrite la dépasse.
    let mut ret = effective_net_first_filing();
    effective_mut(&mut ret).acquisition_tax = vec![
        line("8.1", "900000000000000"),
        line("8.1", "900000000000000"),
    ];
    let r = rejected(&ret);
    assert!(
        r.errors.iter().any(|f| f.code == FindingCode::Form
            && f.params
                .contains(&("element", "acquisitionTax".to_string()))
            && f.params.contains(&("rule", "amount_bound".to_string()))),
        "{:?}",
        r.errors
    );
}

#[test]
fn tva_0006_is_checked_on_the_written_383_line() {
    // Le montant fourni se contrôle sur la ligne 383 écrite (agrégée), comme l'AFC le recalcule.
    let mut ret = effective_net_first_filing();
    effective_mut(&mut ret).acquisition_tax = vec![line("8.1", "3000"), line("2.6", "1000")];
    let computed = generate(&ret, &Options::default()).unwrap().payable_tax;
    ret.payable_tax = Some(computed);
    assert!(generate(&ret, &Options::default()).is_ok());
    ret.payable_tax = Some(Amount::from_cents(computed.cents() + 1));
    only_error(&ret, FindingCode::Tva0006);
}

#[test]
fn tva_0007_published_rates_only() {
    let mut ret = effective_net_first_filing();
    let e = effective_mut(&mut ret);
    e.supplies_per_tax_rate[2] = line("5", "4000");
    only_error(&ret, FindingCode::Tva0007);
    // Sur les lignes 383 d'origine, avant l'agrégation.
    let mut ret = simple_net_tax_rate();
    simple_mut(&mut ret).acquisition_tax = vec![line("8.1", "500"), line("4", "500")];
    let r = only_error(&ret, FindingCode::Tva0007);
    assert_eq!(r.errors[0].params, vec![("rate", "4".to_string())]);
    // Les taux d'avant 2024 restent admis.
    let mut ret = effective_net_first_filing();
    effective_mut(&mut ret).supplies_per_tax_rate[0] = line("7.7", "100000");
    assert!(generate(&ret, &Options::default()).is_ok());
}

#[test]
fn uid_check_digit() {
    let mut ret = effective_net_first_filing();
    ret.general.uid = Uid::parse("CHE100000019").unwrap();
    only_error(&ret, FindingCode::UidCheckDigit);
    // Préfixe dont le contrôle vaudrait 10 : jamais attribué, refusé.
    ret.general.uid = Uid::parse("CHE101000010").unwrap();
    only_error(&ret, FindingCode::UidCheckDigit);
}

#[test]
fn technical_activity_ids() {
    let mut ret = simple_net_tax_rate();
    simple_mut(&mut ret).supplies_per_activity[2] = activity("T0021", "0.1", "500");
    let r = only_error(&ret, FindingCode::ActivityId);
    assert!(
        r.errors[0]
            .params
            .contains(&("rule", "unknown_technical_id".to_string()))
    );
    let mut ret = simple_net_tax_rate();
    simple_mut(&mut ret).supplies_per_activity[2] = activity("T0001", "0.6", "500");
    let r = only_error(&ret, FindingCode::ActivityId);
    let p = &r.errors[0].params;
    assert!(p.contains(&("rule", "technical_rate".to_string())), "{p:?}");
    assert!(p.contains(&("expected_rate", "0.1".to_string())), "{p:?}");
    assert!(p.contains(&("rate", "0.6".to_string())), "{p:?}");
    let mut ret = simple_net_tax_rate();
    simple_mut(&mut ret).supplies_per_activity[2] = activity("T0013", "1.2", "500");
    assert!(generate(&ret, &Options::default()).is_ok());
}

#[test]
fn simple_method_before_2025() {
    let mut ret = simple_net_tax_rate();
    ret.general.reporting_period_from = Date::parse("2024-07-01").unwrap();
    ret.general.reporting_period_till = Date::parse("2024-12-31").unwrap();
    only_error(&ret, FindingCode::SimpleMethodBefore2025);
}

#[test]
fn duplicate_rates() {
    let mut ret = effective_net_first_filing();
    let e = effective_mut(&mut ret);
    e.supplies_per_tax_rate = vec![
        line("8.1", "50000"),
        line("8.1", "50000"),
        line("2.6", "20000"),
        line("3.8", "4000"),
    ];
    only_error(&ret, FindingCode::DuplicateRate);
    let mut ret = simple_net_tax_rate();
    simple_mut(&mut ret).supplies_per_activity = vec![
        activity("10001", "6.2", "27000"),
        activity("10001", "6.2", "27000"),
        activity("10002", "3.7", "10000"),
        activity("T0001", "0.1", "500"),
    ];
    only_error(&ret, FindingCode::DuplicateRate);
    // Deux activités au même taux : admis (norme § 3.2, note 4).
    let mut ret = simple_net_tax_rate();
    simple_mut(&mut ret).supplies_per_activity = vec![
        activity("10001", "6.2", "27000"),
        activity("10003", "6.2", "27000"),
        activity("10002", "3.7", "10000"),
        activity("T0001", "0.1", "500"),
    ];
    assert!(generate(&ret, &Options::default()).is_ok());
}

#[test]
fn all_refusals_are_gathered() {
    let mut ret = effective_net_first_filing();
    ret.general.uid = Uid::parse("CHE100000019").unwrap();
    ret.general.business_reference_id = String::new();
    ret.turnover.total_consideration = chf("1");
    effective_mut(&mut ret).supplies_per_tax_rate[2] = line("5", "4000");
    ret.payable_tax = Some(chf("1"));
    let mut c = codes(&rejected(&ret).errors);
    c.sort();
    assert_eq!(
        c,
        vec![
            FindingCode::Form,
            FindingCode::Tva0005,
            FindingCode::Tva0006,
            FindingCode::Tva0007,
            FindingCode::UidCheckDigit,
        ]
    );
}

#[test]
fn business_checks_off_skips_only_business_refusals() {
    let mut ret = effective_net_first_filing();
    ret.general.uid = Uid::parse("CHE101000010").unwrap();
    ret.turnover.total_consideration = chf("1");
    effective_mut(&mut ret).supplies_per_tax_rate[2] = line("5", "4000");
    effective_mut(&mut ret).acquisition_tax = vec![line("4", "1")];
    ret.payable_tax = Some(chf("1.12"));
    let r = generate(&ret, &Options::default()).unwrap_err();
    let mut c = codes(&r.errors);
    c.sort();
    assert_eq!(
        c,
        vec![
            FindingCode::Tva0005,
            FindingCode::Tva0006,
            FindingCode::Tva0007,
            FindingCode::Tva0007,
            FindingCode::UidCheckDigit,
        ]
    );
    let d = generate(&ret, &no_business()).unwrap();
    assert_eq!(d.payable_tax, chf("1.12"), "500 fourni, non contrôlé");
}

// --- Avertissements ----------------------------------------------------------------------------

#[test]
fn tva_0003_period_warnings() {
    // Fin d'assujettissement en cours de mois.
    let mut ret = effective_net_first_filing();
    ret.general.reporting_period_till = Date::parse("2025-11-15").unwrap();
    let w = warnings_of(&ret);
    assert_eq!(codes(&w), vec![FindingCode::Tva0003]);
    assert!(w[0].params.contains(&("rule", "month_bounds".to_string())));
    let mut ret = simple_net_tax_rate();
    ret.general.reporting_period_till = Date::parse("2025-03-31").unwrap();
    let w = warnings_of(&ret);
    assert!(w[0].params.contains(&("rule", "duration".to_string())));
    assert!(
        w[0].params
            .contains(&("method", "net_tax_rate".to_string()))
    );
    assert!(w[0].params.contains(&("months", "3".to_string())));
    assert!(w[0].params.contains(&("allowed", "6, 12".to_string())));
    for (mut ret, from, method) in [
        (effective_net_first_filing(), "2025-11-01", "effective"),
        (simple_flat_tax_rate(), "2025-01-01", "flat_tax_rate"),
        (
            effective_annual_reconciliation(),
            "2025-10-01",
            "annual_reconciliation",
        ),
    ] {
        ret.general.reporting_period_from = Date::parse(from).unwrap();
        let w = warnings_of(&ret);
        assert!(
            w[0].params.contains(&("method", method.to_string())),
            "{method}"
        );
    }
    // Deux mois en effective.
    let mut ret = effective_net_first_filing();
    ret.general.reporting_period_from = Date::parse("2025-11-01").unwrap();
    assert_eq!(codes(&warnings_of(&ret)), vec![FindingCode::Tva0003]);
    // Mois et année : admis.
    for (from, till) in [("2025-12-01", "2025-12-31"), ("2025-01-01", "2025-12-31")] {
        let mut ret = effective_net_first_filing();
        ret.general.reporting_period_from = Date::parse(from).unwrap();
        ret.general.reporting_period_till = Date::parse(till).unwrap();
        assert!(warnings_of(&ret).is_empty(), "{from}");
    }
    // TDFN au trimestre : averti ; forfait au trimestre : admis.
    let mut ret = simple_net_tax_rate();
    ret.general.reporting_period_till = Date::parse("2025-03-31").unwrap();
    assert_eq!(codes(&warnings_of(&ret)), vec![FindingCode::Tva0003]);
    let ret = simple_flat_tax_rate();
    assert!(warnings_of(&ret).is_empty());
    let mut ret = simple_flat_tax_rate();
    ret.general.reporting_period_from = Date::parse("2025-01-01").unwrap();
    assert_eq!(
        codes(&warnings_of(&ret)),
        vec![FindingCode::Tva0003],
        "six mois en forfait"
    );
    // Concordance annuelle sur un trimestre : averti.
    let mut ret = effective_annual_reconciliation();
    ret.general.reporting_period_from = Date::parse("2025-10-01").unwrap();
    assert_eq!(codes(&warnings_of(&ret)), vec![FindingCode::Tva0003]);
}

#[test]
fn portal_383_single_line() {
    // Même taux : une ligne, somme exacte, sans avertissement.
    let mut ret = effective_net_first_filing();
    effective_mut(&mut ret).acquisition_tax = vec![line("8.1", "1000"), line("8.1", "2000")];
    let d = generate(&ret, &Options::default()).unwrap();
    assert!(d.warnings.is_empty());
    assert_eq!(d.xml.matches("<eCH-0217:acquisitionTax>").count(), 1);
    assert!(
        d.xml
            .contains("<eCH-0217:turnover>3000.00</eCH-0217:turnover>")
    );
    assert_eq!(d.payable_tax, chf("5515"));

    // Taux différents : une ligne au taux le plus élevé, avertissement.
    effective_mut(&mut ret).acquisition_tax = vec![line("8.1", "3000"), line("2.6", "1000")];
    let d = generate(&ret, &Options::default()).unwrap();
    assert_eq!(codes(&d.warnings), vec![FindingCode::Portal383MixedRates]);
    assert_eq!(d.xml.matches("<eCH-0217:acquisitionTax>").count(), 1);
    // 243 + 26 = 269 ; 269 / 8,1 % = 3320,987… → 3320,99 ; impôt 269,00019 → 269,00.
    assert!(
        d.xml
            .contains("<eCH-0217:turnover>3320.99</eCH-0217:turnover>")
    );
    assert_eq!(d.payable_tax, chf("5541"));
    let p = &d.warnings[0].params;
    assert!(p.contains(&("rates", "2.6 %, 8.1 %".to_string())), "{p:?}");

    // Méthode simple : de même.
    let mut ret = simple_net_tax_rate();
    simple_mut(&mut ret).acquisition_tax = vec![line("8.1", "500"), line("2.6", "500")];
    let d = generate(&ret, &Options::default()).unwrap();
    assert_eq!(d.xml.matches("<eCH-0217:acquisitionTax>").count(), 1);
    assert_eq!(codes(&d.warnings), vec![FindingCode::Portal383MixedRates]);
}
