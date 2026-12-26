//! Story 86-3 (AC-9) — **les parts des activités** dans le chiffre d'affaires, sur trois
//! années civiles, et les deux avertissements annuels de la TDFN. Calcul pur, sans I/O :
//! l'appelant (`kesh-db`, `lire_parts`) lit les lignes, les réglages et les taux nets.
//!
//! Décisions du décideur TVA (Q-3-1, Q-3-8, Q-3-9, Q-3-10, 2026-12-17 ; droit en vigueur dès le
//! 1.1.2025) :
//!
//! - **base** : chiffre d'affaires TVA comprise des lignes de base des codes d'activité, des
//!   codes de vente au chiffre des prestations exonérées (exportations, prestations exonérées
//!   dont le lieu est en Suisse — Info TVA 12, ch. 1.3.1, 15.1, 15.3) et au chiffre des
//!   transferts en procédure de déclaration (art. 38 LTVA) ; les autres chiffres (prestations
//!   exclues, à l'étranger, option, diminutions, divers, non-contre-prestations) n'y entrent
//!   pas. Les codes se lisent **par leur genre et leur chiffre** ([`nature_de_la_ligne`]),
//!   jamais par leur nom ; les chiffres sont ceux de [`crate::accounting::vat_form`] ;
//! - **pour information** : les parts se calculent en TDFN comme au taux forfaitaire ;
//! - **deux avertissements, en TDFN seulement** (C-0-13), sur trois années civiles closes
//!   consécutives ([`PERIODES_AVANT_CADUCITE`]), jamais sur une ou deux, l'année en cours
//!   jamais comptée : le **dépassement régulier** d'une activité sans taux propre (Info TVA 12,
//!   ch. 15.4 ; art. 86 al. 1 OTVA) et la **caducité** d'un taux propre (art. 86 al. 3 et 4
//!   OTVA), seulement quand elle est **certaine** (gardes de prudence, C-3-32) ;
//! - **Kesh n'applique rien** : aucun taux n'est lu ni écrit hors de ceux de l'année demandée,
//!   ni proposé ; aucune limite du nombre de taux, aucune règle des 50 % (art. 85, 87 et 89
//!   OTVA abrogés).
//!
//! Le seuil et le nombre d'années se lisent de [`kesh_vat::droit`] par [`seuil_pct`] et
//! [`periodes`], seules conversions du module.

use std::collections::BTreeSet;

use kesh_vat::droit::{PERIODES_AVANT_CADUCITE, SEUIL_PART_ACTIVITE_PCT};
use rust_decimal::Decimal;

use crate::accounting::vat_codes::{VatCodeKind, VatMethod};
use crate::accounting::vat_form::{CHIFFRE_EXONEREES, CHIFFRE_PROCEDURE_DE_DECLARATION};

/// Le seuil de part d'une activité, en pour-cent ([`SEUIL_PART_ACTIVITE_PCT`]) : **seule**
/// conversion du module.
pub fn seuil_pct() -> Decimal {
    Decimal::from(SEUIL_PART_ACTIVITE_PCT)
}

/// Le nombre d'années civiles consécutives des deux avertissements
/// ([`PERIODES_AVANT_CADUCITE`]) : **seule** conversion du module.
pub fn periodes() -> i32 {
    i32::try_from(PERIODES_AVANT_CADUCITE).unwrap_or(i32::MAX)
}

/// La nature d'une ligne de la base des parts (décisions Q-3-1, Q-3-8, Q-3-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NatureDeLigne {
    /// Ligne d'un code d'activité : `activity_id = Some(a)`, toujours.
    Activite,
    /// Code de vente au chiffre des prestations exonérées : `Some(a)` = rattachée à `a`
    /// (champ de 86-3b), `None` = non ventilée.
    Exoneree,
    /// Code de vente au chiffre des transferts en procédure de déclaration : `activity_id =
    /// None`, toujours.
    ProcedureDeDeclaration,
}

