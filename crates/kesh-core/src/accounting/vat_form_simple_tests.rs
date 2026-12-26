//! Tests du formulaire en **méthode simple** (TDFN ; Story 86-5a1, AC-2 à
//! AC-13) : un test par case de la table du § « Le modèle », point 3, l'exemple
//! chiffré complet, les avertissements de taux net, et les propriétés AC-5 et
//! AC-7 sur le générateur TDFN. Fixtures fictives (taux nets synthétiques) ;
//! codes construits par genre, chiffre, catégorie, activité et juridiction,
//! jamais par nom.

use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat_form_generateur::{
    activites_de_fixture, code_d_activite, code_de_fixture, historique_suisse, ligne_de_fixture,
    reglage_effectif, reglage_tdfn, taux_des_lignes, taux_nets_de_fixture, tirer_entree,
    tirer_entree_tdfn,
};

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Le jour des lignes de fixture, au premier semestre 2026.
fn jour() -> NaiveDate {
    d(2026, 3, 10)
}

// Codes de fixture (identifiants) : activités 1 à 5 (cf. le générateur).
const VENTE_A1: i64 = 101;
const VENTE_A2: i64 = 102;
const VENTE_A3: i64 = 103;
const VENTE_A4: i64 = 104;
const VENTE_A5: i64 = 105;
const EXPORT: i64 = 2;
const ACQUISITION: i64 = 3;
const CORRECTION_415: i64 = 4;
const DON: i64 = 5;
const ACHAT: i64 = 6;
const VENTE_IMPOSABLE: i64 = 7;
const OPTION: i64 = 8;
const DIMINUTION: i64 = 9;
const CORRECTION_410: i64 = 10;
const CORRECTION_420: i64 = 11;
const CORRECTION_SANS: i64 = 12;
const SUBVENTION: i64 = 13;
const HORS_CHAMP_SANS: i64 = 14;
const VENTE_AUTRE_CHIFFRE: i64 = 15;
/// Cas négatif volontaire : un code d'activité valide en méthode effective, que
/// la règle de 86-1a interdit à l'écriture (défense du calcul seulement).
const ACTIVITE_EFFECTIVE: i64 = 16;

fn codes() -> Vec<CodeDuFormulaire> {
    use VatCodeKind::*;
    let ch = Juridiction::CH;
    let mut effectif = code_d_activite(ACTIVITE_EFFECTIVE, 1, "normal");
    effectif.lu.methods = crate::accounting::vat_codes::MethodSet::EFFECTIVE;
    vec![
        code_d_activite(VENTE_A1, 1, "normal"),
        code_d_activite(VENTE_A2, 2, "normal"),
        code_d_activite(VENTE_A3, 3, "normal"),
        code_d_activite(VENTE_A4, 4, "normal"),
        code_d_activite(VENTE_A5, 5, "normal"),
        code_de_fixture(EXPORT, Sale, Some(CHIFFRE_EXONEREES), None, ch),
        code_de_fixture(ACQUISITION, Acquisition, None, Some("normal"), ch),
        code_de_fixture(
            CORRECTION_415,
            Correction,
            Some(CHIFFRE_CORRECTION_PREALABLE),
            Some("normal"),
            ch,
        ),
        code_de_fixture(DON, Outside, Some(CHIFFRE_AUTRES_FONDS), None, ch),
        code_de_fixture(
            ACHAT,
            Purchase,
            Some(CHIFFRE_PREALABLE_CHARGES),
            Some("normal"),
            ch,
        ),
        code_de_fixture(VENTE_IMPOSABLE, Sale, None, Some("normal"), ch),
        code_de_fixture(OPTION, Sale, Some(CHIFFRE_OPTION), Some("normal"), ch),
        code_de_fixture(
            DIMINUTION,
            Sale,
            Some(CHIFFRE_DIMINUTIONS),
            Some("normal"),
            ch,
        ),
        code_de_fixture(
            CORRECTION_410,
            Correction,
            Some(CHIFFRE_DEGREVEMENT_ULTERIEUR),
            Some("normal"),
            ch,
        ),
        code_de_fixture(
            CORRECTION_420,
            Correction,
            Some(CHIFFRE_REDUCTION_DEDUCTION),
            None,
            ch,
        ),
        code_de_fixture(CORRECTION_SANS, Correction, None, None, ch),
        code_de_fixture(SUBVENTION, Outside, Some(CHIFFRE_SUBVENTIONS), None, ch),
        code_de_fixture(HORS_CHAMP_SANS, Outside, None, None, ch),
        code_de_fixture(
            VENTE_AUTRE_CHIFFRE,
            Sale,
            Some(CHIFFRE_AUTRES_FONDS),
            None,
            ch,
        ),
        effectif,
    ]
}

/// Une ligne de base (son propre groupe, sa propre écriture).
fn base(id: i64, code: i64, debit: Decimal, credit: Decimal) -> LigneCodeeLue {
    ligne_de_fixture(id, id, jour(), code, VatLineRole::Base, 1, debit, credit)
}

/// Une vente au crédit.
fn vente(id: i64, code: i64, montant: Decimal) -> LigneCodeeLue {
    base(id, code, Decimal::ZERO, montant)
}

/// Une ligne au débit.
fn debit(id: i64, code: i64, montant: Decimal) -> LigneCodeeLue {
    base(id, code, montant, Decimal::ZERO)
}

/// L'entrée d'une période TDFN (premier semestre 2026) : activités et taux nets
/// de fixture (6,2 % et 0,6 % pour les activités 1 et 2).
fn entree_tdfn(lignes: Vec<LigneCodeeLue>) -> EntreeFormulaire {
    entree_avec(reglage_tdfn(2026), lignes)
}

fn entree_avec(reglage: ReglageAnnee, lignes: Vec<LigneCodeeLue>) -> EntreeFormulaire {
    let codes: HashMap<i64, CodeDuFormulaire> = codes().into_iter().map(|c| (c.id, c)).collect();
    let taux = taux_des_lignes(&lignes, &codes);
    let year = reglage.year;
    EntreeFormulaire {
        reglage,
        periode: PeriodeCalendaire {
            numero: 1,
            du: d(year, 1, 1),
            au: d(year, 6, 30),
        },
        inscriptions: vec![Inscription {
            id: None,
            du: d(2010, 1, 1),
            au: None,
        }],
        lignes,
        codes,
        taux,
        historique_des_taux: historique_suisse(),
        aujourd_hui: d(year, 12, 1),
        activites: activites_de_fixture(),
        taux_nets: taux_nets_de_fixture(year),
    }
}

fn ch(f: &FormulaireTva, b: u16) -> Decimal {
    f.chiffre(b)
        .unwrap_or_else(|| panic!("chiffre {b} absent de figures"))
}

fn avert(f: &FormulaireTva, code: CodeAvertissementFormulaire) -> Vec<&AvertissementFormulaire> {
    f.warnings.iter().filter(|w| w.code == code).collect()
}

