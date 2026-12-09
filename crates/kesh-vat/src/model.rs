//! Le décompte, aux noms des éléments d'eCH-0217 2.0.0.
//!
//! Chaque champ porte le nom de l'élément XML en `snake_case` ; sa documentation donne le
//! **chiffre** du formulaire de l'AFC. Un champ facultatif à `None` n'est pas écrit ; à
//! `Some(Amount::ZERO)`, il est écrit `0.00` (fiche tva3-5a, D13).

use std::fmt;

use crate::amount::{Amount, ParseError, TaxRate};
use crate::date::{Date, Timestamp};
use crate::uid::Uid;

/// Un décompte de TVA complet, prêt à être contrôlé et écrit par [`crate::generate`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VatReturn {
    /// `generalInformation` : l'assujetti, la période, le type de dépôt.
    pub general: GeneralInformation,
    /// `turnoverComputation` : chiffres 200 à 289.
    pub turnover: TurnoverComputation,
    /// `effectiveReportingMethod` ou `simpleTaxRateMethod`.
    pub method: ReportingMethod,
    /// `payableTax`, chiffre 500 (positif, à payer) ou 510 (négatif, avoir). `None` : calculé par
    /// la crate ; `Some` : contrôlé (TVA-0006).
    pub payable_tax: Option<Amount>,
    /// `otherFlowsOfFunds` : chiffres 900 et 910.
    pub other_flows: OtherFlowsOfFunds,
}

/// `generalInformationType`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneralInformation {
    /// `uid` : UID de l'assujetti (IDE principal).
    pub uid: Uid,
    /// `organisationName` : nom inscrit au registre IDE (1 à 255 caractères).
    pub organisation_name: String,
    /// `generationTime` : moment de la génération, en UTC, fourni par l'appelant.
    pub generation_time: Timestamp,
    /// `reportingPeriodFrom` : premier jour de la période.
    pub reporting_period_from: Date,
    /// `reportingPeriodTill` : dernier jour de la période.
    pub reporting_period_till: Date,
    /// `typeOfSubmission`.
    pub type_of_submission: SubmissionType,
    /// `formOfReporting`.
    pub form_of_reporting: FormOfReporting,
    /// `businessReferenceId` : numéro de dossier choisi par l'expéditeur (1 à 50 caractères).
    pub business_reference_id: String,
    /// `sendingApplication`.
    pub sending_application: SendingApplication,
}

/// `sendingApplicationType` d'eCH-0058 v5.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendingApplication {
    /// `manufacturer` (1 à 30 caractères).
    pub manufacturer: String,
    /// `product` (1 à 30 caractères).
    pub product: String,
    /// `productVersion` (1 à 10 caractères).
    pub product_version: String,
}

/// `typeOfSubmission` : le genre de dépôt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SubmissionType {
    /// 1 — premier dépôt de la période, rempli en entier.
    FirstFiling,
    /// 2 — décompte rectificatif, rempli en entier, qui remplace le dépôt précédent.
    Corrective,
    /// 3 — concordance annuelle : seules les différences (delta) de la période fiscale.
    AnnualReconciliation,
}

impl SubmissionType {
    /// Valeur de l'élément XML.
    pub fn code(self) -> u8 {
        match self {
            SubmissionType::FirstFiling => 1,
            SubmissionType::Corrective => 2,
            SubmissionType::AnnualReconciliation => 3,
        }
    }
}

/// `formOfReporting` : contre-prestations convenues ou reçues.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FormOfReporting {
    /// 1 — convenues : l'impôt est décompté dans la période de la facture.
    Agreed,
    /// 2 — reçues : l'impôt est décompté dans la période du paiement.
    Received,
}

impl FormOfReporting {
    /// Valeur de l'élément XML.
    pub fn code(self) -> u8 {
        match self {
            FormOfReporting::Agreed => 1,
            FormOfReporting::Received => 2,
        }
    }
}

