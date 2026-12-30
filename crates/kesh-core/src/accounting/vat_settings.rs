//! Réglages TVA par année (Story tva1-3, Epic TVA-1).
//!
//! Deux notions, toutes deux **sans I/O** ici :
//!
//! - l'**inscription** au registre des assujettis, datée au jour (art. 14 et 66
//!   LTVA) : `du` est le premier jour assujetti, `au` le **dernier, inclus**
//!   (`None` = en cours) ;
//! - le **réglage d'une année civile** (art. 34 al. 2 LTVA : la période fiscale
//!   est l'année civile, indépendamment des exercices comptables) : méthode,
//!   périodicité, convenu ou reçu, autorisation de l'AFC et deux conventions de
//!   saisie.
//!
//! Le principe : *le réglage de l'année gouverne*. Une date est assujettie si une
//! inscription la couvre **et** que son année est réglée ([`statut_a_la_date`]).
//!
//! Kesh **refuse l'impossible** ([`Refus`]) et **avertit sur le discutable**
//! ([`Avertissement`], trois natures : `exception` exige un motif, `to_verify` et
//! `information` non). Les avertissements d'une mutation se jugent **par
//! différence** : ceux de l'état après, moins ceux de l'état avant, à la clé
//! `(code, année, nature)` — un écart déjà enregistré n'exige pas de nouveau un
//! motif, un écart confirmé (`to_verify` devenu `exception`) l'exige.
//!
//! Les constantes de droit sont nommées, documentées avec leur source, et celles
//! qui restent à confirmer sont listées par [`CONSTANTES_A_CONFIRMER`] (note de
//! droit, § 11) pour celles de ce module, et par
//! `kesh_vat::droit::CONSTANTES_A_CONFIRMER` pour celles de la TDFN et du taux
//! forfaitaire, que ce module lit (Story 86-1a, C-0-6) : une confirmation se
//! fait au registre de la constante, en un seul endroit.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use chrono::{Datelike, Days, NaiveDate};
use rust_decimal::Decimal;

use super::juridiction::Juridiction;
use super::vat_codes::VatMethod;
use crate::types::CheNumber;

// ---------------------------------------------------------------------------
// Énumérations
// ---------------------------------------------------------------------------

/// Périodicité du décompte (art. 35 LTVA ; eCH-0217 TVA-0003). Les quatre
/// valeurs sont déclarées dès la migration : aucune story n'aura à élargir le
/// `CHECK` de `vat_years.periodicity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VatPeriodicity {
    /// Mensuel (sur demande, excédent régulier d'impôt préalable).
    Monthly,
    /// Trimestriel.
    Quarterly,
    /// Semestriel (TDFN).
    HalfYearly,
    /// Annuel (art. 35a LTVA).
    Yearly,
}

impl VatPeriodicity {
    /// Les quatre périodicités, dans l'ordre de déclaration.
    pub const ALL: [VatPeriodicity; 4] = [
        Self::Monthly,
        Self::Quarterly,
        Self::HalfYearly,
        Self::Yearly,
    ];

    /// Représentation persistée et JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Monthly => "monthly",
            Self::Quarterly => "quarterly",
            Self::HalfYearly => "half_yearly",
            Self::Yearly => "yearly",
        }
    }
}

impl fmt::Display for VatPeriodicity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VatPeriodicity {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|p| p.as_str() == s)
            .ok_or_else(|| format!("périodicité inconnue : {s}"))
    }
}

/// Régime d'une inscription (Story 81-1c, AC-2 ; note sur la TVA étrangère,
/// TVA-1.2). Les cinq valeurs sont déclarées dès TVA-1 ; la base ne contrôle que
/// leur **forme** (`chk_vat_registrations_scheme`, aucune liste fermée) : un régime
/// neuf n'élargira aucune contrainte. [`regime_admis`] dit lesquelles valent pour
/// une juridiction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VatScheme {
    /// Assujettissement ordinaire dans la juridiction (registre suisse pour `CH`).
    Domestic,
    /// Guichet unique de l'Union (OSS « Union »).
    OssUnion,
    /// Guichet unique hors Union (OSS « non-Union »).
    OssNonUnion,
    /// Guichet unique à l'importation (IOSS).
    Ioss,
    /// Immatriculation ordinaire dans un État étranger.
    ForeignDomestic,
}

impl VatScheme {
    /// Les cinq régimes, dans l'ordre de déclaration.
    pub const ALL: [VatScheme; 5] = [
        Self::Domestic,
        Self::OssUnion,
        Self::OssNonUnion,
        Self::Ioss,
        Self::ForeignDomestic,
    ];

    /// Représentation persistée et JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Domestic => "domestic",
            Self::OssUnion => "oss_union",
            Self::OssNonUnion => "oss_non_union",
            Self::Ioss => "ioss",
            Self::ForeignDomestic => "foreign_domestic",
        }
    }
}

impl fmt::Display for VatScheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VatScheme {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|r| r.as_str() == s)
            .ok_or_else(|| format!("régime inconnu : {s}"))
    }
}

/// Le régime `scheme` vaut-il pour la juridiction `juridiction` ? `CH` n'admet que
/// [`VatScheme::Domestic`] (le registre suisse des assujettis) ; une autre
/// juridiction admet les quatre autres.
pub fn regime_admis(juridiction: Juridiction, scheme: VatScheme) -> bool {
    if juridiction.est_suisse() {
        scheme == VatScheme::Domestic
    } else {
        scheme != VatScheme::Domestic
    }
}

/// Mode de décompte : contre-prestations convenues ou reçues (art. 39 LTVA ;
/// `formOfReporting` 1 et 2 d'eCH-0217).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VatConsideration {
    /// Contre-prestations convenues (le défaut légal).
    Agreed,
    /// Contre-prestations reçues (sur autorisation de l'AFC, art. 39 al. 2).
    Received,
}

impl VatConsideration {
    /// Les deux modes, dans l'ordre de déclaration.
    pub const ALL: [VatConsideration; 2] = [Self::Agreed, Self::Received];

    /// Représentation persistée et JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Agreed => "agreed",
            Self::Received => "received",
        }
    }
}

impl fmt::Display for VatConsideration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VatConsideration {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|c| c.as_str() == s)
            .ok_or_else(|| format!("mode de décompte inconnu : {s}"))
    }
}

// ---------------------------------------------------------------------------
// Constantes de droit
// ---------------------------------------------------------------------------

/// Périodicités de la méthode effective : mensuel, trimestriel, annuel (art. 35
/// al. 1 et 1bis LTVA ; eCH-0217 TVA-0003). Confirmée.
pub const PERIODICITES_EFFECTIVE: &[VatPeriodicity] = &[
    VatPeriodicity::Monthly,
    VatPeriodicity::Quarterly,
    VatPeriodicity::Yearly,
];

/// Périodicités de la méthode TDFN : semestriel, annuel (art. 35 al. 1 LTVA ;
/// eCH-0217 TVA-0003). Confirmée.
pub const PERIODICITES_TDFN: &[VatPeriodicity] =
    &[VatPeriodicity::HalfYearly, VatPeriodicity::Yearly];

