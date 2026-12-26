//! Tests des règles pures du recodage (Story 82-3b, AC-1). Fixtures fictives ;
//! aucun code du jeu suisse n'est nommé.

use super::*;
use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat_codes::{MethodSet, VatCodeKind, VatMethod};
use crate::accounting::vat_lines::{CodeLu, SourceProposition, proposer_code};
use crate::accounting::vat_settings::{
    Inscription, MotifNonAssujetti, ReglageAnnee, VatPeriodicity,
};
use chrono::NaiveDate;
use rust_decimal_macros::dec;

fn base(code_id: i64, group: i16) -> LigneCodee {
    LigneCodee {
        code_id,
        role: VatLineRole::Base,
        group,
    }
}

fn tax(code_id: i64, group: i16) -> LigneCodee {
    LigneCodee {
        code_id,
        role: VatLineRole::Tax,
        group,
    }
}

// --- attribuer_groupes -----------------------------------------------------

#[test]
fn groupes_ecriture_sans_code() {
    assert_eq!(
        attribuer_groupes(&[], &[(10, 7), (11, 7)]).unwrap(),
        vec![(10, 1), (11, 1)],
        "deux lignes neuves du même code partagent leur groupe"
    );
}

#[test]
fn groupes_deux_codes() {
    assert_eq!(
        attribuer_groupes(&[], &[(10, 7), (11, 8), (12, 7)]).unwrap(),
        vec![(10, 1), (11, 2), (12, 1)]
    );
}

#[test]
fn groupes_code_deja_present_en_base() {
    assert_eq!(
        attribuer_groupes(&[base(7, 4)], &[(10, 7), (11, 8)]).unwrap(),
        vec![(10, 4), (11, 1)]
    );
}

#[test]
fn groupes_code_present_dans_deux_groupes_de_bases() {
    assert_eq!(
        attribuer_groupes(&[base(7, 6), base(7, 3)], &[(10, 7)]).unwrap(),
        vec![(10, 3)],
        "le plus petit"
    );
}

#[test]
fn groupes_code_present_en_tax_seule_non_repris() {
    // Le groupe 1 porte une ligne `tax` du code 7 sans base : la ligne neuve
    // ne le rejoint pas (ce serait l'appariement) et saute son numéro.
    assert_eq!(
        attribuer_groupes(&[tax(7, 1)], &[(10, 7)]).unwrap(),
        vec![(10, 2)]
    );
    // Une `tax` d'un autre code occupe aussi son numéro.
    assert_eq!(
        attribuer_groupes(&[tax(9, 1), base(8, 2)], &[(10, 7)]).unwrap(),
        vec![(10, 3)]
    );
}

#[test]
fn groupes_depassement() {
    let pleines: Vec<LigneCodee> = (1..=GROUPE_MAX)
        .map(|g| base(1000 + i64::from(g), g))
        .collect();
    assert_eq!(
        attribuer_groupes(&pleines, &[(10, 7)]),
        Err(DepassementGroupes)
    );
    // Un code déjà en base reprend son groupe même quand tout est pris.
    assert_eq!(
        attribuer_groupes(&pleines, &[(10, 1001)]).unwrap(),
        vec![(10, 1)]
    );
}

// --- raison_d_ecriture -----------------------------------------------------

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn assujetti(method: VatMethod, consideration: VatConsideration) -> StatutTva {
    StatutTva::Assujetti {
        inscription: Inscription {
            id: Some(1),
            du: d(2020, 1, 1),
            au: None,
        },
        reglage: ReglageAnnee {
            year: 2024,
            method,
            periodicity: VatPeriodicity::Quarterly,
            consideration,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    }
}

fn effective() -> StatutTva {
    assujetti(VatMethod::Effective, VatConsideration::Agreed)
}

fn non_assujetti() -> StatutTva {
    StatutTva::NonAssujetti {
        motif: MotifNonAssujetti::HorsInscription,
    }
}

const RIEN: FaitsEcriture = FaitsEcriture {
    porte_une_ligne_codee: false,
    porte_une_ligne_de_compte_de_tva: false,
    porte_une_ligne_de_tva_sans_code: false,
};

#[test]
fn raison_aucune() {
    assert_eq!(raison_d_ecriture(&effective(), &RIEN), None);
    assert_eq!(raison_d_ecriture(&non_assujetti(), &RIEN), None);
}

#[test]
fn raison_recu() {
    let recu = assujetti(VatMethod::Effective, VatConsideration::Received);
    assert_eq!(
        raison_d_ecriture(&recu, &RIEN),
        Some(RaisonSansProposition::ReceivedMode)
    );
    // Reçu et partiellement codée : le reçu d'abord.
    let codee = FaitsEcriture {
        porte_une_ligne_codee: true,
        ..RIEN
    };
    assert_eq!(
        raison_d_ecriture(&recu, &codee),
        Some(RaisonSansProposition::ReceivedMode)
    );
}

#[test]
fn raison_taux_net_avec_ligne_de_tva() {
    let tva = FaitsEcriture {
        porte_une_ligne_de_compte_de_tva: true,
        ..RIEN
    };
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        let s = assujetti(m, VatConsideration::Agreed);
        assert_eq!(
            raison_d_ecriture(&s, &tva),
            Some(RaisonSansProposition::NetRateVatLine),
            "{m:?}"
        );
        assert_eq!(
            raison_d_ecriture(&s, &RIEN),
            None,
            "{m:?} sans ligne de TVA"
        );
    }
    // En effective, une ligne de TVA codée ne retient rien à ce rang.
    assert_eq!(raison_d_ecriture(&effective(), &tva), None);
}

