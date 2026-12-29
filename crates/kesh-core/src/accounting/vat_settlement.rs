//! L'écriture de décompte d'un décompte de TVA déposé (Story tva4b-1, Epic
//! TVA-4b, conception § 6.3) — le calcul pur, sans I/O.
//!
//! Kesh **propose** l'écriture qui passe le mouvement déclaré sur la TVA due et
//! l'impôt préalable au compte de décompte ; l'utilisateur la confirme. Le
//! mouvement se lit à **l'instantané déposé** (`vat_return_lines`, C-0-3), par
//! la seule table « quel chiffre va dans quel total »,
//! [`effet_sur_les_totaux`] (C-1-1) : aucun code ni numéro de chiffre du jeu
//! suisse n'est écrit ici.
//!
//! - [`mouvement_declare_par_compte`] : le mouvement par compte (AC-5) ;
//! - [`cible`] : l'écriture visée par la version, arrondi compris (AC-6, AC-7) ;
//! - [`delta`] : ce qu'il reste à passer, déduction faite des écritures encore
//!   passées des autres versions de la période (AC-8) ;
//! - [`date_proposee`] : la première date que les verrous et gels laissent
//!   libre (AC-9) — une **prédiction** ; la création de l'écriture, par le
//!   moteur unique des gels, tranche ;
//! - [`libelle`], [`lignes_d_ecriture`] : le libellé et les lignes (AC-10).
//!
//! Signes : toute table est `compte → débit − crédit`.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;

use crate::accounting::freezes::{AccountFreeze, FreezeLevel, level_at};
use crate::accounting::vat_codes::VatMethod;
use crate::accounting::vat_form::{Contribution, PartContribution, effet_sur_les_totaux};
use crate::accounting::vat_lines::VatLineRole;
use crate::accounting::vat_returns::{LigneInstantanee, VatReturnKind};

// ---------------------------------------------------------------------------
// Codes stables
// ---------------------------------------------------------------------------

/// TDFN ou taux forfaitaire : pas encore servis (C-0-6) ; l'Epic 86 a sorti la
/// story qui le lève (ex-86-7), à reprendre par un epic de suite.
pub const VAT_SETTLEMENT_METHOD_NOT_SERVED: &str = "VAT_SETTLEMENT_METHOD_NOT_SERVED";
/// Écart d'arrondi non nul sans compte d'arrondi utilisable.
pub const VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING: &str = "VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING";
/// Avertissement : la somme des lignes diffère du solde calculé.
pub const VAT_SETTLEMENT_LINES_MISMATCH: &str = "VAT_SETTLEMENT_LINES_MISMATCH";
/// Avertissement : un compte du mouvement n'a pas de rôle de TVA.
pub const VAT_SETTLEMENT_NON_VAT_ACCOUNT: &str = "VAT_SETTLEMENT_NON_VAT_ACCOUNT";

// ---------------------------------------------------------------------------
// AC-5 — le mouvement déclaré
// ---------------------------------------------------------------------------

/// Le mouvement déclaré par compte : pour chaque ligne d'instantané **de rôle
/// `tax`** et de chiffre non nul, l'effet de sa contribution d'impôt sur le
/// solde (`taxDue − inputTax`, par [`effet_sur_les_totaux`]), sommé par compte.
///
/// Les rôles différés ne sont jamais comptés (défense : le formulaire ne les met
/// pas à l'instantané) ; une ligne `base`, ou sans chiffre (avertissement
/// bloquant), ne contribue rien ; `line_amount`, répété par ligne, n'est pas
/// lu. Les comptes dont le mouvement est nul sont retirés.
pub fn mouvement_declare_par_compte(lignes: &[LigneInstantanee]) -> BTreeMap<i64, Decimal> {
    let mut m: BTreeMap<i64, Decimal> = BTreeMap::new();
    for l in lignes {
        if l.vat_role != VatLineRole::Tax {
            continue;
        }
        let Some(chiffre) = l.form_box else {
            continue;
        };
        let (du, prealable) = effet_sur_les_totaux(&Contribution {
            chiffre,
            rate: l.rate,
            part: PartContribution::Tax,
            amount: l.amount,
            activity_id: None,
            hors_comptes_de_tva: false,
        });
        *m.entry(l.account_id).or_default() += du - prealable;
    }
    m.retain(|_, v| !v.is_zero());
    m
}

