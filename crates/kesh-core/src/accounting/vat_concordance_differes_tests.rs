//! Tests de la Story 87-3a (AC-13) — bloc des comptes différés.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::vat_mode_transition::{GenrePiece, PieceTransition};
use crate::accounting::vat_transfert::Cote;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

const AS_OF: fn() -> NaiveDate = || d(2027, 3, 31);
const DIFF: i64 = 2201;

fn compte() -> CompteDiffere {
    CompteDiffere {
        id: DIFF,
        number: "2201".into(),
        name: "TVA due différée".into(),
        cote: Cote::Vente,
    }
}

fn ligne(line_id: i64, entry_id: i64, montant: Decimal) -> LigneDiffereeLue {
    LigneDiffereeLue {
        line_id,
        entry_id,
        account_id: DIFF,
        montant,
    }
}

fn ecriture(date: NaiveDate) -> EcritureLue {
    EcritureLue {
        date,
        reverses: None,
        reversed_on: None,
    }
}

fn unite(id: i64, ouverte: bool) -> Unite {
    Unite {
        pieces: vec![PieceTransition {
            genre: GenrePiece::Facture,
            id,
        }],
        ouverte,
    }
}

struct Jeu {
    lignes: Vec<LigneDiffereeLue>,
    ecritures: BTreeMap<i64, EcritureLue>,
    attribution: BTreeMap<i64, usize>,
    unites: Vec<Unite>,
    differe_sans_objet: bool,
}

impl Jeu {
    fn new() -> Self {
        Self {
            lignes: vec![],
            ecritures: BTreeMap::new(),
            attribution: BTreeMap::new(),
            unites: vec![],
            differe_sans_objet: false,
        }
    }
    fn calcul(&self) -> Result<ConcordanceDifferes, InvariantConcordance> {
        concorder_les_differes(&EntreeDifferes {
            as_of: AS_OF(),
            comptes: vec![compte()],
            lignes: self.lignes.clone(),
            ecritures: self.ecritures.clone(),
            attribution: self.attribution.clone(),
            unites: self.unites.clone(),
            differe_sans_objet: self.differe_sans_objet,
        })
    }
}

/// Une vente différée (81) réglée à moitié (transfert 40,50) : ouverte,
/// équilibrée.
fn vente_ouverte() -> Jeu {
    let mut j = Jeu::new();
    j.unites.push(unite(1, true));
    j.lignes.push(ligne(1, 10, dec!(81.00)));
    j.lignes.push(ligne(2, 11, dec!(-40.50)));
    for e in [10, 11] {
        j.ecritures.insert(e, ecriture(d(2027, 1, 10)));
        j.attribution.insert(e, 0);
    }
    j
}

#[test]
fn equilibre() {
    let c = vente_ouverte().calcul().unwrap();
    assert_eq!(c.status, StatutDifferes::Balanced);
    assert_eq!(c.accounts[0].balance, dec!(40.50));
    assert_eq!(c.accounts[0].open_pieces, dec!(40.50));
    assert_eq!(c.accounts[0].difference, dec!(0.00));
    assert!(c.discrepancies.is_empty());
}

/// Story 87-6a1 (revue P1, M-3) — la même pièce ouverte dans une année au
/// convenu après sa transition : son reste n'est plus une pièce ouverte, c'est
/// l'écart `remaining_after_transition` (40,50, la pièce nommée), et l'invariant
/// tient. Mutation : sans la branche, le bloc reste `balanced`.
#[test]
fn reste_apres_la_transition_vers_le_convenu() {
    let mut j = vente_ouverte();
    j.differe_sans_objet = true;
    let c = j.calcul().unwrap();
    assert_eq!(c.status, StatutDifferes::Discrepancies);
    assert_eq!(c.accounts[0].open_pieces, dec!(0.00));
    assert_eq!(c.accounts[0].difference, dec!(40.50));
    assert_eq!(c.discrepancies.len(), 1);
    assert_eq!(
        c.discrepancies[0].kind,
        GenreEcartDiffere::RemainingAfterTransition
    );
    assert_eq!(c.discrepancies[0].amount, dec!(40.50));
    assert_eq!(c.discrepancies[0].pieces.as_ref().map(Vec::len), Some(1));
    assert_eq!(
        serde_json::to_value(c.discrepancies[0].kind).unwrap(),
        serde_json::json!("remaining_after_transition")
    );
}

