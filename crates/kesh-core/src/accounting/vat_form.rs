//! Le formulaire de décompte de la TVA de l'AFC, méthode effective (Story 83-1a)
//! et méthode des taux de la dette fiscale nette (TDFN, Story 86-5a1) —
//! **un seul calcul, pur, sans I/O**.
//!
//! **Méthode simple (Story 86-5a1)** : la même boucle, les mêmes filtres et le
//! même assemblage ; seules les contributions d'une ligne
//! ([`contributions_de_ligne_simple`]) et les totaux ([`totaux_simples`]) changent
//! avec la méthode, choisie par [`variante_simple`]. La vente d'une activité
//! compte au 200 TVA comprise et à sa ligne par activité
//! ([`LigneParActivite`], chiffre [`CHIFFRE_PAR_ACTIVITE`]) ; l'impôt se calcule
//! **par activité** (base cumulée × taux net de l'année), jamais par ligne.
//!
//! Chaque chiffre est une somme de lignes d'écriture **codées** et **datées de la
//! période** (art. 70 al. 1 LTVA) : Kesh ne lit ni le statut ni le type des
//! documents, ni le journal, ni la provenance d'une écriture. Le calcul rend chaque
//! chiffre **avec les lignes qui le composent** ([`LigneDuFormulaire::contributions`]),
//! si bien que le décompte se reproduit depuis le grand livre.
//!
//! - **Juridiction** : seules les lignes dont le code est suisse comptent ; une
//!   ligne d'une autre juridiction est ignorée avec un avertissement non bloquant
//!   (défense en profondeur derrière le filtre de la lecture, AC-3).
//! - **Bases et impôts sommés séparément**, ligne par ligne, sans jointure entre
//!   une ligne de base et ses lignes de TVA (AC-4).
//! - **Chiffres datés** : le chiffre d'une vente imposable ou d'une acquisition
//!   suit la version du formulaire à la date de l'écriture
//!   ([`vat_chiffres`](crate::accounting::vat_chiffres)) ; aucun numéro de ces
//!   chiffres n'est écrit ici (garde mécanique des tests, AC-5). Les chiffres que
//!   le calcul connaît par leur numéro sont les constantes `CHIFFRE_*` de ce
//!   module, et nulle part ailleurs (C-1a-6).
//! - **Aucune ligne perdue en silence** : toute ligne suisse d'un jour inscrit
//!   contribue, est « sans contribution admise » ([`SANS_CONTRIBUTION_ADMISE`]) ou
//!   porte un avertissement bloquant qui la nomme (AC-9).
//! - **Montants exacts** (`Decimal`, aucun arrondi intermédiaire) ; seul
//!   `payableRounded` est arrondi, par `kesh_vat::tax::round` (AC-10, AC-11).
//!
//! La lecture des lignes, des codes, des taux à la date et des inscriptions, les
//! routes et l'horloge sont la Story 83-1b : ce module ne reçoit que des données.
//! Ses tests vivent dans `vat_form_tests.rs` ; le générateur des propriétés, dans
//! `vat_form_generateur.rs` (feature `test-support`).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;
use std::str::FromStr;

use chrono::{Datelike, Months, NaiveDate};
use kesh_vat::Amount;
use kesh_vat::tax::{ExactAmount, Overflow, Rounding, round};
use rust_decimal::Decimal;
use serde::{Serialize, Serializer};

use crate::accounting::balance::Journal;
use crate::accounting::vat_chiffres::{
    VERSIONS_DES_CHIFFRES, chiffre_de_deduction, chiffre_du_code, version_a_la_date,
};
use crate::accounting::vat_codes::{VatCodeKind, VatMethod};
use crate::accounting::vat_lines::{
    CodeAvertissementTva, CodeLu, VatLineRole, est_code_d_achat, est_cote_impot_prealable,
    tolerance_tva, tva_attendue,
};
use crate::accounting::vat_settings::{
    Inscription, MotifNonAssujetti, ReglageAnnee, VatConsideration, VatPeriodicity,
    inscription_a_la_date,
};
use crate::chart_of_accounts::{AccountRole, AccountType};

// ---------------------------------------------------------------------------
// Les chiffres du formulaire connus par leur numéro (AC-8, AC-14 ; C-1a-6)
// ---------------------------------------------------------------------------

/// Total des contre-prestations convenues (somme des chiffres d'affaires).
pub const CHIFFRE_CONTRE_PRESTATIONS: u16 = 200;
/// Prestations imposées par option (« dont », hors du 289).
pub const CHIFFRE_OPTION: u16 = 205;
/// Prestations exonérées (exportations…).
pub const CHIFFRE_EXONEREES: u16 = 220;
/// Prestations fournies à l'étranger.
pub const CHIFFRE_A_L_ETRANGER: u16 = 221;
/// Transferts selon la procédure de déclaration.
pub const CHIFFRE_PROCEDURE_DE_DECLARATION: u16 = 225;
/// Prestations exclues du champ de l'impôt.
pub const CHIFFRE_EXCLUES: u16 = 230;
/// Diminutions de la contre-prestation (art. 41 LTVA).
pub const CHIFFRE_DIMINUTIONS: u16 = 235;
/// Divers.
pub const CHIFFRE_DIVERS: u16 = 280;
/// Total des déductions : 220 + 221 + 225 + 230 + 235 + 280.
pub const CHIFFRE_DEDUCTIONS: u16 = 289;
/// Chiffre d'affaires imposable : 200 − 289.
pub const CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE: u16 = 299;
/// Impôt préalable sur le matériel et les prestations de services.
pub const CHIFFRE_PREALABLE_CHARGES: u16 = 400;
/// Impôt préalable des acquisitions (côté `VatRecoverable` d'une ligne de TVA d'un
/// code d'acquisition) : depuis la Story 83-4a (décision Q-1-4), le chiffre de
/// déduction vient du code ([`chiffre_de_deduction`], 400 ou 405) ; cette
/// constante n'est plus que le **repli** d'un code antérieur sans chiffre ou à
/// chiffre hors règle (C-4a-1, C-4a-4).
pub const CHIFFRE_PREALABLE_DES_ACQUISITIONS: u16 = CHIFFRE_PREALABLE_CHARGES;
/// Impôt préalable sur les investissements et autres charges d'exploitation.
pub const CHIFFRE_PREALABLE_INVESTISSEMENTS: u16 = 405;
/// Dégrèvement ultérieur de l'impôt préalable.
pub const CHIFFRE_DEGREVEMENT_ULTERIEUR: u16 = 410;
/// Correction de l'impôt préalable (double affectation…).
pub const CHIFFRE_CORRECTION_PREALABLE: u16 = 415;
/// Réduction de la déduction de l'impôt préalable (subventions…).
pub const CHIFFRE_REDUCTION_DEDUCTION: u16 = 420;
/// Montant à payer.
pub const CHIFFRE_IMPOT_DU: u16 = 500;
/// Avoir de l'assujetti.
pub const CHIFFRE_AVOIR: u16 = 510;
/// Subventions et autres contributions des pouvoirs publics.
pub const CHIFFRE_SUBVENTIONS: u16 = 900;
/// Dons, dividendes, dédommagements et autres fonds hors contre-prestation.
pub const CHIFFRE_AUTRES_FONDS: u16 = 910;

/// Les chiffres de `figures`, dans l'ordre **fixe** du formulaire, zéros compris
/// (AC-14). Seule écriture de cette liste : `figures` la parcourt, l'écran (83-2a)
/// la lit pour la parité de ses libellés.
pub const CHIFFRES_DU_FORMULAIRE: [u16; 19] = [
    CHIFFRE_CONTRE_PRESTATIONS,
    CHIFFRE_OPTION,
    CHIFFRE_EXONEREES,
    CHIFFRE_A_L_ETRANGER,
    CHIFFRE_PROCEDURE_DE_DECLARATION,
    CHIFFRE_EXCLUES,
    CHIFFRE_DIMINUTIONS,
    CHIFFRE_DIVERS,
    CHIFFRE_DEDUCTIONS,
    CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE,
    CHIFFRE_PREALABLE_CHARGES,
    CHIFFRE_PREALABLE_INVESTISSEMENTS,
    CHIFFRE_DEGREVEMENT_ULTERIEUR,
    CHIFFRE_CORRECTION_PREALABLE,
    CHIFFRE_REDUCTION_DEDUCTION,
    CHIFFRE_IMPOT_DU,
    CHIFFRE_AVOIR,
    CHIFFRE_SUBVENTIONS,
    CHIFFRE_AUTRES_FONDS,
];

/// Story 86-5a1 (AC-3) — les chiffres de `figures` en **méthode simple** (TDFN,
/// taux forfaitaire), lus de [`kesh_vat::droit::CHIFFRES_FORMULAIRE_SIMPLE`]
/// (aucun second littéral) : l'ordre relatif de [`CHIFFRES_DU_FORMULAIRE`], sans
/// impôt préalable.
pub const CHIFFRES_DU_FORMULAIRE_SIMPLE: [u16; 15] = kesh_vat::droit::CHIFFRES_FORMULAIRE_SIMPLE;

/// Story 86-5a1 (AC-3) — le chiffre que porte chaque ligne par activité (la
/// ligne « Prestations » du formulaire TDFN), lu de
/// [`kesh_vat::droit::CHIFFRE_PAR_ACTIVITE`].
pub const CHIFFRE_PAR_ACTIVITE: u16 = kesh_vat::droit::CHIFFRE_PAR_ACTIVITE;

/// Story 86-5a1 (AC-3) — les chiffres de `figures` d'une méthode. **Seule**
/// écriture « méthode → chiffres » : `figures` la parcourt.
pub fn chiffres_de_la_methode(m: VatMethod) -> &'static [u16] {
    match m {
        VatMethod::Effective => &CHIFFRES_DU_FORMULAIRE,
        VatMethod::NetTaxRate | VatMethod::FlatRate => &CHIFFRES_DU_FORMULAIRE_SIMPLE,
    }
}

/// Story 86-5a1 (AC-4) — la variante de la méthode simple d'une méthode
/// (`None` en méthode effective). **Seule** correspondance méthode → variante :
/// le calcul et le XML la lisent (le taux forfaitaire, non servi par l'Epic 86,
/// s'y branchera sans reprise).
pub fn variante_simple(m: VatMethod) -> Option<kesh_vat::SimpleVariant> {
    match m {
        VatMethod::Effective => None,
        VatMethod::NetTaxRate => Some(kesh_vat::SimpleVariant::NetTaxRate),
        VatMethod::FlatRate => Some(kesh_vat::SimpleVariant::FlatTaxRate),
    }
}

/// Les chiffres de vente **non imposables** : la base d'un code qui les porte
/// compte au 200 et à son chiffre, son débit réduit ce chiffre (C-1-4, Q-1-3).
pub const CHIFFRES_NON_IMPOSABLES: [u16; 5] = [
    CHIFFRE_EXONEREES,
    CHIFFRE_A_L_ETRANGER,
    CHIFFRE_PROCEDURE_DE_DECLARATION,
    CHIFFRE_EXCLUES,
    CHIFFRE_DIVERS,
];

/// Story 86-9 (R-10) — **le** prédicat d'une vente que la méthode simple (TDFN,
/// taux forfaitaire) ne sait pas compter : une vente (`kind`) **sans activité**
/// (`a_une_activite`), sans chiffre, à l'option (205) ou aux diminutions (235).
/// Seule écriture de la condition : le calcul du formulaire
/// (`contributions_de_ligne_simple`, `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`,
/// bloquant) et l'avertissement de la saisie
/// ([`crate::accounting::vat_lines::avertissements_lignes_non_servies`],
/// `VAT_LINE_NOT_SERVED_BY_METHOD`, jamais un refus) l'appellent.
pub fn vente_non_servie_en_methode_simple(
    kind: VatCodeKind,
    a_une_activite: bool,
    form_box: Option<u16>,
) -> bool {
    variante_de_vente_non_servie(kind, a_une_activite, form_box).is_some()
}

/// Story 86-9 (temps 2, C-9-19) — la variante de la vente que
/// [`vente_non_servie_en_methode_simple`] désigne, `None` sinon : sans chiffre
/// (imposable), à l'option (205), aux diminutions (235). Seule écriture de la
/// condition.
pub fn variante_de_vente_non_servie(
    kind: VatCodeKind,
    a_une_activite: bool,
    form_box: Option<u16>,
) -> Option<VarianteVenteNonServie> {
    if kind != VatCodeKind::Sale || a_une_activite {
        return None;
    }
    match form_box {
        None => Some(VarianteVenteNonServie::Taxable),
        Some(CHIFFRE_OPTION) => Some(VarianteVenteNonServie::Option),
        Some(CHIFFRE_DIMINUTIONS) => Some(VarianteVenteNonServie::Reduction),
        Some(_) => None,
    }
}

/// Story 86-9 (temps 2, C-9-19, **provisoire**, à confirmer par le décideur TVA)
/// — la raison pour laquelle la méthode de l'année ne compte pas une ligne
/// (`reason` de `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` et, pour la seule
/// [`Self::SaleWithoutActivity`], de `VAT_LINE_NOT_SERVED_BY_METHOD`). **Liste
/// close** : l'écran choisit son message par elle, et le geste qu'il propose en
/// dépend (« retirer le code » ne vaut jamais pour une ligne dont dépend un
/// montant déclaré).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RaisonLigneNonServie {
    /// Une vente sans activité, sans chiffre, au 205 ou au 235, en méthode
    /// simple ([`variante_de_vente_non_servie`]).
    SaleWithoutActivity,
    /// Un code d'activité non valide pour la méthode simple de l'année.
    ActivityCodeNotValidForMethod,
    /// Un code d'activité en méthode effective.
    ActivityCodeInEffective,
    /// Une ligne de TVA d'une vente (ou d'un code hors champ) en méthode simple.
    SaleTaxLine,
    /// Une ligne d'impôt préalable ou de TVA d'une acquisition en méthode
    /// simple.
    InputTaxLine,
    /// Une correction d'un autre chiffre que le 415 en méthode simple.
    CorrectionNotCounted,
}

/// Story 86-9 (C-9-19) — la variante d'une [`RaisonLigneNonServie::SaleWithoutActivity`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VarianteVenteNonServie {
    /// Sans chiffre.
    Taxable,
    /// Au chiffre de l'option (205).
    Option,
    /// Au chiffre des diminutions (235).
    Reduction,
}

/// Story 86-9 (C-9-19) — l'origine d'une ligne de TVA non comptée
/// ([`RaisonLigneNonServie::SaleTaxLine`], [`RaisonLigneNonServie::InputTaxLine`]) :
/// saisie, ou recopiée par une contre-passation (`est_contre_passation`, qui ne dit
/// pas la méthode de l'année contre-passée).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrigineLigneNonServie {
    /// Une ligne saisie (ou recodée) telle quelle.
    Entry,
    /// Une ligne recopiée par une contre-passation.
    Reversal,
}

/// Story 86-9 (revue P1 du point bloquant, H1 ; **provisoire**, à confirmer par le
/// décideur TVA) — le geste que Kesh permet sur l'écriture d'une ligne non
/// servie (`remedy`). **Liste close.** Le calcul, pur, ne connaît pas l'état de
/// l'écriture : l'appelant le pose par [`AvertissementFormulaire::qualifier`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemedeLigneNonServie {
    /// Une écriture saisie, modifiable : la corriger.
    EditEntry,
    /// L'écriture d'une facture client qui se dévalide.
    UnvalidateInvoice,
    /// L'écriture d'achat d'une facture fournisseur qui repasse en brouillon.
    UnvalidateSupplierInvoice,
    /// Aucun geste possible en l'état (contre-passation, pièce qui ne repasse pas
    /// en brouillon, exercice clos, décompte déposé), ou aucun que Kesh sache juste
    /// (toute correction de l'impôt préalable) : la ligne se **confirme** au dépôt.
    /// Ce qui l'empêche est nommé par [`EmpechementLigneNonServie`].
    None,
}

