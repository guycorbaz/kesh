//! L'échéancier de la TVA — Story 87-4 (Epic 87, conception § 3.3 et § 6.3).
//!
//! Module **pur** : aucune I/O, aucune horloge (la date du jour est un
//! argument). Il **réemploie** les règles existantes et n'en écrit aucune
//! seconde :
//!
//! - l'échéance de remise d'une période : [`echeance_de_remise`] (84-5 ; art. 71
//!   LTVA, fin + 60 jours, dernier jour de février pour l'annuel) ;
//! - les délais de correction de l'exercice : [`delais_de_correction`] (84-5,
//!   art. 72), appelé par le service ; ce module ne fait qu'y marquer la
//!   périodicité supposée d'une année sans réglage ([`delais_de_l_echeancier`]) ;
//! - l'échéance et le statut du paiement d'un décompte déposé :
//!   [`vat_payment::echeance_du_paiement`] et [`vat_payment::statut_du_paiement`]
//!   (Epic 104, C-0-12), composés pour une version par le service de paiement de
//!   `kesh-api` (`paiement_tva::paiement_de_la_version`) ; ce module n'y ajoute
//!   que le **sens** du montant ([`sens_du_montant`]) ;
//! - le seuil de libération : [`SEUIL_LIBERATION`] (81-3, art. 10 al. 2 let. a).
//!
//! **L'échéancier signale, il ne calcule pas** : aucun montant d'intérêt, aucun
//! taux, aucun refus (principe 6 de l'Epic 87). Aucun nom de code du jeu suisse
//! n'est écrit ici : les chiffres se nomment par les constantes de `vat_form`,
//! les genres par [`VatCodeKind`].
//!
//! **Le chiffre d'affaires du seuil est approché** ([`choisir_le_chiffre`]) :
//! par les ventes codées (rôles de base `Base` et `BaseDeferred`, genre `Sale`,
//! hors chiffre 230 des prestations exclues, hors TVA par construction) dès
//! qu'une vente codée existe dans l'année, sinon par le mouvement net des
//! comptes de produits (où entrent les produits financiers et exceptionnels, et
//! la TVA si les produits sont saisis TVA comprise). Angles morts écrits : le
//! seuil des organisations sans but lucratif n'est pas servi ; la prévision à
//! douze mois n'est pas calculée ; un code de vente au chiffre 280 compte ; les
//! ventes au chiffre 221 (prestations à l'étranger, autoliquidation comprise)
//! comptent, ce que veut l'art. 10 al. 2bis ; en TDFN, des bases saisies TVA
//! comprise comptent TVA comprise ; une vente codée **par sa seule ligne de
//! TVA** (base déclarée `vat_base_amount`, sans ligne de base dans l'écriture)
//! ne compte pas : le règlement d'une vente en mode reçu écrit une telle ligne,
//! dont la base est déjà comptée en `BaseDeferred` à la validation ; les deux
//! ne se distinguent pas ligne à ligne, mais par groupe (`tax_deferred` + `tax`
//! sans base au règlement ; `tax` seul pour la vente), lecture non faite ici
//! (revue de code P1, M4 ; P2, L-a) ; un mouvement des
//! produits négatif ne fait pas de chiffre (revue de code P1, L7).

use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;

use crate::accounting::vat_annual::{DelaiDeCorrection, echeance_de_remise};
use crate::accounting::vat_codes::{VatCodeKind, VatMethod};
use crate::accounting::vat_form::{
    CHIFFRE_EXCLUES, CodeDuFormulaire, LigneCodeeLue, PeriodeCalendaire,
};
use crate::accounting::vat_lines::VatLineRole;
use crate::accounting::vat_payment::{self, Direction, StatutPaiement};
use crate::accounting::vat_settings::{ReglageAnnee, SEUIL_LIBERATION, VatPeriodicity};

// ---------------------------------------------------------------------------
// Constantes (AC-1)
// ---------------------------------------------------------------------------