/// La nature d'une ligne de base d'après son code : un code d'activité, une vente au chiffre
/// des prestations exonérées, une vente au chiffre de la procédure de déclaration ; `None`
/// pour tout autre code (il n'entre pas dans la base). Lu par le genre, le chiffre et
/// l'activité du code, jamais par son nom. **Seule** classification : `lire_parts` l'appelle.
pub fn nature_de_la_ligne(
    kind: VatCodeKind,
    form_box: Option<u16>,
    a_une_activite: bool,
) -> Option<NatureDeLigne> {
    if a_une_activite {
        return Some(NatureDeLigne::Activite);
    }
    if kind != VatCodeKind::Sale {
        return None;
    }
    match form_box {
        Some(CHIFFRE_EXONEREES) => Some(NatureDeLigne::Exoneree),
        Some(CHIFFRE_PROCEDURE_DE_DECLARATION) => Some(NatureDeLigne::ProcedureDeDeclaration),
        _ => None,
    }
}

/// Une ligne `base` qui entre au chiffre d'affaires de l'année (base des parts).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneDActivite {
    pub nature: NatureDeLigne,
    pub activity_id: Option<i64>,
    pub annee: i32,
    pub debit: Decimal,
    pub credit: Decimal,
}

/// Une année lue : sa méthode (`None` = non réglée) et `close` (l'année est terminée au jour
/// de Zurich, posé par l'appelant).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnneeDActivites {
    pub annee: i32,
    pub methode: Option<VatMethod>,
    pub close: bool,
}

/// Le taux net d'une activité pour l'année demandée ; `rate` : sa valeur (règle 6, C-3-32).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TauxDeLAnnee {
    pub activity_id: i64,
    pub method: VatMethod,
    pub own_rate: bool,
    pub rate: Decimal,
}

/// Les totaux d'une année du tableau.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotalDeLAnnee {
    pub annee: i32,
    pub methode: Option<VatMethod>,
    pub close: bool,
    /// L'année compte dans la chaîne des trois années (règle 4).
    pub comptee: bool,
    /// Σ des lignes `Activite`, TVA comprise.
    pub chiffre_activites: Decimal,
    /// Σ (crédit − débit) de toutes les lignes `Exoneree`.
    pub chiffre_exonere: Decimal,
    /// Σ des lignes `Exoneree` sans activité.
    pub chiffre_exonere_non_ventile: Decimal,
    /// Σ des lignes `ProcedureDeDeclaration`.
    pub chiffre_procedure_declaration: Decimal,
    /// `chiffre_activites + chiffre_exonere + chiffre_procedure_declaration`.
    pub total: Decimal,
}

/// Le chiffre et la part d'une activité pour une année ; `part_pct` `None` si le total n'est
/// pas positif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartDUneAnnee {
    pub annee: i32,
    pub chiffre: Decimal,
    pub part_pct: Option<Decimal>,
}

/// Les parts d'une activité, une entrée par année du tableau.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartDActivite {
    pub activity_id: i64,
    /// Dans l'ordre de [`PartsDeLAnnee::annees_du_tableau`].
    pub par_annee: Vec<PartDUneAnnee>,
    /// Taux net de l'année demandée.
    pub taux: Option<TauxDeLAnnee>,
}

/// Les deux avertissements annuels (TDFN seulement).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvertissementDePart {
    /// `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` : activité sans taux propre au-delà du seuil
    /// `premiere` … `derniere` ; taux à demander dès le 1.1.`des`.
    DepassementRegulier {
        activity_id: i64,
        premiere: i32,
        derniere: i32,
        des: i32,
    },
    /// `VAT_NET_RATE_LAPSED` : taux propre sous le seuil `premiere` … `derniere` ; caduc dès
    /// le 1.1.`caduc_des`.
    TauxCaduc {
        activity_id: i64,
        premiere: i32,
        derniere: i32,
        caduc_des: i32,
    },
}

impl AvertissementDePart {
    /// Le code stable de l'avertissement.
    pub fn code(&self) -> &'static str {
        match self {
            Self::DepassementRegulier { .. } => "VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD",
            Self::TauxCaduc { .. } => "VAT_NET_RATE_LAPSED",
        }
    }
}

/// Le résultat du calcul.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartsDeLAnnee {
    pub annee: i32,
    /// `E−N+1 … Y` (règle 4), ordre croissant.
    pub annees_du_tableau: Vec<TotalDeLAnnee>,
    pub parts: Vec<PartDActivite>,
    pub avertissements: Vec<AvertissementDePart>,
}