/// Périodicités de la méthode des taux forfaitaires : les quatre. L'annuel est
/// confirmé (art. 35a LTVA, admis dans les trois méthodes) ; **à confirmer**
/// pour le mensuel, le trimestriel et le semestriel (note de droit § 3.2 et
/// § 11 ; question Q-3-1) — avertissement `FLAT_RATE_PERIODICITY_UNCONFIRMED`.
pub const PERIODICITES_TAUX_FORFAITAIRE: &[VatPeriodicity] = &VatPeriodicity::ALL;

/// Les durées de la TDFN et du taux forfaitaire vivent dans `kesh_vat::droit`
/// (Story 86-1a, C-0-6 : une seule source par constante de droit) ; leur
/// documentation, leur source et leur état (dont `PERIODES_MIN_EFFECTIVE_AVANT_TDFN`,
/// à confirmer, inscrite au registre de `kesh_vat::droit`) s'y lisent.
pub use kesh_vat::droit::{
    PERIODES_MIN_EFFECTIVE_AVANT_TDFN, PERIODES_MIN_TAUX_FORFAITAIRE,
    PERIODES_MIN_TDFN_AVANT_EFFECTIVE,
};

/// Périodes complètes dans un mode (convenu, reçu) avant d'en changer : 1 (art.
/// 39 al. 3 LTVA). Confirmée.
pub const PERIODES_MIN_MODE: u32 = 1;

/// Périodes complètes en décompte annuel avant d'en sortir : 1 (art. 35a LTVA).
/// Confirmée.
pub const PERIODES_MIN_ANNUEL: u32 = 1;

/// Périodes à attendre avant de revenir au décompte annuel : 3 (art. 35a LTVA).
/// Confirmée.
pub const PERIODES_AVANT_RETOUR_ANNUEL: u32 = 3;

/// Délai d'annonce d'un changement à l'AFC, en jours depuis le début de la
/// période : 60 (art. 78 al. 1, 79 al. 1-2, 81 al. 1, 98 OTVA ; art. 76a-76c
/// OTVA). Confirmée.
pub const DELAI_ANNONCE_JOURS: u64 = 60;

/// Un montant en centimes rendu en francs (`Decimal` d'échelle 2), en contexte
/// constant. Un `u64` tient dans les 96 bits de la mantisse : aucun dépassement
/// possible.
const fn centimes_en_francs(c: u64) -> Decimal {
    Decimal::from_parts(c as u32, (c >> 32) as u32, 0, false, 2)
}

/// Seuil de chiffre d'affaires de la TDFN, en francs (art. 37 al. 1 LTVA),
/// dérivé de `kesh_vat::droit::SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES` — sa source
/// et son état se lisent là (Story 86-1a).
pub const SEUIL_TDFN_CHIFFRE_AFFAIRES: Decimal =
    centimes_en_francs(kesh_vat::droit::SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES);

/// Seuil d'impôt de la TDFN, en francs (art. 37 al. 1 LTVA), dérivé de
/// `kesh_vat::droit::SEUIL_TDFN_IMPOT_CENTIMES` — sa source et son état se lisent
/// là (Story 86-1a).
pub const SEUIL_TDFN_IMPOT: Decimal =
    centimes_en_francs(kesh_vat::droit::SEUIL_TDFN_IMPOT_CENTIMES);

/// Seuil du décompte annuel : 5 005 000 CHF, TVA comprise (art. 35a LTVA ; Info
/// TVA 15 ch. 2.1). État 2025 ; **à confirmer** pour 2026.
pub const SEUIL_DECOMPTE_ANNUEL: Decimal = Decimal::from_parts(5_005_000, 0, 0, false, 0);

/// Seuil de libération de l'assujettissement : 100 000 CHF (art. 10 al. 2
/// let. a LTVA, entreprises). État 2025 ; **à confirmer** (et le seuil des
/// organisations non lucratives, autre lettre du même alinéa, n'est pas relu :
/// note de droit § 11).
pub const SEUIL_LIBERATION: Decimal = Decimal::from_parts(100_000, 0, 0, false, 0);

/// Les constantes **à confirmer** de ce module, par leur nom (conception § 11,
/// risque 3) : la confirmation d'un point de droit retire son nom d'ici et la
/// mention de sa documentation, en un seul endroit. Celles de la TDFN et du taux
/// forfaitaire sont au registre de `kesh_vat::droit::CONSTANTES_A_CONFIRMER`
/// (Story 86-1a, C-0-6 : une seule liste vivante par constante).
///
/// ⚠️ **Une valeur est aussi écrite en toutes lettres dans des textes**, qui ne
/// lisent pas la constante (revue de code P1, L5) : une confirmation qui en
/// change la valeur reprend aussi ces sites, dans les quatre catalogues
/// (`crates/kesh-i18n/locales/*/messages.ftl`), les replis de
/// `frontend/src/lib/features/vat-settings/vat-settings-labels.ts` et le manuel
/// (`docs/manual/fr/chapitres/utilisateur/tva.tex`, section *Régler la TVA de la société*) :
/// - `SEUIL_LIBERATION` (« 100 000 francs ») :
///   `vat-settings-warning-exemption-threshold`, et la section *Suivre les échéances de la TVA*
///   du manuel.
pub const CONSTANTES_A_CONFIRMER: &[&str] = &[
    "PERIODICITES_TAUX_FORFAITAIRE",
    "SEUIL_DECOMPTE_ANNUEL",
    "SEUIL_LIBERATION",
];

/// Les périodicités admises pour une méthode (AC-4).
pub fn periodicites_admises(method: VatMethod) -> &'static [VatPeriodicity] {
    match method {
        VatMethod::Effective => PERIODICITES_EFFECTIVE,
        VatMethod::NetTaxRate => PERIODICITES_TDFN,
        VatMethod::FlatRate => PERIODICITES_TAUX_FORFAITAIRE,
    }
}

// ---------------------------------------------------------------------------
// Données
// ---------------------------------------------------------------------------

/// Une inscription au registre des assujettis, telle que les règles la lisent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inscription {
    /// Identifiant en base ; `None` pour une inscription en création.
    pub id: Option<i64>,
    /// Premier jour assujetti.
    pub du: NaiveDate,
    /// Dernier jour assujetti, **inclus** ; `None` = en cours.
    pub au: Option<NaiveDate>,
}

/// Le réglage d'une année civile **du décompte suisse** (Story 81-1c, AC-2) :
/// `vat_years` règle le décompte de l'AFC ; la périodicité du guichet unique et
/// de l'IOSS, fixée par la loi, n'y vit pas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReglageAnnee {
    pub year: i32,
    pub method: VatMethod,
    pub periodicity: VatPeriodicity,
    pub consideration: VatConsideration,
    /// Date de l'autorisation de l'AFC (mode reçu, art. 39 al. 2 LTVA).
    pub received_authorized_on: Option<NaiveDate>,
    /// Référence de la décision de l'AFC.
    pub afc_reference: Option<String>,
    /// Convention de saisie : prix saisis TVA comprise (non légale).
    pub prices_include_vat: bool,
    /// Arrondi facultatif des chiffres 500/510 aux 5 centimes (TVA-0006).
    pub round_payable_to_5ct: bool,
}

