//! Le **pied** d'une facture ou d'un avoir client (Story 85-3, Epic 85) — la
//! seule définition du net, de la TVA par taux, du brut, de l'arrondi aux
//! 5 centimes et du total à payer d'un document de vente.
//!
//! L'écran, le PDF, la QR-facture, l'e-mail, le reste dû (par son miroir SQL de
//! `kesh-db`), l'écriture de vente, l'avoir et le solde lisent tous ce pied :
//! aucun ne recalcule le total à part.
//!
//! # La règle d'arrondi, figée sur la pièce ([`VatRounding`])
//!
//! - **`PerLine`** (pièces d'avant l'Epic 85, C-0-6) : la TVA est arrondie au
//!   centime **ligne par ligne** puis sommée par taux (interdit DC7 de
//!   l'ancienne règle : ne jamais arrondir une base agrégée). Les montants de
//!   ces pièces ne changent pas d'un centime.
//! - **`PerRate`** (pièces neuves, décision du 2026-12-06) : par taux, la TVA
//!   est arrondie **une fois**, au centime, sur la somme des montants du taux.
//!
//! Dans les deux cas, l'arrondi aux 5 centimes est un arrondi **commercial** du
//! total à payer (écart porté au compte d'arrondi) : il n'entre pas dans la TVA.
//!
//! # La branche des prix TTC (story 8.3 de l'Epic 88)
//!
//! Une ligne `gross` (prix taxe comprise) passe par [`pied_des_lignes_ttc`],
//! déclarée ici et implémentée par la story 8.3 ; jusque-là elle rend
//! [`RefusPied::TypeNonServi`] : aucune route n'écrit encore une ligne `gross`
//! (`priceType` n'est pas exposé ; le refus nommé viendra avec le champ, story
//! 85-4a, C-0-7). Le pied fusionne ensuite par taux les
//! deux sous-groupes (HT et TTC), **chacun arrondi au centime**, puis sommés
//! (C-3-12).
//!
//! Toute l'arithmétique est en [`Decimal`] — jamais de `f64`.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rust_decimal::{Decimal, RoundingStrategy};
use rust_decimal_macros::dec;

use super::vat::line_vat_amount;
use super::vat_documents::{PriceType, VatRounding};
use crate::types::Money;

impl VatRounding {
    /// La règle de toute pièce **créée** depuis la Story 85-3 (décision du
    /// 2026-12-06 : centime par taux, puis 5 centimes). Site unique du choix :
    /// tout appelant de production qui crée une facture passe cette constante
    /// (route de création, données de démonstration ; demain factures
    /// récurrentes et import de ventes). Une pièce existante garde la sienne.
    pub const POUR_UNE_PIECE_NEUVE: VatRounding = VatRounding::PerRate;
}

/// Une ligne chiffrée d'un document, telle que le pied la lit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LignePied {
    /// Montant de la ligne (`line_total`, quatre décimales) : HT pour une ligne
    /// `net`, TTC pour une ligne `gross`.
    pub montant: Decimal,
    /// Taux en **pourcent** (`8.1` pour 8,1 %).
    pub taux: Decimal,
    /// Code TVA copié sur la ligne (Story 85-2), `None` pour une ligne non codée.
    pub code_id: Option<i64>,
    /// Compte de produit **effectif** de la ligne (repli sur le compte par défaut
    /// déjà résolu par l'appelant), `None` hors écriture (PDF, écran). Le pied
    /// répartit chaque taux par (compte, code) : `par_code` en porte la clé, que
    /// l'écriture codée (85-4a) crédite base par base et que la branche TTC (8.3)
    /// reprend (C-3-29).
    pub compte_id: Option<i64>,
    /// Type du prix saisi.
    pub type_prix: PriceType,
}

impl LignePied {
    /// Une ligne hors taxe, sans code ni compte : la forme des lignes d'avant
    /// l'Epic 85 et des appelants qui ne lisent que le montant et le taux.
    pub fn net(montant: Decimal, taux: Decimal) -> Self {
        Self {
            montant,
            taux,
            code_id: None,
            compte_id: None,
            type_prix: PriceType::Net,
        }
    }
}