/// Les acomptes du décompte annuel en méthode effective et au taux forfaitaire :
/// `(séquence, mois, jour)` — 30 mai, 30 août, 30 novembre (art. 86a LTVA ;
/// `droit-tva.md` § 3.2).
pub const ACOMPTES_EFFECTIVE: [(u32, u32, u32); 3] = [(1, 5, 30), (2, 8, 30), (3, 11, 30)];

/// L'acompte du décompte annuel en TDFN : 30 août (art. 86a LTVA).
pub const ACOMPTES_TDFN: [(u32, u32, u32); 1] = [(1, 8, 30)];

/// La part de l'impôt attendue à chaque acompte en méthode effective et au taux
/// forfaitaire : un quart (art. 86a LTVA).
pub const PART_D_ACOMPTE_EFFECTIVE: Decimal = Decimal::from_parts(25, 0, 0, false, 2);

/// La part de l'impôt attendue à l'acompte en TDFN : la moitié (art. 86a LTVA).
pub const PART_D_ACOMPTE_TDFN: Decimal = Decimal::from_parts(50, 0, 0, false, 2);

/// Le minimum d'un acompte en méthode effective et au taux forfaitaire : 500 CHF
/// (art. 86a LTVA ; réemployé par 87-5a).
pub const MINIMUM_D_ACOMPTE_EFFECTIVE: Decimal = Decimal::from_parts(500, 0, 0, false, 0);

/// Le minimum de l'acompte en TDFN : 1 000 CHF (art. 86a LTVA ; réemployé par
/// 87-5a).
pub const MINIMUM_D_ACOMPTE_TDFN: Decimal = Decimal::from_parts(1_000, 0, 0, false, 0);

/// Montant **positif de convention** passé à [`vat_payment::statut_du_paiement`]
/// pour la seule remise non faite ([`interet_de_remise_depuis`]) : Kesh n'en
/// connaît pas le montant, seul son signe compte (C-4-20). Un acompte saisi
/// passe son propre montant ; un acompte légal n'appelle pas la fonction.
pub const MONTANT_SUPPOSE_DU: Decimal = Decimal::ONE;

// ---------------------------------------------------------------------------
// Échéances d'une période (AC-2)
// ---------------------------------------------------------------------------

/// L'échéance de remise d'une période et l'échéance légale de son paiement tant
/// qu'aucune version n'est déposée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EcheancesDeLaPeriode {
    /// [`echeance_de_remise`] (art. 71 LTVA).
    pub filing_due: NaiveDate,
    /// Sans version déposée : la même date (art. 86 al. 1 LTVA, l'impôt dû se
    /// paie dans le délai de remise). Une version déposée a l'échéance de son
    /// détail (Epic 104), servie par le service à la place de celle-ci.
    pub payment_due: NaiveDate,
}

/// Les échéances d'une période calendaire, par la seule règle de 84-5.
pub fn echeances_de_la_periode(
    p: &PeriodeCalendaire,
    periodicite: VatPeriodicity,
) -> EcheancesDeLaPeriode {
    let filing_due = echeance_de_remise(p, periodicite);
    EcheancesDeLaPeriode {
        filing_due,
        payment_due: filing_due,
    }
}

