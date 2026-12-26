//! Les décomptes de TVA déposés (Story 84-1, Epic 84 « TVA-4 ») — domaine pur.
//!
//! Un décompte est **figé par valeur** : ses chiffres, ses réglages et ses
//! lignes comptées sont recopiés dans un instantané ([`InstantaneDecompte`],
//! persisté dans `vat_returns.figures`, et [`LigneInstantanee`], persistée dans
//! `vat_return_lines`), qui ne se réécrit jamais après le dépôt (art. 70 LTVA :
//! le décompte se reproduit depuis les livres). Une correction crée une version
//! nouvelle ; l'ancienne passe `superseded` et reste lisible (art. 72 LTVA).
//!
//! Ce module porte :
//! - les genres et statuts ([`VatReturnKind`], [`VatReturnStatus`]) et leurs
//!   transitions ([`VatReturnStatus::peut_passer_a`]) ;
//! - les règles de création d'un brouillon ([`controler_creation`]) et de
//!   réouverture ([`controler_reouverture`]), et leurs refus typés
//!   ([`RefusDecompte`], dont `as_str` est le code stable de l'API) ;
//! - l'instantané et ses deux conversions, depuis le formulaire
//!   ([`instantane_du_formulaire`]) et vers lui ([`formulaire_de_l_instantane`]).
//!
//! Les formats persistés sont **propres** et découplés de la sérialisation
//! d'API de [`FormulaireTva`] (C-1-5) : une donnée gardée dix ans ne change pas
//! avec l'API. Le champ `format` les versionne ; un format inconnu est une
//! erreur à la lecture, jamais un défaut.
//!
//! Aucun nom de code du jeu suisse n'est écrit ici : les lignes sont recopiées
//! telles que le formulaire les a comptées.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::str::FromStr;

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::accounting::vat_activities::AvertissementTauxNet;
use crate::accounting::vat_codes::{VatCodeKind, VatMethod};
use crate::accounting::vat_form::{
    AvertissementFormulaire, CodeAvertissementFormulaire, CodeDuFormulaire, Contribution,
    CorrectionDuFormulaire, EmpechementLigneNonServie, FormulaireTva, LigneDuFormulaire,
    LigneParActivite, LigneParTaux, MontantDuChiffre, OrigineLigneNonServie, PartContribution,
    PartNonDeductible, PeriodeDuFormulaire, RaisonLigneNonServie, RemedeLigneNonServie,
    TotauxDuFormulaire, VarianteVenteNonServie, chiffres_de_la_methode, est_faux, periode,
    periodes_de_l_annee, variante_simple,
};
use crate::accounting::vat_lines::VatLineRole;
use crate::accounting::vat_settings::{VatConsideration, VatPeriodicity};

// ---------------------------------------------------------------------------
// Genres et statuts (AC-5.1)
// ---------------------------------------------------------------------------

/// Le genre d'un décompte : déclaré dès la migration (aucun `CHECK` à élargir).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VatReturnKind {
    /// Le premier décompte d'une période.
    Initial,
    /// Un rectificatif, qui remplace une version rouverte de la même période.
    Correction,
    /// La concordance annuelle (période `0`).
    Annual,
}

impl VatReturnKind {
    /// Les trois genres, dans l'ordre de déclaration.
    pub const ALL: [VatReturnKind; 3] = [Self::Initial, Self::Correction, Self::Annual];

    /// Représentation persistée (`vat_returns.kind`) et JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Correction => "correction",
            Self::Annual => "annual",
        }
    }
}

impl fmt::Display for VatReturnKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VatReturnKind {
    type Err = String;

    /// Lecture à l'octet, comme le `CHECK (BINARY …)` de la base.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| format!("genre de décompte inconnu : {s}"))
    }
}

/// Le statut d'un décompte. Seul `Filed` gèle (Story 84-2) ; un `Reopened` est
/// dégelé ; un `Superseded` est remplacé par une version déposée de la même
/// période.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VatReturnStatus {
    /// Brouillon : seul statut supprimable.
    Draft,
    /// Déposé.
    Filed,
    /// Déposé puis rouvert (en vue d'un rectificatif).
    Reopened,
    /// Remplacé par un rectificatif déposé.
    Superseded,
}

impl VatReturnStatus {
    /// Les quatre statuts, dans l'ordre de déclaration.
    pub const ALL: [VatReturnStatus; 4] =
        [Self::Draft, Self::Filed, Self::Reopened, Self::Superseded];

    /// Représentation persistée (`vat_returns.status`) et JSON. Le code ne
    /// compare jamais un statut à un littéral : il passe par cette constante.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Filed => "filed",
            Self::Reopened => "reopened",
            Self::Superseded => "superseded",
        }
    }

    /// `true` pour les **quatre** transitions admises, et elles seules :
    /// `Draft → Filed` (dépôt), `Filed → Reopened` (réouverture),
    /// `Reopened → Superseded` (dépôt du rectificatif) et `Reopened → Filed`
    /// — cette dernière **seulement au dépôt d'une concordance annuelle**, qui
    /// regèle les versions encore rouvertes de l'année (C-0-16 ; écrite par la
    /// seule `mark_reopened_refiled_in_tx` de `kesh-db`).
    pub fn peut_passer_a(self, vers: VatReturnStatus) -> bool {
        use VatReturnStatus::*;
        matches!(
            (self, vers),
            (Draft, Filed) | (Filed, Reopened) | (Reopened, Superseded) | (Reopened, Filed)
        )
    }

    /// `true` pour le seul statut qu'on peut supprimer : le brouillon. La
    /// suppression n'est pas une transition.
    pub fn est_supprimable(self) -> bool {
        self == Self::Draft
    }
}

impl fmt::Display for VatReturnStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VatReturnStatus {
    type Err = String;

    /// Lecture à l'octet, comme le `CHECK (BINARY …)` de la base.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| format!("statut de décompte inconnu : {s}"))
    }
}

// ---------------------------------------------------------------------------
// Refus typés (AC-5.3, AC-5.3 bis ; C-1-17)
// ---------------------------------------------------------------------------

/// Code `VAT_RETURN_KIND_MISMATCH`.
pub const VAT_RETURN_KIND_MISMATCH: &str = "VAT_RETURN_KIND_MISMATCH";
/// Code `VAT_RETURN_ALREADY_FILED`.
pub const VAT_RETURN_ALREADY_FILED: &str = "VAT_RETURN_ALREADY_FILED";
/// Code `VAT_RETURN_NOT_CORRECTABLE`.
pub const VAT_RETURN_NOT_CORRECTABLE: &str = "VAT_RETURN_NOT_CORRECTABLE";
/// Code `VAT_RETURN_PERIOD_MISMATCH`.
pub const VAT_RETURN_PERIOD_MISMATCH: &str = "VAT_RETURN_PERIOD_MISMATCH";
/// Code `VAT_RETURN_DRAFT_EXISTS`.
pub const VAT_RETURN_DRAFT_EXISTS: &str = "VAT_RETURN_DRAFT_EXISTS";
/// Code `VAT_RETURN_IMMUTABLE`.
pub const VAT_RETURN_IMMUTABLE: &str = "VAT_RETURN_IMMUTABLE";
/// Code `VAT_RETURN_NOT_REOPENABLE`.
pub const VAT_RETURN_NOT_REOPENABLE: &str = "VAT_RETURN_NOT_REOPENABLE";
/// Code `VAT_RETURN_REOPEN_REASON_REQUIRED`.
pub const VAT_RETURN_REOPEN_REASON_REQUIRED: &str = "VAT_RETURN_REOPEN_REASON_REQUIRED";

