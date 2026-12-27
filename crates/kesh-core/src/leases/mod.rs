//! Fiche de bail — la part **pure** (Story 80-1a, #223).
//!
//! Une fiche de bail lie un locataire (un contact) et un objet d'un immeuble ;
//! elle porte le loyer et le régime de ses charges avec leur **historique daté**,
//! la périodicité de la facturation (Story 80-4b), le compte du loyer, un code TVA
//! facultatif (Story 80-1c) et, pour information seulement, les autres éléments du
//! bail (préavis, termes de résiliation, taux de référence, IPC, garantie,
//! remarque, échéance notée).
//!
//! Ce module rassemble ce qui se décide **sans base** :
//!
//! - [`validate`] : les règles de la fiche, une variante de [`LeaseRuleError`]
//!   par règle (la route traduit chacune en son code `LEASE_*`) ;
//! - [`periode_de_la_grille`] : la période facturée qui contient un mois ;
//! - [`rent_at`] : le loyer en vigueur à une date — la ligne la plus récente dont
//!   la date est antérieure ou égale à cette date ; aucun avant l'entrée ;
//! - [`lease_state`] : l'état affiché (à venir, en cours, terminé), calculé et
//!   jamais stocké ; « archivé » prime et se décide chez l'appelant ;
//! - [`prochain_loyer_facturable`] et [`lease_vat_code_issue`] (Story 80-1c) :
//!   la date du prochain loyer, et l'avertissement du code TVA jugé à cette date ;
//! - [`periode_du_bail`], [`lignes_de_la_periode`] et
//!   [`facture_de_plusieurs_mois_admise`] (Story 80-5a) : la période facturée d'un
//!   bail, le loyer de chacun de ses mois, et la facture de plusieurs mois codée.
//!
//! Kesh ne calcule rien d'autre : ni adaptation du loyer, ni délai de
//! résiliation, ni écriture pour la garantie.

use chrono::{Datelike, Months, NaiveDate};
use rust_decimal::Decimal;

use crate::accounting::vat_lines::{
    CodeLu, RaisonHorsMethode, RefusDeCodeDeVente, ServiceDocumentsCodes, code_de_vente_admis,
    premier_refus_de_fond, service_documents_codes,
};
use crate::accounting::vat_settings::{MotifNonAssujetti, StatutTva};
use crate::exchange_rates::{first_of_month, next_month};

/// Longueur maximale (en caractères) de l'échéance notée (`dueTerms`).
pub const MAX_DUE_TERMS_LEN: usize = 255;
/// Longueur maximale des termes de résiliation.
pub const MAX_TERMINATION_TERMS_LEN: usize = 255;
/// Longueur maximale de l'IPC à la signature.
pub const MAX_CPI_LEN: usize = 64;
/// Longueur maximale du nom de la banque de la garantie.
pub const MAX_DEPOSIT_BANK_LEN: usize = 255;
/// Longueur maximale de la remarque.
pub const MAX_REMARK_LEN: usize = 2000;
/// Nombre maximal de lignes de l'historique du loyer.
pub const MAX_RENTS: usize = 120;
/// Préavis maximal, en mois.
pub const MAX_NOTICE_MONTHS: i32 = 24;
/// Les périodicités admises, en mois.
pub const BILLING_MONTHS: [i32; 4] = [1, 3, 6, 12];
/// Nombre maximal de décimales d'un montant (loyer, garantie) et du taux de
/// référence : celui des colonnes `DECIMAL(19,2)` et `DECIMAL(4,2)`.
pub const MAX_SCALE: u32 = 2;

/// Plafond d'un montant (loyer, garantie) : 1 000 000 000, comme les prix.
pub fn max_amount() -> Decimal {
    Decimal::from(1_000_000_000_i64)
}

/// Plafond du taux de référence : 20 (%).
pub fn max_reference_rate() -> Decimal {
    Decimal::from(20)
}

/// Le régime des charges d'une ligne de montants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargesRegime {
    /// Comprises dans le loyer.
    Included,
    /// Forfait en plus du loyer.
    Flat,
    /// Acompte en plus du loyer, à décompter.
    Advance,
    /// Au décompte, sans acompte.
    Statement,
}

