//! Le recodage des lignes sans code TVA — les règles pures (Story 82-3b, AC-1 ;
//! conception TVA § 1.3, § 8 points 2 et 4).
//!
//! Le recodage liste, sur une période et des comptes choisis, les lignes
//! d'écriture **sans code TVA** et le code que Kesh propose (le défaut du
//! compte, ou son équivalent pour la méthode de l'année, par
//! [`super::vat_lines::proposer_code`]), puis pose par lots les codes que
//! l'utilisateur confirme, par le geste « attributs de ligne » (Story 82-2a).
//! Ce module ne porte que ce qui se juge sans lire la base :
//!
//! - [`attribuer_groupes`] — le groupe d'une ligne codée, **la règle du groupe
//!   par code** de la saisie (`groupFor` de 81-5a), sans jamais rejoindre le
//!   groupe d'une ligne de TVA sans base (ce serait l'appariement, Story 82-4) ;
//! - [`raison_d_ecriture`] — ce qui, à la date d'une écriture, retient **toute**
//!   proposition sur ses lignes ;
//! - [`classer_candidate`] — pourquoi une ligne n'a pas de proposition.
//!
//! La lecture, l'aperçu et la boucle du lot vivent dans `kesh-db`
//! (`repositories::vat_recoding`) ; les formes JSON dans `kesh-api`
//! (`routes::vat_recoding`) — choix C-82-3b-17.

use std::collections::{BTreeSet, HashMap};

use rust_decimal::Decimal;

use super::vat_codes::{VatCodeKind, VatMethod};
use super::vat_lines::{
    CodeLu, EntreeProposition, LineVat, Proposition, TauxALaDate, VatLineRole,
    est_cote_impot_prealable, tolerance_tva, tva_attendue,
};
use super::vat_settings::{StatutTva, VatConsideration};
use crate::chart_of_accounts::AccountRole;

/// Le plus grand numéro de groupe (contrainte `chk_jel_vat_group`, 1 à 999).
pub const GROUPE_MAX: i16 = 999;

/// Une ligne **déjà codée** de l'écriture, telle que l'attribution des groupes
/// la lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneCodee {
    pub code_id: i64,
    pub role: VatLineRole,
    pub group: i16,
}

/// Aucun numéro de groupe libre (1 à 999) dans l'écriture. Inatteignable en
/// pratique : une écriture porte au plus 500 lignes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepassementGroupes;

/// Le groupe de chaque ligne **neuve** `(line_id, code_id)` d'une écriture
/// (AC-1, C-82-3b-4) — la règle du « groupe par code » de la saisie (81-5a,
/// AC-4, `groupFor`) :
///
/// 1. le **plus petit groupe porté par une ligne de base** (rôle non `tax`) de
///    son code dans l'écriture ;
/// 2. sinon le groupe déjà attribué, dans cet appel, à une ligne neuve du même
///    code (deux bases au même code partagent une ligne de TVA, conception
///    § 1.3) ;
/// 3. sinon le **plus petit numéro libre** de 1 à 999 : porté par aucune
///    ligne de l'écriture — ligne `tax` comprise, quel que soit son code — ni
///    déjà attribué dans l'appel.
///
/// ⛔ Une ligne neuve ne rejoint **jamais** le groupe d'une ligne `tax` sans
/// base : lier une base à une ligne de TVA est l'appariement (conception § 8,
/// point 3), avec son contrôle base × taux — Story 82-4.
///
/// Rend les groupes dans l'ordre de `nouvelles` ; aucun numéro libre →
/// [`DepassementGroupes`].
pub fn attribuer_groupes(
    existantes: &[LigneCodee],
    nouvelles: &[(i64, i64)],
) -> Result<Vec<(i64, i16)>, DepassementGroupes> {
    let mut pris: BTreeSet<i16> = existantes.iter().map(|l| l.group).collect();
    let mut par_code: HashMap<i64, i16> = HashMap::new();
    for l in existantes.iter().filter(|l| !l.role.is_tax()) {
        par_code
            .entry(l.code_id)
            .and_modify(|g| *g = (*g).min(l.group))
            .or_insert(l.group);
    }
    let mut out = Vec::with_capacity(nouvelles.len());
    for &(line_id, code_id) in nouvelles {
        let groupe = match par_code.get(&code_id) {
            Some(g) => *g,
            None => {
                let libre = (1..=GROUPE_MAX)
                    .find(|g| !pris.contains(g))
                    .ok_or(DepassementGroupes)?;
                pris.insert(libre);
                par_code.insert(code_id, libre);
                libre
            }
        };
        out.push((line_id, groupe));
    }
    Ok(out)
}