impl ReglageAnnee {
    /// `true` si l'un des cinq champs **gouvernés** diffère (méthode,
    /// périodicité, mode, date d'autorisation, référence) — ce que le refus
    /// `VAT_YEAR_FILED` interdit sur une année déposée ; les deux conventions
    /// restent libres (C-3-13).
    pub fn gouverne_autrement(&self, autre: &ReglageAnnee) -> bool {
        self.change_de_regime(autre)
            || self.received_authorized_on != autre.received_authorized_on
            || self.afc_reference != autre.afc_reference
    }

    /// `true` si la méthode, la périodicité ou le mode diffère.
    pub fn change_de_regime(&self, autre: &ReglageAnnee) -> bool {
        self.method != autre.method
            || self.periodicity != autre.periodicity
            || self.consideration != autre.consideration
    }
}

fn premier_janvier(year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(NaiveDate::MIN)
}

fn trente_et_un_decembre(year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, 12, 31).unwrap_or(NaiveDate::MAX)
}

fn lendemain(d: NaiveDate) -> NaiveDate {
    d.checked_add_days(Days::new(1)).unwrap_or(NaiveDate::MAX)
}

fn reglage(annees: &[ReglageAnnee], year: i32) -> Option<&ReglageAnnee> {
    annees.iter().find(|a| a.year == year)
}

/// La plage d'une inscription restreinte aux jours `du..=au` (une année, une
/// période de décompte), ou `None` si elle n'en couvre aucun. **Seule**
/// définition du découpage d'une inscription (Story 83-1a, AC-1, C-1a-5) :
/// [`couverture`] et [`annees_touchees`] l'appellent avec les bornes d'une
/// année civile.
pub fn plage_dans(i: &Inscription, du: NaiveDate, au: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
    let debut = i.du.max(du);
    let fin = i.au.unwrap_or(NaiveDate::MAX).min(au);
    (debut <= fin).then_some((debut, fin))
}

/// [`plage_dans`] aux bornes de l'année civile `year`.
fn plage_dans_l_annee(i: &Inscription, year: i32) -> Option<(NaiveDate, NaiveDate)> {
    plage_dans(i, premier_janvier(year), trente_et_un_decembre(year))
}

/// Couverture d'une année civile par la **réunion** des inscriptions (AC-5,
/// AC-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Couverture {
    /// Tous les jours de l'année sont couverts.
    Full,
    /// Une partie seulement.
    Partial,
    /// Aucun jour.
    None,
}

impl Couverture {
    /// Représentation JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Partial => "partial",
            Self::None => "none",
        }
    }
}

/// La couverture de l'année `year` par la réunion des inscriptions : deux
/// inscriptions jointives (la seconde commence le lendemain de la fin de la
/// première) ne laissent aucun trou.
pub fn couverture(inscriptions: &[Inscription], year: i32) -> Couverture {
    let mut plages: Vec<(NaiveDate, NaiveDate)> = inscriptions
        .iter()
        .filter_map(|i| plage_dans_l_annee(i, year))
        .collect();
    if plages.is_empty() {
        return Couverture::None;
    }
    plages.sort();
    let (debut, mut fin) = plages[0];
    if debut != premier_janvier(year) {
        return Couverture::Partial;
    }
    for &(d, f) in &plages[1..] {
        if d > lendemain(fin) {
            break;
        }
        fin = fin.max(f);
    }
    if fin == trente_et_un_decembre(year) {
        Couverture::Full
    } else {
        Couverture::Partial
    }
}

/// **La première année assujettie réglée** (Story 82-3b, AC-1) : la plus petite
/// année réglée (`annees`) dont au moins un jour est couvert par une
/// inscription ([`couverture`] vaut [`Couverture::Full`] ou
/// [`Couverture::Partial`]) ; `None` si aucune. C'est la borne basse du
/// recodage des écritures sans code TVA (conception § 8, point 2 ; § 11,
/// risque 7 : la concordance se borne aux années assujetties réglées).
pub fn premiere_annee_assujettie_reglee(
    inscriptions: &[Inscription],
    annees: &[ReglageAnnee],
) -> Option<i32> {
    annees
        .iter()
        .map(|a| a.year)
        .filter(|y| couverture(inscriptions, *y) != Couverture::None)
        .min()
}

/// Où s'arrête un décompte de périodes complètes (AC-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArretDecompte {
    /// Sur une année non réglée ou partiellement couverte : l'historique
    /// antérieur à Kesh, inconnu.
    AnneeInconnue,
    /// Sur une année connue qui ne satisfait pas le prédicat.
    AnneeNonConforme,
}

/// Le résultat de [`periodes_completes_consecutives`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decompte {
    /// Nombre d'années complètes consécutives satisfaisant le prédicat.
    pub periodes: u32,
    /// Ce qui a arrêté le décompte.
    pub arret: ArretDecompte,
}

impl Decompte {
    /// La nature de l'avertissement d'un décompte insuffisant : `exception` s'il
    /// s'est arrêté sur une année connue, `to_verify` sur une année inconnue.
    fn nature(&self) -> Nature {
        match self.arret {
            ArretDecompte::AnneeNonConforme => Nature::Exception,
            ArretDecompte::AnneeInconnue => Nature::ToVerify,
        }
    }
}

/// Compte, en remontant depuis l'année `fin`, les **périodes complètes**
/// consécutives qui satisfont `predicat` (AC-5) : une année est une période
/// complète si elle est réglée **et** entièrement couverte par la réunion des
/// inscriptions (art. 78 al. 3 OTVA).
pub fn periodes_completes_consecutives(
    annees: &[ReglageAnnee],
    inscriptions: &[Inscription],
    fin: i32,
    predicat: impl Fn(&ReglageAnnee) -> bool,
) -> Decompte {
    let mut periodes = 0;
    let mut year = fin;
    loop {
        let Some(r) = reglage(annees, year) else {
            return Decompte {
                periodes,
                arret: ArretDecompte::AnneeInconnue,
            };
        };
        if couverture(inscriptions, year) != Couverture::Full {
            return Decompte {
                periodes,
                arret: ArretDecompte::AnneeInconnue,
            };
        }
        if !predicat(r) {
            return Decompte {
                periodes,
                arret: ArretDecompte::AnneeNonConforme,
            };
        }
        periodes += 1;
        year -= 1;
    }
}

// ---------------------------------------------------------------------------
// Statut à une date
// ---------------------------------------------------------------------------

/// Pourquoi une date n'est pas assujettie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifNonAssujetti {
    /// Aucune inscription ne couvre la date.
    HorsInscription,
    /// Une inscription la couvre, mais son année n'est pas réglée.
    AnneeNonReglee,
}

impl MotifNonAssujetti {
    /// Représentation JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HorsInscription => "not_registered",
            Self::AnneeNonReglee => "year_not_set",
        }
    }
}

/// Le statut TVA d'une société à une date (AC-9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatutTva {
    /// La date n'est pas assujettie.
    NonAssujetti { motif: MotifNonAssujetti },
    /// La date est assujettie : l'inscription qui la couvre et le réglage de
    /// son année.
    Assujetti {
        inscription: Inscription,
        reglage: ReglageAnnee,
    },
}

/// Story 87-8 — faut-il confirmer le statut TVA avant de valider une facture portant
/// `tva` ? Hors inscription, seulement si elle porte de la TVA ; année non réglée,
/// toujours : même sans TVA (vente exclue ou exonérée), elle manquerait au décompte.
pub fn statut_a_confirmer(statut: &StatutTva, tva: Decimal) -> Option<MotifNonAssujetti> {
    let StatutTva::NonAssujetti { motif } = statut else {
        return None;
    };
    let a_confirmer = match motif {
        MotifNonAssujetti::HorsInscription => tva > Decimal::ZERO,
        MotifNonAssujetti::AnneeNonReglee => true,
    };
    a_confirmer.then_some(*motif)
}

