//! L'écrivain XML : UTF-8 sans BOM, déclaration XML, racine et espaces de noms de l'exemple
//! officiel, indentation par tabulations, fins de ligne LF (fiche tva3-5a, AC3).
//!
//! Les éléments facultatifs absents ne sont pas écrits (norme § 4.1 : aucun élément vide, sauf le
//! transfert explicite d'une chaîne vide). Un texte vide s'écrit tel quel : seule
//! `descriptionVariousDeduction` l'admet (XSD : `minLength` 0), les autres textes étant refusés
//! vides par les contrôles de forme.

use crate::amount::Amount;
use crate::model::{ReportingMethod, VatReturn};

/// Espace de noms d'eCH-0217 version majeure 2.
pub const NAMESPACE: &str = "http://www.ech.ch/xmlns/eCH-0217/2";

/// Ouverture de la racine, identique à l'exemple officiel de la norme.
const ROOT_OPEN: &str = concat!(
    "<eCH-0217:VATDeclaration xmlns:eCH-0058=\"http://www.ech.ch/xmlns/eCH-0058/5\" ",
    "xmlns:eCH-0108=\"http://www.ech.ch/xmlns/eCH-0108/7\" ",
    "xmlns:eCH-0217=\"http://www.ech.ch/xmlns/eCH-0217/2\" ",
    "xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\n"
);

/// Échappe un texte pour le contenu d'un élément, avec les cinq séquences de la norme (§ 4.1).
pub fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            _ => o.push(c),
        }
    }
    o
}