/// La part d'un couple (compte, code) dans un taux du pied (AC-4, C-3-29).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodePied {
    /// Le compte de produit des lignes (`LignePied::compte_id`), `None` hors
    /// écriture ou pour une ligne sans compte.
    pub compte_id: Option<i64>,
    /// Le code, `None` pour les lignes non codées.
    pub code_id: Option<i64>,
    /// Somme des montants hors taxe des lignes du couple.
    pub net: Decimal,
    /// Part de la TVA du taux : somme des TVA de ligne en `PerLine`, répartition
    /// au plus fort reste en `PerRate` (la somme des parts égale la TVA du taux).
    pub tva: Decimal,
}

/// La clé d'une part du pied : (compte, code), chacun croissant, `None` en
/// dernier ([`CleCode`] pour les deux), compte d'abord.
pub type ClePart = (CleCode, CleCode);

fn cle_part(compte_id: Option<i64>, code_id: Option<i64>) -> ClePart {
    (CleCode(compte_id), CleCode(code_id))
}

/// Un taux du pied : une entrée par taux distinct, taux 0 compris.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TauxPied {
    /// Taux en pourcent, normalisé à deux décimales (`8.10`).
    pub taux: Decimal,
    /// Base hors taxe du taux.
    pub net: Decimal,
    /// TVA du taux, au centime.
    pub tva: Decimal,
    /// `net + tva`, exact.
    pub brut: Decimal,
    /// Répartition par (compte, code), comptes puis codes croissants, `None` en
    /// dernier.
    pub par_code: Vec<CodePied>,
}

/// Le pied d'un document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pied {
    /// Somme des bases hors taxe (`Σ par_taux.net`).
    pub net: Decimal,
    /// Une entrée par taux distinct (taux 0 compris), taux **décroissants**.
    /// Le récapitulatif imprimé et `footer.vatByRate` n'en montrent que les taux
    /// strictement positifs (filtre du consommateur, C-3-8).
    pub par_taux: Vec<TauxPied>,
    /// Somme des bruts (`Σ par_taux.brut`), avant l'arrondi aux 5 centimes.
    pub brut: Decimal,
    /// Arrondi aux 5 centimes : calculé (pièce en cours) ou figé (pièce émise).
    pub arrondi: Decimal,
    /// Le total à payer : `brut + arrondi`.
    pub total: Decimal,
}

impl Pied {
    /// Les taux strictement positifs, dans l'ordre du pied (décroissant) : le
    /// récapitulatif de TVA du PDF et de `footer.vatByRate` (C-3-8).
    pub fn taux_positifs(&self) -> impl Iterator<Item = &TauxPied> {
        self.par_taux.iter().filter(|t| t.taux > Decimal::ZERO)
    }

    /// Le même pied, l'arrondi aux 5 centimes recalculé ou remplacé : l'aperçu
    /// de l'arrondi d'un brouillon (calculé d'après le réglage courant, jamais
    /// figé) sur le pied lu avec l'arrondi stocké. Net, taux et brut inchangés.
    pub fn avec_arrondi(&self, arrondi_5ct: ArrondiPied) -> Pied {
        let arrondi = match arrondi_5ct {
            ArrondiPied::Calcule { actif } => arrondi_5_centimes(self.brut, actif),
            ArrondiPied::Fige(a) => a,
        };
        Pied {
            arrondi,
            total: self.brut + arrondi,
            ..self.clone()
        }
    }

    /// La **TVA attendue par taux** — ce que l'écriture de vente écrit : taux
    /// strictement positifs, TVA strictement positive, par taux **croissant**.
    ///
    /// Projection du pied qui remplace la fonction partagée de la Story 85-1
    /// (C-1-8) : le générateur de l'écriture de vente, le lecteur de la TVA de
    /// la vente (`sale_vat_lines`, avoir et solde) l'emploient avec la règle de
    /// la facture ; aucune seconde agrégation ne subsiste.
    pub fn tva_attendue_par_taux(&self) -> BTreeMap<Decimal, Decimal> {
        self.taux_positifs()
            .filter(|t| t.tva > Decimal::ZERO)
            .map(|t| (t.taux, t.tva))
            .collect()
    }
}