/// Pourquoi une ligne candidate n'a pas de proposition (AC-1, AC-2). **Une**
/// énumération, lue par la liste (`proposal.reason`) et par l'application
/// (refus `VAT_RECODING_*`, AC-4 pas 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaisonSansProposition {
    /// Le compte ne porte aucun code par défaut.
    NoDefault,
    /// La société n'est pas assujettie à la date (seul un défaut hors champ ou
    /// une vente sans catégorie se propose, jamais un équivalent).
    NotAssessed,
    /// Le défaut est inactif, non valide pour la méthode ou non offert à la
    /// méthode (le code sans impôt préalable hors méthode effective,
    /// `super::vat_lines_documents::offert_a_la_methode`), sans équivalent
    /// actif, valide et offert.
    DefaultNotValid,
    /// L'année est décomptée selon les contre-prestations **reçues** : la TVA
    /// naît du règlement (C-82-3b-11).
    ReceivedMode,
    /// TDFN ou taux forfaitaire, et l'écriture porte une ligne sur un compte
    /// de TVA : tenue « en effective », elle se corrige d'abord (C-82-3b-12).
    NetRateVatLine,
    /// L'écriture porte une ligne sur un compte de TVA **sans code** : sa base
    /// et sa TVA se rattachent ensemble par l'appariement (Story 82-4,
    /// C-82-3b-15).
    VatLineToPair,
    /// L'écriture porte au moins une ligne codée : une ligne laissée sans code
    /// est un choix de la saisie (part non déductible, C-82-3b-13).
    EntryPartlyCoded,
}

impl RaisonSansProposition {
    /// Les sept raisons, dans l'ordre de déclaration.
    pub const ALL: [RaisonSansProposition; 7] = [
        Self::NoDefault,
        Self::NotAssessed,
        Self::DefaultNotValid,
        Self::ReceivedMode,
        Self::NetRateVatLine,
        Self::VatLineToPair,
        Self::EntryPartlyCoded,
    ];

    /// Représentation JSON (`proposal.reason`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NoDefault => "NO_DEFAULT",
            Self::NotAssessed => "NOT_ASSESSED",
            Self::DefaultNotValid => "DEFAULT_NOT_VALID",
            Self::ReceivedMode => "RECEIVED_MODE",
            Self::NetRateVatLine => "NET_RATE_VAT_LINE",
            Self::VatLineToPair => "VAT_LINE_TO_PAIR",
            Self::EntryPartlyCoded => "ENTRY_PARTLY_CODED",
        }
    }
}

/// Ce que [`raison_d_ecriture`] lit d'une écriture (toutes ses lignes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FaitsEcriture {
    /// Au moins une ligne porte un code TVA.
    pub porte_une_ligne_codee: bool,
    /// Au moins une ligne est passée sur un compte de TVA (codée ou non).
    pub porte_une_ligne_de_compte_de_tva: bool,
    /// Au moins une ligne est passée sur un compte de TVA **sans code**.
    pub porte_une_ligne_de_tva_sans_code: bool,
}

/// Ce qui, à la date de l'écriture, retient **toute** proposition sur ses
/// lignes (AC-1), dans cet ordre :
///
/// 1. [`RaisonSansProposition::ReceivedMode`] — assujettie, année en
///    contre-prestations reçues ;
/// 2. [`RaisonSansProposition::NetRateVatLine`] — assujettie, méthode TDFN ou
///    taux forfaitaire, et une ligne sur un compte de TVA ;
/// 3. [`RaisonSansProposition::VatLineToPair`] — une ligne sur un compte de
///    TVA sans code ;
/// 4. [`RaisonSansProposition::EntryPartlyCoded`] — une ligne codée ;
///
/// sinon `None`. À l'application, les deux premières refusent l'écriture, les
/// deux autres non : le code y est choisi par l'utilisateur.
pub fn raison_d_ecriture(
    statut: &StatutTva,
    faits: &FaitsEcriture,
) -> Option<RaisonSansProposition> {
    if let StatutTva::Assujetti { reglage, .. } = statut {
        if reglage.consideration == VatConsideration::Received {
            return Some(RaisonSansProposition::ReceivedMode);
        }
        if matches!(reglage.method, VatMethod::NetTaxRate | VatMethod::FlatRate)
            && faits.porte_une_ligne_de_compte_de_tva
        {
            return Some(RaisonSansProposition::NetRateVatLine);
        }
    }
    if faits.porte_une_ligne_de_tva_sans_code {
        return Some(RaisonSansProposition::VatLineToPair);
    }
    if faits.porte_une_ligne_codee {
        return Some(RaisonSansProposition::EntryPartlyCoded);
    }
    None
}

