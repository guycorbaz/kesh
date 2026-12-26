//! Codes TVA — ce qu'est une opération pour le formulaire de l'AFC (Story tva1-1a).
//!
//! **Un code n'est pas un taux** (conception de la TVA opposable, § 0, principe 2) :
//! le code dit ce qu'est l'opération pour le décompte — son **genre**
//! ([`VatCodeKind`]) et, le cas échéant, son **chiffre** du formulaire
//! (`form_box`) — ; le taux en découle à la date de l'opération par la
//! **catégorie** datée des taux (`rate_category`, table `vat_rates`).
//!
//! Ce module, sans I/O, porte :
//!
//! - les deux énumérations, déclarées **en entier** dès la Story tva1-1a (principe 7 :
//!   aucun epic ultérieur n'aura à élargir la contrainte `CHECK` de la base) ;
//! - la règle de cohérence d'un code, [`valider_code`] (AC-4), que l'API applique à
//!   toute création ou modification ;
//! - le jeu suisse, [`JEU_SUISSE`] (AC-6), et les taux 2018-2023 qui
//!   l'accompagnent, [`TAUX_SUISSES_2018_2023`] (AC-7), installés par
//!   `kesh_db::repositories::vat_codes::install_swiss_set_in_tx`.
//!
//! Les libellés du jeu sont des **clés i18n** (choix C-1-5) : le texte vit dans les
//! catalogues de `kesh-i18n`, non ici.

use super::juridiction::Juridiction;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::fmt;
use std::str::FromStr;

/// Genre d'un code TVA : ce qu'est l'opération pour le formulaire.
///
/// L'ordre de déclaration est celui du tri de `GET /vat-codes` (AC-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VatCodeKind {
    /// Chiffre d'affaires : vente imposable, exonérée, exclue, à l'étranger…
    Sale,
    /// Impôt préalable (chiffres 400, 405).
    Purchase,
    /// Impôt sur les acquisitions (art. 45 LTVA). Sans chiffre fixe : son chiffre
    /// se déduit du taux à la date (382 puis 383, `vat_chiffres`, Story 81-1c).
    Acquisition,
    /// Hors champ de l'impôt (chiffres 900, 910).
    Outside,
    /// Correction de l'impôt préalable (chiffres 410, 415, 420).
    Correction,
}

impl VatCodeKind {
    /// Les cinq genres, dans l'ordre de déclaration.
    pub const ALL: [VatCodeKind; 5] = [
        Self::Sale,
        Self::Purchase,
        Self::Acquisition,
        Self::Outside,
        Self::Correction,
    ];

    /// Représentation persistée et JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sale => "sale",
            Self::Purchase => "purchase",
            Self::Acquisition => "acquisition",
            Self::Outside => "outside",
            Self::Correction => "correction",
        }
    }

    /// Les chiffres **fixes** du formulaire admis pour ce genre (AC-4). Un chiffre
    /// est, pour tout code quelle que soit sa juridiction, le **chiffre du
    /// décompte suisse** : cette liste fermée (205 à 910) ne s'élargit jamais pour
    /// une juridiction étrangère (Story 81-1c, AC-4).
    ///
    /// Pour les genres de [`chiffre_facultatif`], l'absence de chiffre est admise en
    /// plus : pour `sale`, le chiffre se déduit alors du taux à la date
    /// (`vat_chiffres::chiffre_du_code`) ; pour `purchase` (Story 85-7a, C-0-17),
    /// c'est l'achat sans impôt préalable, qui ne compte à **aucun** chiffre. Pour `acquisition` (Story 83-4a, AC-12),
    /// le chiffre posé est celui de sa **déduction** (400 ou 405, obligatoire) ;
    /// le chiffre de sa dette (382, 383) se déduit toujours de la date
    /// (`vat_chiffres::chiffre_de_deduction`, `chiffre_du_code`).
    ///
    /// Le chiffre **200** (total des contre-prestations) n'est le chiffre d'aucun
    /// code : c'est un total que le décompte calcule à partir des autres codes
    /// (conception § 3.1 ; Story 81-6, AC-1). La réunion de ces listes égale
    /// [`CHIFFRES_COUVERTS`].
    pub fn form_boxes(&self) -> &'static [u16] {
        match self {
            Self::Sale => &[205, 220, 221, 225, 230, 235, 280],
            Self::Purchase => &[400, 405],
            Self::Acquisition => &[400, 405],
            Self::Outside => &[900, 910],
            Self::Correction => &[410, 415, 420],
        }
    }
}

/// `true` pour un genre qui admet l'absence de chiffre (Story 81-1c, AC-10) :
/// `sale` (vente imposable, chiffre déduit du taux) et, depuis la Story 85-7a
/// (registre C-0-17), `purchase` — l'achat **sans impôt préalable**, sans
/// catégorie, qui ne compte à aucun chiffre. Depuis la Story 83-4a (AC-12), une
/// acquisition porte obligatoirement le chiffre de sa déduction.
/// [`valider_code`] et la garde G31 de l'écran la lisent.
pub fn chiffre_facultatif(kind: VatCodeKind) -> bool {
    matches!(kind, VatCodeKind::Sale | VatCodeKind::Purchase)
}

impl fmt::Display for VatCodeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VatCodeKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| format!("genre de code TVA inconnu : {s}"))
    }
}

/// Méthode de décompte de la TVA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VatMethod {
    /// Méthode effective.
    Effective,
    /// Méthode des taux de la dette fiscale nette (TDFN).
    NetTaxRate,
    /// Méthode des taux forfaitaires.
    FlatRate,
}

impl VatMethod {
    /// Les trois méthodes, dans l'ordre de déclaration.
    pub const ALL: [VatMethod; 3] = [Self::Effective, Self::NetTaxRate, Self::FlatRate];

    /// Représentation persistée et JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Effective => "effective",
            Self::NetTaxRate => "net_tax_rate",
            Self::FlatRate => "flat_rate",
        }
    }

    /// Story 86-4a (AC-1 ; C-3-23 de 86-3, posé ici parce que 86-3 n'est pas
    /// encore développée) — **le** prédicat « TDFN ou taux forfaitaire » :
    /// `true` quand l'impôt se calcule au décompte, sur le chiffre d'affaires
    /// TVA comprise, sans ligne de TVA ni impôt préalable (art. 37 LTVA).
    /// **Seul** test de ces deux méthodes du dépôt : tout site qui les distingue
    /// de la méthode effective l'appelle.
    pub fn impot_au_decompte(self) -> bool {
        match self {
            Self::Effective => false,
            Self::NetTaxRate | Self::FlatRate => true,
        }
    }
}

impl fmt::Display for VatMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VatMethod {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|m| m.as_str() == s)
            .ok_or_else(|| format!("méthode de décompte inconnue : {s}"))
    }
}

/// L'ensemble des méthodes pour lesquelles un code est valide (choix C-1-1 : trois
/// booléens en base, `valid_effective`, `valid_net_tax_rate`, `valid_flat_rate`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MethodSet {
    /// Valide en méthode effective.
    pub effective: bool,
    /// Valide en méthode TDFN.
    pub net_tax_rate: bool,
    /// Valide en méthode des taux forfaitaires.
    pub flat_rate: bool,
}

impl MethodSet {
    /// La méthode effective seule.
    pub const EFFECTIVE: MethodSet = MethodSet {
        effective: true,
        net_tax_rate: false,
        flat_rate: false,
    };
    /// Les trois méthodes.
    pub const ALL: MethodSet = MethodSet {
        effective: true,
        net_tax_rate: true,
        flat_rate: true,
    };

    /// `true` si le code est valide pour `m`.
    pub fn contains(&self, m: VatMethod) -> bool {
        match m {
            VatMethod::Effective => self.effective,
            VatMethod::NetTaxRate => self.net_tax_rate,
            VatMethod::FlatRate => self.flat_rate,
        }
    }

    /// Ajoute `m` à l'ensemble.
    pub fn insert(&mut self, m: VatMethod) {
        match m {
            VatMethod::Effective => self.effective = true,
            VatMethod::NetTaxRate => self.net_tax_rate = true,
            VatMethod::FlatRate => self.flat_rate = true,
        }
    }

    /// `true` si l'ensemble est vide.
    pub fn is_empty(&self) -> bool {
        !(self.effective || self.net_tax_rate || self.flat_rate)
    }

    /// Les méthodes de l'ensemble, dans l'ordre de déclaration.
    pub fn to_vec(&self) -> Vec<VatMethod> {
        VatMethod::ALL
            .into_iter()
            .filter(|m| self.contains(*m))
            .collect()
    }
}