/// Un refus de règle d'un décompte, données comprises. `as_str` rend le code
/// stable de l'API ; les routes (84-3a, 84-4a) démêlent celles dont leur fiche
/// fixe le corps, le bras générique de `kesh-api` rend les autres.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RefusDecompte {
    /// Genre incompatible avec la période (`annual` hors période 0, ou
    /// `initial`/`correction` en période 0), ou concordance attendue.
    #[error("genre de décompte incompatible avec la période")]
    GenreIncompatible,
    /// Une version a déjà été déposée (création d'un `initial` ou d'un
    /// `annual`), ou la version visée n'est plus un brouillon (dépôt).
    #[error("décompte déjà déposé (id {existing_id}, statut {status}, révision {revision})")]
    DejaDepose {
        existing_id: i64,
        status: VatReturnStatus,
        revision: i32,
    },
    /// Une correction sans version remplacée, ou dont la version remplacée
    /// n'est pas rouverte. Les données sont `None` quand aucune version
    /// remplacée n'est donnée.
    #[error("version non corrigeable (statut {status:?}, genre {kind:?}, révision {revision:?})")]
    NonCorrigeable {
        status: Option<VatReturnStatus>,
        kind: Option<VatReturnKind>,
        revision: Option<i32>,
    },
    /// La version remplacée est d'une autre année, d'une autre période ou une
    /// concordance.
    #[error("la version remplacée n'est pas de la même période")]
    PeriodeDifferente,
    /// Un brouillon existe déjà pour la période.
    #[error("un brouillon existe déjà pour la période (id {existing_id})")]
    BrouillonExistant { existing_id: i64 },
    /// Suppression d'un décompte qui n'est pas un brouillon, ou concordance non
    /// déposée là où un dépôt est attendu.
    #[error("décompte non modifiable (statut {status})")]
    Immuable { status: VatReturnStatus },
    /// Réouverture d'un décompte qui n'est pas déposé, ou d'une concordance
    /// annuelle (qui ne se corrige plus, art. 72 LTVA).
    #[error("décompte non rouvrable (statut {status}, genre {kind})")]
    NonRouvrable {
        status: VatReturnStatus,
        kind: VatReturnKind,
    },
    /// Réouverture sans motif.
    #[error("motif de réouverture requis")]
    MotifRequis,
}

impl RefusDecompte {
    /// Le code stable du refus.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::GenreIncompatible => VAT_RETURN_KIND_MISMATCH,
            Self::DejaDepose { .. } => VAT_RETURN_ALREADY_FILED,
            Self::NonCorrigeable { .. } => VAT_RETURN_NOT_CORRECTABLE,
            Self::PeriodeDifferente => VAT_RETURN_PERIOD_MISMATCH,
            Self::BrouillonExistant { .. } => VAT_RETURN_DRAFT_EXISTS,
            Self::Immuable { .. } => VAT_RETURN_IMMUTABLE,
            Self::NonRouvrable { .. } => VAT_RETURN_NOT_REOPENABLE,
            Self::MotifRequis => VAT_RETURN_REOPEN_REASON_REQUIRED,
        }
    }
}

// ---------------------------------------------------------------------------
// Règles de création et de réouverture (AC-5.3, AC-5.3 bis)
// ---------------------------------------------------------------------------

/// La version qu'un rectificatif remplace, telle que lue sous verrou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionRemplacee {
    pub id: i64,
    pub status: VatReturnStatus,
    pub kind: VatReturnKind,
    pub year: i32,
    pub period: u32,
    pub revision: i32,
}

/// La demande de création d'un brouillon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DemandeCreation {
    pub kind: VatReturnKind,
    pub year: i32,
    pub period: u32,
    /// Pour une correction, la version remplacée.
    pub remplacee: Option<VersionRemplacee>,
}

/// Une version existante de la même société, année et période.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionExistante {
    pub id: i64,
    pub status: VatReturnStatus,
    pub revision: i32,
}

/// Contrôle la création d'un brouillon et rend la `revision` à poser (1 pour
/// `Initial` et `Annual`, révision remplacée + 1 pour `Correction`).
///
/// Refus, contrôlés **dans cet ordre** (le premier qui s'applique) :
/// 1. genre incompatible avec la période ([`RefusDecompte::GenreIncompatible`]) ;
/// 2. `Initial` ou `Annual` alors qu'une version a déjà été déposée
///    ([`RefusDecompte::DejaDepose`], la version non brouillon de plus haute
///    révision) ;
/// 3. `Correction` sans version remplacée ou dont la version remplacée n'est pas
///    rouverte ([`RefusDecompte::NonCorrigeable`]) ;
/// 4. `Correction` dont la version remplacée est d'une autre année, période ou
///    une concordance ([`RefusDecompte::PeriodeDifferente`]) ;
/// 5. un brouillon existe déjà pour la période
///    ([`RefusDecompte::BrouillonExistant`]).
///
/// La fonction ne voit que la période : le refus d'une concordance tant qu'un
/// brouillon attend dans une autre période de l'année (C-0-14) est de 84-5.
pub fn controler_creation(
    demande: &DemandeCreation,
    existants: &[VersionExistante],
) -> Result<i32, RefusDecompte> {
    // 1. Genre et période.
    let annuelle = demande.period == 0;
    if (demande.kind == VatReturnKind::Annual) != annuelle {
        return Err(RefusDecompte::GenreIncompatible);
    }
    // 2. Déjà déposé.
    if matches!(demande.kind, VatReturnKind::Initial | VatReturnKind::Annual)
        && let Some(v) = existants
            .iter()
            .filter(|v| v.status != VatReturnStatus::Draft)
            .max_by_key(|v| (v.revision, v.id))
    {
        return Err(RefusDecompte::DejaDepose {
            existing_id: v.id,
            status: v.status,
            revision: v.revision,
        });
    }
    let revision = if demande.kind == VatReturnKind::Correction {
        // 3. Version remplacée rouverte.
        let r = match demande.remplacee {
            Some(r) if r.status == VatReturnStatus::Reopened => r,
            Some(r) => {
                return Err(RefusDecompte::NonCorrigeable {
                    status: Some(r.status),
                    kind: Some(r.kind),
                    revision: Some(r.revision),
                });
            }
            None => {
                return Err(RefusDecompte::NonCorrigeable {
                    status: None,
                    kind: None,
                    revision: None,
                });
            }
        };
        // 4. Même période.
        if r.year != demande.year || r.period != demande.period || r.kind == VatReturnKind::Annual {
            return Err(RefusDecompte::PeriodeDifferente);
        }
        r.revision + 1
    } else {
        1
    };
    // 5. Brouillon existant.
    if let Some(v) = existants
        .iter()
        .find(|v| v.status == VatReturnStatus::Draft)
    {
        return Err(RefusDecompte::BrouillonExistant { existing_id: v.id });
    }
    Ok(revision)
}