/// Le sens d'un montant (AC-4) : positif → paiement à l'AFC, négatif →
/// remboursement, nul → aucun. Aucun second type de sens : celui de l'Epic 104.
pub fn sens_du_montant(montant: Decimal) -> Option<Direction> {
    if montant > Decimal::ZERO {
        Some(Direction::Payment)
    } else if montant < Decimal::ZERO {
        Some(Direction::Refund)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Statut d'échéance (AC-3)
// ---------------------------------------------------------------------------

/// L'état de dépôt d'une période, tel que `StatutDepot.status` le sert (84-3a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatDeDepot {
    /// Rien de commencé.
    None,
    /// Un brouillon seul.
    Draft,
    /// Une version courante déposée.
    Filed,
    /// La version courante est rouverte.
    Reopened,
}

impl EtatDeDepot {
    /// L'état d'après la chaîne servie (`none`, `draft`, `filed`, `reopened`),
    /// `None` pour une valeur inconnue.
    pub fn depuis(s: &str) -> Option<Self> {
        match s {
            "none" => Some(Self::None),
            "draft" => Some(Self::Draft),
            "filed" => Some(Self::Filed),
            "reopened" => Some(Self::Reopened),
            _ => None,
        }
    }
}

/// L'entrée minimale du statut d'échéance : l'état de dépôt et le brouillon
/// éventuel (le service la remplit depuis `StatutDepot`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatutDeDepot {
    pub status: EtatDeDepot,
    pub draft_id: Option<i64>,
}

/// Le statut d'échéance d'une période : **liste close** de sept valeurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StatutDEcheance {
    NotRegistered,
    Filed,
    Reopened,
    Overdue,
    Draft,
    ToFile,
    Upcoming,
}

impl StatutDEcheance {
    /// Les sept valeurs, dans l'ordre de la règle.
    pub const ALL: [StatutDEcheance; 7] = [
        Self::NotRegistered,
        Self::Filed,
        Self::Reopened,
        Self::Overdue,
        Self::Draft,
        Self::ToFile,
        Self::Upcoming,
    ];

    /// La valeur sérialisée.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NotRegistered => "not_registered",
            Self::Filed => "filed",
            Self::Reopened => "reopened",
            Self::Overdue => "overdue",
            Self::Draft => "draft",
            Self::ToFile => "to_file",
            Self::Upcoming => "upcoming",
        }
    }
}

/// Le statut d'échéance d'une période, dans cet ordre : `not_registered` si
/// aucun jour n'est inscrit (`inscrite = false`, bornes assujetties absentes,
/// quel que soit le motif d'indisponibilité) ; `filed` ; `reopened` ; `overdue`
/// si rien n'est déposé et `aujourd_hui > echeance` (le jour de l'échéance
/// n'est pas en retard ; un brouillon n'y change rien) ; `draft` ; `to_file` si
/// la période est terminée (`fin_de_periode < aujourd_hui`) ; sinon `upcoming`
/// (règle de [`est_provisoire`](crate::accounting::vat_form::est_provisoire)).
pub fn statut_d_echeance(
    depot: &StatutDeDepot,
    inscrite: bool,
    fin_de_periode: NaiveDate,
    echeance: NaiveDate,
    aujourd_hui: NaiveDate,
) -> StatutDEcheance {
    if !inscrite {
        return StatutDEcheance::NotRegistered;
    }
    match depot.status {
        EtatDeDepot::Filed => StatutDEcheance::Filed,
        EtatDeDepot::Reopened => StatutDEcheance::Reopened,
        EtatDeDepot::None | EtatDeDepot::Draft if aujourd_hui > echeance => {
            StatutDEcheance::Overdue
        }
        EtatDeDepot::Draft => StatutDEcheance::Draft,
        EtatDeDepot::None
            if crate::accounting::vat_form::est_provisoire(fin_de_periode, aujourd_hui) =>
        {
            StatutDEcheance::Upcoming
        }
        EtatDeDepot::None => StatutDEcheance::ToFile,
    }
}

/// Le premier jour de l'intérêt moratoire d'une remise manquée
/// (`filingInterestFrom`) : pour le seul statut `overdue`, celui que rend
/// [`vat_payment::statut_du_paiement`] sur [`MONTANT_SUPPOSE_DU`] (le lendemain
/// de l'échéance) ; `None` sinon. Aucune seconde règle du retard.
pub fn interet_de_remise_depuis(
    statut: StatutDEcheance,
    echeance: NaiveDate,
    aujourd_hui: NaiveDate,
) -> Option<NaiveDate> {
    if statut != StatutDEcheance::Overdue {
        return None;
    }
    vat_payment::statut_du_paiement(false, MONTANT_SUPPOSE_DU, Some(echeance), aujourd_hui)
        .interest_from
}

