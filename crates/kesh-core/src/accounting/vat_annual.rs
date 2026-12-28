//! La concordance annuelle de la TVA — Story 84-5 (Epic 84, TVA-4 de la
//! conception, § 4 « Erreur trouvée à la clôture » ; art. 72 LTVA).
//!
//! Calcul **pur** (aucune I/O, aucune horloge : la date du jour est un
//! argument). La concordance compare, chiffre par chiffre, la **dernière version
//! déposée** de chaque période requise de l'année (`filed` ou `reopened`, jamais
//! `superseded` ni `draft`) au **grand livre de l'année entière**, calculé par la
//! même fonction que le formulaire d'une période (`calculer_formulaire`, période
//! `numero = 0`) :
//!
//! ```text
//! D   = F_Y − Σ S_p        (le delta de l'année, déposé en type 3)
//! D_p = F_p − S_p          (affiché ; Σ D_p = D, contrôlé)
//! L   = lignes du grand livre − lignes des S_p, agrégées par
//!       (écriture, compte, code, rôle, chiffre, taux), signées
//! ```
//!
//! Les chiffres 500 et 510 d'un delta ne sont **jamais** la différence des 500 et
//! 510 des formulaires (ils ne sont pas additifs) : ils se posent par
//! [`chiffres_de_solde`] sur le solde du delta. Le delta des autres chiffres est
//! celui de [`delta_entre_instantanes`] (84-3a, seule fonction de delta de
//! l'epic). Aucun nom de code du jeu suisse : les chiffres se nomment par les
//! constantes de `vat_form`.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{Datelike, Days, NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::accounting::vat_form::{
    CHIFFRE_AVOIR, CHIFFRE_IMPOT_DU, CodeAvertissementFormulaire, EntreeFormulaire,
    PeriodeCalendaire, arrondir_solde, bornes_assujetties, chiffres_de_la_methode, periode,
    periodes_de_l_annee,
};
use crate::accounting::vat_returns::{
    AvertissementInstantane, ChiffreInstantane, DeltaDecompte, InstantaneDecompte,
    LigneInstantanee, ParActiviteInstantane, ParTauxInstantane, PeriodeInstantanee,
    TotauxInstantanes, VatReturnKind, VatReturnStatus, delta_entre_instantanes,
    ordonner_par_activite,
};
use crate::accounting::vat_settings::{Inscription, ReglageAnnee, VatPeriodicity};

/// Le numéro de période d'une concordance annuelle (`kind = annual`).
pub const NUMERO_DE_LA_CONCORDANCE: u32 = 0;

/// Jours après la fin de l'exercice : la période qui contient ce jour est la
/// dernière où une correction de l'exercice se dépose (art. 72 al. 1 LTVA).
pub const JOURS_DE_CORRECTION: u64 = 180;

/// Jours après la fin de l'exercice : l'AFC tient l'année pour finalisée.
pub const JOURS_DE_FINALISATION: u64 = 240;

/// Jours après la fin d'une période infra-annuelle : échéance de remise (art. 71
/// LTVA).
pub const JOURS_DE_REMISE: u64 = 60;

// ---------------------------------------------------------------------------
// Types propres au module (AC-1)
// ---------------------------------------------------------------------------

/// Un exercice comptable, réduit à ce que les délais lisent. `closed` sert la
/// notice `FISCAL_YEAR_OPEN` (écart à la fiche, qui ne nomme pas ce champ).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciceResume {
    pub id: i64,
    pub name: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub closed: bool,
}

/// Une version d'un décompte de l'année, réduite à ce que la préparation lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionResume {
    pub id: i64,
    pub period: u32,
    pub kind: VatReturnKind,
    pub revision: i32,
    pub status: VatReturnStatus,
}

/// Une période requise et sa version de base (dernière version déposée),
/// avec l'instantané de cette version, ses lignes et l'instantané du grand
/// livre de la période (F_p converti).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseDePeriode {
    pub periode: PeriodeCalendaire,
    pub version: VersionResume,
    pub instantane: InstantaneDecompte,
    pub lignes: Vec<LigneInstantanee>,
    pub grand_livre: InstantaneDecompte,
}

// ---------------------------------------------------------------------------
// AC-2 — la période annuelle et les périodes requises
// ---------------------------------------------------------------------------

/// La période de la concordance : `numero = 0`, du 1er janvier au 31 décembre.
pub fn periode_de_l_annee(year: i32) -> PeriodeCalendaire {
    PeriodeCalendaire {
        numero: NUMERO_DE_LA_CONCORDANCE,
        du: NaiveDate::from_ymd_opt(year, 1, 1).expect("1er janvier"),
        au: NaiveDate::from_ymd_opt(year, 12, 31).expect("31 décembre"),
    }
}

/// Les périodes requises de l'année : celles de la périodicité du réglage
/// qu'une inscription couvre au moins un jour.
pub fn periodes_requises(
    reglage: &ReglageAnnee,
    inscriptions: &[Inscription],
) -> Vec<PeriodeCalendaire> {
    periodes_de_l_annee(reglage.year, reglage.periodicity)
        .into_iter()
        .filter(|p| bornes_assujetties(p, inscriptions).is_some())
        .collect()
}

// ---------------------------------------------------------------------------
// AC-3 — l'entrée d'une période tirée de celle de l'année
// ---------------------------------------------------------------------------

/// L'entrée du formulaire de la période `p`, tirée de celle de l'année : même
/// réglage, mêmes inscriptions, codes, taux et historique ; lignes filtrées sur
/// `p.du <= entry_date <= p.au`, dans l'ordre. Une seule lecture du grand livre
/// donne ainsi F_Y et chaque F_p.
pub fn entree_de_la_periode(e: &EntreeFormulaire, p: &PeriodeCalendaire) -> EntreeFormulaire {
    EntreeFormulaire {
        periode: *p,
        lignes: e
            .lignes
            .iter()
            .filter(|l| p.du <= l.entry_date && l.entry_date <= p.au)
            .cloned()
            .collect(),
        ..e.clone()
    }
}