/// La dernière année de la chaîne des trois années (règle 4, C-3-6) : l'année
/// demandée si elle est close, sinon la précédente — **l'année en cours n'est jamais
/// comptée**. Seule écriture de la règle : [`calculer_parts`] et la lecture des parts
/// (`kesh-db`, `lire_parts`) l'appellent.
pub fn fin_de_la_chaine(annee: i32, annee_close: bool) -> i32 {
    if annee_close { annee } else { annee - 1 }
}

/// La première année du tableau et de la chaîne : `fin − N + 1`.
pub fn debut_du_tableau(annee: i32, annee_close: bool) -> i32 {
    fin_de_la_chaine(annee, annee_close) - periodes() + 1
}

/// `chiffre × 100 > seuil × total` : « au-delà du seuil » (strict, art. 86 al. 1 OTVA) ; la
/// négation est « sous le seuil » (art. 86 al. 4 : exactement le seuil ne « dépasse » pas).
/// Comparaison sur les valeurs exactes, jamais sur une part arrondie (C-3-5).
fn au_dela_du_seuil(chiffre: Decimal, total: Decimal) -> bool {
    chiffre * Decimal::ONE_HUNDRED > seuil_pct() * total
}

/// Σ (crédit − débit).
fn somme<'a>(lignes: impl Iterator<Item = &'a LigneDActivite>) -> Decimal {
    lignes.map(|l| l.credit - l.debit).sum()
}

