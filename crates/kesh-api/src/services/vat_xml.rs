//! Le décompte de TVA au format XML que le portail de l'AFC importe
//! (eCH-0217 2.0.0) — Story 83-5b (TVA-3 de la conception, ligne 3.5).
//!
//! **Un seul calcul** : le fichier se remplit depuis le formulaire que rend
//! [`formulaire_tva_et_entree`] (83-1b, calcul pur de 83-1a) ; aucun chiffre
//! n'est recalculé ici. La conversion du formulaire en [`VatReturn`]
//! ([`vers_vat_return`]) est une fonction pure ; le contrôle et l'écriture du
//! fichier sont ceux de la crate `kesh-vat` ([`kesh_vat::generate`], 83-5a),
//! appelée avec ses contrôles métier (jamais coupés en production).
//!
//! Le seul calcul de ce module est la **comparaison** du 500 que la crate
//! calcule sur les lignes écrites (base × taux) avec celui du grand livre (les
//! lignes de TVA passées), au même arrondi : un écart s'avertit
//! (`VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER`), il ne change pas le fichier
//! (C-5b-3).
//!
//! Ce que la route rend :
//! - le fichier, nu, et son compte rendu dans l'en-tête
//!   [`NOM_EN_TETE_DU_COMPTE_RENDU`] (JSON encodé en pourcent, borné à
//!   [`BORNE_EN_TETE_DU_COMPTE_RENDU`] octets, C-5b-13, C-5b-20) ;
//! - `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED` (type 3, Epic 84), `409
//!   VAT_XML_FORM_NOT_FILEABLE` (avertissement bloquant du formulaire), `422
//!   VAT_XML_REJECTED` (refus de la conversion, ou de la crate, tous réunis).
//!
//! Un téléchargement réussi écrit **une** trace `report.exported` (format
//! `xml`) ; aucun refus n'en écrit (C-5b-15).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{Datelike, NaiveDate};
use kesh_core::accounting::vat_form::{
    CHIFFRE_A_L_ETRANGER, CHIFFRE_AUTRES_FONDS, CHIFFRE_CONTRE_PRESTATIONS,
    CHIFFRE_CORRECTION_PREALABLE, CHIFFRE_DEGREVEMENT_ULTERIEUR, CHIFFRE_DIMINUTIONS,
    CHIFFRE_DIVERS, CHIFFRE_EXCLUES, CHIFFRE_EXONEREES, CHIFFRE_OPTION, CHIFFRE_PREALABLE_CHARGES,
    CHIFFRE_PREALABLE_INVESTISSEMENTS, CHIFFRE_PROCEDURE_DE_DECLARATION,
    CHIFFRE_REDUCTION_DEDUCTION, CHIFFRE_SUBVENTIONS, CodeDuFormulaire, FormulaireTva,
    arrondir_solde, chiffres_de_la_methode, variante_simple,
};
use kesh_core::accounting::vat_returns::AvertissementInstantane;
use kesh_core::accounting::vat_settings::VatConsideration;
use kesh_i18n::FluentArgs;
use kesh_vat::{
    ActivityId, ActivityTurnover, Amount, Date, EffectiveMethod, FindingCode, FormOfReporting,
    GeneralInformation, GrossOrNet, OtherFlowsOfFunds, RatedTurnover, ReportingMethod, Rounding,
    SendingApplication, SimpleTaxRateMethod, SubmissionType, TaxRate, Timestamp,
    TurnoverComputation, Uid, VariousDeduction, VatReturn,
};
use percent_encoding::{AsciiSet, CONTROLS, percent_decode_str, utf8_percent_encode};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde::Serialize;

use crate::errors::AppError;
use crate::services::acces::ContexteAcces;
use crate::services::formulaire_tva::{
    cle_du_titre_d_avertissement, formulaire_tva_et_entree, inscriptions_suisses,
    numero_tva_a_la_date,
};
use crate::services::poignees::{Lecture, Trace};
use crate::services::rapports::{
    DetailsExportXml, EXIGENCES_FORMULAIRE_TVA, identite_societe, tracer_export_xml_tva,
};

// ---------------------------------------------------------------------------
// Constantes
// ---------------------------------------------------------------------------

/// `sendingApplication/manufacturer` (C-5b-8).
pub const FABRICANT: &str = "Kesh";
/// `sendingApplication/product` (C-5b-8).
pub const PRODUIT: &str = "Kesh";
/// `sendingApplication/productVersion` : la version du binaire, même source que
/// `/health` (C-5b-8). Au plus dix caractères (XSD), gardé par un test.
pub const VERSION_DU_PRODUIT: &str = env!("CARGO_PKG_VERSION");

/// L'en-tête qui porte le compte rendu d'un téléchargement réussi (C-5b-13).
pub const NOM_EN_TETE_DU_COMPTE_RENDU: &str = "Kesh-Vat-Xml-Report";

/// Borne de la valeur encodée de l'en-tête du compte rendu, en octets
/// (C-5b-20) : au-delà, les messages des avertissements sont omis.
pub const BORNE_EN_TETE_DU_COMPTE_RENDU: usize = 3072;

/// Borne de la taille totale des en-têtes de la réponse (noms et valeurs),
/// en octets (C-5b-20) : la mémoire tampon courante d'un mandataire inverse.
pub const BORNE_DES_EN_TETES: usize = 4096;

/// Longueur maximale du texte du chiffre 280 (`descriptionVariousDeduction`,
/// XSD : 50 caractères, C-5b-11).
pub const LONGUEUR_MAX_TEXTE_280: usize = 50;

/// Les caractères encodés dans la valeur de l'en-tête (C-5b-26) : les
/// caractères de contrôle, l'espace et `%` — avec tout octet non ASCII, que
/// `utf8_percent_encode` encode toujours. La valeur ne porte donc que de
/// l'ASCII visible (la ponctuation du JSON reste telle quelle, ce qui garde
/// l'en-tête sous sa borne), et se décode par `decodeURIComponent`.
const ENCODES: &AsciiSet = &CONTROLS.add(b' ').add(b'%');

// ---------------------------------------------------------------------------
// La table unique chiffre ↔ élément (C-5b-21)
// ---------------------------------------------------------------------------

/// Les éléments du XML que l'on lit dans `figures` (hors lignes par taux).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementDuChiffre {
    TotalConsideration,
    Opted,
    SuppliesToForeignCountries,
    SuppliesAbroad,
    TransferNotificationProcedure,
    SuppliesExemptFromTax,
    ReductionOfConsideration,
    VariousDeduction,
    InputTaxMaterialAndServices,
    InputTaxInvestments,
    SubsequentInputTaxDeduction,
    InputTaxCorrections,
    InputTaxReductions,
    Subsidies,
    Donations,
}

