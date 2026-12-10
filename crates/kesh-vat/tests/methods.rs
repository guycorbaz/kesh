//! Un test par méthode et par type de dépôt (fiche tva3-5a, AC9), l'exemple officiel par sa forme
//! (AC4, sans le fichier), et la relecture de 500/510 depuis le XML écrit (D9).

mod common;

use common::*;
use kesh_vat::*;

fn generated(ret: &VatReturn) -> Declaration {
    generate(ret, &Options::default()).unwrap_or_else(|r| panic!("{r}"))
}

fn has(xml: &str, s: &str) {
    assert!(xml.contains(s), "absent : {s}\n{xml}");
}

#[test]
fn every_valid_case_gives_its_payable_tax() {
    let cases = valid_cases();
    assert_eq!(cases.len(), 5);
    for (name, ret, expected) in cases {
        let d = generated(&ret);
        assert_eq!(d.payable_tax, expected, "{name}");
        assert!(d.warnings.is_empty(), "{name} : {:?}", d.warnings);
        assert_eq!(d.notices.len(), 1, "{name}");
        assert_eq!(d.notices[0].code, FindingCode::Portal500510FalseDifference);
        assert!(
            d.xml.starts_with(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<eCH-0217:VATDeclaration "
            )
        );
        assert!(d.xml.ends_with("</eCH-0217:VATDeclaration>\n"));
        assert!(!d.xml.contains('\r') && !d.xml.starts_with('\u{feff}'));
    }
}

#[test]
fn writes_effective_net_first_filing() {
    let d = generated(&effective_net_first_filing());
    let x = &d.xml;
    has(
        x,
        "<eCH-0217:typeOfSubmission>1</eCH-0217:typeOfSubmission>",
    );
    has(x, "<eCH-0217:formOfReporting>1</eCH-0217:formOfReporting>");
    has(
        x,
        "\t<eCH-0217:effectiveReportingMethod>\n\t\t<eCH-0217:grossOrNet>1</eCH-0217:grossOrNet>\n",
    );
    has(
        x,
        "\t\t\t<eCH-0217:taxRate>8.1</eCH-0217:taxRate>\n\t\t\t<eCH-0217:turnover>100000.00</eCH-0217:turnover>\n",
    );
    has(
        x,
        "<eCH-0217:suppliesToForeignCountries>20000.00</eCH-0217:suppliesToForeignCountries>",
    );
    has(
        x,
        "<eCH-0217:inputTaxMaterialAndServices>2500.00</eCH-0217:inputTaxMaterialAndServices>",
    );
    has(x, "<eCH-0217:payableTax>5515.00</eCH-0217:payableTax>");
    has(
        x,
        "\t<eCH-0217:otherFlowsOfFunds>\n\t\t<eCH-0217:subsidies>2000.00</eCH-0217:subsidies>\n\t</eCH-0217:otherFlowsOfFunds>\n",
    );
    assert!(
        !x.contains("donations") && !x.contains("suppliesAbroad"),
        "un None ne s'écrit pas"
    );
    has(
        x,
        &format!("<eCH-0217:uid>{}</eCH-0217:uid>", fictional_uid("10000001")),
    );
}

#[test]
fn writes_effective_gross_corrective() {
    let d = generated(&effective_gross_corrective());
    has(
        &d.xml,
        "<eCH-0217:typeOfSubmission>2</eCH-0217:typeOfSubmission>",
    );
    has(&d.xml, "<eCH-0217:grossOrNet>2</eCH-0217:grossOrNet>");
    has(&d.xml, "<eCH-0217:payableTax>536.00</eCH-0217:payableTax>");
    assert!(!d.xml.contains("acquisitionTax") && !d.xml.contains("otherFlowsOfFunds"));
}