/// Contrôle la réouverture : seul un décompte `Filed` de genre `Initial` ou
/// `Correction` se rouvre ; une concordance annuelle ne se corrige plus
/// (conception § 4, art. 72 LTVA). Le refus ne porte pas de `reason` : 84-4a la
/// calcule depuis le statut et le genre.
pub fn controler_reouverture(
    status: VatReturnStatus,
    kind: VatReturnKind,
) -> Result<(), RefusDecompte> {
    if status != VatReturnStatus::Filed || kind == VatReturnKind::Annual {
        return Err(RefusDecompte::NonRouvrable { status, kind });
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Instantané (AC-5.4)
// ---------------------------------------------------------------------------

/// Le format courant de l'instantané persisté.
pub const FORMAT_INSTANTANE: u32 = 1;

/// Sérialise une énumération par son `Display`, la relit par son `FromStr` :
/// une valeur inconnue est une erreur de lecture, jamais un défaut.
mod par_texte {
    use super::*;

    pub fn serialize<T: fmt::Display, S: Serializer>(v: &T, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(v)
    }

    pub fn deserialize<'de, T, D>(d: D) -> Result<T, D::Error>
    where
        T: FromStr,
        T::Err: fmt::Display,
        D: Deserializer<'de>,
    {
        let s = String::deserialize(d)?;
        s.parse().map_err(D::Error::custom)
    }
}

/// Le rôle d'une ligne par sa valeur persistée (`base`, `tax`, …) : la
/// sérialisation dérivée de [`VatLineRole`] rend le nom de la variante.
mod role_par_texte {
    use super::*;

    pub fn serialize<S: Serializer>(v: &VatLineRole, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(v.as_str())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<VatLineRole, D::Error> {
        let s = String::deserialize(d)?;
        s.parse().map_err(D::Error::custom)
    }
}

/// Lecture du champ `format` : seul [`FORMAT_INSTANTANE`] est connu.
fn format_connu<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    let f = u32::deserialize(d)?;
    if f == FORMAT_INSTANTANE {
        Ok(f)
    } else {
        Err(D::Error::custom(format!(
            "format d'instantané inconnu : {f}"
        )))
    }
}

/// L'en-tête figé du XML, calculé par 84-3a à la création du brouillon et
/// **stocké seulement** ici : le XML de l'instantané est ainsi déterministe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnteteFige {
    /// L'UID tel qu'écrit dans le XML.
    pub uid: String,
    /// Le nom de la société.
    pub organisation_name: String,
    /// L'instant de génération, en secondes Unix UTC.
    pub generation_time: i64,
    /// La version du binaire qui a généré le XML.
    pub product_version: String,
    /// Le texte facultatif du chiffre 280.
    #[serde(default)]
    pub text280: Option<String>,
}

/// La période de l'instantané (mêmes noms que la liste des périodes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodeInstantanee {
    pub year: i32,
    pub number: u32,
    #[serde(with = "par_texte")]
    pub periodicity: VatPeriodicity,
    pub calendar_from: NaiveDate,
    pub calendar_till: NaiveDate,
    pub from: Option<NaiveDate>,
    pub till: Option<NaiveDate>,
    pub provisional: bool,
}

/// Un chiffre et son montant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChiffreInstantane {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub amount: Decimal,
}

/// Une ligne par (chiffre, taux, catégorie).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParTauxInstantane {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub category: String,
    pub rate: Decimal,
    pub base: Decimal,
    pub tax: Decimal,
}

/// Les totaux.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotauxInstantanes {
    pub tax_due: Decimal,
    pub input_tax: Decimal,
    pub payable: Decimal,
    pub payable_rounded: Decimal,
    pub acquisition_base: Decimal,
    pub acquisition_tax: Decimal,
}

/// Un avertissement du formulaire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvertissementInstantane {
    #[serde(with = "par_texte")]
    pub code: CodeAvertissementFormulaire,
    #[serde(default)]
    pub line_id: Option<i64>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub date: Option<NaiveDate>,
    #[serde(rename = "box", default)]
    pub chiffre: Option<u16>,
    #[serde(default)]
    pub expected: Option<String>,
    #[serde(default)]
    pub found: Option<String>,
    /// Story 86-5a1 (AC-18, C-5a-9) — l'activité TDFN des avertissements de taux
    /// net ; additif.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_id: Option<i64>,
    /// Story 86-9 (C-9-19) — raison, variante et origine d'une ligne non
    /// servie ; additifs (omis, un instantané d'avant se relit et se réécrit à
    /// l'octet).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<RaisonLigneNonServie>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<VarianteVenteNonServie>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<OrigineLigneNonServie>,
    /// Story 86-9 (revue P1 du point bloquant) — geste, écriture, montant et
    /// confirmation d'une ligne non servie ; additifs, omis de même.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remedy: Option<RemedeLigneNonServie>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_number: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<Decimal>,
    /// Story 86-9 (revue Pt2p2, M3) — l'effet d'une vente non comptée sur le chiffre
    /// d'affaires déclaré, et ce qui empêchait de la corriger ; additifs, omis de même.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turnover_gap: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub obstacles: Vec<EmpechementLigneNonServie>,
    #[serde(default, skip_serializing_if = "est_faux")]
    pub confirmation_required: bool,
    pub blocking: bool,
}

/// L'avertissement gardé, champ par champ : un champ neuf du calcul qui n'est pas
/// recopié ici ne compile pas.
impl From<&AvertissementFormulaire> for AvertissementInstantane {
    fn from(w: &AvertissementFormulaire) -> Self {
        let AvertissementFormulaire {
            code,
            line_id,
            category,
            date,
            chiffre,
            expected,
            found,
            activity_id,
            reason,
            variant,
            origin,
            remedy,
            entry_id,
            entry_number,
            amount,
            turnover_gap,
            obstacles,
            confirmation_required,
            blocking,
        } = w;
        Self {
            code: *code,
            line_id: *line_id,
            category: category.clone(),
            date: *date,
            chiffre: *chiffre,
            expected: expected.clone(),
            found: found.clone(),
            activity_id: *activity_id,
            reason: *reason,
            variant: *variant,
            origin: *origin,
            remedy: *remedy,
            entry_id: *entry_id,
            entry_number: *entry_number,
            amount: *amount,
            turnover_gap: *turnover_gap,
            obstacles: obstacles.clone(),
            confirmation_required: *confirmation_required,
            blocking: *blocking,
        }
    }
}

/// Story 86-5a1 (AC-18) — une ligne par activité TDFN de l'instantané, **par
/// valeur** (identifiant, numéro et libellé de l'activité, taux, `ownRate`) :
/// `rate`, `ownRate` et `tax` facultatifs (`null` quand aucun taux de l'année
/// n'est de la méthode, comme au formulaire ; C-5a-27).
///
/// **Invariant** (Story 86-5a2) : `tax` est `Some` si et seulement si `rate`
/// l'est — une ligne qui porte un taux porte toujours son impôt. Le delta et la
/// somme de la concordance annuelle lisent cet impôt figé ; leur
/// `unwrap_or_default` ne vaut que pour les lignes sans taux.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParActiviteInstantane {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub activity_id: i64,
    pub activity_number: String,
    pub label: String,
    #[serde(default)]
    pub rate: Option<Decimal>,
    #[serde(default)]
    pub own_rate: Option<bool>,
    pub base: Decimal,
    #[serde(default)]
    pub tax: Option<Decimal>,
}

/// Une correction de l'impôt préalable (Story 83-4a).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CorrectionInstantanee {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub vat_code_id: i64,
    pub vat_code: String,
    pub reason: String,
    pub amount: Decimal,
}

/// La part non déductible d'un code à un taux (Story 83-4a, pour information).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NonDeductibleInstantane {
    pub vat_code_id: i64,
    pub vat_code: String,
    #[serde(with = "par_texte")]
    pub kind: VatCodeKind,
    #[serde(rename = "box")]
    pub chiffre: Option<u16>,
    pub category: Option<String>,
    pub rate: Option<Decimal>,
    pub deductible_pct: Decimal,
    pub base: Decimal,
    pub expected_tax: Option<Decimal>,
    pub expected_deductible: Option<Decimal>,
    pub expected_non_deductible: Option<Decimal>,
    pub deducted_tax: Decimal,
}