/// L'arrondi aux 5 centimes du pied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrondiPied {
    /// Pièce en cours (brouillon, validation) : l'arrondi se calcule sur le brut,
    /// si le réglage de la société est actif.
    Calcule {
        /// Réglage `round_to_5_centimes` de la société.
        actif: bool,
    },
    /// Pièce émise : l'arrondi stocké (`rounding_amount`), jamais recalculé.
    Fige(Decimal),
}

/// Un pied que le calcul refuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusPied {
    /// Une ligne `gross` alors que la branche TTC (story 8.3 de l'Epic 88) n'est
    /// pas livrée.
    TypeNonServi,
    /// Répartition impossible (AC-4) : `total` à un centime ou plus de la somme
    /// des parts exactes, total hors du centime, ou écart supérieur au nombre de
    /// parts candidates.
    RepartitionIncoherente,
}

impl std::fmt::Display for RefusPied {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TypeNonServi => f.write_str("ligne à prix TTC non servie (story 8.3)"),
            Self::RepartitionIncoherente => f.write_str("répartition au centime incohérente"),
        }
    }
}

impl std::error::Error for RefusPied {}

/// Clé d'un code pour la répartition : codes croissants, **`None` en dernier**.
/// L'ordre de `Option` met `None` en premier : un `Option<i64>` brut
/// renverserait le départage décidé (AC-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CleCode(pub Option<i64>);

impl Ord for CleCode {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.0, other.0) {
            (Some(a), Some(b)) => a.cmp(&b),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        }
    }
}

impl PartialOrd for CleCode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

const CENTIME: Decimal = dec!(0.01);

/// Répartit `total` entre des parts au **plus fort reste**, au centime (AC-4,
/// C-3-13) — **une seule fonction pour toute la TVA des documents** : le pied
/// (codes d'un taux), la story 88-3a (TVA extraite d'un prix TTC) et la story
/// 86-4a (répartition d'un solde entre les codes d'une vente en TDFN, au
/// prorata TVA comprise) la réemploient.
///
/// L'appelant fournit les **parts exactes** (non arrondies ; la fonction ne
/// divise pas). Chaque part est d'abord tronquée au centime (vers zéro) ; l'écart
/// `total − Σ tronquées`, en centimes entiers et de signe *s*, va un centime à la
/// fois aux parts *candidates* — celles dont le reste (exacte − tronquée) est de
/// signe *s* — de plus grand reste en valeur absolue, égalité départagée par la
/// **clé croissante**. Une part exacte nulle ne reçoit rien ; le résultat garde
/// l'ordre d'entrée ; aucune part ne change de signe.
///
/// # Contrat et refus
///
/// `|total − Σ parts exactes| < 0,01` (la TVA d'un taux, arrondie, est à au plus
/// un demi-centime de la somme exacte), `total` au centime, et `|écart| ≤ p`
/// centimes, *p* le nombre de candidates (vrai par construction sous le contrat :
/// l'écart vaut la somme des restes plus `total − Σ exactes`, chaque terme de
/// valeur absolue inférieure à un centime). Sinon
/// [`RefusPied::RepartitionIncoherente`] — jamais de panique.
pub fn repartir_au_plus_fort_reste<K: Ord + Clone>(
    total: Decimal,
    parts_exactes: &[(K, Decimal)],
) -> Result<Vec<(K, Decimal)>, RefusPied> {
    let somme_exacte: Decimal = parts_exactes.iter().map(|(_, p)| *p).sum();
    if (total - somme_exacte).abs() >= CENTIME {
        return Err(RefusPied::RepartitionIncoherente);
    }
    if total.round_dp(2) != total {
        return Err(RefusPied::RepartitionIncoherente);
    }
    let mut parts: Vec<(K, Decimal)> = parts_exactes
        .iter()
        .map(|(k, p)| {
            (
                k.clone(),
                p.round_dp_with_strategy(2, RoundingStrategy::ToZero),
            )
        })
        .collect();
    let ecart = total - parts.iter().map(|(_, p)| *p).sum::<Decimal>();
    if ecart.is_zero() {
        return Ok(parts);
    }
    let positif = ecart > Decimal::ZERO;
    // Candidates : reste non nul, du signe de l'écart.
    let mut candidates: Vec<(usize, Decimal)> = parts_exactes
        .iter()
        .zip(parts.iter())
        .enumerate()
        .filter_map(|(i, ((_, exacte), (_, tronquee)))| {
            let reste = *exacte - *tronquee;
            let du_signe = if positif {
                reste > Decimal::ZERO
            } else {
                reste < Decimal::ZERO
            };
            du_signe.then_some((i, reste.abs()))
        })
        .collect();
    let centimes = (ecart.abs() / CENTIME).round_dp(0);
    let n =
        usize::try_from(i64::try_from(centimes).map_err(|_| RefusPied::RepartitionIncoherente)?)
            .map_err(|_| RefusPied::RepartitionIncoherente)?;
    if n > candidates.len() {
        return Err(RefusPied::RepartitionIncoherente);
    }
    candidates.sort_by(|(ia, ra), (ib, rb)| {
        rb.cmp(ra)
            .then_with(|| parts_exactes[*ia].0.cmp(&parts_exactes[*ib].0))
    });
    let pas = if positif { CENTIME } else { -CENTIME };
    for (i, _) in candidates.into_iter().take(n) {
        parts[i].1 += pas;
    }
    Ok(parts)
}