impl ElementDuChiffre {
    /// Le nom de l'élément XML (paramètre `element` des refus).
    pub fn nom(self) -> &'static str {
        match self {
            Self::TotalConsideration => "totalConsideration",
            Self::Opted => "opted",
            Self::SuppliesToForeignCountries => "suppliesToForeignCountries",
            Self::SuppliesAbroad => "suppliesAbroad",
            Self::TransferNotificationProcedure => "transferNotificationProcedure",
            Self::SuppliesExemptFromTax => "suppliesExemptFromTax",
            Self::ReductionOfConsideration => "reductionOfConsideration",
            Self::VariousDeduction => "amountVariousDeduction",
            Self::InputTaxMaterialAndServices => "inputTaxMaterialAndServices",
            Self::InputTaxInvestments => "inputTaxInvestments",
            Self::SubsequentInputTaxDeduction => "subsequentInputTaxDeduction",
            Self::InputTaxCorrections => "inputTaxCorrections",
            Self::InputTaxReductions => "inputTaxReductions",
            Self::Subsidies => "subsidies",
            Self::Donations => "donations",
        }
    }
}

/// **La** table chiffre ↔ élément (C-5b-21) : les chiffres de `figures` que le
/// XML écrit. Les chiffres du formulaire absents de cette table sont ceux que
/// le XML recalcule ou ne porte pas (289, 299, 500, 510), inventaire clos par
/// un test ; les lignes par taux viennent de `suppliesPerRate` et
/// `acquisitions`, jamais d'un numéro.
pub const TABLE_DES_CHIFFRES: [(u16, ElementDuChiffre); 15] = [
    (
        CHIFFRE_CONTRE_PRESTATIONS,
        ElementDuChiffre::TotalConsideration,
    ),
    (CHIFFRE_OPTION, ElementDuChiffre::Opted),
    (
        CHIFFRE_EXONEREES,
        ElementDuChiffre::SuppliesToForeignCountries,
    ),
    (CHIFFRE_A_L_ETRANGER, ElementDuChiffre::SuppliesAbroad),
    (
        CHIFFRE_PROCEDURE_DE_DECLARATION,
        ElementDuChiffre::TransferNotificationProcedure,
    ),
    (CHIFFRE_EXCLUES, ElementDuChiffre::SuppliesExemptFromTax),
    (
        CHIFFRE_DIMINUTIONS,
        ElementDuChiffre::ReductionOfConsideration,
    ),
    (CHIFFRE_DIVERS, ElementDuChiffre::VariousDeduction),
    (
        CHIFFRE_PREALABLE_CHARGES,
        ElementDuChiffre::InputTaxMaterialAndServices,
    ),
    (
        CHIFFRE_PREALABLE_INVESTISSEMENTS,
        ElementDuChiffre::InputTaxInvestments,
    ),
    (
        CHIFFRE_DEGREVEMENT_ULTERIEUR,
        ElementDuChiffre::SubsequentInputTaxDeduction,
    ),
    (
        CHIFFRE_CORRECTION_PREALABLE,
        ElementDuChiffre::InputTaxCorrections,
    ),
    (
        CHIFFRE_REDUCTION_DEDUCTION,
        ElementDuChiffre::InputTaxReductions,
    ),
    (CHIFFRE_SUBVENTIONS, ElementDuChiffre::Subsidies),
    (CHIFFRE_AUTRES_FONDS, ElementDuChiffre::Donations),
];

/// Nom de l'élément des lignes de vente par taux (paramètre `element`).
const ELEMENT_LIGNE_DE_VENTE: &str = "suppliesPerTaxRate";
/// Nom de l'élément des lignes d'acquisition (paramètre `element`).
const ELEMENT_LIGNE_D_ACQUISITION: &str = "acquisitionTax";

// ---------------------------------------------------------------------------
// Les paramètres de la demande
// ---------------------------------------------------------------------------

/// L'arrondi de 500/510 demandé (`rounding` de la route).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrondi {
    /// Au centime (`cent`).
    Centime,
    /// Aux 5 centimes en faveur de l'assujetti (`fiveCents`).
    CinqCentimes,
}

impl Arrondi {
    /// La valeur du paramètre et du compte rendu.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Centime => "cent",
            Self::CinqCentimes => "fiveCents",
        }
    }

    /// L'arrondi de la crate.
    pub fn de_la_crate(self) -> Rounding {
        match self {
            Self::Centime => Rounding::Cent,
            Self::CinqCentimes => Rounding::FiveCentsInFavour,
        }
    }

    /// L'arrondi d'une année (`round_payable_to_5ct`).
    pub fn de_l_annee(cinq_centimes: bool) -> Self {
        if cinq_centimes {
            Self::CinqCentimes
        } else {
            Self::Centime
        }
    }
}

/// `submissionType` (AC-1, C-5b-4) : `1` par défaut, `2` ; `3` →
/// `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED` ; toute autre valeur → `400`.
pub fn lire_type_de_depot(brut: Option<&str>) -> Result<SubmissionType, AppError> {
    match brut {
        None | Some("1") => Ok(SubmissionType::FirstFiling),
        Some("2") => Ok(SubmissionType::Corrective),
        Some("3") => Err(AppError::VatXmlSubmissionTypeNotServed {
            submission_type: SubmissionType::AnnualReconciliation.code(),
            year: None,
        }),
        Some(autre) => Err(AppError::Validation(format!(
            "submissionType : « {autre} » n'est pas un type de dépôt (1 ou 2)"
        ))),
    }
}

/// `rounding` (AC-1) : `cent` ou `fiveCents` ; absent → `None` (l'arrondi de
/// l'année) ; toute autre valeur → `400`.
pub fn lire_arrondi(brut: Option<&str>) -> Result<Option<Arrondi>, AppError> {
    match brut {
        None => Ok(None),
        Some("cent") => Ok(Some(Arrondi::Centime)),
        Some("fiveCents") => Ok(Some(Arrondi::CinqCentimes)),
        Some(autre) => Err(AppError::Validation(format!(
            "rounding : « {autre} » n'est pas un arrondi (cent ou fiveCents)"
        ))),
    }
}

/// La demande d'un fichier XML.
#[derive(Debug, Clone)]
pub struct DemandeXml {
    /// L'année du chemin, déjà contrôlée (`annee_du_chemin`).
    pub year: i32,
    /// Le segment brut de la période (contrôlé par le service du formulaire).
    pub period: String,
    /// Le type de dépôt (1 ou 2 ; le 3 est refusé avant).
    pub type_de_depot: SubmissionType,
    /// L'arrondi demandé, ou `None` pour celui de l'année.
    pub arrondi: Option<Arrondi>,
    /// Story 86-9 (revue Pt2p2, L1) — la confirmation des lignes que Kesh ne compte
    /// pas, la même qu'au dépôt ; sans elle, `409 VAT_RETURN_LINES_NOT_COUNTED`.
    pub acknowledge_lines_not_counted: bool,
}