#[test]
fn writes_effective_annual_reconciliation_with_a_negative_delta() {
    let ret = effective_annual_reconciliation();
    let d = generated(&ret);
    has(
        &d.xml,
        "<eCH-0217:typeOfSubmission>3</eCH-0217:typeOfSubmission>",
    );
    has(
        &d.xml,
        "<eCH-0217:totalConsideration>-2000.00</eCH-0217:totalConsideration>",
    );
    has(&d.xml, "<eCH-0217:turnover>-1500.00</eCH-0217:turnover>");
    has(&d.xml, "<eCH-0217:payableTax>-81.50</eCH-0217:payableTax>");
    // Aux 5 centimes : −81,50 l'est déjà.
    let five = Options {
        rounding: Rounding::FiveCentsInFavour,
        ..Options::default()
    };
    assert_eq!(generate(&ret, &five).unwrap().payable_tax, chf("-81.50"));
}

#[test]
fn writes_simple_net_tax_rate_method() {
    let d = generated(&simple_net_tax_rate());
    let x = &d.xml;
    assert!(!x.contains("effectiveReportingMethod") && !x.contains("grossOrNet"));
    has(
        x,
        "\t<eCH-0217:simpleTaxRateMethod>\n\t\t<eCH-0217:suppliesPerTaxRate>\n\t\t\t<eCH-0217:activityID>10001</eCH-0217:activityID>\n\t\t\t<eCH-0217:taxRate>6.2</eCH-0217:taxRate>\n\t\t\t<eCH-0217:turnover>54000.00</eCH-0217:turnover>\n",
    );
    has(
        x,
        "<eCH-0217:activityID>T0001</eCH-0217:activityID>\n\t\t\t<eCH-0217:taxRate>0.1</eCH-0217:taxRate>",
    );
    has(
        x,
        "\t\t<eCH-0217:acquisitionTax>\n\t\t\t<eCH-0217:taxRate>8.1</eCH-0217:taxRate>\n\t\t\t<eCH-0217:turnover>1000.00</eCH-0217:turnover>\n\t\t</eCH-0217:acquisitionTax>\n\t\t<eCH-0217:inputTaxCorrections>12.00</eCH-0217:inputTaxCorrections>\n\t</eCH-0217:simpleTaxRateMethod>\n",
    );
    has(x, "<eCH-0217:payableTax>3811.50</eCH-0217:payableTax>");
}

#[test]
fn writes_simple_flat_tax_rate_method() {
    let d = generated(&simple_flat_tax_rate());
    has(&d.xml, "<eCH-0217:activityID>20001</eCH-0217:activityID>");
    has(&d.xml, "<eCH-0217:payableTax>260.00</eCH-0217:payableTax>");
}

#[test]
fn rounding_to_five_cents_only_touches_payable_tax() {
    // 1 234,56 à 8,1 % net = 100,00 (99,99936) ; 400 = 0,30 → 99,69936 : 99,70 ou 99,65.
    let mut ret = effective_gross_corrective();
    let mut e = effective(GrossOrNet::Net);
    e.supplies_per_tax_rate = vec![line("8.1", "1234.56")];
    e.input_tax_material_and_services = Some(chf("0.30"));
    ret.method = ReportingMethod::Effective(e);
    ret.turnover = turnover("1234.56");
    assert_eq!(generated(&ret).payable_tax, chf("99.70"));
    let five = Options {
        rounding: Rounding::FiveCentsInFavour,
        ..Options::default()
    };
    let d = generate(&ret, &five).unwrap();
    assert_eq!(d.payable_tax, chf("99.65"));
    has(&d.xml, "<eCH-0217:turnover>1234.56</eCH-0217:turnover>");
}

#[test]
fn escaped_name_and_token_collapse() {
    let mut ret = effective_net_first_filing();
    ret.general.organisation_name = "  Dupont & Fils <SA>\t\"l'Atelier\"  ".into();
    let d = generated(&ret);
    has(
        &d.xml,
        "<eCH-0217:organisationName>Dupont &amp; Fils &lt;SA&gt; &quot;l&apos;Atelier&quot;</eCH-0217:organisationName>",
    );
}