// ---------------------------------------------------------------------------
// Délais de correction (AC-11 étape 3)
// ---------------------------------------------------------------------------

/// Les délais de correction de l'échéancier : ceux de
/// [`delais_de_correction`](crate::accounting::vat_annual::delais_de_correction),
/// tels quels pour une année réglée ; pour une année **sans réglage**, la
/// périodicité de la période de dépôt est supposée quand cette période tombe
/// dans l'année même (`deadline_period.year == year`), ce que 84-5 ne marque
/// pas (elle y prend la périodicité de l'année, ici supposée). Un délai dont la
/// période de dépôt tombe dans une année suivante garde la marque de 84-5
/// (réglée : `false` ; non réglée : déjà `true`). Une année sans aucun jour
/// inscrit (`inscrit = false`) n'en rend aucun.
pub fn delais_de_l_echeancier(
    mut delais: Vec<DelaiDeCorrection>,
    year: i32,
    reglage_present: bool,
    inscrit: bool,
) -> Vec<DelaiDeCorrection> {
    // Revue de code P1 (M3) : une société non inscrite de l'année n'a aucun
    // délai de correction de TVA.
    if !inscrit {
        return Vec::new();
    }
    if !reglage_present {
        for d in delais.iter_mut() {
            if d.deadline_period.year == year {
                d.deadline_period.periodicity_assumed = true;
            }
        }
    }
    delais
}

// ---------------------------------------------------------------------------
// Acomptes (AC-5)
// ---------------------------------------------------------------------------

/// Un acompte légal attendu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcompteAttendu {
    pub sequence: u32,
    pub due_date: NaiveDate,
    /// La part de l'impôt attendue (1/4 ou 1/2).
    pub share: Decimal,
}

/// Les échéances légales des acomptes d'une méthode — `(séquence, mois, jour)`
/// — et la part de l'impôt de chacun : trois au quart en méthode effective et
/// au taux forfaitaire, une à la moitié en TDFN (art. 86a LTVA). Seule
/// écriture de ce choix ([`acomptes_attendus`], et les notices d'un acompte
/// saisi, `vat_instalments`, Story 87-5a).
pub fn echeances_legales(method: VatMethod) -> (&'static [(u32, u32, u32)], Decimal) {
    match method {
        VatMethod::Effective | VatMethod::FlatRate => {
            (&ACOMPTES_EFFECTIVE, PART_D_ACOMPTE_EFFECTIVE)
        }
        VatMethod::NetTaxRate => (&ACOMPTES_TDFN, PART_D_ACOMPTE_TDFN),
    }
}

/// Le minimum d'un acompte pour une méthode (500 CHF, 1 000 en TDFN).
pub fn minimum_d_acompte(method: VatMethod) -> Decimal {
    match method {
        VatMethod::Effective | VatMethod::FlatRate => MINIMUM_D_ACOMPTE_EFFECTIVE,
        VatMethod::NetTaxRate => MINIMUM_D_ACOMPTE_TDFN,
    }
}

/// Les acomptes légaux d'une année : aucun hors périodicité annuelle (l'art. 86a
/// ne vise que le décompte annuel) ; trois (30 mai, 30 août, 30 novembre, un
/// quart) en méthode effective et au taux forfaitaire ; un (30 août, la moitié)
/// en TDFN ; seuls ceux dont l'échéance tombe dans une inscription.
pub fn acomptes_attendus(
    reglage: &ReglageAnnee,
    inscriptions: &[crate::accounting::vat_settings::Inscription],
) -> Vec<AcompteAttendu> {
    if reglage.periodicity != VatPeriodicity::Yearly {
        return Vec::new();
    }
    let (dates, part) = echeances_legales(reglage.method);
    dates
        .iter()
        .filter_map(|&(sequence, mois, jour)| {
            NaiveDate::from_ymd_opt(reglage.year, mois, jour).map(|due_date| AcompteAttendu {
                sequence,
                due_date,
                share: part,
            })
        })
        // Revue de code P1 (L2) : seul un acompte dont l'échéance tombe dans
        // une inscription est attendu.
        .filter(|a| {
            crate::accounting::vat_settings::inscription_a_la_date(inscriptions, a.due_date)
                .is_some()
        })
        .collect()
}