// ---------------------------------------------------------------------------
// Les constatations de Kesh
// ---------------------------------------------------------------------------

/// Les codes de constatation propres à Kesh (refus de la conversion et
/// avertissements du fichier).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CodeKesh {
    /// Un chiffre du formulaire porte des fractions de centime (refus).
    AmountNotInCents,
    /// Un taux n'est pas un entier de centièmes de pour cent (refus).
    RateNotInHundredths,
    /// Le numéro TVA de l'inscription n'a pas la forme d'un UID (refus).
    UidFormat,
    /// Le 500 du fichier diffère de celui du grand livre (avertissement).
    PayableDiffersFromLedger,
    /// La période n'est pas terminée (avertissement).
    PeriodProvisional,
}

impl CodeKesh {
    /// Les cinq codes.
    pub const ALL: [CodeKesh; 5] = [
        Self::AmountNotInCents,
        Self::RateNotInHundredths,
        Self::UidFormat,
        Self::PayableDiffersFromLedger,
        Self::PeriodProvisional,
    ];

    /// Le code stable (préfixe `KESH_` pour les refus de la conversion, qu'il ne
    /// se confonde jamais avec un code de la crate).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AmountNotInCents => "KESH_AMOUNT_NOT_IN_CENTS",
            Self::RateNotInHundredths => "KESH_RATE_NOT_IN_HUNDREDTHS",
            Self::UidFormat => "KESH_UID_FORMAT",
            Self::PayableDiffersFromLedger => "VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER",
            Self::PeriodProvisional => "VAT_XML_PERIOD_PROVISIONAL",
        }
    }

    /// Les noms des valeurs que porte une constatation de ce code, dans
    /// l'ordre : **seule** écriture, que les constructeurs suivent et que la
    /// garde des messages (G34) lit.
    pub fn params(self) -> &'static [&'static str] {
        match self {
            Self::AmountNotInCents => &["box", "element", "rate", "value"],
            Self::RateNotInHundredths => &["rate"],
            Self::UidFormat => &["value"],
            Self::PayableDiffersFromLedger => &["ledger", "xml", "difference"],
            Self::PeriodProvisional => &[],
        }
    }
}

/// La valeur d'un paramètre sans objet pour la constatation (p. ex. `box` d'une
/// ligne par taux) : les messages la reconnaissent par un sélecteur.
pub const SANS_VALEUR: &str = "none";

/// Où se lit un montant refusé : un chiffre du formulaire, ou une ligne par taux.
#[derive(Debug, Clone, Copy)]
enum Siege<'a> {
    /// Le numéro du chiffre du formulaire.
    Chiffre(u16),
    /// Le taux de la ligne, tel qu'écrit à l'écran du décompte.
    LigneAuTaux(&'a str),
}

/// Une constatation de Kesh : code, valeurs nommées, message de repli français.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstatKesh {
    pub code: CodeKesh,
    pub params: Vec<(&'static str, String)>,
    pub message: String,
}

impl ConstatKesh {
    /// Une constatation : les valeurs dans l'ordre de [`CodeKesh::params`].
    fn de(code: CodeKesh, valeurs: Vec<String>, message: String) -> Self {
        debug_assert_eq!(code.params().len(), valeurs.len(), "{code:?}");
        Self {
            code,
            params: code.params().iter().copied().zip(valeurs).collect(),
            message,
        }
    }

    /// Un montant à fractions de centime : soit un chiffre du formulaire
    /// (`Siege::Chiffre`), soit une ligne par taux (`Siege::LigneAuTaux`). Le
    /// paramètre absent vaut [`SANS_VALEUR`] (le sélecteur des messages).
    fn montant_hors_centimes(siege: Siege<'_>, element: &str, valeur: Decimal) -> Self {
        let (chiffre, taux, etiquette) = match siege {
            Siege::Chiffre(c) => (
                c.to_string(),
                SANS_VALEUR.to_string(),
                format!("chiffre {c} ({element})"),
            ),
            Siege::LigneAuTaux(t) => (
                SANS_VALEUR.to_string(),
                t.to_string(),
                format!("ligne au taux de {t} % ({element})"),
            ),
        };
        Self::de(
            CodeKesh::AmountNotInCents,
            vec![chiffre, element.to_string(), taux, valeur.to_string()],
            format!(
                "{etiquette} : le montant {valeur} porte des fractions de centime, que le \
                 fichier ne peut pas écrire"
            ),
        )
    }

    fn taux_hors_centiemes(taux: Decimal) -> Self {
        Self::de(
            CodeKesh::RateNotInHundredths,
            vec![taux.to_string()],
            format!("le taux {taux} % n'est pas un nombre de centièmes de pour cent"),
        )
    }

    fn uid_mal_forme(valeur: &str) -> Self {
        Self::de(
            CodeKesh::UidFormat,
            vec![valeur.to_string()],
            format!("le numéro TVA « {valeur} » n'a pas la forme d'un UID"),
        )
    }

    fn ecart_du_grand_livre(ledger: Amount, xml: Amount) -> Self {
        let difference = Amount::from_cents(xml.cents() - ledger.cents());
        Self::de(
            CodeKesh::PayableDiffersFromLedger,
            vec![ledger.to_string(), xml.to_string(), difference.to_string()],
            format!(
                "l'impôt du fichier ({xml}) diffère de celui du grand livre ({ledger}) de \
                 {difference} : l'écart se lit à la concordance"
            ),
        )
    }

    fn periode_provisoire() -> Self {
        Self::de(
            CodeKesh::PeriodProvisional,
            Vec::new(),
            "la période n'est pas terminée : le décompte est provisoire".to_string(),
        )
    }
}

// ---------------------------------------------------------------------------
// Les clés de message (C-5b-14, C-5b-19)
// ---------------------------------------------------------------------------

/// Le préfixe des clés de message des constatations.
pub const PREFIXE_DES_CLES: &str = "vat-xml-finding-";

