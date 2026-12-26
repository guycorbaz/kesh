//! Story 87-3a (AC-13) — le bloc **`deferredAccounts`** de la concordance d'une
//! période : le solde des comptes de TVA différée (rôles `VatPayableDeferred`,
//! `VatRecoverableDeferred`) rapproché des pièces ouvertes, en logique pure
//! (réexporté par [`super`], `vat_concordance::concorder_les_differes`).
//!
//! **Nature du rapprochement** (C-3a-14) : **structurelle** — chaque ligne d'un
//! compte différé s'explique par une pièce (ou une unité de pièces qui partagent
//! une écriture de règlement), une transition ou un règlement ; toute unité
//! soldée a un reste nul ; aucun reste n'est de sens contraire. Le bloc ne
//! recalcule pas la TVA différée attendue d'une pièce depuis son reste dû (angle
//! mort A-8 : le prorata `du / ttc` ne rend pas, à l'arrondi près, ce qu'ont écrit
//! des règlements au centime).
//!
//! **Invariant exact** : par compte, `difference = balance − openPieces = Σ
//! amount` des écarts du compte ; rompu, c'est un bug
//! ([`InvariantConcordance::DiffereNonExplique`]), jamais un écart.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;

use super::InvariantConcordance;
use crate::accounting::vat_mode_transition::PieceTransition;
use crate::accounting::vat_transfert::Cote;

/// Un compte différé de la société.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompteDiffere {
    pub id: i64,
    pub number: String,
    pub name: String,
    /// `Vente` (`VatPayableDeferred`, solde créditeur) ou `Achat`
    /// (`VatRecoverableDeferred`, débiteur).
    pub cote: Cote,
}

/// Une ligne d'un compte différé datée au plus `asOf`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneDiffereeLue {
    pub line_id: i64,
    pub entry_id: i64,
    pub account_id: i64,
    /// Le montant, positif dans le sens du compte (vente : crédit − débit).
    pub montant: Decimal,
}

/// Une écriture lue : date et lien de contre-passation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EcritureLue {
    pub date: NaiveDate,
    /// L'écriture qu'elle contre-passe.
    pub reverses: Option<i64>,
    /// La date de l'écriture qui la contre-passe, s'il y en a une.
    pub reversed_on: Option<NaiveDate>,
}

/// Une unité : une pièce, ou les pièces qui partagent une écriture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unite {
    pub pieces: Vec<PieceTransition>,
    /// Reste dû à `asOf` positif (règlements datés au plus `asOf`).
    pub ouverte: bool,
}

/// L'entrée du calcul (lue par `kesh-db`, dans l'instantané de la concordance).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntreeDifferes {
    pub as_of: NaiveDate,
    pub comptes: Vec<CompteDiffere>,
    pub lignes: Vec<LigneDiffereeLue>,
    pub ecritures: BTreeMap<i64, EcritureLue>,
    /// L'unité de chaque écriture attribuée (pièce ou transition).
    pub attribution: BTreeMap<i64, usize>,
    pub unites: Vec<Unite>,
    /// Story 87-6a1 (revue P1, M-3) — `asOf` tombe dans une année en
    /// contre-prestations **convenues** dont la transition reçu → convenu est
    /// passée (ou n'est pas due) : aucune pièce ouverte n'y devrait plus porter de
    /// différé ; un reste positif y est l'écart `remaining_after_transition`, et
    /// non une pièce ouverte. `false` sinon (année en reçu, ou transition encore à
    /// passer).
    pub differe_sans_objet: bool,
}

/// Le genre d'un écart du bloc (liste fermée).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GenreEcartDiffere {
    /// Ligne d'une écriture d'aucune pièce ni transition.
    UnattributedLine,
    /// Unité soldée à `asOf` dont le reste n'est pas nul.
    ClosedPieceRemaining,
    /// Unité ouverte dont un reste est de sens contraire (la partie négative).
    NegativeRemaining,
    /// Écriture dont la contre-passation est postérieure à `asOf`.
    ReversedAfterDate,
    /// Story 87-6a1 (revue P1, M-3) — unité ouverte dont le reste est positif
    /// dans une année au convenu après sa transition
    /// ([`EntreeDifferes::differe_sans_objet`]) : TVA remise au différé après la
    /// transition (un encaissement d'avant elle annulé après, une pièce validée
    /// après elle à une date de l'année en reçu), que le décompte ne compte
    /// qu'au règlement de la pièce (le règlement suivant, à sa période).
    RemainingAfterTransition,
}

