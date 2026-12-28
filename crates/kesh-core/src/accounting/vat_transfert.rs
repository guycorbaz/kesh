//! Story 87-2a — le **transfert** de la TVA différée au règlement d'une pièce
//! écrite en contre-prestations reçues (art. 39 al. 2 LTVA), en logique pure.
//!
//! Conception § 1.5 : « à chaque règlement, Kesh écrit, dans l'écriture même du
//! règlement, un transfert du compte différé vers le compte de TVA, par code,
//! **au prorata** du montant réglé ». Le grand livre de la pièce porte, par code,
//! un **reste différé** (impôt sur le compte différé, base en `base_deferred`) ; ce
//! module calcule la part de chaque reste qu'un règlement fait naître
//! ([`Issue::Encaissee`]) ou éteint ([`Issue::Eteinte`] : escompte, perte), et
//! refuse ce qu'il ne peut pas écrire juste ([`IncoherenceDiffere`]).
//!
//! **Un seul module de calcul** (registre C-0-5, C-2a-10) : les règlements client
//! (87-2a), fournisseur (87-2b), la transition et la concordance (87-3a)
//! l'appellent. Distinct de [`super::vat_received`] (mode de l'année, rôles
//! différés, choix du compte différé à la validation).
//!
//! **Le prorata porte sur le reste** (AC-2, C-2a-1) : `part = R × réglé / reste
//! dû`, arrondie au centime par [`super::vat::au_prorata`], bornée pour laisser au
//! moins un centime avant le dernier règlement (C-2a-2) ; le dernier règlement
//! (`réglé == reste dû`) écrit le reste **exact**, si bien que le différé de la
//! pièce revient à zéro par construction (conception § 11, risque 6).
//!
//! Tous les montants sont **positifs dans le sens du côté** ([`Cote`]) : en vente,
//! un reste différé est créditeur ; en achat, débiteur. Aucune I/O.

use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::vat::au_prorata;

/// Le sens des soldes d'un reste différé : en **vente** (TVA due différée), un
/// reste est créditeur ; en **achat** (impôt préalable différé), débiteur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cote {
    /// Facture client : compte `VatPayableDeferred`, cible TVA due.
    Vente,
    /// Facture fournisseur : compte `VatRecoverableDeferred`, cible impôt
    /// préalable (87-2b).
    Achat,
}

impl Cote {
    /// La valeur écrite dans l'audit et les messages (`sale`, `purchase`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vente => "sale",
            Self::Achat => "purchase",
        }
    }
}

/// Le reste d'un code qui porte de l'**impôt** différé dans la pièce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResteImpose {
    /// Le code TVA.
    pub code_id: i64,
    /// Le compte différé de ses lignes `tax_deferred`.
    pub compte_differe_id: i64,
    /// L'impôt restant sur le compte différé (positif dans le sens du côté).
    pub impot: Decimal,
    /// La base restante (positive dans le sens du côté).
    pub base: Decimal,
}

/// Le reste d'un code **sans** ligne `tax_deferred` dans la pièce (exonéré,
/// exclu, hors champ, taux nul) : base `base_deferred` restante, par compte de
/// base (registre C-0-4 : la base réglée se reclasse `base_deferred → base`, même
/// compte, même code).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResteSansImpot {
    /// Le code TVA.
    pub code_id: i64,
    /// Le compte de base.
    pub compte_id: i64,
    /// La base restante (positive dans le sens du côté).
    pub base: Decimal,
}

/// Les restes d'un côté d'une pièce : codes imposés et codes sans impôt
/// (Story 87-2a ; remonté dans le cœur par la Story 87-3a, que la transition lit
/// sans I/O — le dépôt le réexporte).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RestesDuCote {
    pub imposes: Vec<ResteImpose>,
    pub sans_impot: Vec<ResteSansImpot>,
}

impl RestesDuCote {
    /// `true` si tous les restes du côté sont nuls (impôt et base).
    pub fn est_nul(&self) -> bool {
        self.imposes
            .iter()
            .all(|i| i.impot.is_zero() && i.base.is_zero())
            && self.sans_impot.iter().all(|s| s.base.is_zero())
    }

    /// Ces restes moins ceux d'`autre`, code par code (et compte de base) ; `None` si
    /// `autre` porte un code absent d'ici.
    pub fn moins(mut self, autre: &Self) -> Option<Self> {
        for a in &autre.imposes {
            let i = self.imposes.iter_mut().find(|i| i.code_id == a.code_id)?;
            i.impot -= a.impot;
            i.base -= a.base;
        }
        for a in &autre.sans_impot {
            let s = self
                .sans_impot
                .iter_mut()
                .find(|s| (s.code_id, s.compte_id) == (a.code_id, a.compte_id))?;
            s.base -= a.base;
        }
        Some(self)
    }
}