/// `turnoverComputationType` : partie I du formulaire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnoverComputation {
    /// `totalConsideration`, chiffre 200. En méthode simple, TVA comprise.
    pub total_consideration: Amount,
    /// `suppliesToForeignCountries`, chiffre 220.
    pub supplies_to_foreign_countries: Option<Amount>,
    /// `suppliesAbroad`, chiffre 221.
    pub supplies_abroad: Option<Amount>,
    /// `transferNotificationProcedure`, chiffre 225.
    pub transfer_notification_procedure: Option<Amount>,
    /// `suppliesExemptFromTax`, chiffre 230.
    pub supplies_exempt_from_tax: Option<Amount>,
    /// `reductionOfConsideration`, chiffre 235.
    pub reduction_of_consideration: Option<Amount>,
    /// `variousDeduction`, chiffre 280.
    pub various_deduction: Option<VariousDeduction>,
}

impl TurnoverComputation {
    /// Chiffre 289 : somme des déductions 220 à 280, en centimes (`i128` : sans débordement).
    pub fn deductions_cents(&self) -> i128 {
        [
            self.supplies_to_foreign_countries,
            self.supplies_abroad,
            self.transfer_notification_procedure,
            self.supplies_exempt_from_tax,
            self.reduction_of_consideration,
            self.various_deduction.as_ref().map(|v| v.amount),
        ]
        .into_iter()
        .flatten()
        .map(|a| i128::from(a.cents()))
        .sum()
    }

    /// Chiffre 299 : chiffre d'affaires imposable, 200 − 289, en centimes.
    pub fn taxable_turnover_cents(&self) -> i128 {
        i128::from(self.total_consideration.cents()) - self.deductions_cents()
    }
}

/// `variousDeductionType`, chiffre 280.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariousDeduction {
    /// `amountVariousDeduction`.
    pub amount: Amount,
    /// `descriptionVariousDeduction` (0 à 50 caractères).
    pub description: String,
}

/// La méthode de décompte : l'élément écrit après `turnoverComputation`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportingMethod {
    /// `effectiveReportingMethod`.
    Effective(EffectiveMethod),
    /// `simpleTaxRateMethod` : TDFN et taux forfaitaires, périodes dès le 01.01.2025.
    SimpleTaxRate(SimpleTaxRateMethod),
}

/// `grossOrNet` : les chiffres d'affaires par taux sont-ils nets ou TVA comprise ?
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GrossOrNet {
    /// 1 — nets (hors TVA).
    Net,
    /// 2 — bruts (TVA comprise).
    Gross,
}

impl GrossOrNet {
    /// Valeur de l'élément XML.
    pub fn code(self) -> u8 {
        match self {
            GrossOrNet::Net => 1,
            GrossOrNet::Gross => 2,
        }
    }
}

/// `effectiveReportingMethodType`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectiveMethod {
    /// `grossOrNet`.
    pub gross_or_net: GrossOrNet,
    /// `opted`, chiffre 205.
    pub opted: Option<Amount>,
    /// `suppliesPerTaxRate`, chiffres 3xx : une ligne par taux (cumul par taux, norme § 3.2).
    pub supplies_per_tax_rate: Vec<RatedTurnover>,
    /// `acquisitionTax`, chiffres 38x : toujours nets ; écrits en une seule ligne (383).
    pub acquisition_tax: Vec<RatedTurnover>,
    /// `inputTaxMaterialAndServices`, chiffre 400.
    pub input_tax_material_and_services: Option<Amount>,
    /// `inputTaxInvestments`, chiffre 405.
    pub input_tax_investments: Option<Amount>,
    /// `subsequentInputTaxDeduction`, chiffre 410.
    pub subsequent_input_tax_deduction: Option<Amount>,
    /// `inputTaxCorrections`, chiffre 415.
    pub input_tax_corrections: Option<Amount>,
    /// `inputTaxReductions`, chiffre 420.
    pub input_tax_reductions: Option<Amount>,
}