// ---------------------------------------------------------------------------
// AC-4 — l'état de préparation
// ---------------------------------------------------------------------------

/// Un brouillon en attente dans une période requise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrouillonEnAttente {
    pub period: u32,
    pub return_id: i64,
}

/// Ce qui empêche de préparer la concordance — **liste fermée**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Blocage {
    /// Des périodes requises n'ont aucune version déposée.
    PeriodNotFiled { periods: Vec<u32> },
    /// Des périodes requises portent un brouillon (initial ou rectificatif).
    PeriodDraftPending { periods: Vec<BrouillonEnAttente> },
    /// Un brouillon de concordance existe.
    AnnualDraftExists { return_id: i64 },
    /// La concordance de l'année est déposée.
    AnnualFiled { return_id: i64 },
    /// Le dernier jour assujetti de l'année n'est pas passé (posé par le
    /// service, qui connaît la date du jour).
    YearNotEnded { till: NaiveDate },
}

impl Blocage {
    /// Les codes, dans l'ordre de déclaration.
    pub const CODES: [&'static str; 5] = [
        "period_not_filed",
        "period_draft_pending",
        "annual_draft_exists",
        "annual_filed",
        "year_not_ended",
    ];

    /// Le code JSON du blocage.
    pub fn code(&self) -> &'static str {
        match self {
            Self::PeriodNotFiled { .. } => Self::CODES[0],
            Self::PeriodDraftPending { .. } => Self::CODES[1],
            Self::AnnualDraftExists { .. } => Self::CODES[2],
            Self::AnnualFiled { .. } => Self::CODES[3],
            Self::YearNotEnded { .. } => Self::CODES[4],
        }
    }

    /// Les paramètres JSON du blocage (camelCase).
    pub fn params(&self) -> serde_json::Value {
        match self {
            Self::PeriodNotFiled { periods } => serde_json::json!({ "periods": periods }),
            Self::PeriodDraftPending { periods } => serde_json::json!({ "periods": periods }),
            Self::AnnualDraftExists { return_id } | Self::AnnualFiled { return_id } => {
                serde_json::json!({ "returnId": return_id })
            }
            Self::YearNotEnded { till } => serde_json::json!({ "till": till }),
        }
    }
}

impl Serialize for Blocage {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        serde_json::json!({ "code": self.code(), "params": self.params() }).serialize(s)
    }
}

/// L'état de préparation de la concordance ([`preparation`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preparation {
    /// Pour chaque période requise, dans l'ordre, sa version de base ou rien.
    pub bases: Vec<(PeriodeCalendaire, Option<VersionResume>)>,
    /// Les blocages, dans l'ordre de [`Blocage::CODES`] (sans `year_not_ended`).
    pub blocking: Vec<Blocage>,
    /// Les périodes dont la base est `reopened`.
    pub reopened: Vec<u32>,
    /// Les périodes **non requises** qui portent une version (notice
    /// `PERIOD_OUTSIDE_REGISTRATION`).
    pub hors_inscription: Vec<u32>,
    /// La concordance de l'année (brouillon ou déposée), s'il y en a une.
    pub annual: Option<VersionResume>,
}