/// Réduit un texte comme `xs:token` : blancs XML (espace, tabulation, retours) réduits à une
/// espace, bords coupés.
pub fn token(s: &str) -> String {
    s.split([' ', '\t', '\n', '\r'])
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

struct Writer {
    out: String,
}

impl Writer {
    fn indent(&mut self, level: usize) {
        for _ in 0..level {
            self.out.push('\t');
        }
    }
    fn leaf(&mut self, level: usize, prefix: &str, name: &str, value: &str) {
        self.indent(level);
        self.out.push_str(&format!(
            "<{prefix}:{name}>{}</{prefix}:{name}>\n",
            escape(value)
        ));
    }
    fn text(&mut self, level: usize, name: &str, value: &str) {
        self.leaf(level, "eCH-0217", name, &token(value));
    }
    fn open(&mut self, level: usize, name: &str) {
        self.indent(level);
        self.out.push_str(&format!("<eCH-0217:{name}>\n"));
    }
    fn close(&mut self, level: usize, name: &str) {
        self.indent(level);
        self.out.push_str(&format!("</eCH-0217:{name}>\n"));
    }
    fn amount(&mut self, level: usize, name: &str, v: Option<Amount>) {
        if let Some(v) = v {
            self.leaf(level, "eCH-0217", name, &v.to_string());
        }
    }
}

/// Écrit le décompte tel quel. L'appelant ([`crate::generate`]) a déjà contrôlé la forme,
/// agrégé la ligne 383 et fixé `payable`.
pub(crate) fn write(ret: &VatReturn, payable: Amount) -> String {
    let g = &ret.general;
    let mut w = Writer { out: String::new() };
    w.out
        .push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    w.out.push_str(ROOT_OPEN);

    w.open(1, "generalInformation");
    w.text(2, "uid", g.uid.as_str());
    w.text(2, "organisationName", &g.organisation_name);
    w.text(2, "generationTime", &g.generation_time.to_string());
    w.text(
        2,
        "reportingPeriodFrom",
        &g.reporting_period_from.to_string(),
    );
    w.text(
        2,
        "reportingPeriodTill",
        &g.reporting_period_till.to_string(),
    );
    w.text(
        2,
        "typeOfSubmission",
        &g.type_of_submission.code().to_string(),
    );
    w.text(
        2,
        "formOfReporting",
        &g.form_of_reporting.code().to_string(),
    );
    w.text(2, "businessReferenceId", &g.business_reference_id);
    w.open(2, "sendingApplication");
    let app = &g.sending_application;
    w.leaf(3, "eCH-0058", "manufacturer", &token(&app.manufacturer));
    w.leaf(3, "eCH-0058", "product", &token(&app.product));
    w.leaf(
        3,
        "eCH-0058",
        "productVersion",
        &token(&app.product_version),
    );
    w.close(2, "sendingApplication");
    w.close(1, "generalInformation");

    let t = &ret.turnover;
    w.open(1, "turnoverComputation");
    w.amount(2, "totalConsideration", Some(t.total_consideration));
    w.amount(
        2,
        "suppliesToForeignCountries",
        t.supplies_to_foreign_countries,
    );
    w.amount(2, "suppliesAbroad", t.supplies_abroad);
    w.amount(
        2,
        "transferNotificationProcedure",
        t.transfer_notification_procedure,
    );
    w.amount(2, "suppliesExemptFromTax", t.supplies_exempt_from_tax);
    w.amount(2, "reductionOfConsideration", t.reduction_of_consideration);
    if let Some(v) = &t.various_deduction {
        w.open(2, "variousDeduction");
        w.amount(3, "amountVariousDeduction", Some(v.amount));
        w.text(3, "descriptionVariousDeduction", &v.description);
        w.close(2, "variousDeduction");
    }
    w.close(1, "turnoverComputation");

    match &ret.method {
        ReportingMethod::Effective(e) => {
            w.open(1, "effectiveReportingMethod");
            w.text(2, "grossOrNet", &e.gross_or_net.code().to_string());
            w.amount(2, "opted", e.opted);
            for (name, lines) in [
                ("suppliesPerTaxRate", &e.supplies_per_tax_rate),
                ("acquisitionTax", &e.acquisition_tax),
            ] {
                for l in lines {
                    w.open(2, name);
                    w.text(3, "taxRate", &l.tax_rate.to_string());
                    w.amount(3, "turnover", Some(l.turnover));
                    w.close(2, name);
                }
            }
            w.amount(
                2,
                "inputTaxMaterialAndServices",
                e.input_tax_material_and_services,
            );
            w.amount(2, "inputTaxInvestments", e.input_tax_investments);
            w.amount(
                2,
                "subsequentInputTaxDeduction",
                e.subsequent_input_tax_deduction,
            );
            w.amount(2, "inputTaxCorrections", e.input_tax_corrections);
            w.amount(2, "inputTaxReductions", e.input_tax_reductions);
            w.close(1, "effectiveReportingMethod");
        }
        ReportingMethod::SimpleTaxRate(s) => {
            w.open(1, "simpleTaxRateMethod");
            for l in &s.supplies_per_activity {
                w.open(2, "suppliesPerTaxRate");
                w.text(3, "activityID", l.activity_id.as_str());
                w.text(3, "taxRate", &l.tax_rate.to_string());
                w.amount(3, "turnover", Some(l.turnover));
                w.close(2, "suppliesPerTaxRate");
            }
            for l in &s.acquisition_tax {
                w.open(2, "acquisitionTax");
                w.text(3, "taxRate", &l.tax_rate.to_string());
                w.amount(3, "turnover", Some(l.turnover));
                w.close(2, "acquisitionTax");
            }
            w.amount(2, "inputTaxCorrections", s.input_tax_corrections);
            w.close(1, "simpleTaxRateMethod");
        }
    }

    w.amount(1, "payableTax", Some(payable));
    let o = &ret.other_flows;
    if o.subsidies.is_some() || o.donations.is_some() {
        w.open(1, "otherFlowsOfFunds");
        w.amount(2, "subsidies", o.subsidies);
        w.amount(2, "donations", o.donations);
        w.close(1, "otherFlowsOfFunds");
    }
    w.out.push_str("</eCH-0217:VATDeclaration>\n");
    w.out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escaping_and_tokens() {
        assert_eq!(
            escape("A & B <SA> \"x\" 'y'"),
            "A &amp; B &lt;SA&gt; &quot;x&quot; &apos;y&apos;"
        );
        assert_eq!(escape("Zürich – é"), "Zürich – é");
        assert_eq!(token("  a \t b\n c\r\n "), "a b c");
        // Une espace insécable n'est pas un blanc XML : elle reste.
        assert_eq!(token("a\u{a0}b"), "a\u{a0}b");
    }
}