#[test]
fn a_zero_optional_figure_is_written() {
    let mut ret = effective_gross_corrective();
    ret.turnover.supplies_abroad = Some(Amount::ZERO);
    ret.turnover.total_consideration = chf("11836");
    has(
        &generated(&ret).xml,
        "<eCH-0217:suppliesAbroad>0.00</eCH-0217:suppliesAbroad>",
    );
}

/// AC3/AC4 en CI, sans le fichier officiel : l'ordre des éléments du XSD, sur un cas synthétique
/// où tout élément facultatif est présent (les valeurs de l'exemple restent au test ignoré).
#[test]
fn element_order_follows_the_xsd() {
    let mut ret = effective_net_first_filing();
    ret.turnover.supplies_abroad = Some(chf("0"));
    ret.turnover.transfer_notification_procedure = Some(chf("0"));
    ret.turnover.reduction_of_consideration = Some(chf("1000"));
    ret.turnover.supplies_exempt_from_tax = Some(chf("4000"));
    ret.turnover.various_deduction = Some(VariousDeduction {
        amount: chf("1000"),
        description: "terrain".into(),
    });
    let e = match &mut ret.method {
        ReportingMethod::Effective(e) => e,
        _ => unreachable!(),
    };
    e.opted = Some(chf("0"));
    e.subsequent_input_tax_deduction = Some(chf("0"));
    e.input_tax_corrections = Some(chf("0"));
    e.input_tax_reductions = Some(chf("0"));
    ret.other_flows.donations = Some(chf("0"));
    let d = generated(&ret);
    let names = element_names(&d.xml);
    let expected = [
        "VATDeclaration",
        "generalInformation",
        "uid",
        "organisationName",
        "generationTime",
        "reportingPeriodFrom",
        "reportingPeriodTill",
        "typeOfSubmission",
        "formOfReporting",
        "businessReferenceId",
        "sendingApplication",
        "manufacturer",
        "product",
        "productVersion",
        "turnoverComputation",
        "totalConsideration",
        "suppliesToForeignCountries",
        "suppliesAbroad",
        "transferNotificationProcedure",
        "suppliesExemptFromTax",
        "reductionOfConsideration",
        "variousDeduction",
        "amountVariousDeduction",
        "descriptionVariousDeduction",
        "effectiveReportingMethod",
        "grossOrNet",
        "opted",
        "suppliesPerTaxRate",
        "taxRate",
        "turnover",
        "suppliesPerTaxRate",
        "taxRate",
        "turnover",
        "suppliesPerTaxRate",
        "taxRate",
        "turnover",
        "acquisitionTax",
        "taxRate",
        "turnover",
        "inputTaxMaterialAndServices",
        "inputTaxInvestments",
        "subsequentInputTaxDeduction",
        "inputTaxCorrections",
        "inputTaxReductions",
        "payableTax",
        "otherFlowsOfFunds",
        "subsidies",
        "donations",
    ];
    assert_eq!(names, expected);
    has(
        &d.xml,
        "\t\t\t<eCH-0058:manufacturer>Kesh</eCH-0058:manufacturer>\n",
    );
    // La méthode simple, dans l'ordre de son type.
    let names = element_names(&generated(&simple_net_tax_rate()).xml);
    let start = names
        .iter()
        .position(|n| n == "simpleTaxRateMethod")
        .unwrap();
    assert_eq!(
        &names[start..],
        [
            "simpleTaxRateMethod",
            "suppliesPerTaxRate",
            "activityID",
            "taxRate",
            "turnover",
            "suppliesPerTaxRate",
            "activityID",
            "taxRate",
            "turnover",
            "suppliesPerTaxRate",
            "activityID",
            "taxRate",
            "turnover",
            "acquisitionTax",
            "taxRate",
            "turnover",
            "inputTaxCorrections",
            "payableTax",
        ]
    );
}