#[test]
fn ligne_non_attribuee() {
    let mut j = vente_ouverte();
    j.lignes.push(ligne(3, 20, dec!(5.00)));
    j.ecritures.insert(20, ecriture(d(2027, 2, 1)));
    let c = j.calcul().unwrap();
    assert_eq!(c.status, StatutDifferes::Discrepancies);
    assert_eq!(c.discrepancies.len(), 1);
    assert_eq!(c.discrepancies[0].kind, GenreEcartDiffere::UnattributedLine);
    assert_eq!(c.discrepancies[0].line_id, Some(3));
    assert_eq!(c.accounts[0].difference, dec!(5.00));
}

#[test]
fn piece_soldee_a_reste() {
    let mut j = vente_ouverte();
    j.unites[0].ouverte = false;
    let c = j.calcul().unwrap();
    assert_eq!(c.discrepancies.len(), 1);
    assert_eq!(
        c.discrepancies[0].kind,
        GenreEcartDiffere::ClosedPieceRemaining
    );
    assert_eq!(c.discrepancies[0].amount, dec!(40.50));
    assert_eq!(c.accounts[0].open_pieces, dec!(0.00));
}

/// La partie négative d'un reste n'entre pas dans `openPieces` : l'invariant
/// tient (M10).
#[test]
fn reste_negatif() {
    let mut j = vente_ouverte();
    j.lignes.push(ligne(4, 11, dec!(-60.00)));
    let c = j.calcul().unwrap();
    assert_eq!(c.discrepancies.len(), 1);
    assert_eq!(
        c.discrepancies[0].kind,
        GenreEcartDiffere::NegativeRemaining
    );
    assert_eq!(c.discrepancies[0].amount, dec!(-19.50));
    assert_eq!(c.accounts[0].open_pieces, dec!(0.00));
    assert_eq!(c.accounts[0].difference, dec!(-19.50));
}

/// Un règlement contre-passé après `asOf` (M6).
#[test]
fn contre_passe_apres_la_date() {
    let mut j = vente_ouverte();
    j.lignes.push(ligne(5, 30, dec!(-10.00)));
    j.ecritures.insert(
        30,
        EcritureLue {
            date: d(2027, 3, 1),
            reverses: None,
            reversed_on: Some(d(2027, 4, 15)),
        },
    );
    let c = j.calcul().unwrap();
    assert_eq!(c.discrepancies.len(), 1);
    assert_eq!(
        c.discrepancies[0].kind,
        GenreEcartDiffere::ReversedAfterDate
    );
    assert_eq!(c.discrepancies[0].amount, dec!(-10.00));
}

/// Une paire écriture / contre-passation sans pièce, toutes deux au plus
/// `asOf`, s'annule.
#[test]
fn paire_sans_piece_annulee() {
    let mut j = vente_ouverte();
    j.lignes.push(ligne(6, 40, dec!(-10.00)));
    j.lignes.push(ligne(7, 41, dec!(10.00)));
    j.ecritures.insert(
        40,
        EcritureLue {
            date: d(2027, 2, 1),
            reverses: None,
            reversed_on: Some(d(2027, 2, 5)),
        },
    );
    j.ecritures.insert(
        41,
        EcritureLue {
            date: d(2027, 2, 5),
            reverses: Some(40),
            reversed_on: None,
        },
    );
    let c = j.calcul().unwrap();
    assert_eq!(c.status, StatutDifferes::Balanced, "{c:?}");
}

#[test]
fn compte_sans_ligne() {
    let j = Jeu::new();
    let c = j.calcul().unwrap();
    assert_eq!(c.status, StatutDifferes::Balanced);
    assert_eq!(c.accounts[0].balance, dec!(0.00));
}

/// La sérialisation suit le contrat (camelCase, genres en snake_case).
#[test]
fn forme_json() {
    let mut j = vente_ouverte();
    j.lignes.push(ligne(3, 20, dec!(5.00)));
    j.ecritures.insert(20, ecriture(d(2027, 2, 1)));
    let v = serde_json::to_value(j.calcul().unwrap()).unwrap();
    assert_eq!(v["asOf"], "2027-03-31");
    assert_eq!(v["status"], "discrepancies");
    assert_eq!(v["accounts"][0]["openPieces"], "40.50");
    assert_eq!(v["discrepancies"][0]["kind"], "unattributed_line");
    assert_eq!(v["discrepancies"][0]["lineId"], 3);
}