#[test]
fn raison_ligne_de_tva_a_apparier() {
    let f = FaitsEcriture {
        porte_une_ligne_de_compte_de_tva: true,
        porte_une_ligne_de_tva_sans_code: true,
        porte_une_ligne_codee: true,
    };
    assert_eq!(
        raison_d_ecriture(&effective(), &f),
        Some(RaisonSansProposition::VatLineToPair),
        "ligne de TVA sans code et partiellement codée → à apparier"
    );
    // Non assujettie : la raison d'écriture vaut aussi.
    assert_eq!(
        raison_d_ecriture(&non_assujetti(), &f),
        Some(RaisonSansProposition::VatLineToPair)
    );
}

#[test]
fn raison_partiellement_codee() {
    let f = FaitsEcriture {
        porte_une_ligne_codee: true,
        ..RIEN
    };
    assert_eq!(
        raison_d_ecriture(&effective(), &f),
        Some(RaisonSansProposition::EntryPartlyCoded)
    );
}

// --- classer_candidate -----------------------------------------------------

fn code(methods: MethodSet, active: bool, cat: Option<&str>) -> CodeLu {
    CodeLu {
        kind: VatCodeKind::Sale,
        jurisdiction: Juridiction::CH,
        rate_category: cat.map(str::to_string),
        methods,
        active,
        deductible_pct: dec!(100),
        form_box: None,
        reverse_charge: false,
    }
}

fn classer(defaut: Option<(i64, &CodeLu)>, statut: &StatutTva) -> Option<RaisonSansProposition> {
    let entree = EntreeProposition {
        saisi: None,
        article: None,
        equivalences_article: &[],
        defaut,
        equivalences: &[],
        acquisitions: &[],
        statut,
        genre_de_document: None,
        codes_a_activite: &[],
    };
    let p = proposer_code(entree);
    classer_candidate(&entree, &p)
}

#[test]
fn candidate_proposee() {
    let c = code(MethodSet::ALL, true, Some("normal"));
    assert_eq!(classer(Some((5, &c)), &effective()), None);
    let entree = EntreeProposition {
        saisi: None,
        article: None,
        equivalences_article: &[],
        defaut: Some((5, &c)),
        equivalences: &[],
        acquisitions: &[],
        statut: &effective(),
        genre_de_document: None,
        codes_a_activite: &[],
    };
    assert_eq!(
        proposer_code(entree).source,
        Some(SourceProposition::Compte)
    );
}

#[test]
fn candidate_sans_defaut() {
    assert_eq!(
        classer(None, &effective()),
        Some(RaisonSansProposition::NoDefault)
    );
    assert_eq!(
        classer(None, &non_assujetti()),
        Some(RaisonSansProposition::NoDefault),
        "sans défaut d'abord"
    );
}

#[test]
fn candidate_non_assujettie() {
    // Un défaut imposable à une date non assujettie.
    let c = code(MethodSet::ALL, true, Some("normal"));
    assert_eq!(
        classer(Some((5, &c)), &non_assujetti()),
        Some(RaisonSansProposition::NotAssessed)
    );
    // Non assujettie, défaut inactif : `NotAssessed`, non `DefaultNotValid`.
    let inactif = code(MethodSet::ALL, false, None);
    assert_eq!(
        classer(Some((5, &inactif)), &non_assujetti()),
        Some(RaisonSansProposition::NotAssessed)
    );
}

#[test]
fn candidate_defaut_non_valide() {
    let inactif = code(MethodSet::ALL, false, Some("normal"));
    assert_eq!(
        classer(Some((5, &inactif)), &effective()),
        Some(RaisonSansProposition::DefaultNotValid)
    );
    let tdfn_seul = code(
        MethodSet {
            effective: false,
            net_tax_rate: true,
            flat_rate: false,
        },
        true,
        Some("normal"),
    );
    assert_eq!(
        classer(Some((5, &tdfn_seul)), &effective()),
        Some(RaisonSansProposition::DefaultNotValid)
    );
}

#[test]
fn raisons_json() {
    let codes: Vec<&str> = RaisonSansProposition::ALL
        .iter()
        .map(|r| r.as_str())
        .collect();
    assert_eq!(
        codes,
        [
            "NO_DEFAULT",
            "NOT_ASSESSED",
            "DEFAULT_NOT_VALID",
            "RECEIVED_MODE",
            "NET_RATE_VAT_LINE",
            "VAT_LINE_TO_PAIR",
            "ENTRY_PARTLY_CODED",
        ]
    );
}