/// La catégorie de taux qu'aucun code ne peut porter (choix C-1-4, #394) : un régime à
/// 0 % se dit par le genre et le chiffre, jamais par une catégorie de taux nulle.
pub const CATEGORIE_REFUSEE: &str = "exempt";

/// `categorie` est-elle la catégorie refusée, sans égard à la casse ASCII ni aux
/// espaces de bord ? (`"Exempt"`, `" EXEMPT "` le sont.)
pub fn est_categorie_refusee(categorie: &str) -> bool {
    categorie.trim().eq_ignore_ascii_case(CATEGORIE_REFUSEE)
}

/// Ce qui, d'un code TVA, se contrôle sans base (AC-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VatCodeRules<'a> {
    /// Genre.
    pub kind: VatCodeKind,
    /// Chiffre **fixe** du décompte suisse, ou aucun (chiffre déduit du taux,
    /// ou régime sans chiffre) — pour tout code, quelle que soit sa juridiction.
    pub form_box: Option<u16>,
    /// Catégorie de taux, ou aucune.
    pub rate_category: Option<&'a str>,
    /// Méthodes de validité.
    pub methods: MethodSet,
    /// Part déductible, en pour-cent.
    pub deductible_pct: Decimal,
    /// Story 85-6b1 (AC-1) — attribut « autoliquidation par le preneur » : le
    /// code **propose** la case de la facture. Admis seulement sur une vente sans
    /// catégorie aux chiffres 220 ou 221.
    pub reverse_charge: bool,
    /// Story 86-1b (AC-2) — le code porte une **activité** (code d'activité TDFN
    /// ou taux forfaitaire, `vat_codes.activity_id`).
    pub activity: bool,
}

/// Longueur maximale du libellé d'un code TVA, en caractères (`vat_codes.label`,
/// `VARCHAR(128)`) : le contrôle des routes et la troncature du libellé proposé
/// (Story 86-1b, AC-1) lisent cette seule valeur.
pub const LABEL_MAX_LEN: usize = 128;

/// Refus de [`valider_code`]. Chaque refus nomme le champ en cause ([`Self::champ`]).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VatCodeRuleError {
    /// Chiffre du formulaire non admis pour ce genre.
    #[error("le chiffre {form_box} du formulaire n'est pas admis pour le genre « {kind} »")]
    FormBoxNotAllowed {
        /// Genre du code.
        kind: VatCodeKind,
        /// Chiffre refusé.
        form_box: u16,
    },
    /// Chiffre absent alors que le genre en exige un.
    #[error("le genre « {0} » exige un chiffre du formulaire")]
    FormBoxRequired(VatCodeKind),
    /// Catégorie de taux absente alors que le code en exige une.
    #[error("ce code exige une catégorie de taux")]
    RateCategoryRequired,
    /// Catégorie de taux posée alors que le code n'en admet aucune.
    #[error("ce code n'admet aucune catégorie de taux (régime sans taux : le chiffre le dit)")]
    RateCategoryForbidden,
    /// Catégorie `exempt` refusée (#394).
    #[error(
        "la catégorie « exempt » n'est pas admise pour un code : un régime à 0 % se dit par le genre et le chiffre"
    )]
    ExemptCategory,
    /// Aucune méthode de validité.
    #[error("un code doit être valide pour au moins une méthode")]
    NoMethod,
    /// Part déductible hors de 0 à 100.
    #[error("la part déductible doit être comprise entre 0 et 100")]
    DeductibleOutOfRange,
    /// Part déductible différente de 100 sur un genre qui ne déduit rien.
    #[error(
        "une part déductible autre que 100 n'est admise que pour l'impôt préalable et les acquisitions"
    )]
    DeductibleNotAllowed,
    /// Story 85-6b1 (AC-1) — l'attribut d'autoliquidation sur un code qui n'est
    /// pas une vente sans catégorie aux chiffres 220 ou 221.
    #[error(
        "l'autoliquidation par le preneur n'est admise que pour une vente sans taux aux chiffres 220 ou 221"
    )]
    ReverseChargeNotAllowed,
    /// Story 86-1b (AC-2.1) — une activité sur un code qui n'est pas une vente
    /// sans chiffre.
    #[error("une activité ne se pose que sur une vente imposable sans chiffre du formulaire")]
    ActivityNotTaxableSale,
    /// Story 86-1b (AC-2.2) — un code d'activité valide en méthode effective.
    #[error(
        "un code d'activité n'est valide qu'en TDFN ou au taux forfaitaire, jamais en méthode effective"
    )]
    ActivityMethods,
    /// Story 86-1b (AC-2.3) — une vente imposable sans chiffre valide en TDFN ou
    /// au taux forfaitaire sans activité : elle ne se calcule que par son activité.
    #[error("une vente imposable valide en TDFN ou au taux forfaitaire exige une activité")]
    ActivityRequired,
    /// Story 86-1b (AC-2) — une activité sur un code d'une autre juridiction que
    /// `CH` ([`activite_admise`]).
    #[error("une activité ne se pose que sur un code du décompte suisse")]
    ActivityNotSwiss,
}

impl VatCodeRuleError {
    /// Le champ JSON de l'API en cause.
    pub fn champ(&self) -> &'static str {
        match self {
            Self::FormBoxNotAllowed { .. } | Self::FormBoxRequired(_) => "formBox",
            Self::RateCategoryRequired | Self::RateCategoryForbidden | Self::ExemptCategory => {
                "rateCategory"
            }
            Self::NoMethod => "methods",
            Self::DeductibleOutOfRange | Self::DeductibleNotAllowed => "deductiblePct",
            Self::ReverseChargeNotAllowed => "reverseCharge",
            Self::ActivityNotTaxableSale | Self::ActivityRequired | Self::ActivityNotSwiss => {
                "activityId"
            }
            Self::ActivityMethods => "methods",
        }
    }
}

/// La catégorie de taux est-elle exigée (`Some(true)`), interdite (`Some(false)`) pour
/// ce genre et ce chiffre ? `None` : combinaison non admise (refusée avant).
fn categorie_exigee(kind: VatCodeKind, form_box: Option<u16>) -> Option<bool> {
    use VatCodeKind::*;
    match (kind, form_box) {
        (Sale, None) | (Sale, Some(205)) | (Sale, Some(235)) => Some(true),
        (Sale, Some(_)) => Some(false),
        (Purchase, Some(_)) | (Acquisition, Some(_)) => Some(true),
        // Story 85-7a (C-0-17) : l'achat sans impôt préalable, sans taux.
        (Purchase, None) => Some(false),
        (Correction, Some(415)) => Some(true),
        (Outside, Some(_)) | (Correction, Some(_)) => Some(false),
        (_, None) => None,
    }
}

/// Story 86-4c (AC-1) — **le** prédicat « vente imposable » : genre `sale` et
/// aucun chiffre du formulaire (une exportation, une prestation exonérée, la
/// vente à option ou une diminution portent un chiffre). Une telle vente porte
/// toujours une catégorie de taux (`categorie_exigee(Sale, None)`), qui n'est pas
/// retestée. **Seule écriture de la condition** : [`valider_code`], la tolérance
/// de la route des codes et le refus de la validation d'une facture en TDFN
/// ([`crate::accounting::vat_lines::premier_refus_de_fond`]) l'appellent.
pub fn vente_imposable(kind: VatCodeKind, form_box: Option<u16>) -> bool {
    kind == VatCodeKind::Sale && form_box.is_none()
}

/// Story 86-4c (AC-7, revue de code P1, LOW-3) — un code de vente **à
/// catégorie de taux** : sa base porte la TVA légale quand la vente s'écrit TVA
/// comprise (TDFN). Délibérément **plus large** que [`vente_imposable`] : le
/// chiffre n'est pas filtré, parce qu'une vente à option (205) ou une diminution
/// (235) porte elle aussi une catégorie, donc une TVA dans sa base ; seules les
/// ventes sans catégorie (exportations, prestations exonérées : HT = TTC) en sont
/// exclues. Lu par la forme de la vente (`diminutions_tva::forme_de_la_vente`).
pub fn vente_a_categorie(kind: VatCodeKind, rate_category: Option<&str>) -> bool {
    kind == VatCodeKind::Sale && rate_category.is_some()
}