/// Une pièce nommée par un écart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PieceNommee {
    pub kind: &'static str,
    pub id: i64,
    /// Story 87-3b (revue P1, M-1) — le numéro de la pièce, posé par la lecture
    /// (`kesh_db::repositories::vat_mode_transitions::nommer_les_ecarts_in`) après
    /// le calcul ; absent si la pièce
    /// n'en a pas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Un écart du bloc.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcartDiffere {
    pub kind: GenreEcartDiffere,
    pub account_id: i64,
    /// Signé comme le solde du compte.
    pub amount: Decimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_id: Option<i64>,
    /// Story 87-3b (revue P1, M-1) — le numéro de l'écriture `entry_id` et le nom
    /// de son exercice (le numéro repart à 1 à chaque exercice), posés par
    /// `nommer_les_ecarts_in` (`kesh-db`) après le calcul.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_number: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fiscal_year_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pieces: Option<Vec<PieceNommee>>,
}

/// Un compte différé rapproché.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompteDiffereRapproche {
    pub account_id: i64,
    pub number: String,
    pub name: String,
    pub balance: Decimal,
    pub open_pieces: Decimal,
    pub difference: Decimal,
}

/// Le statut propre au bloc (C-3a-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StatutDifferes {
    Balanced,
    Discrepancies,
}

/// Le bloc `deferredAccounts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConcordanceDifferes {
    pub as_of: NaiveDate,
    pub status: StatutDifferes,
    pub accounts: Vec<CompteDiffereRapproche>,
    pub discrepancies: Vec<EcartDiffere>,
}

/// Un montant au centime d'échelle stable (même règle que les restes).
fn net(x: Decimal) -> Decimal {
    crate::accounting::vat_transfert::au_centime(x.normalize())
}