/// Pourquoi une ligne candidate n'a pas de proposition (AC-1) — `None` si
/// `proposition` porte un code ; sinon, dans cet ordre :
/// [`RaisonSansProposition::NoDefault`] (aucun défaut de compte),
/// [`RaisonSansProposition::NotAssessed`] (non assujettie à la date),
/// [`RaisonSansProposition::DefaultNotValid`] (défaut inactif, non valide
/// pour la méthode ou non offert à la méthode — le code sans impôt préalable
/// hors méthode effective —, sans équivalent actif, valide et offert).
pub fn classer_candidate(
    entree: &EntreeProposition<'_>,
    proposition: &Proposition,
) -> Option<RaisonSansProposition> {
    if proposition.code_id.is_some() {
        return None;
    }
    if entree.defaut.is_none() {
        return Some(RaisonSansProposition::NoDefault);
    }
    if matches!(entree.statut, StatutTva::NonAssujetti { .. }) {
        return Some(RaisonSansProposition::NotAssessed);
    }
    Some(RaisonSansProposition::DefaultNotValid)
}

// ---------------------------------------------------------------------------
// Story 82-4a — l'appariement des lignes de TVA (conception § 8, point 3)
// ---------------------------------------------------------------------------

/// Pourquoi une ligne de TVA sans code reste « à rattacher » (Story 82-4a,
/// AC-1). **Une** énumération, lue par la liste (`pairing.reason`,
/// `toAttach[].reason`) et par l'application (le recalcul). Les trois premières
/// valeurs ont les chaînes de [`RaisonSansProposition`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaisonARattacher {
    /// L'année est décomptée selon les contre-prestations reçues (TVA-7).
    ReceivedMode,
    /// TDFN ou taux forfaitaire : la vente s'écrit TVA comprise, sans ligne de
    /// TVA ; l'écriture a été tenue « en effective ».
    NetRateVatLine,
    /// La société n'est pas assujettie à la date (hors inscription, ou année
    /// non réglée).
    NotAssessed,
    /// La ligne est passée sur un compte de TVA différé (TVA-7).
    DeferredVatAccount,
    /// Plusieurs lectures concordent : aucune n'est choisie.
    Ambiguous,
    /// Aucun ensemble ne concorde, et un ensemble compatible a été écarté faute
    /// de taux à la date.
    RateMissing,
    /// La somme des attendus de plusieurs codes concorde : une ligne de TVA
    /// pour plusieurs codes, que seule une correction des montants scinderait.
    SeveralCodes,
    /// Aucun ensemble de bases de genre compatible.
    NoBase,
    /// Des bases compatibles existent, aucune ne concorde.
    NoMatch,
}

impl RaisonARattacher {
    /// Les neuf raisons, dans l'ordre de déclaration.
    pub const ALL: [RaisonARattacher; 9] = [
        Self::ReceivedMode,
        Self::NetRateVatLine,
        Self::NotAssessed,
        Self::DeferredVatAccount,
        Self::Ambiguous,
        Self::RateMissing,
        Self::SeveralCodes,
        Self::NoBase,
        Self::NoMatch,
    ];

    /// Représentation JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ReceivedMode => RaisonSansProposition::ReceivedMode.as_str(),
            Self::NetRateVatLine => RaisonSansProposition::NetRateVatLine.as_str(),
            Self::NotAssessed => RaisonSansProposition::NotAssessed.as_str(),
            Self::DeferredVatAccount => "DEFERRED_VAT_ACCOUNT",
            Self::Ambiguous => "AMBIGUOUS",
            Self::RateMissing => "RATE_MISSING",
            Self::SeveralCodes => "SEVERAL_CODES",
            Self::NoBase => "NO_BASE",
            Self::NoMatch => "NO_MATCH",
        }
    }
}