impl Preparation {
    /// Les brouillons en attente des périodes requises.
    pub fn brouillons(&self) -> Vec<BrouillonEnAttente> {
        self.blocking
            .iter()
            .find_map(|b| match b {
                Blocage::PeriodDraftPending { periods } => Some(periods.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Les périodes requises sans version déposée.
    pub fn non_deposees(&self) -> Vec<u32> {
        self.bases
            .iter()
            .filter(|(_, b)| b.is_none())
            .map(|(p, _)| p.numero)
            .collect()
    }
}

/// L'état de préparation : la base de chaque période requise (`filed` ou
/// `reopened`, la plus haute révision ; jamais `superseded` ni `draft`), les
/// blocages, les périodes rouvertes et les périodes non requises qui portent
/// une version. `versions` sont les versions des périodes `>= 1` (une version
/// `annual` y est ignorée) ; `annual`, la concordance de l'année.
pub fn preparation(
    requises: &[PeriodeCalendaire],
    versions: &[VersionResume],
    annual: Option<VersionResume>,
) -> Preparation {
    let periodiques: Vec<&VersionResume> = versions
        .iter()
        .filter(|v| v.kind != VatReturnKind::Annual && v.period != NUMERO_DE_LA_CONCORDANCE)
        .collect();
    let mut bases = Vec::with_capacity(requises.len());
    let mut brouillons = Vec::new();
    let mut reopened = Vec::new();
    for p in requises {
        let de_la_periode = periodiques.iter().filter(|v| v.period == p.numero);
        let base = de_la_periode
            .clone()
            .filter(|v| matches!(v.status, VatReturnStatus::Filed | VatReturnStatus::Reopened))
            .max_by_key(|v| (v.revision, v.id))
            .map(|v| **v);
        if let Some(b) = base.filter(|b| b.status == VatReturnStatus::Reopened) {
            reopened.push(b.period);
        }
        if let Some(b) = de_la_periode
            .filter(|v| v.status == VatReturnStatus::Draft)
            .max_by_key(|v| v.id)
        {
            brouillons.push(BrouillonEnAttente {
                period: p.numero,
                return_id: b.id,
            });
        }
        bases.push((*p, base));
    }
    let requis: BTreeSet<u32> = requises.iter().map(|p| p.numero).collect();
    let hors_inscription: Vec<u32> = periodiques
        .iter()
        // Revue de code P1 (L3) : seules les versions DÉPOSÉES (la notice dit « périodes
        // déposées hors de l'inscription »), jamais un brouillon.
        .filter(|v| {
            matches!(v.status, VatReturnStatus::Filed | VatReturnStatus::Reopened)
                && !requis.contains(&v.period)
        })
        .map(|v| v.period)
        .collect::<BTreeSet<u32>>()
        .into_iter()
        .collect();
    let mut blocking = Vec::new();
    let non_deposees: Vec<u32> = bases
        .iter()
        .filter(|(_, b)| b.is_none())
        .map(|(p, _)| p.numero)
        .collect();
    if !non_deposees.is_empty() {
        blocking.push(Blocage::PeriodNotFiled {
            periods: non_deposees,
        });
    }
    if !brouillons.is_empty() {
        blocking.push(Blocage::PeriodDraftPending {
            periods: brouillons,
        });
    }
    match annual {
        Some(a) if a.status == VatReturnStatus::Draft => {
            blocking.push(Blocage::AnnualDraftExists { return_id: a.id });
        }
        Some(a) if a.status == VatReturnStatus::Filed => {
            blocking.push(Blocage::AnnualFiled { return_id: a.id });
        }
        _ => {}
    }
    Preparation {
        bases,
        blocking,
        reopened,
        hors_inscription,
        annual,
    }
}

// ---------------------------------------------------------------------------
// AC-5 — le delta de l'année et ses lignes
// ---------------------------------------------------------------------------

/// Les chiffres 500 et 510 d'un **delta** : `(max(payable, 0), max(−payable,
/// 0))`. Seule écriture de la règle pour un delta (AC-5.5) : jamais la
/// différence des 500 et 510 des formulaires, qui ne sont pas additifs.
pub fn chiffres_de_solde(payable: Decimal) -> (Decimal, Decimal) {
    (payable.max(Decimal::ZERO), (-payable).max(Decimal::ZERO))
}

/// Clé d'une ligne par taux : `(chiffre, catégorie, taux normalisé)`.
type CleParTaux = (u16, String, Decimal);

fn sommer_par_taux(parties: &[&InstantaneDecompte], acquisitions: bool) -> Vec<ParTauxInstantane> {
    let mut union: BTreeMap<CleParTaux, (Decimal, Decimal)> = BTreeMap::new();
    for i in parties {
        let v = if acquisitions {
            &i.acquisitions
        } else {
            &i.supplies_per_rate
        };
        for p in v {
            let e = union
                .entry((p.chiffre, p.category.clone(), p.rate.normalize()))
                .or_default();
            e.0 += p.base;
            e.1 += p.tax;
        }
    }
    ordonner_par_taux(
        union
            .into_iter()
            .map(
                |((chiffre, category, rate), (base, tax))| ParTauxInstantane {
                    chiffre,
                    category,
                    rate,
                    base,
                    tax,
                },
            )
            .collect(),
    )
}

/// L'ordre du formulaire : chiffre croissant, taux décroissant, catégorie.
fn ordonner_par_taux(mut v: Vec<ParTauxInstantane>) -> Vec<ParTauxInstantane> {
    v.sort_by(|a, b| {
        (a.chiffre, std::cmp::Reverse(a.rate), &a.category).cmp(&(
            b.chiffre,
            std::cmp::Reverse(b.rate),
            &b.category,
        ))
    });
    v
}

/// Remplace les chiffres 500 et 510 de `figures` par [`chiffres_de_solde`].
fn poser_le_solde(figures: &mut [ChiffreInstantane], payable: Decimal) {
    let (du, avoir) = chiffres_de_solde(payable);
    for c in figures.iter_mut() {
        if c.chiffre == CHIFFRE_IMPOT_DU {
            c.amount = du;
        } else if c.chiffre == CHIFFRE_AVOIR {
            c.amount = avoir;
        }
    }
}

/// Story 86-5a2 (AC-1, C-5a2-4) — les lignes par activité de plusieurs
/// instantanés, sommées par clé `(activity_id, taux normalisé)` (patron de
/// [`sommer_par_taux`]) : une activité sans taux se somme à part (`rate` et
/// `tax` `None`, base seule) ; numéro, libellé et `own_rate` de la **première**
/// partie qui porte la clé ; ordre de [`ordonner_par_activite`]. L'impôt est la
/// somme des impôts figés : une ligne à taux porte toujours le sien (invariant de
/// [`ParActiviteInstantane`]), si bien que seule une ligne sans taux, dont la
/// clé n'a pas d'impôt, n'en ajoute aucun.
fn sommer_par_activite(parties: &[&InstantaneDecompte]) -> Vec<ParActiviteInstantane> {
    let mut union: BTreeMap<(i64, Option<Decimal>), ParActiviteInstantane> = BTreeMap::new();
    for i in parties {
        for a in &i.supplies_per_activity {
            let rate = a.rate.map(|r| r.normalize());
            let e = union
                .entry((a.activity_id, rate))
                .or_insert_with(|| ParActiviteInstantane {
                    rate,
                    base: Decimal::ZERO,
                    tax: rate.map(|_| Decimal::ZERO),
                    ..a.clone()
                });
            e.base += a.base;
            if let (Some(t), Some(x)) = (e.tax.as_mut(), a.tax) {
                *t += x;
            }
        }
    }
    let mut v: Vec<ParActiviteInstantane> = union.into_values().collect();
    ordonner_par_activite(&mut v, |a| (&a.activity_number, a.rate, a.activity_id));
    v
}

/// La somme de plusieurs instantanés : chiffres par chiffre (ceux de la méthode
/// de `modele`, [`chiffres_de_la_methode`], puis les autres croissants), lignes
/// par taux par clé `(chiffre, catégorie, taux)`, lignes par activité par clé
/// `(activité, taux)` (Story 86-5a2), totaux `taxDue`, `inputTax`, `payable`,
/// `acquisitionBase`, `acquisitionTax` ; montants exacts. Les chiffres 500 et 510
/// de la somme sont posés par [`chiffres_de_solde`] du solde sommé ;
/// `payableRounded` vaut le solde sommé (jamais la somme des arrondis).
///
/// *Écart à la fiche* : la période, la méthode, le mode, l'en-tête et les listes
/// descriptives viennent de `modele` (la somme de zéro instantané est un
/// instantané nul, celui d'une année dont aucune période n'est déposée) ;
/// avertissements, corrections et parts non déductibles de la somme sont vides.
pub fn somme_des_instantanes(
    modele: &InstantaneDecompte,
    parties: &[&InstantaneDecompte],
) -> InstantaneDecompte {
    let mut montants: BTreeMap<u16, Decimal> = BTreeMap::new();
    for i in parties {
        for c in &i.figures {
            *montants.entry(c.chiffre).or_default() += c.amount;
        }
    }
    let mut figures: Vec<ChiffreInstantane> = chiffres_de_la_methode(modele.method)
        .iter()
        .map(|&chiffre| ChiffreInstantane {
            chiffre,
            amount: montants.remove(&chiffre).unwrap_or_default(),
        })
        .collect();
    figures.extend(
        montants
            .into_iter()
            .map(|(chiffre, amount)| ChiffreInstantane { chiffre, amount }),
    );
    let somme = |f: fn(&TotauxInstantanes) -> Decimal| -> Decimal {
        parties.iter().map(|i| f(&i.totals)).sum()
    };
    let tax_due = somme(|t| t.tax_due);
    let input_tax = somme(|t| t.input_tax);
    let payable = tax_due - input_tax;
    poser_le_solde(&mut figures, payable);
    InstantaneDecompte {
        figures,
        supplies_per_rate: sommer_par_taux(parties, false),
        // Posées explicitement : le `..modele.clone()` y laisserait celles de
        // `modele` (l'instantané recalculé de l'année), masquant tout écart.
        supplies_per_activity: sommer_par_activite(parties),
        acquisitions: sommer_par_taux(parties, true),
        totals: TotauxInstantanes {
            tax_due,
            input_tax,
            payable,
            payable_rounded: payable,
            acquisition_base: somme(|t| t.acquisition_base),
            acquisition_tax: somme(|t| t.acquisition_tax),
        },
        warnings: Vec::new(),
        corrections: Vec::new(),
        non_deductible: Vec::new(),
        annual: None,
        ..modele.clone()
    }
}

/// Un chiffre d'une période comptée : déposé, grand livre, différence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChiffreCompare {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub filed: Decimal,
    pub ledger: Decimal,
    pub delta: Decimal,
}

/// Les totaux du delta d'une période comptée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TotauxDeclares {
    pub tax_due: Decimal,
    pub input_tax: Decimal,
    pub payable: Decimal,
}

/// Une période comptée par la concordance (`annual.basis`) : sa version de
/// base et son delta D_p, chiffres non nuls seulement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseDeclaree {
    pub period: u32,
    pub period_from: NaiveDate,
    pub period_till: NaiveDate,
    pub return_id: i64,
    pub revision: i32,
    /// Le statut **compté** (`filed` ou `reopened`), à la création du brouillon.
    pub status: String,
    pub figures: Vec<ChiffreCompare>,
    pub totals: TotauxDeclares,
}

/// Ce que la concordance a compté, figé dans son instantané à la création du
/// brouillon (`InstantaneDecompte.annual`) : jamais réécrit au dépôt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseDeLaConcordance {
    pub basis: Vec<BaseDeclaree>,
    pub reopened_periods: Vec<u32>,
}