/// L'instantané d'un décompte, persisté dans `vat_returns.figures` (format
/// propre, C-1-5). Tous les montants en chaînes décimales (`serde-str`).
///
/// Pas de `deny_unknown_fields` : un champ ajouté au `format` 1 avant la
/// publication (84-3a, 84-5 : `annual`) est une `Option` à `#[serde(default)]`,
/// afin qu'un instantané écrit sans lui se relise ; `header` est le seul champ
/// obligatoire posé par 84-1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstantaneDecompte {
    /// Le format de l'instantané ([`FORMAT_INSTANTANE`]) ; un autre est refusé
    /// à la lecture.
    #[serde(deserialize_with = "format_connu")]
    pub format: u32,
    pub period: PeriodeInstantanee,
    #[serde(with = "par_texte")]
    pub method: VatMethod,
    #[serde(with = "par_texte")]
    pub consideration: VatConsideration,
    #[serde(rename = "roundPayableTo5ct")]
    pub round_payable_to_5ct: bool,
    pub figures: Vec<ChiffreInstantane>,
    pub supplies_per_rate: Vec<ParTauxInstantane>,
    /// Story 86-5a1 (AC-18) — les lignes par activité d'un décompte TDFN ;
    /// additif (absent d'un instantané effectif, qui se relit et se réécrit à
    /// l'octet). `format` reste `1`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supplies_per_activity: Vec<ParActiviteInstantane>,
    pub acquisitions: Vec<ParTauxInstantane>,
    pub totals: TotauxInstantanes,
    pub warnings: Vec<AvertissementInstantane>,
    pub corrections: Vec<CorrectionInstantanee>,
    pub non_deductible: Vec<NonDeductibleInstantane>,
    /// L'en-tête figé du XML.
    pub header: EnteteFige,
    /// Story 84-5 (AC-5.4) — ce que la concordance annuelle a compté (périodes,
    /// versions de base, delta par période), figé à la création du brouillon ;
    /// `None` pour un décompte `initial` ou `correction`. Additif : `format`
    /// reste `1` (aucun décompte n'est encore publié).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annual: Option<crate::accounting::vat_annual::BaseDeLaConcordance>,
}

impl InstantaneDecompte {
    /// Relit un instantané depuis son texte JSON : un format inconnu, une
    /// énumération inconnue ou un champ manquant sont des erreurs.
    pub fn depuis_json(json: &str) -> Result<Self, ErreurInstantane> {
        serde_json::from_str(json).map_err(|e| ErreurInstantane::Lecture(e.to_string()))
    }

    /// Story 86-9 — les lignes que Kesh ne compte pas et qui se **confirment** au
    /// dépôt (`409 VAT_RETURN_LINES_NOT_COUNTED`). Un décompte déposé qui en
    /// porte a été confirmé : l'instantané garde la liste, l'audit le geste.
    pub fn lignes_a_confirmer(&self) -> Vec<&AvertissementInstantane> {
        self.warnings
            .iter()
            .filter(|w| w.confirmation_required)
            .collect()
    }

    /// Le texte JSON de l'instantané.
    pub fn vers_json(&self) -> String {
        serde_json::to_string(self).expect("un instantané se sérialise toujours")
    }
}

/// Une ligne comptée de l'instantané, persistée dans `vat_return_lines` : une
/// par (ligne d'écriture, chiffre, taux) ; une ligne sans contribution donne une
/// ligne `form_box = None`, montants nuls (C-1-1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LigneInstantanee {
    pub journal_entry_id: i64,
    /// Informatif : peut désigner une ligne remplacée depuis (le gel lit
    /// `journal_entry_id`).
    pub journal_entry_line_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub account_id: i64,
    pub account_number: String,
    pub vat_code_id: i64,
    /// Vide si le code est absent de la table des codes (comme le formulaire).
    pub vat_code: String,
    pub rate_category: Option<String>,
    #[serde(with = "role_par_texte")]
    pub vat_role: VatLineRole,
    /// Débit − crédit de la ligne d'écriture, répété sur chaque ligne
    /// d'instantané d'une même ligne : **il ne se somme pas**.
    pub line_amount: Decimal,
    pub form_box: Option<u16>,
    pub rate: Option<Decimal>,
    /// Somme des contributions impôt à (chiffre, taux).
    pub amount: Decimal,
    /// Somme des contributions base à (chiffre, taux).
    pub base_amount: Decimal,
}

/// Une erreur de l'instantané : valeur hors des colonnes de la base, ou lecture
/// impossible. Jamais d'arrondi ni de défaut muets.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErreurInstantane {
    /// Un montant porte plus de quatre décimales ou sort de `DECIMAL(19,4)`.
    #[error("montant hors de DECIMAL(19,4) : {0}")]
    MontantHorsColonne(Decimal),
    /// Un taux sort de `DECIMAL(5,2)`.
    #[error("taux hors de DECIMAL(5,2) : {0}")]
    TauxHorsColonne(Decimal),
    /// Un texte dépasse la largeur de sa colonne (32 caractères).
    #[error("texte trop long pour sa colonne : {0}")]
    TexteTropLong(String),
    /// Un chiffre hors de 100 à 999.
    #[error("chiffre hors de 100 à 999 : {0}")]
    ChiffreHorsColonne(u16),
    /// L'instantané ne se relit pas (format, énumération, champ).
    #[error("instantané illisible : {0}")]
    Lecture(String),
    /// La période de l'instantané se contredit (numéro hors de la périodicité,
    /// bornes inversées ou hors de l'année).
    #[error("période incohérente : {0}")]
    PeriodeIncoherente(String),
}

impl PeriodeInstantanee {
    /// Contrôle défensif de la cohérence de la période reçue par le dépôt :
    /// pour une période numérotée (`number >= 1`), le numéro ne dépasse pas le
    /// nombre de périodes de la périodicité (12, 4, 2 ou 1) et les bornes civiles
    /// sont ordonnées et dans `year` ; la concordance annuelle (`number == 0`)
    /// choisit ses bornes (année civile ou exercice) : seul leur ordre est
    /// contrôlé. L'instantané vient de `calculer_formulaire`, qui les produit
    /// cohérents : ce contrôle ne fait que refuser, jamais corriger.
    pub fn controler_coherence(&self) -> Result<(), ErreurInstantane> {
        let incoherente = |m: String| Err(ErreurInstantane::PeriodeIncoherente(m));
        if self.calendar_from > self.calendar_till {
            return incoherente(format!(
                "bornes inversées : {} après {}",
                self.calendar_from, self.calendar_till
            ));
        }
        if self.number == 0 {
            return Ok(());
        }
        if periode(self.year, self.periodicity, self.number).is_none() {
            let par_an = periodes_de_l_annee(self.year, self.periodicity).len();
            return incoherente(format!(
                "période {} hors de la périodicité {} ({} par an)",
                self.number,
                self.periodicity.as_str(),
                par_an
            ));
        }
        if self.calendar_from.year() != self.year || self.calendar_till.year() != self.year {
            return incoherente(format!(
                "bornes {} à {} hors de l'année {}",
                self.calendar_from, self.calendar_till, self.year
            ));
        }
        Ok(())
    }
}

/// Largeur des colonnes textuelles de `vat_return_lines`.
const LARGEUR_TEXTE: usize = 32;

/// `true` si `d` tient dans une colonne `DECIMAL(precision, echelle)` sans
/// arrondi.
fn tient_dans(d: Decimal, precision: u32, echelle: u32) -> bool {
    let n = d.normalize();
    if n.scale() > echelle {
        return false;
    }
    let borne = Decimal::from_i128_with_scale(10_i128.pow(precision - echelle), 0);
    n.abs() < borne
}

fn montant(d: Decimal) -> Result<Decimal, ErreurInstantane> {
    if tient_dans(d, 19, 4) {
        Ok(d)
    } else {
        Err(ErreurInstantane::MontantHorsColonne(d))
    }
}