impl ChargesRegime {
    /// La valeur de l'API et de la colonne `lease_amounts.charges_regime`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Included => "included",
            Self::Flat => "flat",
            Self::Advance => "advance",
            Self::Statement => "statement",
        }
    }

    /// Le régime que nomme `s`, casse comprise ; `None` s'il est inconnu.
    pub fn parse(s: &str) -> Option<Self> {
        [Self::Included, Self::Flat, Self::Advance, Self::Statement]
            .into_iter()
            .find(|r| r.as_str() == s)
    }

    /// Ce que cette version refuse : forfait et acompte demandent une ligne de
    /// facture qui n'existe pas encore. **Seul endroit** de ce refus, que
    /// l'Epic 117 retire.
    fn indisponible(self) -> bool {
        matches!(self, Self::Flat | Self::Advance)
    }
}

/// Une ligne de l'historique : « dès le `valid_from` : loyer `rent_amount`,
/// charges au régime `charges_regime` ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AmountEntry {
    /// Date dès laquelle la ligne vaut.
    pub valid_from: NaiveDate,
    /// Loyer d'**un mois**, quelle que soit la périodicité du bail (CHF, deux
    /// décimales au plus).
    pub rent_amount: Decimal,
    /// Régime des charges.
    pub charges_regime: ChargesRegime,
    /// Montant des charges ; absent sous « comprises » et « au décompte ».
    pub charges_amount: Option<Decimal>,
}

/// Les champs d'une fiche de bail, tels que reçus — sans contact, objet ni compte
/// résolus (la route et le dépôt les contrôlent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseDraft {
    /// Date d'entrée.
    pub start_date: NaiveDate,
    /// Durée fixe (`true`) ou indéterminée (`false`).
    pub fixed_term: bool,
    /// Date de fin : facultative pour une durée indéterminée, obligatoire pour
    /// une durée fixe.
    pub end_date: Option<NaiveDate>,
    /// Échéance notée, texte libre (information seulement).
    pub due_terms: Option<String>,
    /// Préavis, en mois (0 à 24).
    pub notice_months: Option<i32>,
    /// Termes de résiliation, texte libre.
    pub termination_terms: Option<String>,
    /// Taux de référence à la signature (0 à 20, deux décimales).
    pub reference_rate: Option<Decimal>,
    /// IPC à la signature, texte libre.
    pub cpi_at_signature: Option<String>,
    /// Garantie détenue.
    pub deposit_held: bool,
    /// Montant de la garantie.
    pub deposit_amount: Option<Decimal>,
    /// Banque de la garantie.
    pub deposit_bank: Option<String>,
    /// Date de la garantie.
    pub deposit_date: Option<NaiveDate>,
    /// Remarque libre.
    pub remark: Option<String>,
    /// Durée d'une période facturée, en mois ([`BILLING_MONTHS`]).
    pub billing_months: i32,
    /// Un mois où une période commence (1 à 12) ; sans effet pour un bail mensuel.
    pub billing_anchor_month: i32,
    /// L'historique du loyer et des charges, dans l'ordre envoyé.
    pub amounts: Vec<AmountEntry>,
}

/// Pourquoi une fiche de bail est refusée — une variante par règle. Les refus
/// d'une ligne de l'historique portent sa position **dans la liste envoyée**
/// (`rent_index`, 0-based) et sa date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseRuleError {
    /// Un champ hors de ses bornes : longueur, préavis, taux de référence,
    /// montant de la garantie, périodicité, mois d'ancrage. `field` est le nom JSON du champ.
    FieldInvalid {
        /// Nom JSON du champ (`dueTerms`, `noticeMonths`…).
        field: &'static str,
    },
    /// La date de fin précède la date d'entrée.
    EndBeforeStart,
    /// Une durée fixe sans date de fin.
    FixedTermWithoutEnd,
    /// L'historique du loyer est vide.
    RentsEmpty,
    /// L'historique compte plus de [`MAX_RENTS`] lignes.
    RentsTooMany,
    /// La ligne la plus ancienne n'est pas datée de l'entrée, ou une ligne est
    /// datée avant l'entrée.
    FirstRentNotAtStart {
        /// Position de la ligne fautive dans la liste envoyée.
        rent_index: usize,
        /// Sa date.
        valid_from: NaiveDate,
    },
    /// Deux lignes portent la même date.
    RentDateDuplicate {
        /// Position de la seconde ligne à cette date.
        rent_index: usize,
        /// La date répétée.
        valid_from: NaiveDate,
    },
    /// Une ligne est datée après la fin du bail.
    RentAfterEnd {
        /// Position de la ligne fautive.
        rent_index: usize,
        /// Sa date.
        valid_from: NaiveDate,
    },
    /// Un loyer nul ou négatif, au-delà de 1 000 000 000, ou à plus de deux
    /// décimales.
    AmountInvalid {
        /// Position de la ligne fautive.
        rent_index: usize,
        /// Sa date.
        valid_from: NaiveDate,
    },
    /// Un champ d'une ligne hors de ses valeurs : régime des charges inconnu, ou
    /// montant de charges sous un régime qui n'en porte pas.
    AmountFieldInvalid {
        /// Nom JSON du champ (`chargesRegime`, `chargesAmount`).
        field: &'static str,
        /// Position de la ligne fautive.
        rent_index: usize,
    },
    /// Un régime de charges que cette version n'offre pas encore.
    ChargesRegimeNotAvailable {
        /// Position de la ligne fautive.
        rent_index: usize,
        /// Le régime demandé.
        regime: ChargesRegime,
    },
    /// Garantie décochée avec un montant, une banque ou une date.
    DepositInconsistent,
}