/// Story 86-9 (revue Pt2p2, M3 ; **provisoire**) — ce qui empêche, aujourd'hui, de
/// corriger l'écriture d'une ligne non servie (`obstacles`). **Liste close**, servie
/// dans cet ordre. L'écran **nomme** l'empêchement ; il ne dit comment le lever que
/// pour une facture réglée par un seul règlement unitaire ([`Self::InvoiceSettled`],
/// seule), dont un test par HTTP mène le chemin jusqu'au dépôt.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum EmpechementLigneNonServie {
    /// Une contre-passation, une écriture contre-passée, une réévaluation, un
    /// paiement détaché : jamais modifiable.
    EntryFixed,
    /// L'exercice de l'écriture, ou un exercice postérieur, est clos.
    FiscalYearClosed,
    /// Un décompte de TVA déposé compte l'écriture ou couvre sa date.
    VatReturnFiled,
    /// La facture client a été envoyée.
    InvoiceEmailed,
    /// La facture client a été créditée par un avoir.
    InvoiceCredited,
    /// La facture client a un historique de rappels.
    InvoiceReminded,
    /// La facture client est réglée par **un seul** règlement unitaire, qui ne règle
    /// qu'elle : le seul cas que les tests par HTTP mènent jusqu'au dépôt.
    InvoiceSettled,
    /// Story 86-9 (revue Pt2p3, L3) — la facture client est réglée autrement : plusieurs
    /// règlements, ou un règlement groupé — avec d'autres factures, ou seule avec un écart
    /// ou des frais de rappel (revue Pt2p5, L2). Aucun test ne mène ces cas jusqu'au
    /// dépôt : l'écran ne donne aucun chemin.
    InvoiceSettledJointly,
    /// La facture client est réglée autrement (reste soldé, ou règlement d'avant les
    /// lignes de règlement).
    InvoicePaid,
    /// La facture fournisseur est payée (ou n'est plus à payer).
    SupplierInvoicePaid,
    /// La facture fournisseur est dans un lot de paiement en cours.
    SupplierInvoiceInBatch,
    /// Story 86-9 (revue Pt2p4) — la facture fournisseur est annulée, et son achat et
    /// la contre-passation de l'annulation portent la même date et sont encore en miroir
    /// (mêmes codes, rôles et montants opposés, revue Pt2p5) : les deux lignes,
    /// non comptées par la même méthode, se compensent. Rien n'est à corriger ni à
    /// faire vérifier ; porté par l'achat et par sa contre-passation.
    SupplierInvoiceCancelled,
    /// L'écriture est rapprochée d'une transaction bancaire.
    BankMatched,
    /// L'écriture est celle d'une autre pièce (avoir, règlement, décompte).
    OtherDocument,
    /// La période est verrouillée.
    PeriodLocked,
    /// Un compte de l'écriture est gelé.
    AccountFrozen,
}

/// Story 86-9 (revue Pt2p2, M3) — ce que l'appelant sait de l'écriture d'une ligne
/// non servie : le geste, et ce qui l'empêche ou le retient.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JugementLigneNonServie {
    pub remede: RemedeLigneNonServie,
    /// Triés, sans doublon.
    pub empechements: Vec<EmpechementLigneNonServie>,
}

/// Story 86-9 (revue Pt2p2, M3) — ce que des ventes non comptées font au chiffre
/// d'affaires déclaré, en deux sommes qui ne se compensent pas : une vente omise n'est
/// pas excusée par une diminution omise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OmissionDuChiffreDAffaires {
    /// Il manque ce montant au chiffre d'affaires déclaré.
    pub turnover_too_low: Decimal,
    /// Le chiffre d'affaires déclaré n'est pas réduit de ce montant.
    pub turnover_not_reduced: Decimal,
}

impl OmissionDuChiffreDAffaires {
    /// La somme des `turnoverGap` ([`AvertissementFormulaire::turnover_gap`]).
    pub fn des_ecarts(ecarts: impl IntoIterator<Item = Option<Decimal>>) -> Self {
        let mut o = Self::default();
        for e in ecarts.into_iter().flatten() {
            if e.is_sign_negative() {
                o.turnover_not_reduced -= e;
            } else {
                o.turnover_too_low += e;
            }
        }
        o
    }

    /// Aucune vente parmi les lignes.
    pub fn est_nulle(&self) -> bool {
        self.turnover_too_low.is_zero() && self.turnover_not_reduced.is_zero()
    }
}

impl RemedeLigneNonServie {
    /// Sans geste, la ligne n'empêche pas le décompte : elle se confirme au
    /// dépôt (`acknowledgeLinesNotCounted`). Avec un geste, elle le refuse.
    pub fn exige_confirmation(self) -> bool {
        self == Self::None
    }
}

/// Story 86-9 (C-9-19) — le détail d'une ligne non servie : raison, variante,
/// origine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DetailNonServi {
    pub reason: Option<RaisonLigneNonServie>,
    pub variant: Option<VarianteVenteNonServie>,
    pub origin: Option<OrigineLigneNonServie>,
}

impl DetailNonServi {
    /// Une raison sans variante ni origine.
    pub fn raison(reason: RaisonLigneNonServie) -> Self {
        Self {
            reason: Some(reason),
            ..Self::default()
        }
    }

    /// `sale_without_activity` et sa variante, lue par
    /// [`variante_de_vente_non_servie`] (chiffre `form_box` d'une vente sans
    /// activité).
    pub fn vente_sans_activite(form_box: Option<u16>) -> Self {
        Self {
            reason: Some(RaisonLigneNonServie::SaleWithoutActivity),
            variant: variante_de_vente_non_servie(VatCodeKind::Sale, false, form_box),
            origin: None,
        }
    }

    /// Une ligne non `base` en méthode simple, selon le genre de son code :
    /// vente ou hors champ → `sale_tax_line` ; achat ou acquisition →
    /// `input_tax_line` ; correction → `correction_not_counted` ; l'origine
    /// (`entry`, `reversal`) pour les deux premières.
    fn de_ligne_de_tva(l: &LigneCodeeLue, code: &CodeDuFormulaire) -> Self {
        let origin = Some(if l.est_contre_passation {
            OrigineLigneNonServie::Reversal
        } else {
            OrigineLigneNonServie::Entry
        });
        match code.lu.kind {
            VatCodeKind::Sale | VatCodeKind::Outside => Self {
                origin,
                ..Self::raison(RaisonLigneNonServie::SaleTaxLine)
            },
            VatCodeKind::Purchase | VatCodeKind::Acquisition => Self {
                origin,
                ..Self::raison(RaisonLigneNonServie::InputTaxLine)
            },
            VatCodeKind::Correction => Self::raison(RaisonLigneNonServie::CorrectionNotCounted),
        }
    }
}

/// Les chiffres qui composent le 289.
pub const CHIFFRES_DES_DEDUCTIONS: [u16; 6] = [
    CHIFFRE_EXONEREES,
    CHIFFRE_A_L_ETRANGER,
    CHIFFRE_PROCEDURE_DE_DECLARATION,
    CHIFFRE_EXCLUES,
    CHIFFRE_DIMINUTIONS,
    CHIFFRE_DIVERS,
];

/// Les trois chiffres des corrections de l'impôt préalable (Story 83-4a, AC-1) :
/// leurs lignes forment la liste `corrections`, et un montant négatif sur la
/// période porte l'avertissement `VAT_FORM_CORRECTION_NEGATIVE`.
pub const CHIFFRES_DE_CORRECTION: [u16; 3] = [
    CHIFFRE_DEGREVEMENT_ULTERIEUR,
    CHIFFRE_CORRECTION_PREALABLE,
    CHIFFRE_REDUCTION_DEDUCTION,
];

/// Le sens dans lequel une ligne de TVA d'un code d'achat ou de correction
/// s'ajoute à son chiffre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sens {
    /// `débit − crédit`.
    DebitMoinsCredit,
    /// `crédit − débit`.
    CreditMoinsDebit,
}

impl Sens {
    fn montant(self, debit: Decimal, credit: Decimal) -> Decimal {
        match self {
            Self::DebitMoinsCredit => debit - credit,
            Self::CreditMoinsDebit => credit - debit,
        }
    }
}

/// Le sens de l'impôt préalable (400, 405) et du dégrèvement ultérieur (410).
pub const SENS_PREALABLE: Sens = Sens::DebitMoinsCredit;
/// Le sens des corrections qui réduisent l'impôt préalable (415, 420) : **à
/// confirmer** (C-1-15 ; le motif et la part déductible sont la Story 83-4).
pub const SENS_CORRECTION_REDUCTRICE: Sens = Sens::CreditMoinsDebit;

/// Un chiffre d'impôt préalable : le sens dans lequel une ligne de TVA s'y
/// ajoute, et le signe dont il entre au total de l'impôt préalable (`inputTax` :
/// 400 + 405 + 410 − 415 − 420). `None` pour un autre chiffre. **Seule**
/// écriture de cette table (C-1a-6).
fn prealable(chiffre: u16) -> Option<(Sens, Decimal)> {
    match chiffre {
        CHIFFRE_PREALABLE_CHARGES
        | CHIFFRE_PREALABLE_INVESTISSEMENTS
        | CHIFFRE_DEGREVEMENT_ULTERIEUR => Some((SENS_PREALABLE, Decimal::ONE)),
        CHIFFRE_CORRECTION_PREALABLE | CHIFFRE_REDUCTION_DEDUCTION => {
            Some((SENS_CORRECTION_REDUCTRICE, Decimal::NEGATIVE_ONE))
        }
        _ => None,
    }
}

/// `true` pour le chiffre de l'impôt sur les acquisitions d'une version du
/// formulaire (lu dans la table datée, jamais écrit ici).
///
/// **Limite connue** : la contribution est routée par son seul numéro, toutes
/// versions confondues. Sain tant qu'aucune version ne réemploie le numéro de
/// l'impôt sur les acquisitions (382, 383) comme chiffre de vente ; à revoir si
/// une version future le fait.
fn est_chiffre_d_acquisition(chiffre: u16) -> bool {
    VERSIONS_DES_CHIFFRES
        .iter()
        .any(|v| v.acquisition == chiffre)
}

// ---------------------------------------------------------------------------
// Sérialisation des énumérations par leur représentation JSON
// ---------------------------------------------------------------------------

/// Une énumération qui a une représentation JSON (`as_str`).
trait CommeChaine {
    fn chaine(&self) -> &'static str;
}

impl CommeChaine for VatPeriodicity {
    fn chaine(&self) -> &'static str {
        self.as_str()
    }
}
impl CommeChaine for VatMethod {
    fn chaine(&self) -> &'static str {
        self.as_str()
    }
}
impl CommeChaine for VatConsideration {
    fn chaine(&self) -> &'static str {
        self.as_str()
    }
}
impl CommeChaine for VatCodeKind {
    fn chaine(&self) -> &'static str {
        self.as_str()
    }
}
impl CommeChaine for VatLineRole {
    fn chaine(&self) -> &'static str {
        self.as_str()
    }
}

fn en_chaine<T: CommeChaine, S: Serializer>(v: &T, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(v.chaine())
}

// ---------------------------------------------------------------------------
// Périodes (AC-1)
// ---------------------------------------------------------------------------

/// Une période de décompte, bornes calendaires **incluses**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PeriodeCalendaire {
    /// Numéro de la période dans l'année, à partir de 1.
    pub numero: u32,
    /// Premier jour.
    pub du: NaiveDate,
    /// Dernier jour.
    pub au: NaiveDate,
}

/// Le nombre de mois d'une période.
fn mois_par_periode(p: VatPeriodicity) -> u32 {
    match p {
        VatPeriodicity::Monthly => 1,
        VatPeriodicity::Quarterly => 3,
        VatPeriodicity::HalfYearly => 6,
        VatPeriodicity::Yearly => 12,
    }
}

/// Les périodes de l'année civile `year` pour une périodicité (12 mois, 4
/// trimestres, 2 semestres ou l'année), sans trou ni chevauchement.
pub fn periodes_de_l_annee(year: i32, periodicity: VatPeriodicity) -> Vec<PeriodeCalendaire> {
    (1..=12 / mois_par_periode(periodicity))
        .filter_map(|n| periode(year, periodicity, n))
        .collect()
}

/// La période `numero` (1-based) de l'année, ou `None` hors de `1..=n`.
pub fn periode(year: i32, periodicity: VatPeriodicity, numero: u32) -> Option<PeriodeCalendaire> {
    let mois = mois_par_periode(periodicity);
    if numero == 0 || numero > 12 / mois {
        return None;
    }
    let du = NaiveDate::from_ymd_opt(year, (numero - 1) * mois + 1, 1)?;
    let au = du.checked_add_months(Months::new(mois))?.pred_opt()?;
    Some(PeriodeCalendaire { numero, du, au })
}

/// Le premier et le dernier jour de la période couverts par la réunion des
/// inscriptions suisses, ou `None` si aucun jour n'est couvert (C-1-2). Un trou
/// intérieur n'y change rien : la fonction rend des bornes, non des plages.
pub fn bornes_assujetties(
    periode: &PeriodeCalendaire,
    inscriptions: &[Inscription],
) -> Option<(NaiveDate, NaiveDate)> {
    // Jour par jour (31 à 366 jours) : « un jour couvert » ne s'écrit qu'une
    // fois, dans `inscription_a_la_date`.
    let mut couverts = periode
        .du
        .iter_days()
        .take_while(|j| *j <= periode.au)
        .filter(|&j| inscription_a_la_date(inscriptions, j).is_some());
    let premier = couverts.next()?;
    Some((premier, couverts.last().unwrap_or(premier)))
}

/// `true` si une période qui finit le jour `fin` est **provisoire** à la date
/// `aujourd_hui` : son dernier jour n'est pas encore passé (C-1-11). Seule
/// écriture de la règle : le formulaire et la liste des périodes (83-1b)
/// l'appellent.
pub fn est_provisoire(fin: NaiveDate, aujourd_hui: NaiveDate) -> bool {
    fin >= aujourd_hui
}

// ---------------------------------------------------------------------------
// Motifs d'indisponibilité (AC-2)
// ---------------------------------------------------------------------------

/// Pourquoi le formulaire d'une période n'est pas servi : **liste fermée**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotifFormulaireIndisponible {
    /// L'année n'est pas réglée (jugé par 83-1b, avant d'avoir un réglage).
    YearNotSet,
    /// Aucun jour de la période n'est couvert par une inscription.
    NotRegistered,
    /// Story 86-5a1 (AC-2) — rendu pour le taux forfaitaire, que l'Epic 86 ne
    /// sert pas (ex-86-6, epic de suite) ; la méthode effective et la TDFN sont
    /// servies.
    MethodNotServed,
    /// Le mode de l'année n'est pas celui des contre-prestations convenues **et** la
    /// méthode n'est pas effective — rendue seulement pour une méthode non
    /// effective en reçu (Story 87-3a, AC-19 : le reçu en méthode effective est
    /// servi).
    ConsiderationNotServed,
}

impl MotifFormulaireIndisponible {
    /// Les quatre motifs, dans l'ordre de déclaration.
    pub const ALL: [MotifFormulaireIndisponible; 4] = [
        Self::YearNotSet,
        Self::NotRegistered,
        Self::MethodNotServed,
        Self::ConsiderationNotServed,
    ];

    /// Représentation JSON (`reason` du refus `409 VAT_FORM_UNAVAILABLE`). Les
    /// deux motifs du statut à une date reprennent la chaîne de
    /// [`MotifNonAssujetti::as_str`], sans troisième graphie (C-1-24).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::YearNotSet => MotifNonAssujetti::AnneeNonReglee.as_str(),
            Self::NotRegistered => MotifNonAssujetti::HorsInscription.as_str(),
            Self::MethodNotServed => "method_not_served",
            Self::ConsiderationNotServed => "consideration_not_served",
        }
    }
}

impl From<MotifNonAssujetti> for MotifFormulaireIndisponible {
    fn from(m: MotifNonAssujetti) -> Self {
        match m {
            MotifNonAssujetti::AnneeNonReglee => Self::YearNotSet,
            MotifNonAssujetti::HorsInscription => Self::NotRegistered,
        }
    }
}

impl fmt::Display for MotifFormulaireIndisponible {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for MotifFormulaireIndisponible {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|m| m.as_str() == s)
            .ok_or_else(|| format!("motif inconnu : {s}"))
    }
}