/// Un montant déclaré par la concordance pour une période (`declaredDelta`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MontantDeclare {
    #[serde(rename = "box")]
    pub chiffre: u16,
    pub amount: Decimal,
}

/// Les chiffres comparés de deux instantanés (`filed` = `depose`, `ledger` =
/// `grand_livre`) : les chiffres de la méthode, dans l'ordre et la liste de
/// [`delta_entre_instantanes`] ; 500 et
/// 510 par [`chiffres_de_solde`] de chaque côté et du delta du solde (le delta
/// n'y est pas `ledger − filed`).
pub fn chiffres_compares(
    depose: &InstantaneDecompte,
    grand_livre: &InstantaneDecompte,
) -> Vec<ChiffreCompare> {
    let d = delta_entre_instantanes(depose, grand_livre);
    let (pf, pl) = (depose.totals.payable, grand_livre.totals.payable);
    let solde = |b: u16, p: Decimal| {
        let (du, avoir) = chiffres_de_solde(p);
        if b == CHIFFRE_IMPOT_DU { du } else { avoir }
    };
    d.figures
        .iter()
        .map(|c| {
            if c.chiffre == CHIFFRE_IMPOT_DU || c.chiffre == CHIFFRE_AVOIR {
                ChiffreCompare {
                    chiffre: c.chiffre,
                    filed: solde(c.chiffre, pf),
                    ledger: solde(c.chiffre, pl),
                    delta: solde(c.chiffre, pl - pf),
                }
            } else {
                ChiffreCompare {
                    chiffre: c.chiffre,
                    filed: c.previous,
                    ledger: c.current,
                    delta: c.delta,
                }
            }
        })
        .collect()
}

/// La période comptée d'une base (entrée de `annual.basis`).
fn base_declaree(b: &BaseDePeriode) -> BaseDeclaree {
    let d = delta_entre_instantanes(&b.instantane, &b.grand_livre);
    BaseDeclaree {
        period: b.periode.numero,
        period_from: b.periode.du,
        period_till: b.periode.au,
        return_id: b.version.id,
        revision: b.version.revision,
        status: b.version.status.as_str().to_string(),
        figures: chiffres_compares(&b.instantane, &b.grand_livre)
            .into_iter()
            .filter(|c| !c.delta.is_zero())
            .collect(),
        totals: TotauxDeclares {
            tax_due: d.totals.tax_due.delta,
            input_tax: d.totals.input_tax.delta,
            payable: d.totals.payable.delta,
        },
    }
}

/// Les lignes par taux non nulles d'un delta, en instantané.
fn par_taux_du_delta(v: &[crate::accounting::vat_returns::DeltaParTaux]) -> Vec<ParTauxInstantane> {
    ordonner_par_taux(
        v.iter()
            .filter(|p| !p.delta_base.is_zero() || !p.delta_tax.is_zero())
            .map(|p| ParTauxInstantane {
                chiffre: p.chiffre,
                category: p.category.clone(),
                rate: p.rate,
                base: p.delta_base,
                tax: p.delta_tax,
            })
            .collect(),
    )
}