impl LeaseRuleError {
    /// Le code d'erreur de l'API (`LEASE_*`).
    pub fn code(&self) -> &'static str {
        match self {
            Self::FieldInvalid { .. } | Self::AmountFieldInvalid { .. } => "LEASE_FIELD_INVALID",
            Self::ChargesRegimeNotAvailable { .. } => "LEASE_CHARGES_REGIME_NOT_AVAILABLE",
            Self::EndBeforeStart => "LEASE_END_BEFORE_START",
            Self::FixedTermWithoutEnd => "LEASE_FIXED_TERM_WITHOUT_END",
            Self::RentsEmpty => "LEASE_RENTS_EMPTY",
            Self::RentsTooMany => "LEASE_RENTS_TOO_MANY",
            Self::FirstRentNotAtStart { .. } => "LEASE_FIRST_RENT_NOT_AT_START",
            Self::RentDateDuplicate { .. } => "LEASE_RENT_DATE_DUPLICATE",
            Self::RentAfterEnd { .. } => "LEASE_RENT_AFTER_END",
            Self::AmountInvalid { .. } => "LEASE_AMOUNT_INVALID",
            Self::DepositInconsistent => "LEASE_DEPOSIT_INCONSISTENT",
        }
    }
}

/// L'état affiché d'une fiche (calculé, jamais stocké).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaseState {
    /// Aujourd'hui précède l'entrée.
    Upcoming,
    /// Entre l'entrée et la fin, bornes comprises (ou sans fin).
    Current,
    /// La fin précède aujourd'hui.
    Ended,
    /// La fiche est archivée — prime sur les trois autres ; décidé par
    /// l'appelant, qui connaît `active`.
    Archived,
}

impl LeaseState {
    /// La valeur de l'API (`upcoming`, `current`, `ended`, `archived`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Upcoming => "upcoming",
            Self::Current => "current",
            Self::Ended => "ended",
            Self::Archived => "archived",
        }
    }
}

/// `true` si `text` dépasse `max` caractères (non octets).
fn too_long(text: &Option<String>, max: usize) -> bool {
    text.as_ref().is_some_and(|t| t.chars().count() > max)
}

/// `true` si `amount` est un montant admis : zéro compris si `zero_allowed`
/// (garantie), exclu sinon (loyer) ; plafond de 1 000 000 000 ; deux décimales
/// au plus.
fn amount_ok(amount: Decimal, zero_allowed: bool) -> bool {
    let above_floor = if zero_allowed {
        amount >= Decimal::ZERO
    } else {
        amount > Decimal::ZERO
    };
    above_floor && amount <= max_amount() && amount.normalize().scale() <= MAX_SCALE
}