/// Règle de cohérence d'un code TVA (AC-4 ; Story 81-1c, AC-10).
///
/// | genre | chiffre admis | catégorie |
/// |---|---|---|
/// | `sale` | aucun (vente imposable, chiffre déduit du taux), 205 (option) ou 235 (diminution de la contre-prestation) | obligatoire |
/// | `sale` | 220, 221, 225, 230, 280 (200, total calculé par le décompte, refusé : Story 81-6) | interdite |
/// | `purchase` | 400, 405 | obligatoire |
/// | `purchase` | aucun : achat **sans impôt préalable**, qui ne compte à aucun chiffre (Story 85-7a, C-0-17) | interdite |
/// | `acquisition` | 400 ou 405, obligatoire : le chiffre de sa **déduction** (Story 83-4a, AC-12) ; celui de sa dette (382 puis 383) se déduit de la date | obligatoire |
/// | `outside` | 900, 910 | interdite |
/// | `correction` | 415 | obligatoire |
/// | `correction` | 410, 420 | interdite |
///
/// et : la catégorie `exempt` est refusée ; au moins une méthode ; part déductible
/// de 0 à 100, différente de 100 seulement pour `purchase` et `acquisition` ;
/// l'attribut d'autoliquidation (`reverse_charge`, Story 85-6b1) seulement sur
/// une vente sans catégorie aux chiffres 220 ou 221.
///
/// Le chiffre est, pour tout code, le chiffre du **décompte suisse**.
pub fn valider_code(c: &VatCodeRules<'_>) -> Result<(), VatCodeRuleError> {
    match c.form_box {
        Some(fb) if !c.kind.form_boxes().contains(&fb) => {
            return Err(VatCodeRuleError::FormBoxNotAllowed {
                kind: c.kind,
                form_box: fb,
            });
        }
        None if !chiffre_facultatif(c.kind) => {
            return Err(VatCodeRuleError::FormBoxRequired(c.kind));
        }
        _ => {}
    }
    let categorie = c.rate_category.map(str::trim).filter(|s| !s.is_empty());
    // Sans casse : la base compare les catégories en `utf8mb4_unicode_ci`, si bien
    // que « Exempt » y désigne `exempt` (revue de code P1, H-1). Les variantes
    // accentuées se règlent côté API, sur la graphie canonique relue en base.
    if categorie.is_some_and(est_categorie_refusee) {
        return Err(VatCodeRuleError::ExemptCategory);
    }
    let exigee = categorie_exigee(c.kind, c.form_box);
    match (exigee, categorie) {
        (Some(true), None) => return Err(VatCodeRuleError::RateCategoryRequired),
        // Revue de code P3 (LOW-4) : chiffre absent, catégorie posée, pour un genre
        // dont d'autres chiffres exigent la catégorie (l'achat : 400, 405) — c'est
        // le chiffre qui manque, non la catégorie qui est de trop.
        (Some(false), Some(_))
            if c.form_box.is_none()
                && c.kind
                    .form_boxes()
                    .iter()
                    .any(|b| categorie_exigee(c.kind, Some(*b)) == Some(true)) =>
        {
            return Err(VatCodeRuleError::FormBoxRequired(c.kind));
        }
        (Some(false), Some(_)) => return Err(VatCodeRuleError::RateCategoryForbidden),
        _ => {}
    }
    if c.methods.is_empty() {
        return Err(VatCodeRuleError::NoMethod);
    }
    if c.deductible_pct < Decimal::ZERO || c.deductible_pct > dec!(100) {
        return Err(VatCodeRuleError::DeductibleOutOfRange);
    }
    // Une part déductible ne se scinde que sur une TVA : genre qui déduit, et code
    // à catégorie exigée — pas l'achat sans impôt préalable (revue de code P3,
    // LOW-4).
    if c.deductible_pct != dec!(100)
        && !(matches!(c.kind, VatCodeKind::Purchase | VatCodeKind::Acquisition)
            && exigee == Some(true))
    {
        return Err(VatCodeRuleError::DeductibleNotAllowed);
    }
    // Story 85-6b1 (AC-1, C-6b-4) — l'attribut d'autoliquidation : une vente sans
    // catégorie (aucune TVA suisse) aux chiffres 220 ou 221, lus par leurs
    // constantes, jamais par un nom de code. La condition de catégorie est
    // **redondante** avec `RateCategoryForbidden` (une vente 220/221 à catégorie est
    // refusée plus haut, `categorie_exigee`) : gardée en défense si cette table
    // change ; aucune mutation ne peut la faire rougir aujourd'hui.
    if c.reverse_charge
        && !(c.kind == VatCodeKind::Sale
            && categorie.is_none()
            && matches!(
                c.form_box,
                Some(super::vat_form::CHIFFRE_EXONEREES | super::vat_form::CHIFFRE_A_L_ETRANGER)
            ))
    {
        return Err(VatCodeRuleError::ReverseChargeNotAllowed);
    }
    // Story 86-1b (AC-2) — le code d'activité, **après** toutes les règles
    // précédentes : un code qui viole une règle ancienne rend le refus ancien.
    let imposable = vente_imposable(c.kind, c.form_box);
    if c.activity && !imposable {
        return Err(VatCodeRuleError::ActivityNotTaxableSale);
    }
    if c.activity && c.methods.effective {
        return Err(VatCodeRuleError::ActivityMethods);
    }
    // Règle pure : la tolérance d'un code déjà dans ce cas, et l'exemption d'un
    // code d'une autre juridiction que `CH` (C-1-11, C-1-16), sont celles de la
    // route.
    if !c.activity && imposable && (c.methods.net_tax_rate || c.methods.flat_rate) {
        return Err(VatCodeRuleError::ActivityRequired);
    }
    Ok(())
}

/// Story 86-1b (AC-2) — une activité ne se pose que sur un code de juridiction
/// `CH` : la TDFN et le taux forfaitaire se décomptent au formulaire suisse
/// (`ActivityNotSwiss` sinon). Contrôlé par la route, `VatCodeRules` ne portant
/// pas la juridiction.
pub fn activite_admise(juridiction: Juridiction) -> Result<(), VatCodeRuleError> {
    if juridiction == Juridiction::CH {
        Ok(())
    } else {
        Err(VatCodeRuleError::ActivityNotSwiss)
    }
}

/// Un code du jeu suisse (AC-6 ; Story 81-1c, AC-8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeDuJeu {
    /// Code court, lisible et stable (`TVA`, `IPI`…), en lettres majuscules.
    pub code: &'static str,
    /// Clé i18n du nom clair (`vat-code-std-<code en minuscules>`).
    pub label_key: &'static str,
    /// Clé i18n de la description (`vat-code-std-<code en minuscules>-description`,
    /// choix C-1c-19).
    pub description_key: &'static str,
    /// Genre.
    pub kind: VatCodeKind,
    /// Chiffre du formulaire.
    pub form_box: Option<u16>,
    /// Catégorie de taux.
    pub rate_category: Option<&'static str>,
    /// Méthodes de validité.
    pub methods: MethodSet,
    /// Attribut d'autoliquidation par le preneur (Story 85-6b1, AC-2).
    pub reverse_charge: bool,
}

impl CodeDuJeu {
    /// Les règles de ce code, part déductible 100 (AC-6).
    pub fn rules(&self) -> VatCodeRules<'static> {
        VatCodeRules {
            kind: self.kind,
            form_box: self.form_box,
            rate_category: self.rate_category,
            methods: self.methods,
            deductible_pct: dec!(100),
            reverse_charge: self.reverse_charge,
            activity: false,
        }
    }
}

/// Un code du jeu **sans** l'attribut d'autoliquidation (tous sauf un).
const fn c(
    code: &'static str,
    label_key: &'static str,
    description_key: &'static str,
    kind: VatCodeKind,
    form_box: Option<u16>,
    rate_category: Option<&'static str>,
    methods: MethodSet,
) -> CodeDuJeu {
    CodeDuJeu {
        code,
        label_key,
        description_key,
        kind,
        form_box,
        rate_category,
        methods,
        reverse_charge: false,
    }
}

/// Story 85-6b1 (AC-2) — un code du jeu **avec** l'attribut d'autoliquidation :
/// aucun appelant n'écrit le booléen à la main.
const fn c_autoliquidation(
    code: &'static str,
    label_key: &'static str,
    description_key: &'static str,
    kind: VatCodeKind,
    form_box: Option<u16>,
    methods: MethodSet,
) -> CodeDuJeu {
    CodeDuJeu {
        code,
        label_key,
        description_key,
        kind,
        form_box,
        rate_category: None,
        methods,
        reverse_charge: true,
    }
}

use VatCodeKind as K;
const EFF: MethodSet = MethodSet::EFFECTIVE;
const TOUTES: MethodSet = MethodSet::ALL;