fn taux(d: Option<Decimal>) -> Result<Option<Decimal>, ErreurInstantane> {
    match d {
        Some(t) if !tient_dans(t, 5, 2) => Err(ErreurInstantane::TauxHorsColonne(t)),
        autre => Ok(autre),
    }
}

fn texte(s: &str) -> Result<String, ErreurInstantane> {
    if s.chars().count() > LARGEUR_TEXTE {
        Err(ErreurInstantane::TexteTropLong(s.to_string()))
    } else {
        Ok(s.to_string())
    }
}

/// Clé d'ordre d'une ligne d'instantané : (chiffre, taux absent, taux inversé).
type CleDeLigne = (u16, bool, std::cmp::Reverse<Decimal>);
/// Sommes d'une ligne d'instantané : (taux, impôt, base).
type SommesDeLigne = (Option<Decimal>, Decimal, Decimal);

/// Les lignes d'instantané d'une ligne du formulaire, dans l'ordre (chiffre
/// croissant, taux décroissant, `None` en dernier).
fn lignes_de(
    l: &LigneDuFormulaire,
    codes: &HashMap<i64, CodeDuFormulaire>,
) -> Result<Vec<LigneInstantanee>, ErreurInstantane> {
    // Déstructuration SANS `..` : un champ ajouté par une story de l'Epic 83
    // casse la compilation (C-1-5). Écartés d'emblée — affichage et contrôle de
    // saisie, que le grand livre redonne : `journal`, `description`,
    // `account_name`, `vat_group`, `declared_base`.
    let LigneDuFormulaire {
        line_id,
        entry_id,
        entry_number,
        entry_date,
        journal: _,
        description: _,
        account_id,
        account_number,
        account_name: _,
        vat_code_id,
        vat_code,
        vat_role,
        vat_group: _,
        debit,
        credit,
        declared_base: _,
        contributions,
    } = l;
    // Clé d'ordre : chiffre croissant, puis taux décroissant avec `None` en
    // dernier — `Option<Reverse<Decimal>>` placerait `None` en tête, d'où le
    // drapeau `rate.is_none()`.
    let mut par_cle: BTreeMap<CleDeLigne, SommesDeLigne> = BTreeMap::new();
    // Story 86-5a1 (AC-19) : une contribution d'activité donne une ligne au
    // chiffre par activité, `rate` le taux net, sa base, `amount = 0` (aucun
    // impôt par ligne) ; le 415 de la TDFN, `amount` sa contribution. Ni
    // l'activité ni « hors comptes » ne se persistent par ligne : l'instantané
    // les porte (`supplies_per_activity`), le code de la ligne aussi.
    for Contribution {
        chiffre,
        rate,
        part,
        amount,
        activity_id: _,
        hors_comptes_de_tva: _,
    } in contributions
    {
        let cle = (
            *chiffre,
            rate.is_none(),
            std::cmp::Reverse(rate.unwrap_or_default()),
        );
        let entree = par_cle
            .entry(cle)
            .or_insert((*rate, Decimal::ZERO, Decimal::ZERO));
        match part {
            PartContribution::Tax => entree.1 += *amount,
            PartContribution::Base => entree.2 += *amount,
        }
    }
    let line_amount = montant(*debit - *credit)?;
    let account_number = texte(account_number)?;
    let vat_code = texte(vat_code)?;
    // Story 86-5a1 (AC-19, C-5a-13) : aucune catégorie pour une ligne d'un code
    // d'activité — le taux légal affiché ne fait aucun chiffre TDFN.
    let rate_category = codes
        .get(vat_code_id)
        .filter(|c| c.activity_id.is_none())
        .and_then(|c| c.lu.rate_category.as_deref())
        .map(texte)
        .transpose()?;
    let base = LigneInstantanee {
        journal_entry_id: *entry_id,
        journal_entry_line_id: *line_id,
        entry_number: *entry_number,
        entry_date: *entry_date,
        account_id: *account_id,
        account_number,
        vat_code_id: *vat_code_id,
        vat_code,
        rate_category,
        vat_role: *vat_role,
        line_amount,
        form_box: None,
        rate: None,
        amount: Decimal::ZERO,
        base_amount: Decimal::ZERO,
    };
    if par_cle.is_empty() {
        return Ok(vec![base]);
    }
    par_cle
        .into_iter()
        .map(|((chiffre, _, _), (rate, tax, base_amount))| {
            if !(100..=999).contains(&chiffre) {
                return Err(ErreurInstantane::ChiffreHorsColonne(chiffre));
            }
            Ok(LigneInstantanee {
                form_box: Some(chiffre),
                rate: taux(rate)?,
                amount: montant(tax)?,
                base_amount: montant(base_amount)?,
                ..base.clone()
            })
        })
        .collect()
}

/// Convertit le formulaire calculé en instantané et en lignes comptées (AC-5.5).
///
/// Pure. Elle **déstructure** [`FormulaireTva`] et [`LigneDuFormulaire`] sans
/// `..` : un champ ajouté par l'Epic 83 casse la compilation, il faut le
/// persister ou le déclarer écarté. `codes` donne la catégorie de taux de chaque
/// ligne (`None` si le code est absent de la table : la ligne est gardée).
/// Erreur si un montant d'une ligne porte plus de quatre décimales ou sort de
/// `DECIMAL(19,4)`, si un taux sort de `DECIMAL(5,2)` ou si un texte dépasse 32
/// caractères (jamais d'arrondi muet en base).
pub fn instantane_du_formulaire(
    f: &FormulaireTva,
    codes: &HashMap<i64, CodeDuFormulaire>,
    header: EnteteFige,
) -> Result<(InstantaneDecompte, Vec<LigneInstantanee>), ErreurInstantane> {
    let FormulaireTva {
        period,
        method,
        consideration,
        round_payable_to_5ct,
        figures,
        supplies_per_rate,
        supplies_per_activity,
        acquisitions,
        totals,
        lines,
        warnings,
        corrections,
        non_deductible,
    } = f;
    let PeriodeDuFormulaire {
        year,
        number,
        periodicity,
        calendar_from,
        calendar_till,
        from,
        till,
        provisional,
    } = period;
    let TotauxDuFormulaire {
        tax_due,
        input_tax,
        payable,
        payable_rounded,
        acquisition_base,
        acquisition_tax,
    } = totals;
    let par_taux = |v: &[LigneParTaux]| -> Vec<ParTauxInstantane> {
        v.iter()
            .map(
                |LigneParTaux {
                     chiffre,
                     category,
                     rate,
                     base,
                     tax,
                 }| ParTauxInstantane {
                    chiffre: *chiffre,
                    category: category.clone(),
                    rate: *rate,
                    base: *base,
                    tax: *tax,
                },
            )
            .collect()
    };
    let instantane = InstantaneDecompte {
        format: FORMAT_INSTANTANE,
        period: PeriodeInstantanee {
            year: *year,
            number: *number,
            periodicity: *periodicity,
            calendar_from: *calendar_from,
            calendar_till: *calendar_till,
            from: *from,
            till: *till,
            provisional: *provisional,
        },
        method: *method,
        consideration: *consideration,
        round_payable_to_5ct: *round_payable_to_5ct,
        figures: figures
            .iter()
            .map(|MontantDuChiffre { chiffre, amount }| ChiffreInstantane {
                chiffre: *chiffre,
                amount: *amount,
            })
            .collect(),
        supplies_per_rate: par_taux(supplies_per_rate),
        supplies_per_activity: supplies_per_activity
            .iter()
            .flatten()
            .map(
                |LigneParActivite {
                     chiffre,
                     activity_id,
                     activity_number,
                     label,
                     rate,
                     own_rate,
                     base,
                     tax,
                 }| ParActiviteInstantane {
                    chiffre: *chiffre,
                    activity_id: *activity_id,
                    activity_number: activity_number.clone(),
                    label: label.clone(),
                    rate: *rate,
                    own_rate: *own_rate,
                    base: *base,
                    tax: *tax,
                },
            )
            .collect(),
        acquisitions: par_taux(acquisitions),
        totals: TotauxInstantanes {
            tax_due: *tax_due,
            input_tax: *input_tax,
            payable: *payable,
            payable_rounded: *payable_rounded,
            acquisition_base: *acquisition_base,
            acquisition_tax: *acquisition_tax,
        },
        warnings: warnings.iter().map(AvertissementInstantane::from).collect(),
        corrections: corrections
            .iter()
            .map(
                |CorrectionDuFormulaire {
                     chiffre,
                     entry_id,
                     entry_number,
                     entry_date,
                     vat_code_id,
                     vat_code,
                     reason,
                     amount,
                 }| CorrectionInstantanee {
                    chiffre: *chiffre,
                    entry_id: *entry_id,
                    entry_number: *entry_number,
                    entry_date: *entry_date,
                    vat_code_id: *vat_code_id,
                    vat_code: vat_code.clone(),
                    reason: reason.clone(),
                    amount: *amount,
                },
            )
            .collect(),
        non_deductible: non_deductible
            .iter()
            .map(
                |PartNonDeductible {
                     vat_code_id,
                     vat_code,
                     kind,
                     chiffre,
                     category,
                     rate,
                     deductible_pct,
                     base,
                     expected_tax,
                     expected_deductible,
                     expected_non_deductible,
                     deducted_tax,
                 }| NonDeductibleInstantane {
                    vat_code_id: *vat_code_id,
                    vat_code: vat_code.clone(),
                    kind: *kind,
                    chiffre: *chiffre,
                    category: category.clone(),
                    rate: *rate,
                    deductible_pct: *deductible_pct,
                    base: *base,
                    expected_tax: *expected_tax,
                    expected_deductible: *expected_deductible,
                    expected_non_deductible: *expected_non_deductible,
                    deducted_tax: *deducted_tax,
                },
            )
            .collect(),
        header,
        annual: None,
    };
    let mut lignes = Vec::new();
    for l in lines {
        lignes.extend(lignes_de(l, codes)?);
    }
    Ok((instantane, lignes))
}