/// Juge une fiche de bail ; rend le premier refus rencontré, dans cet ordre :
/// champs texte (longueurs), dates, préavis, taux de référence, garantie,
/// périodicité, puis l'historique (vide, trop long, charges et loyer de chaque
/// ligne, dates répétées, première ligne, lignes après la fin).
pub fn validate(draft: &LeaseDraft) -> Result<(), LeaseRuleError> {
    let field = |field: &'static str| Err(LeaseRuleError::FieldInvalid { field });

    // 1. Champs texte.
    if too_long(&draft.due_terms, MAX_DUE_TERMS_LEN) {
        return field("dueTerms");
    }
    if too_long(&draft.termination_terms, MAX_TERMINATION_TERMS_LEN) {
        return field("terminationTerms");
    }
    if too_long(&draft.cpi_at_signature, MAX_CPI_LEN) {
        return field("cpiAtSignature");
    }
    if too_long(&draft.deposit_bank, MAX_DEPOSIT_BANK_LEN) {
        return field("depositBank");
    }
    if too_long(&draft.remark, MAX_REMARK_LEN) {
        return field("remark");
    }

    // 2. Dates.
    if let Some(end) = draft.end_date
        && end < draft.start_date
    {
        return Err(LeaseRuleError::EndBeforeStart);
    }
    if draft.fixed_term && draft.end_date.is_none() {
        return Err(LeaseRuleError::FixedTermWithoutEnd);
    }

    // 3. Préavis et taux de référence.
    if let Some(n) = draft.notice_months
        && !(0..=MAX_NOTICE_MONTHS).contains(&n)
    {
        return field("noticeMonths");
    }
    if let Some(rate) = draft.reference_rate
        && (rate < Decimal::ZERO
            || rate > max_reference_rate()
            || rate.normalize().scale() > MAX_SCALE)
    {
        return field("referenceRate");
    }

    // 4. Garantie.
    if !draft.deposit_held
        && (draft.deposit_amount.is_some()
            || draft.deposit_bank.is_some()
            || draft.deposit_date.is_some())
    {
        return Err(LeaseRuleError::DepositInconsistent);
    }
    if let Some(amount) = draft.deposit_amount
        && !amount_ok(amount, true)
    {
        return field("depositAmount");
    }

    // 5. Périodicité.
    if !BILLING_MONTHS.contains(&draft.billing_months) {
        return field("billingMonths");
    }
    if !(1..=12).contains(&draft.billing_anchor_month) {
        return field("billingAnchorMonth");
    }

    // 6. Historique.
    if draft.amounts.is_empty() {
        return Err(LeaseRuleError::RentsEmpty);
    }
    if draft.amounts.len() > MAX_RENTS {
        return Err(LeaseRuleError::RentsTooMany);
    }
    for (rent_index, r) in draft.amounts.iter().enumerate() {
        if r.charges_regime.indisponible() {
            return Err(LeaseRuleError::ChargesRegimeNotAvailable {
                rent_index,
                regime: r.charges_regime,
            });
        }
        if r.charges_amount.is_some() {
            return Err(LeaseRuleError::AmountFieldInvalid {
                field: "chargesAmount",
                rent_index,
            });
        }
        if !amount_ok(r.rent_amount, false) {
            return Err(LeaseRuleError::AmountInvalid {
                rent_index,
                valid_from: r.valid_from,
            });
        }
    }
    for (rent_index, r) in draft.amounts.iter().enumerate() {
        if draft.amounts[..rent_index]
            .iter()
            .any(|p| p.valid_from == r.valid_from)
        {
            return Err(LeaseRuleError::RentDateDuplicate {
                rent_index,
                valid_from: r.valid_from,
            });
        }
    }
    // Jugé sur les dates, jamais sur la position : une ligne datée avant
    // l'entrée, puis la plus ancienne si aucune n'est datée de l'entrée.
    if let Some((rent_index, r)) = draft
        .amounts
        .iter()
        .enumerate()
        .find(|(_, r)| r.valid_from < draft.start_date)
    {
        return Err(LeaseRuleError::FirstRentNotAtStart {
            rent_index,
            valid_from: r.valid_from,
        });
    }
    if !draft
        .amounts
        .iter()
        .any(|r| r.valid_from == draft.start_date)
    {
        let (rent_index, r) = draft
            .amounts
            .iter()
            .enumerate()
            .min_by_key(|(_, r)| r.valid_from)
            .expect("historique non vide, contrôlé plus haut");
        return Err(LeaseRuleError::FirstRentNotAtStart {
            rent_index,
            valid_from: r.valid_from,
        });
    }
    if let Some(end) = draft.end_date
        && let Some((rent_index, r)) = draft
            .amounts
            .iter()
            .enumerate()
            .find(|(_, r)| r.valid_from > end)
    {
        return Err(LeaseRuleError::RentAfterEnd {
            rent_index,
            valid_from: r.valid_from,
        });
    }
    Ok(())
}