/// Ce que devient la part réglée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Issue {
    /// La part est **reçue** : sa TVA naît (transfert vers le compte de TVA) et
    /// la base d'un code sans impôt se reclasse.
    Encaissee,
    /// La part ne sera **jamais** reçue (escompte, perte sur débiteur) : le
    /// différé s'éteint, rien n'est déclaré (Q-2a-1). Toujours un dernier
    /// règlement.
    Eteinte,
}

impl Issue {
    /// La valeur écrite dans l'audit.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Encaissee => "received",
            Self::Eteinte => "extinguished",
        }
    }
}

/// L'entrée du calcul : les restes d'un côté, le montant réglé, le reste dû
/// avant le règlement, l'issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntreeTransfert {
    pub cote: Cote,
    pub imposes: Vec<ResteImpose>,
    pub sans_impot: Vec<ResteSansImpot>,
    /// Le montant porté au crédit de la créance (au débit de la dette).
    pub regle: Decimal,
    /// Le reste dû de la pièce avant ce règlement.
    pub du_avant: Decimal,
    pub issue: Issue,
}

/// La part d'un code imposé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartImposee {
    pub code_id: i64,
    pub compte_differe_id: i64,
    pub impot: Decimal,
    pub base: Decimal,
}

/// La part d'un code sans impôt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartSansImpot {
    pub code_id: i64,
    pub compte_id: i64,
    pub base: Decimal,
}

/// Le transfert d'un règlement : les parts non nulles, l'issue recopiée de
/// l'entrée (les lignes en dépendent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfert {
    pub issue: Issue,
    pub parts_imposees: Vec<PartImposee>,
    pub parts_sans_impot: Vec<PartSansImpot>,
}

impl Transfert {
    /// `true` si le transfert n'a aucune part (pièce sans reste utile).
    pub fn est_vide(&self) -> bool {
        self.parts_imposees.is_empty() && self.parts_sans_impot.is_empty()
    }
}

/// Le motif d'une incohérence d'un reste (`details.reason` du refus
/// `VAT_DEFERRED_BALANCE_INCONSISTENT`). Les deux derniers sont jugés par le
/// dépôt à la lecture des restes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifIncoherence {
    /// Un reste de sens contraire au côté.
    NegativeRemaining,
    /// Au dernier règlement : de l'impôt sans base.
    TaxWithoutBase,
    /// Au dernier règlement : une base sans impôt.
    BaseWithoutTax,
    /// Deux comptes différés d'un même côté pour un même code (dépôt).
    SeveralDeferredAccounts,
    /// Un reste du côté contraire à la pièce (dépôt ; C-2a-12).
    WrongSide,
    /// Story 87-2a, revue de code P1 (H-1, C-2a-14) — la pièce différée porte un
    /// règlement groupé alors qu'elle a encore un reste (un règlement antérieur au
    /// groupe a été annulé) : les lignes du groupe ne s'attribuent pas à la pièce
    /// (dépôt).
    GroupedSettlement,
}

impl MotifIncoherence {
    /// La valeur de `details.reason`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NegativeRemaining => "negative_remaining",
            Self::TaxWithoutBase => "tax_without_base",
            Self::BaseWithoutTax => "base_without_tax",
            Self::SeveralDeferredAccounts => "several_deferred_accounts",
            Self::WrongSide => "wrong_side",
            Self::GroupedSettlement => "grouped_settlement",
        }
    }
}

/// Ce que [`calculer_transfert`] refuse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IncoherenceDiffere {
    /// Une entrée hors contrat (`regle ≤ 0`, `regle > du_avant`, `Eteinte` qui
    /// n'est pas le dernier règlement) : une erreur de l'appelant, que le dépôt
    /// traduit en `DbError::Invariant`.
    Entree(String),
    /// Le reste d'un code ne permet pas d'écrire un transfert juste (refus de
    /// certitude, C-2a-9).
    Reste {
        code_id: i64,
        impot: Decimal,
        base: Decimal,
        motif: MotifIncoherence,
    },
}

/// Un centime.
const CENTIME: Decimal = dec!(0.01);

/// Un montant ramené à l'**échelle** du centime quand il y tient sans perte
/// (`40` → `40.00`, `2.2300` → `2.23`) : les parts, l'audit et `write_off_vat`
/// s'écrivent ainsi d'une seule forme, quelle que soit l'échelle des lectures
/// (`DECIMAL(19,4)` du grand livre) ou de la division du prorata. Une valeur sous
/// le centime (donnée ancienne) est gardée exacte. La valeur ne change jamais.
pub fn au_centime(x: Decimal) -> Decimal {
    let mut y = x;
    if y.round_dp(2) == y {
        y.rescale(2);
    }
    y
}