/// La branche des lignes **taxe comprise** (`gross`) : déclarée ici,
/// implémentée par la story 8.3 de l'Epic 88, qui reprend cette signature telle
/// quelle. Reçoit les seules lignes `gross` et la règle de la pièce (l'extraction
/// en dépend : par ligne en `PerLine`, une fois par taux en `PerRate`, C-3-12) ;
/// rend un sous-groupe par taux, TVA au centime, que [`pied`] fusionne avec le
/// sous-groupe HT du même taux.
///
/// Chaque `TauxPied` rendu porte sa répartition par (compte, code) dans
/// `par_code` (C-3-29) ; `pied` la fusionne avec celle du sous-groupe HT sur le
/// même couple.
///
/// Jusqu'à la story 8.3 : [`RefusPied::TypeNonServi`]. Aucune route n'écrit encore
/// une ligne `gross` ; le refus nommé viendra avec le champ `priceType` (85-4a).
pub fn pied_des_lignes_ttc(
    lignes: &[LignePied],
    regle: VatRounding,
) -> Result<Vec<TauxPied>, RefusPied> {
    let _ = (lignes, regle);
    Err(RefusPied::TypeNonServi)
}

/// Le taux, clé du pied : arrondi et **écrit** à deux décimales (`8.1` → `8.10`,
/// `0` → `0.00`) — `8.1` et `8.10` ne font qu'un, et la sérialisation est stable.
fn taux_normalise(taux: Decimal) -> Decimal {
    let mut t = taux.round_dp(2);
    t.rescale(2);
    t
}

/// Le sous-groupe **hors taxe** d'un document, par taux (AC-2, AC-3, AC-4).
fn pied_des_lignes_net(
    lignes: &[&LignePied],
    regle: VatRounding,
) -> Result<Vec<TauxPied>, RefusPied> {
    // Par taux (clé normalisée), puis par (compte, code) : (montants, TVA par ligne).
    let mut par_taux: BTreeMap<Decimal, BTreeMap<ClePart, (Decimal, Decimal)>> = BTreeMap::new();
    for l in lignes {
        let taux = taux_normalise(l.taux);
        let e = par_taux
            .entry(taux)
            .or_default()
            .entry(cle_part(l.compte_id, l.code_id))
            .or_insert((Decimal::ZERO, Decimal::ZERO));
        e.0 += l.montant;
        e.1 += line_vat_amount(l.montant, l.taux);
    }
    par_taux
        .into_iter()
        .map(|(taux, codes)| {
            let net: Decimal = codes.values().map(|(n, _)| *n).sum();
            let (tva, par_code) = match regle {
                VatRounding::PerLine => {
                    let tva = codes.values().map(|(_, t)| *t).sum();
                    let par_code = codes
                        .iter()
                        .map(|(k, (n, t))| CodePied {
                            compte_id: k.0.0,
                            code_id: k.1.0,
                            net: *n,
                            tva: *t,
                        })
                        .collect();
                    (tva, par_code)
                }
                VatRounding::PerRate => {
                    let tva = line_vat_amount(net, taux);
                    let exactes: Vec<(ClePart, Decimal)> = codes
                        .iter()
                        .map(|(k, (n, _))| (*k, *n * taux / dec!(100)))
                        .collect();
                    let parts = repartir_au_plus_fort_reste(tva, &exactes)?;
                    let par_code = parts
                        .into_iter()
                        .map(|(k, t)| CodePied {
                            compte_id: k.0.0,
                            code_id: k.1.0,
                            net: codes[&k].0,
                            tva: t,
                        })
                        .collect();
                    (tva, par_code)
                }
            };
            Ok(TauxPied {
                taux,
                net,
                tva,
                brut: net + tva,
                par_code,
            })
        })
        .collect()
}