/// Le loyer et le régime des charges en vigueur à `date` : la ligne la plus récente dont la date est
/// antérieure ou égale à `date` ; `None` avant la première ligne. L'ordre des
/// lignes est indifférent.
pub fn rent_at(amounts: &[AmountEntry], date: NaiveDate) -> Option<AmountEntry> {
    amounts
        .iter()
        .filter(|r| r.valid_from <= date)
        .max_by_key(|r| r.valid_from)
        .copied()
}

/// L'état d'une fiche active au jour `today` : « à venir » avant l'entrée,
/// « terminé » après la fin, « en cours » sinon (le jour de la fin compris).
pub fn lease_state(start: NaiveDate, end: Option<NaiveDate>, today: NaiveDate) -> LeaseState {
    if today < start {
        LeaseState::Upcoming
    } else if end.is_some_and(|end| end < today) {
        LeaseState::Ended
    } else {
        LeaseState::Current
    }
}

/// La période de la grille qui contient `mois` : son premier et son dernier jour.
/// La grille découpe l'année en périodes de `billing_months` mois (1, 3, 6 ou 12),
/// dont une commence au mois `anchor` (1 à 12). Un trimestre ancré en février
/// contient janvier dans sa période de novembre.
///
/// Elle ignore l'entrée et la fin du bail, qui bornent la période facturée chez
/// l'appelant.
pub fn periode_de_la_grille(
    mois: NaiveDate,
    billing_months: i8,
    anchor: i8,
) -> (NaiveDate, NaiveDate) {
    let rang = (mois.month0() as i32 - (i32::from(anchor) - 1)).rem_euclid(billing_months.into());
    let debut = first_of_month(mois)
        .checked_sub_months(Months::new(rang.unsigned_abs()))
        .expect("début de période dans la plage de chrono");
    (
        debut,
        debut_suivant(debut, billing_months)
            .pred_opt()
            .expect("la veille d'un 1er du mois"),
    )
}

/// Le début de la période qui suit celle qui commence le `debut`.
fn debut_suivant(debut: NaiveDate, billing_months: i8) -> NaiveDate {
    debut
        .checked_add_months(Months::new(billing_months.unsigned_abs().into()))
        .expect("période suivante dans la plage de chrono")
}

// ---------------------------------------------------------------------------
// Story 80-1c — le code TVA du bail
// ---------------------------------------------------------------------------

/// Ce qui fixe les périodes facturées d'un bail : ses dates et sa périodicité
/// (Story 80-5a). « Archivé » se décide chez l'appelant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendrierDuBail {
    /// Date d'entrée.
    pub debut: NaiveDate,
    /// Date de fin, s'il y en a une.
    pub fin: Option<NaiveDate>,
    /// Durée d'une période, en mois ([`BILLING_MONTHS`]).
    pub billing_months: i8,
    /// Un mois où une période commence (1 à 12).
    pub anchor: i8,
}

/// Le début de la période du bail qui contient `mois`, un mois au plus tôt celui
/// de l'entrée. **Seule écriture** de « où commence une période du bail » : la
/// première commence au 1er du mois de l'entrée, écourtée si la grille ne commence
/// pas ce mois-là ; les suivantes suivent la grille ([`periode_de_la_grille`]).
fn debut_de_periode(bail: &CalendrierDuBail, mois: NaiveDate) -> NaiveDate {
    let (debut_de_grille, _) = periode_de_la_grille(mois, bail.billing_months, bail.anchor);
    debut_de_grille.max(first_of_month(bail.debut))
}

/// Le dernier jour du mois de `date`.
fn dernier_du_mois(date: NaiveDate) -> NaiveDate {
    next_month(date)
        .pred_opt()
        .expect("la veille d'un 1er du mois")
}

/// La période facturée qui contient `mois` (un jour quelconque du mois), pour un
/// bail en vigueur au moins un jour de ce mois ; `None` sinon. Elle est bornée au
/// 1er du mois de l'entrée et au dernier jour du mois de la sortie : une période
/// commence toujours un 1er et finit un dernier jour de mois.
///
/// Le bail est **à facturer** pour `mois` si la période commence à `mois`.
pub fn periode_du_bail(bail: &CalendrierDuBail, mois: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
    let premier = first_of_month(mois);
    if bail.debut > dernier_du_mois(mois) || bail.fin.is_some_and(|fin| fin < premier) {
        return None;
    }
    let (_, fin_de_grille) = periode_de_la_grille(mois, bail.billing_months, bail.anchor);
    let fin = bail
        .fin
        .map_or(fin_de_grille, |fin| fin_de_grille.min(dernier_du_mois(fin)));
    Some((debut_de_periode(bail, mois), fin))
}