// ---------------------------------------------------------------------------
// AC-6, AC-7 — l'écriture cible
// ---------------------------------------------------------------------------

/// Ce qu'il faut pour calculer l'écriture cible d'une version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntreeCible {
    /// La méthode de l'instantané.
    pub method: VatMethod,
    /// Le mouvement déclaré ([`mouvement_declare_par_compte`]).
    pub mouvement: BTreeMap<i64, Decimal>,
    /// Le compte de décompte (rôle `VatSettlement`).
    pub compte_de_decompte: i64,
    /// Le compte d'arrondi, facultatif tant que l'arrondi est nul.
    pub compte_d_arrondi: Option<i64>,
    /// `totals.payable` de l'instantané.
    pub payable: Decimal,
    /// `totals.payable_rounded` de l'instantané.
    pub payable_rounded: Decimal,
    /// Les comptes du mouvement qui ne portent pas de rôle de TVA (lus par
    /// l'appelant au moment de la proposition) : avertis, jamais écartés
    /// (C-1-2).
    pub comptes_sans_role_tva: BTreeSet<i64>,
}

/// Un avertissement non bloquant du calcul (liste fermée ; l'API y ajoute ceux
/// qui dépendent des autres versions et de la date).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvertissementDecompte {
    /// La somme des lignes ne retombe pas sur `payable` : la contrepartie suit
    /// les lignes, le solde du compte de décompte ne sera pas le montant
    /// calculé (`VAT_SETTLEMENT_LINES_MISMATCH`).
    LignesEcartees {
        lines_total: Decimal,
        payable: Decimal,
    },
    /// Un compte du mouvement sans rôle de TVA, soldé quand même
    /// (`VAT_SETTLEMENT_NON_VAT_ACCOUNT`).
    CompteSansRoleTva { account_id: i64 },
}

impl AvertissementDecompte {
    /// Le code stable.
    pub fn code(&self) -> &'static str {
        match self {
            Self::LignesEcartees { .. } => VAT_SETTLEMENT_LINES_MISMATCH,
            Self::CompteSansRoleTva { .. } => VAT_SETTLEMENT_NON_VAT_ACCOUNT,
        }
    }
}

/// L'écriture visée par une version : la table signée et l'arrondi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cible {
    /// `compte → débit − crédit`, équilibrée.
    pub table: BTreeMap<i64, Decimal>,
    /// `payable_rounded − payable`.
    pub arrondi: Decimal,
    pub avertissements: Vec<AvertissementDecompte>,
}

/// Les refus du calcul.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RefusEcritureDeDecompte {
    /// Arrondi non nul et aucun compte d'arrondi.
    #[error("écart d'arrondi sans compte d'arrondi")]
    CompteDArrondiManquant,
    /// TDFN ou taux forfaitaire (C-0-6).
    #[error("méthode non servie : {method:?}")]
    MethodeNonServie { method: VatMethod },
    /// Une entrée que l'appelant devait avoir contrôlée (compte d'arrondi égal
    /// au compte de décompte ou à un compte du mouvement).
    #[error("invariant rompu : {0}")]
    Invariant(String),
}

impl RefusEcritureDeDecompte {
    /// Le code stable du refus.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CompteDArrondiManquant => VAT_SETTLEMENT_ROUNDING_ACCOUNT_MISSING,
            Self::MethodeNonServie { .. } => VAT_SETTLEMENT_METHOD_NOT_SERVED,
            Self::Invariant(_) => "INVARIANT",
        }
    }
}