/// Story 86-5a2 (AC-1) — les lignes par activité non nulles d'un delta, en
/// instantané (patron de [`par_taux_du_delta`]) : `own_rate = None` (le delta
/// ne le porte pas, le XML ne le lit pas), l'impôt du delta.
fn par_activite_du_delta(
    v: &[crate::accounting::vat_returns::DeltaParActivite],
) -> Vec<ParActiviteInstantane> {
    v.iter()
        .filter(|a| !a.est_nulle())
        .map(|a| ParActiviteInstantane {
            chiffre: a.chiffre,
            activity_id: a.activity_id,
            activity_number: a.activity_number.clone(),
            label: a.label.clone(),
            rate: a.rate,
            own_rate: None,
            base: a.delta_base,
            tax: a.delta_tax,
        })
        .collect()
}

/// L'instantané de la concordance : le delta D = `f_annee − Σ bases`.
///
/// Période `{ year, number: 0, periodicity, 1.1–31.12, bornes assujetties de
/// l'année, provisional: false }` ; chiffres par [`delta_entre_instantanes`]
/// (`Σ bases` en `precedent`, `f_annee` en `courant`), sauf 500 et 510, posés
/// par [`chiffres_de_solde`] ; lignes par taux nulles retirées ; `payable =
/// taxDue − inputTax` ; `payableRounded` = `payable` arrondi aux 5 ct si
/// `round_5ct` (jamais la différence des arrondis) ; `warnings` de `f_annee` ;
/// `corrections` et `nonDeductible` de `f_annee` filtrés sur les écritures (et
/// les codes) des lignes du delta `lignes` ; `annual` = ce que la concordance
/// compte. L'en-tête est celui de `f_annee`, à remplacer par l'appelant
/// (`entete_fige_de_la_societe`, 84-3a).
///
/// *Écart à la fiche* : `lignes` (les lignes du delta) est un argument, pour
/// filtrer `corrections` et `nonDeductible`.
pub fn instantane_de_la_concordance(
    f_annee: &InstantaneDecompte,
    bases: &[BaseDePeriode],
    lignes: &[LigneInstantanee],
    round_5ct: bool,
) -> InstantaneDecompte {
    let parties: Vec<&InstantaneDecompte> = bases.iter().map(|b| &b.instantane).collect();
    let somme = somme_des_instantanes(f_annee, &parties);
    let d = delta_entre_instantanes(&somme, f_annee);
    let tax_due = d.totals.tax_due.delta;
    let input_tax = d.totals.input_tax.delta;
    let payable = tax_due - input_tax;
    let mut figures: Vec<ChiffreInstantane> = d
        .figures
        .iter()
        .map(|c| ChiffreInstantane {
            chiffre: c.chiffre,
            amount: c.delta,
        })
        .collect();
    poser_le_solde(&mut figures, payable);
    let ecritures: BTreeSet<i64> = lignes.iter().map(|l| l.journal_entry_id).collect();
    let codes: BTreeSet<i64> = lignes.iter().map(|l| l.vat_code_id).collect();
    let year = f_annee.period.year;
    let annee = periode_de_l_annee(year);
    // Revue de code P1 (L6) : un solde hors de portée de l'arrondi n'est pas avalé en
    // silence — comme le formulaire (C-1a-7), le solde exact et un avertissement bloquant
    // (le XML d'essai de la création refuse alors).
    let mut warnings = f_annee.warnings.clone();
    let payable_rounded = match arrondir_solde(payable, round_5ct) {
        Ok(r) => r,
        Err(_) => {
            warnings.push(AvertissementInstantane {
                code: CodeAvertissementFormulaire::BoxUnresolved,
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
                blocking: true,
            });
            payable
        }
    };
    InstantaneDecompte {
        period: PeriodeInstantanee {
            year,
            number: NUMERO_DE_LA_CONCORDANCE,
            periodicity: f_annee.period.periodicity,
            calendar_from: annee.du,
            calendar_till: annee.au,
            from: f_annee.period.from,
            till: f_annee.period.till,
            provisional: false,
        },
        round_payable_to_5ct: round_5ct,
        figures,
        supplies_per_rate: par_taux_du_delta(&d.supplies_per_rate),
        supplies_per_activity: par_activite_du_delta(&d.supplies_per_activity),
        acquisitions: par_taux_du_delta(&d.acquisitions),
        totals: TotauxInstantanes {
            tax_due,
            input_tax,
            payable,
            payable_rounded,
            acquisition_base: d.totals.acquisition_base.delta,
            acquisition_tax: d.totals.acquisition_tax.delta,
        },
        warnings,
        corrections: f_annee
            .corrections
            .iter()
            .filter(|c| ecritures.contains(&c.entry_id))
            .cloned()
            .collect(),
        non_deductible: f_annee
            .non_deductible
            .iter()
            .filter(|n| codes.contains(&n.vat_code_id))
            .cloned()
            .collect(),
        annual: Some(BaseDeLaConcordance {
            basis: bases.iter().map(base_declaree).collect(),
            reopened_periods: bases
                .iter()
                .filter(|b| b.version.status == VatReturnStatus::Reopened)
                .map(|b| b.periode.numero)
                .collect(),
        }),
        ..f_annee.clone()
    }
}