/// La part d'un règlement qui n'est pas le dernier : le prorata du reste, bornée
/// à `R − 0.01` (zéro si `R ≤ 0.01`) — un centime au moins reste pour le dernier
/// règlement (C-2a-2).
fn part_bornee(reste: Decimal, regle: Decimal, du_avant: Decimal) -> Decimal {
    if reste <= CENTIME {
        return Decimal::ZERO;
    }
    au_prorata(reste, du_avant, regle).min(reste - CENTIME)
}

/// Calcule le transfert d'un règlement (AC-2 à AC-4).
///
/// - Préconditions : `0 < regle ≤ du_avant` ; `Eteinte` seulement au dernier
///   règlement (`regle == du_avant`) — sinon [`IncoherenceDiffere::Entree`].
/// - Un reste négatif (impôt ou base) → `Reste`, `NegativeRemaining`.
/// - **Dernier règlement** : chaque part vaut le reste exact ; un code imposé à
///   impôt sans base ou à base sans impôt → `Reste`, `TaxWithoutBase` /
///   `BaseWithoutTax`.
/// - **Avant le dernier** : chaque part est [`part_bornee`] ; si la part
///   d'impôt ou la part de base d'un code imposé vaut zéro, les deux valent zéro
///   (la part reste dans le différé).
/// - `Eteinte` : parts imposées seulement (une base sans impôt jamais reçue ne
///   se déclare pas).
/// - Une part nulle n'est pas rendue ; un reste nul ne donne aucune part, sans
///   incohérence (AC-7).
pub fn calculer_transfert(e: &EntreeTransfert) -> Result<Transfert, IncoherenceDiffere> {
    if e.regle <= Decimal::ZERO || e.regle > e.du_avant {
        return Err(IncoherenceDiffere::Entree(format!(
            "transfert : réglé {} hors de ]0, {}]",
            e.regle, e.du_avant
        )));
    }
    let dernier = e.regle == e.du_avant;
    if e.issue == Issue::Eteinte && !dernier {
        return Err(IncoherenceDiffere::Entree(
            "transfert : une extinction est toujours le dernier règlement".into(),
        ));
    }
    let mut parts_imposees = Vec::new();
    for r in &e.imposes {
        let reste = |motif| IncoherenceDiffere::Reste {
            code_id: r.code_id,
            impot: r.impot,
            base: r.base,
            motif,
        };
        if r.impot < Decimal::ZERO || r.base < Decimal::ZERO {
            return Err(reste(MotifIncoherence::NegativeRemaining));
        }
        let (impot, base) = if dernier {
            if !r.impot.is_zero() && r.base.is_zero() {
                return Err(reste(MotifIncoherence::TaxWithoutBase));
            }
            if r.impot.is_zero() && !r.base.is_zero() {
                return Err(reste(MotifIncoherence::BaseWithoutTax));
            }
            (r.impot, r.base)
        } else {
            let impot = part_bornee(r.impot, e.regle, e.du_avant);
            let base = part_bornee(r.base, e.regle, e.du_avant);
            if impot.is_zero() || base.is_zero() {
                (Decimal::ZERO, Decimal::ZERO)
            } else {
                (impot, base)
            }
        };
        if impot.is_zero() && base.is_zero() {
            continue;
        }
        parts_imposees.push(PartImposee {
            code_id: r.code_id,
            compte_differe_id: r.compte_differe_id,
            impot: au_centime(impot),
            base: au_centime(base),
        });
    }
    let mut parts_sans_impot = Vec::new();
    for r in &e.sans_impot {
        if r.base < Decimal::ZERO {
            return Err(IncoherenceDiffere::Reste {
                code_id: r.code_id,
                impot: Decimal::ZERO,
                base: r.base,
                motif: MotifIncoherence::NegativeRemaining,
            });
        }
        if e.issue == Issue::Eteinte {
            continue;
        }
        let base = if dernier {
            r.base
        } else {
            part_bornee(r.base, e.regle, e.du_avant)
        };
        if base.is_zero() {
            continue;
        }
        parts_sans_impot.push(PartSansImpot {
            code_id: r.code_id,
            compte_id: r.compte_id,
            base: au_centime(base),
        });
    }
    Ok(Transfert {
        issue: e.issue,
        parts_imposees,
        parts_sans_impot,
    })
}

#[cfg(test)]
#[path = "vat_transfert_tests.rs"]
mod tests;