/// La clé de **repli** d'un code de la crate : `vat-xml-finding-<code en
/// kebab>`. `match` exhaustif sans joker : un code ajouté à la crate ne compile
/// pas sans sa clé.
pub fn cle_de_repli_de_la_crate(code: FindingCode) -> &'static str {
    match code {
        FindingCode::Form => "vat-xml-finding-form",
        FindingCode::Tva0003 => "vat-xml-finding-tva-0003",
        FindingCode::Tva0005 => "vat-xml-finding-tva-0005",
        FindingCode::Tva0006 => "vat-xml-finding-tva-0006",
        FindingCode::Tva0007 => "vat-xml-finding-tva-0007",
        FindingCode::UidCheckDigit => "vat-xml-finding-uid-check-digit",
        FindingCode::ActivityId => "vat-xml-finding-activity-id",
        FindingCode::SimpleMethodBefore2025 => "vat-xml-finding-simple-method-before-2025",
        FindingCode::DuplicateRate => "vat-xml-finding-duplicate-rate",
        FindingCode::Portal383MixedRates => "vat-xml-finding-portal-383-mixed-rates",
        FindingCode::Portal500510FalseDifference => {
            "vat-xml-finding-portal-500-510-false-difference"
        }
        FindingCode::CalculationOverflow => "vat-xml-finding-calculation-overflow",
    }
}

/// La clé d'un code de Kesh : `vat-xml-finding-<code en kebab>`.
pub fn cle_de_kesh(code: CodeKesh) -> String {
    format!("{PREFIXE_DES_CLES}{}", en_kebab(code.as_str()))
}

/// La clé d'une règle : `<clé de repli>-<règle en kebab>` (C-5b-19).
pub fn cle_de_regle(cle_de_repli: &str, regle: &str) -> String {
    format!("{cle_de_repli}-{}", en_kebab(regle))
}

fn en_kebab(s: &str) -> String {
    s.to_lowercase().replace('_', "-")
}

/// Une constatation telle que le compte rendu et les refus la portent :
/// `{ code, message, params }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConstatRendu {
    pub code: String,
    /// Message traduit ; omis de l'en-tête au-delà de sa borne (C-5b-20).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    pub params: BTreeMap<String, String>,
}