/// Le bloc `deferredAccounts` (AC-13).
pub fn concorder_les_differes(
    e: &EntreeDifferes,
) -> Result<ConcordanceDifferes, InvariantConcordance> {
    let comptes: BTreeSet<i64> = e.comptes.iter().map(|c| c.id).collect();
    let mut balance: BTreeMap<i64, Decimal> = BTreeMap::new();
    let mut ouverts: BTreeMap<i64, Decimal> = BTreeMap::new();
    let mut ecarts: Vec<EcartDiffere> = Vec::new();
    // Restes des unités, par (unité, compte) ; lignes non attribuées, par
    // écriture.
    let mut restes: BTreeMap<(usize, i64), Decimal> = BTreeMap::new();
    let mut non_attribuees: BTreeMap<i64, Vec<&LigneDiffereeLue>> = BTreeMap::new();
    for l in &e.lignes {
        if !comptes.contains(&l.account_id) {
            continue;
        }
        *balance.entry(l.account_id).or_default() += l.montant;
        match e.attribution.get(&l.entry_id) {
            Some(u) => *restes.entry((*u, l.account_id)).or_default() += l.montant,
            None => non_attribuees.entry(l.entry_id).or_default().push(l),
        }
    }
    let nommer = |u: usize| -> Option<Vec<PieceNommee>> {
        e.unites.get(u).map(|u| {
            u.pieces
                .iter()
                .map(|p| PieceNommee {
                    kind: p.genre.as_str(),
                    id: p.id,
                    label: None,
                })
                .collect()
        })
    };
    for ((u, compte), reste) in &restes {
        let reste = net(*reste);
        let ouverte = e.unites.get(*u).is_some_and(|x| x.ouverte);
        if ouverte {
            if reste > Decimal::ZERO && e.differe_sans_objet {
                ecarts.push(EcartDiffere {
                    kind: GenreEcartDiffere::RemainingAfterTransition,
                    account_id: *compte,
                    amount: reste,
                    entry_id: None,
                    entry_number: None,
                    fiscal_year_name: None,
                    line_id: None,
                    pieces: nommer(*u),
                });
            } else if reste > Decimal::ZERO {
                *ouverts.entry(*compte).or_default() += reste;
            } else if reste < Decimal::ZERO {
                ecarts.push(EcartDiffere {
                    kind: GenreEcartDiffere::NegativeRemaining,
                    account_id: *compte,
                    amount: reste,
                    entry_id: None,
                    entry_number: None,
                    fiscal_year_name: None,
                    line_id: None,
                    pieces: nommer(*u),
                });
            }
        } else if !reste.is_zero() {
            ecarts.push(EcartDiffere {
                kind: GenreEcartDiffere::ClosedPieceRemaining,
                account_id: *compte,
                amount: reste,
                entry_id: None,
                entry_number: None,
                fiscal_year_name: None,
                line_id: None,
                pieces: nommer(*u),
            });
        }
    }
    // Les écritures sans pièce : une paire écriture / contre-passation, toutes
    // deux sans pièce et au plus `asOf`, s'annule (son reste net par compte, s'il
    // n'est pas nul, reste un écart) ; une écriture contre-passée après `asOf`
    // est `reversed_after_date` ; les autres lignes sont `unattributed_line`.
    let mut vues: BTreeSet<i64> = BTreeSet::new();
    for (entry, lignes) in &non_attribuees {
        if vues.contains(entry) {
            continue;
        }
        let info = e.ecritures.get(entry);
        let partenaire = info.and_then(|i| i.reverses).or_else(|| {
            e.ecritures
                .iter()
                .find(|(_, x)| x.reverses == Some(*entry))
                .map(|(id, _)| *id)
        });
        if let Some(p) = partenaire.filter(|p| non_attribuees.contains_key(p)) {
            vues.insert(*entry);
            vues.insert(p);
            let mut par_compte: BTreeMap<i64, Decimal> = BTreeMap::new();
            for l in lignes.iter().chain(non_attribuees[&p].iter()) {
                *par_compte.entry(l.account_id).or_default() += l.montant;
            }
            for (compte, reste) in par_compte {
                let reste = net(reste);
                if !reste.is_zero() {
                    ecarts.push(EcartDiffere {
                        kind: GenreEcartDiffere::UnattributedLine,
                        account_id: compte,
                        amount: reste,
                        entry_id: Some((*entry).min(p)),
                        entry_number: None,
                        fiscal_year_name: None,
                        line_id: None,
                        pieces: None,
                    });
                }
            }
            continue;
        }
        let apres = info
            .and_then(|i| i.reversed_on)
            .is_some_and(|d| d > e.as_of);
        for l in lignes {
            ecarts.push(EcartDiffere {
                kind: if apres {
                    GenreEcartDiffere::ReversedAfterDate
                } else {
                    GenreEcartDiffere::UnattributedLine
                },
                account_id: l.account_id,
                amount: net(l.montant),
                entry_id: Some(l.entry_id),
                entry_number: None,
                fiscal_year_name: None,
                line_id: Some(l.line_id),
                pieces: None,
            });
        }
    }
    let mut accounts = Vec::with_capacity(e.comptes.len());
    for c in &e.comptes {
        let b = net(balance.get(&c.id).copied().unwrap_or_default());
        let o = net(ouverts.get(&c.id).copied().unwrap_or_default());
        let d = net(b - o);
        let somme: Decimal = ecarts
            .iter()
            .filter(|x| x.account_id == c.id)
            .map(|x| x.amount)
            .sum();
        if net(somme) != d {
            return Err(InvariantConcordance::DiffereNonExplique {
                account_id: c.id,
                difference: d,
                ecarts: net(somme),
            });
        }
        accounts.push(CompteDiffereRapproche {
            account_id: c.id,
            number: c.number.clone(),
            name: c.name.clone(),
            balance: b,
            open_pieces: o,
            difference: d,
        });
    }
    let status = if ecarts.is_empty() && accounts.iter().all(|a| a.difference.is_zero()) {
        StatutDifferes::Balanced
    } else {
        StatutDifferes::Discrepancies
    };
    Ok(ConcordanceDifferes {
        as_of: e.as_of,
        status,
        accounts,
        discrepancies: ecarts,
    })
}