/// L'inscription qui couvre `date` (bornes incluses), ou `None`. **Seule**
/// écriture du prédicat « une inscription couvre ce jour » (Story 83-1a,
/// AC-13, C-1-24) : [`statut_a_la_date`], les bornes assujetties et les jours
/// inscrits du formulaire (`vat_form`) l'appellent.
pub fn inscription_a_la_date(
    inscriptions: &[Inscription],
    date: NaiveDate,
) -> Option<&Inscription> {
    inscriptions
        .iter()
        .find(|i| i.du <= date && i.au.is_none_or(|au| date <= au))
}

/// Le réglage en vigueur à une date (AC-9) : assujettie si une inscription la
/// couvre (bornes incluses) **et** que son année civile est réglée.
pub fn statut_a_la_date(
    inscriptions: &[Inscription],
    annees: &[ReglageAnnee],
    date: NaiveDate,
) -> StatutTva {
    let Some(inscription) = inscription_a_la_date(inscriptions, date) else {
        return StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::HorsInscription,
        };
    };
    match reglage(annees, date.year()) {
        Some(r) => StatutTva::Assujetti {
            inscription: inscription.clone(),
            reglage: r.clone(),
        },
        None => StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::AnneeNonReglee,
        },
    }
}

// ---------------------------------------------------------------------------
// Avertissements et refus
// ---------------------------------------------------------------------------

/// Nature d'un avertissement (AC-7, C-3-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Nature {
    /// Une règle calculée sur les données de Kesh n'est pas respectée : un motif
    /// est exigé (exception accordée par l'AFC).
    Exception,
    /// La règle dépend de données que Kesh n'a pas : à vérifier, sans motif.
    ToVerify,
    /// Conséquence à connaître, sans règle enfreinte.
    Information,
}

impl Nature {
    /// Représentation JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Exception => "exception",
            Self::ToVerify => "to_verify",
            Self::Information => "information",
        }
    }
}

/// Les codes d'avertissement : **liste close** (AC-16), dix-sept pour une année
/// et deux pour une inscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CodeAvertissement {
    NetTaxRateTooEarly,
    NetTaxRateThresholds,
    EffectiveTooEarly,
    FlatRateTooShort,
    FlatRatePeriodicityUnconfirmed,
    NewRegistrantNetTaxRate,
    AnnouncementDeadlinePassed,
    YearlyTooShort,
    YearlyReturnTooEarly,
    YearlyConditions,
    MonthlyConditions,
    ConsiderationTooShort,
    ReceivedNotAuthorized,
    MidYearChange,
    /// Émis pour un changement de **méthode**, ou de mode entre deux années dont
    /// l'une n'est pas en méthode effective (Story 87-3a, AC-14 : un changement de
    /// mode en méthode effective a ses écritures proposées) ; gardé dans la liste
    /// close pour ne pas changer le contrat.
    TransitionEntriesNotProposed,
    YearNotRegistered,
    YearPartiallyRegistered,
    RegistrationYearsNotSet,
    ExemptionThreshold,
}

impl CodeAvertissement {
    /// Les dix-neuf codes, dans l'ordre de déclaration.
    pub const ALL: [CodeAvertissement; 19] = [
        Self::NetTaxRateTooEarly,
        Self::NetTaxRateThresholds,
        Self::EffectiveTooEarly,
        Self::FlatRateTooShort,
        Self::FlatRatePeriodicityUnconfirmed,
        Self::NewRegistrantNetTaxRate,
        Self::AnnouncementDeadlinePassed,
        Self::YearlyTooShort,
        Self::YearlyReturnTooEarly,
        Self::YearlyConditions,
        Self::MonthlyConditions,
        Self::ConsiderationTooShort,
        Self::ReceivedNotAuthorized,
        Self::MidYearChange,
        Self::TransitionEntriesNotProposed,
        Self::YearNotRegistered,
        Self::YearPartiallyRegistered,
        Self::RegistrationYearsNotSet,
        Self::ExemptionThreshold,
    ];

    /// Représentation JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NetTaxRateTooEarly => "NET_TAX_RATE_TOO_EARLY",
            Self::NetTaxRateThresholds => "NET_TAX_RATE_THRESHOLDS",
            Self::EffectiveTooEarly => "EFFECTIVE_TOO_EARLY",
            Self::FlatRateTooShort => "FLAT_RATE_TOO_SHORT",
            Self::FlatRatePeriodicityUnconfirmed => "FLAT_RATE_PERIODICITY_UNCONFIRMED",
            Self::NewRegistrantNetTaxRate => "NEW_REGISTRANT_NET_TAX_RATE",
            Self::AnnouncementDeadlinePassed => "ANNOUNCEMENT_DEADLINE_PASSED",
            Self::YearlyTooShort => "YEARLY_TOO_SHORT",
            Self::YearlyReturnTooEarly => "YEARLY_RETURN_TOO_EARLY",
            Self::YearlyConditions => "YEARLY_CONDITIONS",
            Self::MonthlyConditions => "MONTHLY_CONDITIONS",
            Self::ConsiderationTooShort => "CONSIDERATION_TOO_SHORT",
            Self::ReceivedNotAuthorized => "RECEIVED_NOT_AUTHORIZED",
            Self::MidYearChange => "MID_YEAR_CHANGE",
            Self::TransitionEntriesNotProposed => "TRANSITION_ENTRIES_NOT_PROPOSED",
            Self::YearNotRegistered => "YEAR_NOT_REGISTERED",
            Self::YearPartiallyRegistered => "YEAR_PARTIALLY_REGISTERED",
            Self::RegistrationYearsNotSet => "REGISTRATION_YEARS_NOT_SET",
            Self::ExemptionThreshold => "EXEMPTION_THRESHOLD",
        }
    }

    /// Les noms des paramètres que porte l'avertissement (`params`), et donc les
    /// variables de son libellé dans les quatre catalogues (C-3-30).
    pub fn parametres(&self) -> &'static [&'static str] {
        match self {
            Self::RegistrationYearsNotSet => &["years"],
            Self::ExemptionThreshold => &[],
            _ => &["year"],
        }
    }

    /// `true` pour un avertissement **de changement** : il compare l'année à
    /// l'année précédente réglée, et se réévalue pour les années suivantes.
    pub fn est_de_changement(&self) -> bool {
        matches!(
            self,
            Self::NetTaxRateTooEarly
                | Self::EffectiveTooEarly
                | Self::FlatRateTooShort
                | Self::YearlyTooShort
                | Self::ConsiderationTooShort
                | Self::AnnouncementDeadlinePassed
                | Self::TransitionEntriesNotProposed
                | Self::YearlyReturnTooEarly
        )
    }
}

/// Un avertissement : `{ code, nature, params }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Avertissement {
    pub code: CodeAvertissement,
    pub nature: Nature,
    /// L'année évaluée (`params.year`) : portée par tout avertissement d'année.
    pub year: Option<i32>,
    /// Les années citées (`params.years`), triées.
    pub years: Vec<i32>,
}