/// Le statut d'un acompte : `expected` (légal, non saisi) ou celui du paiement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatutAcompte {
    /// Acompte légal non saisi : jamais « en retard » (Kesh ne sait pas si
    /// l'AFC l'a facturé, C-4-7).
    Expected,
    /// Acompte saisi (87-5a) : le statut de [`vat_payment::statut_du_paiement`].
    Paiement(StatutPaiement),
}

impl StatutAcompte {
    /// `expected`, ou `open`, `paid`, `overdue`, `nothing_due`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Expected => "expected",
            Self::Paiement(s) => s.as_str(),
        }
    }
}

/// Le statut d'un acompte et le premier jour de son intérêt moratoire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatutDAcompte {
    pub status: StatutAcompte,
    pub interest_from: Option<NaiveDate>,
}

/// Le statut d'un acompte : `saisi = None` → `expected` ; `Some((rapproche,
/// montant))` (acompte saisi par 87-5a) → [`vat_payment::statut_du_paiement`]
/// sur son échéance (art. 87 al. 1bis) — aucune seconde règle du retard.
pub fn statut_d_acompte(
    due_date: NaiveDate,
    saisi: Option<(bool, Decimal)>,
    aujourd_hui: NaiveDate,
) -> StatutDAcompte {
    match saisi {
        None => StatutDAcompte {
            status: StatutAcompte::Expected,
            interest_from: None,
        },
        Some((rapproche, montant)) => {
            let s =
                vat_payment::statut_du_paiement(rapproche, montant, Some(due_date), aujourd_hui);
            StatutDAcompte {
                status: StatutAcompte::Paiement(s.status),
                interest_from: s.interest_from,
            }
        }
    }
}

/// Un acompte **saisi** (Story 87-5a), tel que l'échéancier le lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcompteSaisiLu {
    pub id: i64,
    pub sequence: u32,
    pub due_date: NaiveDate,
    /// Toujours positif (`chk_vat_instalments_amount`).
    pub amount: Decimal,
    /// Un paiement rapproché (`payment_entry_id` posé).
    pub rapproche: bool,
}

/// D'où viennent les acomptes de l'échéancier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceDesAcomptes {
    /// Les acomptes légaux attendus (aucun saisi).
    Legal,
    /// Les acomptes saisis (Story 87-5a).
    Recorded,
}

impl SourceDesAcomptes {
    /// `legal` ou `recorded`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Legal => "legal",
            Self::Recorded => "recorded",
        }
    }
}

/// Un acompte de l'échéancier : légal (`share` posée, ni montant ni
/// identifiant) ou saisi (`amount` et `instalment_id` posés, `share` absente).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcompteDeLEcheancier {
    pub sequence: u32,
    pub due_date: NaiveDate,
    pub share: Option<Decimal>,
    pub amount: Option<Decimal>,
    pub instalment_id: Option<i64>,
    pub statut: StatutDAcompte,
}