/// Une ligne de l'écriture, telle que l'appariement la lit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneEcriture {
    pub line_id: i64,
    /// Rang de la ligne dans l'écriture (`line_order`) : l'ordre des sorties.
    pub rang: usize,
    pub debit: Decimal,
    pub credit: Decimal,
    /// Le rôle du compte.
    pub role_compte: Option<AccountRole>,
    /// Les attributs TVA actuels.
    pub vat: Option<LineVat>,
    /// Le code que [`super::vat_lines::proposer_code`] propose pour une ligne
    /// **sans code hors compte de TVA** (calculé par le dépôt) ; `None` ailleurs.
    pub proposition: Option<i64>,
}

impl LigneEcriture {
    fn montant(&self) -> Decimal {
        self.debit - self.credit
    }
    fn sur_compte_de_tva(&self) -> bool {
        self.role_compte.is_some_and(|r| r.is_vat_account())
    }
}

/// Ce dont [`apparier`] a besoin, lu par l'appelant : le statut TVA à la date
/// de l'écriture, **toutes** ses lignes, les codes de la société et le taux à
/// la date de chaque catégorie de ces codes.
#[derive(Debug, Clone, Copy)]
pub struct EntreeAppariement<'a> {
    pub statut: &'a StatutTva,
    pub lignes: &'a [LigneEcriture],
    pub codes: &'a HashMap<i64, CodeLu>,
    pub taux: &'a TauxALaDate,
}

/// Un lien base ↔ TVA proposé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paire {
    pub tax_line_id: i64,
    pub code_id: i64,
    /// Le groupe : celui du groupe existant, ou attribué par
    /// [`attribuer_groupes`] ([`grouper_paires`]).
    pub groupe: i16,
    /// Les lignes de base de l'ensemble (ordre des lignes).
    pub bases: Vec<i64>,
    /// Celles des bases qui sont sans code (ensemble proposé) ; vide pour un
    /// groupe existant.
    pub bases_a_coder: Vec<i64>,
}

/// Le résultat de [`apparier`] pour une écriture.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Appariement {
    /// La raison qui retient toute l'écriture (ses lignes de TVA sont alors
    /// toutes dans `a_rattacher` avec elle, sans paire).
    pub raison_ecriture: Option<RaisonARattacher>,
    /// Les paires, dans l'ordre des lignes de TVA.
    pub paires: Vec<Paire>,
    /// Les lignes de TVA à rattacher et leur raison, dans l'ordre des lignes.
    pub a_rattacher: Vec<(i64, RaisonARattacher)>,
}

/// Un ensemble de bases candidat (AC-1, pas 4).
#[derive(Debug, Clone)]
struct Ensemble<'a> {
    code_id: i64,
    code: &'a CodeLu,
    categorie: &'a str,
    /// Les lignes, dans l'ordre des lignes.
    lignes: Vec<&'a LigneEcriture>,
    /// Le groupe existant ; `None` pour un ensemble proposé.
    groupe: Option<i16>,
}

impl Ensemble<'_> {
    fn montant(&self) -> Decimal {
        self.lignes.iter().map(|l| l.montant()).sum()
    }
}

/// Genre du code compatible avec le compte de la ligne de TVA (AC-1, pas 5) :
/// vente ↔ TVA due, achat ↔ impôt préalable, chacun dans la juridiction du code
/// (un code `CH` sur un compte de TVA suisse, un code étranger sur un compte de
/// TVA étrangère — rangs 6 et 6 bis de 81-4b) ; tout autre genre, dont
/// `acquisition` et `correction`, n'apparie rien.
fn genre_compatible(code: &CodeLu, role: Option<AccountRole>) -> bool {
    let suisse = code.jurisdiction.est_suisse();
    match code.kind {
        VatCodeKind::Sale => matches!(
            (suisse, role),
            (true, Some(AccountRole::VatPayable)) | (false, Some(AccountRole::ForeignVatPayable))
        ),
        VatCodeKind::Purchase => matches!(
            (suisse, role),
            (true, Some(AccountRole::VatRecoverable))
                | (false, Some(AccountRole::ForeignVatRecoverable))
        ),
        VatCodeKind::Outside | VatCodeKind::Acquisition | VatCodeKind::Correction => false,
    }
}