/// Le jeu suisse définitif : **trente et un** codes lisibles et stables (Story 81-1c,
/// AC-8, liste arrêtée ; choix C-1c-17 ; Story 83-4a, AC-13 : deux familles
/// d'acquisitions ; Story 85-7a, C-0-17 : l'achat sans impôt préalable ; Story
/// 85-6b1 : les services à un assujetti de l'UE, avec autoliquidation). Le nom d'un code ne porte plus de chiffre : le chiffre du
/// formulaire est **fixe** (`form_box` posé) ou **déduit** du taux à la date
/// (`TVA*` ; la dette des `APSETR*`, dont le `form_box` est le chiffre de la
/// déduction ; `vat_chiffres`). Les méthodes « les trois »
/// relèvent d'une lecture du droit à confirmer (questions Q-1-2, Q-1c-2, Q-1c-6) ;
/// ce sont des données, modifiables par l'utilisateur.
pub const JEU_SUISSE: &[CodeDuJeu] = &[
    // Ventes imposables (chiffre déduit du taux).
    c(
        "TVA",
        "vat-code-std-tva",
        "vat-code-std-tva-description",
        K::Sale,
        None,
        Some("normal"),
        EFF,
    ),
    c(
        "TVARED",
        "vat-code-std-tvared",
        "vat-code-std-tvared-description",
        K::Sale,
        None,
        Some("reduced"),
        EFF,
    ),
    c(
        "TVAHEB",
        "vat-code-std-tvaheb",
        "vat-code-std-tvaheb-description",
        K::Sale,
        None,
        Some("special"),
        EFF,
    ),
    c(
        "OPTION",
        "vat-code-std-option",
        "vat-code-std-option-description",
        K::Sale,
        Some(205),
        Some("normal"),
        // Story 86-4c (AC-17) : l'option n'est pas possible sous la TDFN (art. 77
        // al. 3 OTVA) ni sous le taux forfaitaire (art. 97 al. 3 OTVA) —
        // méthode effective seule, non par réglage.
        EFF,
    ),
    // Diminutions de la contre-prestation.
    c(
        "DIMCP",
        "vat-code-std-dimcp",
        "vat-code-std-dimcp-description",
        K::Sale,
        Some(235),
        Some("normal"),
        EFF,
    ),
    c(
        "DIMCPRED",
        "vat-code-std-dimcpred",
        "vat-code-std-dimcpred-description",
        K::Sale,
        Some(235),
        Some("reduced"),
        EFF,
    ),
    c(
        "DIMCPHEB",
        "vat-code-std-dimcpheb",
        "vat-code-std-dimcpheb-description",
        K::Sale,
        Some(235),
        Some("special"),
        EFF,
    ),
    // Ventes non soumises.
    c(
        "EXPORT",
        "vat-code-std-export",
        "vat-code-std-export-description",
        K::Sale,
        Some(220),
        None,
        TOUTES,
    ),
    c(
        "EXONERE",
        "vat-code-std-exonere",
        "vat-code-std-exonere-description",
        K::Sale,
        Some(220),
        None,
        TOUTES,
    ),
    c(
        "PSETR",
        "vat-code-std-psetr",
        "vat-code-std-psetr-description",
        K::Sale,
        Some(221),
        None,
        TOUTES,
    ),
    // Story 85-6b1 (AC-2, C-6b-3) : les services à un assujetti de l'UE, au
    // chiffre 221 — seul code du jeu qui **propose** la mention d'autoliquidation.
    c_autoliquidation(
        "PSETRUE",
        "vat-code-std-psetrue",
        "vat-code-std-psetrue-description",
        K::Sale,
        Some(221),
        TOUTES,
    ),
    c(
        "TRANSF",
        "vat-code-std-transf",
        "vat-code-std-transf-description",
        K::Sale,
        Some(225),
        None,
        TOUTES,
    ),
    c(
        "EXCLU",
        "vat-code-std-exclu",
        "vat-code-std-exclu-description",
        K::Sale,
        Some(230),
        None,
        TOUTES,
    ),
    c(
        "DIVERS",
        "vat-code-std-divers",
        "vat-code-std-divers-description",
        K::Sale,
        Some(280),
        None,
        TOUTES,
    ),
    // Impôt sur les acquisitions : deux familles (Story 83-4a, AC-13, décision
    // Q-1-4) ; `form_box` = chiffre de la déduction, la dette se déduit du taux.
    c(
        "APSETRM",
        "vat-code-std-apsetrm",
        "vat-code-std-apsetrm-description",
        K::Acquisition,
        Some(400),
        Some("normal"),
        TOUTES,
    ),
    c(
        "APSETRMRED",
        "vat-code-std-apsetrmred",
        "vat-code-std-apsetrmred-description",
        K::Acquisition,
        Some(400),
        Some("reduced"),
        TOUTES,
    ),
    c(
        "APSETRI",
        "vat-code-std-apsetri",
        "vat-code-std-apsetri-description",
        K::Acquisition,
        Some(405),
        Some("normal"),
        TOUTES,
    ),
    c(
        "APSETRIRED",
        "vat-code-std-apsetrired",
        "vat-code-std-apsetrired-description",
        K::Acquisition,
        Some(405),
        Some("reduced"),
        TOUTES,
    ),
    // Impôt préalable.
    c(
        "IPM",
        "vat-code-std-ipm",
        "vat-code-std-ipm-description",
        K::Purchase,
        Some(400),
        Some("normal"),
        EFF,
    ),
    c(
        "IPMRED",
        "vat-code-std-ipmred",
        "vat-code-std-ipmred-description",
        K::Purchase,
        Some(400),
        Some("reduced"),
        EFF,
    ),
    c(
        "IPMHEB",
        "vat-code-std-ipmheb",
        "vat-code-std-ipmheb-description",
        K::Purchase,
        Some(400),
        Some("special"),
        EFF,
    ),
    c(
        "IPI",
        "vat-code-std-ipi",
        "vat-code-std-ipi-description",
        K::Purchase,
        Some(405),
        Some("normal"),
        EFF,
    ),
    c(
        "IPIRED",
        "vat-code-std-ipired",
        "vat-code-std-ipired-description",
        K::Purchase,
        Some(405),
        Some("reduced"),
        EFF,
    ),
    c(
        "IPIHEB",
        "vat-code-std-ipiheb",
        "vat-code-std-ipiheb-description",
        K::Purchase,
        Some(405),
        Some("special"),
        EFF,
    ),
    // Story 85-7a (registre C-0-17, décision du mainteneur) : l'achat **sans
    // impôt préalable** — aucune TVA, aucune base déclarée, aucun chiffre ; il
    // code sciemment une ligne d'achat sans TVA d'une année servie.
    c(
        "SANSIP",
        "vat-code-std-sansip",
        "vat-code-std-sansip-description",
        K::Purchase,
        None,
        None,
        TOUTES,
    ),
    // Corrections de l'impôt préalable.
    c(
        "DEGR",
        "vat-code-std-degr",
        "vat-code-std-degr-description",
        K::Correction,
        Some(410),
        None,
        EFF,
    ),
    c(
        "COR",
        "vat-code-std-cor",
        "vat-code-std-cor-description",
        K::Correction,
        Some(415),
        Some("normal"),
        TOUTES,
    ),
    c(
        "CORRED",
        "vat-code-std-corred",
        "vat-code-std-corred-description",
        K::Correction,
        Some(415),
        Some("reduced"),
        TOUTES,
    ),
    c(
        "REDDED",
        "vat-code-std-redded",
        "vat-code-std-redded-description",
        K::Correction,
        Some(420),
        None,
        EFF,
    ),
    // Hors contre-prestation.
    c(
        "SUBV",
        "vat-code-std-subv",
        "vat-code-std-subv-description",
        K::Outside,
        Some(900),
        None,
        TOUTES,
    ),
    c(
        "DONS",
        "vat-code-std-dons",
        "vat-code-std-dons-description",
        K::Outside,
        Some(910),
        None,
        TOUTES,
    ),
];

/// Les codes **retirés** du jeu (Story 83-4a, AC-14) : `(ancien, remplaçant)`.
/// Données du catalogue, comme [`JEU_SUISSE`] : la logique ne lit jamais ces
/// noms. L'installation du jeu (`install_swiss_set_in_tx`) pose sur l'ancien
/// code présent **dans la forme qu'installait la Story 81-1c** (genre
/// `acquisition`, aucun chiffre) le chiffre de déduction de son remplaçant, et le
/// désactive ; ses lignes restent intactes et lisibles.
pub const CODES_RETIRES_DU_JEU: &[(&str, &str)] =
    &[("APSETR", "APSETRM"), ("APSETRRED", "APSETRMRED")];