/// Les acomptes de l'échéancier (Story 87-5a, AC-15) : dès qu'un acompte est
/// saisi pour l'année, les **seuls** acomptes saisis (`recorded`), quelle que
/// soit la périodicité (un acompte admis ne disparaît pas de l'échéancier,
/// Q-5a-4) ; sinon les acomptes légaux attendus (`legal`) ; `None` s'il n'y a
/// ni l'un ni l'autre. Le statut d'un acompte saisi est celui de
/// [`statut_d_acompte`] avec `saisi = Some((rapproche, amount))` — jamais
/// `nothing_due`, le montant étant positif.
pub fn acomptes_de_l_echeancier(
    attendus: &[AcompteAttendu],
    saisis: &[AcompteSaisiLu],
    aujourd_hui: NaiveDate,
) -> Option<(SourceDesAcomptes, Vec<AcompteDeLEcheancier>)> {
    if !saisis.is_empty() {
        let mut items: Vec<AcompteDeLEcheancier> = saisis
            .iter()
            .map(|s| AcompteDeLEcheancier {
                sequence: s.sequence,
                due_date: s.due_date,
                share: None,
                amount: Some(s.amount),
                instalment_id: Some(s.id),
                statut: statut_d_acompte(s.due_date, Some((s.rapproche, s.amount)), aujourd_hui),
            })
            .collect();
        items.sort_by_key(|a| a.sequence);
        return Some((SourceDesAcomptes::Recorded, items));
    }
    if attendus.is_empty() {
        return None;
    }
    Some((
        SourceDesAcomptes::Legal,
        attendus
            .iter()
            .map(|a| AcompteDeLEcheancier {
                sequence: a.sequence,
                due_date: a.due_date,
                share: Some(a.share),
                amount: None,
                instalment_id: None,
                statut: statut_d_acompte(a.due_date, None, aujourd_hui),
            })
            .collect(),
    ))
}

// ---------------------------------------------------------------------------
// Chiffre d'affaires du seuil (AC-6)
// ---------------------------------------------------------------------------

/// Une ligne de base de vente comptée au chiffre approché : rôle `Base` ou
/// `BaseDeferred`, code de genre `Sale`.
fn est_une_base_de_vente(l: &LigneCodeeLue, codes: &HashMap<i64, CodeDuFormulaire>) -> bool {
    matches!(l.vat_role, VatLineRole::Base | VatLineRole::BaseDeferred)
        && codes
            .get(&l.vat_code_id)
            .is_some_and(|c| c.lu.kind == VatCodeKind::Sale)
}

/// Le chiffre d'affaires **approché** par les ventes codées : somme, crédit −
/// débit, des lignes de base (`Base` **et** `BaseDeferred`) de genre `Sale`
/// dont le chiffre posé n'est pas [`CHIFFRE_EXCLUES`]. Les lignes `Tax` ne
/// comptent pas (hors TVA), ni les genres `Outside` ; une base au débit
/// diminue. Les deux rôles de base comptent ensemble : en reçu, la base est
/// écrite en `BaseDeferred` à la validation et, pour un code sans impôt,
/// déplacée vers `Base` au règlement — la somme la compte une fois, au moment
/// convenu (art. 10 al. 2bis).
pub fn chiffre_d_affaires_par_codes(
    lignes: &[LigneCodeeLue],
    codes: &HashMap<i64, CodeDuFormulaire>,
) -> Decimal {
    lignes
        .iter()
        .filter(|l| est_une_base_de_vente(l, codes))
        .filter(|l| codes[&l.vat_code_id].lu.form_box != Some(CHIFFRE_EXCLUES))
        .map(|l| l.credit - l.debit)
        .sum()
}

/// `true` si au moins une ligne de base de vente codée existe (quel qu'en soit
/// le chiffre).
pub fn a_des_ventes_codees(
    lignes: &[LigneCodeeLue],
    codes: &HashMap<i64, CodeDuFormulaire>,
) -> bool {
    lignes.iter().any(|l| est_une_base_de_vente(l, codes))
}

/// Le chiffre d'affaires approché par les comptes de produits : le mouvement net
/// (crédit − débit) des comptes de type `Revenue` de l'année, tel quel
/// (approximation : y entrent les produits financiers et exceptionnels, et la
/// TVA si les produits sont saisis TVA comprise).
pub fn chiffre_d_affaires_par_produits(mouvement_des_produits: Decimal) -> Decimal {
    mouvement_des_produits
}