/// Recalcule 500/510 depuis le XML écrit, par les formules de la norme (§ 6.2.3, § 6.2.5), sans le
/// code de calcul de la crate : somme rationnelle exacte, ligne par ligne, en centimes. Les bases
/// des acquisitions, toujours nettes, se distinguent par leur conteneur.
fn payable_from_xml(xml: &str) -> (i128, i128) {
    let mut out = String::new();
    let mut in_acq = false;
    for l in xml.lines() {
        let t = l.trim_start_matches('\t');
        if t == "<eCH-0217:acquisitionTax>" {
            in_acq = true;
        } else if t == "</eCH-0217:acquisitionTax>" {
            in_acq = false;
        } else if in_acq && t.starts_with("<eCH-0217:turnover>") {
            // Les acquisitions sont toujours nettes : on les renomme pour le calcul.
            out.push_str(&t.replace("eCH-0217:turnover", "eCH-0217:acqTurnover"));
            out.push('\n');
            continue;
        }
        out.push_str(t);
        out.push('\n');
    }
    let v = leaves(&out);
    let gross = v.iter().any(|(k, val)| k == "grossOrNet" && val == "2");
    let simple = xml.contains("<eCH-0217:simpleTaxRateMethod>");
    let (mut num, mut den): (i128, i128) = (0, 1);
    let mut rate: i128 = 0;
    for (k, val) in &v {
        let c = || i128::from(Amount::parse(val).unwrap().cents());
        let (n, d) = match k.as_str() {
            "taxRate" => {
                rate = i128::from(TaxRate::parse(val).unwrap().hundredths());
                continue;
            }
            "turnover" if gross && !simple => (c() * rate, 10_000 + rate),
            "turnover" | "acqTurnover" => (c() * rate, 10_000),
            "inputTaxMaterialAndServices"
            | "inputTaxInvestments"
            | "subsequentInputTaxDeduction" => (-c(), 1),
            "inputTaxCorrections" | "inputTaxReductions" => (c(), 1),
            _ => continue,
        };
        num = num * d + n * den;
        den *= d;
        let (mut a, mut b) = (num.abs(), den);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let g = a.max(1);
        num /= g;
        den /= g;
    }
    (num, den)
}

/// D9 : 500/510 du fichier = la somme des chiffres du fichier, arrondie au centime ou aux 5 ct ;
/// avec 500/510 calculé (deux arrondis) et fourni par l'appelant.
#[test]
fn payable_tax_equals_the_sum_of_the_written_figures() {
    let five = Options {
        rounding: Rounding::FiveCentsInFavour,
        ..Options::default()
    };
    let mut checked = 0;
    let mut cases = valid_cases();
    // Cas où le choix de l'arrondi compte, et cas où la ligne 383 écrite diffère des données.
    cases.push(("effective-inexacte", effective_inexact(), chf("99.70")));
    cases.push((
        "effective-383-agregee",
        effective_mixed_383(),
        chf("5280.16"),
    ));
    for (name, ret, expected) in cases {
        let mut given = ret.clone();
        given.payable_tax = Some(expected);
        for (ret, opts) in [
            (ret.clone(), Options::default()),
            (ret, five),
            (given, Options::default()),
        ] {
            let d = generate(&ret, &opts).unwrap();
            let (num, den) = payable_from_xml(&d.xml);
            let written = leaves(&d.xml)
                .into_iter()
                .find(|(k, _)| k == "payableTax")
                .map(|(_, v)| i128::from(Amount::parse(&v).unwrap().cents()))
                .unwrap();
            // (exact − écrit) × den, en centimes : |…| ≤ ½ au centime ; dans [0, 5[ aux 5 ct.
            let diff = num - written * den;
            let cent_ok = 2 * diff.abs() <= den;
            let five_ok = diff >= 0 && diff < 5 * den;
            assert!(cent_ok || five_ok, "{name} : {num}/{den} contre {written}");
            if ret.payable_tax.is_none() {
                match opts.rounding {
                    Rounding::Cent => assert!(cent_ok, "{name}"),
                    Rounding::FiveCentsInFavour => {
                        assert!(five_ok, "{name}");
                        assert_eq!(
                            written % 5,
                            0,
                            "{name} : {written} n'est pas aux 5 centimes"
                        );
                    }
                }
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 21);
}