/// La date du **prochain loyer facturable** d'un bail, `None` s'il n'y en a
/// plus : le premier début d'une de ses périodes à compter du prochain 1er du mois
/// (le jour même s'il est un 1er).
///
/// Aucun loyer si la fin du bail précède cette date (bail terminé, ou qui le
/// sera avant). « Archivé » se décide chez l'appelant, comme pour [`lease_state`].
pub fn prochain_loyer_facturable(
    bail: &CalendrierDuBail,
    aujourd_hui: NaiveDate,
) -> Option<NaiveDate> {
    let prochain_premier = if aujourd_hui.day() == 1 {
        aujourd_hui
    } else {
        next_month(aujourd_hui)
    };
    let mois = prochain_premier.max(first_of_month(bail.debut));
    let jour = if debut_de_periode(bail, mois) == mois {
        mois
    } else {
        let (debut_de_grille, _) = periode_de_la_grille(mois, bail.billing_months, bail.anchor);
        debut_suivant(debut_de_grille, bail.billing_months)
    };
    (!bail.fin.is_some_and(|fin| fin < jour)).then_some(jour)
}

/// Le loyer d'un mois d'une période facturée (Story 80-5a) : une ligne de la
/// facture, de nature « loyer » par définition de ce type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneDeLoyer {
    /// Premier jour du mois.
    pub debut: NaiveDate,
    /// Dernier jour du mois.
    pub fin: NaiveDate,
    /// Loyer du mois entier.
    pub loyer: Decimal,
}

/// Les lignes d'une période rendue par [`periode_du_bail`] : une par mois, au
/// loyer en vigueur le 1er du mois, ou le jour de l'entrée pour le mois d'entrée.
///
/// Un mois qui ne se facture pas refuse **toute** la période, par le refus de la
/// fiche qui le nomme : régime de charges que Kesh ne sert pas encore, ou aucun
/// loyer en vigueur. L'API n'écrit ni l'un ni l'autre ; la base les admet.
pub fn lignes_de_la_periode(
    amounts: &[AmountEntry],
    entree: NaiveDate,
    (debut, fin): (NaiveDate, NaiveDate),
) -> Result<Vec<LigneDeLoyer>, LeaseRuleError> {
    let mut lignes = Vec::new();
    let mut mois = debut;
    while mois <= fin {
        let Some(montants) = rent_at(amounts, mois.max(entree)) else {
            return Err(amounts
                .iter()
                .enumerate()
                .min_by_key(|(_, r)| r.valid_from)
                .map_or(LeaseRuleError::RentsEmpty, |(rent_index, r)| {
                    LeaseRuleError::FirstRentNotAtStart {
                        rent_index,
                        valid_from: r.valid_from,
                    }
                }));
        };
        if montants.charges_regime.indisponible() {
            return Err(LeaseRuleError::ChargesRegimeNotAvailable {
                rent_index: amounts
                    .iter()
                    .position(|r| *r == montants)
                    .unwrap_or_default(),
                regime: montants.charges_regime,
            });
        }
        lignes.push(LigneDeLoyer {
            debut: mois,
            fin: dernier_du_mois(mois),
            loyer: montants.rent_amount,
        });
        mois = next_month(mois);
    }
    Ok(lignes)
}

/// Une facture de `nombre_de_mois` se prépare-t-elle pour un bail qui porte
/// `code` ? **Seul endroit** de cette règle (rang 6 de la préparation) : pour
/// l'instant, une facture de plusieurs mois ne se prépare que pour un bail sans
/// code TVA, parce qu'un taux peut changer dans la période.
pub fn facture_de_plusieurs_mois_admise(code: Option<&CodeLu>, nombre_de_mois: usize) -> bool {
    nombre_de_mois <= 1 || code.is_none()
}

/// Ce que le code TVA d'un bail a de défectueux à la date du prochain loyer
/// (`vatCodeIssue` de l'API).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaseVatCodeIssue {
    /// Le code est désactivé.
    Inactive,
    /// Le code impose la TVA, la société n'est pas inscrite à cette date.
    NotRegistered,
    /// Le code impose la TVA, l'année TVA de cette date n'est pas réglée.
    YearNotSet,
    /// Le code ne vaut pas pour la méthode de décompte de l'année.
    NotValidForMethod,
    /// Bail sans code, alors que la facture exigera un code sur chaque ligne et
    /// que le compte du loyer n'a pas de code par défaut utilisable.
    CodeRequired,
}