/// Rend le formulaire de l'instantané, **lignes vides** (AC-5.6) : la forme que
/// lit la production du XML (83-5b), pour que le XML d'un décompte s'écrive
/// depuis l'instantané, sans recalcul et par un seul chemin. L'en-tête figé se
/// lit à `i.header`. Les codes d'avertissement ont été contrôlés à la lecture
/// de l'instantané : la conversion ne peut pas échouer.
pub fn formulaire_de_l_instantane(i: &InstantaneDecompte) -> FormulaireTva {
    let par_taux = |v: &[ParTauxInstantane]| -> Vec<LigneParTaux> {
        v.iter()
            .map(|p| LigneParTaux {
                chiffre: p.chiffre,
                category: p.category.clone(),
                rate: p.rate,
                base: p.base,
                tax: p.tax,
            })
            .collect()
    };
    FormulaireTva {
        period: PeriodeDuFormulaire {
            year: i.period.year,
            number: i.period.number,
            periodicity: i.period.periodicity,
            calendar_from: i.period.calendar_from,
            calendar_till: i.period.calendar_till,
            from: i.period.from,
            till: i.period.till,
            provisional: i.period.provisional,
        },
        method: i.method,
        consideration: i.consideration,
        round_payable_to_5ct: i.round_payable_to_5ct,
        figures: i
            .figures
            .iter()
            .map(|c| MontantDuChiffre {
                chiffre: c.chiffre,
                amount: c.amount,
            })
            .collect(),
        supplies_per_rate: par_taux(&i.supplies_per_rate),
        // Story 86-5a1 (AC-18) : `Some` en méthode simple (liste éventuellement
        // vide), `None` en méthode effective, comme le calcul.
        supplies_per_activity: variante_simple(i.method).map(|_| {
            i.supplies_per_activity
                .iter()
                .map(|a| LigneParActivite {
                    chiffre: a.chiffre,
                    activity_id: a.activity_id,
                    activity_number: a.activity_number.clone(),
                    label: a.label.clone(),
                    rate: a.rate,
                    own_rate: a.own_rate,
                    base: a.base,
                    tax: a.tax,
                })
                .collect()
        }),
        acquisitions: par_taux(&i.acquisitions),
        totals: TotauxDuFormulaire {
            tax_due: i.totals.tax_due,
            input_tax: i.totals.input_tax,
            payable: i.totals.payable,
            payable_rounded: i.totals.payable_rounded,
            acquisition_base: i.totals.acquisition_base,
            acquisition_tax: i.totals.acquisition_tax,
        },
        lines: Vec::new(),
        warnings: i
            .warnings
            .iter()
            .map(|w| AvertissementFormulaire {
                code: w.code,
                line_id: w.line_id,
                category: w.category.clone(),
                date: w.date,
                chiffre: w.chiffre,
                expected: w.expected.clone(),
                found: w.found.clone(),
                activity_id: w.activity_id,
                reason: w.reason,
                variant: w.variant,
                origin: w.origin,
                remedy: w.remedy,
                entry_id: w.entry_id,
                entry_number: w.entry_number,
                amount: w.amount,
                turnover_gap: w.turnover_gap,
                obstacles: w.obstacles.clone(),
                confirmation_required: w.confirmation_required,
                blocking: w.blocking,
            })
            .collect(),
        corrections: i
            .corrections
            .iter()
            .map(|c| CorrectionDuFormulaire {
                chiffre: c.chiffre,
                entry_id: c.entry_id,
                entry_number: c.entry_number,
                entry_date: c.entry_date,
                vat_code_id: c.vat_code_id,
                vat_code: c.vat_code.clone(),
                reason: c.reason.clone(),
                amount: c.amount,
            })
            .collect(),
        non_deductible: i
            .non_deductible
            .iter()
            .map(|n| PartNonDeductible {
                vat_code_id: n.vat_code_id,
                vat_code: n.vat_code.clone(),
                kind: n.kind,
                chiffre: n.chiffre,
                category: n.category.clone(),
                rate: n.rate,
                deductible_pct: n.deductible_pct,
                base: n.base,
                expected_tax: n.expected_tax,
                expected_deductible: n.expected_deductible,
                expected_non_deductible: n.expected_non_deductible,
                deducted_tax: n.deducted_tax,
            })
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// Le delta entre deux instantanés (Story 84-3a, C-3a-23 ; forme de 84-4a AC-11)
// ---------------------------------------------------------------------------

/// Un chiffre des deux instantanés : `delta = current − previous`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeltaDuChiffre {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub previous: Decimal,
    pub current: Decimal,
    pub delta: Decimal,
}

/// Une ligne par taux `(box, category, rate)` des deux instantanés.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeltaParTaux {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub category: String,
    pub rate: Decimal,
    pub previous_base: Decimal,
    pub current_base: Decimal,
    pub delta_base: Decimal,
    pub previous_tax: Decimal,
    pub current_tax: Decimal,
    pub delta_tax: Decimal,
}

/// Un total des deux instantanés.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeltaDuTotal {
    pub previous: Decimal,
    pub current: Decimal,
    pub delta: Decimal,
}

impl DeltaDuTotal {
    fn de(previous: Decimal, current: Decimal) -> Self {
        Self {
            previous,
            current,
            delta: current - previous,
        }
    }
}