/// Clé d'agrégation d'une ligne du delta : `(écriture, compte, code, rôle,
/// chiffre, taux normalisé)` — **jamais** l'identifiant de ligne, informatif.
type CleDuDelta = (i64, i64, i64, &'static str, Option<u16>, Option<Decimal>);

fn cle_du_delta(l: &LigneInstantanee) -> CleDuDelta {
    (
        l.journal_entry_id,
        l.account_id,
        l.vat_code_id,
        l.vat_role.as_str(),
        l.form_box,
        l.rate.map(|r| r.normalize()),
    )
}

/// Les lignes du delta : chaque côté sommé par clé ([`CleDuDelta`]), puis, pour
/// chaque clé de l'union, `line_amount`, `amount`, `base_amount` = grand livre −
/// déposée ; une clé dont `amount` et `base_amount` ont une différence nulle est
/// omise ; les colonnes descriptives viennent de la première ligne du grand
/// livre pour la clé, sinon de la déposée ; ordre de 84-1 (date, numéro, ligne,
/// chiffre, taux décroissant).
pub fn lignes_du_delta(
    grand_livre: &[LigneInstantanee],
    deposees: &[LigneInstantanee],
) -> Vec<LigneInstantanee> {
    // (modèle, signe du modèle, sommes [line_amount, amount, base_amount]).
    let mut union: BTreeMap<CleDuDelta, (LigneInstantanee, bool, [Decimal; 3])> = BTreeMap::new();
    for (cote, lignes, signe) in [
        (true, grand_livre, Decimal::ONE),
        (false, deposees, -Decimal::ONE),
    ] {
        for l in lignes {
            let e = union
                .entry(cle_du_delta(l))
                .or_insert_with(|| (l.clone(), cote, [Decimal::ZERO; 3]));
            if cote && !e.1 {
                e.0 = l.clone();
                e.1 = true;
            }
            e.2[0] += signe * l.line_amount;
            e.2[1] += signe * l.amount;
            e.2[2] += signe * l.base_amount;
        }
    }
    let mut sortie: Vec<LigneInstantanee> = union
        .into_values()
        .filter(|(_, _, s)| !s[1].is_zero() || !s[2].is_zero())
        .map(
            |(modele, _, [line_amount, amount, base_amount])| LigneInstantanee {
                line_amount,
                amount,
                base_amount,
                ..modele
            },
        )
        .collect();
    sortie.sort_by(|a, b| {
        (
            a.entry_date,
            a.entry_number,
            a.journal_entry_line_id,
            a.form_box,
            std::cmp::Reverse(a.rate),
        )
            .cmp(&(
                b.entry_date,
                b.entry_number,
                b.journal_entry_line_id,
                b.form_box,
                std::cmp::Reverse(b.rate),
            ))
    });
    sortie
}

/// Les chiffres non nuls du delta D_p que la concordance a déclarés pour la
/// période `period` (`declaredDelta`), vide si elle n'y figure pas. **Seule**
/// source du `declaredDelta` de l'epic (AC-5.6).
pub fn delta_declare_de_la_periode(
    annual: &BaseDeLaConcordance,
    period: u32,
) -> Vec<MontantDeclare> {
    annual
        .basis
        .iter()
        .find(|b| b.period == period)
        .map(|b| {
            b.figures
                .iter()
                .filter(|c| !c.delta.is_zero())
                .map(|c| MontantDeclare {
                    chiffre: c.chiffre,
                    amount: c.delta,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `changedSinceAnnual` (C-5-21) : la version courante de la période n'est plus
/// celle que la concordance a comptée (`(returnId, revision)` différents, ou la
/// période absente de `basis`), **ou** elle est `reopened` avec `reopened_at`
/// postérieur au dépôt de la concordance. Une période regelée au dépôt (statut
/// compté `reopened`, devenue `filed`) n'est pas changée.
pub fn modifiee_depuis_la_concordance(
    basis: &BaseDeLaConcordance,
    courante: &VersionResume,
    reopened_at: Option<NaiveDateTime>,
    filed_at: NaiveDateTime,
    period: u32,
) -> bool {
    let comptee = basis.basis.iter().find(|b| b.period == period);
    let autre_version =
        comptee.is_none_or(|b| b.return_id != courante.id || b.revision != courante.revision);
    let rouverte_depuis =
        courante.status == VatReturnStatus::Reopened && reopened_at.is_some_and(|r| r > filed_at);
    autre_version || rouverte_depuis
}

// ---------------------------------------------------------------------------
// AC-6 — Σ des deltas par période = delta de l'année
// ---------------------------------------------------------------------------

/// Les chiffres où Σ D_p ≠ D (attendu : vide). Les chiffres 500 et 510, non
/// additifs, ne se comparent pas : le solde se contrôle par `Σ payable des D_p =
/// payable de D`, et un désaccord rend `500`. `sans_base` sont les F_p des
/// périodes requises sans version déposée (leur D_p = F_p, comme D les compte
/// pour zéro déposé).
pub fn ecart_de_ventilation(
    d: &InstantaneDecompte,
    bases: &[BaseDePeriode],
    sans_base: &[&InstantaneDecompte],
) -> Vec<u16> {
    let mut deltas: Vec<DeltaDecompte> = bases
        .iter()
        .map(|b| delta_entre_instantanes(&b.instantane, &b.grand_livre))
        .collect();
    let zero = somme_des_instantanes(d, &[]);
    deltas.extend(sans_base.iter().map(|f| delta_entre_instantanes(&zero, f)));
    let mut sommes: BTreeMap<u16, Decimal> = BTreeMap::new();
    for delta in &deltas {
        for c in &delta.figures {
            *sommes.entry(c.chiffre).or_default() += c.delta;
        }
    }
    let mut ecarts: Vec<u16> = Vec::new();
    for c in &d.figures {
        if c.chiffre == CHIFFRE_IMPOT_DU || c.chiffre == CHIFFRE_AVOIR {
            continue;
        }
        if sommes.get(&c.chiffre).copied().unwrap_or_default() != c.amount {
            ecarts.push(c.chiffre);
        }
    }
    let payable: Decimal = deltas.iter().map(|x| x.totals.payable.delta).sum();
    if payable != d.totals.payable {
        ecarts.push(CHIFFRE_IMPOT_DU);
    }
    ecarts
}

// ---------------------------------------------------------------------------
// AC-7 — les délais de l'art. 72 LTVA
// ---------------------------------------------------------------------------

/// L'échéance de remise du décompte d'une période : 60 jours après sa fin
/// (art. 71 LTVA) ; pour la périodicité annuelle, le dernier jour de février de
/// l'année qui suit (page AFC « Décompte annuel »).
pub fn echeance_de_remise(p: &PeriodeCalendaire, periodicite: VatPeriodicity) -> NaiveDate {
    match periodicite {
        VatPeriodicity::Yearly => NaiveDate::from_ymd_opt(p.au.year() + 1, 3, 1)
            .and_then(|m| m.pred_opt())
            .expect("dernier jour de février"),
        _ => p.au + Days::new(JOURS_DE_REMISE),
    }
}

/// La période de dépôt d'une correction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodeDeCorrection {
    pub year: i32,
    pub period: u32,
    pub from: NaiveDate,
    pub till: NaiveDate,
    /// La périodicité de l'année de cette période n'est pas réglée : celle de
    /// l'année de la concordance est supposée.
    pub periodicity_assumed: bool,
}

/// L'état d'un délai de correction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StatutDuDelai {
    Open,
    Finalized,
    DeadlinePassed,
}

/// Le délai de correction d'un exercice qui chevauche l'année (AC-7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DelaiDeCorrection {
    pub fiscal_year_id: Option<i64>,
    pub fiscal_year_name: Option<String>,
    pub fiscal_year_end: NaiveDate,
    pub assumed_fiscal_year_end: bool,
    pub correction_day: NaiveDate,
    pub deadline_period: PeriodeDeCorrection,
    pub filing_due: NaiveDate,
    pub finalized_on: NaiveDate,
    pub finalized: bool,
    pub deadline_passed: bool,
    pub status: StatutDuDelai,
}

/// Le statut d'un délai : `deadline_passed` si l'échéance est passée, sinon
/// `finalized` si l'année est finalisée, sinon `open`. Les deux bornes ne sont
/// pas ordonnées d'office (en annuel, l'échéance précède parfois la
/// finalisation).
pub fn statut_du_delai(finalized: bool, deadline_passed: bool) -> StatutDuDelai {
    if deadline_passed {
        StatutDuDelai::DeadlinePassed
    } else if finalized {
        StatutDuDelai::Finalized
    } else {
        StatutDuDelai::Open
    }
}

fn delai_de(
    fin: NaiveDate,
    exercice: Option<&ExerciceResume>,
    year: i32,
    periodicite_suivante: Option<VatPeriodicity>,
    periodicite_de_l_annee: VatPeriodicity,
    aujourd_hui: NaiveDate,
) -> DelaiDeCorrection {
    let jour = fin + Days::new(JOURS_DE_CORRECTION);
    let (periodicite, supposee) = if jour.year() == year {
        (periodicite_de_l_annee, false)
    } else if jour.year() == year + 1 {
        match periodicite_suivante {
            Some(p) => (p, false),
            None => (periodicite_de_l_annee, true),
        }
    } else {
        (periodicite_de_l_annee, true)
    };
    let p = periodes_de_l_annee(jour.year(), periodicite)
        .into_iter()
        .find(|p| p.du <= jour && jour <= p.au)
        .or_else(|| periode(jour.year(), periodicite, 1))
        .expect("une période contient chaque jour");
    let filing_due = echeance_de_remise(&p, periodicite);
    let finalized_on = fin + Days::new(JOURS_DE_FINALISATION);
    let finalized = aujourd_hui > finalized_on;
    let deadline_passed = aujourd_hui > filing_due;
    DelaiDeCorrection {
        fiscal_year_id: exercice.map(|e| e.id),
        fiscal_year_name: exercice.map(|e| e.name.clone()),
        fiscal_year_end: fin,
        assumed_fiscal_year_end: exercice.is_none(),
        correction_day: jour,
        deadline_period: PeriodeDeCorrection {
            year: jour.year(),
            period: p.numero,
            from: p.du,
            till: p.au,
            periodicity_assumed: supposee,
        },
        filing_due,
        finalized_on,
        finalized,
        deadline_passed,
        status: statut_du_delai(finalized, deadline_passed),
    }
}

/// Les délais de correction de l'année civile `year` : un par exercice qui la
/// chevauche (`start <= 31.12` et `end >= 1.1`), par fin croissante ; à défaut,
/// un seul, calculé sur la fin de l'année civile (`fiscalYearId: null`,
/// `assumedFiscalYearEnd: true`). Jour de correction = fin + 180 jours (le jour
/// suivant la fin est le jour 1) ; finalisation = fin + 240 jours. Aucun ne
/// bloque.
pub fn delais_de_correction(
    exercices: &[ExerciceResume],
    year: i32,
    periodicite_suivante: Option<VatPeriodicity>,
    periodicite_de_l_annee: VatPeriodicity,
    aujourd_hui: NaiveDate,
) -> Vec<DelaiDeCorrection> {
    let annee = periode_de_l_annee(year);
    let mut chevauchants: Vec<&ExerciceResume> = exercices
        .iter()
        .filter(|e| e.start <= annee.au && e.end >= annee.du)
        .collect();
    chevauchants.sort_by_key(|e| (e.end, e.id));
    if chevauchants.is_empty() {
        return vec![delai_de(
            annee.au,
            None,
            year,
            periodicite_suivante,
            periodicite_de_l_annee,
            aujourd_hui,
        )];
    }
    chevauchants
        .into_iter()
        .map(|e| {
            delai_de(
                e.end,
                Some(e),
                year,
                periodicite_suivante,
                periodicite_de_l_annee,
                aujourd_hui,
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------
// AC-8 — les notices
// ---------------------------------------------------------------------------

/// Les codes des notices de la concordance, dans l'ordre où elles sont rendues.
pub const NOTICE_PERIOD_REOPENED: &str = "PERIOD_REOPENED";
/// Story 84-7 (AC-8) : au dépôt de la concordance, les brouillons rectificatifs
/// des versions regelées (C-0-16), devenus sans objet.
pub const NOTICE_CORRECTION_DRAFT_ORPHANED: &str = "CORRECTION_DRAFT_ORPHANED";
pub const NOTICE_FISCAL_YEAR_OPEN: &str = "FISCAL_YEAR_OPEN";
pub const NOTICE_CORRECTION_DEADLINE_PASSED: &str = "CORRECTION_DEADLINE_PASSED";
pub const NOTICE_PERIOD_FINALIZED: &str = "PERIOD_FINALIZED";
pub const NOTICE_PERIOD_SPLIT_MISMATCH: &str = "PERIOD_SPLIT_MISMATCH";
pub const NOTICE_PERIOD_OUTSIDE_REGISTRATION: &str = "PERIOD_OUTSIDE_REGISTRATION";
pub const NOTICE_PORTAL_IMPORT_UNCONFIRMED: &str = "PORTAL_IMPORT_UNCONFIRMED";
pub const NOTICE_NO_DIFFERENCE: &str = "NO_DIFFERENCE";

/// La liste fermée des notices de la concordance, dans l'ordre de [`notices`].
pub const NOTICE_CODES: [&str; 9] = [
    NOTICE_PERIOD_REOPENED,
    NOTICE_CORRECTION_DRAFT_ORPHANED,
    NOTICE_FISCAL_YEAR_OPEN,
    NOTICE_CORRECTION_DEADLINE_PASSED,
    NOTICE_PERIOD_FINALIZED,
    NOTICE_PERIOD_SPLIT_MISMATCH,
    NOTICE_PERIOD_OUTSIDE_REGISTRATION,
    NOTICE_PORTAL_IMPORT_UNCONFIRMED,
    NOTICE_NO_DIFFERENCE,
];

/// Une notice de la concordance (code et paramètres ; le message traduit est
/// ajouté par l'API).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NoticeConcordance {
    pub code: &'static str,
    pub params: serde_json::Value,
}

/// Une période rouverte et ce que la concordance déclare pour elle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodeRouverte {
    pub period: u32,
    pub declared_delta: Vec<MontantDeclare>,
}

/// Un brouillon rectificatif devenu sans objet au dépôt de la concordance
/// (Story 84-7, AC-8) : sa période et son identifiant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrouillonOrphelin {
    pub period: u32,
    pub return_id: i64,
}

/// Ce que lit [`notices`].
#[derive(Debug, Clone, Default)]
pub struct FaitsDesNotices<'a> {
    pub rouvertes: Vec<PeriodeRouverte>,
    /// Les brouillons rectificatifs rendus orphelins par la regel (C-0-16) ;
    /// rempli au seul dépôt de la concordance, vide ailleurs.
    pub brouillons_orphelins: Vec<BrouillonOrphelin>,
    pub exercices: &'a [ExerciceResume],
    pub year: i32,
    pub delais: &'a [DelaiDeCorrection],
    pub ecart_de_ventilation: Vec<u16>,
    pub hors_inscription: Vec<u32>,
    pub sans_difference: bool,
}

/// `true` si le delta est nul : tous les chiffres, toutes les lignes par taux et
/// par activité (Story 86-5a2 : base et impôt, un impôt `None` valant zéro) et
/// tous les totaux à zéro (les lignes du delta peuvent se compenser : un
/// recodage de même chiffre et de même taux ne change rien à déclarer).
pub fn est_sans_difference(d: &InstantaneDecompte) -> bool {
    let t = &d.totals;
    d.figures.iter().all(|c| c.amount.is_zero())
        && d.supplies_per_rate
            .iter()
            .chain(&d.acquisitions)
            .all(|p| p.base.is_zero() && p.tax.is_zero())
        && d.supplies_per_activity
            .iter()
            .all(|a| a.base.is_zero() && a.tax.unwrap_or_default().is_zero())
        && [
            t.tax_due,
            t.input_tax,
            t.payable,
            t.payable_rounded,
            t.acquisition_base,
            t.acquisition_tax,
        ]
        .iter()
        .all(|x| x.is_zero())
}

/// Les notices de la concordance, dans l'ordre de [`NOTICE_CODES`] ; signaler,
/// jamais bloquer. `PORTAL_IMPORT_UNCONFIRMED` est toujours présente.
pub fn notices(f: &FaitsDesNotices<'_>) -> Vec<NoticeConcordance> {
    let mut v = Vec::new();
    if !f.rouvertes.is_empty() {
        v.push(NoticeConcordance {
            code: NOTICE_PERIOD_REOPENED,
            params: serde_json::json!({ "periods": f.rouvertes }),
        });
    }
    if !f.brouillons_orphelins.is_empty() {
        v.push(NoticeConcordance {
            code: NOTICE_CORRECTION_DRAFT_ORPHANED,
            params: serde_json::json!({ "periods": f.brouillons_orphelins }),
        });
    }
    let annee = periode_de_l_annee(f.year);
    for e in f
        .exercices
        .iter()
        .filter(|e| !e.closed && e.start <= annee.au && e.end >= annee.du)
    {
        v.push(NoticeConcordance {
            code: NOTICE_FISCAL_YEAR_OPEN,
            params: serde_json::json!({ "fiscalYearName": e.name }),
        });
    }
    for d in f.delais.iter().filter(|d| d.deadline_passed) {
        v.push(NoticeConcordance {
            code: NOTICE_CORRECTION_DEADLINE_PASSED,
            params: serde_json::json!({ "filingDue": d.filing_due }),
        });
    }
    for d in f.delais.iter().filter(|d| d.finalized) {
        v.push(NoticeConcordance {
            code: NOTICE_PERIOD_FINALIZED,
            params: serde_json::json!({ "finalizedOn": d.finalized_on }),
        });
    }
    if !f.ecart_de_ventilation.is_empty() {
        v.push(NoticeConcordance {
            code: NOTICE_PERIOD_SPLIT_MISMATCH,
            params: serde_json::json!({ "boxes": f.ecart_de_ventilation }),
        });
    }
    if !f.hors_inscription.is_empty() {
        v.push(NoticeConcordance {
            code: NOTICE_PERIOD_OUTSIDE_REGISTRATION,
            params: serde_json::json!({ "periods": f.hors_inscription }),
        });
    }
    v.push(NoticeConcordance {
        code: NOTICE_PORTAL_IMPORT_UNCONFIRMED,
        params: serde_json::json!({}),
    });
    if f.sans_difference {
        v.push(NoticeConcordance {
            code: NOTICE_NO_DIFFERENCE,
            params: serde_json::json!({}),
        });
    }
    v
}

#[cfg(test)]
#[path = "vat_annual_tests.rs"]
mod tests;