/// Le taux de la catégorie de l'ensemble à la date, `None` s'il manque.
fn taux_de(e: &Ensemble<'_>, taux: &TauxALaDate) -> Option<Decimal> {
    taux.get(&(e.code.jurisdiction, e.categorie.to_string()))
        .copied()
        .flatten()
}

/// La part déductible applicable à la ligne de TVA `t` pour l'ensemble `e` :
/// le côté de l'impôt préalable se lit par le classement même de
/// l'avertissement de 81-4b ([`est_cote_impot_prealable`], revue de code P1,
/// L1 — les comptes différés, qu'il compte aussi, sont écartés au pas 3).
fn pct_de(t: &LigneEcriture, e: &Ensemble<'_>) -> Option<Decimal> {
    est_cote_impot_prealable(t.role_compte).then_some(e.code.deductible_pct)
}

/// Même signe, non nuls.
fn meme_signe(a: Decimal, b: Decimal) -> bool {
    !a.is_zero() && !b.is_zero() && a.is_sign_positive() == b.is_sign_positive()
}

/// La concordance de la ligne de TVA `t` et de l'ensemble `e` (AC-1, pas 5) :
/// genre compatible, même signe, taux connu, et l'écart sous la tolérance de
/// l'avertissement de 81-4b ([`tva_attendue`], [`tolerance_tva`]).
fn concorde(t: &LigneEcriture, e: &Ensemble<'_>, taux: &TauxALaDate) -> bool {
    let (mt, mb) = (t.montant(), e.montant());
    if !genre_compatible(e.code, t.role_compte) || !meme_signe(mt, mb) {
        return false;
    }
    let Some(r) = taux_de(e, taux) else {
        return false;
    };
    (mt.abs() - tva_attendue(mb.abs(), r, pct_de(t, e))).abs() <= tolerance_tva(e.lignes.len())
}

/// Les ensembles de bases de l'écriture (AC-1, pas 4).
fn ensembles<'a>(entree: &EntreeAppariement<'a>) -> Vec<Ensemble<'a>> {
    let avec_categorie = |code_id: i64| {
        entree
            .codes
            .get(&code_id)
            .and_then(|c| c.rate_category.as_deref().map(|cat| (c, cat)))
    };
    let mut out: Vec<Ensemble<'a>> = Vec::new();
    if entree.lignes.iter().any(|l| l.vat.is_some()) {
        // Les groupes existants : au moins une base, aucune ligne de TVA, un
        // seul code ; les lignes sans code n'y entrent pas.
        let mut groupes: std::collections::BTreeMap<i16, Vec<&'a LigneEcriture>> =
            std::collections::BTreeMap::new();
        for l in entree.lignes {
            if let Some(v) = &l.vat {
                groupes.entry(v.group).or_default().push(l);
            }
        }
        for (g, mut membres) in groupes {
            membres.sort_by_key(|l| l.rang);
            let vats: Vec<&LineVat> = membres.iter().filter_map(|l| l.vat.as_ref()).collect();
            let code_id = vats[0].code_id;
            if vats.iter().any(|v| v.role.is_tax())
                || vats.iter().any(|v| v.code_id != code_id)
                || membres.iter().any(|l| l.sur_compte_de_tva())
            {
                continue;
            }
            if let Some((code, categorie)) = avec_categorie(code_id) {
                out.push(Ensemble {
                    code_id,
                    code,
                    categorie,
                    lignes: membres,
                    groupe: Some(g),
                });
            }
        }
    } else {
        // Les lignes proposées, un ensemble par code, dans l'ordre de leur
        // première ligne.
        let mut lignes: Vec<&'a LigneEcriture> = entree.lignes.iter().collect();
        lignes.sort_by_key(|l| l.rang);
        for l in lignes {
            let Some(code_id) = l.proposition else {
                continue;
            };
            if l.sur_compte_de_tva() {
                continue;
            }
            let Some((code, categorie)) = avec_categorie(code_id) else {
                continue;
            };
            match out.iter_mut().find(|e| e.code_id == code_id) {
                Some(e) => e.lignes.push(l),
                None => out.push(Ensemble {
                    code_id,
                    code,
                    categorie,
                    lignes: vec![l],
                    groupe: None,
                }),
            }
        }
    }
    out
}