/// La base d'un chiffre d'affaires approché.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BaseDuChiffre {
    VatCodes,
    RevenueAccounts,
}

impl BaseDuChiffre {
    /// `vat_codes` ou `revenue_accounts`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::VatCodes => "vat_codes",
            Self::RevenueAccounts => "revenue_accounts",
        }
    }
}

/// Un chiffre d'affaires approché et sa base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chiffre {
    pub amount: Decimal,
    pub basis: BaseDuChiffre,
}

/// La seule règle du choix de la base : par les codes dès qu'une vente codée
/// existe dans l'année (même si le chiffre est nul) ; sinon par les produits si
/// leur mouvement est positif (un mouvement négatif n'est pas un chiffre
/// d'affaires) ; sinon aucun chiffre (une année dont les ventes
/// ne portent pas de code ne se lit pas comme un chiffre nul).
pub fn choisir_le_chiffre(
    par_codes: Decimal,
    a_des_ventes_codees: bool,
    mouvement_des_produits: Decimal,
) -> Option<Chiffre> {
    if a_des_ventes_codees {
        Some(Chiffre {
            amount: par_codes,
            basis: BaseDuChiffre::VatCodes,
        })
    } else if mouvement_des_produits > Decimal::ZERO {
        Some(Chiffre {
            amount: chiffre_d_affaires_par_produits(mouvement_des_produits),
            basis: BaseDuChiffre::RevenueAccounts,
        })
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Notices (AC-7)
// ---------------------------------------------------------------------------

/// Le seuil de libération est atteint par une société non inscrite (art. 14
/// al. 3 ; l'inscription s'annonce dans les 30 jours, art. 66).
pub const NOTICE_THRESHOLD_REACHED: &str = "VAT_CALENDAR_THRESHOLD_REACHED";
/// Une société inscrite reste sous le seuil pour une année terminée (art. 14
/// al. 5 : une baisse s'annonce).
pub const NOTICE_BELOW_THRESHOLD: &str = "VAT_CALENDAR_BELOW_THRESHOLD";
/// L'année d'une société inscrite n'est pas réglée.
pub const NOTICE_YEAR_NOT_SET: &str = "VAT_CALENDAR_YEAR_NOT_SET";
/// La périodicité de la période de dépôt d'une correction est supposée.
pub const NOTICE_PERIODICITY_ASSUMED: &str = "VAT_CALENDAR_PERIODICITY_ASSUMED";
/// « 60 jours » calculé ; l'usage d'une date arrondie reste à confirmer (C-0-8).
pub const NOTICE_DUE_DATE_UNCONFIRMED: &str = "VAT_CALENDAR_DUE_DATE_UNCONFIRMED";

/// Les codes des notices de l'échéancier, dans l'ordre où elles sont rendues :
/// **liste close**.
pub const NOTICE_CODES: [&str; 5] = [
    NOTICE_THRESHOLD_REACHED,
    NOTICE_BELOW_THRESHOLD,
    NOTICE_YEAR_NOT_SET,
    NOTICE_PERIODICITY_ASSUMED,
    NOTICE_DUE_DATE_UNCONFIRMED,
];

/// Une notice de l'échéancier : son code et ses paramètres (le message est
/// traduit par l'API).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeEcheancier {
    pub code: &'static str,
    pub params: serde_json::Value,
}

/// Ce que les notices lisent.
#[derive(Debug, Clone)]
pub struct FaitsDeLEcheancier<'a> {
    pub year: i32,
    pub aujourd_hui: NaiveDate,
    /// Au moins un jour de l'année civile est couvert par une inscription.
    pub inscrit: bool,
    pub reglage_present: bool,
    pub chiffre: Option<Chiffre>,
    pub mouvement_des_produits: Decimal,
    pub delais: &'a [DelaiDeCorrection],
    /// La périodicité supposée d'une période de dépôt non réglée : celle de
    /// l'année, trimestrielle pour une année sans réglage (celle que
    /// `delai_de` emploie dans ses deux branches « supposée »).
    pub periodicite_supposee: VatPeriodicity,
    /// Au moins une période infra-annuelle est listée.
    pub periodes_infra_annuelles: bool,
}