/// Les chiffres **fixes** du formulaire que le jeu doit couvrir (Story 81-1c,
/// AC-8) : ceux du § 1.1 de la conception, sauf 200 (total que le rapport
/// calcule), plus 235. Les chiffres **dérivés** (302 / 303, 312 / 313, 342 / 343,
/// 382 / 383) sont couverts à toute date d'une version par les codes à chiffre
/// déduit (test `jeu_suisse_couvre_les_chiffres_derives`).
pub const CHIFFRES_COUVERTS: &[u16] = &[
    205, 220, 221, 225, 230, 235, 280, 400, 405, 410, 415, 420, 900, 910,
];

/// Un taux daté installé avec le jeu (AC-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TauxDuJeu {
    /// Catégorie (`normal`, `special`, `reduced`, `exempt`).
    pub category: &'static str,
    /// Clé i18n du libellé.
    pub label_key: &'static str,
    /// Taux en centièmes de pour-cent (770 = 7,70 %).
    pub rate_centiemes: i64,
    /// Début de validité, inclus (`AAAA-MM-JJ`).
    pub valid_from: &'static str,
    /// Fin de validité, exclue (`AAAA-MM-JJ`).
    pub valid_to: &'static str,
}

impl TauxDuJeu {
    /// Le taux en pour-cent, à deux décimales.
    pub fn rate(&self) -> Decimal {
        Decimal::new(self.rate_centiemes, 2)
    }

    /// Début de validité.
    pub fn valid_from_date(&self) -> chrono::NaiveDate {
        chrono::NaiveDate::parse_from_str(self.valid_from, "%Y-%m-%d")
            .expect("date de TAUX_SUISSES_2018_2023 bien formée (test)")
    }

    /// Fin de validité (exclue).
    pub fn valid_to_date(&self) -> chrono::NaiveDate {
        chrono::NaiveDate::parse_from_str(self.valid_to, "%Y-%m-%d")
            .expect("date de TAUX_SUISSES_2018_2023 bien formée (test)")
    }
}