impl Avertissement {
    fn annee(code: CodeAvertissement, nature: Nature, year: i32) -> Self {
        Self {
            code,
            nature,
            year: Some(year),
            years: Vec::new(),
        }
    }

    fn cle(&self) -> (CodeAvertissement, Option<i32>, Nature) {
        (self.code, self.year, self.nature)
    }
}

/// Les codes de refus `VAT_*` : liste close (AC-16). `VAT_SETTINGS_REASON_REQUIRED`
/// y figure bien que l'API le décide, pour que l'écran le traduise aussi.
pub const CODES_REFUS: [&str; 5] = [
    "VAT_PERIODICITY_INCOMPATIBLE",
    "VAT_FLAT_RATE_NOT_ALLOWED",
    "VAT_REGISTRATION_OVERLAP",
    "VAT_YEAR_FILED",
    "VAT_SETTINGS_REASON_REQUIRED",
];

/// Un refus de droit (l'impossible, AC-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refus {
    /// Périodicité hors de la liste de la méthode (art. 35 al. 1 LTVA).
    PeriodiciteIncompatible {
        method: VatMethod,
        periodicity: VatPeriodicity,
    },
    /// Taux forfaitaire pour une société qui n'est pas de type `Association`.
    /// La loi ouvre la méthode aux collectivités publiques, aux associations et
    /// aux fondations (art. 37 al. 5 LTVA ; art. 97 OTVA) ; Kesh ne modélise que
    /// la deuxième catégorie (`companies.org_type`) : sa limite, plus étroite
    /// que la loi, se dit séparément de la règle.
    TauxForfaitaireRefuse,
    /// Deux inscriptions de la société se chevauchent.
    ChevauchementInscription { autre: Option<i64> },
    /// L'année porte une période déposée (eCH-0217 TVA-0002).
    AnneeDeposee { year: i32 },
}

impl Refus {
    /// Le code d'erreur de l'API.
    pub fn code(&self) -> &'static str {
        match self {
            Self::PeriodiciteIncompatible { .. } => CODES_REFUS[0],
            Self::TauxForfaitaireRefuse => CODES_REFUS[1],
            Self::ChevauchementInscription { .. } => CODES_REFUS[2],
            Self::AnneeDeposee { .. } => CODES_REFUS[3],
        }
    }
}

impl fmt::Display for Refus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PeriodiciteIncompatible {
                method,
                periodicity,
            } => {
                let admises: Vec<&str> = periodicites_admises(*method)
                    .iter()
                    .map(|p| p.as_str())
                    .collect();
                write!(
                    f,
                    "la périodicité « {periodicity} » n'est pas admise pour la méthode « {method} » \
                     (admises : {} ; art. 35 al. 1 LTVA)",
                    admises.join(", ")
                )
            }
            Self::TauxForfaitaireRefuse => f.write_str(
                "la méthode des taux forfaitaires est réservée aux collectivités publiques, \
                 aux associations et aux fondations (art. 37 al. 5 LTVA ; art. 97 OTVA) ; \
                 Kesh ne l'offre aujourd'hui qu'aux sociétés de type Association",
            ),
            Self::ChevauchementInscription { .. } => {
                f.write_str("cette inscription chevauche une autre inscription de la société")
            }
            Self::AnneeDeposee { year } => write!(
                f,
                "l'année {year} porte une période déposée : sa méthode, sa périodicité, son mode \
                 et sa couverture ne changent plus (eCH-0217 TVA-0002)"
            ),
        }
    }
}

/// Un refus de validation qui nomme son champ (nom camelCase de l'API).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErreurChamp {
    pub champ: &'static str,
    pub message: String,
}

impl ErreurChamp {
    fn new(champ: &'static str, message: impl Into<String>) -> Self {
        Self {
            champ,
            message: message.into(),
        }
    }
}

impl fmt::Display for ErreurChamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} : {}", self.champ, self.message)
    }
}

/// Longueur maximale de la référence de l'AFC (schéma `VARCHAR(64)`).
pub const AFC_REFERENCE_MAX_LEN: usize = 64;

/// Validation des champs d'une année, **avant** toute lecture en base (ordre de
/// l'AC-6, C-3-25) : champs d'autorisation réservés au mode reçu (art. 39 al. 2
/// LTVA, C-3-10), référence non blanche et de 64 caractères au plus **une fois
/// rognée**. Rend la référence rognée, celle qui s'enregistre : le rognage se
/// fait une seule fois, ici, avant le contrôle de longueur.
pub fn valider_champs_annee(
    consideration: VatConsideration,
    received_authorized_on: Option<NaiveDate>,
    afc_reference: Option<&str>,
) -> Result<Option<String>, ErreurChamp> {
    let afc_reference = afc_reference.map(str::trim);
    if let Some(r) = afc_reference {
        if r.is_empty() {
            return Err(ErreurChamp::new(
                "afcReference",
                "la référence ne peut être blanche",
            ));
        }
        if r.chars().count() > AFC_REFERENCE_MAX_LEN {
            return Err(ErreurChamp::new(
                "afcReference",
                format!("la référence ne peut dépasser {AFC_REFERENCE_MAX_LEN} caractères"),
            ));
        }
    }
    if consideration == VatConsideration::Agreed {
        if received_authorized_on.is_some() {
            return Err(ErreurChamp::new(
                "receivedAuthorizedOn",
                "l'autorisation de l'AFC ne vaut que pour le mode reçu (art. 39 al. 2 LTVA)",
            ));
        }
        if afc_reference.is_some() {
            return Err(ErreurChamp::new(
                "afcReference",
                "la référence de l'AFC ne vaut que pour le mode reçu (art. 39 al. 2 LTVA)",
            ));
        }
    }
    Ok(afc_reference.map(str::to_string))
}

/// Longueur maximale d'un numéro TVA étranger normalisé (`vat_number VARCHAR(20)`).
pub const NUMERO_ETRANGER_MAX_LEN: usize = 20;

/// Validation des champs d'une inscription, avant toute lecture en base : fin
/// pas avant le début, numéro TVA valide. Rend le numéro **normalisé**.
///
/// Par juridiction (Story 81-1c, AC-2) : pour `CH`, `CheNumber` (forme
/// `CHE` + 9 chiffres, modulo 11) ; pour une autre juridiction, le numéro rogné et
/// mis en majuscules, de 2 à 20 lettres ASCII ou chiffres (`^[A-Z0-9]{2,20}$`,
/// comme la contrainte de la base).
pub fn valider_champs_inscription(
    juridiction: Juridiction,
    du: NaiveDate,
    au: Option<NaiveDate>,
    numero: &str,
) -> Result<String, ErreurChamp> {
    if au.is_some_and(|au| au < du) {
        return Err(ErreurChamp::new(
            "registeredTo",
            "la fin de l'inscription ne peut précéder son début",
        ));
    }
    if juridiction.est_suisse() {
        return CheNumber::new(numero)
            .map(|n| n.as_str().to_string())
            .map_err(|e| ErreurChamp::new("vatNumber", e.to_string()));
    }
    numero_tva_etranger(numero).ok_or_else(|| {
        ErreurChamp::new(
            "vatNumber",
            format!(
                "numéro TVA « {numero} » invalide pour {juridiction} : 2 à \
                 {NUMERO_ETRANGER_MAX_LEN} lettres ou chiffres"
            ),
        )
    })
}