impl LeaseVatCodeIssue {
    /// Représentation JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inactive => "inactive",
            Self::NotRegistered => "not_registered",
            Self::YearNotSet => "year_not_set",
            Self::NotValidForMethod => "not_valid_for_method",
            Self::CodeRequired => "code_required",
        }
    }
}

/// L'avertissement du code TVA d'un bail (Story 80-1c, AC-8), **seule écriture
/// de la règle** :
///
/// - `code` : le code du bail ; `None` signifie **bail sans code**, rien
///   d'autre (un code porté mais introuvable se traite chez l'appelant, qui
///   n'appelle pas cette fonction) ;
/// - `statut` : le statut TVA de la société à la date du prochain loyer
///   ([`prochain_loyer_facturable`]) ; `None` pour un bail **non facturable**
///   (archivé, terminé), qui ne porte aucun avertissement ;
/// - `defaut` : le code par défaut du compte du loyer, `None` s'il n'en porte
///   pas.
///
/// **Bail sans code** : `CodeRequired` si et seulement si les documents de la
/// date s'écrivent codés ([`service_documents_codes`] rend `Servi` : méthode
/// effective, contre-prestations convenues) et que le défaut n'est pas
/// utilisable. Un défaut est **utilisable** s'il est actif, de vente admis
/// ([`code_de_vente_admis`]) et sans catégorie de taux : la ligne d'un bail sans
/// code est à 0 %, et la proposition n'est posée que si son taux concorde.
/// Limite assumée : les équivalences et le filtre de méthode de la proposition
/// ne sont pas reproduits ici (la validation de la facture reste juge).
///
/// **Bail codé** : le premier refus de fond du code à cette date, rendu par la
/// fonction commune [`premier_refus_de_fond`], qui porte seule l'ordre des
/// refus (le bail ne le réécrit pas) : code désactivé → `Inactive` ; code qui
/// impose la TVA à une date non assujettie → `NotRegistered` (hors
/// inscription) ou `YearNotSet` (année non réglée) ; code hors méthode →
/// `NotValidForMethod`, dont l'option (chiffre 205) en TDFN et au taux
/// forfaitaire (art. 77 al. 3 et 97 al. 3 OTVA). L'option y est jugée plus
/// strictement que par la validation actuelle des factures (voir la fonction
/// commune). Le défaut du compte ne compte pas pour un bail codé. Code inconnu
/// et genre restent à l'appelant.
pub fn lease_vat_code_issue(
    code: Option<&CodeLu>,
    statut: Option<&StatutTva>,
    defaut: Option<&CodeLu>,
) -> Option<LeaseVatCodeIssue> {
    let statut = statut?;
    match code {
        Some(code) => {
            // `a_une_activite = true` : les activités des codes n'existent pas
            // encore, et la fonction commune demande à l'appelant de passer
            // `true` tant qu'il n'y est pas raccordé. La raison
            // `ActiviteManquante` ne sort donc jamais du bail.
            premier_refus_de_fond(code, true, statut).map(|refus| match refus {
                RefusDeCodeDeVente::Inactif => LeaseVatCodeIssue::Inactive,
                RefusDeCodeDeVente::NonAssujetti(MotifNonAssujetti::HorsInscription) => {
                    LeaseVatCodeIssue::NotRegistered
                }
                RefusDeCodeDeVente::NonAssujetti(MotifNonAssujetti::AnneeNonReglee) => {
                    LeaseVatCodeIssue::YearNotSet
                }
                // Bras exhaustif sur la raison : une raison neuve de la fonction
                // commune oblige à décider ici de son avertissement.
                RefusDeCodeDeVente::HorsMethode(
                    RaisonHorsMethode::MethodesDuCode
                    | RaisonHorsMethode::OptionNonAdmise
                    | RaisonHorsMethode::ActiviteManquante,
                ) => LeaseVatCodeIssue::NotValidForMethod,
            })
        }
        None => {
            let defaut_utilisable = defaut
                .is_some_and(|d| d.active && code_de_vente_admis(d) && d.rate_category.is_none());
            (service_documents_codes(statut) == ServiceDocumentsCodes::Servi && !defaut_utilisable)
                .then_some(LeaseVatCodeIssue::CodeRequired)
        }
    }
}

#[cfg(test)]
mod tests;