impl Serialize for MotifFormulaireIndisponible {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

/// Les trois contrôles de service d'une période, **dans cet ordre** (C-1a-1) :
/// méthode servie (effective ou TDFN ; le taux forfaitaire ne l'est pas, Story
/// 86-5a1), contre-prestations convenues ou méthode effective (87-3a : le reçu
/// est servi en méthode effective ; il ne l'est pas en TDFN), au moins un jour
/// inscrit.
/// `None` : le formulaire se calcule. `year_not_set` n'y est pas (il suppose
/// l'absence de réglage, jugée par l'appelant).
pub fn motif_d_indisponibilite(
    reglage: &ReglageAnnee,
    periode: &PeriodeCalendaire,
    inscriptions: &[Inscription],
) -> Option<MotifFormulaireIndisponible> {
    if reglage.method == VatMethod::FlatRate {
        return Some(MotifFormulaireIndisponible::MethodNotServed);
    }
    // Story 87-3a (AC-19, C-3a-11) — le reçu est servi en méthode effective ; la
    // branche vise la seule TDFN en reçu (art. 82 OTVA, non servie), que la
    // méthode ne refuse plus depuis 86-5a1.
    if reglage.consideration != VatConsideration::Agreed && reglage.method != VatMethod::Effective {
        return Some(MotifFormulaireIndisponible::ConsiderationNotServed);
    }
    bornes_assujetties(periode, inscriptions)
        .is_none()
        .then_some(MotifFormulaireIndisponible::NotRegistered)
}

// ---------------------------------------------------------------------------
// Entrée du calcul (AC-14)
// ---------------------------------------------------------------------------

/// La place d'une ligne dans la suite d'un geste régularisé ([`suivre_les_gestes`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SuiteDeGeste {
    /// Aucun geste régularisé, ou sa première écriture : la règle ordinaire.
    #[default]
    Aucune,
    /// Rien à annuler avant elle : au 200 si elle est au crédit, au 235 sinon.
    Declare,
    /// Elle retire la base que les écritures d'avant ont portée, de son chiffre même.
    Annule,
}

/// Une ligne d'écriture codée, telle que la lecture (83-1b) la rend. Montants en
/// CHF (devise principale) : le montant en devise n'est pas lu (AC-11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneCodeeLue {
    pub line_id: i64,
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    /// Affiché seulement : le calcul ne lit pas le journal (AC-12).
    pub journal: Journal,
    /// Affichée seulement.
    pub description: String,
    pub line_order: i32,
    pub account_id: i64,
    pub account_number: String,
    pub account_name: String,
    /// Le rôle du compte (classe le côté d'une ligne de TVA d'acquisition).
    pub account_role: Option<AccountRole>,
    /// Story 85-8a1 (AC-6, C-8a1-12) — le type du compte (signale un code
    /// d'achat sur la base d'un compte de produit).
    pub account_type: AccountType,
    pub vat_code_id: i64,
    pub vat_role: VatLineRole,
    pub vat_group: i16,
    pub debit: Decimal,
    pub credit: Decimal,
    /// Base déclarée (CHF, positive) d'une ligne de TVA sans base dans l'écriture.
    pub vat_base_amount: Option<Decimal>,
    /// L'écriture contre-passe une autre écriture (`journal_entries.reverses_entry_id`
    /// renseigné) : elle reprend à dessein le taux de l'écriture qu'elle annule,
    /// et n'est donc jamais avertie pour un taux d'une autre période (Story 83-4a,
    /// décision Q-4a-1, C-4a-14).
    pub est_contre_passation: bool,
    /// Ce que la ligne fait de la base des écritures d'avant de son geste régularisé.
    /// Posé par [`suivre_les_gestes`].
    pub suite_de_geste: SuiteDeGeste,
    /// Story 87-2a (AC-14, C-2a-8 ; revue de code P1, M-1) — la ligne appartient
    /// à un **groupe de transfert** (son groupe porte une ligne `tax_deferred` à
    /// base déclarée, que la lecture du formulaire ne rend pas) : comme une
    /// contre-passation, il reprend le taux de la facture et n'est jamais averti
    /// pour un taux d'une autre période. Posé par le dépôt.
    pub est_groupe_de_transfert: bool,
    /// Story 86-3b (AC-7) — l'activité d'une ligne d'exportation
    /// (`journal_entry_lines.vat_activity_id`), `None` = non ventilée. Lue par les
    /// parts des activités (`vat_activities::lire_parts`) ; **le formulaire ne la
    /// lit pas** (aucun chiffre ni le XML ne change).
    pub activity_id: Option<i64>,
}

/// Ce que le décompte lit d'un code : [`CodeLu`] (genre, juridiction, catégorie,
/// méthodes, part déductible, chiffre posé) et, en plus, l'identifiant, le code
/// court et le libellé (non lu par le calcul, porté pour le texte du 280 du XML,
/// C-1a-11). **Choix de la Story 83-1a** : `CodeLu` est enveloppé ici (champ
/// `lu`) ; le dépôt construit `lu` par `code_lu`. Story 83-4a (C-4a-5) : le
/// chiffre posé se lit de `lu.form_box` (une seule construction d'un code lu),
/// non plus d'un champ en double.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeDuFormulaire {
    pub id: i64,
    /// Le code court.
    pub code: String,
    /// Le libellé.
    pub label: String,
    /// Ce que les contrôles des lignes lisent du code, chiffre posé compris.
    pub lu: CodeLu,
    /// Story 86-5a1 (AC-8) — l'activité TDFN du code (`vat_codes.activity_id`,
    /// Story 86-1a), `None` pour un code sans activité. `CodeLu` ne la porte pas
    /// (C-3-1).
    pub activity_id: Option<i64>,
}

/// Story 86-5a1 (AC-8) — ce que le formulaire lit d'une activité TDFN : son
/// numéro (`activityID`) et son libellé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiviteLue {
    pub activity_number: String,
    pub label: String,
}

/// Story 86-5a1 (AC-8) — le taux net d'une activité pour une année, tel que le
/// formulaire le lit (`vat_net_rates`, Story 86-1a). Distinct de
/// [`TauxNetLu`](crate::accounting::vat_lines::TauxNetLu) de la saisie, qui ne
/// porte pas le taux (choix C-5a1-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TauxNetDuFormulaire {
    /// La méthode du taux (`net_tax_rate` ou `flat_rate`).
    pub method: VatMethod,
    /// Le taux, en pourcent.
    pub rate: Decimal,
    /// Taux propre de l'activité (C-0-8).
    pub own_rate: bool,
}

/// Le taux d'une catégorie **à une date** (`(catégorie, date d'écriture)` →
/// taux en pourcent, `None` si aucun taux de la catégorie n'était en vigueur),
/// rempli par la lecture tel qu'il était à la date, taux désactivé compris.
/// Distinct de [`TauxALaDate`](crate::accounting::vat_lines::TauxALaDate), sans
/// date.
pub type TauxParDate = HashMap<(String, NaiveDate), Option<Decimal>>;

/// Un taux suisse d'une catégorie et sa période de validité (bornes incluses ;
/// `au` = `None` pour le taux en vigueur), rempli par la lecture depuis les taux
/// `CH`. L'historique sert à reconnaître la diminution d'une vente d'une période
/// ancienne (décision Q-1-8, C-1a-14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TauxHistorique {
    pub categorie: String,
    pub du: NaiveDate,
    pub au: Option<NaiveDate>,
    /// Le taux, en pourcent.
    pub taux: Decimal,
}

/// L'entrée du calcul : tout ce qu'il lit, assemblé par l'appelant.
#[derive(Debug, Clone, PartialEq)]
pub struct EntreeFormulaire {
    /// Le réglage de l'année.
    pub reglage: ReglageAnnee,
    /// La période calendaire.
    pub periode: PeriodeCalendaire,
    /// Les inscriptions suisses.
    pub inscriptions: Vec<Inscription>,
    /// Les lignes codées de la période calendaire, dans l'ordre de la lecture.
    pub lignes: Vec<LigneCodeeLue>,
    /// Les codes des lignes, indexés par `vat_code_id`.
    pub codes: HashMap<i64, CodeDuFormulaire>,
    /// Les taux à la date des lignes.
    pub taux: TauxParDate,
    /// Tous les taux suisses, d'hier et d'aujourd'hui (Q-1-8).
    pub historique_des_taux: Vec<TauxHistorique>,
    /// La date du jour (jamais lue ici : donnée par l'appelant).
    pub aujourd_hui: NaiveDate,
    /// Story 86-5a1 (AC-8) — les activités TDFN de la société, actives ou non,
    /// indexées par identifiant.
    pub activites: HashMap<i64, ActiviteLue>,
    /// Story 86-5a1 (AC-8) — les taux nets, indexés par `(activity_id, année)`.
    pub taux_nets: HashMap<(i64, i32), TauxNetDuFormulaire>,
}

// ---------------------------------------------------------------------------
// Résultat (AC-9, AC-12, AC-14)
// ---------------------------------------------------------------------------

/// La partie d'une contribution : base ou impôt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PartContribution {
    Base,
    Tax,
}

/// Ce qu'une ligne apporte à un chiffre. `rate` est porté par les contributions
/// des chiffres de vente imposable et d'acquisition (par taux), et par elles
/// seules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Contribution {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub rate: Option<Decimal>,
    pub part: PartContribution,
    pub amount: Decimal,
    /// Story 86-5a1 (AC-9) — l'activité TDFN d'une contribution d'activité (au
    /// chiffre [`CHIFFRE_PAR_ACTIVITE`]) ; omise du JSON sinon.
    #[serde(rename = "activityId", skip_serializing_if = "Option::is_none")]
    pub activity_id: Option<i64>,
    /// Story 86-5a1 (AC-9, C-5a-5) — `true` pour une contribution d'impôt qui
    /// ne passe par aucun compte de TVA (le 415 de la TDFN) : son effet sur les
    /// comptes est nul ([`effet_sur_les_comptes`]). Omis du JSON quand faux.
    #[serde(rename = "outsideVatAccounts", skip_serializing_if = "est_faux")]
    pub hors_comptes_de_tva: bool,
}

pub(crate) fn est_faux(b: &bool) -> bool {
    !*b
}

/// Story 86-5a1 (AC-9, C-5a-5) — l'effet d'une contribution sur les **comptes**
/// de TVA due et d'impôt préalable : `(0, 0)` pour une contribution hors comptes
/// de TVA, sinon [`effet_sur_les_totaux`]. **Seule** écriture de la règle : la
/// concordance la lit. En méthode effective, aucune contribution n'est hors
/// comptes : les deux effets y sont égaux.
pub fn effet_sur_les_comptes(c: &Contribution) -> (Decimal, Decimal) {
    if c.hors_comptes_de_tva {
        (Decimal::ZERO, Decimal::ZERO)
    } else {
        effet_sur_les_totaux(c)
    }
}

/// L'effet d'une contribution sur les totaux : `(effet sur taxDue, effet sur
/// inputTax)` (AC-10). **Seule** écriture du « quel chiffre va dans quel total »
/// (C-1a-6) : le calcul s'en sert, la concordance (83-3a) aussi.
///
/// - impôt portant un taux (vente imposable, acquisition) → `taxDue` ;
/// - impôt sans taux de 400, 405, 410 → `inputTax` += ; de 415, 420 →
///   `inputTax` −= ;
/// - une base, ou un impôt sans taux d'un autre chiffre (jamais construit par le
///   calcul) → `(0, 0)`.
pub fn effet_sur_les_totaux(c: &Contribution) -> (Decimal, Decimal) {
    let zero = Decimal::ZERO;
    match (c.part, c.rate) {
        (PartContribution::Tax, Some(_)) => (c.amount, zero),
        (PartContribution::Tax, None) => match prealable(c.chiffre) {
            Some((_, signe)) => (zero, signe * c.amount),
            None => (zero, zero),
        },
        (PartContribution::Base, _) => (zero, zero),
    }
}

/// Les codes d'avertissement du formulaire : **liste fermée** (AC-9). Une story
/// aval y ajoute ses codes, sans en écrire une seconde.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CodeAvertissementFormulaire {
    /// Ligne d'un code d'une autre juridiction que `CH`, ignorée.
    ForeignLineIgnored,
    /// Base déclarée d'une ligne de TVA dont le groupe porte une ligne de base,
    /// non comptée (la ligne garde son impôt).
    DeclaredBaseIgnored,
    /// Chiffre non résolu (code absent de l'entrée, date avant le premier
    /// formulaire, catégorie hors de la table…) ; ou arrondi hors de portée.
    BoxUnresolved,
    /// Aucun taux de la catégorie à la date de la ligne.
    RateMissingAtDate,
    /// Ligne de TVA sur un code sans impôt (vente non imposable, hors champ).
    TaxOnUntaxedCode,
    /// Ligne de TVA datée d'un jour non inscrit.
    LineOutsideRegistration,
    /// Story 83-4a (AC-4) — impôt préalable déduit au-delà de la part déductible
    /// attendue d'un code partiellement déductible (part non déductible non scindée).
    NonDeductibleNotSplit,
    /// Story 83-4a (AC-5) — chiffre de correction de l'impôt préalable (410, 415,
    /// 420) négatif sur la période.
    CorrectionNegative,
    /// Story 83-4a (décision Q-4a-1, C-4a-14) — la TVA d'un groupe de vente
    /// correspond au taux d'une **autre période** que celle de sa date : une vente
    /// (base au crédit) datée d'après un changement de taux, à l'ancien taux ; ou
    /// une ligne datée d'avant un changement, au nouveau taux. La contre-passation
    /// n'est jamais avertie ; la diminution d'une vente ancienne à son taux non plus
    /// (Q-1-8).
    RateOfOtherPeriod,
    /// Story 85-8a1 (AC-6) — une ligne de base d'un compte de produit porte un
    /// code d'achat ou d'acquisition : le montant n'est pas pris en compte au
    /// chiffre 200, au débit comme au crédit (la base d'un achat n'est comptée
    /// nulle part, celle d'une acquisition à la base du chiffre d'acquisition de
    /// sa date, de signe débit − crédit). Non bloquant (C-8a1-6).
    PurchaseCodeOnRevenue,
    /// Story 86-5a1 (AC-10, C-5a-7) — une ligne que la méthode de l'année ne sait
    /// pas compter : en TDFN, une ligne de TVA, une vente imposable sans activité,
    /// une correction d'un autre chiffre que 415, un code d'activité non valide
    /// pour la méthode ; en méthode effective, un code d'activité. Bloquant.
    LineNotServedByMethod,
    /// Story 86-5a1 (AC-10) — aucun taux net de la méthode de l'année pour
    /// l'activité de la ligne : l'impôt de l'activité ne se calcule pas.
    /// Bloquant. Chaîne de 86-3 ([`CodeAvertissementTva::NetRateMissing`]).
    ///
    /// [`CodeAvertissementTva::NetRateMissing`]: crate::accounting::vat_lines::CodeAvertissementTva::NetRateMissing
    NetRateMissing,
    /// Story 86-5a1 (AC-10, C-5a-8) — le taux net de l'année de l'activité est
    /// d'une autre méthode que l'année (accompagné de [`Self::NetRateMissing`]).
    /// Non bloquant. Chaîne de 86-3.
    NetRateMethodMismatch,
}

/// Code `VAT_FORM_FOREIGN_LINE_IGNORED`.
pub const VAT_FORM_FOREIGN_LINE_IGNORED: &str = "VAT_FORM_FOREIGN_LINE_IGNORED";
/// Code `VAT_FORM_DECLARED_BASE_IGNORED`.
pub const VAT_FORM_DECLARED_BASE_IGNORED: &str = "VAT_FORM_DECLARED_BASE_IGNORED";
/// Code `VAT_FORM_BOX_UNRESOLVED`.
pub const VAT_FORM_BOX_UNRESOLVED: &str = "VAT_FORM_BOX_UNRESOLVED";
/// Code `VAT_RATE_MISSING_AT_DATE`.
pub const VAT_RATE_MISSING_AT_DATE: &str = "VAT_RATE_MISSING_AT_DATE";
/// Code `VAT_TAX_ON_UNTAXED_CODE`.
pub const VAT_TAX_ON_UNTAXED_CODE: &str = "VAT_TAX_ON_UNTAXED_CODE";
/// Code `VAT_FORM_LINE_OUTSIDE_REGISTRATION`.
pub const VAT_FORM_LINE_OUTSIDE_REGISTRATION: &str = "VAT_FORM_LINE_OUTSIDE_REGISTRATION";
/// Code `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` (Story 83-4a).
pub const VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT: &str = "VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT";
/// Code `VAT_FORM_CORRECTION_NEGATIVE` (Story 83-4a).
pub const VAT_FORM_CORRECTION_NEGATIVE: &str = "VAT_FORM_CORRECTION_NEGATIVE";
/// Code `VAT_FORM_RATE_OF_OTHER_PERIOD` (Story 83-4a, Q-4a-1).
pub const VAT_FORM_RATE_OF_OTHER_PERIOD: &str = "VAT_FORM_RATE_OF_OTHER_PERIOD";
/// Code `VAT_FORM_PURCHASE_CODE_ON_REVENUE` (Story 85-8a1).
pub const VAT_FORM_PURCHASE_CODE_ON_REVENUE: &str = "VAT_FORM_PURCHASE_CODE_ON_REVENUE";
/// Code `VAT_FORM_LINE_NOT_SERVED_BY_METHOD` (Story 86-5a1).
pub const VAT_FORM_LINE_NOT_SERVED_BY_METHOD: &str = "VAT_FORM_LINE_NOT_SERVED_BY_METHOD";