/// L'arrondi aux 5 centimes du total d'une pièce (Story 25-4-c4-a, #494) :
/// `arrondi(brut) − brut`, ou `0` si le réglage est inactif. Calculé **une
/// fois**, à la validation, puis figé sur la pièce (`rounding_amount`).
fn arrondi_5_centimes(brut: Decimal, actif: bool) -> Decimal {
    if !actif {
        return Decimal::ZERO;
    }
    Money::new(brut).round_to_5_centimes().amount() - brut
}

/// Le pied d'un document (AC-1).
///
/// Partage les lignes selon leur type : les lignes `net` passent par la branche
/// hors taxe (règle de la pièce), les lignes `gross` par
/// [`pied_des_lignes_ttc`] — **appelée seulement s'il y en a**. Les deux
/// résultats se fusionnent par taux (somme des nets, TVA, bruts ; parts
/// additionnées par couple (compte, code), C-3-29), chaque sous-groupe ayant été
/// arrondi au centime
/// (C-3-12). Une ligne de montant nul ne crée pas d'entrée. L'arrondi aux
/// 5 centimes s'applique ensuite au brut fusionné.
pub fn pied(
    lignes: &[LignePied],
    regle: VatRounding,
    arrondi_5ct: ArrondiPied,
) -> Result<Pied, RefusPied> {
    let chiffrees = lignes.iter().filter(|l| !l.montant.is_zero());
    let (nets, ttc): (Vec<&LignePied>, Vec<&LignePied>) =
        chiffrees.partition(|l| l.type_prix == PriceType::Net);
    let mut groupes = pied_des_lignes_net(&nets, regle)?;
    if !ttc.is_empty() {
        let lignes_ttc: Vec<LignePied> = ttc.into_iter().cloned().collect();
        groupes.extend(pied_des_lignes_ttc(&lignes_ttc, regle)?);
    }
    // Fusion par taux : (net, TVA, parts par (compte, code) (net, TVA)).
    type Fusion = (Decimal, Decimal, BTreeMap<ClePart, (Decimal, Decimal)>);
    let mut fusion: BTreeMap<Decimal, Fusion> = BTreeMap::new();
    for g in groupes {
        let e = fusion.entry(taux_normalise(g.taux)).or_default();
        e.0 += g.net;
        e.1 += g.tva;
        for c in g.par_code {
            let p = e.2.entry(cle_part(c.compte_id, c.code_id)).or_default();
            p.0 += c.net;
            p.1 += c.tva;
        }
    }
    let par_taux: Vec<TauxPied> = fusion
        .into_iter()
        .rev()
        .map(|(taux, (net, tva, codes))| TauxPied {
            taux,
            net,
            tva,
            brut: net + tva,
            par_code: codes
                .into_iter()
                .map(|(k, (n, t))| CodePied {
                    compte_id: k.0.0,
                    code_id: k.1.0,
                    net: n,
                    tva: t,
                })
                .collect(),
        })
        .collect();
    let net = par_taux.iter().map(|t| t.net).sum();
    let brut: Decimal = par_taux.iter().map(|t| t.brut).sum();
    let arrondi = match arrondi_5ct {
        ArrondiPied::Calcule { actif } => arrondi_5_centimes(brut, actif),
        ArrondiPied::Fige(a) => a,
    };
    Ok(Pied {
        net,
        par_taux,
        brut,
        arrondi,
        total: brut + arrondi,
    })
}

#[cfg(test)]
#[path = "pied_tests.rs"]
mod tests;