/// Les totaux des deux instantanés.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeltaDesTotaux {
    pub tax_due: DeltaDuTotal,
    pub input_tax: DeltaDuTotal,
    pub payable: DeltaDuTotal,
    pub payable_rounded: DeltaDuTotal,
    pub acquisition_base: DeltaDuTotal,
    pub acquisition_tax: DeltaDuTotal,
}

/// Story 86-5a2 (AC-3, C-5a2-4) — une ligne par activité TDFN des deux
/// instantanés, clé `(activity_id, rate normalisé)` : un taux net changé donne
/// deux lignes (l'ancien taux, le nouveau). `rate` et les trois impôts sont
/// `None` si et seulement si l'activité n'a pas de taux de la méthode ; sinon
/// l'impôt est celui figé dans chaque instantané (exact, jamais arrondi : seul le
/// solde l'est). Numéro et libellé de l'instantané courant, à défaut du
/// précédent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeltaParActivite {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub activity_id: i64,
    pub activity_number: String,
    pub label: String,
    pub rate: Option<Decimal>,
    pub previous_base: Decimal,
    pub current_base: Decimal,
    pub delta_base: Decimal,
    pub previous_tax: Option<Decimal>,
    pub current_tax: Option<Decimal>,
    pub delta_tax: Option<Decimal>,
}

impl DeltaParActivite {
    /// `true` si ni la base ni l'impôt ne changent (un impôt `None` vaut zéro).
    pub fn est_nulle(&self) -> bool {
        self.delta_base.is_zero() && self.delta_tax.unwrap_or_default().is_zero()
    }
}

/// Le delta entre deux instantanés ([`delta_entre_instantanes`]). Aucun champ
/// `amountDue` : la colonne reste `NULL` dans l'Epic 84 (C-0-9, C-0-11) ; le
/// montant calculé se lit dans `totals`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeltaDecompte {
    pub figures: Vec<DeltaDuChiffre>,
    pub supplies_per_rate: Vec<DeltaParTaux>,
    /// Story 86-5a2 (AC-3) — les lignes par activité d'un décompte TDFN ;
    /// omises quand vides (le JSON d'un delta effectif ne change pas, C-5a2-2).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub supplies_per_activity: Vec<DeltaParActivite>,
    pub acquisitions: Vec<DeltaParTaux>,
    pub totals: DeltaDesTotaux,
}

impl DeltaDecompte {
    /// `true` si aucun chiffre, aucune ligne par taux ou par activité (un impôt
    /// `None` valant zéro) et aucun total ne change.
    pub fn est_nul(&self) -> bool {
        let t = &self.totals;
        self.figures.iter().all(|c| c.delta.is_zero())
            && self
                .supplies_per_rate
                .iter()
                .chain(&self.acquisitions)
                .all(|p| p.delta_base.is_zero() && p.delta_tax.is_zero())
            && self
                .supplies_per_activity
                .iter()
                .all(DeltaParActivite::est_nulle)
            && [
                &t.tax_due,
                &t.input_tax,
                &t.payable,
                &t.payable_rounded,
                &t.acquisition_base,
                &t.acquisition_tax,
            ]
            .iter()
            .all(|d| d.delta.is_zero())
    }
}

/// Clé d'une ligne par taux : `(box, category, rate)`.
type CleParTaux = (u16, String, Decimal);

/// Les lignes par taux de l'union des clés `(box, category, rate)`, triées par
/// cette clé (le taux normalisé : `8.10` et `8.1` sont un seul taux).
fn delta_par_taux(
    precedent: &[ParTauxInstantane],
    courant: &[ParTauxInstantane],
) -> Vec<DeltaParTaux> {
    let mut union: BTreeMap<CleParTaux, [Decimal; 4]> = BTreeMap::new();
    for (cote, lignes) in [(0usize, precedent), (2usize, courant)] {
        for p in lignes {
            let e = union
                .entry((p.chiffre, p.category.clone(), p.rate.normalize()))
                .or_insert([Decimal::ZERO; 4]);
            e[cote] += p.base;
            e[cote + 1] += p.tax;
        }
    }
    union
        .into_iter()
        .map(
            |((chiffre, category, rate), [pb, pt, cb, ct])| DeltaParTaux {
                chiffre,
                category,
                rate,
                previous_base: pb,
                current_base: cb,
                delta_base: cb - pb,
                previous_tax: pt,
                current_tax: ct,
                delta_tax: ct - pt,
            },
        )
        .collect()
}

/// Story 86-5a2 (AC-3, C-5a2-4) — **le seul** ordre des lignes par activité,
/// pour le delta et pour la somme de la concordance annuelle : numéro
/// d'activité à l'octet, puis taux décroissant (sans taux en dernier), puis
/// identifiant. `cle` rend `(numéro, taux, identifiant)` d'une ligne.
pub fn ordonner_par_activite<T>(v: &mut [T], cle: impl Fn(&T) -> (&str, Option<Decimal>, i64)) {
    let rang = |t: &T| {
        let (numero, rate, id) = cle(t);
        (
            numero.as_bytes().to_vec(),
            rate.is_none(),
            std::cmp::Reverse(rate.unwrap_or_default()),
            id,
        )
    };
    v.sort_by_key(|t| rang(t));
}

/// Clé d'une ligne par activité : `(activity_id, rate normalisé)`.
type CleParActivite = (i64, Option<Decimal>);
/// `(chiffre, numéro, libellé, [base précédente, impôt précédent, base
/// courante, impôt courant])`.
type ValeurParActivite = (u16, String, String, [Decimal; 4]);

/// Les lignes par activité de l'union des clés `(activity_id, rate normalisé)`,
/// dans l'ordre de [`ordonner_par_activite`] (Story 86-5a2, AC-3). L'impôt est
/// celui **figé** dans chaque instantané (patron de `delta_par_taux`), sommé par
/// clé : la formule `base × taux / 100` n'est écrite qu'au formulaire
/// (`vat_form.rs`) ; `None` sans taux.
fn delta_par_activite(
    precedent: &[ParActiviteInstantane],
    courant: &[ParActiviteInstantane],
) -> Vec<DeltaParActivite> {
    // Numéro et libellé : ceux du courant, à défaut du précédent (le courant
    // s'écrit en second et remplace).
    let mut union: BTreeMap<CleParActivite, ValeurParActivite> = BTreeMap::new();
    for (cote, lignes) in [(0usize, precedent), (1usize, courant)] {
        for a in lignes {
            let e = union
                .entry((a.activity_id, a.rate.map(|r| r.normalize())))
                .or_insert_with(|| {
                    (
                        a.chiffre,
                        a.activity_number.clone(),
                        a.label.clone(),
                        [Decimal::ZERO; 4],
                    )
                });
            if cote == 1 {
                e.0 = a.chiffre;
                e.1.clone_from(&a.activity_number);
                e.2.clone_from(&a.label);
            }
            e.3[2 * cote] += a.base;
            e.3[2 * cote + 1] += a.tax.unwrap_or_default();
        }
    }
    let mut v: Vec<DeltaParActivite> = union
        .into_iter()
        .map(
            |((activity_id, rate), (chiffre, activity_number, label, [pb, pt, cb, ct]))| {
                let (pt, ct) = (rate.map(|_| pt), rate.map(|_| ct));
                DeltaParActivite {
                    chiffre,
                    activity_id,
                    activity_number,
                    label,
                    rate,
                    previous_base: pb,
                    current_base: cb,
                    delta_base: cb - pb,
                    previous_tax: pt,
                    current_tax: ct,
                    delta_tax: pt.zip(ct).map(|(p, c)| c - p),
                }
            },
        )
        .collect();
    ordonner_par_activite(&mut v, |a| (&a.activity_number, a.rate, a.activity_id));
    v
}