impl CodeAvertissementFormulaire {
    /// Les treize codes, dans l'ordre de déclaration.
    pub const ALL: [CodeAvertissementFormulaire; 13] = [
        Self::ForeignLineIgnored,
        Self::DeclaredBaseIgnored,
        Self::BoxUnresolved,
        Self::RateMissingAtDate,
        Self::TaxOnUntaxedCode,
        Self::LineOutsideRegistration,
        Self::NonDeductibleNotSplit,
        Self::CorrectionNegative,
        Self::RateOfOtherPeriod,
        Self::PurchaseCodeOnRevenue,
        Self::LineNotServedByMethod,
        Self::NetRateMissing,
        Self::NetRateMethodMismatch,
    ];

    /// La constante du code (représentation JSON).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ForeignLineIgnored => VAT_FORM_FOREIGN_LINE_IGNORED,
            Self::DeclaredBaseIgnored => VAT_FORM_DECLARED_BASE_IGNORED,
            Self::BoxUnresolved => VAT_FORM_BOX_UNRESOLVED,
            Self::RateMissingAtDate => VAT_RATE_MISSING_AT_DATE,
            Self::TaxOnUntaxedCode => VAT_TAX_ON_UNTAXED_CODE,
            Self::LineOutsideRegistration => VAT_FORM_LINE_OUTSIDE_REGISTRATION,
            Self::NonDeductibleNotSplit => VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT,
            Self::CorrectionNegative => VAT_FORM_CORRECTION_NEGATIVE,
            Self::RateOfOtherPeriod => VAT_FORM_RATE_OF_OTHER_PERIOD,
            Self::PurchaseCodeOnRevenue => VAT_FORM_PURCHASE_CODE_ON_REVENUE,
            Self::LineNotServedByMethod => VAT_FORM_LINE_NOT_SERVED_BY_METHOD,
            // Les chaînes de la saisie (Story 86-3), sans second littéral.
            Self::NetRateMissing => CodeAvertissementTva::NetRateMissing.as_str(),
            Self::NetRateMethodMismatch => CodeAvertissementTva::NetRateMethodMismatch.as_str(),
        }
    }

    /// `true` si le code laisse une ligne (ou le solde) non comptée : le XML est
    /// alors refusé. **Seul endroit** où le caractère bloquant s'écrit.
    /// Exceptions, non bloquantes bien qu'elles laissent une base non comptée :
    /// `DeclaredBaseIgnored` (la ligne garde son impôt) et, Story 85-8a1
    /// (C-8a1-6), `PurchaseCodeOnRevenue` — la base d'un achat sur un compte de
    /// produit n'est comptée à aucun chiffre, et le signal ne bloque pas.
    pub fn est_bloquant(&self) -> bool {
        match self {
            // Story 83-4a (AC-6) : les deux avertissements des corrections et de la
            // part non déductible n'empêchent rien (C-4-10) ; celui du taux d'une
            // autre période non plus (la ligne est comptée, Q-4a-1).
            Self::ForeignLineIgnored
            | Self::DeclaredBaseIgnored
            | Self::NonDeductibleNotSplit
            | Self::CorrectionNegative
            | Self::RateOfOtherPeriod
            | Self::PurchaseCodeOnRevenue
            // Story 86-5a1 (C-5a-8) : le désaccord de méthode n'empêche rien à lui
            // seul ; il vient avec `NetRateMissing`, bloquant.
            | Self::NetRateMethodMismatch => false,
            Self::BoxUnresolved
            | Self::RateMissingAtDate
            | Self::TaxOnUntaxedCode
            | Self::LineOutsideRegistration
            | Self::LineNotServedByMethod
            | Self::NetRateMissing => true,
        }
    }
}

impl fmt::Display for CodeAvertissementFormulaire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CodeAvertissementFormulaire {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|c| c.as_str() == s)
            .ok_or_else(|| format!("code d'avertissement inconnu : {s}"))
    }
}

impl Serialize for CodeAvertissementFormulaire {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

/// Un avertissement du formulaire. `box`, `expected` et `found` ne sont jamais
/// renseignés par la Story 83-1a (structure prête pour 83-3a et 83-4a).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AvertissementFormulaire {
    pub code: CodeAvertissementFormulaire,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<NaiveDate>,
    #[serde(rename = "box", skip_serializing_if = "Option::is_none")]
    pub chiffre: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<String>,
    /// Story 86-5a1 (AC-10, C-5a-9) — l'activité TDFN que nomment les deux
    /// avertissements de taux net ; omise sinon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_id: Option<i64>,
    /// Story 86-9 (C-9-19) — la raison d'une ligne non servie
    /// (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`) ; omise sinon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<RaisonLigneNonServie>,
    /// Story 86-9 — la variante de `sale_without_activity` ; omise sinon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<VarianteVenteNonServie>,
    /// Story 86-9 — l'origine de `sale_tax_line` et `input_tax_line` ; omise sinon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<OrigineLigneNonServie>,
    /// Story 86-9 — le geste permis sur l'écriture d'une ligne non servie
    /// ([`Self::qualifier`]) ; omis tant qu'il n'est pas posé.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remedy: Option<RemedeLigneNonServie>,
    /// Story 86-9 — l'écriture d'une ligne non servie ; omise sinon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_number: Option<i64>,
    /// Story 86-9 — le montant de la ligne non servie, sans signe ; omis sinon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Decimal>,
    /// Story 86-9 (revue Pt2p2, M3) — ce que l'omission d'une ligne de **vente** fait
    /// au chiffre d'affaires déclaré : positif, il manque ce montant ; négatif (une
    /// diminution, une contre-passation), il n'en est pas réduit. Le montant est
    /// celui de la ligne ; en méthode simple, base et TVA se déclarent ensemble, donc la
    /// somme des lignes d'une vente est son montant TVA comprise. Omis pour
    /// une ligne qui n'est pas une vente.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turnover_gap: Option<Decimal>,
    /// Story 86-9 (revue Pt2p2, M3) — ce qui empêche ou retient la correction de
    /// l'écriture ; omis s'il n'y a rien.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub obstacles: Vec<EmpechementLigneNonServie>,
    /// Story 86-9 — la ligne se confirme au dépôt au lieu de l'empêcher
    /// ([`RemedeLigneNonServie::exige_confirmation`]) ; omis si faux.
    #[serde(skip_serializing_if = "est_faux")]
    pub confirmation_required: bool,
    /// Lu de [`CodeAvertissementFormulaire::est_bloquant`] ; faux pour une ligne
    /// à confirmer (`confirmation_required`).
    pub blocking: bool,
}

impl AvertissementFormulaire {
    /// Un avertissement sans ligne ni détail ; `blocking` vient du code.
    pub fn nouveau(code: CodeAvertissementFormulaire) -> Self {
        AvertissementFormulaire {
            code,
            line_id: None,
            category: None,
            date: None,
            chiffre: None,
            expected: None,
            found: None,
            activity_id: None,
            reason: None,
            variant: None,
            origin: None,
            remedy: None,
            entry_id: None,
            entry_number: None,
            amount: None,
            turnover_gap: None,
            obstacles: Vec::new(),
            confirmation_required: false,
            blocking: code.est_bloquant(),
        }
    }

    /// Story 86-9 — pose le geste permis sur l'écriture d'une ligne non servie ;
    /// sans geste, l'avertissement ne bloque plus et se confirme au dépôt. Sans
    /// effet sur un autre code : un taux manquant ou un chiffre non résolu ne se
    /// confirme jamais.
    ///
    /// Une **correction** de l'impôt préalable n'a jamais de geste (revue Pt2p2, M1) :
    /// aucun chiffre du formulaire de l'année ne la reçoit à coup sûr, et celle que
    /// cause le passage à la méthode simple se déclare dans la période qui le
    /// précède (art. 79 al. 3 OTVA). Kesh ne prescrit donc aucun chiffre.
    fn qualifier(&mut self, jugement: &JugementLigneNonServie) {
        if self.code != CodeAvertissementFormulaire::LineNotServedByMethod {
            return;
        }
        let (remede, empechements) =
            if self.reason == Some(RaisonLigneNonServie::CorrectionNotCounted) {
                (RemedeLigneNonServie::None, Vec::new())
            } else {
                (jugement.remede, jugement.empechements.clone())
            };
        self.remedy = Some(remede);
        self.obstacles = empechements;
        self.confirmation_required = remede.exige_confirmation();
        self.blocking = !self.confirmation_required;
    }

    /// Un avertissement qui nomme une ligne.
    pub fn de_ligne(code: CodeAvertissementFormulaire, line_id: i64) -> Self {
        AvertissementFormulaire {
            line_id: Some(line_id),
            ..Self::nouveau(code)
        }
    }
}

/// Une ligne « sans contribution admise » : le rôle de la ligne et le genre de
/// son code. **Liste close** (AC-9).
pub const SANS_CONTRIBUTION_ADMISE: [(VatLineRole, VatCodeKind); 2] = [
    (VatLineRole::Base, VatCodeKind::Purchase),
    (VatLineRole::Base, VatCodeKind::Correction),
];

/// Story 86-5a1 (AC-5) — les lignes « sans contribution admise » en **méthode
/// simple** : la base d'un achat seule (la TDFN ne déduit aucun impôt préalable ;
/// la base d'une correction y porte le 415). **Liste close.**
pub const SANS_CONTRIBUTION_ADMISE_SIMPLE: [(VatLineRole, VatCodeKind); 1] =
    [(VatLineRole::Base, VatCodeKind::Purchase)];

/// La période du formulaire : mêmes noms que la liste des périodes (83-1b).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodeDuFormulaire {
    pub year: i32,
    pub number: u32,
    #[serde(serialize_with = "en_chaine")]
    pub periodicity: VatPeriodicity,
    pub calendar_from: NaiveDate,
    pub calendar_till: NaiveDate,
    /// Bornes assujetties (`null` si aucun jour inscrit).
    pub from: Option<NaiveDate>,
    pub till: Option<NaiveDate>,
    pub provisional: bool,
}

/// Un chiffre du formulaire et son montant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MontantDuChiffre {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub amount: Decimal,
}

/// Une ligne par (chiffre, taux, catégorie) : ventes imposables (3xx) ou
/// acquisitions (38x).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LigneParTaux {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub category: String,
    pub rate: Decimal,
    pub base: Decimal,
    pub tax: Decimal,
}

/// Story 86-5a1 (AC-6) — une ligne par activité TDFN, au chiffre
/// [`CHIFFRE_PAR_ACTIVITE`] : la base cumulée de ses contributions (TVA
/// comprise) et l'impôt `base × taux / 100`, exact. `rate`, `ownRate` et `tax`
/// sont `null` quand aucun taux de l'année n'est de la méthode (jamais omis).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LigneParActivite {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub activity_id: i64,
    pub activity_number: String,
    pub label: String,
    pub rate: Option<Decimal>,
    pub own_rate: Option<bool>,
    pub base: Decimal,
    pub tax: Option<Decimal>,
}

/// Les totaux : `taxDue` est le total du formulaire au chiffre 399, `inputTax`
/// celui du chiffre 479 (l'écran les imprime sous ces numéros), dans les deux
/// méthodes. En méthode simple (Story 86-5a1, AC-7), le 399 est l'impôt des
/// activités et des acquisitions, et le 479 le total du bloc « Crédit
/// d'impôt », qui ne porte que le 415 : `inputTax = −415`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TotauxDuFormulaire {
    pub tax_due: Decimal,
    pub input_tax: Decimal,
    /// Solde exact signé : `taxDue − inputTax`.
    pub payable: Decimal,
    /// Le solde arrondi (5 centimes en faveur de l'assujetti ou centime).
    pub payable_rounded: Decimal,
    pub acquisition_base: Decimal,
    pub acquisition_tax: Decimal,
}

/// Une ligne codée suisse de la période et ses contributions (AC-12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LigneDuFormulaire {
    pub line_id: i64,
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub journal: Journal,
    pub description: String,
    pub account_id: i64,
    pub account_number: String,
    pub account_name: String,
    pub vat_code_id: i64,
    /// Code court ; vide si le code est absent de l'entrée.
    pub vat_code: String,
    #[serde(serialize_with = "en_chaine")]
    pub vat_role: VatLineRole,
    pub vat_group: i16,
    pub debit: Decimal,
    pub credit: Decimal,
    pub declared_base: Option<Decimal>,
    pub contributions: Vec<Contribution>,
}

/// Le formulaire de décompte d'une période (AC-14).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormulaireTva {
    pub period: PeriodeDuFormulaire,
    #[serde(serialize_with = "en_chaine")]
    pub method: VatMethod,
    #[serde(serialize_with = "en_chaine")]
    pub consideration: VatConsideration,
    #[serde(rename = "roundPayableTo5ct")]
    pub round_payable_to_5ct: bool,
    /// Dans l'ordre de [`chiffres_de_la_methode`] (Story 86-5a1) :
    /// [`CHIFFRES_DU_FORMULAIRE`] en méthode effective,
    /// [`CHIFFRES_DU_FORMULAIRE_SIMPLE`] en méthode simple ; ni 399 ni 479 dans
    /// la liste (les totaux les portent), dans les deux méthodes. Les chiffres
    /// 500 et 510 y portent le solde **exact** (`totals.payable`), dans les deux
    /// méthodes ; le solde arrondi est `totals.payable_rounded` (en méthode
    /// simple, l'impôt d'une activité a souvent plus de deux décimales : les deux
    /// diffèrent presque toujours ; le XML recalcule 500/510 par la crate).
    pub figures: Vec<MontantDuChiffre>,
    /// Par chiffre, puis taux décroissant. Vide en méthode simple.
    pub supplies_per_rate: Vec<LigneParTaux>,
    /// Story 86-5a1 (AC-6, C-5a-16) — les lignes par activité : `None` en
    /// méthode effective (omis du JSON), `Some` en méthode simple (liste
    /// éventuellement vide), triées par numéro d'activité à l'octet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplies_per_activity: Option<Vec<LigneParActivite>>,
    /// Une ligne par (chiffre, taux), **non agrégée** (C-1-7).
    pub acquisitions: Vec<LigneParTaux>,
    pub totals: TotauxDuFormulaire,
    pub lines: Vec<LigneDuFormulaire>,
    pub warnings: Vec<AvertissementFormulaire>,
    /// Story 83-4a (AC-1) — les corrections de l'impôt préalable (410, 415, 420)
    /// et leur motif ; toujours sérialisée.
    pub corrections: Vec<CorrectionDuFormulaire>,
    /// Story 83-4a (AC-3) — la part non déductible par code et taux, **pour
    /// information** : aucun chiffre n'en dépend ; toujours sérialisée.
    pub non_deductible: Vec<PartNonDeductible>,
}

/// Story 83-4a (AC-1) — une correction de l'impôt préalable : une entrée par
/// (écriture, chiffre, code), dérivée des contributions des lignes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrectionDuFormulaire {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub vat_code_id: i64,
    pub vat_code: String,
    /// Le motif : le libellé de l'écriture (jamais vide, contrainte de la base).
    pub reason: String,
    /// La somme des contributions de ses lignes au chiffre, signée comme lui.
    pub amount: Decimal,
}