/// La traduction d'une clé et de ses valeurs, `None` si la clé n'existe pas.
pub type Traduire<'a> = &'a (dyn Fn(&str, &FluentArgs<'_>) -> Option<String> + Sync);

/// La traduction par le catalogue de l'installation (`errors::t_args`) : une
/// clé absente se rend telle quelle, d'où `None`.
pub fn traduire_par_l_installation(cle: &str, args: &FluentArgs<'_>) -> Option<String> {
    let s = crate::errors::t_args(cle, cle, args);
    (s != cle).then_some(s)
}

/// La valeur d'un paramètre telle que le message l'écrit : un taux (`rate`,
/// `expected_rate`) au séparateur de la langue, sans zéro final (« 8,1 » en français,
/// `taux_court`) ; la liste `rates` (« 2.6 %, 8.1 % ») taux par taux, séparée par « ; »
/// en français. Les autres valeurs, et `params` (la forme machine du compte rendu),
/// ne changent pas. Décision du mainteneur, release des Epics 81 à 83.
fn taux_pour_le_message(nom: &str, valeur: &str, locale: &str) -> String {
    use std::str::FromStr;
    let un = |v: &str| {
        Decimal::from_str(v.trim())
            .map(|d| kesh_core::accounting::vat::taux_court(d, locale))
            .ok()
    };
    match nom {
        "rate" | "expected_rate" => un(valeur).unwrap_or_else(|| valeur.to_string()),
        "rates" => {
            let lus: Option<Vec<String>> = valeur
                .split(',')
                .map(|t| un(t.trim().trim_end_matches('%')).map(|x| format!("{x} %")))
                .collect();
            let separateur = if locale.starts_with("fr") {
                " ; "
            } else {
                ", "
            };
            lus.map_or_else(|| valeur.to_string(), |v| v.join(separateur))
        }
        _ => valeur.to_string(),
    }
}

/// Rend une constatation : la clé de la règle si `params` porte `rule` et que
/// la clé existe, sinon la clé de repli du code, sinon le message de repli.
fn rendre(
    code: &str,
    cle_de_repli: &str,
    params: &[(&'static str, String)],
    repli: &str,
    traduire: Traduire<'_>,
) -> ConstatRendu {
    let locale = crate::errors::locale_de_l_installation();
    let mut args = FluentArgs::new();
    for (nom, valeur) in params {
        args.set(*nom, taux_pour_le_message(nom, valeur, locale));
    }
    let regle = params.iter().find(|(n, _)| *n == "rule").map(|(_, v)| v);
    let message = regle
        .and_then(|r| traduire(&cle_de_regle(cle_de_repli, r), &args))
        .or_else(|| traduire(cle_de_repli, &args))
        .unwrap_or_else(|| repli.to_string());
    ConstatRendu {
        code: code.to_string(),
        message: Some(message),
        params: params
            .iter()
            .map(|(n, v)| ((*n).to_string(), v.clone()))
            .collect(),
    }
}

/// Rend une constatation de la crate.
pub fn rendre_finding(f: &kesh_vat::Finding, traduire: Traduire<'_>) -> ConstatRendu {
    rendre(
        f.code.as_str(),
        cle_de_repli_de_la_crate(f.code),
        &f.params,
        &f.message,
        traduire,
    )
}

/// Rend une constatation de Kesh.
pub fn rendre_kesh(c: &ConstatKesh, traduire: Traduire<'_>) -> ConstatRendu {
    rendre(
        c.code.as_str(),
        &cle_de_kesh(c.code),
        &c.params,
        &c.message,
        traduire,
    )
}

// ---------------------------------------------------------------------------
// La conversion du formulaire (AC-6)
// ---------------------------------------------------------------------------

/// Ce que le fichier porte hors du formulaire : l'assujetti, la période, le
/// moment, le type de dépôt, la référence et le texte du 280.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entete {
    /// Le numéro TVA de l'inscription (C-5b-7), tel qu'enregistré.
    pub uid: String,
    /// `companies.name`.
    pub organisation_name: String,
    /// L'instant de l'horloge injectable.
    pub generation_time: Timestamp,
    /// Premier jour assujetti de la période (C-5b-5).
    pub du: Date,
    /// Dernier jour assujetti de la période (C-5b-5).
    pub au: Date,
    pub type_de_depot: SubmissionType,
    pub business_reference_id: String,
    /// Le texte du chiffre 280 (C-5b-11), vide si le 280 est nul.
    pub texte_280: String,
    /// `sendingApplication/productVersion` : [`VERSION_DU_PRODUIT`] pour le
    /// fichier d'une période ; la version figée dans l'instantané pour celui
    /// d'un décompte déposé (Story 84-3a, C-3a-1, C-3a-17).
    pub product_version: String,
}

/// Un montant en centimes, **exact** : `None` s'il porte des fractions de
/// centime (jamais d'arrondi, AC-5) ou sort d'un `i64`.
fn en_centimes(montant: Decimal) -> Option<Amount> {
    let c = montant * Decimal::ONE_HUNDRED;
    if !c.fract().is_zero() {
        return None;
    }
    c.to_i64().map(Amount::from_cents)
}

/// Un taux en centièmes de pour cent, **exact** ; `None` sinon.
fn en_centiemes(taux: Decimal) -> Option<TaxRate> {
    let c = taux * Decimal::ONE_HUNDRED;
    if !c.fract().is_zero() {
        return None;
    }
    c.to_u32().and_then(|h| TaxRate::from_hundredths(h).ok())
}

/// Pourquoi la conversion du formulaire en [`VatReturn`] échoue (Story 86-5a1,
/// AC-20, C-5a1-5) : des refus réunis (rendus en `422 VAT_XML_REJECTED`), ou un
/// **invariant rompu** — une ligne par activité sans taux ou au numéro
/// illisible, que la production du XML ne laisse jamais passer (le formulaire
/// porteur de `VAT_NET_RATE_MISSING` est refusé avant) : jamais un `422`, jamais
/// une ligne omise ni écrite à un taux nul, mais une erreur interne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EchecDeConversion {
    /// Les refus de Kesh, tous réunis.
    Refus(Vec<ConstatKesh>),
    /// Un invariant du formulaire rompu (message pour le journal).
    Invariant(String),
}

impl EchecDeConversion {
    /// Les refus, ou `None` pour un invariant rompu.
    pub fn refus(&self) -> Option<&[ConstatKesh]> {
        match self {
            Self::Refus(r) => Some(r),
            Self::Invariant(_) => None,
        }
    }
}

/// Le formulaire en [`VatReturn`], sans recalcul (AC-6). Tous les refus sont
/// réunis : la conversion ne s'arrête pas au premier.
///
/// Story 86-5a1 (AC-20) — pour une méthode simple ([`variante_simple`]), la
/// méthode `simpleTaxRateMethod` : un `suppliesPerTaxRate` par ligne de
/// `supplies_per_activity`, les acquisitions comme en effective,
/// `inputTaxCorrections` le chiffre 415 ; les chiffres lus de la table sont ceux
/// de [`chiffres_de_la_methode`], le 205 excepté (la méthode simple n'a pas
/// d'`opted`).
pub fn vers_vat_return(f: &FormulaireTva, e: &Entete) -> Result<VatReturn, EchecDeConversion> {
    let variante = variante_simple(f.method);
    let chiffres = chiffres_de_la_methode(f.method);
    let mut refus = Vec::new();
    let uid = match Uid::parse(&e.uid) {
        Ok(u) => Some(u),
        Err(_) => {
            refus.push(ConstatKesh::uid_mal_forme(&e.uid));
            None
        }
    };

    // Les chiffres de la table, convertis ; un chiffre nul et facultatif est omis.
    let mut montants: HashMap<u16, Option<Amount>> = HashMap::new();
    for (chiffre, element) in TABLE_DES_CHIFFRES.into_iter().filter(|(c, el)| {
        chiffres.contains(c) && !(variante.is_some() && *el == ElementDuChiffre::Opted)
    }) {
        let valeur = f.chiffre(chiffre).unwrap_or(Decimal::ZERO);
        match en_centimes(valeur) {
            Some(a) => {
                let ecrit = element == ElementDuChiffre::TotalConsideration || a.cents() != 0;
                montants.insert(chiffre, ecrit.then_some(a));
            }
            None => {
                refus.push(ConstatKesh::montant_hors_centimes(
                    Siege::Chiffre(chiffre),
                    element.nom(),
                    valeur,
                ));
                montants.insert(chiffre, None);
            }
        }
    }
    let lu = |chiffre: u16| montants.get(&chiffre).copied().flatten();

    // Lignes de vente : cumulées par taux (C-5b-12), taux décroissant ; le refus
    // se juge sur la base cumulée.
    let mut par_taux: BTreeMap<u32, (Decimal, Decimal)> = BTreeMap::new();
    let mut taux_refuses: BTreeSet<Decimal> = BTreeSet::new();
    for l in &f.supplies_per_rate {
        match en_centiemes(l.rate) {
            Some(t) => {
                let e = par_taux
                    .entry(t.hundredths())
                    .or_insert((l.rate, Decimal::ZERO));
                e.1 += l.base;
            }
            None => {
                taux_refuses.insert(l.rate.normalize());
            }
        }
    }
    let mut ventes = Vec::new();
    for (h, (taux, base)) in par_taux.iter().rev() {
        match en_centimes(*base) {
            Some(turnover) => ventes.push(RatedTurnover {
                tax_rate: TaxRate::from_hundredths(*h).expect("taux déjà borné"),
                turnover,
            }),
            None => refus.push(ConstatKesh::montant_hors_centimes(
                Siege::LigneAuTaux(&taux.normalize().to_string()),
                ELEMENT_LIGNE_DE_VENTE,
                *base,
            )),
        }
    }

    // Acquisitions : une à une, non agrégées (la crate agrège, C-5b-12).
    let mut acquisitions = Vec::new();
    for l in &f.acquisitions {
        let taux = en_centiemes(l.rate);
        if taux.is_none() {
            taux_refuses.insert(l.rate.normalize());
        }
        let base = en_centimes(l.base);
        if base.is_none() {
            refus.push(ConstatKesh::montant_hors_centimes(
                Siege::LigneAuTaux(&l.rate.normalize().to_string()),
                ELEMENT_LIGNE_D_ACQUISITION,
                l.base,
            ));
        }
        if let (Some(tax_rate), Some(turnover)) = (taux, base) {
            acquisitions.push(RatedTurnover { tax_rate, turnover });
        }
    }
    // Story 86-5a1 (AC-20) : les lignes par activité, une à une ; une ligne sans
    // taux ou au numéro illisible est un invariant rompu.
    let mut activites = Vec::new();
    for a in f.supplies_per_activity.iter().flatten() {
        let Some(rate) = a.rate else {
            return Err(EchecDeConversion::Invariant(format!(
                "activité {} sans taux net dans un formulaire sans avertissement bloquant",
                a.activity_number
            )));
        };
        let activity_id = ActivityId::parse(&a.activity_number).map_err(|err| {
            EchecDeConversion::Invariant(format!("numéro d'activité illisible : {err}"))
        })?;
        let taux = en_centiemes(rate);
        if taux.is_none() {
            taux_refuses.insert(rate.normalize());
        }
        let base = en_centimes(a.base);
        if base.is_none() {
            refus.push(ConstatKesh::montant_hors_centimes(
                Siege::LigneAuTaux(&rate.normalize().to_string()),
                ELEMENT_LIGNE_DE_VENTE,
                a.base,
            ));
        }
        if let (Some(tax_rate), Some(turnover)) = (taux, base) {
            activites.push(ActivityTurnover {
                activity_id,
                tax_rate,
                turnover,
            });
        }
    }
    refus.extend(
        taux_refuses
            .into_iter()
            .map(ConstatKesh::taux_hors_centiemes),
    );

    let (Some(uid), true) = (uid, refus.is_empty()) else {
        return Err(EchecDeConversion::Refus(refus));
    };
    let form_of_reporting = match f.consideration {
        VatConsideration::Agreed => FormOfReporting::Agreed,
        VatConsideration::Received => FormOfReporting::Received,
    };
    let various_deduction = lu(CHIFFRE_DIVERS).map(|amount| VariousDeduction {
        amount,
        description: e.texte_280.clone(),
    });
    Ok(VatReturn {
        general: GeneralInformation {
            uid,
            organisation_name: e.organisation_name.clone(),
            generation_time: e.generation_time,
            reporting_period_from: e.du,
            reporting_period_till: e.au,
            type_of_submission: e.type_de_depot,
            form_of_reporting,
            business_reference_id: e.business_reference_id.clone(),
            sending_application: SendingApplication {
                manufacturer: FABRICANT.to_string(),
                product: PRODUIT.to_string(),
                product_version: e.product_version.clone(),
            },
        },
        turnover: TurnoverComputation {
            total_consideration: lu(CHIFFRE_CONTRE_PRESTATIONS).unwrap_or(Amount::ZERO),
            supplies_to_foreign_countries: lu(CHIFFRE_EXONEREES),
            supplies_abroad: lu(CHIFFRE_A_L_ETRANGER),
            transfer_notification_procedure: lu(CHIFFRE_PROCEDURE_DE_DECLARATION),
            supplies_exempt_from_tax: lu(CHIFFRE_EXCLUES),
            reduction_of_consideration: lu(CHIFFRE_DIMINUTIONS),
            various_deduction,
        },
        method: match variante {
            Some(variant) => ReportingMethod::SimpleTaxRate(SimpleTaxRateMethod {
                variant,
                supplies_per_activity: activites,
                acquisition_tax: acquisitions,
                input_tax_corrections: lu(CHIFFRE_CORRECTION_PREALABLE),
            }),
            None => ReportingMethod::Effective(EffectiveMethod {
                gross_or_net: GrossOrNet::Net,
                opted: lu(CHIFFRE_OPTION),
                supplies_per_tax_rate: ventes,
                acquisition_tax: acquisitions,
                input_tax_material_and_services: lu(CHIFFRE_PREALABLE_CHARGES),
                input_tax_investments: lu(CHIFFRE_PREALABLE_INVESTISSEMENTS),
                subsequent_input_tax_deduction: lu(CHIFFRE_DEGREVEMENT_ULTERIEUR),
                input_tax_corrections: lu(CHIFFRE_CORRECTION_PREALABLE),
                input_tax_reductions: lu(CHIFFRE_REDUCTION_DEDUCTION),
            }),
        },
        payable_tax: None,
        other_flows: OtherFlowsOfFunds {
            subsidies: lu(CHIFFRE_SUBVENTIONS),
            donations: lu(CHIFFRE_AUTRES_FONDS),
        },
    })
}

/// La date d'un `NaiveDate` dans la crate (publique depuis la Story 84-3a, qui
/// construit l'en-tête du XML d'un décompte déposé).
pub fn date_de_la_crate(d: NaiveDate) -> Result<Date, AppError> {
    let (Ok(annee), Ok(mois), Ok(jour)) = (
        u16::try_from(d.year()),
        u8::try_from(d.month()),
        u8::try_from(d.day()),
    ) else {
        return Err(AppError::Internal(format!("date hors de la crate : {d}")));
    };
    Date::new(annee, mois, jour).map_err(|e| AppError::Internal(format!("date {d} : {}", e.0)))
}

/// `businessReferenceId` déterministe (C-5b-9) : `kesh-<du>_<au>-<type>`.
pub fn reference_du_depot(du: NaiveDate, au: NaiveDate, type_de_depot: SubmissionType) -> String {
    format!(
        "kesh-{}_{}-{}",
        du.format("%Y-%m-%d"),
        au.format("%Y-%m-%d"),
        type_de_depot.code()
    )
}

/// Caractère admis dans un texte XML 1.0 (production `Char`) : la règle
/// `xml_char` de la crate, privée chez elle.
fn caractere_xml(c: char) -> bool {
    let u = c as u32;
    u == 0x9 || u == 0xA || u == 0xD || (u >= 0x20 && u != 0xFFFE && u != 0xFFFF)
}

/// Le texte du chiffre 280 (C-5b-11) : les libellés distincts des codes des
/// lignes qui y contribuent, triés, joints par `; `, les caractères que XML
/// n'admet pas retirés, les blancs réduits comme `xs:token`, puis bornés à
/// 50 caractères (49 et `…` si le texte dépasse). Vide si le 280 est nul.
pub fn texte_du_280(f: &FormulaireTva, codes: &HashMap<i64, CodeDuFormulaire>) -> String {
    if f.chiffre(CHIFFRE_DIVERS).unwrap_or(Decimal::ZERO).is_zero() {
        return String::new();
    }
    let libelles: BTreeSet<&str> = f
        .lines
        .iter()
        .filter(|l| l.contributions.iter().any(|c| c.chiffre == CHIFFRE_DIVERS))
        .filter_map(|l| codes.get(&l.vat_code_id).map(|c| c.label.as_str()))
        .collect();
    let joint = libelles.into_iter().collect::<Vec<_>>().join("; ");
    let propre: String = joint.chars().filter(|c| caractere_xml(*c)).collect();
    let texte = kesh_vat::xml::token(&propre);
    if texte.chars().count() <= LONGUEUR_MAX_TEXTE_280 {
        return texte;
    }
    let mut coupe: String = texte.chars().take(LONGUEUR_MAX_TEXTE_280 - 1).collect();
    coupe.push('…');
    coupe
}

// ---------------------------------------------------------------------------
// Le compte rendu (AC-4)
// ---------------------------------------------------------------------------

/// Le compte rendu d'un téléchargement réussi (en-tête
/// [`NOM_EN_TETE_DU_COMPTE_RENDU`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompteRendu {
    pub submission_type: u8,
    pub rounding: &'static str,
    /// 500 (positif) ou 510 (négatif) du fichier.
    pub payable_tax: String,
    /// Le solde du grand livre au même arrondi (AC-8).
    pub ledger_payable: String,
    /// Ceux de la crate, puis ceux de Kesh.
    pub warnings: Vec<ConstatRendu>,
    /// Toujours la remarque du faux écart 500/510 du portail.
    pub notices: Vec<ConstatRendu>,
    /// Les avertissements (non bloquants) du formulaire, décomptés par code.
    pub form_warnings: BTreeMap<String, usize>,
}

/// Encode en pourcent (UTF-8) : la valeur ne porte que de l'ASCII visible.
pub fn encoder_en_pourcent(s: &str) -> String {
    utf8_percent_encode(s, ENCODES).to_string()
}

/// Décode une valeur encodée par [`encoder_en_pourcent`].
pub fn decoder_en_pourcent(s: &str) -> Option<String> {
    percent_decode_str(s)
        .decode_utf8()
        .ok()
        .map(|c| c.into_owned())
}

/// La valeur de l'en-tête : le JSON du compte rendu, encodé en pourcent ; au-delà
/// de [`BORNE_EN_TETE_DU_COMPTE_RENDU`] octets, les messages des
/// **avertissements** (non des remarques) sont omis (C-5b-20). Le fichier n'est
/// jamais refusé pour la taille de son compte rendu.
pub fn valeur_de_l_en_tete(cr: &CompteRendu) -> String {
    valeur_de_l_en_tete_de(cr, |c| c.clone())
}

/// [`valeur_de_l_en_tete`] d'un compte rendu **enveloppé** (Story 84-3a : le
/// téléchargement d'un décompte déposé y ajoute son identifiant, son statut et
/// `matchesFiledSha256`) : `envelopper` bâtit l'objet sérialisé depuis le
/// compte rendu, la même règle de borne s'applique (messages des avertissements
/// omis au-delà de [`BORNE_EN_TETE_DU_COMPTE_RENDU`] octets).
pub fn valeur_de_l_en_tete_de<S: Serialize>(
    cr: &CompteRendu,
    envelopper: impl Fn(&CompteRendu) -> S,
) -> String {
    let encode = |c: &CompteRendu| {
        encoder_en_pourcent(
            &serde_json::to_string(&envelopper(c)).expect("compte rendu sérialisable"),
        )
    };
    let complete = encode(cr);
    if complete.len() <= BORNE_EN_TETE_DU_COMPTE_RENDU {
        return complete;
    }
    let mut reduit = cr.clone();
    for w in &mut reduit.warnings {
        w.message = None;
    }
    encode(&reduit)
}

// ---------------------------------------------------------------------------
// Le service (AC-2)
// ---------------------------------------------------------------------------

/// Le fichier XML d'une période et son compte rendu.
#[derive(Debug, Clone)]
pub struct XmlTva {
    /// Le XML, UTF-8 sans BOM, tel que la crate l'écrit.
    pub xml: String,
    /// Le nom de la société (nom du fichier).
    pub company_name: String,
    /// La langue de la comptabilité (`accounting_language`), pour le nom du
    /// fichier.
    pub accounting_language: String,
    /// Bornes du fichier (assujetties, C-5b-5, C-5b-18).
    pub du: NaiveDate,
    pub au: NaiveDate,
    /// Période provisoire (suffixe `-provisoire`).
    pub provisoire: bool,
    /// Décompte rectificatif (suffixe `-rectificatif`).
    pub rectificatif: bool,
    /// Concordance annuelle (suffixe `-concordance`, Story 84-5).
    pub concordance: bool,
    /// Le compte rendu (en-tête).
    pub compte_rendu: CompteRendu,
}

/// Le fichier XML d'une période (AC-2) : exige l'export du formulaire, lit le
/// formulaire et son entrée par le service **non tracé** de 83-1b (ses refus
/// tels quels), refuse un formulaire non déposable, lit la société, les
/// inscriptions suisses et l'instant, convertit, fait contrôler et écrire le
/// fichier par la crate, compare les 500, puis trace l'export réussi.
///
/// Le réglage de l'année n'est pas relu : forme et arrondi de l'année sont ceux
/// du formulaire rendu.
pub async fn xml_tva(
    acces: &ContexteAcces,
    lecture: &Lecture,
    trace: &Trace,
    demande: DemandeXml,
) -> Result<XmlTva, AppError> {
    xml_tva_avec(acces, lecture, trace, demande, &traduire_par_l_installation).await
}

/// [`xml_tva`], la traduction des messages donnée.
pub async fn xml_tva_avec(
    acces: &ContexteAcces,
    lecture: &Lecture,
    trace: &Trace,
    demande: DemandeXml,
    traduire: Traduire<'_>,
) -> Result<XmlTva, AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.export)?;
    let (entree, form) =
        formulaire_tva_et_entree(acces, lecture, demande.year, &demande.period).await?;

    // AC-3 : un avertissement bloquant → refus, une entrée par code.
    if form.a_un_avertissement_bloquant() {
        return Err(AppError::VatXmlFormNotFileable {
            warnings: avertissements_bloquants(&form),
        });
    }
    // Story 86-9 (revue Pt2p2, L1) : un fichier à déposer qui laisse des lignes de
    // côté exige la confirmation du dépôt.
    let non_comptees: Vec<AvertissementInstantane> = form
        .lignes_a_confirmer()
        .into_iter()
        .map(AvertissementInstantane::from)
        .collect();
    if !non_comptees.is_empty() && !demande.acknowledge_lines_not_counted {
        return Err(AppError::VatReturnLinesNotCounted {
            lines: non_comptees,
        });
    }

    let (company_name, accounting_language) = identite_societe(acces, lecture).await?;
    let inscriptions = inscriptions_suisses(acces, lecture).await?;
    let (Some(du), Some(au)) = (form.period.from, form.period.till) else {
        return Err(AppError::Internal(
            "formulaire servi sans bornes assujetties".to_string(),
        ));
    };
    let uid = numero_tva_a_la_date(&inscriptions, au)
        .ok_or_else(|| {
            AppError::Internal(format!(
                "aucune inscription suisse ne couvre le dernier jour assujetti {au}"
            ))
        })?
        .to_string();
    let maintenant = lecture.horloge().maintenant();
    let generation_time = Timestamp::from_unix_seconds(maintenant.timestamp())
        .map_err(|e| AppError::Internal(format!("horodatage : {}", e.0)))?;
    let arrondi = demande
        .arrondi
        .unwrap_or_else(|| Arrondi::de_l_annee(form.round_payable_to_5ct));

    let entete = Entete {
        uid,
        organisation_name: company_name.clone(),
        generation_time,
        du: date_de_la_crate(du)?,
        au: date_de_la_crate(au)?,
        type_de_depot: demande.type_de_depot,
        business_reference_id: reference_du_depot(du, au, demande.type_de_depot),
        texte_280: texte_du_280(&form, &entree.codes),
        product_version: VERSION_DU_PRODUIT.to_string(),
    };

    let XmlProduit {
        xml,
        compte_rendu,
        payable_tax: xml_payable,
    } = produire_xml(&form, &entete, arrondi, traduire)?;

    // C-5b-15 : la trace suit une génération réussie.
    tracer_export_xml_tva(
        trace,
        acces,
        DetailsExportXml {
            year: form.period.year,
            period: form.period.number,
            period_start: form.period.calendar_from,
            period_end: form.period.calendar_till,
            submission_type: demande.type_de_depot.code(),
            rounding: arrondi.as_str(),
            payable_tax: xml_payable.to_string(),
            lines_not_counted: non_comptees,
        },
    )
    .await;

    Ok(XmlTva {
        xml,
        company_name,
        accounting_language,
        du,
        au,
        provisoire: form.period.provisional,
        rectificatif: demande.type_de_depot == SubmissionType::Corrective,
        concordance: false,
        compte_rendu,
    })
}