/// Calcule les parts de l'année `annee` (AC-9, règles 1 à 10).
///
/// - `annees` : les années `Y−N … Y` (méthode, `close`) ; une année absente est non réglée et
///   non close ;
/// - `lignes` : les lignes de base de ces années (codes d'activité, ventes aux chiffres des
///   exonérées et de la procédure de déclaration) ;
/// - `taux` : les taux nets de l'année demandée ;
/// - `activites` : les activités à lister même sans chiffre, dans l'ordre voulu ; toute
///   activité qui porte une ligne d'une année du tableau s'y ajoute (identifiant croissant),
///   inactive comprise.
pub fn calculer_parts(
    annee: i32,
    annees: &[AnneeDActivites],
    lignes: &[LigneDActivite],
    taux: &[TauxDeLAnnee],
    activites: &[i64],
) -> PartsDeLAnnee {
    let lue = |y: i32| annees.iter().find(|a| a.annee == y).copied();
    let close = |y: i32| lue(y).is_some_and(|a| a.close);
    let methode = |y: i32| lue(y).and_then(|a| a.methode);
    let methode_y = methode(annee);
    // Règle 4 : l'année en cours n'est jamais comptée.
    let fin = fin_de_la_chaine(annee, close(annee));
    let debut = debut_du_tableau(annee, close(annee));
    let chaine = debut..=fin;

    let du_tableau = |l: &&LigneDActivite| l.annee >= debut && l.annee <= annee;
    let annees_du_tableau: Vec<TotalDeLAnnee> = (debut..=annee)
        .map(|y| {
            let de_y = || lignes.iter().filter(move |l| l.annee == y);
            let chiffre_activites = somme(de_y().filter(|l| l.nature == NatureDeLigne::Activite));
            let chiffre_exonere = somme(de_y().filter(|l| l.nature == NatureDeLigne::Exoneree));
            let chiffre_exonere_non_ventile = somme(
                de_y().filter(|l| l.nature == NatureDeLigne::Exoneree && l.activity_id.is_none()),
            );
            let chiffre_procedure_declaration =
                somme(de_y().filter(|l| l.nature == NatureDeLigne::ProcedureDeDeclaration));
            let total = chiffre_activites + chiffre_exonere + chiffre_procedure_declaration;
            let m = methode(y);
            let c = close(y);
            TotalDeLAnnee {
                annee: y,
                methode: m,
                close: c,
                comptee: chaine.contains(&y)
                    && c
                    && m == Some(VatMethod::NetTaxRate)
                    && total > Decimal::ZERO,
                chiffre_activites,
                chiffre_exonere,
                chiffre_exonere_non_ventile,
                chiffre_procedure_declaration,
                total,
            }
        })
        .collect();

    // Les activités listées : celles demandées, puis celles qui portent une ligne du tableau.
    let mut ordre: Vec<i64> = Vec::new();
    for a in activites {
        if !ordre.contains(a) {
            ordre.push(*a);
        }
    }
    let portees: BTreeSet<i64> = lignes
        .iter()
        .filter(du_tableau)
        .filter(|l| l.nature != NatureDeLigne::ProcedureDeDeclaration)
        .filter_map(|l| l.activity_id)
        .collect();
    for a in portees {
        if !ordre.contains(&a) {
            ordre.push(a);
        }
    }

    // Règle 1 : chiffre d'une activité = ses lignes `Activite` et ses exportations rattachées.
    let chiffre_de = |a: i64, y: i32| {
        somme(lignes.iter().filter(|l| {
            l.annee == y
                && l.activity_id == Some(a)
                && matches!(l.nature, NatureDeLigne::Activite | NatureDeLigne::Exoneree)
        }))
    };
    let taux_de = |a: i64| taux.iter().find(|t| t.activity_id == a).copied();
    let total_de = |y: i32| {
        annees_du_tableau
            .iter()
            .find(|t| t.annee == y)
            .map_or(Decimal::ZERO, |t| t.total)
    };

    let parts: Vec<PartDActivite> = ordre
        .iter()
        .map(|&a| PartDActivite {
            activity_id: a,
            par_annee: annees_du_tableau
                .iter()
                .map(|t| {
                    let chiffre = chiffre_de(a, t.annee);
                    PartDUneAnnee {
                        annee: t.annee,
                        chiffre,
                        part_pct: (t.total > Decimal::ZERO)
                            .then(|| chiffre * Decimal::ONE_HUNDRED / t.total),
                    }
                })
                .collect(),
            taux: taux_de(a),
        })
        .collect();

    // Règles 4 à 6 : les avertissements, en TDFN seulement, sur une chaîne complète.
    let mut avertissements = Vec::new();
    let chaine_complete = chaine.clone().all(|y| {
        annees_du_tableau
            .iter()
            .find(|t| t.annee == y)
            .is_some_and(|t| t.comptee)
    });
    if methode_y == Some(VatMethod::NetTaxRate) && chaine_complete {
        // Un taux « TDFN » de l'année : présent et de méthode `net_tax_rate`.
        let taux_tdfn = |a: i64| taux_de(a).filter(|t| t.method == VatMethod::NetTaxRate);
        for &a in &ordre {
            let propre = taux_tdfn(a).is_some_and(|t| t.own_rate);
            if !propre {
                // Règle 5 : dépassement régulier, activité seule (Q-3-10).
                if chaine
                    .clone()
                    .all(|y| au_dela_du_seuil(chiffre_de(a, y), total_de(y)))
                {
                    avertissements.push(AvertissementDePart::DepassementRegulier {
                        activity_id: a,
                        premiere: debut,
                        derniere: fin,
                        des: fin + 1,
                    });
                }
                continue;
            }
            // Règle 6 : caducité certaine — (a) activités au même taux additionnées ; (b)
            // majorant : non ventilé et procédure de déclaration positifs, et activités de taux
            // inconnu (C-3-32, Q-3-10).
            let valeur = taux_tdfn(a).map(|t| t.rate);
            let majorant = |y: i32| {
                let meme_taux: Decimal = ordre
                    .iter()
                    .filter(|&&b| taux_tdfn(b).map(|t| t.rate) == valeur)
                    .map(|&b| chiffre_de(b, y))
                    .sum();
                let inconnu: Decimal = ordre
                    .iter()
                    .filter(|&&b| taux_tdfn(b).is_none())
                    .map(|&b| chiffre_de(b, y))
                    .sum();
                let t = annees_du_tableau.iter().find(|t| t.annee == y);
                let non_ventile = t.map_or(Decimal::ZERO, |t| {
                    t.chiffre_exonere_non_ventile.max(Decimal::ZERO)
                });
                let procedure = t.map_or(Decimal::ZERO, |t| {
                    t.chiffre_procedure_declaration.max(Decimal::ZERO)
                });
                meme_taux + inconnu + non_ventile + procedure
            };
            if chaine
                .clone()
                .all(|y| !au_dela_du_seuil(majorant(y), total_de(y)))
            {
                avertissements.push(AvertissementDePart::TauxCaduc {
                    activity_id: a,
                    premiere: debut,
                    derniere: fin,
                    caduc_des: fin + 1,
                });
            }
        }
    }

    PartsDeLAnnee {
        annee,
        annees_du_tableau,
        parts,
        avertissements,
    }
}

#[cfg(test)]
#[path = "vat_activity_shares_tests.rs"]
mod tests;