/// Story 83-4a (AC-3) — la part non déductible attendue d'un code partiellement
/// déductible, à un taux, et l'impôt préalable effectivement déduit. Montants
/// signés dans le sens d'un achat (négatifs pour un avoir ou une
/// contre-passation) ; attendus et taux à `null` sans taux à la date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartNonDeductible {
    pub vat_code_id: i64,
    pub vat_code: String,
    #[serde(serialize_with = "en_chaine")]
    pub kind: VatCodeKind,
    /// Le chiffre de l'impôt préalable : le `form_box` d'un code d'achat, le
    /// chiffre de déduction d'une acquisition.
    #[serde(rename = "box")]
    pub chiffre: Option<u16>,
    pub category: Option<String>,
    pub rate: Option<Decimal>,
    /// La part déductible du code **aujourd'hui** (C-4-13).
    pub deductible_pct: Decimal,
    pub base: Decimal,
    pub expected_tax: Option<Decimal>,
    pub expected_deductible: Option<Decimal>,
    pub expected_non_deductible: Option<Decimal>,
    pub deducted_tax: Decimal,
}

impl FormulaireTva {
    /// Le montant d'un chiffre de `figures`, ou `None` s'il n'y figure pas.
    pub fn chiffre(&self, chiffre: u16) -> Option<Decimal> {
        self.figures
            .iter()
            .find(|f| f.chiffre == chiffre)
            .map(|f| f.amount)
    }

    /// `true` si un avertissement bloquant est porté (le XML est refusé).
    pub fn a_un_avertissement_bloquant(&self) -> bool {
        self.warnings.iter().any(|w| w.blocking)
    }