/// **Le point d'entrée des méthodes simples** : un `match` exhaustif, sans
/// joker, sur la méthode. L'epic qui reprend la story ex-86-7 (sortie de
/// l'Epic 86) remplace le bras `NetTaxRate | FlatRate` par
/// `cible_forfaitaire(entree, compte_de_contrepartie)` (impôt calculé contre un
/// compte de produit ou de charge choisi), et lève
/// [`VAT_SETTLEMENT_METHOD_NOT_SERVED`].
pub fn cible(entree: &EntreeCible) -> Result<Cible, RefusEcritureDeDecompte> {
    match entree.method {
        VatMethod::Effective => cible_effective(entree),
        VatMethod::NetTaxRate | VatMethod::FlatRate => {
            Err(RefusEcritureDeDecompte::MethodeNonServie {
                method: entree.method,
            })
        }
    }
}

/// L'écriture cible de la méthode effective (AC-6) : `T[a] = m[a]` ;
/// l'arrondi sur le compte d'arrondi ; la contrepartie **ajoutée** au compte
/// de décompte, `T[s] += −(Σ m + arrondi)` (C-1-2, C-1-4) — le solde créditeur
/// du compte de décompte vaut alors `payable_rounded`.
pub fn cible_effective(entree: &EntreeCible) -> Result<Cible, RefusEcritureDeDecompte> {
    let s = entree.compte_de_decompte;
    let arrondi = entree.payable_rounded - entree.payable;
    if let Some(r) = entree.compte_d_arrondi
        && (r == s || entree.mouvement.contains_key(&r))
    {
        return Err(RefusEcritureDeDecompte::Invariant(format!(
            "compte d'arrondi {r} : compte de décompte ou compte du mouvement"
        )));
    }
    let mut table = entree.mouvement.clone();
    let somme: Decimal = entree.mouvement.values().copied().sum();
    if !arrondi.is_zero() {
        let r = entree
            .compte_d_arrondi
            .ok_or(RefusEcritureDeDecompte::CompteDArrondiManquant)?;
        *table.entry(r).or_default() += arrondi;
    }
    *table.entry(s).or_default() += -(somme + arrondi);
    table.retain(|_, v| !v.is_zero());

    let mut avertissements = Vec::new();
    if somme != entree.payable {
        avertissements.push(AvertissementDecompte::LignesEcartees {
            lines_total: somme,
            payable: entree.payable,
        });
    }
    for a in entree.mouvement.keys() {
        if *a == s || entree.comptes_sans_role_tva.contains(a) {
            avertissements.push(AvertissementDecompte::CompteSansRoleTva { account_id: *a });
        }
    }
    Ok(Cible {
        table,
        arrondi,
        avertissements,
    })
}

/// Le montant du décompte porté par une table : le solde **créditeur** du
/// compte de décompte (dû positif, remboursement négatif).
pub fn montant_du_decompte(table: &BTreeMap<i64, Decimal>, compte_de_decompte: i64) -> Decimal {
    -table
        .get(&compte_de_decompte)
        .copied()
        .unwrap_or(Decimal::ZERO)
}

// ---------------------------------------------------------------------------
// AC-8 — le delta
// ---------------------------------------------------------------------------

/// `cible − déjà passé`, compte par compte sur l'union, les montants nuls
/// retirés. « Déjà passé » est la somme des lignes des écritures de décompte
/// **encore passées** des autres versions de la période (C-0-4, C-1-3) : un
/// compte changé entre deux versions se contre-passe de lui-même.
pub fn delta(
    cible: &BTreeMap<i64, Decimal>,
    deja_passe: &BTreeMap<i64, Decimal>,
) -> BTreeMap<i64, Decimal> {
    let mut d = cible.clone();
    for (a, v) in deja_passe {
        *d.entry(*a).or_default() -= *v;
    }
    d.retain(|_, v| !v.is_zero());
    d
}

// ---------------------------------------------------------------------------
// AC-9 — la date proposée
// ---------------------------------------------------------------------------

/// Un exercice, tel que la date proposée le lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExerciceDeDate {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    /// Clos (un exercice rouvert est ouvert).
    pub closed: bool,
}