/// Le delta `courant − precedent` entre deux instantanés : **la seule** fonction
/// de delta par chiffre de l'Epic 84 (84-4a AC-11, C-4a-13 ; livrée par 84-3a
/// pour le brouillon périmé, C-3a-23 ; 84-4a et 84-5 la réemploient).
///
/// - `figures` : un élément par chiffre de l'union, dans l'ordre des chiffres
///   de la méthode du courant ([`chiffres_de_la_methode`] ; `courant` et
///   `precedent` ont la même méthode, un réglage changé étant refusé avant),
///   puis les autres chiffres croissants ; un chiffre absent d'un côté vaut `0` ;
/// - `supplies_per_rate`, `acquisitions` : un élément par clé `(box, category,
///   rate)` de l'union ; `supplies_per_activity` (Story 86-5a2) : un élément par
///   clé `(activity_id, rate normalisé)` de l'union ;
/// - `totals` : les six totaux.
///
/// Montants exacts, à l'échelle des instantanés, sans arrondi.
pub fn delta_entre_instantanes(
    precedent: &InstantaneDecompte,
    courant: &InstantaneDecompte,
) -> DeltaDecompte {
    let mut montants: BTreeMap<u16, [Decimal; 2]> = BTreeMap::new();
    for (cote, figures) in [(0usize, &precedent.figures), (1usize, &courant.figures)] {
        for c in figures {
            montants.entry(c.chiffre).or_insert([Decimal::ZERO; 2])[cote] += c.amount;
        }
    }
    // Rang : ceux de la méthode dans leur ordre, puis les autres croissants.
    let de_la_methode = chiffres_de_la_methode(courant.method);
    let rang = |b: u16| {
        de_la_methode
            .iter()
            .position(|&x| x == b)
            .map_or((1usize, b), |p| (0usize, p as u16))
    };
    let mut chiffres: Vec<u16> = de_la_methode
        .iter()
        .copied()
        .chain(montants.keys().copied())
        .collect();
    chiffres.sort_by_key(|&b| rang(b));
    chiffres.dedup();
    let figures = chiffres
        .into_iter()
        .map(|chiffre| {
            let [previous, current] = montants
                .get(&chiffre)
                .copied()
                .unwrap_or([Decimal::ZERO; 2]);
            DeltaDuChiffre {
                chiffre,
                previous,
                current,
                delta: current - previous,
            }
        })
        .collect();
    let (p, c) = (&precedent.totals, &courant.totals);
    DeltaDecompte {
        figures,
        supplies_per_rate: delta_par_taux(&precedent.supplies_per_rate, &courant.supplies_per_rate),
        supplies_per_activity: delta_par_activite(
            &precedent.supplies_per_activity,
            &courant.supplies_per_activity,
        ),
        acquisitions: delta_par_taux(&precedent.acquisitions, &courant.acquisitions),
        totals: DeltaDesTotaux {
            tax_due: DeltaDuTotal::de(p.tax_due, c.tax_due),
            input_tax: DeltaDuTotal::de(p.input_tax, c.input_tax),
            payable: DeltaDuTotal::de(p.payable, c.payable),
            payable_rounded: DeltaDuTotal::de(p.payable_rounded, c.payable_rounded),
            acquisition_base: DeltaDuTotal::de(p.acquisition_base, c.acquisition_base),
            acquisition_tax: DeltaDuTotal::de(p.acquisition_tax, c.acquisition_tax),
        },
    }
}

// ---------------------------------------------------------------------------
// Story 86-5a2 (AC-8) — le taux net changé après un dépôt : un avertissement
// ---------------------------------------------------------------------------

/// Le décompte (`(id, début, fin)`) qui compte l'activité `activity_id` parmi
/// `instantanes` (`(id, début, fin, instantané)`, ceux déposés de l'année, la
/// concordance annuelle comprise) : le premier par début de période, puis par
/// identifiant, dont `supplies_per_activity` porte l'activité — lu **par
/// valeur**, sans relire les codes (C-5a-14). Pure.
pub fn decompte_qui_compte_l_activite(
    instantanes: &[(i64, NaiveDate, NaiveDate, InstantaneDecompte)],
    activity_id: i64,
) -> Option<(i64, NaiveDate, NaiveDate)> {
    premier_decompte(instantanes, activity_id, |_, _| true)
}

/// Story 86-9 (R-16a ; revue P1 de 86-5a2, T1-L5) — le décompte déposé qui
/// compte l'activité `activity_id` **à un autre taux** que `apres` : parmi
/// `instantanes` (comme [`decompte_qui_compte_l_activite`]), le premier par
/// début de période, puis par identifiant, dont une ligne de l'activité porte
/// un taux déposé — `(méthode de l'instantané, taux de la ligne)`, absent si la
/// ligne n'avait pas de taux — que [`taux_net_change`] juge différent de
/// `apres`. Revenir au taux déposé, ou le recréer après une suppression, ne
/// rend donc rien ; un taux changé par rapport à l'un des décomptes déposés
/// rend ce décompte. Pure.
pub fn decompte_depose_a_un_autre_taux(
    instantanes: &[(i64, NaiveDate, NaiveDate, InstantaneDecompte)],
    activity_id: i64,
    apres: Option<(&str, Decimal)>,
) -> Option<(i64, NaiveDate, NaiveDate)> {
    premier_decompte(instantanes, activity_id, |i, a| {
        taux_net_change(a.rate.map(|r| (i.method.as_str(), r)), apres)
    })
}

/// Le premier décompte (début de période, puis identifiant) dont une ligne de
/// l'activité satisfait `retenue` — seule écriture de l'ordre et du filtre par
/// activité des deux fonctions ci-dessus.
fn premier_decompte(
    instantanes: &[(i64, NaiveDate, NaiveDate, InstantaneDecompte)],
    activity_id: i64,
    retenue: impl Fn(&InstantaneDecompte, &ParActiviteInstantane) -> bool,
) -> Option<(i64, NaiveDate, NaiveDate)> {
    instantanes
        .iter()
        .filter(|(.., i)| {
            i.supplies_per_activity
                .iter()
                .any(|a| a.activity_id == activity_id && retenue(i, a))
        })
        .map(|(id, du, au, _)| (*id, *du, *au))
        .min_by_key(|&(id, du, _)| (du, id))
}

/// `true` si le taux net change : `avant` et `apres` (`(méthode, taux)`)
/// diffèrent par la méthode ou par la **valeur** du taux (`7.80` = `7.8` :
/// l'égalité de [`Decimal`] ignore l'échelle), l'un des deux pouvant manquer
/// (création, suppression). Seule écriture de la règle : la route la lit pour
/// ne pas lire les dépôts quand rien ne change.
pub fn taux_net_change(avant: Option<(&str, Decimal)>, apres: Option<(&str, Decimal)>) -> bool {
    avant != apres
}

/// L'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` (décision du décideur
/// TVA du 2026-12-17) : rendu si et seulement si un décompte déposé de l'année
/// compte l'activité **à un autre taux que le nouveau** (`compte`, de
/// [`decompte_depose_a_un_autre_taux`] depuis la Story 86-9, R-16a) **et** que
/// le taux change ([`taux_net_change`]). Jamais un refus. Pure.
pub fn avertissement_taux_net_apres_depot(
    avant: Option<(&str, Decimal)>,
    apres: Option<(&str, Decimal)>,
    compte: Option<(i64, NaiveDate, NaiveDate)>,
    year: i32,
) -> Option<AvertissementTauxNet> {
    let (vat_return_id, period_start, period_end) = compte?;
    taux_net_change(avant, apres).then_some(AvertissementTauxNet::ChangeApresDepot {
        year,
        vat_return_id,
        period_start,
        period_end,
    })
}

#[cfg(test)]
#[path = "vat_returns_tests.rs"]
mod tests;