fn ligne(f: &FormulaireTva, id: i64) -> &LigneDuFormulaire {
    f.lines.iter().find(|l| l.line_id == id).unwrap()
}

fn activites(f: &FormulaireTva) -> &[LigneParActivite] {
    f.supplies_per_activity
        .as_deref()
        .expect("suppliesPerActivity en méthode simple")
}

/// Le seul avertissement d'une ligne, et son caractère bloquant.
fn seul_avertissement(f: &FormulaireTva, id: i64) -> (CodeAvertissementFormulaire, bool) {
    let v: Vec<_> = f
        .warnings
        .iter()
        .filter(|w| w.line_id == Some(id))
        .collect();
    assert_eq!(v.len(), 1, "{:?}", f.warnings);
    (v[0].code, v[0].blocking)
}

// ---------------------------------------------------------------------------
// AC-2, AC-3, AC-4 — motif, chiffres et variante de la méthode
// ---------------------------------------------------------------------------

#[test]
fn la_tdfn_est_servie_le_taux_forfaitaire_ne_l_est_pas() {
    let p = periode(2026, VatPeriodicity::HalfYearly, 1).unwrap();
    let insc = [Inscription {
        id: None,
        du: d(2010, 1, 1),
        au: None,
    }];
    assert_eq!(
        motif_d_indisponibilite(&reglage_effectif(2026), &p, &insc),
        None
    );
    assert_eq!(
        motif_d_indisponibilite(&reglage_tdfn(2026), &p, &insc),
        None
    );
    let recu = ReglageAnnee {
        consideration: VatConsideration::Received,
        ..reglage_tdfn(2026)
    };
    assert_eq!(
        motif_d_indisponibilite(&recu, &p, &insc),
        Some(MotifFormulaireIndisponible::ConsiderationNotServed)
    );
    for consideration in [VatConsideration::Agreed, VatConsideration::Received] {
        let forfait = ReglageAnnee {
            method: VatMethod::FlatRate,
            consideration,
            ..reglage_tdfn(2026)
        };
        assert_eq!(
            motif_d_indisponibilite(&forfait, &p, &insc),
            Some(MotifFormulaireIndisponible::MethodNotServed)
        );
    }
}

#[test]
fn chiffres_de_chaque_methode() {
    assert_eq!(
        chiffres_de_la_methode(VatMethod::Effective),
        &CHIFFRES_DU_FORMULAIRE
    );
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        assert_eq!(chiffres_de_la_methode(m), &CHIFFRES_DU_FORMULAIRE_SIMPLE);
    }
    // Chaque chiffre simple appartient à la liste effective, dans le même ordre.
    let positions: Vec<usize> = CHIFFRES_DU_FORMULAIRE_SIMPLE
        .iter()
        .map(|b| {
            CHIFFRES_DU_FORMULAIRE
                .iter()
                .position(|x| x == b)
                .unwrap_or_else(|| panic!("{b} hors de la liste effective"))
        })
        .collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]));
    assert!(CHIFFRES_DU_FORMULAIRE_SIMPLE.contains(&CHIFFRE_OPTION));
    for b in [
        CHIFFRE_PREALABLE_CHARGES,
        CHIFFRE_PREALABLE_INVESTISSEMENTS,
        CHIFFRE_DEGREVEMENT_ULTERIEUR,
        CHIFFRE_REDUCTION_DEDUCTION,
    ] {
        assert!(!CHIFFRES_DU_FORMULAIRE_SIMPLE.contains(&b), "{b}");
    }
    assert!(!CHIFFRES_DU_FORMULAIRE_SIMPLE.contains(&CHIFFRE_PAR_ACTIVITE));
}

#[test]
fn variante_de_chaque_methode() {
    assert_eq!(variante_simple(VatMethod::Effective), None);
    assert_eq!(
        variante_simple(VatMethod::NetTaxRate),
        Some(kesh_vat::SimpleVariant::NetTaxRate)
    );
    assert_eq!(
        variante_simple(VatMethod::FlatRate),
        Some(kesh_vat::SimpleVariant::FlatTaxRate)
    );
}

// ---------------------------------------------------------------------------
// L'exemple chiffré complet (Tests prescrits ; recalculé à la main au Change Log)
// ---------------------------------------------------------------------------

fn lignes_de_l_exemple() -> Vec<LigneCodeeLue> {
    vec![
        vente(1, VENTE_A1, dec!(10000.00)),
        vente(2, VENTE_A2, dec!(2500.00)),
        debit(3, VENTE_A1, dec!(500.00)),
        vente(4, EXPORT, dec!(1000.00)),
        debit(5, ACQUISITION, dec!(2000.00)),
        debit(6, CORRECTION_415, dec!(120.00)),
        vente(7, DON, dec!(300.00)),
    ]
}