/// La raison de la ligne de TVA `t`, quand elle ne s'apparie pas (AC-1,
/// pas 6), dans l'ordre : `AMBIGUOUS`, `RATE_MISSING`, `SEVERAL_CODES`,
/// `NO_BASE`, `NO_MATCH`.
fn raison_de(
    t: &LigneEcriture,
    ensembles: &[Ensemble<'_>],
    ambigue: bool,
    taux: &TauxALaDate,
) -> RaisonARattacher {
    if ambigue {
        return RaisonARattacher::Ambiguous;
    }
    let compatibles: Vec<&Ensemble<'_>> = ensembles
        .iter()
        .filter(|e| genre_compatible(e.code, t.role_compte))
        .collect();
    if compatibles.iter().any(|e| taux_de(e, taux).is_none()) {
        return RaisonARattacher::RateMissing;
    }
    let mt = t.montant();
    let sommables: Vec<(&Ensemble<'_>, Decimal)> = compatibles
        .iter()
        .filter(|e| meme_signe(mt, e.montant()))
        .filter_map(|e| taux_de(e, taux).map(|r| (*e, r)))
        .collect();
    if sommables.len() >= 2 {
        let attendu: Decimal = sommables
            .iter()
            .map(|(e, r)| tva_attendue(e.montant().abs(), *r, pct_de(t, e)))
            .sum();
        let n: usize = sommables.iter().map(|(e, _)| e.lignes.len()).sum();
        if (mt.abs() - attendu).abs() <= tolerance_tva(n) {
            return RaisonARattacher::SeveralCodes;
        }
    }
    if compatibles.is_empty() {
        return RaisonARattacher::NoBase;
    }
    RaisonARattacher::NoMatch
}

/// Le lien base ↔ TVA que Kesh **propose** dans une écriture (Story 82-4a,
/// AC-1 ; conception § 8, point 3), sans rien deviner :
///
/// 1. les lignes de TVA à apparier : **sans code**, sur un compte de TVA ;
///    aucune → [`Appariement`] vide ;
/// 2. la raison d'écriture : `NOT_ASSESSED` (non assujettie à la date), sinon
///    `RECEIVED_MODE` ou `NET_RATE_VAT_LINE` de [`raison_d_ecriture`] (les deux
///    autres raisons du recodage ne retiennent ici rien) ;
/// 3. une ligne sur un compte différé → `DEFERRED_VAT_ACCOUNT` ;
/// 4. les ensembles de bases : les **groupes existants** sans ligne de TVA
///    (écriture codée en partie), sinon les lignes **proposées**, un ensemble
///    par code — code à catégorie de taux seulement ;
/// 5. la concordance : genre compatible, même signe, taux connu, écart sous la
///    tolérance de l'avertissement de 81-4b (part déductible comprise) ;
/// 6. **la bijection** : une ligne de TVA s'apparie à l'ensemble qui est le
///    seul à concorder avec elle, et dont elle est la seule ligne de TVA
///    concordante ; sinon la raison ([`RaisonARattacher`]) ;
/// 7. les groupes des ensembles proposés par [`grouper_paires`].
///
/// ⛔ Aucun code autre que celui posé ou proposé n'est essayé ; deux lectures
/// concordantes ne se départagent jamais (`AMBIGUOUS`). Un numéro de groupe
/// introuvable (inatteignable : 500 lignes au plus pour 999 numéros) →
/// [`DepassementGroupes`].
pub fn apparier(entree: &EntreeAppariement<'_>) -> Result<Appariement, DepassementGroupes> {
    let mut lignes_tva: Vec<&LigneEcriture> = entree
        .lignes
        .iter()
        .filter(|l| l.vat.is_none() && l.sur_compte_de_tva())
        .collect();
    lignes_tva.sort_by_key(|l| l.rang);
    if lignes_tva.is_empty() {
        return Ok(Appariement::default());
    }
    let raison = match entree.statut {
        StatutTva::NonAssujetti { .. } => Some(RaisonARattacher::NotAssessed),
        StatutTva::Assujetti { .. } => {
            let faits = FaitsEcriture {
                porte_une_ligne_codee: entree.lignes.iter().any(|l| l.vat.is_some()),
                porte_une_ligne_de_compte_de_tva: true,
                porte_une_ligne_de_tva_sans_code: true,
            };
            match raison_d_ecriture(entree.statut, &faits) {
                Some(RaisonSansProposition::ReceivedMode) => Some(RaisonARattacher::ReceivedMode),
                Some(RaisonSansProposition::NetRateVatLine) => {
                    Some(RaisonARattacher::NetRateVatLine)
                }
                _ => None,
            }
        }
    };
    if let Some(r) = raison {
        return Ok(Appariement {
            raison_ecriture: Some(r),
            paires: Vec::new(),
            a_rattacher: lignes_tva.iter().map(|l| (l.line_id, r)).collect(),
        });
    }
    let mut a_rattacher = Vec::new();
    let mut candidates: Vec<&LigneEcriture> = Vec::new();
    for l in lignes_tva {
        if matches!(
            l.role_compte,
            Some(AccountRole::VatPayableDeferred | AccountRole::VatRecoverableDeferred)
        ) {
            a_rattacher.push((l.line_id, RaisonARattacher::DeferredVatAccount));
        } else {
            candidates.push(l);
        }
    }
    let ensembles = ensembles(entree);
    // concordances[i] : les ensembles qui concordent avec la ligne i.
    let concordances: Vec<Vec<usize>> = candidates
        .iter()
        .map(|t| {
            (0..ensembles.len())
                .filter(|k| concorde(t, &ensembles[*k], entree.taux))
                .collect()
        })
        .collect();
    let lignes_de = |k: usize| concordances.iter().filter(|c| c.contains(&k)).count();
    let mut paires = Vec::new();
    for (i, t) in candidates.iter().enumerate() {
        match concordances[i].as_slice() {
            [k] if lignes_de(*k) == 1 => {
                let e = &ensembles[*k];
                paires.push(Paire {
                    tax_line_id: t.line_id,
                    code_id: e.code_id,
                    groupe: e.groupe.unwrap_or(0),
                    bases: e.lignes.iter().map(|l| l.line_id).collect(),
                    bases_a_coder: e
                        .lignes
                        .iter()
                        .filter(|l| l.vat.is_none())
                        .map(|l| l.line_id)
                        .collect(),
                });
            }
            c => {
                let ambigue = !c.is_empty();
                a_rattacher.push((t.line_id, raison_de(t, &ensembles, ambigue, entree.taux)));
            }
        }
    }
    grouper_paires(entree.lignes, &mut paires)?;
    let rang = |id: i64| {
        entree
            .lignes
            .iter()
            .find(|l| l.line_id == id)
            .map_or(usize::MAX, |l| l.rang)
    };
    a_rattacher.sort_by_key(|(id, _)| rang(*id));
    Ok(Appariement {
        raison_ecriture: None,
        paires,
        a_rattacher,
    })
}

/// Attribue le groupe des paires **proposées** (`bases_a_coder` non vide) par
/// [`attribuer_groupes`], sur les lignes déjà codées de l'écriture et les seules
/// paires données — ce qui sert l'aperçu (toutes les paires) et l'application
/// (les seules paires confirmées : leurs groupes peuvent différer de l'aperçu).
/// Le groupe d'une paire sur un groupe existant ne change pas.
pub fn grouper_paires(
    lignes: &[LigneEcriture],
    paires: &mut [Paire],
) -> Result<(), DepassementGroupes> {
    let existantes: Vec<LigneCodee> = lignes
        .iter()
        .filter_map(|l| l.vat.as_ref())
        .map(|v| LigneCodee {
            code_id: v.code_id,
            role: v.role,
            group: v.group,
        })
        .collect();
    let nouvelles: Vec<(i64, i64)> = paires
        .iter()
        .filter(|p| !p.bases_a_coder.is_empty())
        .flat_map(|p| p.bases_a_coder.iter().map(|b| (*b, p.code_id)))
        .collect();
    let groupes: HashMap<i64, i16> = attribuer_groupes(&existantes, &nouvelles)?
        .into_iter()
        .collect();
    for p in paires.iter_mut() {
        if let Some(premiere) = p.bases_a_coder.first() {
            p.groupe = groupes.get(premiere).copied().ok_or(DepassementGroupes)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "vat_recoding_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "vat_recoding_appariement_tests.rs"]
mod appariement_tests;