    /// Story 86-9 — les écritures des lignes non servies, triées, sans doublon.
    pub fn ecritures_non_servies(&self) -> Vec<i64> {
        self.warnings
            .iter()
            .filter(|w| w.code == CodeAvertissementFormulaire::LineNotServedByMethod)
            .filter_map(|w| w.entry_id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// Story 86-9 — pose sur chaque ligne non servie le geste permis sur son
    /// écriture. Une écriture absente de `remedes` garde son avertissement
    /// bloquant, sans geste nommé.
    pub fn qualifier_les_lignes_non_servies(
        &mut self,
        jugements: &HashMap<i64, JugementLigneNonServie>,
    ) {
        for w in &mut self.warnings {
            if let Some(j) = w.entry_id.and_then(|id| jugements.get(&id)) {
                w.qualifier(j);
            }
        }
    }

    /// Story 86-9 (revue Pt2p2, L1) — les lignes que Kesh ne compte pas et qui se
    /// **confirment** (dépôt, fichier XML de la période).
    pub fn lignes_a_confirmer(&self) -> Vec<&AvertissementFormulaire> {
        self.warnings
            .iter()
            .filter(|w| w.confirmation_required)
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Arrondi (AC-10)
// ---------------------------------------------------------------------------

/// Convertit un montant `Decimal` (CHF) en montant exact de `kesh-vat` (unités de
/// 10⁻¹² franc) : `mantisse × 10^(12 − échelle)`. `Err(Overflow)` si l'échelle
/// dépasse 12 ou si le produit sort d'un `i128`. **Seule** écriture de cette
/// conversion (C-1a-13) : l'arrondi du solde s'en sert, le XML (83-5b) aussi.
pub fn decimal_en_exact(montant: Decimal) -> Result<ExactAmount, Overflow> {
    let echelle = montant.scale();
    if echelle > 12 {
        return Err(Overflow);
    }
    let facteur = 10_i128.checked_pow(12 - echelle).ok_or(Overflow)?;
    montant
        .mantissa()
        .checked_mul(facteur)
        .map(ExactAmount::from_units)
        .ok_or(Overflow)
}

/// Le montant en centimes de `kesh-vat` en `Decimal` d'échelle 2 (C-1a-13).
pub fn centimes_en_decimal(montant: Amount) -> Decimal {
    Decimal::new(montant.cents(), 2)
}

/// Arrondit le solde exact par `kesh_vat::tax::round` : aux 5 centimes en
/// faveur de l'assujetti si `cinq_centimes`, sinon au centime. `Err(Overflow)`
/// si l'échelle dépasse 12 ou si la valeur sort de la portée de l'arithmétique
/// entière (jamais de panique).
pub fn arrondir_solde(solde: Decimal, cinq_centimes: bool) -> Result<Decimal, Overflow> {
    let mode = if cinq_centimes {
        Rounding::FiveCentsInFavour
    } else {
        Rounding::Cent
    };
    round(decimal_en_exact(solde)?, mode).map(centimes_en_decimal)
}

// ---------------------------------------------------------------------------
// Le calcul (AC-3 à AC-14)
// ---------------------------------------------------------------------------

/// Le formulaire de la période, en méthode effective ou en méthode simple
/// (TDFN ; Story 86-5a1), selon [`variante_simple`] de la méthode du réglage.
///
/// **Précondition** : `motif_d_indisponibilite(&e.reglage, &e.periode,
/// &e.inscriptions) == None` — l'appelant a refusé avant. Si elle est violée,
/// le calcul ne panique pas : il applique les règles de la méthode du réglage —
/// celles de la méthode effective, ou celles de la méthode simple pour la TDFN
/// comme pour le taux forfaitaire (non servi, mais calculé sans panique) ; les
/// contre-prestations reçues sont comptées comme les convenues.
///
/// **Limite connue (débordement)** : les sommes de `Decimal` (`+=`) paniqueraient
/// au-delà de ±7,9·10^28, hors de portée de colonnes `DECIMAL(19,4)` ; seul
/// l'arrondi du solde est protégé (`Overflow`, avertissement bloquant). Une
/// somme intermédiaire n'est donc pas gardée : « sans panique » vaut dans la
/// portée des colonnes de la base.
pub fn calculer_formulaire(e: &EntreeFormulaire) -> FormulaireTva {
    calculer_formulaire_avec(e, kesh_vat::droit::DIMINUTIONS_SIMPLE_AU_235)
}

/// [`calculer_formulaire`], le drapeau des diminutions d'activité au 235
/// (`kesh_vat::droit::DIMINUTIONS_SIMPLE_AU_235`, à confirmer) passé en
/// paramètre : la constante n'est lue qu'à l'appel, et les propriétés
/// s'exercent pour ses deux valeurs (Story 86-5a1, AC-7).
pub fn calculer_formulaire_avec(e: &EntreeFormulaire, diminutions_au_235: bool) -> FormulaireTva {
    use CodeAvertissementFormulaire as C;
    let simple = variante_simple(e.reglage.method).is_some();
    // Appartenance d'un groupe à l'ensemble des groupes qui portent une ligne de
    // base : un test, non une jointure (AC-4).
    let groupes_avec_base: HashSet<(i64, i16)> = e
        .lignes
        .iter()
        .filter(|l| l.vat_role == VatLineRole::Base)
        .map(|l| (l.entry_id, l.vat_group))
        .collect();

    // Story 86-5a1 (AC-12) : aucune ligne de TVA en méthode simple, donc ni
    // vente ancienne ni taux d'une autre période.
    let TauxDesGroupes {
        anciens: ventes_anciennes,
        avertissements: taux_d_une_autre_periode,
    } = if simple {
        TauxDesGroupes::default()
    } else {
        ventes_anciennes_des_groupes(e)
    };

    let mut lines = Vec::new();
    let mut warnings = Vec::new();
    let mut fixes: BTreeMap<u16, Decimal> = BTreeMap::new();
    let mut ventes = TableParTaux::new();
    let mut acquisitions = TableParTaux::new();
    let mut par_activite = TableParActivite::new();
    let (mut tax_due, mut input_tax) = (Decimal::ZERO, Decimal::ZERO);

    for l in &e.lignes {
        // Rôles différés jamais comptés ; la lecture porte sur la période calendaire.
        if l.vat_role.is_deferred() || l.entry_date < e.periode.du || l.entry_date > e.periode.au {
            continue;
        }
        let Some(code) = e.codes.get(&l.vat_code_id) else {
            // Invariant de lecture rompu : juridiction inconnue, ni comptée ni ignorée.
            warnings.push(AvertissementFormulaire::de_ligne(
                C::BoxUnresolved,
                l.line_id,
            ));
            lines.push(ligne_du_formulaire(l, String::new(), Vec::new()));
            continue;
        };
        if !code.lu.jurisdiction.est_suisse() {
            warnings.push(AvertissementFormulaire::de_ligne(
                C::ForeignLineIgnored,
                l.line_id,
            ));
            continue;
        }
        if inscription_a_la_date(&e.inscriptions, l.entry_date).is_none() {
            if l.vat_role == VatLineRole::Tax {
                warnings.push(AvertissementFormulaire::de_ligne(
                    C::LineOutsideRegistration,
                    l.line_id,
                ));
            }
            lines.push(ligne_du_formulaire(l, code.code.clone(), Vec::new()));
            continue;
        }
        // Story 85-8a1 (AC-6) — un code d'achat ou d'acquisition sur la base d'un
        // compte de produit : signalé par ligne, sans changer la contribution
        // (C-8a1-10), après le contrôle d'inscription et avant les contributions.
        if l.vat_role == VatLineRole::Base
            && l.account_type == AccountType::Revenue
            && est_code_d_achat(&code.lu)
        {
            warnings.push(AvertissementFormulaire::de_ligne(
                C::PurchaseCodeOnRevenue,
                l.line_id,
            ));
        }
        let cle = (l.entry_id, l.vat_group);
        let groupe = Groupe {
            a_une_base: groupes_avec_base.contains(&cle),
            vente_ancienne: ventes_anciennes.get(&cle).copied(),
        };
        // Story 86-5a1 (AC-4) : une branche par méthode pour les contributions.
        let comptee = match variante_simple(e.reglage.method) {
            Some(_) => contributions_de_ligne_simple(l, code, e, diminutions_au_235),
            // En méthode effective, un code d'activité ne se compte pas.
            None if code.activity_id.is_some() => Err(ligne_non_servie(
                l,
                e.reglage.method,
                DetailNonServi::raison(RaisonLigneNonServie::ActivityCodeInEffective),
            )),
            None => contributions_de_ligne(l, code, &e.taux, groupe),
        };
        let mut taux_net = None;
        let contributions = match comptee {
            Ok(comptee) => {
                if comptee.base_declaree_ignoree {
                    warnings.push(AvertissementFormulaire::de_ligne(
                        C::DeclaredBaseIgnored,
                        l.line_id,
                    ));
                }
                warnings.extend(comptee.avertissements);
                taux_net = comptee.taux_net;
                comptee.contributions
            }
            Err(w) => {
                warnings.push(*w);
                Vec::new()
            }
        };
        for c in &contributions {
            // Story 86-5a1 (AC-6) : une contribution d'activité va aux
            // activités, jamais à `ventes` ni à `fixes`, qu'elle ait un taux ou
            // non ; sa base n'a d'effet sur aucun total.
            if let Some(activity_id) = c.activity_id {
                let activite = e.activites.get(&activity_id);
                let cle = (
                    activite
                        .map(|a| a.activity_number.clone())
                        .unwrap_or_default(),
                    activity_id,
                    c.rate,
                );
                let somme = par_activite.entry(cle).or_insert_with(|| SommeDActivite {
                    label: activite.map(|a| a.label.clone()).unwrap_or_default(),
                    own_rate: c.rate.and(taux_net.map(|t| t.own_rate)),
                    base: Decimal::ZERO,
                });
                somme.base += c.amount;
                continue;
            }
            match c.rate {
                Some(rate) => {
                    let table = if est_chiffre_d_acquisition(c.chiffre) {
                        &mut acquisitions
                    } else {
                        &mut ventes
                    };
                    let categorie = code.lu.rate_category.clone().unwrap_or_default();
                    let somme = table
                        .entry((c.chiffre, Reverse(rate), categorie))
                        .or_default();
                    match c.part {
                        PartContribution::Base => somme.0 += c.amount,
                        PartContribution::Tax => somme.1 += c.amount,
                    }
                }
                None => *fixes.entry(c.chiffre).or_default() += c.amount,
            }
            let (du, prealable) = effet_sur_les_totaux(c);
            tax_due += du;
            input_tax += prealable;
        }
        lines.push(ligne_du_formulaire(l, code.code.clone(), contributions));
    }

    let supplies_per_rate = lignes_par_taux(ventes);
    let mut acquisitions = lignes_par_taux(acquisitions);
    let (supplies_per_activity, totals) = if simple {
        // Story 86-5a1 (AC-4, AC-6, AC-7) : l'impôt par agrégat, jamais par ligne.
        for a in &mut acquisitions {
            a.tax = a.base * a.rate / Decimal::ONE_HUNDRED;
        }
        let activites = lignes_par_activite(par_activite);
        let correction = fixes
            .get(&CHIFFRE_CORRECTION_PREALABLE)
            .copied()
            .unwrap_or_default();
        let totals = totaux_simples(
            &activites,
            &acquisitions,
            correction,
            e.reglage.round_payable_to_5ct,
            &mut warnings,
        );
        (Some(activites), totals)
    } else {
        let totals = totaux_du_formulaire(
            tax_due,
            input_tax,
            &acquisitions,
            e.reglage.round_payable_to_5ct,
            &mut warnings,
        );
        (None, totals)
    };
    let payable = totals.payable;
    reporter_le_235_negatif(&mut fixes, sommes_235_par_periode(e, &lines));
    let fixe = |b: u16| fixes.get(&b).copied().unwrap_or_default();
    let deductions: Decimal = CHIFFRES_DES_DEDUCTIONS.iter().map(|&b| fixe(b)).sum();
    let figures = chiffres_de_la_methode(e.reglage.method)
        .iter()
        .map(|&chiffre| MontantDuChiffre {
            chiffre,
            amount: match chiffre {
                CHIFFRE_DEDUCTIONS => deductions,
                CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE => {
                    fixe(CHIFFRE_CONTRE_PRESTATIONS) - deductions
                }
                CHIFFRE_IMPOT_DU => payable.max(Decimal::ZERO),
                CHIFFRE_AVOIR => (-payable).max(Decimal::ZERO),
                b => fixe(b),
            },
        })
        .collect();
    // Story 83-4a (AC-5) : un chiffre de correction négatif est averti, rendu tel quel.
    for b in CHIFFRES_DE_CORRECTION {
        if fixe(b) < Decimal::ZERO {
            let premiere = lines
                .iter()
                .find(|l| {
                    l.contributions
                        .iter()
                        .any(|c| c.chiffre == b && c.rate.is_none() && c.amount < Decimal::ZERO)
                })
                .map(|l| l.line_id);
            warnings.push(AvertissementFormulaire {
                chiffre: Some(b),
                line_id: premiere,
                ..AvertissementFormulaire::nouveau(C::CorrectionNegative)
            });
        }
    }
    let corrections = corrections_des_lignes(&lines);
    // Story 86-5a1 (AC-12) : aucun impôt préalable en méthode simple.
    let (non_deductible, avertissements) = if simple {
        (Vec::new(), Vec::new())
    } else {
        parts_non_deductibles(e)
    };
    warnings.extend(avertissements);
    // Story 83-4a (Q-4a-1, C-4a-14) : taux d'une autre période, non bloquant.
    warnings.extend(taux_d_une_autre_periode);

    let bornes = bornes_assujetties(&e.periode, &e.inscriptions);
    let fin = bornes.map_or(e.periode.au, |(_, au)| au);
    FormulaireTva {
        period: PeriodeDuFormulaire {
            year: e.reglage.year,
            number: e.periode.numero,
            periodicity: e.reglage.periodicity,
            calendar_from: e.periode.du,
            calendar_till: e.periode.au,
            from: bornes.map(|(du, _)| du),
            till: bornes.map(|(_, au)| au),
            provisional: est_provisoire(fin, e.aujourd_hui),
        },
        method: e.reglage.method,
        consideration: e.reglage.consideration,
        round_payable_to_5ct: e.reglage.round_payable_to_5ct,
        figures,
        supplies_per_rate,
        supplies_per_activity,
        acquisitions,
        totals,
        lines,
        warnings,
        corrections,
        non_deductible,
    }
}

/// Les totaux d'un formulaire depuis l'impôt dû et l'impôt préalable : le solde
/// exact, son arrondi (hors de portée : le solde exact et `BOX_UNRESOLVED`,
/// C-1a-7) et les sommes des acquisitions. Commun aux deux méthodes.
fn totaux_du_formulaire(
    tax_due: Decimal,
    input_tax: Decimal,
    acquisitions: &[LigneParTaux],
    cinq_centimes: bool,
    warnings: &mut Vec<AvertissementFormulaire>,
) -> TotauxDuFormulaire {
    let payable = tax_due - input_tax;
    let payable_rounded = match arrondir_solde(payable, cinq_centimes) {
        Ok(r) => r,
        Err(Overflow) => {
            // Hors de portée : le solde exact, et le XML refusé (C-1a-7).
            warnings.push(AvertissementFormulaire::nouveau(
                CodeAvertissementFormulaire::BoxUnresolved,
            ));
            payable
        }
    };
    TotauxDuFormulaire {
        tax_due,
        input_tax,
        payable,
        payable_rounded,
        acquisition_base: acquisitions.iter().map(|a| a.base).sum(),
        acquisition_tax: acquisitions.iter().map(|a| a.tax).sum(),
    }
}

/// Story 86-5a1 (AC-7) — les totaux en **méthode simple**, seule source de ces
/// sommes (le cumul de la boucle n'y est pas lu) : `taxDue` (chiffre 399) = Σ
/// impôt des activités qui ont un taux + Σ impôt des acquisitions ; `inputTax`
/// (chiffre 479, total du bloc « Crédit d'impôt ») = −415 ; `payable = taxDue −
/// inputTax` = 399 + 415 (une correction 415 augmente le montant à payer).
fn totaux_simples(
    activites: &[LigneParActivite],
    acquisitions: &[LigneParTaux],
    correction_415: Decimal,
    cinq_centimes: bool,
    warnings: &mut Vec<AvertissementFormulaire>,
) -> TotauxDuFormulaire {
    let impot_des_activites: Decimal = activites.iter().filter_map(|a| a.tax).sum();
    let impot_des_acquisitions: Decimal = acquisitions.iter().map(|a| a.tax).sum();
    totaux_du_formulaire(
        impot_des_activites + impot_des_acquisitions,
        -correction_415,
        acquisitions,
        cinq_centimes,
        warnings,
    )
}

/// Story 86-5a1 (AC-6) — la somme des contributions d'une activité à un taux.
#[derive(Debug, Clone)]
struct SommeDActivite {
    label: String,
    own_rate: Option<bool>,
    base: Decimal,
}

/// Les sommes par (numéro d'activité, identifiant, taux) : le numéro en tête,
/// trié à l'octet (`String` se compare par octets). Une activité dont les lignes
/// datent de deux années de taux différents donne une ligne par taux (C-5a1-2) —
/// une période à cheval qu'aucun appelant ne produit aujourd'hui (angle mort
/// assumé ; le calcul pur l'admet).
type TableParActivite = BTreeMap<(String, i64, Option<Decimal>), SommeDActivite>;

fn lignes_par_activite(t: TableParActivite) -> Vec<LigneParActivite> {
    t.into_iter()
        .map(
            |((activity_number, activity_id, rate), s)| LigneParActivite {
                chiffre: CHIFFRE_PAR_ACTIVITE,
                activity_id,
                activity_number,
                label: s.label,
                rate,
                own_rate: s.own_rate,
                base: s.base,
                tax: rate.map(|r| s.base * r / Decimal::ONE_HUNDRED),
            },
        )
        .collect()
}

/// Story 83-4a (AC-1) — les corrections de l'impôt préalable, **dérivées des
/// contributions** (aucune seconde lecture ni second calcul) : une entrée par
/// (écriture, chiffre, code) pour les chiffres de [`CHIFFRES_DE_CORRECTION`],
/// montant = somme des contributions, motif = libellé de l'écriture ; ordre
/// chiffre, date, numéro, écriture, code. Pour chacun des trois chiffres, la
/// somme des montants égale le chiffre.
pub fn corrections_des_lignes(lines: &[LigneDuFormulaire]) -> Vec<CorrectionDuFormulaire> {
    type Cle = (u16, NaiveDate, i64, i64, String, i64);
    let mut table: BTreeMap<Cle, (String, Decimal)> = BTreeMap::new();
    for l in lines {
        for c in l.contributions.iter().filter(|c| {
            c.rate.is_none()
                && c.part == PartContribution::Tax
                && CHIFFRES_DE_CORRECTION.contains(&c.chiffre)
        }) {
            let cle = (
                c.chiffre,
                l.entry_date,
                l.entry_number,
                l.entry_id,
                l.vat_code.clone(),
                l.vat_code_id,
            );
            table
                .entry(cle)
                .or_insert_with(|| (l.description.clone(), Decimal::ZERO))
                .1 += c.amount;
        }
    }
    table
        .into_iter()
        .map(
            |(
                (chiffre, entry_date, entry_number, entry_id, vat_code, vat_code_id),
                (reason, amount),
            )| {
                CorrectionDuFormulaire {
                    chiffre,
                    entry_id,
                    entry_number,
                    entry_date,
                    vat_code_id,
                    vat_code,
                    reason,
                    amount,
                }
            },
        )
        .collect()
}

/// Story 83-4a (AC-2 à AC-4) — la part non déductible par (code, taux) et
/// l'avertissement de non-scission, **pour information** : jamais un chiffre.
///
/// Lignes retenues : suisses, de rôle `base` ou `tax`, datées de la période et
/// d'un jour inscrit ([`inscription_a_la_date`], le même prédicat), d'un code
/// `purchase` ou `acquisition` de part déductible inférieure à 100. Par groupe
/// (écriture, groupe, code) : les unités de [`unites_de_comparaison`] (la règle de
/// la saisie, aucune seconde écriture) **du côté de l'impôt préalable** seules ;
/// un groupe sans unité de ce côté forme une unité de déduit nul (base des lignes
/// de base, ou bases déclarées de la TVA due). Chaque unité est signée dans le
/// sens d'un achat : le signe de `Σ (débit − crédit)` des bases, à défaut celui de
/// ses lignes `tax`, à défaut celui de `Σ (crédit − débit)` de la TVA due.
fn parts_non_deductibles(
    e: &EntreeFormulaire,
) -> (Vec<PartNonDeductible>, Vec<AvertissementFormulaire>) {
    use crate::accounting::vat_lines::{LigneDeComparaison, scinder_tva, unites_de_comparaison};
    let cent = Decimal::ONE_HUNDRED;
    let mut groupes: BTreeMap<(i64, i16, i64), Vec<&LigneCodeeLue>> = BTreeMap::new();
    for l in &e.lignes {
        if l.vat_role.is_deferred() || l.entry_date < e.periode.du || l.entry_date > e.periode.au {
            continue;
        }
        let Some(code) = e.codes.get(&l.vat_code_id) else {
            continue;
        };
        if !code.lu.jurisdiction.est_suisse()
            || !matches!(
                code.lu.kind,
                VatCodeKind::Purchase | VatCodeKind::Acquisition
            )
            || code.lu.deductible_pct >= cent
            || inscription_a_la_date(&e.inscriptions, l.entry_date).is_none()
        {
            continue;
        }
        groupes
            .entry((l.entry_id, l.vat_group, l.vat_code_id))
            .or_default()
            .push(l);
    }

    /// Une unité retenue : base, déduit, signe, tolérance, première ligne `tax`.
    struct Unite {
        base: Decimal,
        deduit: Decimal,
        signe: Decimal,
        tolerance: Decimal,
        premiere: Option<i64>,
    }
    let signe_de = |x: Decimal| {
        if x < Decimal::ZERO {
            Decimal::NEGATIVE_ONE
        } else {
            Decimal::ONE
        }
    };
    type Cle = (String, i64, (u8, Reverse<Decimal>));
    let mut table: BTreeMap<Cle, PartNonDeductible> = BTreeMap::new();
    let mut avertissements = Vec::new();
    for ((_, _, code_id), lignes) in groupes {
        let code = &e.codes[&code_id];
        let vue: Vec<LigneDeComparaison> = lignes
            .iter()
            .map(|l| LigneDeComparaison {
                debit: l.debit,
                credit: l.credit,
                role_du_compte: l.account_role,
                est_impot: l.vat_role == VatLineRole::Tax,
                base_declaree: l.vat_base_amount,
            })
            .collect();
        let net = |pred: &dyn Fn(&LigneCodeeLue) -> bool| -> Decimal {
            lignes
                .iter()
                .filter(|l| pred(l))
                .map(|l| l.debit - l.credit)
                .sum()
        };
        let est_due = |l: &LigneCodeeLue| {
            l.vat_role == VatLineRole::Tax && !est_cote_impot_prealable(l.account_role)
        };
        let s_base = net(&|l| l.vat_role == VatLineRole::Base);
        let a_des_bases = lignes.iter().any(|l| l.vat_role == VatLineRole::Base);
        let mut unites: Vec<Unite> = unites_de_comparaison(&vue)
            .into_iter()
            .filter(|u| u.cote_impot_prealable)
            .map(|u| {
                let deduit: Decimal = u
                    .impots
                    .iter()
                    .map(|&i| lignes[i].debit - lignes[i].credit)
                    .sum();
                let signe = if !s_base.is_zero() {
                    signe_de(s_base)
                } else {
                    signe_de(deduit)
                };
                Unite {
                    base: u.base,
                    deduit,
                    signe,
                    tolerance: u.tolerance,
                    premiere: Some(lignes[u.impots[0]].line_id),
                }
            })
            .collect();
        if unites.is_empty() {
            // Unité de déduit nul (aucune ligne `tax` du côté de l'impôt préalable).
            let base = if a_des_bases {
                s_base.abs()
            } else {
                lignes
                    .iter()
                    .filter(|l| est_due(l))
                    .filter_map(|l| l.vat_base_amount)
                    .sum()
            };
            let signe = if !s_base.is_zero() {
                signe_de(s_base)
            } else {
                signe_de(-net(&est_due))
            };
            unites.push(Unite {
                base,
                deduit: Decimal::ZERO,
                signe,
                tolerance: Decimal::ZERO,
                premiere: None,
            });
        }
        let categorie = code.lu.rate_category.clone();
        for u in unites {
            let date = lignes[0].entry_date;
            let taux = categorie
                .as_ref()
                .and_then(|c| e.taux.get(&(c.clone(), date)).copied().flatten());
            let attendus = taux.map(|t| {
                let attendu = tva_attendue(u.base, t, None);
                let (deductible, non_deductible) = scinder_tva(attendu, code.lu.deductible_pct);
                (attendu, deductible, non_deductible)
            });
            if let (Some((_, deductible, _)), Some(premiere)) = (attendus, u.premiere)
                && u.deduit.abs() > deductible.abs() + u.tolerance
            {
                avertissements.push(AvertissementFormulaire {
                    expected: Some(crate::types::format_two_decimals(deductible * u.signe)),
                    found: Some(crate::types::format_two_decimals(u.deduit)),
                    ..AvertissementFormulaire::de_ligne(
                        CodeAvertissementFormulaire::NonDeductibleNotSplit,
                        premiere,
                    )
                });
            }
            let ordre = match taux {
                Some(t) => (0, Reverse(t)),
                None => (1, Reverse(Decimal::ZERO)),
            };
            let entree = table
                .entry((code.code.clone(), code.id, ordre))
                .or_insert_with(|| PartNonDeductible {
                    vat_code_id: code.id,
                    vat_code: code.code.clone(),
                    kind: code.lu.kind,
                    chiffre: match code.lu.kind {
                        VatCodeKind::Acquisition => {
                            chiffre_de_deduction(code.lu.kind, code.lu.form_box)
                        }
                        _ => code.lu.form_box,
                    },
                    category: categorie.clone(),
                    rate: taux,
                    deductible_pct: code.lu.deductible_pct,
                    base: Decimal::ZERO,
                    expected_tax: taux.map(|_| Decimal::ZERO),
                    expected_deductible: taux.map(|_| Decimal::ZERO),
                    expected_non_deductible: taux.map(|_| Decimal::ZERO),
                    deducted_tax: Decimal::ZERO,
                });
            entree.base += u.base * u.signe;
            entree.deducted_tax += u.deduit;
            if let Some((attendu, deductible, non_deductible)) = attendus {
                let ajoute = |champ: &mut Option<Decimal>, v: Decimal| {
                    if let Some(x) = champ {
                        *x += v * u.signe;
                    }
                };
                ajoute(&mut entree.expected_tax, attendu);
                ajoute(&mut entree.expected_deductible, deductible);
                ajoute(&mut entree.expected_non_deductible, non_deductible);
            }
        }
    }
    (table.into_values().collect(), avertissements)
}

/// Bases et impôts par (chiffre, taux décroissant, catégorie).
type TableParTaux = BTreeMap<(u16, Reverse<Decimal>, String), (Decimal, Decimal)>;

fn lignes_par_taux(t: TableParTaux) -> Vec<LigneParTaux> {
    t.into_iter()
        .map(
            |((chiffre, Reverse(rate), category), (base, tax))| LigneParTaux {
                chiffre,
                category,
                rate,
                base,
                tax,
            },
        )
        .collect()
}

fn ligne_du_formulaire(
    l: &LigneCodeeLue,
    vat_code: String,
    contributions: Vec<Contribution>,
) -> LigneDuFormulaire {
    LigneDuFormulaire {
        line_id: l.line_id,
        entry_id: l.entry_id,
        entry_number: l.entry_number,
        entry_date: l.entry_date,
        journal: l.journal,
        description: l.description.clone(),
        account_id: l.account_id,
        account_number: l.account_number.clone(),
        account_name: l.account_name.clone(),
        vat_code_id: l.vat_code_id,
        vat_code,
        vat_role: l.vat_role,
        vat_group: l.vat_group,
        debit: l.debit,
        credit: l.credit,
        declared_base: l.vat_base_amount,
        contributions,
    }
}

/// Une ligne comptée : ses contributions, et si sa base déclarée a été écartée
/// parce que son groupe porte une ligne de base (avertissement non bloquant).
struct Comptee {
    contributions: Vec<Contribution>,
    base_declaree_ignoree: bool,
    /// Story 86-5a1 — les avertissements d'une ligne **comptée** (les deux
    /// avertissements de taux net : la ligne contribue, son activité sans taux).
    avertissements: Vec<AvertissementFormulaire>,
    /// Story 86-5a1 — le taux net de la méthode retenu pour l'activité de la
    /// ligne, `None` sans activité ou sans taux de la méthode.
    taux_net: Option<TauxNetDuFormulaire>,
}

impl Comptee {
    /// Une ligne comptée sans base déclarée écartée ni avertissement.
    fn simple(contributions: Vec<Contribution>) -> Self {
        Comptee {
            contributions,
            base_declaree_ignoree: false,
            avertissements: Vec::new(),
            taux_net: None,
        }
    }
}

fn base_sans_taux(chiffre: u16, amount: Decimal) -> Contribution {
    Contribution {
        chiffre,
        rate: None,
        part: PartContribution::Base,
        amount,
        activity_id: None,
        hors_comptes_de_tva: false,
    }
}

fn par_taux(chiffre: u16, rate: Decimal, part: PartContribution, amount: Decimal) -> Contribution {
    Contribution {
        chiffre,
        rate: Some(rate),
        part,
        amount,
        activity_id: None,
        hors_comptes_de_tva: false,
    }
}

/// Une contribution d'impôt sans taux à un chiffre d'impôt préalable ou de
/// correction.
fn impot_sans_taux(chiffre: u16, amount: Decimal) -> Contribution {
    Contribution {
        chiffre,
        rate: None,
        part: PartContribution::Tax,
        amount,
        activity_id: None,
        hors_comptes_de_tva: false,
    }
}

/// Story 86-5a1 (AC-4, C-5a-7) — l'avertissement bloquant d'une ligne que la
/// méthode `methode` de l'année ne sait pas compter.
fn ligne_non_servie(
    l: &LigneCodeeLue,
    methode: VatMethod,
    detail: DetailNonServi,
) -> Box<AvertissementFormulaire> {
    Box::new(AvertissementFormulaire {
        expected: Some(methode.as_str().to_string()),
        reason: detail.reason,
        variant: detail.variant,
        origin: detail.origin,
        entry_id: Some(l.entry_id),
        entry_number: Some(l.entry_number),
        amount: Some((l.debit - l.credit).abs()),
        turnover_gap: matches!(
            detail.reason,
            Some(
                RaisonLigneNonServie::SaleWithoutActivity
                    | RaisonLigneNonServie::ActivityCodeNotValidForMethod
                    | RaisonLigneNonServie::ActivityCodeInEffective
                    | RaisonLigneNonServie::SaleTaxLine
            )
        )
        .then(|| l.credit - l.debit),
        ..AvertissementFormulaire::de_ligne(
            CodeAvertissementFormulaire::LineNotServedByMethod,
            l.line_id,
        )
    })
}

/// Le taux **légal** de la catégorie du code à la date de la ligne, ou
/// l'avertissement bloquant `VAT_RATE_MISSING_AT_DATE` qui la nomme. Commun aux
/// deux méthodes (le taux n'est lu que là où il sert, AC-5).
fn taux_legal_a_la_date(
    l: &LigneCodeeLue,
    code: &CodeDuFormulaire,
    taux: &TauxParDate,
) -> Result<Decimal, Box<AvertissementFormulaire>> {
    let categorie = code.lu.rate_category.as_deref();
    categorie
        .and_then(|c| taux.get(&(c.to_string(), l.entry_date)).copied().flatten())
        .ok_or_else(|| {
            Box::new(AvertissementFormulaire {
                category: categorie.map(str::to_string),
                date: Some(l.entry_date),
                ..AvertissementFormulaire::de_ligne(
                    CodeAvertissementFormulaire::RateMissingAtDate,
                    l.line_id,
                )
            })
        })
}

/// Story 86-5a1 (AC-10, C-5a-8) — le taux net de l'activité `activity_id` pour
/// l'année de la ligne, s'il est de la méthode de l'année ; sinon les
/// avertissements qui le disent : `VAT_NET_RATE_MISSING` (bloquant), précédé de
/// `VAT_NET_RATE_METHOD_MISMATCH` (non bloquant) quand le taux de l'année est
/// d'une autre méthode. Le désaccord de méthode se juge par **la** fonction de
/// 86-1a ([`avertissements_taux_net`](crate::accounting::vat_activities::avertissements_taux_net)),
/// sans seconde comparaison ici.
fn taux_net_de_la_ligne(
    l: &LigneCodeeLue,
    activity_id: i64,
    e: &EntreeFormulaire,
) -> (Option<TauxNetDuFormulaire>, Vec<AvertissementFormulaire>) {
    use crate::accounting::vat_activities::{AvertissementTauxNet, avertissements_taux_net};
    use CodeAvertissementFormulaire as C;
    let methode = e.reglage.method;
    let avertissement = |code: C, found: Option<VatMethod>| AvertissementFormulaire {
        date: Some(l.entry_date),
        expected: Some(methode.as_str().to_string()),
        found: found.map(|m| m.as_str().to_string()),
        activity_id: Some(activity_id),
        ..AvertissementFormulaire::de_ligne(code, l.line_id)
    };
    match e.taux_nets.get(&(activity_id, l.entry_date.year())) {
        None => (None, vec![avertissement(C::NetRateMissing, None)]),
        Some(t) => match avertissements_taux_net(t.method, Some(methode))
            .into_iter()
            .next()
        {
            Some(AvertissementTauxNet::MethodeDifferente { method, .. }) => (
                None,
                vec![
                    avertissement(C::NetRateMethodMismatch, Some(method)),
                    avertissement(C::NetRateMissing, None),
                ],
            ),
            // `ChangeApresDepot` n'est jamais rendu par `avertissements_taux_net`
            // (Story 86-5a2) : sans désaccord de méthode, le taux sert.
            Some(AvertissementTauxNet::ChangeApresDepot { .. }) | None => (Some(*t), Vec::new()),
        },
    }
}

/// Story 86-5a1 (AC-4, table du § « Le modèle », point 3) — ce qu'apporte une
/// ligne `CH` d'un jour inscrit en **méthode simple**, ou l'avertissement
/// bloquant qui la nomme :
///
/// - ligne `tax` : non servie ;
/// - vente d'activité valide pour la méthode : 200 (ou 235, selon
///   `diminutions_au_235`) et la contribution d'activité au chiffre
///   [`CHIFFRE_PAR_ACTIVITE`], au taux net de l'année (sans taux et avertie s'il
///   manque) ; vente non imposable : 200 et son chiffre ; vente imposable sans
///   activité, ou d'activité non valide pour la méthode : non servie ;
/// - hors champ : 900 ou 910 ;
/// - acquisition : sa base au 38x de la date, au taux légal ;
/// - correction 415 : le montant de la ligne (`débit − crédit`), impôt sans taux
///   hors comptes de TVA ; une autre correction : non servie ;
/// - achat : sans contribution admise ([`SANS_CONTRIBUTION_ADMISE_SIMPLE`]).
fn contributions_de_ligne_simple(
    l: &LigneCodeeLue,
    code: &CodeDuFormulaire,
    e: &EntreeFormulaire,
    diminutions_au_235: bool,
) -> Result<Comptee, Box<AvertissementFormulaire>> {
    use CodeAvertissementFormulaire as C;
    let non_resolu = || {
        Box::new(AvertissementFormulaire::de_ligne(
            C::BoxUnresolved,
            l.line_id,
        ))
    };
    let methode = e.reglage.method;
    if l.vat_role != VatLineRole::Base {
        return Err(ligne_non_servie(
            l,
            methode,
            DetailNonServi::de_ligne_de_tva(l, code),
        ));
    }
    let fixe = code.lu.form_box;
    let s = l.credit - l.debit;
    let contributions = match code.lu.kind {
        VatCodeKind::Sale => match (code.activity_id, fixe) {
            (Some(activity_id), None) => {
                if !code.lu.methods.contains(methode) {
                    return Err(ligne_non_servie(
                        l,
                        methode,
                        DetailNonServi::raison(RaisonLigneNonServie::ActivityCodeNotValidForMethod),
                    ));
                }
                if !e.activites.contains_key(&activity_id) {
                    // Invariant de lecture rompu : l'activité du code n'est pas lue.
                    return Err(non_resolu());
                }
                let (taux_net, avertissements) = taux_net_de_la_ligne(l, activity_id, e);
                let rate = taux_net.map(|t| t.rate);
                // DRY : les contributions de vente de l'effective, au chiffre par
                // activité ; la dernière est celle de l'activité.
                let mut v = contributions_de_vente(
                    None,
                    CHIFFRE_PAR_ACTIVITE,
                    rate.unwrap_or_default(),
                    s,
                    l,
                );
                for c in &mut v {
                    if !diminutions_au_235 && c.chiffre == CHIFFRE_DIMINUTIONS {
                        // La diminution portée en négatif au 200 (Q-0-2, `false`).
                        c.chiffre = CHIFFRE_CONTRE_PRESTATIONS;
                        c.amount = -c.amount;
                    }
                }
                if let Some(activite) = v.last_mut() {
                    activite.activity_id = Some(activity_id);
                    activite.rate = rate;
                }
                return Ok(Comptee {
                    contributions: v,
                    base_declaree_ignoree: false,
                    avertissements,
                    taux_net,
                });
            }
            // Un code d'activité porte un chiffre nul (règle de 86-1a).
            (Some(_), Some(_)) => return Err(non_resolu()),
            (None, Some(b)) if CHIFFRES_NON_IMPOSABLES.contains(&b) => {
                vec![
                    base_sans_taux(CHIFFRE_CONTRE_PRESTATIONS, s),
                    base_sans_taux(b, s),
                ]
            }
            // Story 86-9 (R-10) : **le** prédicat, que la saisie avertit aussi.
            (None, b) if vente_non_servie_en_methode_simple(VatCodeKind::Sale, false, b) => {
                return Err(ligne_non_servie(
                    l,
                    methode,
                    DetailNonServi::vente_sans_activite(b),
                ));
            }
            (None, _) => return Err(non_resolu()),
        },
        VatCodeKind::Outside => match fixe {
            Some(b @ (CHIFFRE_SUBVENTIONS | CHIFFRE_AUTRES_FONDS)) => vec![base_sans_taux(b, s)],
            _ => return Err(non_resolu()),
        },
        // Sans contribution admise (`SANS_CONTRIBUTION_ADMISE_SIMPLE`).
        VatCodeKind::Purchase => Vec::new(),
        VatCodeKind::Correction => match fixe {
            // Q-5a-1 : le montant d'impôt de la correction, hors comptes de TVA.
            Some(CHIFFRE_CORRECTION_PREALABLE) => vec![Contribution {
                hors_comptes_de_tva: true,
                ..impot_sans_taux(CHIFFRE_CORRECTION_PREALABLE, l.debit - l.credit)
            }],
            _ => {
                return Err(ligne_non_servie(
                    l,
                    methode,
                    DetailNonServi::raison(RaisonLigneNonServie::CorrectionNotCounted),
                ));
            }
        },
        VatCodeKind::Acquisition => {
            // La base au 38x de la date, au taux légal (Q-5a-4) ; en charge, base
            // seule (Q-4-5 de 86-4a).
            let chiffre = chiffre_du_code(
                VatCodeKind::Acquisition,
                None,
                code.lu.rate_category.as_deref(),
                l.entry_date,
            )
            .ok_or_else(non_resolu)?;
            let rate = taux_legal_a_la_date(l, code, &e.taux)?;
            vec![par_taux(
                chiffre,
                rate,
                PartContribution::Base,
                l.debit - l.credit,
            )]
        }
    };
    Ok(Comptee::simple(contributions))
}

/// Correctif #2168, AC-16 (décision du décideur TVA du 2026-12-18) — **le 235
/// d'une période s'arrête à zéro** : si la somme des contributions sans taux au
/// 235 d'une période est négative (contre-passation d'une diminution d'une autre
/// période, code de chiffre fixe 235 au crédit…), le 235 de cette période est
/// porté à 0 et son excédent (l'opposé de la somme) **s'ajoute au 200**.
///
/// `sommes_235_par_periode` : la somme au 235 de chaque période de la
/// périodicité que couvre le formulaire — une seule pour le formulaire d'une
/// période ; pour la concordance annuelle (période `numero = 0`, C-2167-8), une
/// par période de l'année, si bien que le formulaire de l'année est la **somme**
/// des formulaires de ses périodes, 200 et 235 compris. Seule écriture de la
/// règle. Appelé sur `fixes` avant le calcul du 289 et du 299 : le 299
/// (`200 − 289`) et la TVA due ne changent pas, seuls 200, 235 et 289 se
/// répartissent autrement. Les contributions **par ligne** restent celles de
/// chaque ligne : pour une période reportée, la somme des contributions au 235
/// (et au 200) diffère du chiffre de l'excédent. Aucun avertissement.
fn reporter_le_235_negatif(
    fixes: &mut BTreeMap<u16, Decimal>,
    sommes_235_par_periode: impl IntoIterator<Item = Decimal>,
) {
    let excedent: Decimal = sommes_235_par_periode
        .into_iter()
        .map(|s| (-s).max(Decimal::ZERO))
        .sum();
    if excedent > Decimal::ZERO {
        *fixes.entry(CHIFFRE_DIMINUTIONS).or_default() += excedent;
        *fixes.entry(CHIFFRE_CONTRE_PRESTATIONS).or_default() += excedent;
    }
}

/// Calcule, pour le formulaire `e`, la somme au chiffre 235 (diminutions de la
/// contre-prestation) des contributions **sans taux** de chaque ligne comptée de
/// `lines`, regroupée par période de la périodicité du réglage de `e` qui
/// recoupe sa période (C-2167-8) : la période elle-même pour un formulaire de
/// période, les périodes de l'année pour la concordance annuelle.
///
/// Entrées : `e` (période et réglage de périodicité), `lines` (lignes comptées,
/// chacune avec sa date d'écriture et ses contributions). Sortie : une somme par
/// période qui porte au moins une ligne au 235 sans taux, dans l'ordre des
/// périodes (après la somme hors période, s'il y en a une : voir l'invariant) ;
/// les lignes dont le total sans taux au 235 est nul sont ignorées.
///
/// Invariant : les lignes hors de toute période de la périodicité (inatteignable,
/// les périodes couvrent l'année) partagent une seule somme, rendue en tête
/// (clé `None` du `BTreeMap`), jamais perdue.
fn sommes_235_par_periode(e: &EntreeFormulaire, lines: &[LigneDuFormulaire]) -> Vec<Decimal> {
    let periodes: Vec<PeriodeCalendaire> = (e.periode.du.year()..=e.periode.au.year())
        .flat_map(|annee| periodes_de_l_annee(annee, e.reglage.periodicity))
        .filter(|p| p.du <= e.periode.au && e.periode.du <= p.au)
        .collect();
    let mut sommes: BTreeMap<Option<NaiveDate>, Decimal> = BTreeMap::new();
    for l in lines {
        let au_235: Decimal = l
            .contributions
            .iter()
            .filter(|c| c.chiffre == CHIFFRE_DIMINUTIONS && c.rate.is_none())
            .map(|c| c.amount)
            .sum();
        if au_235.is_zero() {
            continue;
        }
        let cle = periodes
            .iter()
            .find(|p| p.du <= l.entry_date && l.entry_date <= p.au)
            .map(|p| p.du);
        *sommes.entry(cle).or_default() += au_235;
    }
    sommes.into_values().collect()
}

/// Dit de chaque écriture d'une **famille** ce qu'elle fait de la base des
/// précédentes ([`SuiteDeGeste`]). Une famille (`familles` : écriture → geste) : un
/// geste régularisé à une transition de mode confirmée en retard, ses régularisations,
/// et leurs contre-passations, toutes de la même date.
///
/// Une seule règle, sur la **somme nette** des écritures d'avant, par famille et par
/// code : de sens contraire, la base s'en retire ; sinon elle déclare. L'impôt et la
/// base d'un code ont le même sens, la somme prend les deux ; un reste d'arrondi
/// (moins de la moitié de la base jugée) ne compte pas. La première écriture de la
/// famille garde la règle ordinaire, comme toute ligne hors d'une famille.
pub fn suivre_les_gestes(lignes: &mut [LigneCodeeLue], familles: &BTreeMap<i64, i64>) {
    // (geste, code) → écriture → somme nette, par écriture croissante.
    let mut nettes: BTreeMap<(i64, i64), BTreeMap<i64, Decimal>> = BTreeMap::new();
    for l in lignes.iter() {
        if let Some(geste) = familles.get(&l.entry_id) {
            *nettes
                .entry((*geste, l.vat_code_id))
                .or_default()
                .entry(l.entry_id)
                .or_default() += l.credit - l.debit;
        }
    }
    let mut suites: BTreeMap<(i64, i64), SuiteDeGeste> = BTreeMap::new();
    for ((_, code), ecritures) in &nettes {
        let mut avant: Option<Decimal> = None;
        for (ecriture, s) in ecritures {
            let suite = match avant {
                None => SuiteDeGeste::Aucune,
                Some(n) if n * *s < Decimal::ZERO && n.abs() + n.abs() > s.abs() => {
                    SuiteDeGeste::Annule
                }
                Some(_) => SuiteDeGeste::Declare,
            };
            suites.insert((*ecriture, *code), suite);
            avant = Some(avant.unwrap_or_default() + *s);
        }
    }
    for l in lignes {
        if let Some(suite) = suites.get(&(l.entry_id, l.vat_code_id)) {
            l.suite_de_geste = *suite;
        }
    }
}

/// Les contributions d'une base `s = crédit − débit` d'un code de vente
/// imposable, de chiffre 205 ou 235 (AC-6) ; `chiffre_par_taux` est son 3xx.
///
/// `contre_passation` : la ligne appartient à une contre-passation
/// ([`LigneCodeeLue::est_contre_passation`]). Correctif #2168 : pour un code
/// sans chiffre fixe ou d'option (205), une base **positive** portée par une
/// contre-passation est celle d'une **diminution** annulée (sa base était au
/// débit) ; elle compte au 235 avec `−s` (le 235 diminue), non au 200. Le 205 et
/// le 3xx reçoivent `s` comme toute ligne. Une base négative d'une
/// contre-passation (vente imposable annulée) reste au 235 avec `−s`, et un code
/// de chiffre fixe 235 y va toujours : ces deux cas ne changent pas.
///
/// Une suite d'un geste régularisé ([`SuiteDeGeste`]) passe avant cette règle : elle
/// se retire du chiffre où la base se trouve — au 200 (`s` négatif) ou au 235 (`−s`) —
/// ou se déclare par son seul sens.
fn contributions_de_vente(
    fixe: Option<u16>,
    chiffre_par_taux: u16,
    rate: Decimal,
    s: Decimal,
    l: &LigneCodeeLue,
) -> Vec<Contribution> {
    let mut v = Vec::new();
    if fixe == Some(CHIFFRE_DIMINUTIONS) {
        v.push(base_sans_taux(CHIFFRE_DIMINUTIONS, -s));
    } else {
        let au_200 = match l.suite_de_geste {
            SuiteDeGeste::Aucune => s > Decimal::ZERO && !l.est_contre_passation,
            SuiteDeGeste::Declare => s > Decimal::ZERO,
            SuiteDeGeste::Annule => s < Decimal::ZERO,
        };
        if au_200 {
            v.push(base_sans_taux(CHIFFRE_CONTRE_PRESTATIONS, s));
        } else if !s.is_zero() {
            v.push(base_sans_taux(CHIFFRE_DIMINUTIONS, -s));
        }
        if fixe == Some(CHIFFRE_OPTION) {
            v.push(base_sans_taux(CHIFFRE_OPTION, s));
        }
    }
    v.push(par_taux(chiffre_par_taux, rate, PartContribution::Base, s));
    v
}

/// Ce que le calcul d'une ligne sait de son groupe `(entry_id, vat_group)`.
#[derive(Debug, Clone, Copy)]
struct Groupe {
    /// Le groupe porte une ligne de base (sa base déclarée ne compte pas, AC-4).
    a_une_base: bool,
    /// Le chiffre et le taux anciens d'un groupe de diminution d'une vente d'une
    /// période ancienne ([`ventes_anciennes_des_groupes`]).
    vente_ancienne: Option<(u16, Decimal)>,
}

/// Les groupes de **diminution d'une vente d'une période ancienne** (décision
/// Q-1-8, C-1a-14) et leur chiffre et taux anciens.
///
/// Un groupe d'un code de vente `CH` à catégorie (chiffre déduit, 205 ou 235)
/// dont la base nette est **au débit** — ou, depuis la décision L5 (Story 83-4a),
/// **au crédit** : la contre-passation d'une diminution reprend son taux — et qui
/// porte une TVA : si cette TVA ne
/// correspond pas au taux à la date et correspond (à la tolérance de 81-4b, un
/// centime par ligne de base, [`tolerance_tva`]) à un taux antérieur
/// de la catégorie dont le chiffre de vente est encore porté par la version du
/// formulaire à la date de l'écriture ([`VersionDesChiffres::porte_la_vente_ancienne`]),
/// toutes les lignes du groupe comptent à ce chiffre et à ce taux. Sinon, chiffre
/// et taux de la date. La décision se prend **par groupe** sur ses sommes : elle
/// ne joint aucune ligne de base à une ligne de TVA (rien ne se multiplie).
///
/// **Limite connue** : sur une base minuscule la tolérance d'un centime ne
/// départage plus l'ancien taux du taux du jour (diminution de 10 CHF au taux
/// réduit, TVA 0,25 : attendue 0,26 au taux du jour, écart 0,01 dans la
/// tolérance) ; le taux de la date est testé d'abord et l'emporte. L'effet est de
/// quelques centimes (`diminution_a_petite_base_le_taux_du_jour_l_emporte`).
///
/// **Avertissement du taux d'une autre période** (décision Q-4a-1, C-4a-14) : la
/// même comparaison rend aussi, sans rien changer au chiffre, un
/// [`CodeAvertissementFormulaire::RateOfOtherPeriod`] non bloquant pour un groupe
/// d'une ligne de la période et d'un jour inscrit dont la TVA ne correspond pas au
/// taux de la date mais (même tolérance) à un **taux antérieur** quand la base est
/// au crédit (une vente), ou à un **taux postérieur** quel que soit le sens. Jamais
/// pour une contre-passation ([`LigneCodeeLue::est_contre_passation`], qui reprend
/// à dessein le taux de l'écriture annulée) ; jamais pour une diminution au taux
/// ancien (Q-1-8). L'avertissement nomme la première ligne `tax` du groupe, sa
/// catégorie, sa date, le taux de la date (`expected`) et le taux trouvé (`found`).
///
/// [`VersionDesChiffres::porte_la_vente_ancienne`]: crate::accounting::vat_chiffres::VersionDesChiffres::porte_la_vente_ancienne
fn ventes_anciennes_des_groupes(e: &EntreeFormulaire) -> TauxDesGroupes {
    #[derive(Default)]
    struct Sommes {
        date: Option<NaiveDate>,
        categorie: Option<String>,
        base: Decimal,
        lignes_de_base: usize,
        declaree: Decimal,
        lignes_declarees: usize,
        impot: Decimal,
        premiere_tva: Option<i64>,
        contre_passation: bool,
    }
    let mut groupes: BTreeMap<(i64, i16), Sommes> = BTreeMap::new();
    // Story 87-2a (AC-14, C-2a-8) — les groupes de transfert (une ligne
    // `tax_deferred` à base déclarée, `vat_lines::est_groupe_de_transfert`) :
    // leur présence se lit AVANT de sauter les rôles différés ; un tel groupe est
    // traité comme une contre-passation (aucun `RATE_OF_OTHER_PERIOD`), son
    // chiffre et son taux anciens restant classés par la règle des groupes.
    let transferts: std::collections::BTreeSet<(i64, i16)> = e
        .lignes
        .iter()
        .filter(|l| l.vat_role == VatLineRole::TaxDeferred && l.vat_base_amount.is_some())
        .map(|l| (l.entry_id, l.vat_group))
        .collect();
    for l in &e.lignes {
        if l.vat_role.is_deferred() {
            continue;
        }
        let Some(code) = e.codes.get(&l.vat_code_id) else {
            continue;
        };
        let a_un_chiffre_par_taux = matches!(
            code.lu.form_box,
            None | Some(CHIFFRE_OPTION) | Some(CHIFFRE_DIMINUTIONS)
        );
        if !code.lu.jurisdiction.est_suisse()
            || code.lu.kind != VatCodeKind::Sale
            || !a_un_chiffre_par_taux
        {
            continue;
        }
        let Some(categorie) = code.lu.rate_category.clone() else {
            continue;
        };
        let s = groupes.entry((l.entry_id, l.vat_group)).or_default();
        s.date = Some(l.entry_date);
        s.categorie = Some(categorie);
        s.contre_passation |= l.est_contre_passation
            || l.est_groupe_de_transfert
            || transferts.contains(&(l.entry_id, l.vat_group));
        let net = l.credit - l.debit;
        if l.vat_role == VatLineRole::Base {
            s.base += net;
            s.lignes_de_base += 1;
        } else {
            s.premiere_tva.get_or_insert(l.line_id);
            s.impot += net;
            if let Some(b) = l.vat_base_amount {
                s.declaree += if l.credit > l.debit { b } else { -b };
                s.lignes_declarees += 1;
            }
        }
    }
    let mut sortie = TauxDesGroupes::default();
    for (cle, s) in groupes {
        let (Some(date), Some(categorie)) = (s.date, s.categorie) else {
            continue;
        };
        let (base, lignes) = if s.lignes_de_base > 0 {
            (s.base, s.lignes_de_base)
        } else {
            (s.declaree, s.lignes_declarees)
        };
        // Décision L5 du décideur TVA (2026-12-06) : « le chiffre suit le taux
        // réellement appliqué » — la base au débit (diminution) **ou au crédit**
        // (contre-passation d'une diminution, qui reprend son taux) ; l'impôt est
        // comparé dans le sens de la base.
        if base.is_zero() || s.impot.is_zero() {
            continue;
        }
        let Some(version) = version_a_la_date(date) else {
            continue;
        };
        let tolerance = tolerance_tva(lignes);
        let sens = if base > Decimal::ZERO {
            Decimal::ONE
        } else {
            Decimal::NEGATIVE_ONE
        };
        let correspond = |taux: Decimal| {
            (tva_attendue(base.abs(), taux, None) - s.impot * sens).abs() <= tolerance
        };
        let taux_de_la_date = e.taux.get(&(categorie.clone(), date)).copied().flatten();
        if taux_de_la_date.is_some_and(correspond) {
            continue;
        }
        let mut anciens: Vec<&TauxHistorique> = e
            .historique_des_taux
            .iter()
            .filter(|h| h.categorie == categorie && h.au.is_some_and(|au| au < date))
            .collect();
        anciens.sort_by_key(|h| Reverse(h.du));
        let trouve = anciens.iter().find_map(|h| {
            let chiffre = version_a_la_date(h.au?)?.chiffre_de_vente(&categorie)?;
            (version.porte_la_vente_ancienne(chiffre) && correspond(h.taux))
                .then_some((chiffre, h.taux))
        });
        if let Some(t) = trouve {
            sortie.anciens.insert(cle, t);
        }
        // Q-4a-1 (C-4a-14) : avertir, sans rien changer au chiffre.
        let comptee = date >= e.periode.du
            && date <= e.periode.au
            && inscription_a_la_date(&e.inscriptions, date).is_some();
        if !comptee || s.contre_passation {
            continue;
        }
        let ancien = (base > Decimal::ZERO)
            .then(|| anciens.iter().find(|h| correspond(h.taux)))
            .flatten()
            .map(|h| h.taux);
        let posterieur = || {
            e.historique_des_taux
                .iter()
                .filter(|h| h.categorie == categorie && h.du > date)
                .min_by_key(|h| h.du)
                .filter(|h| correspond(h.taux))
                .map(|h| h.taux)
        };
        if let Some(trouve) = ancien.or_else(posterieur) {
            sortie.avertissements.push(AvertissementFormulaire {
                line_id: s.premiere_tva,
                category: Some(categorie),
                date: Some(date),
                expected: taux_de_la_date.map(crate::types::format_two_decimals),
                found: Some(crate::types::format_two_decimals(trouve)),
                ..AvertissementFormulaire::nouveau(CodeAvertissementFormulaire::RateOfOtherPeriod)
            });
        }
    }
    sortie
}

/// Ce que [`ventes_anciennes_des_groupes`] rend : le chiffre et le taux anciens
/// des groupes qui en relèvent, et les avertissements du taux d'une autre période.
#[derive(Debug, Default)]
struct TauxDesGroupes {
    anciens: HashMap<(i64, i16), (u16, Decimal)>,
    avertissements: Vec<AvertissementFormulaire>,
}

/// Ce qu'apporte une ligne `CH` d'un jour inscrit, de rôle `base` ou `tax`
/// (tableau de l'AC-9), ou l'avertissement bloquant qui la nomme.
fn contributions_de_ligne(
    l: &LigneCodeeLue,
    code: &CodeDuFormulaire,
    taux: &TauxParDate,
    groupe: Groupe,
) -> Result<Comptee, Box<AvertissementFormulaire>> {
    use CodeAvertissementFormulaire as C;
    let non_resolu = || {
        Box::new(AvertissementFormulaire::de_ligne(
            C::BoxUnresolved,
            l.line_id,
        ))
    };
    let sans_impot = || {
        Box::new(AvertissementFormulaire::de_ligne(
            C::TaxOnUntaxedCode,
            l.line_id,
        ))
    };
    let est_base = l.vat_role == VatLineRole::Base;
    let date = l.entry_date;
    let categorie = code.lu.rate_category.as_deref();
    let fixe = code.lu.form_box;
    // Le taux n'est lu que là où il sert : contributions 3xx et 38x (AC-5).
    let taux_a_la_date = || taux_legal_a_la_date(l, code, taux);
    // Base déclarée signée par le côté de la ligne : crédit → +, débit → − (C-1-6).
    let declaree = l
        .vat_base_amount
        .map(|b| if l.credit > l.debit { b } else { -b });
    let mut base_declaree_ignoree = false;

    let contributions = match code.lu.kind {
        VatCodeKind::Sale => match fixe {
            Some(b) if CHIFFRES_NON_IMPOSABLES.contains(&b) => {
                if !est_base {
                    return Err(sans_impot());
                }
                let s = l.credit - l.debit;
                vec![
                    base_sans_taux(CHIFFRE_CONTRE_PRESTATIONS, s),
                    base_sans_taux(b, s),
                ]
            }
            None | Some(CHIFFRE_OPTION) | Some(CHIFFRE_DIMINUTIONS) => {
                // Le chiffre de la ligne, puis le chiffre par taux dont un chiffre
                // fixe (205, 235) change la base : les deux doivent se résoudre
                // (C-1a-3).
                let chiffre = chiffre_du_code(VatCodeKind::Sale, fixe, categorie, date)
                    .ok_or_else(non_resolu)?;
                // La diminution d'une vente d'une période ancienne garde le
                // chiffre et le taux anciens (Q-1-8, C-1a-14).
                let (chiffre_par_taux, rate) = match groupe.vente_ancienne {
                    Some(ancienne) => ancienne,
                    None => {
                        let chiffre_par_taux = if fixe.is_some() {
                            version_a_la_date(date)
                                .and_then(|v| categorie.and_then(|c| v.chiffre_de_vente(c)))
                                .ok_or_else(non_resolu)?
                        } else {
                            chiffre
                        };
                        (chiffre_par_taux, taux_a_la_date()?)
                    }
                };
                if est_base {
                    contributions_de_vente(fixe, chiffre_par_taux, rate, l.credit - l.debit, l)
                } else {
                    let mut v = vec![par_taux(
                        chiffre_par_taux,
                        rate,
                        PartContribution::Tax,
                        l.credit - l.debit,
                    )];
                    if let Some(s) = declaree {
                        if groupe.a_une_base {
                            base_declaree_ignoree = true;
                        } else {
                            v.extend(contributions_de_vente(fixe, chiffre_par_taux, rate, s, l));
                        }
                    }
                    v
                }
            }
            Some(_) => return Err(non_resolu()),
        },
        VatCodeKind::Outside => {
            if !est_base {
                return Err(sans_impot());
            }
            match fixe {
                Some(b @ (CHIFFRE_SUBVENTIONS | CHIFFRE_AUTRES_FONDS)) => {
                    vec![base_sans_taux(b, l.credit - l.debit)]
                }
                _ => return Err(non_resolu()),
            }
        }
        VatCodeKind::Purchase | VatCodeKind::Correction => {
            if est_base {
                // Sans contribution admise (`SANS_CONTRIBUTION_ADMISE`).
                Vec::new()
            } else if crate::accounting::vat_lines::est_sans_impot_prealable(&code.lu) {
                // Story 85-7a (C-0-17) : un achat sans impôt préalable n'a pas
                // d'impôt ; sa ligne de TVA ne compte à aucun chiffre.
                return Err(sans_impot());
            } else {
                let admis = code.lu.kind.form_boxes();
                match fixe
                    .filter(|b| admis.contains(b))
                    .and_then(|b| prealable(b).map(|(sens, _)| (b, sens)))
                {
                    Some((b, sens)) => vec![impot_sans_taux(b, sens.montant(l.debit, l.credit))],
                    None => return Err(non_resolu()),
                }
            }
        }
        VatCodeKind::Acquisition => {
            if !est_base && est_cote_impot_prealable(l.account_role) {
                // Côté de l'impôt préalable : sans taux, base déclarée ignorée ;
                // au chiffre de déduction du code (Story 83-4a, AC-11 : 400 ou
                // 405, la constante pour un code antérieur).
                let chiffre =
                    chiffre_de_deduction(VatCodeKind::Acquisition, fixe).ok_or_else(non_resolu)?;
                vec![impot_sans_taux(
                    chiffre,
                    SENS_PREALABLE.montant(l.debit, l.credit),
                )]
            } else {
                // La dette : le 38x de la date, jamais le `form_box` (chiffre de
                // la déduction, Story 83-4a).
                let chiffre = chiffre_du_code(VatCodeKind::Acquisition, None, categorie, date)
                    .ok_or_else(non_resolu)?;
                let rate = taux_a_la_date()?;
                if est_base {
                    vec![par_taux(
                        chiffre,
                        rate,
                        PartContribution::Base,
                        l.debit - l.credit,
                    )]
                } else {
                    let mut v = vec![par_taux(
                        chiffre,
                        rate,
                        PartContribution::Tax,
                        l.credit - l.debit,
                    )];
                    if let Some(s) = declaree {
                        if groupe.a_une_base {
                            base_declaree_ignoree = true;
                        } else {
                            v.push(par_taux(chiffre, rate, PartContribution::Base, s));
                        }
                    }
                    v
                }
            }
        }
    };
    Ok(Comptee {
        base_declaree_ignoree,
        ..Comptee::simple(contributions)
    })
}

#[cfg(test)]
#[path = "vat_form_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "vat_form_simple_tests.rs"]
mod tests_simple;