#[test]
fn exemple_chiffre_complet() {
    let f = calculer_formulaire(&entree_tdfn(lignes_de_l_exemple()));
    assert!(f.warnings.is_empty(), "{:?}", f.warnings);
    assert_eq!(
        f.figures.iter().map(|m| m.chiffre).collect::<Vec<_>>(),
        CHIFFRES_DU_FORMULAIRE_SIMPLE
    );
    assert_eq!(ch(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(13500.00));
    assert_eq!(ch(&f, CHIFFRE_OPTION), dec!(0));
    assert_eq!(ch(&f, CHIFFRE_EXONEREES), dec!(1000.00));
    assert_eq!(ch(&f, CHIFFRE_DIMINUTIONS), dec!(500.00));
    assert_eq!(ch(&f, CHIFFRE_DEDUCTIONS), dec!(1500.00));
    assert_eq!(ch(&f, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE), dec!(12000.00));
    assert_eq!(ch(&f, CHIFFRE_CORRECTION_PREALABLE), dec!(120.00));
    assert_eq!(ch(&f, CHIFFRE_IMPOT_DU), dec!(886.00));
    assert_eq!(ch(&f, CHIFFRE_AVOIR), dec!(0));
    assert_eq!(ch(&f, CHIFFRE_AUTRES_FONDS), dec!(300.00));
    // M14 : aucune contribution d'activité dans `supplies_per_rate`.
    assert!(f.supplies_per_rate.is_empty());
    let a = activites(&f);
    assert_eq!(a.len(), 2);
    assert_eq!(
        (
            a[0].chiffre,
            a[0].activity_id,
            a[0].activity_number.as_str(),
            a[0].rate,
            a[0].own_rate,
            a[0].base,
            a[0].tax
        ),
        (
            CHIFFRE_PAR_ACTIVITE,
            1,
            "10001",
            Some(dec!(6.2)),
            Some(true),
            dec!(9500.00),
            Some(dec!(589.00))
        )
    );
    assert_eq!(
        (
            a[1].activity_number.as_str(),
            a[1].rate,
            a[1].own_rate,
            a[1].base,
            a[1].tax
        ),
        (
            "10002",
            Some(dec!(0.6)),
            Some(false),
            dec!(2500.00),
            Some(dec!(15.00))
        )
    );
    assert_eq!(a[0].label, "Activité de fixture 1");
    // TVA-0005 : 299 = Σ base des activités.
    assert_eq!(
        a.iter().map(|x| x.base).sum::<Decimal>(),
        ch(&f, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE)
    );
    // L'acquisition : 383 (chiffre de la date), au taux légal, impôt par agrégat.
    assert_eq!(f.acquisitions.len(), 1);
    assert_eq!(f.acquisitions[0].rate, dec!(8.1));
    assert_eq!(f.acquisitions[0].base, dec!(2000.00));
    assert_eq!(f.acquisitions[0].tax, dec!(162.00));
    // Les totaux : 399 = 589 + 15 + 162 ; 479 = −415 ; 500 = 399 − 479.
    assert_eq!(f.totals.tax_due, dec!(766.00));
    assert_eq!(f.totals.input_tax, dec!(-120.00));
    assert_eq!(f.totals.payable, dec!(886.00));
    assert_eq!(f.totals.payable_rounded, dec!(886.00));
    assert_eq!(f.totals.acquisition_base, dec!(2000.00));
    assert_eq!(f.totals.acquisition_tax, dec!(162.00));
    // Le 415 : le montant de la ligne, impôt sans taux, hors comptes de TVA.
    assert_eq!(
        ligne(&f, 6).contributions,
        vec![Contribution {
            chiffre: CHIFFRE_CORRECTION_PREALABLE,
            rate: None,
            part: PartContribution::Tax,
            amount: dec!(120.00),
            activity_id: None,
            hors_comptes_de_tva: true,
        }]
    );
    // La vente d'activité : 200 et la contribution d'activité au chiffre 323.
    assert_eq!(
        ligne(&f, 1).contributions,
        vec![
            Contribution {
                chiffre: CHIFFRE_CONTRE_PRESTATIONS,
                rate: None,
                part: PartContribution::Base,
                amount: dec!(10000.00),
                activity_id: None,
                hors_comptes_de_tva: false,
            },
            Contribution {
                chiffre: CHIFFRE_PAR_ACTIVITE,
                rate: Some(dec!(6.2)),
                part: PartContribution::Base,
                amount: dec!(10000.00),
                activity_id: Some(1),
                hors_comptes_de_tva: false,
            },
        ]
    );
    // La diminution au 235 et au chiffre de l'activité (Q-0-2).
    assert_eq!(
        ligne(&f, 3)
            .contributions
            .iter()
            .map(|c| (c.chiffre, c.amount))
            .collect::<Vec<_>>(),
        vec![
            (CHIFFRE_DIMINUTIONS, dec!(500.00)),
            (CHIFFRE_PAR_ACTIVITE, dec!(-500.00))
        ]
    );
    // AC-12 : les corrections ne portent que le 415 ; aucune part non déductible.
    assert_eq!(f.corrections.len(), 1);
    assert_eq!(f.corrections[0].chiffre, CHIFFRE_CORRECTION_PREALABLE);
    assert_eq!(f.corrections[0].amount, dec!(120.00));
    assert!(f.non_deductible.is_empty());
}

#[test]
fn exemple_chiffre_arrondi_aux_cinq_centimes() {
    let mut e = entree_tdfn(lignes_de_l_exemple());
    e.reglage.round_payable_to_5ct = true;
    e.lignes.push(vente(8, VENTE_A2, dec!(1.00)));
    let f = calculer_formulaire(&e);
    // 766.006 + 120 = 886.006 → 886.00 en faveur de l'assujetti.
    assert_eq!(f.totals.payable, dec!(886.006));
    assert_eq!(f.totals.payable_rounded, dec!(886.00));
}

#[test]
fn diminutions_au_200_quand_le_drapeau_est_faux() {
    let e = entree_tdfn(lignes_de_l_exemple());
    let f = calculer_formulaire_avec(&e, false);
    assert_eq!(ch(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(13000.00));
    assert_eq!(ch(&f, CHIFFRE_DIMINUTIONS), dec!(0));
    assert_eq!(ch(&f, CHIFFRE_DEDUCTIONS), dec!(1000.00));
    // TVA-0005 tient dans les deux cas.
    assert_eq!(ch(&f, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE), dec!(12000.00));
    assert_eq!(activites(&f)[0].base, dec!(9500.00));
    assert_eq!(f.totals.payable, dec!(886.00));
}

// ---------------------------------------------------------------------------
// AC-4, AC-5 — la table close, une case par test
// ---------------------------------------------------------------------------

#[test]
fn ligne_de_tva_non_servie_en_tdfn() {
    let mut l = vente(1, VENTE_A1, dec!(81));
    l.vat_role = VatLineRole::Tax;
    l.account_role = Some(AccountRole::VatPayable);
    let f = calculer_formulaire(&entree_tdfn(vec![l]));
    assert_eq!(
        seul_avertissement(&f, 1),
        (CodeAvertissementFormulaire::LineNotServedByMethod, true)
    );
    let w = avert(&f, CodeAvertissementFormulaire::LineNotServedByMethod)[0];
    assert_eq!(w.expected.as_deref(), Some("net_tax_rate"));
    assert!(ligne(&f, 1).contributions.is_empty());
    assert!(f.a_un_avertissement_bloquant());
}

#[test]
fn vente_d_un_code_d_activite_non_valide_pour_la_methode() {
    let f = calculer_formulaire(&entree_tdfn(vec![vente(1, ACTIVITE_EFFECTIVE, dec!(100))]));
    assert_eq!(
        seul_avertissement(&f, 1),
        (CodeAvertissementFormulaire::LineNotServedByMethod, true)
    );
    assert!(ligne(&f, 1).contributions.is_empty());
    assert!(activites(&f).is_empty());
}

#[test]
fn vente_non_imposable_comptee_comme_en_effective() {
    let f = calculer_formulaire(&entree_tdfn(vec![
        vente(1, EXPORT, dec!(1000)),
        debit(2, EXPORT, dec!(200)),
    ]));
    assert!(f.warnings.is_empty());
    assert_eq!(ch(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(800));
    assert_eq!(ch(&f, CHIFFRE_EXONEREES), dec!(800));
    assert_eq!(ch(&f, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE), dec!(0));
}

#[test]
fn vente_imposable_sans_activite_non_servie() {
    for code in [VENTE_IMPOSABLE, OPTION, DIMINUTION] {
        let f = calculer_formulaire(&entree_tdfn(vec![vente(1, code, dec!(100))]));
        assert_eq!(
            seul_avertissement(&f, 1),
            (CodeAvertissementFormulaire::LineNotServedByMethod, true),
            "code {code}"
        );
        assert!(ligne(&f, 1).contributions.is_empty());
        assert_eq!(ch(&f, CHIFFRE_OPTION), dec!(0));
    }
}

#[test]
fn vente_d_un_autre_chiffre_non_resolue() {
    let f = calculer_formulaire(&entree_tdfn(vec![vente(1, VENTE_AUTRE_CHIFFRE, dec!(100))]));
    assert_eq!(
        seul_avertissement(&f, 1),
        (CodeAvertissementFormulaire::BoxUnresolved, true)
    );
}

#[test]
fn hors_champ_compte_a_son_chiffre_sinon_non_resolu() {
    let f = calculer_formulaire(&entree_tdfn(vec![
        vente(1, SUBVENTION, dec!(50)),
        vente(2, DON, dec!(30)),
        vente(3, HORS_CHAMP_SANS, dec!(10)),
    ]));
    assert_eq!(ch(&f, CHIFFRE_SUBVENTIONS), dec!(50));
    assert_eq!(ch(&f, CHIFFRE_AUTRES_FONDS), dec!(30));
    assert_eq!(
        seul_avertissement(&f, 3),
        (CodeAvertissementFormulaire::BoxUnresolved, true)
    );
    assert_eq!(ch(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(0));
}

#[test]
fn acquisition_base_seule_au_taux_legal() {
    let f = calculer_formulaire(&entree_tdfn(vec![debit(1, ACQUISITION, dec!(1000))]));
    assert!(f.warnings.is_empty());
    assert_eq!(f.acquisitions.len(), 1);
    assert_eq!(f.acquisitions[0].tax, dec!(81));
    assert_eq!(f.totals.tax_due, dec!(81));
    assert_eq!(f.totals.input_tax, dec!(0));
    // Taux absent à la date : comme en effective.
    let mut e = entree_tdfn(vec![debit(1, ACQUISITION, dec!(1000))]);
    e.taux.clear();
    let f = calculer_formulaire(&e);
    assert_eq!(
        seul_avertissement(&f, 1),
        (CodeAvertissementFormulaire::RateMissingAtDate, true)
    );
}

#[test]
fn correction_d_un_autre_chiffre_que_415_non_servie() {
    for code in [CORRECTION_410, CORRECTION_420, CORRECTION_SANS] {
        let f = calculer_formulaire(&entree_tdfn(vec![debit(1, code, dec!(10))]));
        assert_eq!(
            seul_avertissement(&f, 1),
            (CodeAvertissementFormulaire::LineNotServedByMethod, true),
            "code {code}"
        );
    }
}

#[test]
fn base_d_un_achat_sans_contribution_admise() {
    let f = calculer_formulaire(&entree_tdfn(vec![debit(1, ACHAT, dec!(1000))]));
    assert!(f.warnings.is_empty());
    assert!(ligne(&f, 1).contributions.is_empty());
    assert_eq!(
        SANS_CONTRIBUTION_ADMISE_SIMPLE,
        [(VatLineRole::Base, VatCodeKind::Purchase)]
    );
}

#[test]
fn correction_415_negative_avertie_non_bloquante() {
    let f = calculer_formulaire(&entree_tdfn(vec![
        vente(1, VENTE_A1, dec!(1000)),
        vente(2, CORRECTION_415, dec!(50)),
    ]));
    assert_eq!(ch(&f, CHIFFRE_CORRECTION_PREALABLE), dec!(-50));
    let w = avert(&f, CodeAvertissementFormulaire::CorrectionNegative);
    assert_eq!(w.len(), 1);
    assert!(!w[0].blocking);
    assert_eq!(w[0].chiffre, Some(CHIFFRE_CORRECTION_PREALABLE));
    assert_eq!(w[0].line_id, Some(2));
    assert!(!f.a_un_avertissement_bloquant());
    // 62 − 50 = 12 : le 415 négatif réduit le montant à payer.
    assert_eq!(f.totals.input_tax, dec!(50));
    assert_eq!(f.totals.payable, dec!(12));
}

#[test]
fn code_d_achat_sur_un_compte_de_produit_averti_en_tdfn() {
    let mut achat = vente(1, ACHAT, dec!(100));
    achat.account_type = AccountType::Revenue;
    let mut acquisition = vente(2, ACQUISITION, dec!(100));
    acquisition.account_type = AccountType::Revenue;
    let f = calculer_formulaire(&entree_tdfn(vec![achat, acquisition]));
    assert_eq!(
        avert(&f, CodeAvertissementFormulaire::PurchaseCodeOnRevenue).len(),
        2
    );
    assert!(!f.a_un_avertissement_bloquant());
    assert!(ligne(&f, 1).contributions.is_empty());
    assert_eq!(f.acquisitions[0].base, dec!(-100));
    assert_eq!(ch(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(0));
}

#[test]
fn code_d_activite_non_servi_en_methode_effective() {
    let e = entree_avec(reglage_effectif(2026), vec![vente(1, VENTE_A1, dec!(100))]);
    let f = calculer_formulaire(&e);
    assert_eq!(
        seul_avertissement(&f, 1),
        (CodeAvertissementFormulaire::LineNotServedByMethod, true)
    );
    let w = avert(&f, CodeAvertissementFormulaire::LineNotServedByMethod)[0];
    assert_eq!(w.expected.as_deref(), Some("effective"));
    assert!(ligne(&f, 1).contributions.is_empty());
    assert_eq!(f.supplies_per_activity, None);
    assert_eq!(ch(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(0));
}

// ---------------------------------------------------------------------------
// AC-6, AC-8, AC-10 — taux net absent, d'une autre méthode, activité non lue
// ---------------------------------------------------------------------------

#[test]
fn activite_sans_taux_net_avertie_et_sans_impot() {
    let f = calculer_formulaire(&entree_tdfn(vec![vente(1, VENTE_A3, dec!(1000))]));
    let w = avert(&f, CodeAvertissementFormulaire::NetRateMissing);
    assert_eq!(w.len(), 1);
    assert!(w[0].blocking);
    assert_eq!(w[0].activity_id, Some(3));
    assert_eq!(w[0].line_id, Some(1));
    assert_eq!(w[0].date, Some(jour()));
    assert_eq!(w[0].expected.as_deref(), Some("net_tax_rate"));
    assert_eq!(w[0].found, None);
    assert!(avert(&f, CodeAvertissementFormulaire::NetRateMethodMismatch).is_empty());
    // La ligne contribue ; l'activité figure, taux, ownRate et impôt nuls.
    assert_eq!(ch(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(1000));
    let a = activites(&f);
    assert_eq!(a.len(), 1);
    assert_eq!((a[0].rate, a[0].own_rate, a[0].tax), (None, None, None));
    assert_eq!(a[0].base, dec!(1000));
    assert_eq!(f.totals.tax_due, dec!(0));
    let activite = ligne(&f, 1)
        .contributions
        .iter()
        .find(|c| c.activity_id.is_some())
        .unwrap();
    assert_eq!(activite.rate, None);
    // Le JSON : `null`, jamais omis.
    let v = serde_json::to_value(&f).unwrap();
    let x = &v["suppliesPerActivity"][0];
    assert_eq!(x["box"], serde_json::json!(CHIFFRE_PAR_ACTIVITE));
    assert!(x["rate"].is_null() && x["ownRate"].is_null() && x["tax"].is_null());
    assert!(x.as_object().unwrap().contains_key("rate"));
    assert_eq!(v["warnings"][0]["activityId"], serde_json::json!(3));
}

#[test]
fn taux_net_d_une_autre_methode_averti_deux_fois() {
    let f = calculer_formulaire(&entree_tdfn(vec![vente(1, VENTE_A4, dec!(1000))]));
    let mismatch = avert(&f, CodeAvertissementFormulaire::NetRateMethodMismatch);
    let missing = avert(&f, CodeAvertissementFormulaire::NetRateMissing);
    assert_eq!((mismatch.len(), missing.len()), (1, 1));
    assert!(!mismatch[0].blocking);
    assert!(missing[0].blocking);
    assert_eq!(mismatch[0].expected.as_deref(), Some("net_tax_rate"));
    assert_eq!(mismatch[0].found.as_deref(), Some("flat_rate"));
    assert_eq!(mismatch[0].activity_id, Some(4));
    assert_eq!(activites(&f)[0].rate, None);
    assert_eq!(f.totals.tax_due, dec!(0));
}

#[test]
fn activite_absente_de_la_lecture_non_resolue() {
    let f = calculer_formulaire(&entree_tdfn(vec![vente(1, VENTE_A5, dec!(10))]));
    assert_eq!(
        seul_avertissement(&f, 1),
        (CodeAvertissementFormulaire::BoxUnresolved, true)
    );
    assert!(activites(&f).is_empty());
}

#[test]
fn le_taux_se_lit_pour_l_annee_de_la_ligne() {
    let mut e = entree_tdfn(vec![vente(1, VENTE_A1, dec!(1000))]);
    e.taux_nets = taux_nets_de_fixture(2025);
    let f = calculer_formulaire(&e);
    assert_eq!(
        avert(&f, CodeAvertissementFormulaire::NetRateMissing).len(),
        1
    );
}

#[test]
fn activite_a_base_nulle_figure_et_tri_a_l_octet() {
    let f = calculer_formulaire(&entree_tdfn(vec![
        vente(1, VENTE_A2, dec!(100)),
        debit(2, VENTE_A2, dec!(100)),
        vente(3, VENTE_A1, dec!(10)),
    ]));
    let a = activites(&f);
    assert_eq!(
        a.iter()
            .map(|x| (x.activity_number.as_str(), x.base))
            .collect::<Vec<_>>(),
        vec![("10001", dec!(10)), ("10002", dec!(0))]
    );
}

#[test]
fn json_d_un_formulaire_tdfn() {
    let f = calculer_formulaire(&entree_tdfn(lignes_de_l_exemple()));
    let v = serde_json::to_value(&f).unwrap();
    assert_eq!(v["method"], serde_json::json!("net_tax_rate"));
    assert_eq!(v["suppliesPerRate"], serde_json::json!([]));
    assert_eq!(v["suppliesPerActivity"][0]["activityNumber"], "10001");
    assert_eq!(
        v["suppliesPerActivity"][0]["ownRate"],
        serde_json::json!(true)
    );
    let lignes = v["lines"].as_array().unwrap();
    let premiere = &lignes[0]["contributions"];
    assert_eq!(premiere[1]["activityId"], serde_json::json!(1));
    assert!(premiere[0].get("activityId").is_none());
    assert!(premiere[0].get("outsideVatAccounts").is_none());
    let la_correction = lignes
        .iter()
        .find(|l| l["lineId"] == serde_json::json!(6))
        .unwrap();
    assert_eq!(
        la_correction["contributions"][0]["outsideVatAccounts"],
        serde_json::json!(true)
    );
}

// ---------------------------------------------------------------------------
// AC-9 — le JSON d'un formulaire effectif ne change pas
// ---------------------------------------------------------------------------

/// Toutes les clés des objets d'une valeur JSON.
fn cles(v: &serde_json::Value, sortie: &mut std::collections::BTreeSet<String>) {
    match v {
        serde_json::Value::Object(m) => {
            for (k, x) in m {
                sortie.insert(k.clone());
                cles(x, sortie);
            }
        }
        serde_json::Value::Array(a) => a.iter().for_each(|x| cles(x, sortie)),
        _ => {}
    }
}

#[test]
fn le_json_d_un_formulaire_effectif_ne_porte_aucun_champ_neuf() {
    for graine in 0..300 {
        let f = calculer_formulaire(&tirer_entree(graine));
        let mut k = std::collections::BTreeSet::new();
        cles(&serde_json::to_value(&f).unwrap(), &mut k);
        for neuf in ["suppliesPerActivity", "activityId", "outsideVatAccounts"] {
            assert!(!k.contains(neuf), "graine {graine} : {neuf}");
        }
    }
}

/// Le JSON exact d'un formulaire effectif de fixture (une vente au taux normal
/// et sa TVA, un achat), écrit sous la forme d'avant la story : tout champ neuf
/// qui n'en serait pas omis le ferait rougir.
#[test]
fn le_json_d_un_formulaire_effectif_a_l_octet() {
    let ch_ = Juridiction::CH;
    let vente_n = code_de_fixture(1, VatCodeKind::Sale, None, Some("normal"), ch_);
    let codes: HashMap<i64, CodeDuFormulaire> = [(1, vente_n)].into_iter().collect();
    let jour = d(2024, 5, 2);
    let mut tva = ligne_de_fixture(2, 1, jour, 1, VatLineRole::Tax, 1, dec!(0), dec!(8.10));
    tva.account_role = Some(AccountRole::VatPayable);
    let lignes = vec![
        ligne_de_fixture(1, 1, jour, 1, VatLineRole::Base, 1, dec!(0), dec!(100)),
        tva,
    ];
    let taux = taux_des_lignes(&lignes, &codes);
    let e = EntreeFormulaire {
        reglage: reglage_effectif(2024),
        periode: PeriodeCalendaire {
            numero: 2,
            du: d(2024, 4, 1),
            au: d(2024, 6, 30),
        },
        inscriptions: vec![Inscription {
            id: None,
            du: d(2010, 1, 1),
            au: None,
        }],
        lignes,
        codes,
        taux,
        historique_des_taux: historique_suisse(),
        aujourd_hui: d(2030, 1, 1),
        activites: HashMap::new(),
        taux_nets: HashMap::new(),
    };
    let json = serde_json::to_string(&calculer_formulaire(&e)).unwrap();
    assert_eq!(json, JSON_EFFECTIF_ATTENDU);
}

const JSON_EFFECTIF_ATTENDU: &str = include_str!("vat_form_simple_tests_effectif.json");

// ---------------------------------------------------------------------------
// AC-11, AC-12 — avant 2025 ; rien de l'impôt préalable en TDFN
// ---------------------------------------------------------------------------

#[test]
fn une_annee_tdfn_d_avant_2025_se_calcule() {
    let e = entree_avec(reglage_tdfn(2024), {
        let mut l = vente(1, VENTE_A1, dec!(1000));
        l.entry_date = d(2024, 3, 10);
        vec![l]
    });
    let p = periode(2024, VatPeriodicity::HalfYearly, 1).unwrap();
    assert_eq!(
        motif_d_indisponibilite(&e.reglage, &p, &e.inscriptions),
        None
    );
    let f = calculer_formulaire(&e);
    assert!(f.warnings.is_empty(), "{:?}", f.warnings);
    assert_eq!(activites(&f)[0].tax, Some(dec!(62.0)));
}

#[test]
fn aucun_avertissement_d_impot_prealable_ni_de_taux_d_une_autre_periode() {
    for graine in 0..1_000 {
        let f = calculer_formulaire(&tirer_entree_tdfn(graine));
        assert!(
            avert(&f, CodeAvertissementFormulaire::RateOfOtherPeriod).is_empty(),
            "graine {graine}"
        );
        assert!(
            avert(&f, CodeAvertissementFormulaire::NonDeductibleNotSplit).is_empty(),
            "graine {graine}"
        );
        assert!(f.non_deductible.is_empty(), "graine {graine}");
        assert!(
            f.corrections
                .iter()
                .all(|c| c.chiffre == CHIFFRE_CORRECTION_PREALABLE),
            "graine {graine}"
        );
    }
}

// ---------------------------------------------------------------------------
// AC-5, AC-7 — propriétés sur le générateur TDFN (1 000 tirages, graines fixes)
// ---------------------------------------------------------------------------

/// AC-5 : toute ligne `CH` d'un jour inscrit de la période contribue, est sans
/// contribution admise, ou porte un avertissement bloquant qui la nomme.
#[test]
fn aucune_ligne_perdue_en_silence_en_tdfn() {
    for graine in 0..1_000 {
        let e = tirer_entree_tdfn(graine);
        let f = calculer_formulaire(&e);
        for l in &e.lignes {
            if l.vat_role.is_deferred()
                || l.entry_date < e.periode.du
                || l.entry_date > e.periode.au
            {
                continue;
            }
            let code = e.codes.get(&l.vat_code_id);
            if code.is_some_and(|c| !c.lu.jurisdiction.est_suisse())
                || (code.is_some()
                    && crate::accounting::vat_settings::inscription_a_la_date(
                        &e.inscriptions,
                        l.entry_date,
                    )
                    .is_none())
            {
                continue;
            }
            let contribue = f
                .lines
                .iter()
                .any(|x| x.line_id == l.line_id && !x.contributions.is_empty());
            let admise = code.is_some_and(|c| {
                SANS_CONTRIBUTION_ADMISE_SIMPLE.contains(&(l.vat_role, c.lu.kind))
            });
            let nommee = f
                .warnings
                .iter()
                .any(|w| w.blocking && w.line_id == Some(l.line_id));
            assert!(
                contribue || admise || nommee,
                "graine {graine}, ligne {} perdue en silence",
                l.line_id
            );
        }
    }
}

/// AC-7 : TVA-0005 (`299 = Σ base des activités`), les totaux de la méthode
/// simple et `supplies_per_rate` vide, pour les deux valeurs du drapeau des
/// diminutions au 235.
#[test]
fn totaux_et_tva_0005_en_tdfn() {
    for au_235 in [true, false] {
        for graine in 0..1_000 {
            let e = tirer_entree_tdfn(graine);
            let f = calculer_formulaire_avec(&e, au_235);
            let a = activites(&f);
            assert_eq!(
                ch(&f, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE),
                a.iter().map(|x| x.base).sum::<Decimal>(),
                "graine {graine}, drapeau {au_235}"
            );
            assert!(f.supplies_per_rate.is_empty(), "graine {graine}");
            let impot: Decimal = a.iter().filter_map(|x| x.tax).sum::<Decimal>()
                + f.acquisitions.iter().map(|x| x.tax).sum::<Decimal>();
            assert_eq!(f.totals.tax_due, impot, "graine {graine}");
            assert_eq!(
                f.totals.input_tax,
                -ch(&f, CHIFFRE_CORRECTION_PREALABLE),
                "graine {graine}"
            );
            assert_eq!(
                f.totals.payable,
                f.totals.tax_due - f.totals.input_tax,
                "graine {graine}"
            );
            assert_eq!(
                ch(&f, CHIFFRE_IMPOT_DU) - ch(&f, CHIFFRE_AVOIR),
                f.totals.payable,
                "graine {graine}"
            );
            for x in a {
                assert_eq!(x.chiffre, CHIFFRE_PAR_ACTIVITE);
                assert_eq!(x.tax, x.rate.map(|r| x.base * r / Decimal::ONE_HUNDRED));
            }
            if !au_235 {
                // Aucune ligne ne compte au 235 : les diminutions d'activité vont
                // au 200 en négatif.
                assert!(
                    f.lines
                        .iter()
                        .flat_map(|l| &l.contributions)
                        .all(|c| c.chiffre != CHIFFRE_DIMINUTIONS),
                    "graine {graine}"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Story 86-9 (temps 2, C-9-19, provisoire) — la raison d'une ligne non servie,
// et le geste proposé chiffré
// ---------------------------------------------------------------------------

/// La raison, la variante et l'origine du seul `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`.
fn detail_non_servi(
    f: &FormulaireTva,
) -> (
    Option<RaisonLigneNonServie>,
    Option<VarianteVenteNonServie>,
    Option<OrigineLigneNonServie>,
) {
    let w = avert(f, CodeAvertissementFormulaire::LineNotServedByMethod);
    assert_eq!(w.len(), 1, "{:?}", f.warnings);
    (w[0].reason, w[0].variant, w[0].origin)
}

/// Une ligne de TVA (rôle `tax`) de `code`, de l'écriture `entry`, groupe 1.
fn ligne_de_tva(id: i64, entry: i64, code: i64, debit: Decimal, credit: Decimal) -> LigneCodeeLue {
    ligne_de_fixture(id, entry, jour(), code, VatLineRole::Tax, 1, debit, credit)
}

#[test]
fn s86_9_chaque_cas_porte_sa_raison() {
    use OrigineLigneNonServie as O;
    use RaisonLigneNonServie as R;
    use VarianteVenteNonServie as V;
    // Vente sans activité : sans chiffre, à l'option, aux diminutions.
    for (code, variante) in [
        (VENTE_IMPOSABLE, V::Taxable),
        (OPTION, V::Option),
        (DIMINUTION, V::Reduction),
    ] {
        let f = calculer_formulaire(&entree_tdfn(vec![vente(1, code, dec!(100))]));
        assert_eq!(
            detail_non_servi(&f),
            (Some(R::SaleWithoutActivity), Some(variante), None),
            "code {code}"
        );
    }
    // Code d'activité non valide pour la méthode ; code d'activité en effective.
    let f = calculer_formulaire(&entree_tdfn(vec![vente(1, ACTIVITE_EFFECTIVE, dec!(100))]));
    assert_eq!(
        detail_non_servi(&f),
        (Some(R::ActivityCodeNotValidForMethod), None, None)
    );
    let f = calculer_formulaire(&entree_avec(
        reglage_effectif(2026),
        vec![vente(1, VENTE_A1, dec!(100))],
    ));
    assert_eq!(
        detail_non_servi(&f),
        (Some(R::ActivityCodeInEffective), None, None)
    );
    // Ligne de TVA d'une vente, saisie ou contre-passée.
    for (contre, origine) in [(false, O::Entry), (true, O::Reversal)] {
        let mut l = ligne_de_tva(1, 1, VENTE_A1, dec!(0), dec!(81));
        l.est_contre_passation = contre;
        let f = calculer_formulaire(&entree_tdfn(vec![l]));
        assert_eq!(
            detail_non_servi(&f),
            (Some(R::SaleTaxLine), None, Some(origine))
        );
    }
    // Ligne d'impôt préalable d'un achat, ligne de TVA d'une acquisition.
    for (code, contre, origine) in [
        (ACHAT, false, O::Entry),
        (ACHAT, true, O::Reversal),
        (ACQUISITION, false, O::Entry),
    ] {
        let mut l = ligne_de_tva(1, 1, code, dec!(81), dec!(0));
        l.est_contre_passation = contre;
        let f = calculer_formulaire(&entree_tdfn(vec![l]));
        assert_eq!(
            detail_non_servi(&f),
            (Some(R::InputTaxLine), None, Some(origine)),
            "code {code}"
        );
    }
    // Correction d'un autre chiffre que le 415.
    for code in [CORRECTION_410, CORRECTION_420, CORRECTION_SANS] {
        let f = calculer_formulaire(&entree_tdfn(vec![debit(1, code, dec!(10))]));
        assert_eq!(
            detail_non_servi(&f),
            (Some(R::CorrectionNotCounted), None, None),
            "code {code}"
        );
    }
}

#[test]
fn s86_9_la_raison_au_json_fermee_et_omise_ailleurs() {
    let mut l = ligne_de_tva(1, 1, ACHAT, dec!(81), dec!(0));
    l.est_contre_passation = true;
    let f = calculer_formulaire(&entree_tdfn(vec![l]));
    let v = serde_json::to_value(&f.warnings).unwrap();
    assert_eq!(v[0]["reason"], "input_tax_line");
    assert_eq!(v[0]["origin"], "reversal");
    assert!(v[0].get("variant").is_none(), "{v}");
    let f = calculer_formulaire(&entree_tdfn(vec![vente(1, OPTION, dec!(100))]));
    let v = serde_json::to_value(&f.warnings).unwrap();
    assert_eq!(
        (v[0]["reason"].as_str(), v[0]["variant"].as_str()),
        (Some("sale_without_activity"), Some("option"))
    );
    assert!(v[0].get("origin").is_none(), "{v}");
    // Un autre avertissement ne porte aucun des trois champs.
    let mut e = entree_tdfn(vec![debit(1, ACQUISITION, dec!(1000))]);
    e.taux.clear();
    let v = serde_json::to_value(&calculer_formulaire(&e).warnings).unwrap();
    for champ in ["reason", "variant", "origin"] {
        assert!(v[0].get(champ).is_none(), "{champ} : {v}");
    }
}

/// Story 86-9 (C-9-19, règle commune) — pour chaque raison où le message propose
/// « retirer le code », suivre ce geste rend les totaux du traitement juste ; et
/// pour une ligne de TVA d'une vente, le geste proposé (repasser la vente au
/// brut) rend le chiffre d'affaires TVA comprise, que le retrait du seul code de
/// la ligne de TVA ferait déclarer hors taxe. Attendus à la main : vente
/// d'activité 1000.00 à 6,2 % → impôt 62.00 ; acquisition de base 1000.00 au taux
/// légal de 8,1 % → 81.00 ; vente 1000.00 + TVA 81.00 au brut → 1081.00 à 6,2 %
/// → 67.022.
#[test]
fn s86_9_suivre_le_geste_propose_rend_les_totaux_justes() {
    let vente_du_semestre = vente(1, VENTE_A1, dec!(1000));
    // `input_tax_line` (achat) : impôt préalable de 81.00 retiré de son code →
    // l'achat sans impôt préalable du traitement juste. Totaux : 62 / 0 / 62.
    let bloque = calculer_formulaire(&entree_tdfn(vec![
        vente_du_semestre.clone(),
        debit(2, ACHAT, dec!(1000)),
        ligne_de_tva(3, 2, ACHAT, dec!(81), dec!(0)),
    ]));
    assert!(bloque.a_un_avertissement_bloquant());
    let geste = calculer_formulaire(&entree_tdfn(vec![
        vente_du_semestre.clone(),
        debit(2, ACHAT, dec!(1000)),
    ]));
    assert!(!geste.a_un_avertissement_bloquant(), "{:?}", geste.warnings);
    assert_eq!(
        (
            geste.totals.tax_due,
            geste.totals.input_tax,
            geste.totals.payable
        ),
        (dec!(62), dec!(0), dec!(62))
    );
    // `input_tax_line` (acquisition) : la ligne de TVA retirée de son code, la
    // base gardée → l'acquisition du traitement juste. Totaux : 143 / 0 / 143.
    let bloque = calculer_formulaire(&entree_tdfn(vec![
        vente_du_semestre.clone(),
        debit(2, ACQUISITION, dec!(1000)),
        ligne_de_tva(3, 2, ACQUISITION, dec!(81), dec!(0)),
    ]));
    assert!(bloque.a_un_avertissement_bloquant());
    let geste = calculer_formulaire(&entree_tdfn(vec![
        vente_du_semestre.clone(),
        debit(2, ACQUISITION, dec!(1000)),
    ]));
    assert!(!geste.a_un_avertissement_bloquant(), "{:?}", geste.warnings);
    assert_eq!(
        (
            geste.totals.tax_due,
            geste.totals.input_tax,
            geste.totals.payable
        ),
        (dec!(143), dec!(0), dec!(143))
    );
    // `sale_tax_line` (saisie) : la vente repassée au brut compte 1081.00 ;
    // retirer le seul code de la ligne de TVA en compterait 1000.00 (le geste
    // que le message ne propose pas).
    let brut = calculer_formulaire(&entree_tdfn(vec![vente(1, VENTE_A1, dec!(1081))]));
    assert!(!brut.a_un_avertissement_bloquant());
    assert_eq!(activites(&brut)[0].base, dec!(1081));
    assert_eq!(brut.totals.tax_due.round_dp(2), dec!(67.02));
    let retrait = calculer_formulaire(&entree_tdfn(vec![vente_du_semestre]));
    assert_eq!(activites(&retrait)[0].base, dec!(1000), "hors taxe : faux");
}

/// Story 86-9 (revue P1 du point bloquant) — le geste posé sur chaque ligne non
/// comptée : un geste garde le blocage, `none` le lève et demande la confirmation ;
/// une écriture inconnue des remèdes reste bloquante, sans geste ; aucun autre
/// avertissement n'est touché. Les totaux ne changent pas.
#[test]
fn qualifier_pose_le_geste_et_ne_leve_que_none() {
    // Chaque ligne de fixture a sa propre écriture ; une ligne sans taux net (activité
    // sans taux) porte un autre avertissement bloquant.
    let mut e = entree_tdfn(vec![
        vente(1, VENTE_IMPOSABLE, dec!(100)),
        vente(2, OPTION, dec!(200)),
        vente(3, DIMINUTION, dec!(300)),
        vente(4, VENTE_A1, dec!(1000)),
    ]);
    for (i, l) in e.lignes.iter_mut().enumerate() {
        l.entry_id = 100 + i as i64;
        l.entry_number = 10 + i as i64;
    }
    e.taux_nets.clear();
    let avant = calculer_formulaire(&e);
    assert_eq!(avant.ecritures_non_servies(), vec![100, 101, 102]);
    let mut f = avant.clone();
    let juge = |remede, empechements| JugementLigneNonServie {
        remede,
        empechements,
    };
    f.qualifier_les_lignes_non_servies(&HashMap::from([
        (
            100,
            juge(
                RemedeLigneNonServie::None,
                vec![EmpechementLigneNonServie::InvoiceSettled],
            ),
        ),
        (101, juge(RemedeLigneNonServie::UnvalidateInvoice, vec![])),
        // L'écriture de la ligne au taux manquant : elle ne se confirme jamais.
        (103, juge(RemedeLigneNonServie::None, vec![])),
    ]));
    let ligne = |id: i64| {
        f.warnings
            .iter()
            .find(|w| w.entry_id == Some(id))
            .unwrap_or_else(|| panic!("{id} : {:?}", f.warnings))
    };
    let etat = |id: i64| {
        let w = ligne(id);
        (w.remedy, w.blocking, w.confirmation_required, w.amount)
    };
    assert_eq!(
        etat(100),
        (
            Some(RemedeLigneNonServie::None),
            false,
            true,
            Some(dec!(100))
        )
    );
    assert_eq!(
        etat(101),
        (
            Some(RemedeLigneNonServie::UnvalidateInvoice),
            true,
            false,
            Some(dec!(200))
        )
    );
    assert_eq!(etat(102), (None, true, false, Some(dec!(300))));
    let taux: Vec<_> = f
        .warnings
        .iter()
        .filter(|w| w.code == CodeAvertissementFormulaire::NetRateMissing)
        .collect();
    assert!(!taux.is_empty(), "{:?}", f.warnings);
    assert!(
        taux.iter()
            .all(|w| w.blocking && !w.confirmation_required && w.remedy.is_none())
    );
    assert_eq!(f.totals, avant.totals);
    // Contrat : les champs neufs, et `confirmationRequired` omis quand il est faux.
    let json = serde_json::to_value(ligne(100)).unwrap();
    assert_eq!(json["remedy"], "none", "{json}");
    assert_eq!(json["entryNumber"], 10, "{json}");
    assert_eq!(json["confirmationRequired"], true, "{json}");
    assert_eq!(json["obstacles"], serde_json::json!(["invoice_settled"]));
    let json = serde_json::to_value(ligne(101)).unwrap();
    assert_eq!(json["remedy"], "unvalidate_invoice", "{json}");
    assert!(json.get("confirmationRequired").is_none(), "{json}");
    assert!(json.get("obstacles").is_none(), "{json}");
    assert_eq!(f.lignes_a_confirmer().len(), 1);
}

/// Story 86-9 (revue Pt2p2, M1) — une correction non comptée n'a jamais de geste, même
/// sur une écriture modifiable : elle se confirme, sans empêchement nommé ; elle n'est
/// pas du chiffre d'affaires.
#[test]
fn une_correction_non_comptee_n_a_jamais_de_geste() {
    let mut f = calculer_formulaire(&entree_tdfn(vec![debit(1, CORRECTION_410, dec!(30))]));
    let id = f.ecritures_non_servies()[0];
    f.qualifier_les_lignes_non_servies(&HashMap::from([(
        id,
        JugementLigneNonServie {
            remede: RemedeLigneNonServie::EditEntry,
            empechements: vec![EmpechementLigneNonServie::PeriodLocked],
        },
    )]));
    let w = &f.warnings[0];
    assert_eq!(w.reason, Some(RaisonLigneNonServie::CorrectionNotCounted));
    assert_eq!(w.remedy, Some(RemedeLigneNonServie::None));
    assert!(w.confirmation_required && !w.blocking && w.obstacles.is_empty());
    assert_eq!(w.turnover_gap, None);
}

/// Story 86-9 (revue Pt2p2, M3) — ce que l'omission fait au chiffre d'affaires : une
/// vente et sa TVA y manquent (1081.00), une diminution n'en est pas retranchée
/// (300.00), un impôt préalable n'en est pas ; les deux sommes ne se compensent pas.
#[test]
fn l_omission_du_chiffre_d_affaires_se_chiffre_sans_compensation() {
    let f = calculer_formulaire(&entree_tdfn(vec![
        vente(1, VENTE_IMPOSABLE, dec!(1000)),
        ligne_de_tva(2, 1, VENTE_IMPOSABLE, dec!(0), dec!(81)),
        debit(3, DIMINUTION, dec!(300)),
        ligne_de_tva(4, 3, ACHAT, dec!(24.30), dec!(0)),
    ]));
    let ecarts: Vec<_> = f.warnings.iter().map(|w| w.turnover_gap).collect();
    assert_eq!(
        ecarts,
        [Some(dec!(1000)), Some(dec!(81)), Some(dec!(-300)), None]
    );
    let o = OmissionDuChiffreDAffaires::des_ecarts(ecarts);
    assert_eq!(o.turnover_too_low, dec!(1081));
    assert_eq!(o.turnover_not_reduced, dec!(300));
    assert!(!o.est_nulle());
    assert!(OmissionDuChiffreDAffaires::des_ecarts([None]).est_nulle());
}