/// Le fichier produit : le XML, son compte rendu et le 500/510 que la crate y
/// écrit.
#[derive(Debug, Clone)]
pub struct XmlProduit {
    /// Le XML, UTF-8 sans BOM, tel que la crate l'écrit.
    pub xml: String,
    /// Le compte rendu (en-tête `Kesh-Vat-Xml-Report`).
    pub compte_rendu: CompteRendu,
    /// 500 (positif) ou 510 (négatif) du fichier.
    pub payable_tax: Amount,
}

/// La production **pure** du fichier XML (extraite de [`xml_tva_avec`] par la
/// Story 84-3a, D-3 (d), sans changement de comportement) : refuse un
/// formulaire non déposable (`409 VAT_XML_FORM_NOT_FILEABLE`), convertit le
/// formulaire, le fait contrôler et écrire par la crate (`422
/// VAT_XML_REJECTED`, tous les refus réunis), compare le 500 du fichier à celui
/// du formulaire au même arrondi, et assemble le compte rendu. Aucune lecture
/// ni trace : le formulaire de la période (83-5b) et celui d'un instantané
/// déposé (84-3a) passent par elle seule.
pub fn produire_xml(
    form: &FormulaireTva,
    entete: &Entete,
    arrondi: Arrondi,
    traduire: Traduire<'_>,
) -> Result<XmlProduit, AppError> {
    // AC-3 : un avertissement bloquant → refus, une entrée par code.
    if form.a_un_avertissement_bloquant() {
        return Err(AppError::VatXmlFormNotFileable {
            warnings: avertissements_bloquants(form),
        });
    }
    // AC-5 : la conversion, puis la crate ; tous les refus réunis.
    let ret = vers_vat_return(form, entete).map_err(|echec| match echec {
        EchecDeConversion::Refus(refus) => AppError::VatXmlRejected {
            errors: refus.iter().map(|c| rendre_kesh(c, traduire)).collect(),
            warnings: Vec::new(),
        },
        // Story 86-5a1 (AC-20) : un invariant rompu n'est jamais un `422`.
        EchecDeConversion::Invariant(m) => {
            tracing::error!(message = %m, "conversion du formulaire de TVA en XML");
            AppError::Internal(m)
        }
    })?;
    let options = kesh_vat::Options {
        rounding: arrondi.de_la_crate(),
        business_checks: true,
    };
    let declaration = kesh_vat::generate(&ret, &options).map_err(|r| AppError::VatXmlRejected {
        errors: r
            .errors
            .iter()
            .map(|f| rendre_finding(f, traduire))
            .collect(),
        warnings: r
            .warnings
            .iter()
            .map(|f| rendre_finding(f, traduire))
            .collect(),
    })?;

    // AC-8 : le 500 du grand livre au même arrondi, comparé à celui du fichier.
    let ledger = arrondir_solde(form.totals.payable, arrondi == Arrondi::CinqCentimes)
        .map_err(|_| AppError::Internal("arrondi du solde hors de portée".to_string()))?;
    let ledger = en_centimes(ledger)
        .ok_or_else(|| AppError::Internal("solde arrondi hors du centime".to_string()))?;
    let xml_payable = declaration.payable_tax;

    let mut warnings: Vec<ConstatRendu> = declaration
        .warnings
        .iter()
        .map(|f| rendre_finding(f, traduire))
        .collect();
    let mut kesh = Vec::new();
    if ledger != xml_payable {
        kesh.push(ConstatKesh::ecart_du_grand_livre(ledger, xml_payable));
    }
    if form.period.provisional {
        kesh.push(ConstatKesh::periode_provisoire());
    }
    warnings.extend(kesh.iter().map(|c| rendre_kesh(c, traduire)));
    let mut form_warnings: BTreeMap<String, usize> = BTreeMap::new();
    for w in &form.warnings {
        *form_warnings
            .entry(w.code.as_str().to_string())
            .or_default() += 1;
    }
    let compte_rendu = CompteRendu {
        submission_type: entete.type_de_depot.code(),
        rounding: arrondi.as_str(),
        payable_tax: xml_payable.to_string(),
        ledger_payable: ledger.to_string(),
        warnings,
        notices: declaration
            .notices
            .iter()
            .map(|f| rendre_finding(f, traduire))
            .collect(),
        form_warnings,
    };
    Ok(XmlProduit {
        xml: declaration.xml,
        compte_rendu,
        payable_tax: xml_payable,
    })
}

/// Les avertissements bloquants d'un formulaire, une entrée par code (AC-3) :
/// `{ code, title, lineId, count }`, le titre traduit par la clé de 83-2a, le
/// premier `lineId` renseigné (ordre des `lines` du formulaire, que suivent ses
/// avertissements) ou `null`.
pub fn avertissements_bloquants(form: &FormulaireTva) -> Vec<serde_json::Value> {
    let mut par_code: BTreeMap<&'static str, (Option<i64>, usize)> = BTreeMap::new();
    let mut ordre: Vec<&'static str> = Vec::new();
    for w in form.warnings.iter().filter(|w| w.blocking) {
        let code = w.code.as_str();
        let e = par_code.entry(code).or_insert_with(|| {
            ordre.push(code);
            (None, 0)
        });
        if e.0.is_none() {
            e.0 = w.line_id;
        }
        e.1 += 1;
    }
    ordre
        .into_iter()
        .map(|code| {
            let (line_id, count) = par_code[&code];
            let cle = cle_du_titre_d_avertissement(code);
            serde_json::json!({
                "code": code,
                "title": crate::errors::t(&cle, code),
                "lineId": line_id,
                "count": count,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "vat_xml_tests.rs"]
mod tests;