/// La règle d'un numéro TVA **étranger** (Story 85-4a, AC-11 : extraite de
/// [`valider_champs_inscription`] sans changer ce qu'elle accepte) : rogné, en
/// majuscules, de 2 à [`NUMERO_ETRANGER_MAX_LEN`] lettres ASCII ou chiffres.
/// **Seule** écriture de la règle, partagée par l'inscription et le contact.
pub fn numero_tva_etranger(numero: &str) -> Option<String> {
    let n = numero.trim().to_ascii_uppercase();
    ((2..=NUMERO_ETRANGER_MAX_LEN).contains(&n.len())
        && n.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()))
    .then_some(n)
}

/// Le numéro TVA d'un **contact** (Story 85-4a, AC-11, C-4a-14), normalisé :
/// espaces, points et tirets retirés, majuscules (pré-traitement propre au
/// contact) ; un numéro qui commence par `CHE` se contrôle par [`CheNumber`]
/// (forme, modulo 11, suffixe `TVA`/`MWST`/`IVA`/`VAT` accepté puis retiré) et se
/// rend en forme normalisée `CHE` + 9 chiffres ; tout autre numéro suit
/// [`numero_tva_etranger`]. Refus : la **cause fermée**
/// [`NumeroTvaContactInvalide`] (revue de code P2, L-1 : l'appelant la traduit, il
/// ne recalcule ni le nettoyage ni le préfixe).
pub fn normaliser_numero_tva_contact(numero: &str) -> Result<String, NumeroTvaContactInvalide> {
    let nettoye: String = numero
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '.' && *c != '-')
        .collect::<String>()
        .to_uppercase();
    if nettoye.starts_with("CHE") {
        return CheNumber::new(&nettoye)
            .map(|n| n.as_str().to_string())
            .map_err(|_| NumeroTvaContactInvalide::FormeSuisse);
    }
    numero_tva_etranger(&nettoye).ok_or(NumeroTvaContactInvalide::FormeEtrangere)
}

/// La cause du refus d'un numéro TVA de contact ([`normaliser_numero_tva_contact`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumeroTvaContactInvalide {
    /// Le numéro commence par `CHE` : forme ou chiffre de contrôle faux.
    FormeSuisse,
    /// Tout autre numéro : pas 2 à [`NUMERO_ETRANGER_MAX_LEN`] lettres ou chiffres.
    FormeEtrangere,
}

impl NumeroTvaContactInvalide {
    /// La valeur de `details.reason` (`swiss_format`, `foreign_format`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FormeSuisse => "swiss_format",
            Self::FormeEtrangere => "foreign_format",
        }
    }
}

// ---------------------------------------------------------------------------
// Évaluation d'un état
// ---------------------------------------------------------------------------

/// Les avertissements d'année de l'année `n` dans un état. `tout = false` :
/// seuls les avertissements de changement (années suivantes réévaluées).
fn avertissements_de_l_annee(
    annees: &[ReglageAnnee],
    inscriptions: &[Inscription],
    n: i32,
    aujourd_hui: NaiveDate,
    tout: bool,
) -> Vec<Avertissement> {
    use CodeAvertissement as C;
    let Some(r) = reglage(annees, n) else {
        return Vec::new();
    };
    let mut v = Vec::new();
    let decompte = |pred: &dyn Fn(&ReglageAnnee) -> bool| {
        periodes_completes_consecutives(annees, inscriptions, n - 1, pred)
    };
    if let Some(p) = reglage(annees, n - 1) {
        let mut trop_tot = |code, min: u32, pred: &dyn Fn(&ReglageAnnee) -> bool| {
            let d = decompte(pred);
            if d.periodes < min {
                v.push(Avertissement::annee(code, d.nature(), n));
            }
        };
        if r.method == VatMethod::NetTaxRate && p.method == VatMethod::Effective {
            trop_tot(
                C::NetTaxRateTooEarly,
                PERIODES_MIN_EFFECTIVE_AVANT_TDFN,
                &|a| a.method == VatMethod::Effective,
            );
        }
        if r.method == VatMethod::Effective && p.method == VatMethod::NetTaxRate {
            trop_tot(
                C::EffectiveTooEarly,
                PERIODES_MIN_TDFN_AVANT_EFFECTIVE,
                &|a| a.method == VatMethod::NetTaxRate,
            );
        }
        if p.method == VatMethod::FlatRate && r.method != VatMethod::FlatRate {
            trop_tot(C::FlatRateTooShort, PERIODES_MIN_TAUX_FORFAITAIRE, &|a| {
                a.method == VatMethod::FlatRate
            });
        }
        if p.periodicity == VatPeriodicity::Yearly && r.periodicity != VatPeriodicity::Yearly {
            trop_tot(C::YearlyTooShort, PERIODES_MIN_ANNUEL, &|a| {
                a.periodicity == VatPeriodicity::Yearly
            });
        }
        if p.consideration != r.consideration {
            let ancien = p.consideration;
            trop_tot(C::ConsiderationTooShort, PERIODES_MIN_MODE, &|a| {
                a.consideration == ancien
            });
        }
        let annuel = |a: &ReglageAnnee| a.periodicity == VatPeriodicity::Yearly;
        let echeance = premier_janvier(n)
            .checked_add_days(Days::new(DELAI_ANNONCE_JOURS))
            .unwrap_or(NaiveDate::MAX);
        if (r.method != p.method || annuel(r) != annuel(p)) && aujourd_hui > echeance {
            v.push(Avertissement::annee(
                C::AnnouncementDeadlinePassed,
                Nature::ToVerify,
                n,
            ));
        }
        // Story 87-3a (AC-14) — émis pour un changement de **méthode**, et pour un
        // changement de mode entre deux années dont l'une n'est pas en méthode
        // effective (revue P2, L-2 : la transition n'y est pas proposée,
        // `method_not_served`). Kesh propose les écritures d'un changement de
        // mode en méthode effective (`GET /api/v1/vat-transitions/{year}`) ; les
        // transitions de méthode (art. 79, 81 et 107 OTVA) restent sans
        // proposition jusqu'à leur epic.
        let effective = |a: &ReglageAnnee| a.method == VatMethod::Effective;
        if r.method != p.method
            || (r.consideration != p.consideration && !(effective(r) && effective(p)))
        {
            v.push(Avertissement::annee(
                C::TransitionEntriesNotProposed,
                Nature::Information,
                n,
            ));
        }
    }
    // Retour à l'annuel : `N` annuelle, `N-1` non connue en annuel ; la plus
    // récente année annuelle connue parmi `N-3 … N-2` est suivie d'une année non
    // annuelle (exception) ou non réglée (à vérifier). « Connue » = réglée,
    // quelle que soit sa couverture (C-3-21).
    let prec_annuelle =
        reglage(annees, n - 1).is_some_and(|p| p.periodicity == VatPeriodicity::Yearly);
    if r.periodicity == VatPeriodicity::Yearly && !prec_annuelle {
        let plus_ancienne = n - PERIODES_AVANT_RETOUR_ANNUEL as i32;
        for k in (plus_ancienne..=n - 2).rev() {
            if reglage(annees, k).is_some_and(|a| a.periodicity == VatPeriodicity::Yearly) {
                let nature = if reglage(annees, k + 1).is_some() {
                    Nature::Exception
                } else {
                    Nature::ToVerify
                };
                v.push(Avertissement::annee(C::YearlyReturnTooEarly, nature, n));
                break;
            }
        }
    }
    if !tout {
        return v;
    }
    if r.method == VatMethod::NetTaxRate {
        v.push(Avertissement::annee(
            C::NetTaxRateThresholds,
            Nature::ToVerify,
            n,
        ));
        // Nouvel assujettissement l'année `N` : une inscription qui commence en
        // `N` et n'est pas jointive à une autre (C-3-19, C-3-21).
        let nouvel = inscriptions.iter().any(|i| {
            i.du.year() == n
                && !inscriptions
                    .iter()
                    .any(|j| j.au.is_some_and(|au| lendemain(au) == i.du))
        });
        if nouvel {
            v.push(Avertissement::annee(
                C::NewRegistrantNetTaxRate,
                Nature::ToVerify,
                n,
            ));
        }
    }
    if r.method == VatMethod::FlatRate && r.periodicity != VatPeriodicity::Yearly {
        v.push(Avertissement::annee(
            C::FlatRatePeriodicityUnconfirmed,
            Nature::ToVerify,
            n,
        ));
    }
    match r.periodicity {
        VatPeriodicity::Yearly => v.push(Avertissement::annee(
            C::YearlyConditions,
            Nature::ToVerify,
            n,
        )),
        VatPeriodicity::Monthly => v.push(Avertissement::annee(
            C::MonthlyConditions,
            Nature::ToVerify,
            n,
        )),
        _ => {}
    }
    if r.consideration == VatConsideration::Received && r.received_authorized_on.is_none() {
        v.push(Avertissement::annee(
            C::ReceivedNotAuthorized,
            Nature::Exception,
            n,
        ));
    }
    match couverture(inscriptions, n) {
        Couverture::None => v.push(Avertissement::annee(
            C::YearNotRegistered,
            Nature::Information,
            n,
        )),
        Couverture::Partial => v.push(Avertissement::annee(
            C::YearPartiallyRegistered,
            Nature::Information,
            n,
        )),
        Couverture::Full => {}
    }
    v
}