/// Les bornes qui peuvent déplacer la date de l'écriture.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ContraintesDeDate {
    /// `companies.books_locked_through`.
    pub books_locked_through: Option<NaiveDate>,
    /// Les exercices de la société, dans un ordre quelconque.
    pub exercices: Vec<ExerciceDeDate>,
    /// Les bornes de gel des comptes de l'écriture.
    pub gels: Vec<(i64, AccountFreeze)>,
}

/// Pourquoi la date proposée n'est pas la fin de la période : le motif **le
/// plus fort** à la fin de la période (ordre du module `freezes`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifDeDeplacement {
    /// Aucun exercice ne couvre la fin de la période.
    NoFiscalYear,
    /// L'exercice de la fin de la période (ou un exercice postérieur) est clos.
    FiscalYearClosed,
    /// Un compte de l'écriture est gelé à la fin de la période.
    AccountFrozen { account_id: i64, through: NaiveDate },
    /// La fin de la période est dans la période verrouillée.
    PeriodLocked { through: NaiveDate },
}

impl MotifDeDeplacement {
    /// La valeur exposée (`dateMoved.reason`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NoFiscalYear => "NO_FISCAL_YEAR",
            Self::FiscalYearClosed => "FISCAL_YEAR_CLOSED",
            Self::AccountFrozen { .. } => "ACCOUNT_FROZEN",
            Self::PeriodLocked { .. } => "PERIOD_LOCKED",
        }
    }
}

/// La date proposée et, si elle n'est pas la fin de la période, pourquoi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateProposee {
    pub date: NaiveDate,
    pub deplacee: Option<MotifDeDeplacement>,
}

/// Le motif le plus fort qui pèse sur `jour` : exercice absent ou clos (le
/// sien ou un postérieur), gel complet d'un compte, verrou de période, gel des
/// montants d'un compte — l'ordre des rangs de `freezes::Gel`.
fn motif_a(jour: NaiveDate, c: &ContraintesDeDate) -> Option<MotifDeDeplacement> {
    let exercice = c
        .exercices
        .iter()
        .find(|e| e.start_date <= jour && jour <= e.end_date);
    match exercice {
        None => return Some(MotifDeDeplacement::NoFiscalYear),
        Some(e) if e.closed => return Some(MotifDeDeplacement::FiscalYearClosed),
        Some(_) => {}
    }
    if c.exercices.iter().any(|e| e.closed && e.start_date > jour) {
        return Some(MotifDeDeplacement::FiscalYearClosed);
    }
    let gel = |niveau: FreezeLevel| {
        c.gels
            .iter()
            .filter_map(|(id, f)| {
                level_at(f, jour)
                    .filter(|(l, _)| *l == niveau)
                    .map(|(_, through)| (*id, through))
            })
            .min()
            .map(|(account_id, through)| MotifDeDeplacement::AccountFrozen {
                account_id,
                through,
            })
    };
    if let Some(m) = gel(FreezeLevel::Full) {
        return Some(m);
    }
    if let Some(through) = c.books_locked_through
        && jour <= through
    {
        return Some(MotifDeDeplacement::PeriodLocked { through });
    }
    gel(FreezeLevel::Amounts)
}

/// Le premier jour où le motif `m` cesse de peser (`None` : aucun).
fn au_dela(jour: NaiveDate, m: MotifDeDeplacement, c: &ContraintesDeDate) -> Option<NaiveDate> {
    let lendemain = |d: NaiveDate| d.checked_add_days(Days::new(1));
    match m {
        MotifDeDeplacement::NoFiscalYear => c
            .exercices
            .iter()
            .filter(|e| e.start_date > jour)
            .map(|e| e.start_date)
            .min(),
        // Au-delà du dernier exercice clos qui finit à `jour` ou après (le sien
        // ou un postérieur).
        MotifDeDeplacement::FiscalYearClosed => lendemain(
            c.exercices
                .iter()
                .filter(|e| e.closed && e.end_date >= jour)
                .map(|e| e.end_date)
                .max()?,
        ),
        MotifDeDeplacement::AccountFrozen { through, .. }
        | MotifDeDeplacement::PeriodLocked { through } => lendemain(through),
    }
}