/// Les taux du 2018-01-01 (inclus) au 2024-01-01 (exclu), dans l'ordre de
/// `DEFAULT_SWISS_RATES` (AC-7, choix C-1-16 et C-1-23).
pub const TAUX_SUISSES_2018_2023: &[TauxDuJeu] = &[
    TauxDuJeu {
        category: "normal",
        label_key: "product-vat-normal-2018",
        rate_centiemes: 770,
        valid_from: "2018-01-01",
        valid_to: "2024-01-01",
    },
    TauxDuJeu {
        category: "special",
        label_key: "product-vat-special-2018",
        rate_centiemes: 370,
        valid_from: "2018-01-01",
        valid_to: "2024-01-01",
    },
    TauxDuJeu {
        category: "reduced",
        label_key: "product-vat-reduced-2018",
        rate_centiemes: 250,
        valid_from: "2018-01-01",
        valid_to: "2024-01-01",
    },
    TauxDuJeu {
        category: "exempt",
        label_key: "product-vat-exempt",
        rate_centiemes: 0,
        valid_from: "2018-01-01",
        valid_to: "2024-01-01",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn r(
        kind: VatCodeKind,
        form_box: Option<u16>,
        rate_category: Option<&'static str>,
    ) -> VatCodeRules<'static> {
        VatCodeRules {
            kind,
            form_box,
            rate_category,
            methods: MethodSet::EFFECTIVE,
            deductible_pct: dec!(100),
            reverse_charge: false,
            activity: false,
        }
    }

    /// Story 85-6b1 (AC-1, AC-17, M8) — l'attribut d'autoliquidation n'est admis
    /// que sur une vente sans catégorie aux chiffres 220 et 221 ; tout autre code le
    /// refuse, champ `reverseCharge`.
    #[test]
    fn attribut_d_autoliquidation_admis_seulement_aux_ventes_220_et_221() {
        let avec = |kind, fb, cat| VatCodeRules {
            reverse_charge: true,
            ..r(kind, fb, cat)
        };
        for fb in [220, 221] {
            assert_eq!(
                valider_code(&avec(VatCodeKind::Sale, Some(fb), None)),
                Ok(())
            );
        }
        let refuses: &[(VatCodeKind, Option<u16>, Option<&'static str>)] = &[
            (VatCodeKind::Sale, None, Some("normal")),
            (VatCodeKind::Sale, Some(205), Some("normal")),
            (VatCodeKind::Sale, Some(225), None),
            (VatCodeKind::Sale, Some(230), None),
            (VatCodeKind::Sale, Some(235), Some("normal")),
            (VatCodeKind::Sale, Some(280), None),
            (VatCodeKind::Purchase, Some(400), Some("normal")),
            (VatCodeKind::Purchase, None, None),
            (VatCodeKind::Acquisition, Some(400), Some("normal")),
            (VatCodeKind::Outside, Some(900), None),
            (VatCodeKind::Correction, Some(410), None),
        ];
        for (kind, fb, cat) in refuses {
            // Sans l'attribut, le code est valide : seul l'attribut le refuse.
            assert_eq!(valider_code(&r(*kind, *fb, *cat)), Ok(()), "{kind} {fb:?}");
            let e = valider_code(&avec(*kind, *fb, *cat)).unwrap_err();
            assert_eq!(
                e,
                VatCodeRuleError::ReverseChargeNotAllowed,
                "{kind} {fb:?}"
            );
            assert_eq!(e.champ(), "reverseCharge");
        }
    }

    /// Story 85-6b1 (AC-2) — exactement un code du jeu porte l'attribut, reconnu par
    /// ses attributs (vente, 221, sans catégorie), placé juste après `PSETR`.
    #[test]
    fn jeu_suisse_un_seul_code_a_l_autoliquidation() {
        let avec: Vec<&CodeDuJeu> = JEU_SUISSE.iter().filter(|c| c.reverse_charge).collect();
        assert_eq!(avec.len(), 1);
        let c = avec[0];
        assert_eq!(
            (c.kind, c.form_box, c.rate_category),
            (VatCodeKind::Sale, Some(221), None)
        );
        assert_eq!(c.methods, MethodSet::ALL);
        let i = JEU_SUISSE.iter().position(|x| x.reverse_charge).unwrap();
        let precedent = &JEU_SUISSE[i - 1];
        assert_eq!(
            (precedent.kind, precedent.form_box, precedent.reverse_charge),
            (VatCodeKind::Sale, Some(221), false)
        );
    }

    #[test]
    fn enumerations_aller_retour() {
        for k in VatCodeKind::ALL {
            assert_eq!(k.as_str().parse::<VatCodeKind>().unwrap(), k);
        }
        for m in VatMethod::ALL {
            assert_eq!(m.as_str().parse::<VatMethod>().unwrap(), m);
        }
        assert!("Sale".parse::<VatCodeKind>().is_err());
        assert!("tdfn".parse::<VatMethod>().is_err());
        let noms: Vec<_> = VatCodeKind::ALL.iter().map(|k| k.as_str()).collect();
        assert_eq!(
            noms,
            ["sale", "purchase", "acquisition", "outside", "correction"]
        );
        let noms: Vec<_> = VatMethod::ALL.iter().map(|m| m.as_str()).collect();
        assert_eq!(noms, ["effective", "net_tax_rate", "flat_rate"]);
    }

    /// Story 86-4c (AC-1, test 1, mutation M3) — **le** prédicat « vente
    /// imposable » : genre `sale` et aucun chiffre du formulaire.
    #[test]
    fn vente_imposable_genre_sale_sans_chiffre() {
        assert!(vente_imposable(K::Sale, None));
        assert!(!vente_imposable(K::Sale, Some(220)));
        assert!(!vente_imposable(K::Sale, Some(205)));
        assert!(!vente_imposable(K::Purchase, None));
        assert!(!vente_imposable(K::Outside, None));
    }

    /// Story 86-4c (AC-7, revue de code P1, LOW-3) — la vente à catégorie : le
    /// chiffre n'est pas filtré (option, diminution) ; sans catégorie, non.
    #[test]
    fn vente_a_categorie_lit_le_genre_et_la_categorie() {
        assert!(vente_a_categorie(K::Sale, Some("normal")));
        assert!(vente_a_categorie(K::Sale, Some("reduced")));
        assert!(!vente_a_categorie(K::Sale, None));
        assert!(!vente_a_categorie(K::Purchase, Some("normal")));
        assert!(!vente_a_categorie(K::Correction, Some("normal")));
    }

    // Une ligne du tableau de l'AC-4 par test.
    #[test]
    fn vente_imposable_sans_chiffre_exige_une_categorie() {
        assert_eq!(valider_code(&r(K::Sale, None, Some("normal"))), Ok(()));
        assert_eq!(
            valider_code(&r(K::Sale, None, None)),
            Err(VatCodeRuleError::RateCategoryRequired)
        );
    }

    #[test]
    fn vente_205_exige_une_categorie() {
        assert_eq!(valider_code(&r(K::Sale, Some(205), Some("normal"))), Ok(()));
        assert_eq!(
            valider_code(&r(K::Sale, Some(205), None)),
            Err(VatCodeRuleError::RateCategoryRequired)
        );
    }

    #[test]
    fn vente_sans_taux_interdit_la_categorie() {
        for fb in [220, 221, 225, 230, 280] {
            assert_eq!(valider_code(&r(K::Sale, Some(fb), None)), Ok(()), "{fb}");
            assert_eq!(
                valider_code(&r(K::Sale, Some(fb), Some("normal"))),
                Err(VatCodeRuleError::RateCategoryForbidden),
                "{fb}"
            );
        }
    }

    /// Story 81-6 (AC-1) — le chiffre 200 est le total des contre-prestations que le
    /// décompte calcule, le chiffre d'aucun code : refusé, avec ou sans catégorie.
    #[test]
    fn vente_200_refusee() {
        for cat in [None, Some("normal")] {
            assert_eq!(
                valider_code(&r(K::Sale, Some(200), cat)),
                Err(VatCodeRuleError::FormBoxNotAllowed {
                    kind: K::Sale,
                    form_box: 200
                }),
                "{cat:?}"
            );
        }
    }

    /// Story 81-6 (AC-1) — la réunion des chiffres fixes des cinq genres égale
    /// `CHIFFRES_COUVERTS` : un chiffre admis sans être couvert par le jeu (200
    /// jusqu'à la Story 81-6), ou l'inverse, rougit.
    #[test]
    fn form_boxes_reunis_egalent_chiffres_couverts() {
        let admis: BTreeSet<u16> = VatCodeKind::ALL
            .iter()
            .flat_map(|k| k.form_boxes().iter().copied())
            .collect();
        let couverts: BTreeSet<u16> = CHIFFRES_COUVERTS.iter().copied().collect();
        assert_eq!(admis, couverts);
    }

    #[test]
    fn impot_prealable_exige_une_categorie() {
        for fb in [400, 405] {
            assert_eq!(
                valider_code(&r(K::Purchase, Some(fb), Some("reduced"))),
                Ok(())
            );
            assert_eq!(
                valider_code(&r(K::Purchase, Some(fb), None)),
                Err(VatCodeRuleError::RateCategoryRequired)
            );
        }
    }

    // Story 83-4a (AC-12) — réécrit : le chiffre d'une acquisition est celui de
    // sa déduction (400 ou 405), obligatoire ; la catégorie reste exigée.
    #[test]
    fn acquisition_exige_une_categorie() {
        for fb in [400, 405] {
            assert_eq!(
                valider_code(&r(K::Acquisition, Some(fb), Some("normal"))),
                Ok(())
            );
            assert_eq!(
                valider_code(&r(K::Acquisition, Some(fb), None)),
                Err(VatCodeRuleError::RateCategoryRequired)
            );
        }
    }

    #[test]
    fn acquisition_sans_chiffre_refusee() {
        assert!(!chiffre_facultatif(K::Acquisition));
        assert_eq!(K::Acquisition.form_boxes(), &[400, 405]);
        let e = valider_code(&r(K::Acquisition, None, Some("reduced"))).unwrap_err();
        assert_eq!(e, VatCodeRuleError::FormBoxRequired(K::Acquisition));
        assert_eq!(e.champ(), "formBox");
    }

    #[test]
    fn acquisition_chiffre_hors_regle_refuse() {
        for fb in [383, 382, 410] {
            let e = valider_code(&r(K::Acquisition, Some(fb), Some("normal"))).unwrap_err();
            assert_eq!(
                e,
                VatCodeRuleError::FormBoxNotAllowed {
                    kind: K::Acquisition,
                    form_box: fb
                },
                "{fb}"
            );
            assert_eq!(e.champ(), "formBox");
        }
    }

    #[test]
    fn vente_235_exige_une_categorie() {
        assert_eq!(valider_code(&r(K::Sale, Some(235), Some("normal"))), Ok(()));
        assert_eq!(
            valider_code(&r(K::Sale, Some(235), None)),
            Err(VatCodeRuleError::RateCategoryRequired)
        );
    }

    #[test]
    fn correction_415_exige_une_categorie() {
        assert_eq!(
            valider_code(&r(K::Correction, Some(415), Some("normal"))),
            Ok(())
        );
        assert_eq!(
            valider_code(&r(K::Correction, Some(415), None)),
            Err(VatCodeRuleError::RateCategoryRequired)
        );
    }

    #[test]
    fn correction_410_420_sans_categorie() {
        for fb in [410, 420] {
            assert_eq!(valider_code(&r(K::Correction, Some(fb), None)), Ok(()));
            assert_eq!(
                valider_code(&r(K::Correction, Some(fb), Some("normal"))),
                Err(VatCodeRuleError::RateCategoryForbidden)
            );
        }
    }

    #[test]
    fn genres_a_chiffre_facultatif() {
        let attendus: Vec<_> = VatCodeKind::ALL
            .into_iter()
            .filter(|k| chiffre_facultatif(*k))
            .collect();
        // Story 85-7a (C-0-17) : l'achat sans impôt préalable.
        assert_eq!(attendus, [K::Sale, K::Purchase]);
    }

    #[test]
    fn hors_champ_interdit_la_categorie() {
        for fb in [900, 910] {
            assert_eq!(valider_code(&r(K::Outside, Some(fb), None)), Ok(()));
            assert_eq!(
                valider_code(&r(K::Outside, Some(fb), Some("normal"))),
                Err(VatCodeRuleError::RateCategoryForbidden)
            );
        }
    }

    // Story 83-4a (AC-12) : un chiffre hors règle d'une acquisition est au test
    // `acquisition_chiffre_hors_regle_refuse`.
    #[test]
    fn chiffre_hors_de_son_genre_refuse() {
        let cas = [
            (K::Sale, 400),
            (K::Sale, 383),
            (K::Purchase, 220),
            (K::Purchase, 383),
            (K::Purchase, 235),
            (K::Outside, 230),
            (K::Correction, 900),
            (K::Sale, 99),
            (K::Sale, 302),
            (K::Sale, 303),
        ];
        for (kind, fb) in cas {
            assert_eq!(
                valider_code(&r(kind, Some(fb), None)),
                Err(VatCodeRuleError::FormBoxNotAllowed { kind, form_box: fb }),
                "{kind} {fb}"
            );
        }
    }

    #[test]
    fn chiffre_absent_hors_vente_refuse() {
        for kind in [K::Acquisition, K::Outside, K::Correction] {
            assert_eq!(
                valider_code(&r(kind, None, Some("normal"))),
                Err(VatCodeRuleError::FormBoxRequired(kind))
            );
        }
    }

    /// Story 85-7a (C-0-17) — l'achat sans impôt préalable : aucun chiffre, aucune
    /// catégorie ; une catégorie y est refusée.
    #[test]
    fn achat_sans_chiffre_sans_categorie() {
        assert_eq!(valider_code(&r(K::Purchase, None, None)), Ok(()));
        // Revue de code P3 (LOW-4) : la catégorie posée sans chiffre — le chiffre
        // manque (l'utilisateur voulait déduire).
        assert_eq!(
            valider_code(&r(K::Purchase, None, Some("normal"))),
            Err(VatCodeRuleError::FormBoxRequired(K::Purchase))
        );
        // La vente à 220 avec catégorie reste « catégorie de trop ».
        assert_eq!(
            valider_code(&r(K::Sale, Some(220), Some("normal"))),
            Err(VatCodeRuleError::RateCategoryForbidden)
        );
        // Aucune part à scinder sans TVA : 100 seulement.
        let mut x = r(K::Purchase, None, None);
        x.deductible_pct = dec!(50);
        assert_eq!(
            valider_code(&x),
            Err(VatCodeRuleError::DeductibleNotAllowed)
        );
        let mut y = r(K::Purchase, Some(400), Some("normal"));
        y.deductible_pct = dec!(50);
        assert_eq!(valider_code(&y), Ok(()));
        assert!(chiffre_facultatif(K::Purchase));
    }

    #[test]
    fn categorie_exempt_refusee() {
        assert_eq!(
            valider_code(&r(K::Sale, None, Some("exempt"))),
            Err(VatCodeRuleError::ExemptCategory)
        );
        assert_eq!(
            valider_code(&r(K::Sale, Some(220), Some("exempt"))),
            Err(VatCodeRuleError::ExemptCategory)
        );
        assert_eq!(VatCodeRuleError::ExemptCategory.champ(), "rateCategory");
        // Sans casse (revue de code P1, H-1) : la base tient « Exempt » pour `exempt`.
        for variante in ["Exempt", "EXEMPT", " eXeMpT "] {
            assert_eq!(
                valider_code(&r(K::Sale, None, Some(variante))),
                Err(VatCodeRuleError::ExemptCategory),
                "{variante}"
            );
        }
        assert!(est_categorie_refusee("Exempt"));
        assert!(!est_categorie_refusee("exempted"));
    }

    #[test]
    fn aucune_methode_refusee() {
        let mut c = r(K::Sale, None, Some("normal"));
        c.methods = MethodSet::default();
        assert_eq!(valider_code(&c), Err(VatCodeRuleError::NoMethod));
    }

    #[test]
    fn part_deductible_bornee_et_reservee() {
        let mut c = r(K::Purchase, Some(400), Some("normal"));
        c.deductible_pct = dec!(50);
        assert_eq!(valider_code(&c), Ok(()));
        c.deductible_pct = dec!(0);
        assert_eq!(valider_code(&c), Ok(()));
        c.deductible_pct = dec!(100.01);
        assert_eq!(
            valider_code(&c),
            Err(VatCodeRuleError::DeductibleOutOfRange)
        );
        c.deductible_pct = dec!(-1);
        assert_eq!(
            valider_code(&c),
            Err(VatCodeRuleError::DeductibleOutOfRange)
        );
        let mut a = r(K::Acquisition, Some(405), Some("normal"));
        a.deductible_pct = dec!(80);
        assert_eq!(valider_code(&a), Ok(()));
        for (kind, fb, cat) in [
            (K::Sale, None, Some("normal")),
            (K::Outside, Some(900), None),
            (K::Correction, Some(415), Some("normal")),
            (K::Correction, Some(410), None),
        ] {
            let mut x = r(kind, fb, cat);
            x.deductible_pct = dec!(50);
            assert_eq!(
                valider_code(&x),
                Err(VatCodeRuleError::DeductibleNotAllowed),
                "{kind}"
            );
        }
    }

    /// Story 86-4c (AC-17, test 8, mutation M13) — le code à option du jeu est
    /// unique et ne vaut que pour la méthode effective.
    #[test]
    fn jeu_suisse_option_en_methode_effective_seule() {
        let options: Vec<_> = JEU_SUISSE
            .iter()
            .filter(|c| {
                c.kind == VatCodeKind::Sale
                    && c.form_box == Some(super::super::vat_form::CHIFFRE_OPTION)
            })
            .collect();
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].methods, MethodSet::EFFECTIVE);
    }

    #[test]
    fn jeu_suisse_trente_et_un_codes_valides_et_uniques() {
        assert_eq!(JEU_SUISSE.len(), 31);
        let mut codes = BTreeSet::new();
        let mut cles = BTreeSet::new();
        for c in JEU_SUISSE {
            assert_eq!(valider_code(&c.rules()), Ok(()), "{}", c.code);
            assert!(codes.insert(c.code.to_lowercase()), "doublon {}", c.code);
            assert!(cles.insert(c.label_key), "clé en double {}", c.label_key);
            assert!(
                cles.insert(c.description_key),
                "clé en double {}",
                c.description_key
            );
            assert!(c.code.len() <= 16);
        }
        let ordre: Vec<_> = JEU_SUISSE.iter().map(|c| c.code).collect();
        assert_eq!(
            ordre,
            [
                "TVA",
                "TVARED",
                "TVAHEB",
                "OPTION",
                "DIMCP",
                "DIMCPRED",
                "DIMCPHEB",
                "EXPORT",
                "EXONERE",
                "PSETR",
                "PSETRUE",
                "TRANSF",
                "EXCLU",
                "DIVERS",
                "APSETRM",
                "APSETRMRED",
                "APSETRI",
                "APSETRIRED",
                "IPM",
                "IPMRED",
                "IPMHEB",
                "IPI",
                "IPIRED",
                "IPIHEB",
                "SANSIP",
                "DEGR",
                "COR",
                "CORRED",
                "REDDED",
                "SUBV",
                "DONS"
            ]
        );
    }

    #[test]
    fn jeu_suisse_aucun_code_ne_porte_de_chiffre() {
        for c in JEU_SUISSE {
            assert!(
                !c.code.is_empty() && c.code.bytes().all(|b| b.is_ascii_uppercase()),
                "{} : lettres majuscules ASCII seulement",
                c.code
            );
        }
    }

    #[test]
    fn jeu_suisse_chaque_code_a_ses_deux_cles() {
        for c in JEU_SUISSE {
            let base = format!("vat-code-std-{}", c.code.to_lowercase());
            assert_eq!(c.label_key, base, "{}", c.code);
            assert_eq!(
                c.description_key,
                format!("{base}-description"),
                "{}",
                c.code
            );
        }
    }

    #[test]
    fn jeu_suisse_couvre_les_chiffres_du_formulaire() {
        let du_jeu: BTreeSet<u16> = JEU_SUISSE.iter().filter_map(|c| c.form_box).collect();
        let attendu: BTreeSet<u16> = CHIFFRES_COUVERTS.iter().copied().collect();
        assert_eq!(du_jeu, attendu);
        assert_eq!(attendu.len(), 14);
    }

    /// AC-8 — à toute date d'une version, chacun des chiffres dérivés de cette
    /// version est rendu par au moins un code du jeu. Story 83-4a (AC-13) : un
    /// code « dont le chiffre se déduit du taux » est une vente sans chiffre, ou
    /// une acquisition quel que soit son `form_box` (chiffre de sa déduction).
    #[test]
    fn jeu_suisse_couvre_les_chiffres_derives() {
        use crate::accounting::vat_chiffres::{VERSIONS_DES_CHIFFRES, chiffre_du_code};
        for v in VERSIONS_DES_CHIFFRES {
            let mut dates = vec![v.debut()];
            if let Some(f) = v.fin() {
                dates.push(f.pred_opt().unwrap());
            }
            for date in dates {
                let rendus: BTreeSet<u16> = JEU_SUISSE
                    .iter()
                    .filter(|c| c.form_box.is_none() || c.kind == K::Acquisition)
                    .filter_map(|c| chiffre_du_code(c.kind, c.form_box, c.rate_category, date))
                    .collect();
                let attendus: BTreeSet<u16> = v.chiffres().into_iter().collect();
                assert_eq!(rendus, attendus, "version {} au {date}", v.nom);
            }
        }
    }

    #[test]
    fn jeu_suisse_les_trois_regimes_a_zero_sont_distincts() {
        // #394 : exonéré (220), exclu (230), hors champ (900/910) — sans catégorie.
        let trouve = |code: &str| JEU_SUISSE.iter().find(|c| c.code == code).unwrap();
        for (code, kind) in [
            ("EXPORT", K::Sale),
            ("EXONERE", K::Sale),
            ("EXCLU", K::Sale),
            ("SUBV", K::Outside),
            ("DONS", K::Outside),
        ] {
            let c = trouve(code);
            assert_eq!(c.kind, kind);
            assert_eq!(c.rate_category, None);
        }
        assert!(JEU_SUISSE.iter().all(|c| c.rate_category != Some("exempt")));
    }

    /// Story 83-4a (AC-13) — les deux familles d'acquisitions : chiffre de
    /// déduction et catégorie de chacune.
    #[test]
    fn jeu_suisse_deux_familles_d_acquisitions() {
        let acquisitions: Vec<_> = JEU_SUISSE
            .iter()
            .filter(|c| c.kind == K::Acquisition)
            .map(|c| (c.code, c.form_box, c.rate_category, c.methods))
            .collect();
        assert_eq!(
            acquisitions,
            [
                ("APSETRM", Some(400), Some("normal"), TOUTES),
                ("APSETRMRED", Some(400), Some("reduced"), TOUTES),
                ("APSETRI", Some(405), Some("normal"), TOUTES),
                ("APSETRIRED", Some(405), Some("reduced"), TOUTES),
            ]
        );
    }

    /// Story 83-4a (AC-14) — chaque ancien code retiré a son remplaçant dans le
    /// jeu, et n'y figure plus lui-même.
    #[test]
    fn codes_retires_ont_un_remplacant_dans_le_jeu() {
        assert_eq!(
            CODES_RETIRES_DU_JEU,
            &[("APSETR", "APSETRM"), ("APSETRRED", "APSETRMRED")]
        );
        for (ancien, remplacant) in CODES_RETIRES_DU_JEU {
            assert!(JEU_SUISSE.iter().all(|c| c.code != *ancien), "{ancien}");
            let r = JEU_SUISSE.iter().find(|c| c.code == *remplacant);
            let r = r.unwrap_or_else(|| panic!("{remplacant} absent du jeu"));
            assert_eq!(r.kind, K::Acquisition);
            assert!(r.form_box.is_some());
        }
    }

    #[test]
    fn taux_2018_2023() {
        let cats: Vec<_> = TAUX_SUISSES_2018_2023.iter().map(|t| t.category).collect();
        assert_eq!(cats, ["normal", "special", "reduced", "exempt"]);
        let taux: Vec<_> = TAUX_SUISSES_2018_2023.iter().map(|t| t.rate()).collect();
        assert_eq!(taux, [dec!(7.70), dec!(3.70), dec!(2.50), dec!(0.00)]);
        for t in TAUX_SUISSES_2018_2023 {
            assert_eq!(
                t.valid_from_date(),
                chrono::NaiveDate::from_ymd_opt(2018, 1, 1).unwrap()
            );
            assert_eq!(
                t.valid_to_date(),
                chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()
            );
        }
    }

    // --- Story 86-1b (AC-2) : le code d'activité ------------------------------

    const TDFN_FORFAIT: MethodSet = MethodSet {
        effective: false,
        net_tax_rate: true,
        flat_rate: true,
    };

    /// Une vente imposable (sans chiffre, catégorie `normal`), de méthodes `m`,
    /// avec ou sans activité.
    fn vente(m: MethodSet, activity: bool) -> VatCodeRules<'static> {
        VatCodeRules {
            methods: m,
            activity,
            ..r(VatCodeKind::Sale, None, Some("normal"))
        }
    }

    /// AC-2 — un code d'activité : vente sans chiffre, valide en TDFN ou au taux
    /// forfaitaire seulement, catégorie exigée, part 100.
    #[test]
    fn code_d_activite_admis() {
        assert_eq!(valider_code(&vente(TDFN_FORFAIT, true)), Ok(()));
        let ntr = MethodSet {
            net_tax_rate: true,
            ..MethodSet::default()
        };
        assert_eq!(valider_code(&vente(ntr, true)), Ok(()));
        let fr = MethodSet {
            flat_rate: true,
            ..MethodSet::default()
        };
        assert_eq!(valider_code(&vente(fr, true)), Ok(()));
    }

    /// AC-2.1 — une activité ailleurs que sur une vente sans chiffre :
    /// `ActivityNotTaxableSale`, champ `activityId`.
    #[test]
    fn activite_hors_vente_sans_chiffre_refusee() {
        let cas: &[(VatCodeKind, Option<u16>, Option<&'static str>)] = &[
            (VatCodeKind::Sale, Some(205), Some("normal")),
            (VatCodeKind::Sale, Some(220), None),
            (VatCodeKind::Sale, Some(221), None),
            (VatCodeKind::Purchase, Some(400), Some("normal")),
            (VatCodeKind::Purchase, None, None),
            (VatCodeKind::Outside, Some(900), None),
        ];
        for (kind, fb, cat) in cas {
            let regles = VatCodeRules {
                methods: TDFN_FORFAIT,
                activity: true,
                ..r(*kind, *fb, *cat)
            };
            let e = valider_code(&regles).unwrap_err();
            assert_eq!(e, VatCodeRuleError::ActivityNotTaxableSale, "{kind} {fb:?}");
            assert_eq!(e.champ(), "activityId");
        }
    }

    /// AC-2.2 — un code d'activité valide en `effective` : `ActivityMethods`,
    /// champ `methods`.
    #[test]
    fn activite_valide_en_effective_refusee() {
        for m in [MethodSet::EFFECTIVE, MethodSet::ALL] {
            let e = valider_code(&vente(m, true)).unwrap_err();
            assert_eq!(e, VatCodeRuleError::ActivityMethods, "{m:?}");
            assert_eq!(e.champ(), "methods");
        }
    }

    /// AC-2.3 — une vente imposable valide en TDFN ou au taux forfaitaire, sans
    /// activité : `ActivityRequired`, champ `activityId` ; valide en `effective`
    /// seule, rien ne change.
    #[test]
    fn vente_tdfn_sans_activite_refusee() {
        for m in [
            TDFN_FORFAIT,
            MethodSet::ALL,
            MethodSet {
                effective: true,
                net_tax_rate: true,
                flat_rate: false,
            },
            MethodSet {
                effective: false,
                net_tax_rate: false,
                flat_rate: true,
            },
        ] {
            let e = valider_code(&vente(m, false)).unwrap_err();
            assert_eq!(e, VatCodeRuleError::ActivityRequired, "{m:?}");
            assert_eq!(e.champ(), "activityId");
        }
        assert_eq!(valider_code(&vente(MethodSet::EFFECTIVE, false)), Ok(()));
        // Une vente à chiffre (205) valide en TDFN n'exige aucune activité.
        let option = VatCodeRules {
            methods: MethodSet::ALL,
            ..r(VatCodeKind::Sale, Some(205), Some("normal"))
        };
        assert_eq!(valider_code(&option), Ok(()));
    }

    /// AC-2.4 — catégorie exigée et part 100 : les règles existantes, pour un code
    /// d'activité.
    #[test]
    fn code_d_activite_categorie_et_part_deductible() {
        let sans_cat = VatCodeRules {
            rate_category: None,
            ..vente(TDFN_FORFAIT, true)
        };
        assert_eq!(
            valider_code(&sans_cat),
            Err(VatCodeRuleError::RateCategoryRequired)
        );
        let part = VatCodeRules {
            deductible_pct: dec!(50),
            ..vente(TDFN_FORFAIT, true)
        };
        assert_eq!(
            valider_code(&part),
            Err(VatCodeRuleError::DeductibleNotAllowed)
        );
    }

    /// AC-2 — les règles neuves viennent **après** les anciennes : un code qui
    /// viole une règle ancienne rend le refus ancien.
    #[test]
    fn regles_d_activite_apres_les_anciennes() {
        let e = valider_code(&VatCodeRules {
            methods: MethodSet::default(),
            ..vente(MethodSet::default(), true)
        })
        .unwrap_err();
        assert_eq!(e, VatCodeRuleError::NoMethod);
        let e = valider_code(&VatCodeRules {
            reverse_charge: true,
            ..vente(MethodSet::EFFECTIVE, true)
        })
        .unwrap_err();
        assert_eq!(e, VatCodeRuleError::ReverseChargeNotAllowed);
    }

    /// AC-2 — une activité ne se pose que sur un code `CH` (`ActivityNotSwiss`,
    /// champ `activityId`).
    #[test]
    fn activite_admise_en_suisse_seulement() {
        use crate::accounting::juridiction::Juridiction;
        assert_eq!(activite_admise(Juridiction::CH), Ok(()));
        let de: Juridiction = "DE".parse().unwrap();
        let e = activite_admise(de).unwrap_err();
        assert_eq!(e, VatCodeRuleError::ActivityNotSwiss);
        assert_eq!(e.champ(), "activityId");
    }

    /// AC-2 / E86-16 — les codes de l'Epic 85 (`PSETRUE` vente au chiffre 221,
    /// `SANSIP` achat sans chiffre) restent valides sans activité, et refusent une
    /// activité ; aucun code du jeu ne porte d'activité.
    #[test]
    fn jeu_suisse_sans_activite_et_ventes_a_chiffre_refusent_une_activite() {
        for c in JEU_SUISSE {
            assert!(!c.rules().activity, "{}", c.code);
            let avec = VatCodeRules {
                activity: true,
                ..c.rules()
            };
            let e = valider_code(&avec).unwrap_err();
            let sale_sans_chiffre = c.kind == VatCodeKind::Sale && c.form_box.is_none();
            if sale_sans_chiffre {
                // TVA, TVARED, TVAHEB : valides en `effective` seulement.
                assert_eq!(e, VatCodeRuleError::ActivityMethods, "{}", c.code);
            } else {
                assert_eq!(e, VatCodeRuleError::ActivityNotTaxableSale, "{}", c.code);
            }
        }
    }
}