fn params_du_seuil(year: i32, c: &Chiffre) -> serde_json::Value {
    serde_json::json!({
        "year": year,
        "turnover": vat_payment::montant_en_texte(c.amount),
        "threshold": vat_payment::montant_en_texte(SEUIL_LIBERATION),
        "basis": c.basis.as_str(),
    })
}

/// Les notices de l'échéancier, dans l'ordre de [`NOTICE_CODES`] : signaler,
/// jamais refuser. Le seuil se compare à `>=` (« atteint », art. 14 al. 3) ;
/// « sous le seuil » seulement pour une année terminée, et si le mouvement des
/// produits est lui aussi sous le seuil (des ventes non codées ne font pas
/// annoncer une baisse).
pub fn notices(f: &FaitsDeLEcheancier<'_>) -> Vec<NoticeEcheancier> {
    let mut out = Vec::new();
    if let Some(c) = &f.chiffre {
        if !f.inscrit && c.amount >= SEUIL_LIBERATION {
            out.push(NoticeEcheancier {
                code: NOTICE_THRESHOLD_REACHED,
                params: params_du_seuil(f.year, c),
            });
        }
        let terminee = NaiveDate::from_ymd_opt(f.year, 12, 31).is_some_and(|d| d < f.aujourd_hui);
        if f.inscrit
            && terminee
            && c.amount < SEUIL_LIBERATION
            && f.mouvement_des_produits < SEUIL_LIBERATION
        {
            out.push(NoticeEcheancier {
                code: NOTICE_BELOW_THRESHOLD,
                params: params_du_seuil(f.year, c),
            });
        }
    }
    if f.inscrit && !f.reglage_present {
        out.push(NoticeEcheancier {
            code: NOTICE_YEAR_NOT_SET,
            params: serde_json::json!({ "year": f.year }),
        });
    }
    for d in f
        .delais
        .iter()
        .filter(|d| f.inscrit && d.deadline_period.periodicity_assumed)
    {
        out.push(NoticeEcheancier {
            code: NOTICE_PERIODICITY_ASSUMED,
            params: serde_json::json!({
                "year": d.deadline_period.year,
                "fiscalYearName": d.fiscal_year_name,
                "periodicity": f.periodicite_supposee.as_str(),
            }),
        });
    }
    if f.periodes_infra_annuelles {
        out.push(NoticeEcheancier {
            code: NOTICE_DUE_DATE_UNCONFIRMED,
            params: serde_json::json!({}),
        });
    }
    out
}

/// `true` si l'année civile `year` porte au moins un jour inscrit.
pub fn annee_inscrite(
    inscriptions: &[crate::accounting::vat_settings::Inscription],
    year: i32,
) -> bool {
    match (
        NaiveDate::from_ymd_opt(year, 1, 1),
        NaiveDate::from_ymd_opt(year, 12, 31),
    ) {
        (Some(du), Some(au)) => crate::accounting::vat_form::bornes_assujetties(
            &PeriodeCalendaire { numero: 1, du, au },
            inscriptions,
        )
        .is_some(),
        _ => false,
    }
}

/// `true` pour une périodicité infra-annuelle (mensuelle, trimestrielle,
/// semestrielle).
pub fn est_infra_annuelle(p: VatPeriodicity) -> bool {
    p != VatPeriodicity::Yearly
}

#[cfg(test)]
#[path = "vat_calendar_tests.rs"]
mod tests;