/// La première date `≥ fin` libre de tout verrou de période, de toute borne de
/// gel des comptes de l'écriture, dans un exercice ouvert sans exercice
/// postérieur clos (AC-9) ; `None` si aucune ne convient. Le motif rendu est le
/// plus fort **à `fin`**.
///
/// Un décompte déposé ne déplace rien : l'écriture n'a aucune ligne codée, et
/// `Gel::VatPeriodFiled` laisse alors les montants permis.
pub fn date_proposee(fin: NaiveDate, c: &ContraintesDeDate) -> Option<DateProposee> {
    let premier = motif_a(fin, c);
    let mut jour = fin;
    // Chaque pas avance strictement : borné par le nombre de contraintes.
    let pas_max = 4 + 2 * c.exercices.len() + 2 * c.gels.len();
    for _ in 0..=pas_max {
        match motif_a(jour, c) {
            None => {
                return Some(DateProposee {
                    date: jour,
                    deplacee: premier,
                });
            }
            Some(m) => jour = au_dela(jour, m, c)?,
        }
    }
    None
}

// ---------------------------------------------------------------------------
// AC-10 — le libellé et les lignes
// ---------------------------------------------------------------------------

/// Longueur maximale du libellé d'une écriture.
pub const LIBELLE_MAX: usize = 500;

/// Le libellé de l'écriture, en français comme les autres flux automatiques
/// (C-1-7) : « Décompte TVA du 01.07.2026 au 30.09.2026 », « Décompte TVA
/// rectificatif n° 2 du … au … », « Concordance annuelle TVA 2026 ».
pub fn libelle(
    kind: VatReturnKind,
    period_start: NaiveDate,
    period_end: NaiveDate,
    year: i32,
    revision: i32,
) -> String {
    let du = period_start.format("%d.%m.%Y");
    let au = period_end.format("%d.%m.%Y");
    let texte = match kind {
        VatReturnKind::Initial => format!("Décompte TVA du {du} au {au}"),
        VatReturnKind::Correction => {
            format!("Décompte TVA rectificatif n° {revision} du {du} au {au}")
        }
        VatReturnKind::Annual => format!("Concordance annuelle TVA {year}"),
    };
    texte.chars().take(LIBELLE_MAX).collect()
}

/// Une ligne de l'écriture proposée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneProposee {
    pub account_id: i64,
    pub debit: Decimal,
    pub credit: Decimal,
}

/// Les lignes d'une table signée : montant positif au débit, négatif au
/// crédit ; ordre stable — les autres comptes par identifiant, puis l'arrondi,
/// puis le compte de décompte. Vide si la table est vide.
pub fn lignes_d_ecriture(
    table: &BTreeMap<i64, Decimal>,
    compte_d_arrondi: Option<i64>,
    compte_de_decompte: i64,
) -> Vec<LigneProposee> {
    let ligne = |account_id: i64, v: Decimal| LigneProposee {
        account_id,
        debit: if v > Decimal::ZERO { v } else { Decimal::ZERO },
        credit: if v < Decimal::ZERO { -v } else { Decimal::ZERO },
    };
    let mut lignes: Vec<LigneProposee> = table
        .iter()
        .filter(|(a, v)| **a != compte_de_decompte && Some(**a) != compte_d_arrondi && !v.is_zero())
        .map(|(a, v)| ligne(*a, *v))
        .collect();
    for a in compte_d_arrondi.into_iter().chain([compte_de_decompte]) {
        if let Some(v) = table.get(&a).filter(|v| !v.is_zero()) {
            lignes.push(ligne(a, *v));
        }
    }
    lignes
}

#[cfg(test)]
#[path = "vat_settlement_tests.rs"]
mod tests;