/// La variante de la méthode simple : elle ne s'écrit pas dans le XML, mais règle les durées de
/// période admises (TVA-0003).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SimpleVariant {
    /// Méthode des taux de la dette fiscale nette (TDFN).
    NetTaxRate,
    /// Méthode des taux forfaitaires.
    FlatTaxRate,
}

/// `simpleTaxRateMethodType`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimpleTaxRateMethod {
    /// TDFN ou taux forfaitaire.
    pub variant: SimpleVariant,
    /// `suppliesPerTaxRate`, chiffres 3xx : par activité, chiffres d'affaires TVA comprise, taux net.
    pub supplies_per_activity: Vec<ActivityTurnover>,
    /// `acquisitionTax`, chiffres 38x : taux légaux, montants nets ; écrits en une seule ligne.
    pub acquisition_tax: Vec<RatedTurnover>,
    /// `inputTaxCorrections`, chiffre 415.
    pub input_tax_corrections: Option<Amount>,
}

/// `turnoverTaxRateType` : un taux et sa base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RatedTurnover {
    /// `taxRate`.
    pub tax_rate: TaxRate,
    /// `turnover`.
    pub turnover: Amount,
}

/// `activityIDTurnoverTaxRateType` : une activité, son taux net et son chiffre d'affaires.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityTurnover {
    /// `activityID`.
    pub activity_id: ActivityId,
    /// `taxRate` : taux de la dette fiscale nette ou taux forfaitaire.
    pub tax_rate: TaxRate,
    /// `turnover` : TVA comprise.
    pub turnover: Amount,
}

/// Code d'activité : cinq chiffres, ou un code technique `T` suivi de quatre chiffres (norme,
/// § 5.3.11 et tableau 15).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ActivityId(String);

impl ActivityId {
    /// Lit un code d'activité ; refuse toute autre forme.
    pub fn parse(s: &str) -> Result<ActivityId, ParseError> {
        let b = s.as_bytes();
        let ok = b.len() == 5
            && (b.iter().all(u8::is_ascii_digit)
                || (b[0] == b'T' && b[1..].iter().all(u8::is_ascii_digit)));
        if !ok {
            return Err(ParseError(format!(
                "code d'activité invalide : {s:?} (cinq chiffres, ou T suivi de quatre chiffres)"
            )));
        }
        Ok(ActivityId(s.to_string()))
    }

    /// Le code tel qu'écrit.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Vrai pour un code technique (`T…`).
    pub fn is_technical(&self) -> bool {
        self.0.starts_with('T')
    }
}

impl fmt::Display for ActivityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// `otherFlowsOfFundsType` : partie III du formulaire.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OtherFlowsOfFunds {
    /// `subsidies`, chiffre 900.
    pub subsidies: Option<Amount>,
    /// `donations`, chiffre 910.
    pub donations: Option<Amount>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_ids() {
        assert!(ActivityId::parse("12345").is_ok());
        assert!(ActivityId::parse("T0001").unwrap().is_technical());
        for bad in [
            "1234", "123456", "A0001", "t0001", "T001A", " 1234", "1234 ",
        ] {
            assert!(ActivityId::parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn turnover_figures() {
        let t = TurnoverComputation {
            total_consideration: Amount::from_cents(100_000),
            supplies_to_foreign_countries: Some(Amount::from_cents(10_000)),
            supplies_abroad: None,
            transfer_notification_procedure: None,
            supplies_exempt_from_tax: Some(Amount::from_cents(5_000)),
            reduction_of_consideration: None,
            various_deduction: Some(VariousDeduction {
                amount: Amount::from_cents(1_000),
                description: "terrain".into(),
            }),
        };
        assert_eq!(t.deductions_cents(), 16_000);
        assert_eq!(t.taxable_turnover_cents(), 84_000);
    }
}