/// Les avertissements d'année d'un état, pour une liste d'années à évaluer
/// (`année → tout`).
fn evaluer(
    annees: &[ReglageAnnee],
    inscriptions: &[Inscription],
    cibles: &BTreeMap<i32, bool>,
    aujourd_hui: NaiveDate,
) -> Vec<Avertissement> {
    cibles
        .iter()
        .flat_map(|(&n, &tout)| {
            avertissements_de_l_annee(annees, inscriptions, n, aujourd_hui, tout)
        })
        .collect()
}

/// Ajoute aux cibles une année `n` (`tout`) et les trois suivantes réglées,
/// réévaluées par les seuls avertissements de changement.
fn cibler(cibles: &mut BTreeMap<i32, bool>, annees: &[&[ReglageAnnee]], n: i32) {
    let tout = cibles.entry(n).or_insert(true);
    *tout = true;
    let plus_longue = PERIODES_MIN_EFFECTIVE_AVANT_TDFN.max(PERIODES_AVANT_RETOUR_ANNUEL) as i32;
    for k in n + 1..=n + plus_longue {
        if annees.iter().any(|a| reglage(a, k).is_some()) {
            cibles.entry(k).or_insert(false);
        }
    }
}

/// Les avertissements de l'état après moins ceux de l'état avant, à la clé
/// `(code, année, nature)` (C-3-24, C-3-28).
fn difference(avant: Vec<Avertissement>, apres: Vec<Avertissement>) -> Vec<Avertissement> {
    let deja: BTreeSet<_> = avant.iter().map(Avertissement::cle).collect();
    apres
        .into_iter()
        .filter(|a| !deja.contains(&a.cle()))
        .collect()
}

// ---------------------------------------------------------------------------
// Contrôle d'une mutation d'année
// ---------------------------------------------------------------------------

/// Une mutation d'année.
#[derive(Debug, Clone, Copy)]
pub enum OperationAnnee<'a> {
    Creation {
        proposee: &'a ReglageAnnee,
    },
    Modification {
        avant: &'a ReglageAnnee,
        proposee: &'a ReglageAnnee,
    },
    Suppression {
        avant: &'a ReglageAnnee,
    },
}

impl OperationAnnee<'_> {
    fn year(&self) -> i32 {
        match self {
            Self::Creation { proposee } | Self::Modification { proposee, .. } => proposee.year,
            Self::Suppression { avant } => avant.year,
        }
    }
}

/// Le contexte d'une mutation d'année, lu sous le verrou de société.
#[derive(Debug, Clone, Copy)]
pub struct ContexteAnnee<'a> {
    /// Les années de la société **telles qu'en base** (l'année mutée comprise
    /// si elle existe).
    pub annees: &'a [ReglageAnnee],
    /// Les inscriptions de la société.
    pub inscriptions: &'a [Inscription],
    /// `true` si la société est une association (`org_type = Association`).
    pub est_association: bool,
    /// Le jour de l'enregistrement (horloge de Zurich).
    pub aujourd_hui: NaiveDate,
    /// `true` si l'année porte une période déposée (AC-8).
    pub annee_deposee: bool,
}

/// Contrôle une mutation d'année (AC-6, AC-7) : le refus de droit, dans l'ordre
/// `VAT_YEAR_FILED`, `VAT_FLAT_RATE_NOT_ALLOWED`, `VAT_PERIODICITY_INCOMPATIBLE`,
/// ou la liste des avertissements **neufs** (par différence) et d'opération.
///
/// Les refus de validation des champs sont faits avant, par
/// [`valider_champs_annee`].
pub fn controler_annee(
    operation: OperationAnnee<'_>,
    contexte: ContexteAnnee<'_>,
) -> Result<Vec<Avertissement>, Refus> {
    let n = operation.year();
    // --- refus ---
    let deposee_touchee = match operation {
        OperationAnnee::Creation { .. } | OperationAnnee::Suppression { .. } => true,
        OperationAnnee::Modification { avant, proposee } => avant.gouverne_autrement(proposee),
    };
    if contexte.annee_deposee && deposee_touchee {
        return Err(Refus::AnneeDeposee { year: n });
    }
    let devient_forfaitaire = match operation {
        OperationAnnee::Creation { proposee } => proposee.method == VatMethod::FlatRate,
        OperationAnnee::Modification { avant, proposee } => {
            proposee.method == VatMethod::FlatRate && avant.method != VatMethod::FlatRate
        }
        OperationAnnee::Suppression { .. } => false,
    };
    if devient_forfaitaire && !contexte.est_association {
        return Err(Refus::TauxForfaitaireRefuse);
    }
    if let OperationAnnee::Creation { proposee } | OperationAnnee::Modification { proposee, .. } =
        operation
        && !periodicites_admises(proposee.method).contains(&proposee.periodicity)
    {
        return Err(Refus::PeriodiciteIncompatible {
            method: proposee.method,
            periodicity: proposee.periodicity,
        });
    }

    // --- états avant et après ---
    let avant: Vec<ReglageAnnee> = contexte.annees.to_vec();
    let mut apres: Vec<ReglageAnnee> = avant.iter().filter(|a| a.year != n).cloned().collect();
    if let OperationAnnee::Creation { proposee } | OperationAnnee::Modification { proposee, .. } =
        operation
    {
        apres.push(proposee.clone());
    }
    let mut cibles = BTreeMap::new();
    cibler(&mut cibles, &[&avant, &apres], n);
    let mut out = Vec::new();

    // --- avertissement d'opération ---
    let regime_change = match operation {
        OperationAnnee::Modification { avant, proposee } => avant.change_de_regime(proposee),
        OperationAnnee::Suppression { .. } => true,
        OperationAnnee::Creation { .. } => false,
    };
    if regime_change && contexte.aujourd_hui >= premier_janvier(n) {
        out.push(Avertissement::annee(
            CodeAvertissement::MidYearChange,
            Nature::Exception,
            n,
        ));
    }

    out.extend(difference(
        evaluer(&avant, contexte.inscriptions, &cibles, contexte.aujourd_hui),
        evaluer(&apres, contexte.inscriptions, &cibles, contexte.aujourd_hui),
    ));
    Ok(out)
}

// ---------------------------------------------------------------------------
// Contrôle d'une mutation d'inscription
// ---------------------------------------------------------------------------

/// Une mutation d'inscription.
#[derive(Debug, Clone, Copy)]
pub enum OperationInscription<'a> {
    Creation {
        proposee: &'a Inscription,
    },
    Modification {
        avant: &'a Inscription,
        proposee: &'a Inscription,
    },
    Suppression {
        avant: &'a Inscription,
    },
}

impl<'a> OperationInscription<'a> {
    fn avant(&self) -> Option<&'a Inscription> {
        match *self {
            Self::Creation { .. } => None,
            Self::Modification { avant, .. } | Self::Suppression { avant } => Some(avant),
        }
    }

    fn apres(&self) -> Option<&'a Inscription> {
        match *self {
            Self::Creation { proposee } | Self::Modification { proposee, .. } => Some(proposee),
            Self::Suppression { .. } => None,
        }
    }
}

/// Le contexte d'une mutation d'inscription, lu sous le verrou de société.
#[derive(Debug, Clone, Copy)]
pub struct ContexteInscription<'a> {
    /// Les inscriptions de la société telles qu'en base.
    pub inscriptions: &'a [Inscription],
    /// Les années réglées de la société.
    pub annees: &'a [ReglageAnnee],
    /// Le jour de l'enregistrement (horloge de Zurich).
    pub aujourd_hui: NaiveDate,
    /// Les années **déposées** parmi celles que rend [`annees_touchees`].
    pub annees_deposees: &'a BTreeSet<i32>,
}

/// Les années **réglées** dont la couverture change entre deux plages (un jour
/// de la différence symétrique) : celles que l'API soumet à
/// `year_has_filed_period`. La différence est infinie quand une borne vaut
/// `None`, mais une année déposée est toujours réglée : la restriction aux
/// années réglées ne laisse rien échapper (C-3-21).
pub fn annees_touchees(
    avant: Option<&Inscription>,
    apres: Option<&Inscription>,
    annees: &[ReglageAnnee],
) -> Vec<i32> {
    let mut v: Vec<i32> = annees
        .iter()
        .map(|a| a.year)
        .filter(|&y| {
            avant.and_then(|i| plage_dans_l_annee(i, y))
                != apres.and_then(|i| plage_dans_l_annee(i, y))
        })
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Nombre maximal d'années que liste `REGISTRATION_YEARS_NOT_SET` : les
/// premières années sans réglage de l'inscription, dans l'ordre (revue de code
/// P1, L7). Cinquante couvre toute inscription réelle (une durée d'activité
/// entière) et borne le cas d'école d'une inscription du 1000-01-01.
pub const ANNEES_NON_REGLEES_MAX: usize = 50;

/// Contrôle une mutation d'inscription (AC-7, AC-10) : le refus de droit, dans
/// l'ordre `VAT_REGISTRATION_OVERLAP`, `VAT_YEAR_FILED`, ou les avertissements
/// neufs (par différence) et d'opération. Les refus de validation des champs
/// sont faits avant, par [`valider_champs_inscription`].
pub fn controler_inscription(
    operation: OperationInscription<'_>,
    contexte: ContexteInscription<'_>,
) -> Result<Vec<Avertissement>, Refus> {
    let ancienne = operation.avant();
    let nouvelle = operation.apres();
    let soi = ancienne.and_then(|a| a.id);
    let autres: Vec<&Inscription> = contexte
        .inscriptions
        .iter()
        .filter(|i| soi.is_none() || i.id != soi)
        .collect();
    if let Some(p) = nouvelle {
        let fin = p.au.unwrap_or(NaiveDate::MAX);
        if let Some(autre) = autres
            .iter()
            .find(|o| o.du <= fin && p.du <= o.au.unwrap_or(NaiveDate::MAX))
        {
            return Err(Refus::ChevauchementInscription { autre: autre.id });
        }
    }
    let touchees = annees_touchees(ancienne, nouvelle, contexte.annees);
    if let Some(&year) = touchees
        .iter()
        .find(|y| contexte.annees_deposees.contains(y))
    {
        return Err(Refus::AnneeDeposee { year });
    }

    // --- états avant et après ---
    let avant: Vec<Inscription> = contexte.inscriptions.to_vec();
    let mut apres: Vec<Inscription> = autres.into_iter().cloned().collect();
    if let Some(p) = nouvelle {
        apres.push(p.clone());
    }
    let mut cibles = BTreeMap::new();
    for &y in &touchees {
        cibler(&mut cibles, &[contexte.annees], y);
    }

    // --- avertissements d'opération ---
    let mut out = Vec::new();
    if let Some(p) = nouvelle {
        let fin = p.au.map_or_else(
            || contexte.aujourd_hui.year().max(p.du.year()),
            |au| au.year(),
        );
        // Bornée à `ANNEES_NON_REGLEES_MAX` (revue de code P1, L7) : une
        // inscription du 1000-01-01, admise par les bornes, n'emplit ni la
        // réponse, ni l'audit, ni l'écran de mille années.
        let non_reglees: Vec<i32> = (p.du.year()..=fin)
            .filter(|y| reglage(contexte.annees, *y).is_none())
            .take(ANNEES_NON_REGLEES_MAX)
            .collect();
        if !non_reglees.is_empty() {
            out.push(Avertissement {
                code: CodeAvertissement::RegistrationYearsNotSet,
                nature: Nature::Information,
                year: None,
                years: non_reglees,
            });
        }
        if ancienne.is_none_or(|a| a.du != p.du) {
            out.push(Avertissement {
                code: CodeAvertissement::ExemptionThreshold,
                nature: Nature::ToVerify,
                year: None,
                years: Vec::new(),
            });
        }
    }
    out.extend(difference(
        evaluer(contexte.annees, &avant, &cibles, contexte.aujourd_hui),
        evaluer(contexte.annees, &apres, &cibles, contexte.aujourd_hui),
    ));
    Ok(out)
}

/// `true` si l'un des avertissements exige un motif (nature `exception`).
pub fn exige_un_motif(avertissements: &[Avertissement]) -> bool {
    avertissements.iter().any(|a| a.nature == Nature::Exception)
}

#[cfg(test)]
#[path = "vat_settings_tests.rs"]
mod tests;
